//! Native Windows D3D11 + Direct2D + DirectWrite + HLSL Liquid Glass engine.

use std::ffi::CString;
use std::path::Path;

use glass_core::{
    AutoContrastCB, BloomStrokeCB, BlurCB, ColorF, GlassLensCB, GlassUnionCB, LiquidGlass,
    LiquidGlassTokens, Rect, ShadowCB, TopPyramidCB,
};
use windows::core::{Interface, Result, HSTRING};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap1, ID2D1Device, ID2D1DeviceContext, ID2D1Factory1,
    ID2D1SolidColorBrush, D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET,
    D2D1_BITMAP_PROPERTIES1, D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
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
    D3D11_COLOR_WRITE_ENABLE_ALL, D3D11_COMPARISON_ALWAYS,
    D3D11_CPU_ACCESS_READ, D3D11_CPU_ACCESS_WRITE, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CULL_NONE, D3D11_FILL_SOLID, D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_MAPPED_SUBRESOURCE,
    D3D11_MAP_READ, D3D11_MAP_WRITE_DISCARD, D3D11_RASTERIZER_DESC,
    D3D11_RENDER_TARGET_BLEND_DESC, D3D11_SAMPLER_DESC, D3D11_SDK_VERSION,
    D3D11_TEXTURE2D_DESC, D3D11_TEXTURE_ADDRESS_CLAMP,
    D3D11_USAGE_DYNAMIC, D3D11_USAGE_STAGING, D3D11_VIEWPORT, D3D11_BUFFER_DESC,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, DWRITE_FACTORY_TYPE_SHARED,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIFactory2, IDXGISurface, IDXGISwapChain1, DXGI_PRESENT,
    DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG,
    DXGI_SWAP_EFFECT_FLIP_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT,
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
                std::slice::from_raw_parts(
                    err.GetBufferPointer() as *const u8,
                    err.GetBufferSize(),
                )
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

/// Core hardware-accelerated Liquid Glass engine backed by D3D11 + Direct2D + DirectWrite.
pub struct GlassEngine {
    pub d3d_device: ID3D11Device,
    pub d3d_ctx: ID3D11DeviceContext,
    pub swapchain: IDXGISwapChain1,
    _dcomp_device: IDCompositionDevice,
    _dcomp_target: IDCompositionTarget,
    _dcomp_visual: IDCompositionVisual,
    pub backbuffer_tex: Option<ID3D11Texture2D>,
    pub backbuffer_rtv: Option<ID3D11RenderTargetView>,
    pub backbuffer_d2d: Option<ID2D1Bitmap1>,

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

    sampler_linear: ID3D11SamplerState,
    rasterizer: ID3D11RasterizerState,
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

