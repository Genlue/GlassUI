//! Native Windows D3D11 + Direct2D + DirectWrite + HLSL Liquid Glass engine.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::CString;
use std::path::Path;

use glass_core::{
    AppleGlassEdgeParams, AutoContrastCB, BloomStrokeCB, BlurCB, ColorF, GlassLensCB, GlassUnionCB,
    LiquidGlassTokens, Rect, ResolvedGlassSurface, ShadowCB, TopPyramidCB,
    corner_radius_for_shape, corner_smoothing_for, is_square,
};
use windows::core::{Interface, Result, HSTRING};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap1, ID2D1Device, ID2D1DeviceContext, ID2D1Factory1, ID2D1Layer,
    ID2D1SolidColorBrush, D2D1_ANTIALIAS_MODE_ALIASED, D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
    D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1, D2D1_DEVICE_CONTEXT_OPTIONS_NONE,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::Direct3D::Fxc::{D3DCompile, D3DCOMPILE_OPTIMIZATION_LEVEL3};
use windows::Win32::Graphics::Direct3D::{
    ID3DBlob, D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
    D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11BlendState, ID3D11Buffer, ID3D11Device, ID3D11DeviceContext,
    ID3D11PixelShader, ID3D11RasterizerState, ID3D11RenderTargetView, ID3D11SamplerState,
    ID3D11ShaderResourceView, ID3D11Texture2D, ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER,
    D3D11_BLEND_DESC, D3D11_BLEND_INV_SRC_ALPHA, D3D11_BLEND_ONE, D3D11_BLEND_OP_ADD,
    D3D11_BUFFER_DESC, D3D11_COLOR_WRITE_ENABLE_ALL, D3D11_COMPARISON_ALWAYS,
    D3D11_CPU_ACCESS_READ, D3D11_CPU_ACCESS_WRITE, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CULL_NONE, D3D11_FILL_SOLID, D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_MAPPED_SUBRESOURCE,
    D3D11_MAP_READ, D3D11_MAP_WRITE_DISCARD, D3D11_RASTERIZER_DESC, D3D11_RENDER_TARGET_BLEND_DESC,
    D3D11_SAMPLER_DESC, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_TEXTURE_ADDRESS_CLAMP,
    D3D11_USAGE_DYNAMIC, D3D11_USAGE_STAGING, D3D11_VIEWPORT,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIFactory2, IDXGISurface, IDXGISwapChain1, DXGI_ERROR_DEVICE_REMOVED,
    DXGI_ERROR_DEVICE_RESET, DXGI_PRESENT, DXGI_SCALING_STRETCH,
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_DISCARD,
    DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::System::WinRT::Composition::{ICompositorDesktopInterop, ICompositorInterop};
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionStretch, Compositor, ContainerVisual, SpriteVisual};
use windows_numerics::{Vector2, Vector3};

use crate::smooth_liquid::{
    Bitmap as SmoothBitmap, Liquid as SmoothLiquid, Shape as SmoothShape, SmoothGlass,
    SmoothPalette,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, DWRITE_FACTORY_TYPE_SHARED,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};

use crate::backdrop::{BackdropPool, GpuTarget};
use crate::png::write_bgra_png;
use crate::shaders;

fn compile_shader(source: &str, entry: &str, target: &str) -> Result<ID3DBlob> {
    let entry_c = CString::new(entry).unwrap();
    let target_c = CString::new(target).unwrap();
    let mut blob: Option<ID3DBlob> = None;
    let mut err_blob: Option<ID3DBlob> = None;
    let res = unsafe {
        D3DCompile(
            source.as_ptr() as *const _,
            source.len(),
            None,
            None,
            None,
            windows::core::PCSTR(entry_c.as_ptr() as *const u8),
            windows::core::PCSTR(target_c.as_ptr() as *const u8),
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut blob,
            Some(&mut err_blob),
        )
    };
    if let Err(e) = res {
        if let Some(err) = err_blob {
            let msg = unsafe {
                std::slice::from_raw_parts(err.GetBufferPointer() as *const u8, err.GetBufferSize())
            };
            eprintln!(
                "HLSL compile error ({target}): {}",
                String::from_utf8_lossy(msg)
            );
        }
        return Err(e);
    }
    Ok(blob.unwrap())
}

fn create_cb<T: Copy>(device: &ID3D11Device) -> Result<ID3D11Buffer> {
    let size = ((std::mem::size_of::<T>() + 15) & !15) as u32;
    let desc = D3D11_BUFFER_DESC {
        ByteWidth: size,
        Usage: D3D11_USAGE_DYNAMIC,
        BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
        MiscFlags: 0,
        StructureByteStride: 0,
    };
    let mut buf: Option<ID3D11Buffer> = None;
    unsafe { device.CreateBuffer(&desc, None, Some(&mut buf))? };
    Ok(buf.unwrap())
}

fn upload_cb<T: Copy>(ctx: &ID3D11DeviceContext, buf: &ID3D11Buffer, value: &T) {
    unsafe {
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        if ctx
            .Map(buf, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))
            .is_ok()
        {
            std::ptr::copy_nonoverlapping(
                value as *const T as *const u8,
                mapped.pData as *mut u8,
                std::mem::size_of::<T>(),
            );
            ctx.Unmap(buf, 0);
        }
    }
}

/// Which Direct2D target an active recording session owns.
///
/// Glass components are only allowed to paint their own text/icon layer on the
/// swap-chain backbuffer. Page content is recorded into an offscreen target first.
/// Keeping this distinction in the engine turns a previously silent visual bug
/// (a control calling `begin_d2d(None, None)` while the page is being recorded)
/// into an immediate, actionable panic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D2dLayer {
    /// Swap-chain backbuffer / glass compositing layer.
    Backbuffer,
    /// Any offscreen `GpuTarget` (for example `pool.page`, `pool.mask`).
    Offscreen,
}

impl D2dLayer {
    #[inline]
    fn of(target: Option<&GpuTarget>) -> Self {
        if target.is_some() {
            Self::Offscreen
        } else {
            Self::Backbuffer
        }
    }
}

/// Pure state machine behind the render-phase guard (unit-testable without a GPU).
#[derive(Debug, Default)]
struct D2dPhaseState {
    active: Cell<Option<D2dLayer>>,
    depth: Cell<u32>,
}

impl D2dPhaseState {
    /// Returns true when a real D2D session must be opened, false for a legal nested
    /// backbuffer overlay (for example a child control drawn inside a clipped card/sheet).
    fn begin(&self, requested: D2dLayer) -> std::result::Result<bool, String> {
        match (self.active.get(), requested) {
            (None, layer) => {
                self.active.set(Some(layer));
                self.depth.set(1);
                Ok(true)
            }
            // Backbuffer nesting is reference-counted so controls can compose inside an
            // enclosing clip / opacity / content-closure session.
            (Some(D2dLayer::Backbuffer), D2dLayer::Backbuffer) => {
                self.depth.set(self.depth.get().saturating_add(1));
                Ok(false)
            }
            (Some(active), layer) => Err(format!(
                "D2D render-phase violation: begin_d2d({layer:?}) while a {active:?} layer is still recording. \
                 Offscreen page/mask recordings cannot be redirected or nested; finish the outer session with \
                 end_d2d() first. Record page content, end_d2d(), blit/prepare the backdrop, then draw glass controls."
            )),
        }
    }

    /// Returns true when the real D2D session must be closed.
    fn end(&self) -> std::result::Result<bool, String> {
        match self.active.get() {
            Some(_) => {
                let depth = self.depth.get().max(1);
                if depth > 1 {
                    self.depth.set(depth - 1);
                    Ok(false)
                } else {
                    self.active.set(None);
                    self.depth.set(0);
                    Ok(true)
                }
            }
            None => Err(
                "D2D render-phase violation: end_d2d() called without a matching begin_d2d()."
                    .into(),
            ),
        }
    }
}

/// Returns the panic message for a `blur_pass()` issued while `active` is still recording.
/// `blur_pass` switches the D3D/D2D render target, so both backbuffer and offscreen
/// recordings must be closed with `end_d2d()` first. Kept separate from the GPU call so the
/// guard is unit-testable on machines without a Direct3D device.
fn blur_phase_error(active: Option<D2dLayer>) -> Option<String> {
    active.map(|layer| {
        format!(
            "blur_pass() called while a {layer:?} Direct2D recording is still active: call end_d2d() before blur_pass() \
             (blur_pass switches the D3D/D2D render target and would silently discard the active layer)."
        )
    })
}

/// Intersects two optional dp-space clip rectangles.
///
/// A non-empty intersection is `Some(rect)`. An **empty** intersection is still
/// `Some(empty)` (zero width / height) so "clipped to nothing" is never confused with
/// "unclipped" (`None`); an empty clip must keep clipping everything away.
fn clip_intersect(a: Option<Rect>, b: Option<Rect>) -> Option<Rect> {
    match (a, b) {
        (Some(a), Some(b)) => {
            let x0 = a.x.max(b.x);
            let y0 = a.y.max(b.y);
            let x1 = a.right().min(b.right());
            let y1 = a.bottom().min(b.bottom());
            Some(Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0)))
        }
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

/// Converts a dp-space backbuffer clip into a D3D11 scissor rectangle in physical pixels,
/// clamped to the `width` × `height` backbuffer. An empty/degenerate clip yields an empty
/// scissor rect (`left == right` or `top == bottom`), which discards every pixel.
fn clip_to_scissor(clip: Rect, dpi_scale: f32, width: u32, height: u32) -> windows::Win32::Foundation::RECT {
    let s = if dpi_scale.is_finite() && dpi_scale > 0.0 { dpi_scale } else { 1.0 };
    let wf = width as f32;
    let hf = height as f32;
    let x0 = (clip.x * s).floor().clamp(0.0, wf);
    let y0 = (clip.y * s).floor().clamp(0.0, hf);
    let x1 = (clip.right() * s).ceil().clamp(0.0, wf);
    let y1 = (clip.bottom() * s).ceil().clamp(0.0, hf);
    let left = x0 as i32;
    let top = y0 as i32;
    let right = (x1 as i32).max(left);
    let bottom = (y1 as i32).max(top);
    windows::Win32::Foundation::RECT {
        left,
        top,
        right,
        bottom,
    }
}

/// Scissor rect (physical pixels) for a sub-region backbuffer draw such as the blur-pyramid
/// composites: `region_dp` intersected with the active backbuffer clip, so the draw honors
/// both its own region and the clip stack (and never leaves the backbuffer).
fn scissor_for_region(
    region_dp: Rect,
    clip: Option<Rect>,
    dpi_scale: f32,
    width: u32,
    height: u32,
) -> windows::Win32::Foundation::RECT {
    let region = clip_intersect(Some(region_dp), clip).unwrap_or(region_dp);
    clip_to_scissor(region, dpi_scale, width, height)
}

/// Scissor rect that [`GlassEngine::apply_rasterizer_for_target`] binds for a target:
/// `Some(rect)` (scissor-enabled resident rasterizer) for a clipped backbuffer, `None`
/// (plain rasterizer) for offscreen targets and an unclipped backbuffer.
fn target_scissor(
    is_backbuffer: bool,
    clip: Option<Rect>,
    dpi_scale: f32,
    width: u32,
    height: u32,
) -> Option<windows::Win32::Foundation::RECT> {
    if !is_backbuffer {
        return None;
    }
    clip.map(|clip| clip_to_scissor(clip, dpi_scale, width, height))
}

/// Converts a dp-space backbuffer clip into a Direct2D axis-aligned clip rect (DIPs == dp
/// because the device context DPI equals the engine DPI), clamped to the backbuffer size
/// (`width` / `height` in physical pixels). A degenerate clip collapses to a zero-area rect
/// at the clamped origin, which Direct2D accepts and which clips all drawing away.
fn clip_to_d2d(clip: Rect, dpi_scale: f32, width: u32, height: u32) -> D2D_RECT_F {
    let s = if dpi_scale.is_finite() && dpi_scale > 0.0 { dpi_scale } else { 1.0 };
    let vw = (width as f32) / s;
    let vh = (height as f32) / s;
    let left = clip.x.clamp(0.0, vw);
    let top = clip.y.clamp(0.0, vh);
    let right = clip.right().clamp(0.0, vw).max(left);
    let bottom = clip.bottom().clamp(0.0, vh).max(top);
    D2D_RECT_F {
        left,
        top,
        right,
        bottom,
    }
}

