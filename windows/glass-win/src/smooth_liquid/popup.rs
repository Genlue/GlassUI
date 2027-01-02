//! Out-of-window floating OS-level Liquid Glass popup powered **100% verbatim** by
//! `Walifun/Smooth-U`'s `SmoothGlass`, `GpuLens`, `LiquidGpu`, `SmoothPalette`, `Motion`,
//! and `glass_worker` (`MagCapture` with `MW_FILTERMODE_EXCLUDE`).

use super::capture::{self, GlassPiece};
use super::glass::{SmoothGlass, SmoothPalette};
use super::gpu::{Bitmap, Liquid, LiquidGpu, Shape};
use super::motion::Motion;
use super::ensure_dispatcher_queue;
use glass_core::{AppleGlassEdgeParams, ColorF, Rect};

/// Callback signature allowing `glass-ui` (`GlassContextMenu`) to draw menu items
/// onto the floating popup's Direct2D overlay swapchain.
pub type PopupDrawFn<'a> = dyn FnMut(
    &ID2D1DeviceContext,
    &ID2D1Factory1,
    &IDWriteFactory,
    Rect,
    Option<usize>,
) + 'a;

/// Placement policy for an OS-level floating `SmoothGlassPopup`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PopupPlacement {
    /// Flip left/up if exceeding monitor `rcWork` (default for right-click context menus).
    CursorFlip,
    /// Anchor directly at the requested screen coordinate, clamping strictly to desktop `rcWork`
    /// (never flipping or avoiding the parent window boundary!).
    DesktopClamp {
        /// Normalized anchor pivot `0.0..=1.0` inside the menu for the `pop_in` animation.
        anchor_x: f32,
        anchor_y: f32,
    },
}

