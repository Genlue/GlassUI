//! Reusable live-liquid sidebar runtime.
//!
//! This owns the whole previously demo-only flow: monitor-pinned capture slot 0,
//! `ensure_sidebar_liquid_wall`, `upsert_glass_slot` + `glass_stir`, per-move
//! `update_sidebar_liquid`, frame-message backpressure/patching and strict teardown.
//! A host only calls `sync_window` on move/tick and `handle_frame` on `WM_SMOOTH_GLASS_FRAME`.

use glass_core::Rect;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};

use crate::engine::GlassEngine;
use crate::smooth_liquid::capture::{
    clear_glass_slot, drain_glass_frames, glass_frame_done, glass_stir, stop_glass,
    upsert_glass_slot, GlassPiece,
};
use crate::smooth_liquid::gpu::LiquidGpu;
use crate::smooth_liquid::live;
use crate::smooth_liquid::popup::SmoothGlassPopup;

/// Capture slot 0 / screen id dedicated to the docked sidebar.
pub const SMOOTH_SIDEBAR_SCREEN_ID: isize = 0x55_0002;

/// Extra room (dp) captured around the docked sidebar besides the frost radius, so edge
/// refraction / blur taps that bend into view never read past the captured wall region.
const CAPTURE_ROOM_DP: f32 = 24.0;

/// Output of handling one `WM_SMOOTH_GLASS_FRAME` message.
#[derive(Default)]
pub struct SidebarFrameResult {
    /// True on the frame where the sidebar lens first becomes ready (host should redraw once).
    pub became_ready: bool,
    /// Capture pieces belonging to other consumers (for example `SmoothGlassPopup`).
    pub other: Vec<GlassPiece>,
}

/// Last geometry handed to `GlassEngine::update_sidebar_liquid`, so a static window does not
/// re-tune & re-tick the independent `GpuLens` on every host tick.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SidebarLensKey {
    origin: (i32, i32),
    rect: Rect,
    dark: bool,
    ready: bool,
    dpi_scale_bits: u32,
    frost_dp_bits: u32,
}

/// Managed state for the live-liquid sidebar (capture slot 0).
#[derive(Debug, Default)]
pub struct SidebarLiquid {
    mon_rect: Option<(i32, i32, i32, i32)>,
    exclude: Vec<isize>,
    /// Sub-monitor capture area currently registered for slot 0.
    area: Option<(i32, i32, i32, i32)>,
    lens: Option<SidebarLensKey>,
}

impl SidebarLiquid {
    pub const fn new() -> Self {
        Self {
            mon_rect: None,
            exclude: Vec::new(),
            area: None,
            lens: None,
        }
    }

    pub const fn is_active(&self) -> bool {
        self.mon_rect.is_some()
    }