/// Returns the vertical/horizontal tap halo (in `dst` pixels) of `blur_pass` for `radius_px`.
#[inline]
fn blur_halo_px(radius_px: f32) -> f32 {
    let sigma = (radius_px * 0.65).max(0.0);
    if sigma < 0.15 {
        return 0.0;
    }
    let step = (sigma / 9.5).max(1.0);
    let sigma_eff = sigma / step;
    let taps = (sigma_eff * 2.5).ceil().clamp(0.0, 24.0);
    taps * step + 2.0
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct TextFormatKey {
    size_bits: u32,
    weight: i32,
    h_align: i32,
    v_align: i32,
    wrap: bool,
}

#[inline]
fn f32_cache_bits(v: f32) -> u32 {
    if v == 0.0 {
        0.0f32.to_bits()
    } else {
        v.to_bits()
    }
}

#[inline]
fn expanded_dp(r: Rect, pad: f32) -> Rect {
    Rect::new(r.x - pad, r.y - pad, r.w + pad * 2.0, r.h + pad * 2.0)
}

#[repr(C)]
#[derive(Clone, Copy)]
struct AmbientMeshCB {
    rect: [f32; 4],
    params: [f32; 4],
    c0: [f32; 4],
    c1: [f32; 4],
    c2: [f32; 4],
    c3: [f32; 4],
}

/// Core hardware-accelerated Liquid Glass engine backed by D3D11 + Direct2D + DirectWrite.
pub struct GlassEngine {
    pub d3d_device: ID3D11Device,
    pub d3d_ctx: ID3D11DeviceContext,
    pub swapchain: IDXGISwapChain1,
    _compositor: Compositor,
    _comp_target: DesktopWindowTarget,
    _comp_root: ContainerVisual,
    /// Independent `Smooth-U` `Glass::Liquid` (`GpuLens` + own `IDXGISwapChain1`) mounted
    /// directly behind the sidebar in `comp_root`!
    sidebar_glass: Option<SmoothGlass>,
    sidebar_wall: Option<std::rc::Rc<SmoothBitmap>>,
    sidebar_mon_origin: (i32, i32),
    sidebar_mon_size: (i32, i32),
    _swapchain_visual: SpriteVisual,
    /// `true` when the independent `Smooth-U` `Glass::Liquid` sidebar lens is live.
    pub sidebar_liquid_ready: bool,
    pub backbuffer_tex: Option<ID3D11Texture2D>,
    pub backbuffer_rtv: Option<ID3D11RenderTargetView>,
    pub backbuffer_d2d: Option<ID2D1Bitmap1>,
    /// Per-texture view cache for the flip-model swap chain's alternating back buffers
    /// (keyed by raw texture pointer so each buffer allocates its views only once).
    backbuffer_cache: Vec<(usize, ID3D11Texture2D, ID3D11RenderTargetView, ID2D1Bitmap1)>,

    pub d2d_factory: ID2D1Factory1,
    pub d2d_device: ID2D1Device,
    pub d2d_dc: ID2D1DeviceContext,
    pub dwrite: IDWriteFactory,

    pub pool: BackdropPool,

    // Pipelines & state objects
    vs_fullscreen: ID3D11VertexShader,
    ps_blur: ID3D11PixelShader,
    ps_copy: ID3D11PixelShader,
    ps_lens: ID3D11PixelShader,
    ps_stroke: ID3D11PixelShader,
    ps_shadow: ID3D11PixelShader,
    ps_auto_contrast: ID3D11PixelShader,
    ps_top_pyramid: ID3D11PixelShader,
    ps_sidebar_pyramid: ID3D11PixelShader,
    ps_glass_union: ID3D11PixelShader,
    ps_bloom_union: ID3D11PixelShader,
    ps_shadow_union: ID3D11PixelShader,
    ps_ambient_mesh: ID3D11PixelShader,

    sampler_linear: ID3D11SamplerState,
    rasterizer: ID3D11RasterizerState,
    /// Scissor-enabled twin of `rasterizer`, bound by every backbuffer D3D draw while a clip
    /// is active (`ScissorEnable: true`, same fill/cull as `rasterizer`).
    rasterizer_scissor: ID3D11RasterizerState,
    blend_opaque: ID3D11BlendState,
    blend_premul: ID3D11BlendState,
    blend_additive: ID3D11BlendState,

    cb_blur: ID3D11Buffer,
    cb_lens: ID3D11Buffer,
    cb_stroke: ID3D11Buffer,
    cb_shadow: ID3D11Buffer,
    cb_auto_contrast: ID3D11Buffer,
    cb_top_pyramid: ID3D11Buffer,
    cb_union: ID3D11Buffer,
    cb_ambient_mesh: ID3D11Buffer,

    pub width: u32,
    pub height: u32,
    pub dpi: f32,
    pub dpi_scale: f32,
    /// Verbatim AppleGlass-17 highlight & side-darkening parameters shared across all in-app glass.
    pub apple_edge: AppleGlassEdgeParams,
    /// Verbatim Smooth-U Liquid Glass optical parameters shared across all in-app glass & sidebar.
    pub smooth_liquid: crate::smooth_liquid::Liquid,
    /// Dedicated frost blur (dp, 0..=24) for the docked sidebar `GpuLens` (default 18.0 dp).
    pub sidebar_frost_dp: f32,
    /// When `true` (default), all in-app glass uses Smooth-U's `meniscusDeflect` + `aberrateSample`.
    pub use_smooth_optics: bool,
    /// Monotonic frame clock (seconds) set by `glass-view` for continuous 60fps GPU shaders & spin.
    frame_time_s: Cell<f32>,
    /// Tracks the currently recording Direct2D target so components cannot silently
    /// steal an in-progress page recording.
    d2d_phase: D2dPhaseState,
    /// Active backbuffer clip in logical dp (`None` = unclipped). Applies to every D3D draw
    /// that targets the backbuffer (via the scissor rasterizer) and to every Direct2D
    /// session opened on the backbuffer (via `PushAxisAlignedClip`). Offscreen targets
    /// (`pool.page`, `pool.mask`, ...) are never clipped by it.
    clip: Cell<Option<Rect>>,
    /// Set to `true` if `swapchain.Present` returns `DXGI_ERROR_DEVICE_REMOVED` or
    /// `DXGI_ERROR_DEVICE_RESET`, signalling the host to recreate `GlassEngine`.
    device_lost: Cell<bool>,
    /// Saved clips for nested [`GlassEngine::push_clip`] / [`GlassEngine::pop_clip`] pairs.
    clip_stack: RefCell<Vec<Option<Rect>>>,
    /// `true` while the active outermost Direct2D session pushed the clip onto `d2d_dc`.
    d2d_clip_pushed: Cell<bool>,
    /// `true` when the active top blur pyramid was built from `pool.combined` (backbuffer snapshot)
    /// rather than `pool.page`, so level 4 (`t4`) stays consistent with the blurred levels.
    top_pyr_from_combined: Cell<bool>,
    /// Monotonic generation bumped whenever `pool.page` is recorded or resized, used to skip
    /// redundant full-res `blur_pass` work within a frame (or across unchanged page frames).
    page_gen: Cell<u64>,
    /// Cached `(page_gen, radius_bits, sat_bits)` currently residing in `pool.blur_b`.
    blur_b_cache: Cell<Option<(u64, u32, u32)>>,
    /// Cached `(page_gen, radius_bits, sat_bits)` currently residing in `pool.role_tmp`.
    role_tmp_cache: Cell<Option<(u64, u32, u32)>>,
    /// Alias-safe solid color brush cache keyed by exact RGBA float bits (bounded to 256).
    brush_cache: RefCell<HashMap<[u32; 4], ID2D1SolidColorBrush>>,
    /// DirectWrite `IDWriteTextFormat` cache keyed by exact typography + alignment tuple (bounded to 128).
    text_format_cache: RefCell<HashMap<TextFormatKey, windows::Win32::Graphics::DirectWrite::IDWriteTextFormat>>,
    /// DirectWrite ellipsis trimming sign cache keyed by exact `TextFormatKey` (bounded to 128).
    ellipsis_sign_cache: RefCell<HashMap<TextFormatKey, windows::Win32::Graphics::DirectWrite::IDWriteInlineObject>>,
    /// Reusable Direct2D `ID2D1Layer` pool (avoids per-clip / per-fade COM layer allocations).
    layer_pool: RefCell<Vec<ID2D1Layer>>,
    /// Active layers pushed by `push_opacity_layer` (returned to `layer_pool` on `pop_opacity_layer`).
    opacity_layers: RefCell<Vec<ID2D1Layer>>,
    /// Cached base `IDWriteTextFormat` factory inputs (avoids repeated `HSTRING` allocs).
    font_family: HSTRING,
    font_locale: HSTRING,
}

impl GlassEngine {
    pub fn new(hwnd: HWND, width: u32, height: u32, dpi: f32) -> Result<Self> {
        let width = width.max(1);
        let height = height.max(1);
        let dpi = dpi.max(72.0);
        let dpi_scale = dpi / 96.0;

        let feature_levels = [D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0];
        let mut device: Option<ID3D11Device> = None;
        let mut ctx: Option<ID3D11DeviceContext> = None;
        unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                windows::Win32::Foundation::HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&feature_levels),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut ctx),
            )?;
        }
        let d3d_device = device.unwrap();
        let d3d_ctx = ctx.unwrap();

        let dxgi_device: IDXGIDevice = d3d_device.cast()?;
        let adapter = unsafe { dxgi_device.GetAdapter()? };
        let factory: IDXGIFactory2 = unsafe { adapter.GetParent()? };

        let sc_desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: width,
            Height: height,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            Stereo: false.into(),
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            Flags: 0,
        };
        let swapchain =
            unsafe { factory.CreateSwapChainForComposition(&d3d_device, &sc_desc, None)? };

        // Bind swapchain via Windows.UI.Composition verbatim like `Smooth-U`'s `Glass::Liquid`:
        // - Bottom layer: independent `SmoothGlass` (`GpuLens` + own `IDXGISwapChain1`, `Present(0, 0)`)
        //   sampling a full-monitor `Bitmap` patched incrementally via `LiquidGpu::patch`!
        // - Top layer: D3D11 swapchain visual with transparent sidebar & opaque content/inspector.
        crate::smooth_liquid::ensure_dispatcher_queue()?;
        let compositor = Compositor::new()?;
        let desktop_interop: ICompositorDesktopInterop = compositor.cast()?;
        let comp_target = unsafe { desktop_interop.CreateDesktopWindowTarget(hwnd, true)? };
        let comp_root = compositor.CreateContainerVisual()?;
        comp_root.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
        comp_target.SetRoot(&comp_root)?;

        let sidebar_glass = SmoothGlass::new(&compositor, (width as f32, height as f32))
            .map_err(|e| {
                eprintln!("SmoothGlass::new (sidebar) failed: {e:?}");
                e
            })
            .ok();

        let comp_interop: ICompositorInterop = compositor.cast()?;
        let surface = unsafe { comp_interop.CreateCompositionSurfaceForSwapChain(&swapchain)? };
        let sc_brush = compositor.CreateSurfaceBrushWithSurface(&surface)?;
        sc_brush.SetStretch(CompositionStretch::Fill)?;
        let swapchain_visual = compositor.CreateSpriteVisual()?;
        swapchain_visual.SetBrush(&sc_brush)?;
        swapchain_visual.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;

        let children = comp_root.Children()?;
        if let Some(sg) = sidebar_glass.as_ref() {
            children.InsertAtTop(&sg.root)?;
        }
        children.InsertAtTop(&swapchain_visual)?;

        let d2d_factory: ID2D1Factory1 =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
        let d2d_device = unsafe { d2d_factory.CreateDevice(&dxgi_device)? };
        let d2d_dc = unsafe { d2d_device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)? };
        unsafe {
            d2d_dc.SetDpi(dpi, dpi);
            d2d_dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }

        let dwrite: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };

        // Use symmetric natural grayscale rendering (zero ClearType fringing, zero grid-fitted
        // stem jumping during smooth subpixel scrolling) while keeping the display's native gamma.
        if let Ok(def_params) = unsafe { dwrite.CreateRenderingParams() } {
            let gamma = unsafe { def_params.GetGamma() };
            let contrast = unsafe { def_params.GetEnhancedContrast() };
            if let Ok(smooth_params) = unsafe {
                dwrite.CreateCustomRenderingParams(
                    gamma,
                    contrast,
                    0.0,
                    windows::Win32::Graphics::DirectWrite::DWRITE_PIXEL_GEOMETRY_FLAT,
                    windows::Win32::Graphics::DirectWrite::DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC,
                )
            } {
                unsafe { d2d_dc.SetTextRenderingParams(Some(&smooth_params)) };
            }
        }

        // Compile all HLSL shaders
        let vs_blob = compile_shader(shaders::FULLSCREEN_VS, "main", "vs_5_0")?;
        let ps_blur_blob = compile_shader(shaders::BLUR_VIBRANCY_PS, "main", "ps_5_0")?;
        let ps_copy_blob = compile_shader(shaders::COPY_BLIT_PS, "main", "ps_5_0")?;
        let lens_src = shaders::liquid_lens_ps();
        let ps_lens_blob = compile_shader(&lens_src, "main", "ps_5_0")?;
        let stroke_src = shaders::bloom_stroke_ps();
        let ps_stroke_blob = compile_shader(&stroke_src, "main", "ps_5_0")?;
        let shadow_src = shaders::shadow_sdf_ps();
        let ps_shadow_blob = compile_shader(&shadow_src, "main", "ps_5_0")?;
        let ps_ac_blob = compile_shader(shaders::AUTO_CONTRAST_PS, "main", "ps_5_0")?;
        let ps_pyr_blob = compile_shader(shaders::TOP_BLUR_PYRAMID_PS, "main", "ps_5_0")?;
        let ps_spyr_blob = compile_shader(shaders::SIDEBAR_PYRAMID_PS, "main", "ps_5_0")?;
        let union_src = shaders::glass_union_ps();
        let ps_union_blob = compile_shader(&union_src, "main", "ps_5_0")?;
        let bloom_union_src = shaders::bloom_union_ps();
        let ps_bloom_union_blob = compile_shader(&bloom_union_src, "main", "ps_5_0")?;
        let shadow_union_src = shaders::shadow_union_ps();
        let ps_shadow_union_blob = compile_shader(&shadow_union_src, "main", "ps_5_0")?;
        let ps_ambient_mesh_blob = compile_shader(shaders::AMBIENT_MESH_PS, "main", "ps_5_0")?;

        let blob_slice = |b: &ID3DBlob| unsafe {
            std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize())
        };

        let mut vs_fullscreen = None;
        unsafe {
            d3d_device.CreateVertexShader(blob_slice(&vs_blob), None, Some(&mut vs_fullscreen))?
        };
        let mut ps_blur = None;
        unsafe {
            d3d_device.CreatePixelShader(blob_slice(&ps_blur_blob), None, Some(&mut ps_blur))?
        };
        let mut ps_copy = None;
        unsafe {
            d3d_device.CreatePixelShader(blob_slice(&ps_copy_blob), None, Some(&mut ps_copy))?
        };
        let mut ps_lens = None;
        unsafe {
            d3d_device.CreatePixelShader(blob_slice(&ps_lens_blob), None, Some(&mut ps_lens))?
        };
        let mut ps_stroke = None;
        unsafe {
            d3d_device.CreatePixelShader(blob_slice(&ps_stroke_blob), None, Some(&mut ps_stroke))?
        };
        let mut ps_shadow = None;
        unsafe {
            d3d_device.CreatePixelShader(blob_slice(&ps_shadow_blob), None, Some(&mut ps_shadow))?
        };
        let mut ps_auto_contrast = None;
        unsafe {
            d3d_device.CreatePixelShader(
                blob_slice(&ps_ac_blob),
                None,
                Some(&mut ps_auto_contrast),
            )?
        };
        let mut ps_top_pyramid = None;
        unsafe {
            d3d_device.CreatePixelShader(
                blob_slice(&ps_pyr_blob),
                None,
                Some(&mut ps_top_pyramid),
            )?
        };
        let mut ps_sidebar_pyramid = None;
        unsafe {
            d3d_device.CreatePixelShader(
                blob_slice(&ps_spyr_blob),
                None,
                Some(&mut ps_sidebar_pyramid),
            )?
        };
        let mut ps_glass_union = None;
        unsafe {
            d3d_device.CreatePixelShader(
                blob_slice(&ps_union_blob),
                None,
                Some(&mut ps_glass_union),
            )?
        };
        let mut ps_bloom_union = None;
        unsafe {
            d3d_device.CreatePixelShader(
                blob_slice(&ps_bloom_union_blob),
                None,
                Some(&mut ps_bloom_union),
            )?
        };
        let mut ps_shadow_union = None;
        unsafe {
            d3d_device.CreatePixelShader(
                blob_slice(&ps_shadow_union_blob),
                None,
                Some(&mut ps_shadow_union),
            )?
        };

        // Linear clamp sampler
        let samp_desc = D3D11_SAMPLER_DESC {
            Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
            MipLODBias: 0.0,
            MaxAnisotropy: 1,
            ComparisonFunc: D3D11_COMPARISON_ALWAYS,
            BorderColor: [0.0; 4],
            MinLOD: 0.0,
            MaxLOD: f32::MAX,
        };
        let mut sampler_linear = None;
        unsafe { d3d_device.CreateSamplerState(&samp_desc, Some(&mut sampler_linear))? };

        let rast_desc = D3D11_RASTERIZER_DESC {
            FillMode: D3D11_FILL_SOLID,
            CullMode: D3D11_CULL_NONE,
            FrontCounterClockwise: false.into(),
            DepthBias: 0,
            DepthBiasClamp: 0.0,
            SlopeScaledDepthBias: 0.0,
            DepthClipEnable: true.into(),
            ScissorEnable: false.into(),
            MultisampleEnable: false.into(),
            AntialiasedLineEnable: false.into(),
        };
        let mut rasterizer = None;
        unsafe { d3d_device.CreateRasterizerState(&rast_desc, Some(&mut rasterizer))? };
        // Scissor-enabled twin used whenever a backbuffer clip is active.
        let rast_desc_scissor = D3D11_RASTERIZER_DESC {
            ScissorEnable: true.into(),
            ..rast_desc
        };
        let mut rasterizer_scissor = None;
        unsafe {
            d3d_device.CreateRasterizerState(&rast_desc_scissor, Some(&mut rasterizer_scissor))?
        };

        let make_blend = |enable: bool, src, dst, src_a, dst_a| -> Result<ID3D11BlendState> {
            let mut desc = D3D11_BLEND_DESC::default();
            desc.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: enable.into(),
                SrcBlend: src,
                DestBlend: dst,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: src_a,
                DestBlendAlpha: dst_a,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            let mut bs = None;
            unsafe { d3d_device.CreateBlendState(&desc, Some(&mut bs))? };
            Ok(bs.unwrap())
        };

        let blend_opaque = make_blend(
            false,
            D3D11_BLEND_ONE,
            D3D11_BLEND_ONE,
            D3D11_BLEND_ONE,
            D3D11_BLEND_ONE,
        )?;
        let blend_premul = make_blend(
            true,
            D3D11_BLEND_ONE,
            D3D11_BLEND_INV_SRC_ALPHA,
            D3D11_BLEND_ONE,
            D3D11_BLEND_INV_SRC_ALPHA,
        )?;
        let blend_additive = make_blend(
            true,
            D3D11_BLEND_ONE,
            D3D11_BLEND_ONE,
            D3D11_BLEND_ONE,
            D3D11_BLEND_INV_SRC_ALPHA,
        )?;

        let mut ps_ambient_mesh = None;
        unsafe {
            d3d_device.CreatePixelShader(
                blob_slice(&ps_ambient_mesh_blob),
                None,
                Some(&mut ps_ambient_mesh),
            )?
        };
        let cb_blur = create_cb::<BlurCB>(&d3d_device)?;
        let cb_lens = create_cb::<GlassLensCB>(&d3d_device)?;
        let cb_stroke = create_cb::<BloomStrokeCB>(&d3d_device)?;
        let cb_shadow = create_cb::<ShadowCB>(&d3d_device)?;
        let cb_auto_contrast = create_cb::<AutoContrastCB>(&d3d_device)?;
        let cb_top_pyramid = create_cb::<TopPyramidCB>(&d3d_device)?;
        let cb_union = create_cb::<GlassUnionCB>(&d3d_device)?;
        let cb_ambient_mesh = create_cb::<AmbientMeshCB>(&d3d_device)?;

        let pool = BackdropPool::create(&d3d_device, &d2d_dc, width, height, dpi)?;

        let mut engine = Self {
            d3d_device,
            d3d_ctx,
            swapchain,
            _compositor: compositor,
            _comp_target: comp_target,
            _comp_root: comp_root,
            sidebar_glass,
            sidebar_wall: None,
            sidebar_mon_origin: (0, 0),
            sidebar_mon_size: (0, 0),
            _swapchain_visual: swapchain_visual,
            sidebar_liquid_ready: false,
            backbuffer_tex: None,
            backbuffer_rtv: None,
            backbuffer_d2d: None,
            backbuffer_cache: Vec::new(),
            d2d_factory,
            d2d_device,
            d2d_dc,
            dwrite,
            pool,
            vs_fullscreen: vs_fullscreen.unwrap(),
            ps_blur: ps_blur.unwrap(),
            ps_copy: ps_copy.unwrap(),
            ps_lens: ps_lens.unwrap(),
            ps_stroke: ps_stroke.unwrap(),
            ps_shadow: ps_shadow.unwrap(),
            ps_auto_contrast: ps_auto_contrast.unwrap(),
            ps_top_pyramid: ps_top_pyramid.unwrap(),
            ps_sidebar_pyramid: ps_sidebar_pyramid.unwrap(),
            ps_glass_union: ps_glass_union.unwrap(),
            ps_bloom_union: ps_bloom_union.unwrap(),
            ps_shadow_union: ps_shadow_union.unwrap(),
            ps_ambient_mesh: ps_ambient_mesh.unwrap(),
            sampler_linear: sampler_linear.unwrap(),
            rasterizer: rasterizer.unwrap(),
            rasterizer_scissor: rasterizer_scissor.unwrap(),
            blend_opaque,
            blend_premul,
            blend_additive,
            cb_blur,
            cb_lens,
            cb_stroke,
            cb_shadow,
            cb_auto_contrast,
            cb_top_pyramid,
            cb_union,
            cb_ambient_mesh,
            width,
            height,
            dpi,
            dpi_scale,
            apple_edge: AppleGlassEdgeParams::default(),
            smooth_liquid: crate::smooth_liquid::Liquid::default(),
            sidebar_frost_dp: LiquidGlassTokens::SIDEBAR_LOCKED_FROST_DP,
            use_smooth_optics: true,
            frame_time_s: Cell::new(0.0),
            d2d_phase: D2dPhaseState::default(),
            clip: Cell::new(None),
            device_lost: Cell::new(false),
            clip_stack: RefCell::new(Vec::new()),
            d2d_clip_pushed: Cell::new(false),
            top_pyr_from_combined: Cell::new(false),
            page_gen: Cell::new(1),
            blur_b_cache: Cell::new(None),
            role_tmp_cache: Cell::new(None),
            brush_cache: RefCell::new(HashMap::new()),
            text_format_cache: RefCell::new(HashMap::new()),
            ellipsis_sign_cache: RefCell::new(HashMap::new()),
            layer_pool: RefCell::new(Vec::new()),
            opacity_layers: RefCell::new(Vec::new()),
            font_family: HSTRING::from("Microsoft YaHei UI"),
            font_locale: HSTRING::from("zh-CN"),
        };
        engine.create_backbuffer_views()?;
        Ok(engine)
    }

    fn make_backbuffer_views(
        &self,
        tex: &ID3D11Texture2D,
    ) -> Result<(ID3D11RenderTargetView, ID2D1Bitmap1)> {
        let mut rtv: Option<ID3D11RenderTargetView> = None;
        unsafe {
            self.d3d_device
                .CreateRenderTargetView(tex, None, Some(&mut rtv))?
        };
        let surface: IDXGISurface = tex.cast()?;
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: self.dpi,
            dpiY: self.dpi,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        let d2d_bmp = unsafe {
            self.d2d_dc
                .CreateBitmapFromDxgiSurface(&surface, Some(&props))?
        };
        Ok((rtv.unwrap(), d2d_bmp))
    }

    fn create_backbuffer_views(&mut self) -> Result<()> {
        let tex: ID3D11Texture2D = unsafe { self.swapchain.GetBuffer(0)? };
        let (rtv, d2d_bmp) = self.make_backbuffer_views(&tex)?;
        self.backbuffer_tex = Some(tex);
        self.backbuffer_rtv = Some(rtv);
        self.backbuffer_d2d = Some(d2d_bmp);
        Ok(())
    }

    /// Flip-model swap chains rotate their buffers on every `Present`, so `GetBuffer(0)` must be
    /// re-acquired afterwards. Without this the cached RTV / D2D bitmap would keep pointing at the
    /// buffer currently on screen (mid-draw snapshots = tearing/blank content while animating).
    /// Views are cached per texture, so the two alternating buffers allocate only once.
    fn rebind_backbuffer(&mut self) {
        let Ok(tex) = (unsafe { self.swapchain.GetBuffer::<ID3D11Texture2D>(0) }) else {
            return;
        };
        let ptr = tex.as_raw() as usize;
        if self.backbuffer_tex.as_ref().map(|t| t.as_raw() as usize) == Some(ptr) {
            return;
        }
        if let Some((_, t, rtv, d2d)) = self.backbuffer_cache.iter().find(|(p, ..)| *p == ptr) {
            self.backbuffer_tex = Some(t.clone());
            self.backbuffer_rtv = Some(rtv.clone());
            self.backbuffer_d2d = Some(d2d.clone());
        } else if let Ok((rtv, d2d)) = self.make_backbuffer_views(&tex) {
            self.backbuffer_tex = Some(tex.clone());
            self.backbuffer_rtv = Some(rtv.clone());
            self.backbuffer_d2d = Some(d2d.clone());
            self.backbuffer_cache.push((ptr, tex, rtv, d2d));
        }
    }

    pub fn resize(&mut self, width: u32, height: u32, dpi: f32) -> Result<()> {
        let width = width.max(1);
        let height = height.max(1);
        let dpi = dpi.max(72.0);
        if width == self.width && height == self.height && (dpi - self.dpi).abs() < 0.1 {
            return Ok(());
        }
        assert!(
            self.d2d_phase.active.get().is_none(),
            "resize() called while a Direct2D layer is recording"
        );
        unsafe {
            self.d2d_dc.SetTarget(None);
            self.d3d_ctx.OMSetRenderTargets(None, None);
            self.d3d_ctx.Flush();
        }
        self.backbuffer_d2d = None;
        self.backbuffer_rtv = None;
        self.backbuffer_tex = None;
        self.backbuffer_cache.clear();
        unsafe {
            self.swapchain.ResizeBuffers(
                2,
                width,
                height,
                DXGI_FORMAT_B8G8R8A8_UNORM,
                DXGI_SWAP_CHAIN_FLAG(0),
            )?;
        }
        self.width = width;
        self.height = height;
        self.dpi = dpi;
        self.dpi_scale = dpi / 96.0;
        unsafe { self.d2d_dc.SetDpi(dpi, dpi) };
        self.create_backbuffer_views()?;
        self.pool = BackdropPool::create(&self.d3d_device, &self.d2d_dc, width, height, dpi)?;
        self.page_gen.set(self.page_gen.get().wrapping_add(1));
        self.blur_b_cache.set(None);
        self.role_tmp_cache.set(None);
        Ok(())
    }

    /// Creates (or returns a cached) Direct2D solid color brush from our platform-agnostic `ColorF`.
    /// Keyed by exact RGBA bits so callers holding two different-color brushes simultaneously never alias.
    #[inline]
    pub fn brush(&self, c: ColorF) -> Result<ID2D1SolidColorBrush> {
        let key = [
            f32_cache_bits(c.r),
            f32_cache_bits(c.g),
            f32_cache_bits(c.b),
            f32_cache_bits(c.a),
        ];
        if let Some(b) = self.brush_cache.borrow().get(&key) {
            return Ok(b.clone());
        }
        let b = unsafe {
            self.d2d_dc.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: c.r,
                    g: c.g,
                    b: c.b,
                    a: c.a,
                },
                None,
            )?
        };
        let mut cache = self.brush_cache.borrow_mut();
        if cache.len() >= 256 {
            cache.clear();
        }
        cache.insert(key, b.clone());
        Ok(b)
    }

    #[inline]
    pub fn clear_rtv(&self, rtv: &ID3D11RenderTargetView, rgba: [f32; 4]) {
        unsafe { self.d3d_ctx.ClearRenderTargetView(rtv, &rgba) };
    }

    fn bind_fullscreen_base(
        &self,
        target: &ID3D11RenderTargetView,
        w: u32,
        h: u32,
        blend: &ID3D11BlendState,
    ) {
        let vp = D3D11_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: w as f32,
            Height: h as f32,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };
        unsafe {
            self.d2d_dc.SetTarget(None);
            self.d3d_ctx
                .IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            self.d3d_ctx.IASetInputLayout(None);
            self.d3d_ctx.VSSetShader(&self.vs_fullscreen, None);
            // Backbuffer draws honor the active clip (scissor); offscreen passes and an
            // unclipped backbuffer use the plain scissor-disabled rasterizer.
            self.apply_rasterizer_for_target(target);
            self.d3d_ctx.RSSetViewports(Some(&[vp]));
            self.d3d_ctx
                .PSSetSamplers(0, Some(&[Some(self.sampler_linear.clone())]));
            self.d3d_ctx.OMSetBlendState(blend, None, 0xFFFF_FFFF);
            self.d3d_ctx
                .OMSetRenderTargets(Some(&[Some(target.clone())]), None);
        }
    }

    /// Binds fullscreen pipeline state directly with the hardware scissor restricted to
    /// `region_dp ∩ active clip` (avoids the plain -> scissor -> plain rasterizer thrash).
    /// Returns `false` if the resulting scissor rect is empty.
    #[inline]
    fn bind_fullscreen_scissored(
        &self,
        target: &ID3D11RenderTargetView,
        w: u32,
        h: u32,
        blend: &ID3D11BlendState,
        region_dp: Rect,
    ) -> bool {
        let sc = scissor_for_region(
            region_dp,
            self.clip.get(),
            self.dpi_scale,
            self.width,
            self.height,
        );
        if sc.right <= sc.left || sc.bottom <= sc.top {
            return false;
        }
        let vp = D3D11_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: w as f32,
            Height: h as f32,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };
        unsafe {
            self.d2d_dc.SetTarget(None);
            self.d3d_ctx
                .IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            self.d3d_ctx.IASetInputLayout(None);
            self.d3d_ctx.VSSetShader(&self.vs_fullscreen, None);
            self.d3d_ctx.RSSetState(&self.rasterizer_scissor);
            self.d3d_ctx.RSSetScissorRects(Some(&[sc]));
            self.d3d_ctx.RSSetViewports(Some(&[vp]));
            self.d3d_ctx
                .PSSetSamplers(0, Some(&[Some(self.sampler_linear.clone())]));
            self.d3d_ctx.OMSetBlendState(blend, None, 0xFFFF_FFFF);
            self.d3d_ctx
                .OMSetRenderTargets(Some(&[Some(target.clone())]), None);
        }
        true
    }

    /// Updates only the backbuffer scissor rectangle while the scissor-enabled rasterizer is
    /// already bound. Returns `false` if the intersection is empty.
    #[inline]
    fn set_backbuffer_scissor(&self, region_dp: Rect) -> bool {
        let sc = scissor_for_region(
            region_dp,
            self.clip.get(),
            self.dpi_scale,
            self.width,
            self.height,
        );
        if sc.right <= sc.left || sc.bottom <= sc.top {
            return false;
        }
        unsafe {
            self.d3d_ctx.RSSetScissorRects(Some(&[sc]));
        }
        true
    }

    /// Returns `true` when `target` is the swap-chain backbuffer render target view.
    fn is_backbuffer_target(&self, target: &ID3D11RenderTargetView) -> bool {
        self.backbuffer_rtv
            .as_ref()
            .map(|rtv| rtv.as_raw() == target.as_raw())
            .unwrap_or(false)
    }

    /// Binds the rasterizer state (and scissor rect) that matches the active clip for a draw
    /// into `target`: scissor-enabled with the clip rect for backbuffer draws while clipped,
    /// plain scissor-disabled otherwise. Call before every D3D draw to the backbuffer.
    fn apply_rasterizer_for_target(&self, target: &ID3D11RenderTargetView) {
        let scissor = target_scissor(
            self.is_backbuffer_target(target),
            self.clip.get(),
            self.dpi_scale,
            self.width,
            self.height,
        );
        unsafe {
            match scissor {
                Some(sc) => {
                    self.d3d_ctx.RSSetState(&self.rasterizer_scissor);
                    self.d3d_ctx.RSSetScissorRects(Some(&[sc]));
                }
                None => {
                    self.d3d_ctx.RSSetState(&self.rasterizer);
                }
            }
        }
    }

    fn unbind_srvs(&self) {
        let nulls: [Option<ID3D11ShaderResourceView>; 5] = [None, None, None, None, None];
        unsafe { self.d3d_ctx.PSSetShaderResources(0, Some(&nulls)) };
    }

    // ------------------------------------------------------------------ clip stack

    /// Current backbuffer clip in logical dp (`None` = unclipped).
    ///
    /// While a clip is set, every D3D draw that targets the swap-chain backbuffer is
    /// rasterized through a scissor rect, and every Direct2D session opened on the
    /// backbuffer (`begin_d2d(None, ..)`) gets a matching `PushAxisAlignedClip` so raw
    /// text / icons / shapes are clipped too. Offscreen targets (`pool.page`, `pool.mask`,
    /// blur intermediates) are never affected.
    #[inline]
    pub fn clip(&self) -> Option<Rect> {
        self.clip.get()
    }

    /// Replaces the backbuffer clip (`None` clears it). Nested scopes should prefer
    /// [`Self::with_clip`] / [`Self::push_clip`] so the previous clip is restored.
    pub fn set_clip(&self, clip: Option<Rect>) {
        self.clip.set(clip);
    }

    /// Pushes `clip` intersected with the current clip (an empty intersection stays
    /// clipped-to-nothing, never unclipped). Pair with [`Self::pop_clip`].
    pub fn push_clip(&self, clip: Option<Rect>) {
        let current = self.clip.get();
        self.clip_stack.borrow_mut().push(current);
        self.clip.set(clip_intersect(current, clip));
    }

    /// Restores the clip saved by the matching [`Self::push_clip`]. Extra pops are ignored.
    pub fn pop_clip(&self) {
        if let Some(prev) = self.clip_stack.borrow_mut().pop() {
            self.clip.set(prev);
        }
    }

    /// Runs `f` with `clip` intersected into the current clip and restores the previous
    /// clip afterwards (also when `f` unwinds).
    pub fn with_clip<R>(&self, clip: Option<Rect>, f: impl FnOnce() -> R) -> R {
        struct ClipGuard<'a>(&'a GlassEngine);
        impl Drop for ClipGuard<'_> {
            fn drop(&mut self) {
                self.0.pop_clip();
            }
        }
        self.push_clip(clip);
        let _guard = ClipGuard(self);
        f()
    }

    /// Drops every saved clip and clears the active clip (call at frame boundaries).
    pub fn clear_clips(&self) {
        self.clip_stack.borrow_mut().clear();
        self.clip.set(None);
    }

    /// Begins a Direct2D drawing session on an offscreen `GpuTarget` (or backbuffer if `None`).
    ///
    /// # Panics
    /// Panics when another layer is still recording, or when `end_d2d()` is mismatched.
    /// This is intentional: silently switching targets while a page layer is being
    /// recorded corrupts the whole layer and was the root cause of misplaced content.
    #[track_caller]
    pub fn begin_d2d(&self, target: Option<&GpuTarget>, clear: Option<[f32; 4]>) {
        let layer = D2dLayer::of(target);
        let opens_session = match self.d2d_phase.begin(layer) {
            Ok(opens_session) => opens_session,
            Err(message) => panic!("{message}"),
        };
        if !opens_session {
            // Nested backbuffer overlay: the outer session already owns the target and clip.
            return;
        }
        // Recording into `pool.page` invalidates any cached blurs derived from the previous page.
        if let Some(t) = target {
            if t.texture.as_raw() == self.pool.page.texture.as_raw() {
                self.page_gen.set(self.page_gen.get().wrapping_add(1));
                self.blur_b_cache.set(None);
                self.role_tmp_cache.set(None);
            }
        }
        unsafe {
            self.unbind_srvs();
            self.d3d_ctx.OMSetRenderTargets(None, None);
            let bmp = match target {
                Some(t) => t.d2d_target.clone(),
                None => self.backbuffer_d2d.clone().unwrap(),
            };
            self.d2d_dc.SetTarget(&bmp);
            self.d2d_dc.BeginDraw();
            if let Some(rgba) = clear {
                self.d2d_dc.Clear(Some(&D2D1_COLOR_F {
                    r: rgba[0],
                    g: rgba[1],
                    b: rgba[2],
                    a: rgba[3],
                }));
            }
            // Backbuffer recordings inherit the active clip as a Direct2D axis-aligned
            // clip, so raw primitives *and* component-internal text/icons are clipped to
            // the same rectangle as the D3D scissor used by the glass passes. Offscreen
            // targets (page / mask / blur) are never clipped.
            self.d2d_clip_pushed.set(false);
            if target.is_none() {
                if let Some(clip) = self.clip.get() {
                    let rc = clip_to_d2d(clip, self.dpi_scale, self.width, self.height);
                    self.d2d_dc
                        .PushAxisAlignedClip(&rc, D2D1_ANTIALIAS_MODE_ALIASED);
                    self.d2d_clip_pushed.set(true);
                }
            }
        }
    }

    /// Ends the current Direct2D session. Panics when no matching session is active.
    #[track_caller]
    pub fn end_d2d(&self) {
        // A nested backbuffer begin/end pair only adjusts the depth; the outermost pair
        // owns the real D2D BeginDraw/EndDraw and target teardown.
        let closes_session = match self.d2d_phase.end() {
            Ok(closes_session) => closes_session,
            Err(message) => panic!("{message}"),
        };
        if !closes_session {
            return;
        }
        unsafe {
            // Pop the clip pushed by `begin_d2d` *before* EndDraw (clip/layer state must be
            // balanced inside the BeginDraw/EndDraw pair).
            if self.d2d_clip_pushed.replace(false) {
                self.d2d_dc.PopAxisAlignedClip();
            }
            let _ = self.d2d_dc.EndDraw(None, None);
            self.d2d_dc.SetTarget(None);
        }
    }

    /// Returns the layer currently being recorded, if any.
    #[inline]
    pub fn active_d2d_layer(&self) -> Option<D2dLayer> {
        self.d2d_phase.active.get()
    }

    /// Monotonic generation of `pool.page` (bumped on every `begin_d2d(Some(&pool.page), ..)`,
    /// `blur_pass(..., &pool.page, ...)`, or `resize`). Callers can compare this alongside their
    /// own backdrop/sidebar key to skip re-recording an unchanged page layer across frames.
    #[inline]
    pub fn page_gen(&self) -> u64 {
        self.page_gen.get()
    }

    /// Acquires a reusable Direct2D `ID2D1Layer` from the engine pool (creating one only if the
    /// pool is empty). Pair with [`Self::release_layer`] after `PopLayer`.
    #[inline]
    pub fn acquire_layer(&self) -> Result<ID2D1Layer> {
        if let Some(layer) = self.layer_pool.borrow_mut().pop() {
            return Ok(layer);
        }
        unsafe { self.d2d_dc.CreateLayer(None) }
    }

    /// Returns a popped Direct2D `ID2D1Layer` to the engine pool (capped at 16 entries).
    #[inline]
    pub fn release_layer(&self, layer: ID2D1Layer) {
        let mut pool = self.layer_pool.borrow_mut();
        if pool.len() < 16 {
            pool.push(layer);
        }
    }

    /// Returns `true` while an offscreen (page/mask/blur) layer is recording.
    #[inline]
    pub fn is_offscreen_recording(&self) -> bool {
        self.d2d_phase.active.get() == Some(D2dLayer::Offscreen)
    }

    /// Pushes a hardware-accelerated Direct2D opacity layer (`0.0..=1.0`) for true
    /// group fade-in / fade-out without double-blending overlapping elements.
    /// Returns `true` if a layer was pushed (pair with `pop_opacity_layer`).
    pub fn push_opacity_layer(&self, opacity: f32) -> bool {
        let op = opacity.clamp(0.0, 1.0);
        if op >= 0.999 {
            return false;
        }
        let Ok(layer) = self.acquire_layer() else {
            return false;
        };
        unsafe {
            let params = windows::Win32::Graphics::Direct2D::D2D1_LAYER_PARAMETERS1 {
                contentBounds: windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F {
                    left: f32::NEG_INFINITY,
                    top: f32::NEG_INFINITY,
                    right: f32::INFINITY,
                    bottom: f32::INFINITY,
                },
                geometricMask: std::mem::ManuallyDrop::new(None),
                maskAntialiasMode:
                    windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: windows_numerics::Matrix3x2::identity(),
                opacity: op,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: windows::Win32::Graphics::Direct2D::D2D1_LAYER_OPTIONS1_NONE,
            };
            self.d2d_dc.PushLayer(&params, Some(&layer));
        }
        self.opacity_layers.borrow_mut().push(layer);
        true
    }

    pub fn pop_opacity_layer(&self, pushed: bool) {
        if pushed {
            unsafe {
                self.d2d_dc.PopLayer();
            }
            if let Some(layer) = self.opacity_layers.borrow_mut().pop() {
                self.release_layer(layer);
            }
        }
    }

    /// Runs separable Gaussian blur + optional vibrancy saturation boost from `src` into `dst`.
    /// Uses `scratch` for the horizontal intermediate pass.
    ///
    /// # Panics
    /// Panics when any Direct2D recording is still active (`active_d2d_layer().is_some()`),
    /// whether it targets the backbuffer or an offscreen layer. `blur_pass` switches the D3D
    /// render target and unbinds D2D, so an open recording would be silently corrupted.
    /// Finish the recording with `end_d2d()` before calling this.
    #[track_caller]
    pub fn blur_pass(
        &self,
        src: &GpuTarget,
        scratch: &GpuTarget,
        dst: &GpuTarget,
        radius_px: f32,
        saturation: f32,
    ) {
        assert!(
            self.active_d2d_layer().is_none(),
            "{}",
            blur_phase_error(self.active_d2d_layer()).unwrap_or_default()
        );
        let page_ptr = self.pool.page.texture.as_raw();
        let blur_b_ptr = self.pool.blur_b.texture.as_raw();
        let role_ptr = self.pool.role_tmp.texture.as_raw();
        let src_is_page = src.texture.as_raw() == page_ptr;
        let dst_ptr = dst.texture.as_raw();
        let dst_is_blur_b = dst_ptr == blur_b_ptr;
        let dst_is_role = dst_ptr == role_ptr;
        let cur_gen = self.page_gen.get();
        let key = (cur_gen, f32_cache_bits(radius_px), f32_cache_bits(saturation));

        if dst_ptr == page_ptr {
            self.page_gen.set(cur_gen.wrapping_add(1));
            self.blur_b_cache.set(None);
            self.role_tmp_cache.set(None);
        } else if src_is_page && dst_is_blur_b {
            if self.blur_b_cache.get() == Some(key) {
                return;
            }
            // Reuse sibling `role_tmp` via a pure GPU copy if it holds the exact same blur.
            if self.role_tmp_cache.get() == Some(key) {
                self.unbind_srvs();
                unsafe {
                    self.d2d_dc.SetTarget(None);
                    self.d3d_ctx.OMSetRenderTargets(None, None);
                    self.d3d_ctx.CopyResource(&dst.texture, &self.pool.role_tmp.texture);
                }
                self.blur_b_cache.set(Some(key));
                return;
            }
        } else if src_is_page && dst_is_role {
            if self.role_tmp_cache.get() == Some(key) {
                return;
            }
            // Reuse sibling `blur_b` via a pure GPU copy if it holds the exact same blur.
            if self.blur_b_cache.get() == Some(key) {
                self.unbind_srvs();
                unsafe {
                    self.d2d_dc.SetTarget(None);
                    self.d3d_ctx.OMSetRenderTargets(None, None);
                    self.d3d_ctx.CopyResource(&dst.texture, &self.pool.blur_b.texture);
                }
                self.role_tmp_cache.set(Some(key));
                return;
            }
        }

        self.blur_pass_raw(src, scratch, dst, radius_px, saturation, None, None);

        if dst_is_blur_b {
            self.blur_b_cache.set(if src_is_page { Some(key) } else { None });
        } else if dst_is_role {
            self.role_tmp_cache.set(if src_is_page { Some(key) } else { None });
        }
    }

    /// Copies the current swap-chain backbuffer into `pool.combined` (pure GPU `CopyResource`)
    /// so layered overlays (`FullScreenCover`, `Sheet`, `Alert`, `Popover`) can sample and blur
    /// the real composited pixels directly beneath them instead of the base `pool.page`.
    /// Returns `false` when there is no backbuffer (headless tests).
    #[track_caller]
    pub fn snapshot_backbuffer_to_combined(&self) -> bool {
        assert!(
            self.active_d2d_layer().is_none(),
            "{}",
            blur_phase_error(self.active_d2d_layer()).unwrap_or_default()
        );
        let Some(bb) = self.backbuffer_tex.as_ref() else {
            return false;
        };
        self.unbind_srvs();
        unsafe {
            self.d2d_dc.SetTarget(None);
            self.d3d_ctx.OMSetRenderTargets(None, None);
            self.d3d_ctx
                .CopyResource(&self.pool.combined.texture, bb);
        }
        true
    }

    /// Copies only `region_dp` (+ exact refraction & separable Gaussian tap halo) from the
    /// current swap-chain backbuffer into `pool.combined`, and blurs only that sub-region into
    /// `pool.role_tmp`. Avoids a full-screen copy + blur while dragging tiny `Toggle`/`Slider`
    /// liquid-glass knobs.
    #[track_caller]
    pub fn blur_backbuffer_region_to_role(
        &self,
        region_dp: Rect,
        refract_pad_dp: f32,
        radius_px: f32,
        saturation: f32,
    ) -> bool {
        assert!(
            self.active_d2d_layer().is_none(),
            "{}",
            blur_phase_error(self.active_d2d_layer()).unwrap_or_default()
        );
        let Some(bb) = self.backbuffer_tex.as_ref() else {
            return false;
        };
        let s = self.dpi_scale;
        let w = self.width as i32;
        let h = self.height as i32;
        let out_rect = expanded_dp(region_dp, refract_pad_dp.max(0.0) + 2.0);
        let ox0 = (out_rect.x * s).floor().clamp(0.0, w as f32) as i32;
        let oy0 = (out_rect.y * s).floor().clamp(0.0, h as f32) as i32;
        let ox1 = (out_rect.right() * s).ceil().clamp(0.0, w as f32) as i32;
        let oy1 = (out_rect.bottom() * s).ceil().clamp(0.0, h as f32) as i32;
        if ox1 <= ox0 || oy1 <= oy0 {
            return false;
        }
        let halo = blur_halo_px(radius_px).ceil() as i32;
        let cx0 = (ox0 - halo).clamp(0, w);
        let cy0 = (oy0 - halo).clamp(0, h);
        let cx1 = (ox1 + halo).clamp(0, w);
        let cy1 = (oy1 + halo).clamp(0, h);

        self.unbind_srvs();
        unsafe {
            self.d2d_dc.SetTarget(None);
            self.d3d_ctx.OMSetRenderTargets(None, None);
            let bx = windows::Win32::Graphics::Direct3D11::D3D11_BOX {
                left: cx0 as u32,
                top: cy0 as u32,
                front: 0,
                right: cx1 as u32,
                bottom: cy1 as u32,
                back: 1,
            };
            self.d3d_ctx.CopySubresourceRegion(
                &self.pool.combined.texture,
                0,
                cx0 as u32,
                cy0 as u32,
                0,
                bb,
                0,
                Some(&bx),
            );
        }

        let src = &self.pool.combined;
        let scratch = &self.pool.blur_a;
        let dst = &self.pool.role_tmp;
        self.role_tmp_cache.set(None);

        let sigma = (radius_px * 0.65).max(0.0);
        let step = (sigma / 9.5).max(1.0);
        let sigma_eff = sigma / step;
        let taps = (sigma_eff * 2.5).ceil().clamp(0.0, 24.0);
        let out_sc = windows::Win32::Foundation::RECT {
            left: ox0,
            top: oy0,
            right: ox1,
            bottom: oy1,
        };
        let h_sc = windows::Win32::Foundation::RECT {
            left: ox0,
            top: cy0,
            right: ox1,
            bottom: cy1,
        };

        if sigma < 0.15 {
            let cb = BlurCB {
                dir_and_tex: [0.0, 0.0, 1.0 / dst.width as f32, 1.0 / dst.height as f32],
                params: [0.0, 0.0, saturation, 1.0],
            };
            upload_cb(&self.d3d_ctx, &self.cb_blur, &cb);
            self.bind_fullscreen_base(&dst.rtv, dst.width, dst.height, &self.blend_opaque);
            unsafe {
                self.d3d_ctx.RSSetState(&self.rasterizer_scissor);
                self.d3d_ctx.RSSetScissorRects(Some(&[out_sc]));
                self.d3d_ctx.PSSetShader(&self.ps_copy, None);
                self.d3d_ctx
                    .PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
                self.d3d_ctx
                    .PSSetShaderResources(0, Some(&[Some(src.srv.clone())]));
                self.d3d_ctx.Draw(3, 0);
                self.d3d_ctx.RSSetState(&self.rasterizer);
            }
            self.unbind_srvs();
            return true;
        }

        // Horizontal pass (rows [cy0, cy1), cols [ox0, ox1)).
        let cb_h = BlurCB {
            dir_and_tex: [step, 0.0, 1.0 / scratch.width as f32, 1.0 / scratch.height as f32],
            params: [sigma_eff, taps, 1.0, 1.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_blur, &cb_h);
        self.bind_fullscreen_base(&scratch.rtv, scratch.width, scratch.height, &self.blend_opaque);
        unsafe {
            self.d3d_ctx.RSSetState(&self.rasterizer_scissor);
            self.d3d_ctx.RSSetScissorRects(Some(&[h_sc]));
            self.d3d_ctx.PSSetShader(&self.ps_blur, None);
            self.d3d_ctx
                .PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
            self.d3d_ctx
                .PSSetShaderResources(0, Some(&[Some(src.srv.clone())]));
            self.d3d_ctx.Draw(3, 0);
            self.d3d_ctx.RSSetState(&self.rasterizer);
        }

        // Vertical pass (only [ox0, ox1) × [oy0, oy1)).
        let cb_v = BlurCB {
            dir_and_tex: [0.0, step, 1.0 / dst.width as f32, 1.0 / dst.height as f32],
            params: [sigma_eff, taps, saturation, 1.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_blur, &cb_v);
        self.unbind_srvs();
        self.bind_fullscreen_base(&dst.rtv, dst.width, dst.height, &self.blend_opaque);
        unsafe {
            self.d3d_ctx.RSSetState(&self.rasterizer_scissor);
            self.d3d_ctx.RSSetScissorRects(Some(&[out_sc]));
            self.d3d_ctx.PSSetShader(&self.ps_blur, None);
            self.d3d_ctx
                .PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
            self.d3d_ctx
                .PSSetShaderResources(0, Some(&[Some(scratch.srv.clone())]));
            self.d3d_ctx.Draw(3, 0);
            self.d3d_ctx.RSSetState(&self.rasterizer);
        }
        self.unbind_srvs();
        true
    }

    /// Executes separable Gaussian blur + optional vibrancy saturation from `src` into `dst`,
    /// optionally restricting the horizontal (`h_max_y`) and vertical (`v_max_y`) passes to
    /// `[0, max_y)` pixels in `scratch`/`dst` coordinates.
    #[allow(clippy::too_many_arguments)]
    fn blur_pass_raw(
        &self,
        src: &GpuTarget,
        scratch: &GpuTarget,
        dst: &GpuTarget,
        radius_px: f32,
        saturation: f32,
        h_max_y: Option<i32>,
        v_max_y: Option<i32>,
    ) {
        let sigma = (radius_px * 0.65).max(0.0);
        // Scale tap stride smoothly for wide blurs so ANY radius (0..40+ dp) stays continuous
        // on full-res targets without tap clamping or discrete half-res switching jumps.
        let step = (sigma / 9.5).max(1.0);
        let sigma_eff = sigma / step;
        let taps = (sigma_eff * 2.5).ceil().clamp(0.0, 24.0);
        let sw = scratch.width as f32;
        let sh = scratch.height as f32;
        let dw = dst.width as f32;
        let dh = dst.height as f32;

        if sigma < 0.15 {
            let cb = BlurCB {
                dir_and_tex: [0.0, 0.0, 1.0 / dw, 1.0 / dh],
                params: [0.0, 0.0, saturation, 1.0],
            };
            upload_cb(&self.d3d_ctx, &self.cb_blur, &cb);
            self.unbind_srvs();
            self.bind_fullscreen_base(&dst.rtv, dst.width, dst.height, &self.blend_opaque);
            unsafe {
                if let Some(my) = v_max_y {
                    let sc = windows::Win32::Foundation::RECT {
                        left: 0,
                        top: 0,
                        right: dst.width as i32,
                        bottom: my.clamp(0, dst.height as i32),
                    };
                    self.d3d_ctx.RSSetState(&self.rasterizer_scissor);
                    self.d3d_ctx.RSSetScissorRects(Some(&[sc]));
                }
                self.d3d_ctx.PSSetShader(&self.ps_copy, None);
                self.d3d_ctx
                    .PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
                self.d3d_ctx
                    .PSSetShaderResources(0, Some(&[Some(src.srv.clone())]));
                self.d3d_ctx.Draw(3, 0);
                if v_max_y.is_some() {
                    self.d3d_ctx.RSSetState(&self.rasterizer);
                }
            }
            self.unbind_srvs();
            return;
        }

        // Horizontal pass: src -> scratch (saturation applied on vertical pass only)
        let cb_h = BlurCB {
            dir_and_tex: [step, 0.0, 1.0 / sw, 1.0 / sh],
            params: [sigma_eff, taps, 1.0, 1.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_blur, &cb_h);
        self.unbind_srvs();
        self.bind_fullscreen_base(
            &scratch.rtv,
            scratch.width,
            scratch.height,
            &self.blend_opaque,
        );
        unsafe {
            if let Some(my) = h_max_y {
                let sc = windows::Win32::Foundation::RECT {
                    left: 0,
                    top: 0,
                    right: scratch.width as i32,
                    bottom: my.clamp(0, scratch.height as i32),
                };
                self.d3d_ctx.RSSetState(&self.rasterizer_scissor);
                self.d3d_ctx.RSSetScissorRects(Some(&[sc]));
            }
            self.d3d_ctx.PSSetShader(&self.ps_blur, None);
            self.d3d_ctx
                .PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
            self.d3d_ctx
                .PSSetShaderResources(0, Some(&[Some(src.srv.clone())]));
            self.d3d_ctx.Draw(3, 0);
            if h_max_y.is_some() {
                self.d3d_ctx.RSSetState(&self.rasterizer);
            }
        }

        // Vertical pass: scratch -> dst (applies vibrancy saturation boost once)
        let cb_v = BlurCB {
            dir_and_tex: [0.0, step, 1.0 / dw, 1.0 / dh],
            params: [sigma_eff, taps, saturation, 1.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_blur, &cb_v);
        self.unbind_srvs();
        self.bind_fullscreen_base(&dst.rtv, dst.width, dst.height, &self.blend_opaque);
        unsafe {
            if let Some(my) = v_max_y {
                let sc = windows::Win32::Foundation::RECT {
                    left: 0,
                    top: 0,
                    right: dst.width as i32,
                    bottom: my.clamp(0, dst.height as i32),
                };
                self.d3d_ctx.RSSetState(&self.rasterizer_scissor);
                self.d3d_ctx.RSSetScissorRects(Some(&[sc]));
            }
            self.d3d_ctx.PSSetShader(&self.ps_blur, None);
            self.d3d_ctx
                .PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
            self.d3d_ctx
                .PSSetShaderResources(0, Some(&[Some(scratch.srv.clone())]));
            self.d3d_ctx.Draw(3, 0);
            if v_max_y.is_some() {
                self.d3d_ctx.RSSetState(&self.rasterizer);
            }
        }
        self.unbind_srvs();
    }

    /// Initializes / resizes the full-monitor `Smooth-U` `Bitmap` backing the independent
    /// `sidebar_glass` (`GpuLens`) visual (verbatim `Glass::Liquid` architecture).
    pub fn ensure_sidebar_liquid_wall(
        &mut self,
        mon_origin: (i32, i32),
        mon_size: (i32, i32),
        dark: bool,
    ) {
        let (mw, mh) = (mon_size.0.max(4), mon_size.1.max(4));
        let same = self.sidebar_mon_origin == mon_origin
            && self.sidebar_mon_size == (mw, mh)
            && self.sidebar_wall.is_some();
        if same {
            return;
        }
        let fill = if dark { 28u8 } else { 236u8 };
        let wall = SmoothBitmap::new(
            mw as u32,
            mh as u32,
            vec![fill; mw as usize * mh as usize * 4],
        );
        self.sidebar_mon_origin = mon_origin;
        self.sidebar_mon_size = (mw, mh);
        self.sidebar_wall = Some(wall.clone());
        self.sidebar_liquid_ready = false;
        if let Some(sg) = self.sidebar_glass.as_ref() {
            let pal = SmoothPalette::liquid(dark, 0.50);
            if let Err(e) = sg.resize_overlay(mw as f32, mh as f32) {
                eprintln!("sidebar_glass resize_overlay failed: {e:?}");
            }
            if let Err(e) = sg.style(self.smooth_liquid, wall, self.dpi_scale, 0.0, &pal) {
                eprintln!("sidebar_glass style failed: {e:?}");
            }
            sg.set_apple_edge(self.apple_edge);
        }
    }

    /// Patches the sidebar's full-monitor GPU texture incrementally verbatim via `LiquidGpu::patch`
    /// and updates **ONLY** the independent `GpuLens` swapchain (zero main-window redraw!).
    pub fn patch_sidebar_liquid(&mut self, area: (i32, i32, i32, i32), bgra: &[u8]) -> bool {
        let Some(wall) = self.sidebar_wall.as_ref() else {
            return false;
        };
        if !crate::smooth_liquid::LiquidGpu::patch(wall, area, bgra) {
            return false;
        }
        self.sidebar_liquid_ready = true;
        if let Some(sg) = self.sidebar_glass.as_ref() {
            sg.update_wall(wall, Some(area));
            let _ = sg.tick(std::time::Instant::now());
        }
        true
    }

    /// Updates the independent `Smooth-U` `Glass::Liquid` sidebar lens position/shape/params
    /// directly in the DWM visual tree & `GpuLens` swapchain (**zero main-window redraw** on drag!).
    pub fn update_sidebar_liquid(
        &self,
        win_screen_origin: (i32, i32),
        rect_dp: Rect,
        visible: bool,
        dark: bool,
    ) {
        let Some(sg) = self.sidebar_glass.as_ref() else {
            return;
        };
        if !visible || !self.sidebar_liquid_ready || rect_dp.w < 2.0 || rect_dp.h < 2.0 {
            let _ = sg.hide();
            return;
        }
        let s = self.dpi_scale;
        let ox = win_screen_origin.0 - self.sidebar_mon_origin.0;
        let oy = win_screen_origin.1 - self.sidebar_mon_origin.1;
        let _ = sg.root.SetOffset(Vector3 {
            X: -(ox as f32),
            Y: -(oy as f32),
            Z: 0.0,
        });
        let shape = SmoothShape {
            rect: Rect::new(
                ox as f32 + rect_dp.x * s,
                oy as f32 + rect_dp.y * s,
                rect_dp.w * s,
                rect_dp.h * s,
            ),
            radius: 0.0,
        };
        let mut liq: SmoothLiquid = self.smooth_liquid;
        liq.frost = self.sidebar_frost_dp.clamp(0.0, 24.0);
        let _ = dark;
        sg.tune(liq);
        // Full-height docked sidebar keeps flush edges without floating dark side bars on window border.
        let mut sb_edge = self.apple_edge;
        sb_edge.enabled = false;
        sg.set_apple_edge(sb_edge);
        let _ = sg.move_to(shape, None);
        if !sg.visible() {
            let _ = sg.show();
        }
        let _ = sg.tick(std::time::Instant::now());
    }

    /// Drops the sidebar `SmoothGlass` lens cleanly before `LiquidGpu::close()`.
    pub fn drop_sidebar_liquid(&mut self) {
        self.sidebar_glass = None;
        self.sidebar_wall = None;
        self.sidebar_liquid_ready = false;
    }

    /// Clears the swapchain backbuffer to `[r, g, b, a]` (use alpha=0 for Smooth-U `GpuLens` reveal).
    pub fn clear_backbuffer(&self, rgba: [f32; 4]) {
        if let Some(rtv) = &self.backbuffer_rtv {
            unsafe {
                self.d2d_dc.SetTarget(None);
                self.d3d_ctx.ClearRenderTargetView(rtv, &rgba);
            }
        }
    }

    /// Blits a sub-region of `src` (in logical dp) to the backbuffer — keeps left sidebar transparent for Acrylic!
    pub fn blit_region_to_backbuffer(&self, src: &GpuTarget, region_dp: Rect) {
        let s = self.dpi_scale;
        let x0 = (region_dp.x * s).round().max(0.0) as u32;
        let y0 = (region_dp.y * s).round().max(0.0) as u32;
        let x1 = (region_dp.right() * s).round().min(self.width as f32) as u32;
        let y1 = (region_dp.bottom() * s).round().min(self.height as f32) as u32;
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let bx = windows::Win32::Graphics::Direct3D11::D3D11_BOX {
            left: x0,
            top: y0,
            front: 0,
            right: x1,
            bottom: y1,
            back: 1,
        };
        unsafe {
            self.d2d_dc.SetTarget(None);
            self.unbind_srvs();
            self.d3d_ctx.CopySubresourceRegion(
                self.backbuffer_tex.as_ref().unwrap(),
                0,
                x0,
                y0,
                0,
                &src.texture,
                0,
                Some(&bx),
            );
        }
    }

    /// Blits a texture directly onto the backbuffer (or another RTV) with optional premul alpha blending.
    pub fn blit_to_backbuffer(&self, src: &GpuTarget, premul_blend: bool) {
        if !premul_blend
            && self.clip.get().is_none()
            && src.width == self.width
            && src.height == self.height
        {
            if let Some(bb) = self.backbuffer_tex.as_ref() {
                unsafe {
                    self.d2d_dc.SetTarget(None);
                    self.unbind_srvs();
                    self.d3d_ctx.CopyResource(bb, &src.texture);
                }
                return;
            }
        }
        let cb = BlurCB {
            dir_and_tex: [0.0; 4],
            params: [0.0, 0.0, 1.0, 1.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_blur, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        let blend = if premul_blend {
            &self.blend_premul
        } else {
            &self.blend_opaque
        };
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, blend);
        unsafe {
            self.d3d_ctx.PSSetShader(&self.ps_copy, None);
            self.d3d_ctx
                .PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
            self.d3d_ctx
                .PSSetShaderResources(0, Some(&[Some(src.srv.clone())]));
            self.d3d_ctx.Draw(3, 0);
        }
        self.unbind_srvs();
    }

    /// Builds the top progressive Gaussian blur pyramid (`[32, 18, 8, 2, 0] dp` x `radius_scale`)
    /// from `src`, which must be a full-size backbuffer-shaped target (BGRA8).
    ///
    /// When `band_bottom_dp` is `Some(y)`, only the rows needed to produce bit-exact pixels in
    /// `[0, y]` (plus exact separable Gaussian tap halos) are blurred. When `include_level3` is
    /// `false`, the full-res `pyr_2` level (unused by `TOP_BLUR_PYRAMID_PS`) is skipped.
    fn build_top_blur_pyramid_impl(
        &self,
        src: &GpuTarget,
        radius_scale: f32,
        band_bottom_dp: Option<f32>,
        include_level3: bool,
    ) {
        assert!(
            self.active_d2d_layer().is_none(),
            "{}",
            blur_phase_error(self.active_d2d_layer()).unwrap_or_default()
        );
        let k = radius_scale.clamp(0.25, 3.0);
        let s = self.dpi_scale;
        let r18 = 18.0 * s * 0.5 * k;
        let r32 = 24.0 * s * 0.5 * k;
        let r8 = 8.0 * s * k;
        let r2 = 2.0 * s * k;

        let (h18, v18, h32, v32, h8, v8, h2, v2) = if let Some(bot_dp) = band_bottom_dp {
            let full_bot = (bot_dp * s).ceil() as i32 + 2;
            let half_bot = (full_bot as f32 * 0.5).ceil() as i32 + 2;
            let halo_32 = blur_halo_px(r32).ceil() as i32;
            let halo_18 = blur_halo_px(r18).ceil() as i32;
            let halo_8 = blur_halo_px(r8).ceil() as i32;
            let halo_2 = blur_halo_px(r2).ceil() as i32;
            let pyr18_valid = half_bot + halo_32;
            (
                Some(pyr18_valid + halo_18),
                Some(pyr18_valid),
                Some(half_bot + halo_32),
                Some(half_bot),
                Some(full_bot + halo_8),
                Some(full_bot),
                Some(full_bot + halo_2),
                Some(full_bot),
            )
        } else {
            (None, None, None, None, None, None, None, None)
        };

        // Downsample source into half-res levels for crisp, fast 18 & 32 dp wide blurs.
        self.blur_pass_raw(
            src,
            &self.pool.pyr_tmp_a,
            &self.pool.pyr_18,
            r18,
            1.12,
            h18,
            v18,
        );
        self.blur_pass_raw(
            &self.pool.pyr_18,
            &self.pool.pyr_tmp_a,
            &self.pool.pyr_32,
            r32,
            1.0,
            h32,
            v32,
        );
        // Full-res crisp 8 dp level.
        self.blur_pass_raw(
            src,
            &self.pool.blur_a,
            &self.pool.pyr_8,
            r8,
            1.15,
            h8,
            v8,
        );
        if include_level3 {
            // Full-res crisp 2 dp level (used by `SIDEBAR_PYRAMID_PS`; unused by uniform top bar).
            self.blur_pass_raw(
                src,
                &self.pool.blur_a,
                &self.pool.pyr_2,
                r2,
                1.1,
                h2,
                v2,
            );
        }
    }

    /// Builds the 5-level top progressive Gaussian blur pyramid (`[32, 18, 8, 2, 0] dp` x `radius_scale`)
    /// from `src`, which must be a full-size backbuffer-shaped target (BGRA8).
    pub fn build_top_blur_pyramid_from(&self, src: &GpuTarget, radius_scale: f32) {
        self.build_top_blur_pyramid_impl(src, radius_scale, None, true);
    }

    /// Builds the top blur pyramid from the static page layer (`pool.page`: window background +
    /// app backdrop + docked sidebar). Used by the sidebar scroll-edge frost, whose rows live
    /// in the page layer.
    pub fn build_top_blur_pyramid(&self, radius_scale: f32) {
        self.top_pyr_from_combined.set(false);
        self.build_top_blur_pyramid_from(&self.pool.page, radius_scale);
    }

    /// Band-scoped variant of [`Self::build_top_blur_pyramid`] for a top-edge sidebar frost
    /// ending at `band_bottom_dp`, skipping rows strictly below the blur halo.
    pub fn build_top_blur_pyramid_band(&self, radius_scale: f32, band_bottom_dp: f32) {
        self.top_pyr_from_combined.set(false);
        self.build_top_blur_pyramid_impl(&self.pool.page, radius_scale, Some(band_bottom_dp), true);
    }

    /// Snapshots the current swap-chain backbuffer into `pool.combined` and builds the top blur
    /// pyramid from that snapshot. `.scroll_edge_blur()` uses this so the frost band blurs the
    /// content painted so far on the backbuffer (the scrolled page beneath the bar), not the
    /// static page backdrop. Returns `false` when there is no backbuffer (headless hosts).
    pub fn build_top_blur_pyramid_from_backbuffer(&self, radius_scale: f32) -> bool {
        let Some(bb) = self.backbuffer_tex.as_ref() else {
            return false;
        };
        self.unbind_srvs();
        unsafe {
            self.d2d_dc.SetTarget(None);
            self.d3d_ctx.OMSetRenderTargets(None, None);
            self.d3d_ctx.CopyResource(&self.pool.combined.texture, bb);
        }
        self.top_pyr_from_combined.set(true);
        self.build_top_blur_pyramid_impl(&self.pool.combined, radius_scale, None, false);
        true
    }

    /// Band-scoped variant of [`Self::build_top_blur_pyramid_from_backbuffer`] for a
    /// `.scroll_edge_blur()` bar ending at `band_bottom_dp`. Copies only the required top rows
    /// of the backbuffer, skips the unused `pyr_2` level, and scissors every blur pass to its
    /// exact tap halo.
    pub fn build_top_blur_pyramid_from_backbuffer_band(
        &self,
        radius_scale: f32,
        band_bottom_dp: f32,
    ) -> bool {
        let Some(bb) = self.backbuffer_tex.as_ref() else {
            return false;
        };
        let k = radius_scale.clamp(0.25, 3.0);
        let s = self.dpi_scale;
        let full_bot = (band_bottom_dp * s).ceil() as i32 + 2;
        let half_bot = (full_bot as f32 * 0.5).ceil() as i32 + 2;
        let halo_32 = blur_halo_px(24.0 * s * 0.5 * k).ceil() as i32;
        let halo_18 = blur_halo_px(18.0 * s * 0.5 * k).ceil() as i32;
        let halo_8 = blur_halo_px(8.0 * s * k).ceil() as i32;
        let copy_bottom = ((half_bot + halo_32 + halo_18 + 2) * 2)
            .max(full_bot + halo_8 + 2)
            .clamp(1, self.height as i32) as u32;

        self.unbind_srvs();
        unsafe {
            self.d2d_dc.SetTarget(None);
            self.d3d_ctx.OMSetRenderTargets(None, None);
            if copy_bottom >= self.height {
                self.d3d_ctx.CopyResource(&self.pool.combined.texture, bb);
            } else {
                let bx = windows::Win32::Graphics::Direct3D11::D3D11_BOX {
                    left: 0,
                    top: 0,
                    front: 0,
                    right: self.width,
                    bottom: copy_bottom,
                    back: 1,
                };
                self.d3d_ctx
                    .CopySubresourceRegion(&self.pool.combined.texture, 0, 0, 0, 0, bb, 0, Some(&bx));
            }
        }
        self.top_pyr_from_combined.set(true);
        self.build_top_blur_pyramid_impl(
            &self.pool.combined,
            radius_scale,
            Some(band_bottom_dp),
            false,
        );
        true
    }

    /// Composites the top progressive blur pyramid onto the backbuffer clipped strictly to `region_dp`.
    pub fn draw_top_blur_pyramid_in_rect(
        &self,
        region_dp: Rect,
        veil_height_dp: f32,
        scroll_strength: f32,
        tint: ColorF,
    ) {
        if scroll_strength <= 0.001 || region_dp.w <= 1.0 {
            return;
        }
        let s = self.dpi_scale;
        let cb = TopPyramidCB {
            params: [
                veil_height_dp * s,
                region_dp.y * s,
                self.height as f32,
                scroll_strength,
            ],
            flags: tint.to_array(),
        };
        upload_cb(&self.d3d_ctx, &self.cb_top_pyramid, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        let base_srv = if self.top_pyr_from_combined.get() {
            self.pool.combined.srv.clone()
        } else {
            self.pool.page.srv.clone()
        };
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
        // Pyramid region ∩ active backbuffer clip, in physical pixels.
        let sc = scissor_for_region(
            region_dp,
            self.clip.get(),
            self.dpi_scale,
            self.width,
            self.height,
        );
        unsafe {
            // Reuse the resident scissor rasterizer instead of creating a GPU state per call.
            self.d3d_ctx.RSSetState(&self.rasterizer_scissor);
            self.d3d_ctx.RSSetScissorRects(Some(&[sc]));
            self.d3d_ctx.PSSetShader(&self.ps_top_pyramid, None);
            self.d3d_ctx
                .PSSetConstantBuffers(0, Some(&[Some(self.cb_top_pyramid.clone())]));
            self.d3d_ctx.PSSetShaderResources(
                0,
                Some(&[
                    Some(self.pool.pyr_32.srv.clone()),
                    Some(self.pool.pyr_18.srv.clone()),
                    Some(self.pool.pyr_8.srv.clone()),
                    Some(self.pool.pyr_2.srv.clone()),
                    Some(base_srv),
                ]),
            );
            self.d3d_ctx.Draw(3, 0);
            // Restore the clip-aware state (plain rasterizer when unclipped).
            self.apply_rasterizer_for_target(rtv);
        }
        self.unbind_srvs();
    }

    /// Composites the 5-level progressive Gaussian blur pyramid strictly over the scrolled sidebar top edge.
    pub fn draw_sidebar_pyramid_in_rect(
        &self,
        region_dp: Rect,
        veil_height_dp: f32,
        scroll_strength: f32,
        tint: ColorF,
    ) {
        if scroll_strength <= 0.001 || region_dp.w <= 1.0 {
            return;
        }
        let s = self.dpi_scale;
        let cb = TopPyramidCB {
            params: [
                veil_height_dp * s,
                region_dp.y * s,
                self.height as f32,
                scroll_strength,
            ],
            flags: tint.to_array(),
        };
        upload_cb(&self.d3d_ctx, &self.cb_top_pyramid, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        let base_srv = if self.top_pyr_from_combined.get() {
            self.pool.combined.srv.clone()
        } else {
            self.pool.page.srv.clone()
        };
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
        // Pyramid region ∩ active backbuffer clip, in physical pixels.
        let sc = scissor_for_region(
            region_dp,
            self.clip.get(),
            self.dpi_scale,
            self.width,
            self.height,
        );
        unsafe {
            // Reuse the resident scissor rasterizer instead of creating a GPU state per call.
            self.d3d_ctx.RSSetState(&self.rasterizer_scissor);
            self.d3d_ctx.RSSetScissorRects(Some(&[sc]));
            self.d3d_ctx.PSSetShader(&self.ps_sidebar_pyramid, None);
            self.d3d_ctx
                .PSSetConstantBuffers(0, Some(&[Some(self.cb_top_pyramid.clone())]));
            self.d3d_ctx.PSSetShaderResources(
                0,
                Some(&[
                    Some(self.pool.pyr_32.srv.clone()),
                    Some(self.pool.pyr_18.srv.clone()),
                    Some(self.pool.pyr_8.srv.clone()),
                    Some(self.pool.pyr_2.srv.clone()),
                    Some(base_srv),
                ]),
            );
            self.d3d_ctx.Draw(3, 0);
            // Restore the clip-aware state (plain rasterizer when unclipped).
            self.apply_rasterizer_for_target(rtv);
        }
        self.unbind_srvs();
    }

    /// Composites the top progressive blur pyramid onto the backbuffer.
    pub fn draw_top_blur_pyramid(&self, veil_height_dp: f32, scroll_strength: f32, tint: ColorF) {
        if scroll_strength <= 0.001 {
            return;
        }
        let cb = TopPyramidCB {
            params: [
                veil_height_dp * self.dpi_scale,
                0.0,
                self.height as f32,
                scroll_strength,
            ],
            flags: tint.to_array(),
        };
        upload_cb(&self.d3d_ctx, &self.cb_top_pyramid, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        let base_srv = if self.top_pyr_from_combined.get() {
            self.pool.combined.srv.clone()
        } else {
            self.pool.page.srv.clone()
        };
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
        unsafe {
            self.d3d_ctx.PSSetShader(&self.ps_top_pyramid, None);
            self.d3d_ctx
                .PSSetConstantBuffers(0, Some(&[Some(self.cb_top_pyramid.clone())]));
            self.d3d_ctx.PSSetShaderResources(
                0,
                Some(&[
                    Some(self.pool.pyr_32.srv.clone()),
                    Some(self.pool.pyr_18.srv.clone()),
                    Some(self.pool.pyr_8.srv.clone()),
                    Some(self.pool.pyr_2.srv.clone()),
                    Some(base_srv),
                ]),
            );
            self.d3d_ctx.Draw(3, 0);
        }
        self.unbind_srvs();
    }

    /// Draws an analytical soft ambient drop shadow beneath a squircle glass panel.
    pub fn draw_shadow_dp(
        &self,
        rect_dp: Rect,
        radius_dp: f32,
        blur_dp: f32,
        offset_y_dp: f32,
        alpha: f32,
    ) {
        if alpha <= 0.001 {
            return;
        }
        let s = self.dpi_scale;
        let r_px = rect_dp.scale(s);
        // R8: a square shape is a perfect circle (radius = half side, no squircle smoothing),
        // so its ambient shadow is a circular halo, never a rounded-square one.
        let rad = corner_radius_for_shape(rect_dp, radius_dp) * s;
        let rad = rad.min(r_px.w.min(r_px.h) * 0.5);
        let smoothing = corner_smoothing_for(rect_dp);
        let cb = ShadowCB {
            rect: r_px.to_array(),
            corner_radii: [rad; 4],
            shadow: [blur_dp * s, 0.0, offset_y_dp * s, alpha.clamp(0.0, 1.0)],
            viewport: [self.width as f32, self.height as f32, smoothing, 0.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_shadow, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        let pad = blur_dp.max(1.0) * 2.4 + 2.0;
        let region = Rect::new(
            rect_dp.x - pad,
            rect_dp.y + offset_y_dp - pad,
            rect_dp.w + pad * 2.0,
            rect_dp.h + pad * 2.0,
        );
        self.unbind_srvs();
        if self.bind_fullscreen_scissored(rtv, self.width, self.height, &self.blend_premul, region)
        {
            unsafe {
                self.d3d_ctx.PSSetShader(&self.ps_shadow, None);
                self.d3d_ctx
                    .PSSetConstantBuffers(0, Some(&[Some(self.cb_shadow.clone())]));
                self.d3d_ctx.Draw(3, 0);
            }
            self.apply_rasterizer_for_target(rtv);
        }
    }

    /// Renders a fused SwiftUI 27 `GlassEffectContainer(spacing:)` liquid glass group
    /// using polynomial smooth-min (`smin`) across up to 4 rounded rects / capsules.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_glass_union_dp(
        &self,
        backdrop: &GpuTarget,
        shapes_dp: &[(Rect, f32)],
        smooth_k_dp: f32,
        glass: &ResolvedGlassSurface,
        is_dark: bool,
        appears_active: bool,
        show_shadow: bool,
        tint_override: Option<ColorF>,
    ) {
        self.draw_glass_union_dp_alpha(
            backdrop,
            shapes_dp,
            smooth_k_dp,
            glass,
            is_dark,
            appears_active,
            show_shadow,
            tint_override,
            1.0,
        );
    }

    /// Renders a fused SwiftUI 27 `GlassEffectContainer(spacing:)` liquid glass group
    /// with true premultiplied overall `opacity` (`0.0..=1.0`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_glass_union_dp_alpha(
        &self,
        backdrop: &GpuTarget,
        shapes_dp: &[(Rect, f32)],
        smooth_k_dp: f32,
        glass: &ResolvedGlassSurface,
        is_dark: bool,
        appears_active: bool,
        show_shadow: bool,
        tint_override: Option<ColorF>,
        opacity: f32,
    ) {
        let count = shapes_dp.len().min(4);
        let op = opacity.clamp(0.0, 1.0);
        if count == 0 || glass.is_identity || op <= 0.002 {
            return;
        }
        let s = self.dpi_scale;
        let mut rects = [[0.0_f32; 4]; 4];
        let mut radii = [0.0_f32; 4];
        for (i, (r, rad)) in shapes_dp.iter().take(4).enumerate() {
            let rp = r.scale(s);
            rects[i] = rp.to_array();
            // R8: square shapes resolve to a perfect circle; others clamp as before.
            radii[i] = corner_radius_for_shape(*r, *rad) * s;
            radii[i] = radii[i].min(rp.w.min(rp.h) * 0.5).max(0.0);
        }
        // A fused group of one square shape is a circle: drop the continuous squircle there.
        let union_smoothing = match shapes_dp.first() {
            Some((r, _)) if count == 1 => corner_smoothing_for(*r),
            _ => LiquidGlassTokens::CORNER_SMOOTHING,
        };

        let highlight_alpha = if appears_active {
            op
        } else {
            LiquidGlassTokens::INACTIVE_SPECULAR_FACTOR * op
        };
        let eff_stroke_alpha = if is_dark {
            (highlight_alpha * glass.dark_highlight_strength.clamp(0.0, 1.7)).clamp(0.0, 1.0)
        } else {
            highlight_alpha
        };
        let shadow_alpha = if show_shadow {
            LiquidGlassTokens::shadow_alpha(is_dark) * highlight_alpha
        } else {
            0.0
        };
        let tint = tint_override.unwrap_or_else(|| glass.resolve_tint(is_dark));

        let ae = self.apple_edge;
        let liq = self.smooth_liquid;
        let edge_alpha = if glass.has_edge() && ae.enabled {
            highlight_alpha
        } else {
            0.0
        };
        let (meta_h, meta_a) = if self.use_smooth_optics {
            let ref_half = radii[0].max(16.0 * s);
            let depth_px = (liq.depth * s).clamp(3.0_f32.min(ref_half), ref_half);
            let refr_amp = (liq.refraction / 100.0) * depth_px * 1.45;
            (depth_px, -refr_amp)
        } else {
            (
                glass.refraction_height_dp * s,
                -(glass.refraction_amount_dp * s),
            )
        };
        let cb = GlassUnionCB {
            rects,
            radii,
            meta: [count as f32, (smooth_k_dp * s).max(0.0), meta_h, meta_a],
            tex_info: [
                self.width as f32,
                self.height as f32,
                1.0 / self.width as f32,
                1.0 / self.height as f32,
            ],
            tint: tint.to_array(),
            stroke_params: [
                LiquidGlassTokens::STROKE_WIDTH_DP * s,
                eff_stroke_alpha,
                if is_dark { 1.0 } else { 0.0 },
                shadow_alpha,
            ],
            shadow_params: [
                LiquidGlassTokens::SHADOW_BLUR_RADIUS_DP * s,
                1.5 * s,
                union_smoothing,
                (liq.dispersion / 100.0) * 0.65,
            ],
            apple_edge0: [
                s,
                edge_alpha,
                ae.key_threshold(is_dark),
                if is_dark { 1.0 } else { 0.0 },
            ],
            apple_edge1: [
                ae.highlight_scale,
                ae.ring_scale,
                ae.color_bias(),
                ae.clear_fraction,
            ],
            apple_edge2: [
                ae.rim_scale,
                liq.light_angle.to_radians(),
                if ae.enabled { 1.0 } else { 0.0 },
                if self.use_smooth_optics { 1.0 } else { 0.0 },
            ],
            opacity: [op, 0.0, 0.0, 0.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_union, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        let (mut min_x, mut min_y, mut max_x, mut max_y) =
            (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for (r, _) in shapes_dp.iter().take(count) {
            min_x = min_x.min(r.x);
            min_y = min_y.min(r.y);
            max_x = max_x.max(r.right());
            max_y = max_y.max(r.bottom());
        }
        let union_bounds = Rect::new(min_x, min_y, (max_x - min_x).max(0.0), (max_y - min_y).max(0.0));
        let k_pad = smooth_k_dp.max(0.0) * 0.3 + 2.5;
        let lens_region = expanded_dp(union_bounds, k_pad);
        let want_shadow = show_shadow && shadow_alpha > 0.001;
        let s_region = if want_shadow {
            let s_pad = k_pad + LiquidGlassTokens::SHADOW_BLUR_RADIUS_DP.max(1.0) * 2.4;
            Rect::new(
                union_bounds.x - s_pad,
                union_bounds.y + 1.5 - s_pad,
                union_bounds.w + s_pad * 2.0,
                union_bounds.h + s_pad * 2.0,
            )
        } else {
            lens_region
        };

        // Bind fullscreen pipeline state once for both shadow and lens (shared premul blend).
        self.unbind_srvs();
        if self.bind_fullscreen_scissored(rtv, self.width, self.height, &self.blend_premul, s_region)
        {
            if want_shadow {
                unsafe {
                    self.d3d_ctx.PSSetShader(&self.ps_shadow_union, None);
                    self.d3d_ctx
                        .PSSetConstantBuffers(0, Some(&[Some(self.cb_union.clone())]));
                    self.d3d_ctx.Draw(3, 0);
                }
            }
            if !want_shadow || self.set_backbuffer_scissor(lens_region) {
                unsafe {
                    self.d3d_ctx.PSSetShader(&self.ps_glass_union, None);
                    self.d3d_ctx
                        .PSSetConstantBuffers(0, Some(&[Some(self.cb_union.clone())]));
                    self.d3d_ctx
                        .PSSetShaderResources(0, Some(&[Some(backdrop.srv.clone())]));
                    self.d3d_ctx.Draw(3, 0);
                }
                self.unbind_srvs();
            }
        }

        if glass.has_edge() && !ae.enabled {
            let bloom_region = expanded_dp(union_bounds, k_pad + LiquidGlassTokens::STROKE_WIDTH_DP);
            if self.bind_fullscreen_scissored(
                rtv,
                self.width,
                self.height,
                &self.blend_additive,
                bloom_region,
            ) {
                unsafe {
                    self.d3d_ctx.PSSetShader(&self.ps_bloom_union, None);
                    self.d3d_ctx
                        .PSSetConstantBuffers(0, Some(&[Some(self.cb_union.clone())]));
                    self.d3d_ctx.Draw(3, 0);
                }
            }
        }
        self.apply_rasterizer_for_target(rtv);
    }

    /// Draws a complete Liquid Glass surface over `backdrop_srv` (usually `pool.blur_b` or `pool.combined`):
    /// 1. Optional ambient soft shadow (`10 dp`)
    /// 2. SDF magnifying rim lens / 7-band chromatic dispersion + clean translucent tint
    /// 3. Dual-peak specular bloom stroke (`BlendMode.Plus`)
    pub fn draw_glass_dp(
        &self,
        backdrop: &GpuTarget,
        rect_dp: Rect,
        radius_dp: f32,
        glass: &ResolvedGlassSurface,
        is_dark: bool,
        appears_active: bool,
        show_shadow: bool,
        gravity: (f32, f32),
        tint_override: Option<ColorF>,
    ) {
        self.draw_glass_dp_alpha(
            backdrop,
            rect_dp,
            radius_dp,
            glass,
            is_dark,
            appears_active,
            show_shadow,
            gravity,
            tint_override,
            1.0,
        );
    }

    /// Draws a complete Liquid Glass surface with true premultiplied overall `opacity` (`0.0..=1.0`),
    /// fading shadow, refracted glass, tint, and specular rim smoothly together.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_glass_dp_alpha(
        &self,
        backdrop: &GpuTarget,
        rect_dp: Rect,
        radius_dp: f32,
        glass: &ResolvedGlassSurface,
        is_dark: bool,
        appears_active: bool,
        show_shadow: bool,
        gravity: (f32, f32),
        tint_override: Option<ColorF>,
        opacity: f32,
    ) {
        let op = opacity.clamp(0.0, 1.0);
        if glass.is_identity || rect_dp.w <= 0.5 || rect_dp.h <= 0.5 || op <= 0.002 {
            return;
        }
        let s = self.dpi_scale;
        let r_px = rect_dp.scale(s);
        let max_r = r_px.w.min(r_px.h) * 0.5;
        // R8 shape rule: a square glass surface is a perfect circle — radius forced to half
        // the side and the continuous squircle smoothing switched off, so the lens, tint,
        // specular bloom stroke and shadow all follow an exact circular arc.
        let circle = is_square(rect_dp);
        let radius_dp = corner_radius_for_shape(rect_dp, radius_dp);
        let smoothing = corner_smoothing_for(rect_dp);
        let rad = (radius_dp * s).min(max_r);

        let highlight_alpha = if appears_active {
            op
        } else {
            LiquidGlassTokens::INACTIVE_SPECULAR_FACTOR * op
        };

        if show_shadow {
            self.draw_shadow_dp(
                rect_dp,
                radius_dp,
                LiquidGlassTokens::SHADOW_BLUR_RADIUS_DP,
                1.5,
                LiquidGlassTokens::shadow_alpha(is_dark) * highlight_alpha,
            );
        }

        let tint = tint_override.unwrap_or_else(|| glass.resolve_tint(is_dark));
        let ae = self.apple_edge;
        let liq = self.smooth_liquid;
        let edge_alpha = if glass.has_edge() && ae.enabled {
            highlight_alpha
        } else {
            0.0
        };
        let (p_h, p_a, p_disp) = if self.use_smooth_optics && !glass.own_optics {
            let min_half = (r_px.w * 0.5).min(r_px.h * 0.5).max(1.0);
            let depth_px = (liq.depth * s).clamp(3.0_f32.min(min_half), min_half);
            let refr_amp = (liq.refraction / 100.0) * depth_px * 1.45;
            let disp_amp = ((liq.dispersion / 100.0) * 0.65).max(glass.chromatic_aberration * 0.65);
            (depth_px, -refr_amp, disp_amp)
        } else {
            (
                glass.refraction_height_dp * s,
                -(glass.refraction_amount_dp * s),
                glass.chromatic_aberration,
            )
        };
        let lens_cb = GlassLensCB {
            rect: r_px.to_array(),
            tex_info: [
                self.width as f32,
                self.height as f32,
                1.0 / self.width as f32,
                1.0 / self.height as f32,
            ],
            corner_radii: [rad; 4],
            params: [p_h, p_a, if glass.depth_effect { 1.0 } else { 0.0 }, p_disp],
            tint: tint.to_array(),
            apple_edge0: [
                s,
                edge_alpha,
                ae.key_threshold(is_dark),
                if is_dark { 1.0 } else { 0.0 },
            ],
            apple_edge1: [
                ae.highlight_scale,
                ae.ring_scale,
                ae.color_bias(),
                ae.clear_fraction,
            ],
            apple_edge2: [
                ae.rim_scale,
                liq.light_angle.to_radians(),
                if ae.enabled { 1.0 } else { 0.0 },
                if self.use_smooth_optics { 1.0 } else { 0.0 },
            ],
            // `opacity.y` = 1.0 tells the lens pass to evaluate the exact circular SDF
            // (square shapes) instead of the Apple continuous-corner / squircle field.
            opacity: [op, if circle { 1.0 } else { 0.0 }, 0.0, 0.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_lens, &lens_cb);

        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        let lens_region = expanded_dp(rect_dp, 2.5);
        self.unbind_srvs();
        if self.bind_fullscreen_scissored(
            rtv,
            self.width,
            self.height,
            &self.blend_premul,
            lens_region,
        ) {
            unsafe {
                self.d3d_ctx.PSSetShader(&self.ps_lens, None);
                self.d3d_ctx
                    .PSSetConstantBuffers(0, Some(&[Some(self.cb_lens.clone())]));
                self.d3d_ctx
                    .PSSetShaderResources(0, Some(&[Some(backdrop.srv.clone())]));
                self.d3d_ctx.Draw(3, 0);
            }
            self.unbind_srvs();
        }

        if glass.has_edge() && !ae.enabled {
            let stroke_cb = BloomStrokeCB::build(
                r_px.to_array(),
                [rad; 4],
                LiquidGlassTokens::STROKE_WIDTH_DP * s,
                highlight_alpha,
                is_dark,
                glass.dark_highlight_strength,
                glass.stroke_rotation_deg,
                gravity,
                (self.width as f32, self.height as f32),
                smoothing,
            );
            upload_cb(&self.d3d_ctx, &self.cb_stroke, &stroke_cb);
            let bloom_region = expanded_dp(rect_dp, LiquidGlassTokens::STROKE_WIDTH_DP + 2.5);
            if self.bind_fullscreen_scissored(
                rtv,
                self.width,
                self.height,
                &self.blend_additive,
                bloom_region,
            ) {
                unsafe {
                    self.d3d_ctx.PSSetShader(&self.ps_stroke, None);
                    self.d3d_ctx
                        .PSSetConstantBuffers(0, Some(&[Some(self.cb_stroke.clone())]));
                    self.d3d_ctx.Draw(3, 0);
                }
            }
        }
        self.apply_rasterizer_for_target(rtv);
    }

    /// Sets the current frame animation clock in seconds (driven by `glass-view`'s `Runtime::tick`).
    #[inline]
    pub fn set_frame_time(&self, secs: f32) {
        self.frame_time_s.set(if secs.is_finite() { secs } else { 0.0 });
    }

    /// Returns the current frame animation clock in seconds.
    #[inline]
    pub fn frame_time(&self) -> f32 {
        self.frame_time_s.get()
    }

    /// Draws a 60fps GPU-animated fluid ambient mesh backdrop (`0=fluid, 1=aurora, 2=vortex,
    /// 3=pulse, 4=prism`) with IGN dithering and zero CPU per-frame cost.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_ambient_mesh_dp(
        &self,
        rect_dp: Rect,
        phase_rad: f32,
        mode: u32,
        intensity: f32,
        opacity: f32,
        colors: [ColorF; 4],
    ) {
        let op = opacity.clamp(0.0, 1.0);
        if rect_dp.w <= 0.5 || rect_dp.h <= 0.5 || op <= 0.002 {
            return;
        }
        let Some(rtv) = self.backbuffer_rtv.as_ref() else {
            return;
        };
        let r_px = rect_dp.scale(self.dpi_scale);
        let cb = AmbientMeshCB {
            rect: r_px.to_array(),
            params: [phase_rad, mode as f32, intensity, op],
            c0: [colors[0].r, colors[0].g, colors[0].b, 0.0],
            c1: [colors[1].r, colors[1].g, colors[1].b, 0.0],
            c2: [colors[2].r, colors[2].g, colors[2].b, 0.0],
            c3: [colors[3].r, colors[3].g, colors[3].b, 0.42],
        };
        upload_cb(&self.d3d_ctx, &self.cb_ambient_mesh, &cb);
        self.unbind_srvs();
        if self.bind_fullscreen_scissored(
            rtv,
            self.width,
            self.height,
            &self.blend_premul,
            rect_dp,
        ) {
            unsafe {
                self.d3d_ctx.PSSetShader(&self.ps_ambient_mesh, None);
                self.d3d_ctx
                    .PSSetConstantBuffers(0, Some(&[Some(self.cb_ambient_mesh.clone())]));
                self.d3d_ctx.Draw(3, 0);
            }
        }
        self.apply_rasterizer_for_target(rtv);
    }

    /// Composites the glyph mask (`pool.mask`) onto the backbuffer using 9-tap disc GPU auto-contrast.
    /// Each element passes its own `sample_rect_dp` so sibling icons over light vs dark cards flip
    /// independently — zero CPU readback!
    pub fn composite_auto_contrast_dp(
        &self,
        backdrop: &GpuTarget,
        sample_rect_dp: Rect,
        glass_tint: ColorF,
        is_dark: bool,
        alpha: f32,
        per_pixel: bool,
    ) {
        let s = self.dpi_scale;
        let r_px = sample_rect_dp.scale(s);
        let cb = AutoContrastCB {
            sample_rect: r_px.to_array(),
            tex_info: [
                backdrop.width as f32,
                backdrop.height as f32,
                (backdrop.width as f32 - 0.5).max(0.5),
                (backdrop.height as f32 - 0.5).max(0.5),
            ],
            glass_tint: glass_tint.to_array(),
            flags: [
                alpha.clamp(0.0, 1.0),
                if is_dark { 1.0 } else { 0.0 },
                if per_pixel { 1.0 } else { 0.0 },
                s,
            ],
        };
        upload_cb(&self.d3d_ctx, &self.cb_auto_contrast, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        let region = expanded_dp(sample_rect_dp, 6.0);
        self.unbind_srvs();
        if self.bind_fullscreen_scissored(rtv, self.width, self.height, &self.blend_premul, region)
        {
            unsafe {
                self.d3d_ctx.PSSetShader(&self.ps_auto_contrast, None);
                self.d3d_ctx
                    .PSSetConstantBuffers(0, Some(&[Some(self.cb_auto_contrast.clone())]));
                self.d3d_ctx.PSSetShaderResources(
                    0,
                    Some(&[Some(backdrop.srv.clone()), Some(self.pool.mask.srv.clone())]),
                );
                self.d3d_ctx.Draw(3, 0);
            }
            self.unbind_srvs();
            self.apply_rasterizer_for_target(rtv);
        }
    }

    /// Presents the swapchain frame and re-binds the new back buffer.
    ///
    /// `vsync` selects `Present(1, 0)` (wait for vblank); `false` uses the non-blocking
    /// `Present(0, 0)` used by the demo's 120 Hz+ loop.
    ///
    /// Flip-model note: this swap chain uses `DXGI_SWAP_EFFECT_FLIP_DISCARD` with two buffers.
    /// `Present` hands the current buffer to the compositor and recycles the other one as the new
    /// backbuffer. `GetBuffer(0)` keeps the same COM identity while its backing slot rotates, so
    /// the frame just presented is no longer readable through `backbuffer_tex` from this point
    /// on. Capture a frame with [`Self::capture_png`] *before* calling `present`, or let
    /// [`Self::capture_after_present`] stage the frame and present it in one call.
    /// Whether `swapchain.Present` reported `DXGI_ERROR_DEVICE_REMOVED` / `DXGI_ERROR_DEVICE_RESET`.
    pub fn is_device_lost(&self) -> bool {
        self.device_lost.get()
    }

    pub fn present(&mut self, vsync: bool) {
        let hr = unsafe {
            self.swapchain
                .Present(if vsync { 1 } else { 0 }, DXGI_PRESENT(0))
        };
        if hr == DXGI_ERROR_DEVICE_REMOVED || hr == DXGI_ERROR_DEVICE_RESET {
            self.device_lost.set(true);
            eprintln!("GlassEngine: DXGI device lost during Present ({hr:?})");
            return;
        }
        self.rebind_backbuffer();
    }

    /// Creates a CPU-readable staging texture matching the swap-chain backbuffer.
    fn create_capture_staging(&self) -> Result<ID3D11Texture2D> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: self.width,
            Height: self.height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            MiscFlags: 0,
        };
        let mut staging: Option<ID3D11Texture2D> = None;
        unsafe {
            self.d3d_device
                .CreateTexture2D(&desc, None, Some(&mut staging))?
        };
        Ok(staging.unwrap())
    }

    /// Maps a staged backbuffer copy and writes it to `path` as a BGRA PNG.
    fn write_staged_png(&self, staging: &ID3D11Texture2D, path: impl AsRef<Path>) -> Result<()> {
        unsafe {
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.d3d_ctx
                .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let row_pitch = mapped.RowPitch as usize;
            let data = std::slice::from_raw_parts(
                mapped.pData as *const u8,
                row_pitch * self.height as usize,
            );
            let res = write_bgra_png(path, self.width, self.height, row_pitch, data);
            self.d3d_ctx.Unmap(staging, 0);
            res.map_err(|_| windows::core::Error::from_win32())?;
        }
        Ok(())
    }

    /// Captures must not run while Direct2D still owns the backbuffer: D2D batches its
    /// drawing until `EndDraw`, so the copied texture would miss the active layer.
    #[track_caller]
    fn assert_capture_allowed(&self, method: &str) {
        assert!(
            self.active_d2d_layer().is_none(),
            "{method}() called while a {:?} Direct2D recording is still active: call end_d2d() \
             before capturing the backbuffer.",
            self.active_d2d_layer().unwrap()
        );
    }

    /// Copies the current backbuffer into a staging texture and saves a PNG for art review.
    ///
    /// Call this after drawing the frame (and after `end_d2d()`), ideally **before**
    /// [`Self::present`]. The swap chain uses `DXGI_SWAP_EFFECT_FLIP_DISCARD`: `Present`
    /// recycles the drawn buffer into the next backbuffer and the just-presented frame is no
    /// longer readable through `GetBuffer(0)` afterwards. `capture_png` therefore always reads
    /// the current backbuffer (what was drawn since the last present). Calling it after
    /// `present` copies the recycled backbuffer (typically the previous frame; its contents are
    /// undefined after a flip-discard present), not the frame just presented. Hosts whose render
    /// function must end with `present` should use [`Self::capture_after_present`] instead.
    ///
    /// # Panics
    /// Panics when a Direct2D recording is still active; finish it with `end_d2d()` first.
    #[track_caller]
    pub fn capture_png(&self, path: impl AsRef<Path>) -> Result<()> {
        self.assert_capture_allowed("capture_png");
        // Never cache the presented texture: `backbuffer_tex` keeps its COM identity across
        // `Present` while the underlying slot swaps, so the freshest readable frame is the
        // current backbuffer, and only before it is handed to `Present`.
        let src = self.backbuffer_tex.as_ref().unwrap();
        let staging = self.create_capture_staging()?;
        unsafe { self.d3d_ctx.CopyResource(&staging, src) };
        self.write_staged_png(&staging, path)
    }

    /// Stages the current backbuffer, presents it with `present(vsync)` and saves that exact
    /// frame to `path`.
    ///
    /// This is the reliable "render → present → screenshot" call for the flip-model swap chain:
    /// the GPU copy into the staging texture is queued before `Present` recycles the buffer, so
    /// the PNG shows the frame that was just presented even after a single frame. The frame is
    /// always presented before the file is written; if writing fails the error is returned but
    /// the presentation has already happened.
    ///
    /// # Panics
    /// Panics when a Direct2D recording is still active; finish it with `end_d2d()` first.
    #[track_caller]
    pub fn capture_after_present(&mut self, path: impl AsRef<Path>, vsync: bool) -> Result<()> {
        self.assert_capture_allowed("capture_after_present");
        let staging = self.create_capture_staging()?;
        {
            let src = self.backbuffer_tex.as_ref().unwrap();
            unsafe { self.d3d_ctx.CopyResource(&staging, src) };
        }
        self.present(vsync);
        self.write_staged_png(&staging, path)
    }

    /// Helper to create a DirectWrite `IDWriteTextFormat` with Windows 11 native font stack.
    pub fn text_format(
        &self,
        size_dp: f32,
        weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
    ) -> Result<windows::Win32::Graphics::DirectWrite::IDWriteTextFormat> {
        unsafe {
            self.dwrite.CreateTextFormat(
                &self.font_family,
                None,
                weight,
                windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STYLE_NORMAL,
                windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH_NORMAL,
                size_dp,
                &self.font_locale,
            )
        }
    }

    /// Returns a cached immutable `IDWriteTextFormat` matching `(size_dp, weight, h_align, v_align, wrap)`.
    /// Callers must NOT mutate the returned format (each unique style tuple gets its own entry).
    pub fn text_format_cached(
        &self,
        size_dp: f32,
        weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
        h_align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
        v_align: windows::Win32::Graphics::DirectWrite::DWRITE_PARAGRAPH_ALIGNMENT,
        wrap: bool,
    ) -> Result<windows::Win32::Graphics::DirectWrite::IDWriteTextFormat> {
        let key = TextFormatKey {
            size_bits: f32_cache_bits(size_dp),
            weight: weight.0,
            h_align: h_align.0,
            v_align: v_align.0,
            wrap,
        };
        if let Some(fmt) = self.text_format_cache.borrow().get(&key) {
            return Ok(fmt.clone());
        }
        let fmt = self.text_format(size_dp, weight)?;
        unsafe {
            let _ = fmt.SetTextAlignment(h_align);
            let _ = fmt.SetParagraphAlignment(v_align);
            let _ = fmt.SetWordWrapping(if wrap {
                windows::Win32::Graphics::DirectWrite::DWRITE_WORD_WRAPPING_WRAP
            } else {
                windows::Win32::Graphics::DirectWrite::DWRITE_WORD_WRAPPING_NO_WRAP
            });
        }
        let mut cache = self.text_format_cache.borrow_mut();
        if cache.len() >= 128 {
            cache.clear();
        }
        cache.insert(key, fmt.clone());
        Ok(fmt)
    }

    /// Returns a cached immutable `IDWriteTextFormat` together with a cached ellipsis trimming
    /// sign (`IDWriteInlineObject`) for the exact same typography key.
    pub fn text_format_cached_with_ellipsis(
        &self,
        size_dp: f32,
        weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
        h_align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
        v_align: windows::Win32::Graphics::DirectWrite::DWRITE_PARAGRAPH_ALIGNMENT,
        wrap: bool,
        want_ellipsis: bool,
    ) -> Result<(
        windows::Win32::Graphics::DirectWrite::IDWriteTextFormat,
        Option<windows::Win32::Graphics::DirectWrite::IDWriteInlineObject>,
    )> {
        let fmt = self.text_format_cached(size_dp, weight, h_align, v_align, wrap)?;
        if !want_ellipsis {
            return Ok((fmt, None));
        }
        let key = TextFormatKey {
            size_bits: f32_cache_bits(size_dp),
            weight: weight.0,
            h_align: h_align.0,
            v_align: v_align.0,
            wrap,
        };
        if let Some(sign) = self.ellipsis_sign_cache.borrow().get(&key) {
            return Ok((fmt, Some(sign.clone())));
        }
        let sign = unsafe { self.dwrite.CreateEllipsisTrimmingSign(&fmt)? };
        let mut cache = self.ellipsis_sign_cache.borrow_mut();
        if cache.len() >= 128 {
            cache.clear();
        }
        cache.insert(key, sign.clone());
        Ok((fmt, Some(sign)))
    }

    /// Helper to create a DirectWrite `IDWriteTextLayout` for exact caret/selection measurement.
    pub fn text_layout(
        &self,
        text: &str,
        size_dp: f32,
        weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
        max_w: f32,
        max_h: f32,
    ) -> Result<windows::Win32::Graphics::DirectWrite::IDWriteTextLayout> {
        let fmt = self.text_format(size_dp, weight)?;
        let utf16: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            self.dwrite
                .CreateTextLayout(&utf16, &fmt, max_w.max(1.0), max_h.max(1.0))
        }
    }
}

#[cfg(test)]
mod phase_tests {
    use super::{blur_phase_error, D2dLayer, D2dPhaseState};

    #[test]
    fn offscreen_recording_rejects_nested_backbuffer_switch() {
        let state = D2dPhaseState::default();
        assert!(state.begin(D2dLayer::Offscreen).unwrap());
        let err = state.begin(D2dLayer::Backbuffer).unwrap_err();
        assert!(err.contains("render-phase violation"));
        assert!(err.contains("Offscreen"));
        // The failed switch must not corrupt the outer session.
        assert_eq!(state.active.get(), Some(D2dLayer::Offscreen));
        assert!(state.end().unwrap());
        assert_eq!(state.active.get(), None);
        assert!(state.begin(D2dLayer::Backbuffer).unwrap());
        assert!(state.end().unwrap());
    }

    #[test]
    fn unpaired_end_is_reported_and_nested_backbuffer_is_reference_counted() {
        let state = D2dPhaseState::default();
        assert!(state.end().is_err());
        assert!(state.begin(D2dLayer::Backbuffer).unwrap());
        // A nested glass child opens/closes its own D2D block without ending the outer one.
        assert!(!state.begin(D2dLayer::Backbuffer).unwrap());
        assert!(!state.end().unwrap());
        assert_eq!(state.active.get(), Some(D2dLayer::Backbuffer));
        // Auto-contrast masks cannot steal an in-progress backbuffer or page session.
        assert!(state.begin(D2dLayer::Offscreen).is_err());
        assert!(state.end().unwrap());
        assert_eq!(state.active.get(), None);
    }

    #[test]
    fn blur_pass_is_rejected_while_any_d2d_layer_is_recording() {
        assert!(blur_phase_error(None).is_none());

        let state = D2dPhaseState::default();
        assert!(state.begin(D2dLayer::Backbuffer).unwrap());
        let msg = blur_phase_error(state.active.get()).expect("active backbuffer must block blur");
        assert!(msg.contains("Backbuffer"));
        assert!(msg.contains("end_d2d() before blur_pass()"));
        // A rejected blur must not end or otherwise disturb the outer recording.
        assert_eq!(state.active.get(), Some(D2dLayer::Backbuffer));
        assert!(state.end().unwrap());

        assert!(state.begin(D2dLayer::Offscreen).unwrap());
        let msg =
            blur_phase_error(state.active.get()).expect("active offscreen layer must block blur");
        assert!(msg.contains("Offscreen"));
        assert!(msg.contains("end_d2d() before blur_pass()"));
        assert!(state.end().unwrap());
        assert!(blur_phase_error(state.active.get()).is_none());
    }
}

/// Pure clip-rect math behind [`GlassEngine::with_clip`] (no GPU needed).
#[cfg(test)]
mod clip_tests {
    use super::{clip_intersect, clip_to_d2d, clip_to_scissor, scissor_for_region, target_scissor};
    use glass_core::Rect;

    fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(x, y, w, h)
    }

    #[test]
    fn intersect_none_keeps_the_other_side_and_empty_stays_clipped() {
        assert_eq!(clip_intersect(None, None), None);
        assert_eq!(clip_intersect(Some(r(1.0, 2.0, 3.0, 4.0)), None), Some(r(1.0, 2.0, 3.0, 4.0)));
        assert_eq!(clip_intersect(None, Some(r(5.0, 6.0, 7.0, 8.0))), Some(r(5.0, 6.0, 7.0, 8.0)));
        // overlapping rects intersect
        assert_eq!(
            clip_intersect(Some(r(0.0, 0.0, 100.0, 100.0)), Some(r(50.0, 20.0, 100.0, 40.0))),
            Some(r(50.0, 20.0, 50.0, 40.0))
        );
        // fully disjoint -> Some(zero-area), never None ("clipped to nothing" != unclipped)
        let empty = clip_intersect(Some(r(0.0, 0.0, 10.0, 10.0)), Some(r(50.0, 50.0, 10.0, 10.0)));
        let empty = empty.expect("empty intersection must stay Some");
        assert_eq!((empty.w, empty.h), (0.0, 0.0));
        // once empty, further intersections stay empty (cannot become unclipped)
        let still = clip_intersect(Some(empty), Some(r(-100.0, -100.0, 500.0, 500.0))).unwrap();
        assert_eq!((still.w, still.h), (0.0, 0.0));
        // partially overlapping edges clamp to zero size, not negative
        let neg = clip_intersect(Some(r(0.0, 0.0, 10.0, 10.0)), Some(r(20.0, 0.0, 5.0, 10.0))).unwrap();
        assert_eq!((neg.w, neg.h), (0.0, 10.0));
    }

    #[test]
    fn scissor_rounds_outward_clamps_to_backbuffer_and_scales_by_dpi() {
        // 100% DPI, in-bounds rect: floor origin, ceil far edge.
        let s = clip_to_scissor(r(10.4, 20.6, 30.2, 9.4), 1.0, 200, 100);
        assert_eq!((s.left, s.top, s.right, s.bottom), (10, 20, 41, 30));
        // 150% DPI scales dp -> px.
        let s = clip_to_scissor(r(10.0, 10.0, 20.0, 10.0), 1.5, 800, 600);
        assert_eq!((s.left, s.top, s.right, s.bottom), (15, 15, 45, 30));
        // Negative origin clamps to 0; overflow clamps to the backbuffer size.
        let s = clip_to_scissor(r(-20.0, -5.0, 500.0, 500.0), 1.0, 200, 100);
        assert_eq!((s.left, s.top, s.right, s.bottom), (0, 0, 200, 100));
        // Zero-area clip -> zero-area scissor (draws nothing, still valid).
        let s = clip_to_scissor(r(50.0, 50.0, 0.0, 0.0), 1.0, 200, 100);
        assert_eq!((s.left, s.top, s.right, s.bottom), (50, 50, 50, 50));
        // Invalid DPI falls back to 1:1 instead of producing NaN/garbage.
        let s = clip_to_scissor(r(5.0, 5.0, 5.0, 5.0), 0.0, 100, 100);
        assert_eq!((s.left, s.top, s.right, s.bottom), (5, 5, 10, 10));
    }

    #[test]
    fn d2d_clip_is_dp_clamped_to_the_backbuffer_in_dips() {
        // 150% DPI, 300x150 px backbuffer == 200x100 dp.
        let c = clip_to_d2d(r(10.0, 20.0, 30.0, 40.0), 1.5, 300, 150);
        assert_eq!((c.left, c.top, c.right, c.bottom), (10.0, 20.0, 40.0, 60.0));
        // Rect spilling past the window clamps to the 200x100 dp viewport.
        let c = clip_to_d2d(r(150.0, 80.0, 100.0, 100.0), 1.5, 300, 150);
        assert_eq!((c.left, c.top, c.right, c.bottom), (150.0, 80.0, 200.0, 100.0));
        // Fully outside -> zero-area rect at the clamped edge (valid, clips everything).
        let c = clip_to_d2d(r(-50.0, -50.0, 10.0, 10.0), 1.0, 100, 100);
        assert_eq!((c.left, c.top, c.right, c.bottom), (0.0, 0.0, 0.0, 0.0));
        // right/bottom never fall below left/top (no inverted rect for Direct2D).
        let c = clip_to_d2d(r(300.0, 300.0, 10.0, 10.0), 1.0, 100, 100);
        assert_eq!((c.left, c.top, c.right, c.bottom), (100.0, 100.0, 100.0, 100.0));
    }

    /// Blur-pyramid composites (top / sidebar) used to bypass the clip stack with a
    /// per-call `CreateRasterizerState`. They now share the resident scissor rasterizer
    /// via `scissor_for_region`, and `apply_rasterizer_for_target` (driven by
    /// `target_scissor`) restores the clip afterwards. Pure-math regression for both.
    #[test]
    fn blur_pyramid_scissor_honors_clip_and_restore_keeps_it() {
        let region = r(0.0, 0.0, 400.0, 80.0);
        // No active clip: the pyramid region alone defines the scissor.
        let s = scissor_for_region(region, None, 1.0, 800, 600);
        assert_eq!((s.left, s.top, s.right, s.bottom), (0, 0, 400, 80));
        // Active clip smaller than the region: clip wins (previously bypassed).
        let clip = Some(r(60.0, 10.0, 100.0, 30.0));
        let s = scissor_for_region(region, clip, 1.0, 800, 600);
        assert_eq!((s.left, s.top, s.right, s.bottom), (60, 10, 160, 40));
        // Region smaller than the clip: region wins.
        let s = scissor_for_region(region, Some(r(-10.0, -10.0, 900.0, 900.0)), 1.0, 800, 600);
        assert_eq!((s.left, s.top, s.right, s.bottom), (0, 0, 400, 80));
        // Disjoint clip stays "clipped to nothing" (zero-area scissor, never unclipped).
        let s = scissor_for_region(region, Some(r(500.0, 200.0, 50.0, 50.0)), 1.0, 800, 600);
        assert_eq!((s.left, s.top, s.right, s.bottom), (500, 200, 500, 200));
        // After the pyramid draw, the restore step still applies the active clip:
        // clipped backbuffer -> clip scissor; unclipped backbuffer / offscreen -> plain state.
        let restored = target_scissor(true, clip, 1.0, 800, 600).expect("clipped backbuffer");
        assert_eq!(
            (restored.left, restored.top, restored.right, restored.bottom),
            (60, 10, 160, 40)
        );
        assert!(target_scissor(true, None, 1.0, 800, 600).is_none());
        assert!(target_scissor(false, clip, 1.0, 800, 600).is_none());
        // Region ∩ clip is computed in dp and only then scaled to pixels (150% DPI).
        let s = scissor_for_region(r(10.0, 10.0, 100.0, 40.0), clip, 1.5, 800, 600);
        assert_eq!((s.left, s.top, s.right, s.bottom), (90, 15, 165, 60));
    }

    /// Structural guard: rasterizer states are created exactly once in `GlassEngine::new`
    /// (plain + scissor twin); the two pyramid composites bind the resident scissor state.
    #[test]
    fn blur_pyramid_composites_reuse_the_resident_scissor_rasterizer() {
        let src = include_str!("engine.rs");
        // Production code only (before the first `#[cfg(test)]` module).
        let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
        assert_eq!(
            prod.matches(".CreateRasterizerState(").count(),
            2,
            "rasterizer states must only be created once in GlassEngine::new"
        );
        assert!(
            prod.matches("RSSetState(&self.rasterizer_scissor)").count() >= 3,
            "apply_rasterizer_for_target + both pyramid composites must bind the resident state"
        );
    }
}

#[cfg(test)]
mod gpu_capture_probe {
    use super::*;
    use windows::core::{w, Interface};
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, WS_EX_NOREDIRECTIONBITMAP, WS_POPUP,
    };

    fn read_center_pixel(engine: &GlassEngine, tex: &ID3D11Texture2D) -> [u8; 4] {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: 1,
            Height: 1,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            MiscFlags: 0,
        };
        let mut staging: Option<ID3D11Texture2D> = None;
        unsafe {
            engine
                .d3d_device
                .CreateTexture2D(&desc, None, Some(&mut staging))
                .unwrap()
        };
        let staging = staging.unwrap();
        let cx = engine.width / 2;
        let cy = engine.height / 2;
        let bx = windows::Win32::Graphics::Direct3D11::D3D11_BOX {
            left: cx,
            top: cy,
            front: 0,
            right: cx + 1,
            bottom: cy + 1,
            back: 1,
        };
        unsafe {
            engine
                .d3d_ctx
                .CopySubresourceRegion(&staging, 0, 0, 0, 0, tex, 0, Some(&bx));
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            engine
                .d3d_ctx
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .unwrap();
            let p = mapped.pData as *const u8;
            let out = [*p, *p.add(1), *p.add(2), *p.add(3)];
            engine.d3d_ctx.Unmap(&staging, 0);
            out
        }
    }

    /// Decodes the dimensions and center RGBA pixel of the PNGs written by `png.rs`, whose
    /// zlib stream consists of uncompressed DEFLATE stored blocks.
    fn png_center_pixel(path: &std::path::Path) -> (u32, u32, [u8; 4]) {
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        let (mut width, mut height) = (0u32, 0u32);
        let mut idat: Vec<u8> = Vec::new();
        let mut pos = 8usize;
        while pos + 8 <= bytes.len() {
            let len =
                u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
                    as usize;
            let ctype = &bytes[pos + 4..pos + 8];
            let data = &bytes[pos + 8..pos + 8 + len];
            match ctype {
                b"IHDR" => {
                    width = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
                    height = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
                }
                b"IDAT" => idat.extend_from_slice(data),
                _ => {}
            }
            pos += 12 + len;
        }
        let mut raw: Vec<u8> = Vec::new();
        let mut i = 2usize; // skip the zlib CMF/FLG header
        loop {
            let is_final = idat[i] & 1;
            let len = u16::from_le_bytes([idat[i + 1], idat[i + 2]]) as usize;
            raw.extend_from_slice(&idat[i + 5..i + 5 + len]);
            i += 5 + len;
            if is_final == 1 {
                break;
            }
        }
        let stride = 1 + width as usize * 4;
        let cx = width as usize / 2;
        let cy = height as usize / 2;
        let o = cy * stride + 1 + cx * 4;
        (width, height, [raw[o], raw[o + 1], raw[o + 2], raw[o + 3]])
    }

    /// GPU/desktop probe of flip-model buffer rotation and both capture entry points.
    /// Ignored by default; run with
    /// `cargo test -p glass-win --lib gpu_capture_probe -- --ignored --nocapture`.
    #[test]
    #[ignore = "requires a Direct3D 11 device and a desktop window"]
    fn flip_model_capture_reads_the_just_drawn_frame() {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let hwnd = unsafe {
            let hinstance = GetModuleHandleW(None).unwrap();
            CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP,
                w!("STATIC"),
                w!("glass-win capture probe"),
                WS_POPUP,
                0,
                0,
                96,
                96,
                None,
                None,
                Some(hinstance.into()),
                None,
            )
            .unwrap()
        };
        let mut engine = GlassEngine::new(hwnd, 64, 64, 96.0).unwrap();
        let p0 = engine.backbuffer_tex.as_ref().unwrap().as_raw() as usize;
        let path =
            std::env::temp_dir().join(format!("glass_capture_probe_{}.png", std::process::id()));

        // 1) Draw red WITHOUT presenting: capture_png must read the current backbuffer.
        engine.clear_backbuffer([1.0, 0.0, 0.0, 1.0]);
        assert_eq!(
            read_center_pixel(&engine, engine.backbuffer_tex.as_ref().unwrap()),
            [0, 0, 255, 255]
        );
        engine.capture_png(&path).unwrap();
        assert_eq!(png_center_pixel(&path), (64, 64, [255, 0, 0, 255]));

        // 2) Present red. Buffer 0 keeps its COM identity (rebind is a no-op); the swap chain's
        //    flip-discard rotation means the buffer reachable after Present is not guaranteed
        //    to hold the frame just presented, so capture code must not cache it.
        engine.present(false);
        assert_eq!(
            engine.backbuffer_tex.as_ref().unwrap().as_raw() as usize,
            p0
        );
        let recycled = read_center_pixel(&engine, engine.backbuffer_tex.as_ref().unwrap());
        println!("red present -> buffer 0 pixel read immediately = {recycled:?} (undefined/stale)");

        // 3) Draw green, capture BEFORE present: capture_png yields green, never the older frame.
        engine.clear_backbuffer([0.0, 1.0, 0.0, 1.0]);
        engine.capture_png(&path).unwrap();
        assert_eq!(png_center_pixel(&path), (64, 64, [0, 255, 0, 255]));

        // 4) A single blue frame drawn after a state change, staged + presented + captured in
        //    one call: the PNG must be blue (old last-presented caching needed two frames here).
        engine.clear_backbuffer([0.0, 0.0, 1.0, 1.0]);
        engine.capture_after_present(&path, false).unwrap();
        assert_eq!(png_center_pixel(&path), (64, 64, [0, 0, 255, 255]));

        // 5) Repeat the one-call path with a yellow frame to show it is not a one-off.
        engine.clear_backbuffer([1.0, 1.0, 0.0, 1.0]);
        engine.capture_after_present(&path, false).unwrap();
        assert_eq!(png_center_pixel(&path), (64, 64, [255, 255, 0, 255]));

        let _ = std::fs::remove_file(&path);
        drop(engine);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}