/// Result of polling a floating popup menu on a frame / timer tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PopupOutcome {
    Closed,
    Open,
    Clicked(usize),
    Drag(f32, f32),
    Release,
    Dismissed,
}
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;
use windows::core::{w, Interface, Result};
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{Compositor, CompositionStretch, SpriteVisual};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap1, ID2D1Device, ID2D1DeviceContext, ID2D1Factory1,
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1,
    D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, DWRITE_FACTORY_TYPE_SHARED,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGISurface, IDXGISwapChain1, DXGI_PRESENT, DXGI_SCALING_STRETCH,
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Composition::{
    ICompositorDesktopInterop, ICompositorInterop,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_LBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetWindowLongPtrW,
    RegisterClassW, SetWindowLongPtrW, SetWindowPos, GWLP_HWNDPARENT, GWLP_USERDATA, GWL_EXSTYLE,
    HWND_TOPMOST, SWP_FRAMECHANGED, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SWP_SHOWWINDOW, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows_numerics::Vector2;

const CLASS_NAME: windows::core::PCWSTR = w!("SmoothULiquidGlassPopup");
pub const SMOOTH_POPUP_SCREEN_ID: isize = 0x55_0001;
const PAD_DP: f32 = 24.0;

#[derive(Default)]
struct PopupEvents {
    cursor_local_dp: Option<(f32, f32)>,
    clicked_local_dp: Option<(f32, f32)>,
    drag_local_dp: Option<(f32, f32)>,
    released: bool,
    pointer_down: bool,
    cursor_left: bool,
}

struct PopupWndState {
    scale: f32,
    passive: bool,
    allow_drag_capture: bool,
    has_capture: bool,
    tracking_leave: bool,
    events: Rc<RefCell<PopupEvents>>,
}

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut PopupWndState;
    if !ptr.is_null() {
        let st = unsafe { &mut *ptr };
        let scale = st.scale.max(0.5);
        match msg {
            0x0021 /* WM_MOUSEACTIVATE */ => {
                // Never activate the floating popup or steal focus from the owner window!
                return LRESULT(3 /* MA_NOACTIVATE */);
            }
            0x0086 /* WM_NCACTIVATE */ => {
                return LRESULT(0);
            }
            0x0084 /* WM_NCHITTEST */ if st.passive => {
                return LRESULT(-1 /* HTTRANSPARENT */);
            }
            0x0200 /* WM_MOUSEMOVE */ => {
                if !st.tracking_leave {
                    st.tracking_leave = true;
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    unsafe {
                        let _ = TrackMouseEvent(&mut tme);
                    }
                }
                let x = (lparam.0 & 0xFFFF) as i16 as f32 / scale;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32 / scale;
                let mut ev = st.events.borrow_mut();
                ev.cursor_local_dp = Some((x, y));
                if ev.pointer_down {
                    if st.allow_drag_capture && !st.has_capture {
                        st.has_capture = true;
                        drop(ev);
                        unsafe { windows::Win32::UI::Input::KeyboardAndMouse::SetCapture(hwnd); }
                        st.events.borrow_mut().drag_local_dp = Some((x, y));
                        return LRESULT(0);
                    }
                    ev.drag_local_dp = Some((x, y));
                }
                return LRESULT(0);
            }
            0x0201 /* WM_LBUTTONDOWN */ => {
                if st.passive {
                    return LRESULT(0);
                }
                let x = (lparam.0 & 0xFFFF) as i16 as f32 / scale;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32 / scale;
                let mut ev = st.events.borrow_mut();
                ev.pointer_down = true;
                ev.clicked_local_dp = Some((x, y));
                return LRESULT(0);
            }
            0x0202 /* WM_LBUTTONUP */ => {
                let mut ev = st.events.borrow_mut();
                ev.pointer_down = false;
                ev.released = true;
                drop(ev);
                if st.has_capture {
                    st.has_capture = false;
                    unsafe { let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture(); }
                }
                return LRESULT(0);
            }
            0x02A3 /* WM_MOUSELEAVE */ => {
                st.tracking_leave = false;
                st.events.borrow_mut().cursor_left = true;
                return LRESULT(0);
            }
            _ => {}
        }
    } else if msg == 0x0021 /* WM_MOUSEACTIVATE */ {
        return LRESULT(3 /* MA_NOACTIVATE */);
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

struct D2DOverlay {
    swap: IDXGISwapChain1,
    visual: SpriteVisual,
    d2d_factory: ID2D1Factory1,
    d2d_dc: ID2D1DeviceContext,
    dwrite: IDWriteFactory,
    target_bmp: Option<ID2D1Bitmap1>,
    width: u32,
    height: u32,
    dpi: f32,
}

impl D2DOverlay {
    fn new(compositor: &Compositor, w: u32, h: u32, dpi: f32) -> Result<Self> {
        let gpu = LiquidGpu::shared().ok_or_else(|| windows::core::Error::from_hresult(windows::core::HRESULT(0x80004005u32 as i32)))?;
        let rw = w.max(4);
        let rh = h.max(4);
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: rw,
            Height: rh,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            Scaling: DXGI_SCALING_STRETCH,
            ..Default::default()
        };
        let (swap, d2d_factory, d2d_dc, dwrite) = {
            let g = gpu.borrow();
            let swap = unsafe { g.factory.CreateSwapChainForComposition(&g.device, &desc, None)? };
            let dxgi_dev: IDXGIDevice = g.device.cast()?;
            let d2d_factory: ID2D1Factory1 =
                unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
            let d2d_dev: ID2D1Device = unsafe { d2d_factory.CreateDevice(&dxgi_dev)? };
            let d2d_dc = unsafe { d2d_dev.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)? };
            unsafe {
                d2d_dc.SetDpi(dpi, dpi);
                d2d_dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            }
            let dwrite: IDWriteFactory =
                unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };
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
            (swap, d2d_factory, d2d_dc, dwrite)
        };
        let interop: ICompositorInterop = compositor.cast()?;
        let surface = unsafe { interop.CreateCompositionSurfaceForSwapChain(&swap)? };
        let brush = compositor.CreateSurfaceBrushWithSurface(&surface)?;
        brush.SetStretch(CompositionStretch::Fill)?;
        let visual = compositor.CreateSpriteVisual()?;
        visual.SetBrush(&brush)?;
        visual.SetSize(Vector2 {
            X: rw as f32,
            Y: rh as f32,
        })?;
        let mut ov = Self {
            swap,
            visual,
            d2d_factory,
            d2d_dc,
            dwrite,
            target_bmp: None,
            width: rw,
            height: rh,
            dpi,
        };
        ov.bind_buffer()?;
        Ok(ov)
    }

    fn bind_buffer(&mut self) -> Result<()> {
        let tex: ID3D11Texture2D = unsafe { self.swap.GetBuffer(0)? };
        let surf: IDXGISurface = tex.cast()?;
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
        self.target_bmp = Some(unsafe {
            self.d2d_dc.CreateBitmapFromDxgiSurface(&surf, Some(&props))?
        });
        Ok(())
    }

    fn ensure_size(&mut self, w: u32, h: u32, dpi: f32) -> Result<()> {
        let rw = w.max(4);
        let rh = h.max(4);
        if rw == self.width && rh == self.height && (dpi - self.dpi).abs() < 0.1 {
            return Ok(());
        }
        unsafe { self.d2d_dc.SetTarget(None) };
        self.target_bmp = None;
        unsafe {
            self.swap.ResizeBuffers(
                2,
                rw,
                rh,
                DXGI_FORMAT_B8G8R8A8_UNORM,
                windows::Win32::Graphics::Dxgi::DXGI_SWAP_CHAIN_FLAG(0),
            )?;
            self.d2d_dc.SetDpi(dpi, dpi);
        }
        self.width = rw;
        self.height = rh;
        self.dpi = dpi;
        self.visual.SetSize(Vector2 {
            X: rw as f32,
            Y: rh as f32,
        })?;
        self.bind_buffer()
    }

    fn render(&mut self, menu_rect_dp: Rect, hovered: Option<usize>, draw_fn: &mut PopupDrawFn<'_>) {
        let Some(bmp) = self.target_bmp.as_ref() else {
            return;
        };
        unsafe {
            self.d2d_dc.SetTarget(bmp);
            self.d2d_dc.BeginDraw();
            self.d2d_dc.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
        }
        draw_fn(
            &self.d2d_dc,
            &self.d2d_factory,
            &self.dwrite,
            menu_rect_dp,
            hovered,
        );
        unsafe {
            let _ = self.d2d_dc.EndDraw(None, None);
            self.d2d_dc.SetTarget(None);
            let hr = self.swap.Present(0, DXGI_PRESENT(0));
            if hr == windows::Win32::Graphics::Dxgi::DXGI_ERROR_DEVICE_REMOVED
                || hr == windows::Win32::Graphics::Dxgi::DXGI_ERROR_DEVICE_RESET
            {
                self.target_bmp = None;
            }
        }
    }
}