    /// Synchronizes the independent sidebar lens with the current window position / visibility.
    ///
    /// Call on window move, resize, tick, and after `sidebar_liquid_ready` becomes true.
    /// The capture slot stays pinned to the monitor rect, but only the sidebar's own pixel
    /// region (plus blur room) is captured — a full-monitor capture re-reads the whole
    /// desktop each frame and keeps the capture worker busy whenever anything on screen
    /// (clocks, widgets, desktop pets) animates. The main window is excluded from its own
    /// backdrop.
    ///
    /// Pass `visible = false` in screenshot mode, when the sidebar is collapsed, or on teardown.
    pub fn sync_window(
        &mut self,
        engine: &mut GlassEngine,
        owner: HWND,
        sidebar_rect: Rect,
        visible: bool,
        dark: bool,
        exclude: Vec<isize>,
    ) {
        let show = visible && sidebar_rect.w > 2.0 && sidebar_rect.h > 2.0;
        if !show {
            if self.mon_rect.take().is_some() {
                clear_glass_slot(SMOOTH_SIDEBAR_SCREEN_ID, 0);
            }
            self.exclude.clear();
            self.area = None;
            if self.lens.take().is_some() {
                engine.update_sidebar_liquid((0, 0), Rect::default(), false, dark);
            }
            return;
        }

        let hmon = unsafe { MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST) };
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let rc = if unsafe { GetMonitorInfoW(hmon, &mut mi) }.as_bool() {
            mi.rcMonitor
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            }
        };
        let (mx, my) = (rc.left, rc.top);
        let mw = (rc.right - rc.left).max(4);
        let mh = (rc.bottom - rc.top).max(4);
        let mon_rect = (mx, my, mw, mh);

        engine.ensure_sidebar_liquid_wall((mx, my), (mw, mh), dark);

        let mut origin = POINT { x: 0, y: 0 };
        unsafe {
            let _ = ClientToScreen(owner, &mut origin);
        }
        let s = engine.dpi_scale.max(0.01);
        // Sidebar rect in monitor-relative physical pixels.
        let px_rect = Rect::new(
            origin.x as f32 - mx as f32 + sidebar_rect.x * s,
            origin.y as f32 - my as f32 + sidebar_rect.y * s,
            sidebar_rect.w * s,
            sidebar_rect.h * s,
        );
        let room = (engine.sidebar_frost_dp.max(18.0) + CAPTURE_ROOM_DP) * s;
        let area = live::around([px_rect], room, (mw, mh)).unwrap_or((0, 0, mw, mh));

        let mon_changed = self.mon_rect != Some(mon_rect);
        if mon_changed || self.exclude != exclude || self.area != Some(area) {
            self.mon_rect = Some(mon_rect);
            self.exclude = exclude.clone();
            self.area = Some(area);
            // Capture only the sidebar's pixel region (monitor-relative) instead of the
            // whole display; `live::around` keeps it stable in 8 px steps.
            upsert_glass_slot(
                owner,
                SMOOTH_SIDEBAR_SCREEN_ID,
                mon_rect,
                0,
                Some(area),
                exclude,
            );
            glass_stir();
        }

        let ready = engine.sidebar_liquid_ready;
        let key = SidebarLensKey {
            origin: (origin.x, origin.y),
            rect: sidebar_rect,
            dark,
            ready,
            dpi_scale_bits: engine.dpi_scale.to_bits(),
            frost_dp_bits: engine.sidebar_frost_dp.to_bits(),
        };
        if self.lens != Some(key) {
            self.lens = Some(key);
            engine.update_sidebar_liquid((origin.x, origin.y), sidebar_rect, true, dark);
        }
    }

    /// Releases capture backpressure, drains and patches GPU frames for slot 0.
    /// Always call this first in the `WM_SMOOTH_GLASS_FRAME` handler; forward `other` pieces
    /// to a `SmoothGlassPopup` if one is open.
    pub fn handle_frame(&mut self, engine: &mut GlassEngine) -> SidebarFrameResult {
        glass_frame_done();
        let pieces = drain_glass_frames();
        let was_ready = engine.sidebar_liquid_ready;
        let mut other = Vec::new();
        for piece in pieces {
            if piece.screen == SMOOTH_SIDEBAR_SCREEN_ID {
                engine.patch_sidebar_liquid(piece.at, &piece.bgra);
            } else {
                other.push(piece);
            }
        }
        SidebarFrameResult {
            became_ready: !was_ready && engine.sidebar_liquid_ready,
            other,
        }
    }

    /// Removes the capture slot and drops the engine-owned lens (does not call `LiquidGpu::close`).
    pub fn shutdown(&mut self, engine: &mut GlassEngine) {
        if self.mon_rect.take().is_some() {
            clear_glass_slot(SMOOTH_SIDEBAR_SCREEN_ID, 0);
        }
        self.exclude.clear();
        self.area = None;
        self.lens = None;
        engine.update_sidebar_liquid((0, 0), Rect::default(), false, false);
        engine.drop_sidebar_liquid();
    }
}

/// Strict runtime teardown in the required order:
/// `stop_glass()` -> release popup and sidebar lens -> `LiquidGpu::close()`.
///
/// Hosts that use the library capture worker and/or independent `GpuLens` layers should call
/// this once instead of hand-ordering the three steps.
pub fn shutdown_glass_runtime(
    engine: &mut GlassEngine,
    sidebar: &mut SidebarLiquid,
    popup: Option<SmoothGlassPopup>,
) {
    stop_glass();
    drop(popup);
    sidebar.shutdown(engine);
    LiquidGpu::close();
}