    pub width: u32,
    pub height: u32,
    pub dpi: f32,
    pub dpi_scale: f32,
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
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            Flags: 0,
        };
        let swapchain = unsafe { factory.CreateSwapChainForComposition(&d3d_device, &sc_desc, None)? };

        // Bind swapchain to DirectComposition visual so per-pixel alpha reveals DWM Acrylic behind the sidebar!
        let dcomp_device: IDCompositionDevice = unsafe { DCompositionCreateDevice(&dxgi_device)? };
        let dcomp_target = unsafe { dcomp_device.CreateTargetForHwnd(hwnd, true)? };
        let dcomp_visual = unsafe { dcomp_device.CreateVisual()? };
        unsafe {
            dcomp_visual.SetContent(&swapchain)?;
            dcomp_target.SetRoot(&dcomp_visual)?;
            dcomp_device.Commit()?;
        }

        let d2d_factory: ID2D1Factory1 =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
        let d2d_device = unsafe { d2d_factory.CreateDevice(&dxgi_device)? };
        let d2d_dc = unsafe { d2d_device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)? };
        unsafe {
            d2d_dc.SetDpi(dpi, dpi);
            d2d_dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }

        let dwrite: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };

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

        let blob_slice = |b: &ID3DBlob| unsafe {
            std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize())
        };

        let mut vs_fullscreen = None;
        unsafe { d3d_device.CreateVertexShader(blob_slice(&vs_blob), None, Some(&mut vs_fullscreen))? };
        let mut ps_blur = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_blur_blob), None, Some(&mut ps_blur))? };
        let mut ps_copy = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_copy_blob), None, Some(&mut ps_copy))? };
        let mut ps_lens = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_lens_blob), None, Some(&mut ps_lens))? };
        let mut ps_stroke = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_stroke_blob), None, Some(&mut ps_stroke))? };
        let mut ps_shadow = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_shadow_blob), None, Some(&mut ps_shadow))? };
        let mut ps_auto_contrast = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_ac_blob), None, Some(&mut ps_auto_contrast))? };
        let mut ps_top_pyramid = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_pyr_blob), None, Some(&mut ps_top_pyramid))? };
        let mut ps_sidebar_pyramid = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_spyr_blob), None, Some(&mut ps_sidebar_pyramid))? };
        let mut ps_glass_union = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_union_blob), None, Some(&mut ps_glass_union))? };
        let mut ps_bloom_union = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_bloom_union_blob), None, Some(&mut ps_bloom_union))? };
        let mut ps_shadow_union = None;
        unsafe { d3d_device.CreatePixelShader(blob_slice(&ps_shadow_union_blob), None, Some(&mut ps_shadow_union))? };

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

        let blend_opaque = make_blend(false, D3D11_BLEND_ONE, D3D11_BLEND_ONE, D3D11_BLEND_ONE, D3D11_BLEND_ONE)?;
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

        let cb_blur = create_cb::<BlurCB>(&d3d_device)?;
        let cb_lens = create_cb::<GlassLensCB>(&d3d_device)?;
        let cb_stroke = create_cb::<BloomStrokeCB>(&d3d_device)?;
        let cb_shadow = create_cb::<ShadowCB>(&d3d_device)?;
        let cb_auto_contrast = create_cb::<AutoContrastCB>(&d3d_device)?;
        let cb_top_pyramid = create_cb::<TopPyramidCB>(&d3d_device)?;
        let cb_union = create_cb::<GlassUnionCB>(&d3d_device)?;

        let pool = BackdropPool::create(&d3d_device, &d2d_dc, width, height, dpi)?;

        let mut engine = Self {
            d3d_device,
            d3d_ctx,
            swapchain,
            _dcomp_device: dcomp_device,
            _dcomp_target: dcomp_target,
            _dcomp_visual: dcomp_visual,
            backbuffer_tex: None,
            backbuffer_rtv: None,
            backbuffer_d2d: None,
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
            sampler_linear: sampler_linear.unwrap(),
            rasterizer: rasterizer.unwrap(),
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
            width,
            height,
            dpi,
            dpi_scale,
        };
        engine.create_backbuffer_views()?;
        Ok(engine)
    }

    fn create_backbuffer_views(&mut self) -> Result<()> {
        let tex: ID3D11Texture2D = unsafe { self.swapchain.GetBuffer(0)? };
        let mut rtv: Option<ID3D11RenderTargetView> = None;
        unsafe { self.d3d_device.CreateRenderTargetView(&tex, None, Some(&mut rtv))? };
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
        let d2d_bmp = unsafe { self.d2d_dc.CreateBitmapFromDxgiSurface(&surface, Some(&props))? };
        self.backbuffer_tex = Some(tex);
        self.backbuffer_rtv = Some(rtv.unwrap());
        self.backbuffer_d2d = Some(d2d_bmp);
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32, dpi: f32) -> Result<()> {
        let width = width.max(1);
        let height = height.max(1);
        let dpi = dpi.max(72.0);
        if width == self.width && height == self.height && (dpi - self.dpi).abs() < 0.1 {
            return Ok(());
        }
        unsafe {
            self.d2d_dc.SetTarget(None);
            self.d3d_ctx.OMSetRenderTargets(None, None);
            self.d3d_ctx.Flush();
        }
        self.backbuffer_d2d = None;
        self.backbuffer_rtv = None;
        self.backbuffer_tex = None;
        unsafe {
            self.swapchain
                .ResizeBuffers(2, width, height, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SWAP_CHAIN_FLAG(0))?;
        }
        self.width = width;
        self.height = height;
        self.dpi = dpi;
        self.dpi_scale = dpi / 96.0;
        unsafe { self.d2d_dc.SetDpi(dpi, dpi) };
        self.create_backbuffer_views()?;
        self.pool = BackdropPool::create(&self.d3d_device, &self.d2d_dc, width, height, dpi)?;
        Ok(())
    }

    /// Creates a Direct2D solid color brush from our platform-agnostic `ColorF`.
    #[inline]
    pub fn brush(&self, c: ColorF) -> Result<ID2D1SolidColorBrush> {
        unsafe {
            self.d2d_dc.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: c.r,
                    g: c.g,
                    b: c.b,
                    a: c.a,
                },
                None,
            )
        }
    }

    #[inline]
    pub fn clear_rtv(&self, rtv: &ID3D11RenderTargetView, rgba: [f32; 4]) {
        unsafe { self.d3d_ctx.ClearRenderTargetView(rtv, &rgba) };
    }

    fn bind_fullscreen_base(&self, target: &ID3D11RenderTargetView, w: u32, h: u32, blend: &ID3D11BlendState) {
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
            self.d3d_ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            self.d3d_ctx.IASetInputLayout(None);
            self.d3d_ctx.VSSetShader(&self.vs_fullscreen, None);
            self.d3d_ctx.RSSetState(&self.rasterizer);
            self.d3d_ctx.RSSetViewports(Some(&[vp]));
            self.d3d_ctx.PSSetSamplers(0, Some(&[Some(self.sampler_linear.clone())]));
            self.d3d_ctx.OMSetBlendState(blend, None, 0xFFFF_FFFF);
            self.d3d_ctx.OMSetRenderTargets(Some(&[Some(target.clone())]), None);
        }
    }

    fn unbind_srvs(&self) {
        let nulls: [Option<ID3D11ShaderResourceView>; 5] = [None, None, None, None, None];
        unsafe { self.d3d_ctx.PSSetShaderResources(0, Some(&nulls)) };
    }

    /// Begins a Direct2D drawing session on an offscreen `GpuTarget` (or backbuffer if `None`).
    pub fn begin_d2d(&self, target: Option<&GpuTarget>, clear: Option<[f32; 4]>) {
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
        }
    }

    pub fn end_d2d(&self) {
        unsafe {
            let _ = self.d2d_dc.EndDraw(None, None);
            self.d2d_dc.SetTarget(None);
        }
    }

    /// Runs separable Gaussian blur + optional vibrancy saturation boost from `src` into `dst`.
    /// Uses `scratch` for the horizontal intermediate pass.
    pub fn blur_pass(
        &self,
        src: &GpuTarget,
        scratch: &GpuTarget,
        dst: &GpuTarget,
        radius_px: f32,
        saturation: f32,
    ) {
        let sigma = (radius_px * 0.65).max(0.0);
        let taps = (sigma * 2.5).ceil().clamp(0.0, 24.0);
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
                self.d3d_ctx.PSSetShader(&self.ps_copy, None);
                self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
                self.d3d_ctx.PSSetShaderResources(0, Some(&[Some(src.srv.clone())]));
                self.d3d_ctx.Draw(3, 0);
            }
            self.unbind_srvs();
            return;
        }

        // Horizontal pass: src -> scratch (saturation applied on vertical pass only)
        let cb_h = BlurCB {
            dir_and_tex: [1.0, 0.0, 1.0 / sw, 1.0 / sh],
            params: [sigma, taps, 1.0, 1.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_blur, &cb_h);
        self.unbind_srvs();
        self.bind_fullscreen_base(&scratch.rtv, scratch.width, scratch.height, &self.blend_opaque);
        unsafe {
            self.d3d_ctx.PSSetShader(&self.ps_blur, None);
            self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
            self.d3d_ctx.PSSetShaderResources(0, Some(&[Some(src.srv.clone())]));
            self.d3d_ctx.Draw(3, 0);
        }

        // Vertical pass: scratch -> dst (applies vibrancy saturation boost once)
        let cb_v = BlurCB {
            dir_and_tex: [0.0, 1.0, 1.0 / dw, 1.0 / dh],
            params: [sigma, taps, saturation, 1.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_blur, &cb_v);
        self.unbind_srvs();
        self.bind_fullscreen_base(&dst.rtv, dst.width, dst.height, &self.blend_opaque);
        unsafe {
            self.d3d_ctx.PSSetShader(&self.ps_blur, None);
            self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
            self.d3d_ctx.PSSetShaderResources(0, Some(&[Some(scratch.srv.clone())]));
            self.d3d_ctx.Draw(3, 0);
        }
        self.unbind_srvs();
    }

    /// Clears the swapchain backbuffer to `[r, g, b, a]` (use alpha=0 for DWM Acrylic reveal regions).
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
        let cb = BlurCB {
            dir_and_tex: [0.0; 4],
            params: [0.0, 0.0, 1.0, 1.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_blur, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        let blend = if premul_blend { &self.blend_premul } else { &self.blend_opaque };
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, blend);
        unsafe {
            self.d3d_ctx.PSSetShader(&self.ps_copy, None);
            self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_blur.clone())]));
            self.d3d_ctx.PSSetShaderResources(0, Some(&[Some(src.srv.clone())]));
            self.d3d_ctx.Draw(3, 0);
        }
        self.unbind_srvs();
    }

    /// Builds the 5-level top progressive Gaussian blur pyramid (`[32, 18, 8, 2, 0] dp`).
    pub fn build_top_blur_pyramid(&self) {
        let s = self.dpi_scale;
        // Downsample page into half-res levels for crisp, fast 18 & 32 dp wide blurs.
        self.blur_pass(&self.pool.page, &self.pool.pyr_tmp_a, &self.pool.pyr_18, 18.0 * s * 0.5, 1.12);
        self.blur_pass(&self.pool.pyr_18, &self.pool.pyr_tmp_a, &self.pool.pyr_32, 24.0 * s * 0.5, 1.0);
        // Full-res crisp 8 dp & 2 dp levels.
        self.blur_pass(&self.pool.page, &self.pool.blur_a, &self.pool.pyr_8, 8.0 * s, 1.15);
        self.blur_pass(&self.pool.page, &self.pool.blur_a, &self.pool.pyr_2, 2.0 * s, 1.1);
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
            params: [veil_height_dp * s, self.width as f32, self.height as f32, scroll_strength],
            flags: tint.to_array(),
        };
        upload_cb(&self.d3d_ctx, &self.cb_top_pyramid, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
        let sc = windows::Win32::Foundation::RECT {
            left: (region_dp.x * s).round().max(0.0) as i32,
            top: (region_dp.y * s).round().max(0.0) as i32,
            right: (region_dp.right() * s).round().min(self.width as f32) as i32,
            bottom: (region_dp.bottom() * s).round().min(self.height as f32) as i32,
        };
        let mut sc_rast = D3D11_RASTERIZER_DESC {
            FillMode: D3D11_FILL_SOLID,
            CullMode: D3D11_CULL_NONE,
            DepthClipEnable: true.into(),
            ScissorEnable: true.into(),
            ..Default::default()
        };
        let mut rs_state = None;
        unsafe {
            let _ = self.d3d_device.CreateRasterizerState(&mut sc_rast as *const _, Some(&mut rs_state));
            if let Some(rs) = rs_state.as_ref() {
                self.d3d_ctx.RSSetState(rs);
            }
            self.d3d_ctx.RSSetScissorRects(Some(&[sc]));
            self.d3d_ctx.PSSetShader(&self.ps_top_pyramid, None);
            self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_top_pyramid.clone())]));
            self.d3d_ctx.PSSetShaderResources(
                0,
                Some(&[
                    Some(self.pool.pyr_32.srv.clone()),
                    Some(self.pool.pyr_18.srv.clone()),
                    Some(self.pool.pyr_8.srv.clone()),
                    Some(self.pool.pyr_2.srv.clone()),
                    Some(self.pool.page.srv.clone()),
                ]),
            );
            self.d3d_ctx.Draw(3, 0);
            self.d3d_ctx.RSSetState(&self.rasterizer);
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
            params: [veil_height_dp * s, self.width as f32, self.height as f32, scroll_strength],
            flags: tint.to_array(),
        };
        upload_cb(&self.d3d_ctx, &self.cb_top_pyramid, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
        let sc = windows::Win32::Foundation::RECT {
            left: (region_dp.x * s).round().max(0.0) as i32,
            top: (region_dp.y * s).round().max(0.0) as i32,
            right: (region_dp.right() * s).round().min(self.width as f32) as i32,
            bottom: (region_dp.bottom() * s).round().min(self.height as f32) as i32,
        };
        let mut sc_rast = D3D11_RASTERIZER_DESC {
            FillMode: D3D11_FILL_SOLID,
            CullMode: D3D11_CULL_NONE,
            DepthClipEnable: true.into(),
            ScissorEnable: true.into(),
            ..Default::default()
        };
        let mut rs_state = None;
        unsafe {
            let _ = self.d3d_device.CreateRasterizerState(&mut sc_rast as *const _, Some(&mut rs_state));
            if let Some(rs) = rs_state.as_ref() {
                self.d3d_ctx.RSSetState(rs);
            }
            self.d3d_ctx.RSSetScissorRects(Some(&[sc]));
            self.d3d_ctx.PSSetShader(&self.ps_sidebar_pyramid, None);
            self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_top_pyramid.clone())]));
            self.d3d_ctx.PSSetShaderResources(
                0,
                Some(&[
                    Some(self.pool.pyr_32.srv.clone()),
                    Some(self.pool.pyr_18.srv.clone()),
                    Some(self.pool.pyr_8.srv.clone()),
                    Some(self.pool.pyr_2.srv.clone()),
                    Some(self.pool.page.srv.clone()),
                ]),
            );
            self.d3d_ctx.Draw(3, 0);
            self.d3d_ctx.RSSetState(&self.rasterizer);
        }
        self.unbind_srvs();
    }

    /// Composites the top progressive blur pyramid onto the backbuffer.
    pub fn draw_top_blur_pyramid(&self, veil_height_dp: f32, scroll_strength: f32, tint: ColorF) {
        if scroll_strength <= 0.001 {
            return;
        }
        let cb = TopPyramidCB {
            params: [veil_height_dp * self.dpi_scale, self.width as f32, self.height as f32, scroll_strength],
            flags: tint.to_array(),
        };
        upload_cb(&self.d3d_ctx, &self.cb_top_pyramid, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
        unsafe {
            self.d3d_ctx.PSSetShader(&self.ps_top_pyramid, None);
            self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_top_pyramid.clone())]));
            self.d3d_ctx.PSSetShaderResources(
                0,
                Some(&[
                    Some(self.pool.pyr_32.srv.clone()),
                    Some(self.pool.pyr_18.srv.clone()),
                    Some(self.pool.pyr_8.srv.clone()),
                    Some(self.pool.pyr_2.srv.clone()),
                    Some(self.pool.page.srv.clone()),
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
        let rad = (radius_dp * s).min(r_px.w.min(r_px.h) * 0.5);
        let cb = ShadowCB {
            rect: r_px.to_array(),
            corner_radii: [rad; 4],
            shadow: [blur_dp * s, 0.0, offset_y_dp * s, alpha.clamp(0.0, 1.0)],
            viewport: [self.width as f32, self.height as f32, LiquidGlassTokens::CORNER_SMOOTHING, 0.0],
        };
        upload_cb(&self.d3d_ctx, &self.cb_shadow, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
        unsafe {
            self.d3d_ctx.PSSetShader(&self.ps_shadow, None);
            self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_shadow.clone())]));
            self.d3d_ctx.Draw(3, 0);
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
        glass: &LiquidGlass,
        is_dark: bool,
        appears_active: bool,
        show_shadow: bool,
        tint_override: Option<ColorF>,
    ) {
        let count = shapes_dp.len().min(4);
        if count == 0 || glass.is_identity {
            return;
        }
        let s = self.dpi_scale;
        let mut rects = [[0.0_f32; 4]; 4];
        let mut radii = [0.0_f32; 4];
        for (i, (r, rad)) in shapes_dp.iter().take(4).enumerate() {
            let rp = r.scale(s);
            rects[i] = rp.to_array();
            radii[i] = (rad * s).min(rp.w.min(rp.h) * 0.5).max(0.0);
        }

        let highlight_alpha = if appears_active {
            1.0
        } else {
            LiquidGlassTokens::INACTIVE_SPECULAR_FACTOR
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
        let tint = tint_override.unwrap_or_else(|| glass.resolve_tint(is_dark, appears_active));

        let cb = GlassUnionCB {
            rects,
            radii,
            meta: [
                count as f32,
                (smooth_k_dp * s).max(0.0),
                glass.refraction_height_dp * s,
                -(glass.refraction_amount_dp * s),
            ],
            tex_info: [
                backdrop.width as f32,
                backdrop.height as f32,
                1.0 / backdrop.width as f32,
                1.0 / backdrop.height as f32,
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
                LiquidGlassTokens::CORNER_SMOOTHING,
                0.0,
            ],
        };
        upload_cb(&self.d3d_ctx, &self.cb_union, &cb);
        let rtv = self.backbuffer_rtv.as_ref().unwrap();

        if show_shadow && shadow_alpha > 0.001 {
            self.unbind_srvs();
            self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
            unsafe {
                self.d3d_ctx.PSSetShader(&self.ps_shadow_union, None);
                self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_union.clone())]));
                self.d3d_ctx.Draw(3, 0);
            }
        }

        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
        unsafe {
            self.d3d_ctx.PSSetShader(&self.ps_glass_union, None);
            self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_union.clone())]));
            self.d3d_ctx.PSSetShaderResources(0, Some(&[Some(backdrop.srv.clone())]));
            self.d3d_ctx.Draw(3, 0);
        }
        self.unbind_srvs();

        if glass.stroke_enabled {
            self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_additive);
            unsafe {
                self.d3d_ctx.PSSetShader(&self.ps_bloom_union, None);
                self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_union.clone())]));
                self.d3d_ctx.Draw(3, 0);
            }
        }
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
        glass: &LiquidGlass,
        is_dark: bool,
        appears_active: bool,
        show_shadow: bool,
        gravity: (f32, f32),
        tint_override: Option<ColorF>,
    ) {
        if glass.is_identity || rect_dp.w <= 0.5 || rect_dp.h <= 0.5 {
            return;
        }
        let s = self.dpi_scale;
        let r_px = rect_dp.scale(s);
        let max_r = r_px.w.min(r_px.h) * 0.5;
        let rad = (radius_dp * s).min(max_r);

        let highlight_alpha = if appears_active {
            1.0
        } else {
            LiquidGlassTokens::INACTIVE_SPECULAR_FACTOR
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

        let tint = tint_override.unwrap_or_else(|| glass.resolve_tint(is_dark, appears_active));
        let lens_cb = GlassLensCB {
            rect: r_px.to_array(),
            tex_info: [
                backdrop.width as f32,
                backdrop.height as f32,
                1.0 / backdrop.width as f32,
                1.0 / backdrop.height as f32,
            ],
            corner_radii: [rad; 4],
            params: [
                glass.refraction_height_dp * s,
                -(glass.refraction_amount_dp * s), // negative = magnifying rim lens
                if glass.depth_effect { 1.0 } else { 0.0 },
                glass.chromatic_aberration,
            ],
            tint: tint.to_array(),
        };
        upload_cb(&self.d3d_ctx, &self.cb_lens, &lens_cb);

        let rtv = self.backbuffer_rtv.as_ref().unwrap();
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
        unsafe {
            self.d3d_ctx.PSSetShader(&self.ps_lens, None);
            self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_lens.clone())]));
            self.d3d_ctx.PSSetShaderResources(0, Some(&[Some(backdrop.srv.clone())]));
            self.d3d_ctx.Draw(3, 0);
        }
        self.unbind_srvs();

        if glass.stroke_enabled {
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
            );
            upload_cb(&self.d3d_ctx, &self.cb_stroke, &stroke_cb);
            self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_additive);
            unsafe {
                self.d3d_ctx.PSSetShader(&self.ps_stroke, None);
                self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_stroke.clone())]));
                self.d3d_ctx.Draw(3, 0);
            }
        }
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
        self.unbind_srvs();
        self.bind_fullscreen_base(rtv, self.width, self.height, &self.blend_premul);
        unsafe {
            self.d3d_ctx.PSSetShader(&self.ps_auto_contrast, None);
            self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_auto_contrast.clone())]));
            self.d3d_ctx.PSSetShaderResources(
                0,
                Some(&[Some(backdrop.srv.clone()), Some(self.pool.mask.srv.clone())]),
            );
            self.d3d_ctx.Draw(3, 0);
        }
        self.unbind_srvs();
    }

    /// Presents the swapchain frame (VSync enabled).
    pub fn present(&self, vsync: bool) {
        unsafe {
            let _ = self.swapchain.Present(if vsync { 1 } else { 0 }, DXGI_PRESENT(0));
        }
    }

    /// Copies the current backbuffer into a staging texture and saves a PNG for art review.
    pub fn capture_png(&self, path: impl AsRef<Path>) -> Result<()> {
        let src = self.backbuffer_tex.as_ref().unwrap();
        let desc = D3D11_TEXTURE2D_DESC {
            Width: self.width,
            Height: self.height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            MiscFlags: 0,
        };
        let mut staging: Option<ID3D11Texture2D> = None;
        unsafe { self.d3d_device.CreateTexture2D(&desc, None, Some(&mut staging))? };
        let staging = staging.unwrap();
        unsafe {
            self.d3d_ctx.CopyResource(&staging, src);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.d3d_ctx
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let row_pitch = mapped.RowPitch as usize;
            let data = std::slice::from_raw_parts(
                mapped.pData as *const u8,
                row_pitch * self.height as usize,
            );
            let res = write_bgra_png(path, self.width, self.height, row_pitch, data);
            self.d3d_ctx.Unmap(&staging, 0);
            res.map_err(|_| windows::core::Error::from_win32())?;
        }
        Ok(())
    }

    /// Helper to create a DirectWrite `IDWriteTextFormat` with Windows 11 native font stack.
    pub fn text_format(
        &self,
        size_dp: f32,
        weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
    ) -> Result<windows::Win32::Graphics::DirectWrite::IDWriteTextFormat> {
        let family = HSTRING::from("Microsoft YaHei UI");
        let locale = HSTRING::from("zh-CN");
        unsafe {
            self.dwrite.CreateTextFormat(
                &family,
                None,
                weight,
                windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STYLE_NORMAL,
                windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH_NORMAL,
                size_dp,
                &locale,
            )
        }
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