/// Standalone OS-level floating right-click menu built verbatim from `Smooth-U`'s Liquid Glass!
pub struct SmoothGlassPopup {
    hwnd: HWND,
    wnd_state: Box<PopupWndState>,
    events: Rc<RefCell<PopupEvents>>,
    compositor: Compositor,
    _target: DesktopWindowTarget,
    glass: SmoothGlass,
    overlay: Option<D2DOverlay>,
    wall: Option<Rc<Bitmap>>,
    motion: Motion,
    liquid: Liquid,
    /// Resolved `GlassSurfaceRole::ContextMenu` veil (RGB mask color + alpha).
    tint: ColorF,
    apple_edge: AppleGlassEdgeParams,
    dark: bool,
    scale: f32,
    dpi: f32,

    win_rect_px: (i32, i32, i32, i32),
    menu_rect_px: (i32, i32, i32, i32),
    menu_local_dp: Rect,
    item_rects_local_dp: Vec<Rect>,
    hovered_idx: Option<usize>,
    overlay_dirty: bool,
    shown: bool,
    waiting_patch: bool,
    has_patch: bool,
    close_on_item_click: bool,
    passive: bool,
    open_from_px: (f32, f32),
    opened_at: Instant,
    was_lbtn_down: bool,
    was_rbtn_down: bool,
}

