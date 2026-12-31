//! Reusable offscreen GPU render target pool (`LayerBackdrop` / `CombinedBackdrop`).

use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT};
use windows::Win32::Graphics::Direct2D::{ID2D1Bitmap1, ID2D1DeviceContext, D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11RenderTargetView, ID3D11ShaderResourceView, ID3D11Texture2D,
    D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGISurface;
use windows::core::Interface;

/// A single GPU offscreen texture usable simultaneously as:
/// - D3D11 RenderTargetView (`rtv`)
/// - D3D11 ShaderResourceView (`srv`)
/// - Direct2D target bitmap (`d2d_target`)
pub struct GpuTarget {
    pub texture: ID3D11Texture2D,
    pub rtv: ID3D11RenderTargetView,
    pub srv: ID3D11ShaderResourceView,
    pub d2d_target: ID2D1Bitmap1,
    pub width: u32,
    pub height: u32,
}

impl GpuTarget {
    pub fn create(
        device: &ID3D11Device,
        d2d_dc: &ID2D1DeviceContext,
        width: u32,
        height: u32,
        dpi: f32,
    ) -> Result<Self> {
        let w = width.max(1);
        let h = height.max(1);
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };

        let mut texture: Option<ID3D11Texture2D> = None;
        unsafe { device.CreateTexture2D(&desc, None, Some(&mut texture))? };
        let texture = texture.unwrap();

        let mut rtv: Option<ID3D11RenderTargetView> = None;
        unsafe { device.CreateRenderTargetView(&texture, None, Some(&mut rtv))? };
        let rtv = rtv.unwrap();

        let mut srv: Option<ID3D11ShaderResourceView> = None;
        unsafe { device.CreateShaderResourceView(&texture, None, Some(&mut srv))? };
        let srv = srv.unwrap();

        let surface: IDXGISurface = texture.cast()?;
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: dpi,
            dpiY: dpi,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        let d2d_target = unsafe { d2d_dc.CreateBitmapFromDxgiSurface(&surface, Some(&props))? };

        Ok(Self {
            texture,
            rtv,
            srv,
            d2d_target,
            width: w,
            height: h,
        })
    }
}

/// Manages all persistent offscreen backdrop & blur pyramid surfaces.
pub struct BackdropPool {
    /// Main scrollable page backdrop (`LayerBackdrop`).
    pub page: GpuTarget,
    /// Temporary glyph alpha mask surface for GPU auto-contrast (`DstIn` equivalent).
    pub mask: GpuTarget,
    /// Combined backdrop surface for the pressed pill lens (`Page + Bar labels/icons`).
    pub combined: GpuTarget,
    /// Ping-pong blur targets at full resolution (crisp 2-8 dp glass).
    pub blur_a: GpuTarget,
    pub blur_b: GpuTarget,
    /// Full-resolution dedicated continuous per-role blur surface (zero bucket-switch jumps).
    pub role_tmp: GpuTarget,
    /// Half-resolution ping-pong blur targets for wide top pyramid levels (18 / 32 dp).
    pub pyr_tmp_a: GpuTarget,
    pub pyr_tmp_b: GpuTarget,
    pub pyr_32: GpuTarget,
    pub pyr_18: GpuTarget,
    pub pyr_8: GpuTarget,
    pub pyr_2: GpuTarget,
    pub width: u32,
    pub height: u32,
    pub dpi: f32,
}

impl BackdropPool {
    pub fn create(
        device: &ID3D11Device,
        d2d_dc: &ID2D1DeviceContext,
        width: u32,
        height: u32,
        dpi: f32,
    ) -> Result<Self> {
        let w = width.max(1);
        let h = height.max(1);
        let hw = (w / 2).max(1);
        let hh = (h / 2).max(1);

        Ok(Self {
            page: GpuTarget::create(device, d2d_dc, w, h, dpi)?,
            mask: GpuTarget::create(device, d2d_dc, w, h, dpi)?,
            combined: GpuTarget::create(device, d2d_dc, w, h, dpi)?,
            blur_a: GpuTarget::create(device, d2d_dc, w, h, dpi)?,
            blur_b: GpuTarget::create(device, d2d_dc, w, h, dpi)?,
            role_tmp: GpuTarget::create(device, d2d_dc, w, h, dpi)?,
            pyr_tmp_a: GpuTarget::create(device, d2d_dc, hw, hh, dpi)?,
            pyr_tmp_b: GpuTarget::create(device, d2d_dc, hw, hh, dpi)?,
            pyr_32: GpuTarget::create(device, d2d_dc, hw, hh, dpi)?,
            pyr_18: GpuTarget::create(device, d2d_dc, hw, hh, dpi)?,
            pyr_8: GpuTarget::create(device, d2d_dc, w, h, dpi)?,
            pyr_2: GpuTarget::create(device, d2d_dc, w, h, dpi)?,
            width: w,
            height: h,
            dpi,
        })
    }
}