impl SmoothGlassPopup {
    pub fn new(dpi: f32) -> Result<Self> {
        ensure_dispatcher_queue()?;
        let hinst = unsafe { GetModuleHandleW(None)? };
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        unsafe {
            let _ = RegisterClassW(&wc);
        }
        let ex_style = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        let hwnd = unsafe {
            CreateWindowExW(
                ex_style,
                CLASS_NAME,
                w!("SmoothUGlassMenu"),
                WS_POPUP,
                0,
                0,
                16,
                16,
                None,
                None,
                Some(hinst.into()),
                None,
            )?
        };
        let events = Rc::new(RefCell::new(PopupEvents::default()));
        let scale = (dpi / 96.0).max(0.5);
        let mut wnd_state = Box::new(PopupWndState {
            scale,
            passive: false,
            allow_drag_capture: false,
            has_capture: false,
            tracking_leave: false,
            events: events.clone(),
        });
        unsafe {
            SetWindowLongPtrW(
                hwnd,
                GWLP_USERDATA,
                wnd_state.as_mut() as *mut PopupWndState as isize,
            );
        }
        let compositor = Compositor::new()?;
        let interop: ICompositorDesktopInterop = compositor.cast()?;
        let target = unsafe { interop.CreateDesktopWindowTarget(hwnd, true)? };
        let glass = SmoothGlass::new(&compositor, (256.0, 256.0))?;
        target.SetRoot(&glass.root)?;

        Ok(Self {
            hwnd,
            wnd_state,
            events,
            compositor,
            _target: target,
            glass,
            overlay: None,
            wall: None,
            motion: Motion::default(),
            liquid: Liquid::default(), // Verbatim Smooth-U defaults!
            tint: ColorF::WHITE.with_alpha(0.52),
            apple_edge: AppleGlassEdgeParams::default(),
            dark: false,
            scale,
            dpi,
            win_rect_px: (0, 0, 16, 16),
            menu_rect_px: (0, 0, 16, 16),
            menu_local_dp: Rect::default(),
            item_rects_local_dp: Vec::new(),
            hovered_idx: None,
            overlay_dirty: false,
            shown: false,
            waiting_patch: false,
            has_patch: false,
            close_on_item_click: true,
            passive: false,
            open_from_px: (0.0, 0.0),
            opened_at: Instant::now(),
            was_lbtn_down: false,
            was_rbtn_down: false,
        })
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn is_open(&self) -> bool {
        self.glass.visible() || self.glass.leaving() || self.waiting_patch
    }

    pub fn is_leaving(&self) -> bool {
        self.glass.leaving()
    }

    /// Synchronizes the highlighted row index (e.g. from owner keyboard navigation) and
    /// schedules an overlay redraw if it changed.
    pub fn set_hovered_idx(&mut self, idx: Option<usize>) {
        if self.hovered_idx != idx {
            self.hovered_idx = idx;
            self.overlay_dirty = true;
        }
    }

    /// Updates the popup's physical screen menu rect in-place (for tests/inspection).
    pub fn menu_rect_px(&self) -> (i32, i32, i32, i32) {
        self.menu_rect_px
    }

    /// Computes physical screen `(origin_pt, anchor_x, anchor_y)` for an anchored popup
    /// (menu or tooltip) against desktop monitor `work` (`rcWork`), **never** clamping to
    /// the parent window boundary. Prefers below `anchor_px`; flips above only when it
    /// would leave `work.bottom` and there is room above.
    pub fn place_anchored_in_work(
        anchor_px: RECT,
        menu_w_px: i32,
        menu_h_px: i32,
        gap_px: i32,
        align_x: f32,
        work: RECT,
    ) -> (POINT, f32, f32) {
        let ax = align_x.clamp(0.0, 1.0);
        let aw = anchor_px.right - anchor_px.left;
        let raw_x = if ax <= 0.001 {
            anchor_px.left
        } else if ax >= 0.999 {
            anchor_px.right - menu_w_px
        } else {
            anchor_px.left + ((aw - menu_w_px) as f32 * ax).round() as i32
        };
        let mx = raw_x.clamp(work.left, (work.right - menu_w_px).max(work.left));

        let mut my = anchor_px.bottom + gap_px;
        let mut ay = 0.0;
        if my + menu_h_px > work.bottom && anchor_px.top - gap_px - menu_h_px >= work.top {
            my = anchor_px.top - gap_px - menu_h_px;
            ay = 1.0;
        }
        my = my.clamp(work.top, (work.bottom - menu_h_px).max(work.top));
        (POINT { x: mx, y: my }, ax, ay)
    }

    /// Forces the Direct2D overlay swapchain to redraw on the next `tick()`.
    pub fn mark_overlay_dirty(&mut self) {
        self.overlay_dirty = true;
    }

    /// Replaces the popup-local hit rects (menu-local dp, without `PAD_DP`) while staying open.
    pub fn set_item_rects_local_dp(&mut self, rects: Vec<Rect>) {
        self.item_rects_local_dp = rects
            .into_iter()
            .map(|r| Rect::new(r.x + PAD_DP, r.y + PAD_DP, r.w, r.h))
            .collect();
    }

    /// Marks this popup as a non-interactive passive tooltip (click-through, ignores outside clicks).
    pub fn set_passive(&mut self, passive: bool) {
        self.passive = passive;
        self.wnd_state.passive = passive;
        unsafe {
            let cur = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let want = if passive {
                cur | (WS_EX_TRANSPARENT.0 as isize)
            } else {
                cur & !(WS_EX_TRANSPARENT.0 as isize)
            };
            if want != cur {
                SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, want);
                let _ = SetWindowPos(
                    self.hwnd,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
        }
    }

    /// Enables mouse capture while dragging inside this popup (e.g. color-picker HSV sliders).
    pub fn set_allow_drag_capture(&mut self, allow: bool) {
        self.wnd_state.allow_drag_capture = allow;
    }

    /// Immediately hides the popup without waiting for close animation (used for tooltips).
    pub fn hide_immediate(&mut self) {
        if self.is_open() {
            self.finish_hide();
        }
    }

    /// Computes the desktop monitor work area (`rcWork`) containing physical screen point `pt`.
    pub fn monitor_work_area(pt: POINT) -> RECT {
        let hmon = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if unsafe { GetMonitorInfoW(hmon, &mut mi) }.as_bool() {
            mi.rcWork
        } else {
            RECT { left: 0, top: 0, right: 1920, bottom: 1080 }
        }
    }

    /// Sets the Smooth-U Liquid Glass parameters verbatim (hot update, no rebuild!).
    pub fn set_liquid(&mut self, liquid: Liquid) {
        if self.liquid != liquid {
            self.liquid = liquid;
            self.glass.tune(liquid);
        }
    }

    /// Sets the context-menu veil color (mask RGB + tint alpha) resolved from `GlassSurfaceRole::ContextMenu`.
    pub fn set_tint(&mut self, tint: ColorF) {
        self.tint = tint;
    }

    /// Sets the verbatim AppleGlass-17 highlight & side-darkening parameters (hot update!).
    pub fn set_apple_edge(&mut self, edge: AppleGlassEdgeParams) {
        if self.apple_edge != edge {
            self.apple_edge = edge;
            self.glass.set_apple_edge(edge);
        }
    }

    /// Opens the popup at physical screen point `screen_pt`, clamping ONLY to monitor `rcWork`
    /// so context menus extend freely **outside** the main window!
    #[allow(clippy::too_many_arguments)]
    pub fn show_at(
        &mut self,
        owner_hwnd: HWND,
        screen_pt: POINT,
        menu_w_dp: f32,
        menu_h_dp: f32,
        radius_dp: f32,
        item_rects_menu_local_dp: Vec<Rect>,
        dpi: f32,
        dark: bool,
    ) -> Result<()> {
        self.show_at_with_placement(
            owner_hwnd,
            screen_pt,
            menu_w_dp,
            menu_h_dp,
            radius_dp,
            item_rects_menu_local_dp,
            dpi,
            dark,
            PopupPlacement::CursorFlip,
            true,
        )
    }

    /// Opens the popup at physical screen point `screen_pt` with explicit placement policy
    /// (clamping strictly to monitor `rcWork`, NEVER to parent window bounds!) and click behavior.
    #[allow(clippy::too_many_arguments)]
    pub fn show_at_with_placement(
        &mut self,
        owner_hwnd: HWND,
        screen_pt: POINT,
        menu_w_dp: f32,
        menu_h_dp: f32,
        radius_dp: f32,
        item_rects_menu_local_dp: Vec<Rect>,
        dpi: f32,
        dark: bool,
        placement: PopupPlacement,
        close_on_item_click: bool,
    ) -> Result<()> {
        let dpi = dpi.max(72.0);
        let scale = dpi / 96.0;
        self.dpi = dpi;
        self.scale = scale;
        self.dark = dark;
        self.wnd_state.scale = scale;
        self.wnd_state.allow_drag_capture = false;
        self.close_on_item_click = close_on_item_click;
        self.set_passive(false);

        // Keep this floating popup owned by `owner_hwnd` (still WS_POPUP so it overflows freely
        // outside the window to monitor `rcWork`, while never stealing foreground/activation!).
        if !owner_hwnd.0.is_null() {
            unsafe {
                let _ = SetWindowLongPtrW(self.hwnd, GWLP_HWNDPARENT, owner_hwnd.0 as isize);
            }
        }

        let menu_w_px = (menu_w_dp * scale).round() as i32;
        let menu_h_px = (menu_h_dp * scale).round() as i32;
        let pad_px = (PAD_DP * scale).round() as i32;

        // Clamp strictly to MONITOR work area (never to parent window!).
        let work = Self::monitor_work_area(screen_pt);
        let (mx, my, ax, ay) = match placement {
            PopupPlacement::CursorFlip => {
                let mut mx = screen_pt.x;
                let mut my = screen_pt.y;
                let mut flip_x = false;
                let mut flip_y = false;
                if mx + menu_w_px > work.right {
                    mx = (screen_pt.x - menu_w_px).max(work.left);
                    flip_x = true;
                }
                if my + menu_h_px > work.bottom {
                    my = (screen_pt.y - menu_h_px).max(work.top);
                    flip_y = true;
                }
                mx = mx.clamp(work.left, (work.right - menu_w_px).max(work.left));
                my = my.clamp(work.top, (work.bottom - menu_h_px).max(work.top));
                (mx, my, if flip_x { 1.0 } else { 0.0 }, if flip_y { 1.0 } else { 0.0 })
            }
            PopupPlacement::DesktopClamp { anchor_x, anchor_y } => {
                let mx = screen_pt.x.clamp(work.left, (work.right - menu_w_px).max(work.left));
                let my = screen_pt.y.clamp(work.top, (work.bottom - menu_h_px).max(work.top));
                (mx, my, anchor_x.clamp(0.0, 1.0), anchor_y.clamp(0.0, 1.0))
            }
        };

        let wx = mx - pad_px;
        let wy = my - pad_px;
        let ww = (menu_w_px + pad_px * 2).max(4);
        let wh = (menu_h_px + pad_px * 2).max(4);

        self.menu_rect_px = (mx, my, menu_w_px, menu_h_px);
        self.win_rect_px = (wx, wy, ww, wh);
        self.menu_local_dp = Rect::new(PAD_DP, PAD_DP, menu_w_dp, menu_h_dp);
        self.item_rects_local_dp = item_rects_menu_local_dp
            .into_iter()
            .map(|r| Rect::new(r.x + PAD_DP, r.y + PAD_DP, r.w, r.h))
            .collect();

        // Backing bitmap for this popup (Smooth-U uses screen-sized Bitmap; we scope it to the
        // popup's own capture window so RAM stays tiny & patch() uploads instantaneously!).
        let wall = Bitmap::new(ww as u32, wh as u32, vec![if dark { 32 } else { 235 }; (ww * wh * 4) as usize]);
        self.wall = Some(wall.clone());

        let palette = SmoothPalette::tinted(dark, self.tint);
        self.glass.resize_overlay(ww as f32, wh as f32)?;
        self.glass.style(self.liquid, wall, scale, 1.0, &palette)?;
        self.glass.set_apple_edge(self.apple_edge);
        self.glass.set_anchor(ax, ay)?;

        let full_shape = Shape {
            rect: Rect::new(pad_px as f32, pad_px as f32, menu_w_px as f32, menu_h_px as f32),
            radius: radius_dp * scale,
        };
        self.glass.move_to(full_shape, None)?;
        self.open_from_px = (
            full_shape.rect.x + full_shape.rect.w * ax,
            full_shape.rect.y + full_shape.rect.h * ay,
        );

        let overlay = if let Some(mut ov) = self.overlay.take() {
            ov.ensure_size(ww as u32, wh as u32, dpi)?;
            ov
        } else {
            D2DOverlay::new(&self.compositor, ww as u32, wh as u32, dpi)?
        };
        let children = self.glass.own.content.Children()?;
        children.RemoveAll()?;
        children.InsertAtTop(&overlay.visual)?;
        self.overlay = Some(overlay);

        unsafe {
            let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), wx, wy, ww, wh, SWP_NOACTIVATE);
        }

        // Start Smooth-U `glass_worker` capture targeting THIS popup window in slot 1
        // without clobbering the live sidebar capture in slot 0!
        capture::glass_soon();
        capture::upsert_glass_slot(
            owner_hwnd,
            SMOOTH_POPUP_SCREEN_ID,
            (wx, wy, ww, wh),
            1,
            Some((0, 0, ww, wh)),
            vec![self.hwnd.0 as isize],
        );
        capture::glass_from_scratch();
        capture::glass_stir();

        *self.events.borrow_mut() = PopupEvents::default();
        self.wnd_state.tracking_leave = false;
        self.hovered_idx = None;
        self.overlay_dirty = true;
        self.shown = false;
        self.waiting_patch = true;
        self.has_patch = false;
        self.opened_at = Instant::now();
        self.was_lbtn_down = unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 };
        self.was_rbtn_down = unsafe { (GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0 };
        Ok(())
    }

    /// Applies incoming Smooth-U `GlassPiece` patches straight onto the GPU texture!
    pub fn patch_pieces(&mut self, pieces: &[GlassPiece]) {
        let Some(wall) = self.wall.as_ref() else {
            return;
        };
        let mut any = false;
        for p in pieces {
            if p.screen == SMOOTH_POPUP_SCREEN_ID {
                if LiquidGpu::patch(wall, p.at, &p.bgra) {
                    self.glass.update_wall(wall, Some(p.at));
                    any = true;
                }
            }
        }
        if any {
            self.has_patch = true;
        }
    }

    /// Smooth-U verbatim `pop_out()` close animation!
    pub fn begin_close(&mut self) {
        if self.glass.visible() {
            let _ = self.glass.pop_out(self.motion.popover(), self.motion.retreat());
        } else if self.waiting_patch {
            self.waiting_patch = false;
            self.finish_hide();
        }
    }

    fn finish_hide(&mut self) {
        self.shown = false;
        self.waiting_patch = false;
        self.hovered_idx = None;
        self.wnd_state.tracking_leave = false;
        if self.wnd_state.has_capture {
            self.wnd_state.has_capture = false;
            unsafe {
                let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture();
            }
        }
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_HIDEWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        capture::clear_glass_slot(SMOOTH_POPUP_SCREEN_ID, 1);
    }

    /// Ticks Smooth-U's `Glass` lens, hover, clicks, outside-click dismissal, and `pop_in`/`pop_out`.
    pub fn tick(&mut self, draw_fn: &mut PopupDrawFn<'_>) -> PopupOutcome {
        if !self.is_open() {
            return PopupOutcome::Closed;
        }
        let now = Instant::now();

        if self.waiting_patch
            && (self.has_patch
                || now.saturating_duration_since(self.opened_at) >= std::time::Duration::from_millis(24))
        {
            self.waiting_patch = false;
            self.shown = true;
            unsafe {
                let (wx, wy, ww, wh) = self.win_rect_px;
                let _ = SetWindowPos(
                    self.hwnd,
                    Some(HWND_TOPMOST),
                    wx,
                    wy,
                    ww,
                    wh,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
            let _ = self.glass.pop_in(
                self.open_from_px,
                self.motion.popover(),
                self.motion.panel(),
            );
        }

        if self.glass.visible() {
            let (cursor_dp, clicked_dp, drag_dp, released, left) = {
                let mut ev = self.events.borrow_mut();
                let c = ev.cursor_local_dp.take();
                let clk = ev.clicked_local_dp.take();
                let d = ev.drag_local_dp.take();
                let rel = ev.released;
                ev.released = false;
                let l = ev.cursor_left;
                ev.cursor_left = false;
                (c, clk, d, rel, l)
            };
            if !self.passive {
                if let Some((lx, ly)) = cursor_dp {
                    let nh = self
                        .item_rects_local_dp
                        .iter()
                        .position(|r| r.contains(lx, ly));
                    if nh != self.hovered_idx {
                        self.hovered_idx = nh;
                        self.overlay_dirty = true;
                    }
                } else if left && self.hovered_idx.is_some() {
                    self.hovered_idx = None;
                    self.overlay_dirty = true;
                }
                if let Some((lx, ly)) = drag_dp {
                    self.overlay_dirty = true;
                    return PopupOutcome::Drag(lx - PAD_DP, ly - PAD_DP);
                }
                if released {
                    return PopupOutcome::Release;
                }
                if let Some((lx, ly)) = clicked_dp {
                    if let Some(idx) = self
                        .item_rects_local_dp
                        .iter()
                        .position(|r| r.contains(lx, ly))
                    {
                        if self.close_on_item_click {
                            self.begin_close();
                        } else {
                            self.overlay_dirty = true;
                        }
                        return PopupOutcome::Clicked(idx);
                    } else if !self.menu_local_dp.contains(lx, ly) {
                        self.begin_close();
                        return PopupOutcome::Dismissed;
                    }
                }

                let lbtn_down = unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 };
                let rbtn_down = unsafe { (GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0 };
                let lbtn_edge = lbtn_down && !self.was_lbtn_down;
                let rbtn_edge = rbtn_down && !self.was_rbtn_down;
                self.was_lbtn_down = lbtn_down;
                self.was_rbtn_down = rbtn_down;
                if lbtn_edge || rbtn_edge {
                    let mut pt = POINT::default();
                    unsafe {
                        let _ = GetCursorPos(&mut pt);
                    }
                    let (mx, my, mw, mh) = self.menu_rect_px;
                    let inside = pt.x >= mx && pt.x < mx + mw && pt.y >= my && pt.y < my + mh;
                    if !inside {
                        self.begin_close();
                        return PopupOutcome::Dismissed;
                    }
                }
            }
        }

        if self.overlay_dirty {
            if let Some(ov) = self.overlay.as_mut() {
                ov.render(self.menu_local_dp, self.hovered_idx, draw_fn);
            }
            self.overlay_dirty = false;
        }

        let _ = self.glass.tick(now);

        if self.shown && !self.glass.visible() && !self.glass.leaving() {
            self.finish_hide();
            return PopupOutcome::Closed;
        }
        PopupOutcome::Open
    }
}

impl Drop for SmoothGlassPopup {
    fn drop(&mut self) {
        self.overlay = None;
        unsafe {
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_gpu_motion_pin_exact() {
        ensure_dispatcher_queue().unwrap();
        let Ok(c) = Compositor::new() else { return };
        let gpu = LiquidGpu::shared().expect("LiquidGpu::shared must succeed");
        let mut lens = super::super::gpu::GpuLens::new(&c, gpu, 4, 4).unwrap();
        let wall = Bitmap::new(
            320,
            240,
            (0..320 * 240)
                .flat_map(|i| [(i % 320) as u8, (i / 320) as u8, 121, 255])
                .collect(),
        );
        let mut params = Liquid {
            refraction: 50.,
            depth: 26.,
            dispersion: 38.6,
            frost: 11.4,
            light_angle: -174.,
            light_intensity: 0.,
            splay: 42.,
            border: 100.,
        };
        let bounds = Rect::new(10., 8., 300., 232.);
        lens.probe = Some((150, 162, [0; 4]));
        for frost in [0., 11.4] {
            params.frost = frost;
            let mut previous = None;
            for i in (0..=30).chain((0..30).rev()) {
                let t = i as f32 / 30.;
                let shape = Shape {
                    rect: Rect::new(104. - 75. * t, 134. - 110. * t, 112. + 150. * t, 76. + 110. * t),
                    radius: 30.,
                };
                lens.render(&wall, (320., 240.), shape, bounds, &params, 1., true)
                    .unwrap();
                let pixel = lens.probe.unwrap().2;
                assert!(
                    pixel[0].abs_diff(160) <= 2 && pixel[1].abs_diff(170) <= 2 && pixel[3] == 255,
                    "{pixel:?}"
                );
                assert_eq!(*previous.get_or_insert(pixel), pixel);
            }
        }
        LiquidGpu::release();
    }

    #[test]
    fn smooth_popup_opens_outside_parent_and_animates() {
        let mut popup = SmoothGlassPopup::new(96.0).expect("SmoothGlassPopup::new");
        let pt = POINT { x: 760, y: 200 };
        popup
            .show_at(
                HWND::default(),
                pt,
                212.0,
                220.0,
                14.0,
                vec![Rect::new(8.0, 10.0, 196.0, 36.0)],
                96.0,
                false,
            )
            .expect("show_at must succeed");
        let (mx, _my, mw, _mh) = popup.menu_rect_px;
        assert!(mx + mw > 800, "menu must extend beyond parent boundary: mx={mx}, mw={mw}");
        popup.begin_close();
        capture::stop_glass();
        drop(popup);
        LiquidGpu::release();
    }

    #[test]
    fn place_anchored_in_work_overflows_parent_window_and_flips_only_at_screen_edge() {
        let work = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
        // Parent window ends at x=800, y=600. Anchor is near bottom-right of parent window:
        let anchor_px = RECT { left: 700, top: 560, right: 790, bottom: 592 };
        let (pt, ax, ay) = SmoothGlassPopup::place_anchored_in_work(anchor_px, 220, 260, 4, 0.0, work);
        // Must overflow BOTH parent bottom (600) and parent right (800) because monitor has room!
        assert_eq!(pt.x, 700);
        assert_eq!(pt.y, 596);
        assert!(pt.x + 220 > 800, "must overflow parent right edge");
        assert!(pt.y + 260 > 600, "must overflow parent bottom edge");
        assert_eq!(ax, 0.0);
        assert_eq!(ay, 0.0);

        // End-aligned menu stays aligned to anchor.right and overflows parent left if needed.
        let end_anchor = RECT { left: 10, top: 200, right: 100, bottom: 232 };
        let (pt_end, ax_end, _) = SmoothGlassPopup::place_anchored_in_work(end_anchor, 220, 120, 4, 1.0, work);
        assert_eq!(pt_end.x, 0, "clamps only to monitor work.left");
        assert_eq!(ax_end, 1.0);

        // Only flips above when hitting MONITOR work.bottom (1040), not parent bottom.
        let bottom_anchor = RECT { left: 400, top: 960, right: 520, bottom: 992 };
        let (pt_flip, _, ay_flip) = SmoothGlassPopup::place_anchored_in_work(bottom_anchor, 200, 200, 4, 0.0, work);
        assert_eq!(pt_flip.y, 960 - 4 - 200);
        assert_eq!(ay_flip, 1.0);
    }

    #[test]
    fn smooth_popup_never_activates_and_toggles_passive_click_through() {
        let mut popup = SmoothGlassPopup::new(96.0).expect("SmoothGlassPopup::new");
        let ex = unsafe { GetWindowLongPtrW(popup.hwnd(), GWL_EXSTYLE) } as u32;
        assert_ne!(ex & WS_EX_NOACTIVATE.0, 0, "popup must have WS_EX_NOACTIVATE");
        assert_ne!(ex & WS_EX_TOOLWINDOW.0, 0, "popup must have WS_EX_TOOLWINDOW");
        assert_ne!(ex & WS_EX_TOPMOST.0, 0, "popup must have WS_EX_TOPMOST");

        // WM_MOUSEACTIVATE must always return MA_NOACTIVATE (3) so owner window keeps focus.
        let ma = unsafe {
            windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                popup.hwnd(),
                0x0021,
                Some(WPARAM(0)),
                Some(LPARAM(0)),
            )
        };
        assert_eq!(ma.0, 3, "WM_MOUSEACTIVATE must return MA_NOACTIVATE (3)");

        popup.set_passive(true);
        let ex_passive = unsafe { GetWindowLongPtrW(popup.hwnd(), GWL_EXSTYLE) } as u32;
        assert_ne!(ex_passive & WS_EX_TRANSPARENT.0, 0, "passive tooltip must be click-through");
        popup.set_passive(false);
        let ex_interactive = unsafe { GetWindowLongPtrW(popup.hwnd(), GWL_EXSTYLE) } as u32;
        assert_eq!(ex_interactive & WS_EX_TRANSPARENT.0, 0, "interactive popup must receive clicks");

        drop(popup);
        LiquidGpu::release();
    }
}
