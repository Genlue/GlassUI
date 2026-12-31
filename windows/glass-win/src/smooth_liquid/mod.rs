//! Verbatim port of `Walifun/Smooth-U` Liquid Glass engine (`v0.7.0`).
//!
//! Includes:
//! - `motion`: `Spring`, `Animated`, `Motion`, `Style`, `Speed`
//! - `live`: `Area`, `around`, `roaming`, `changed`, `cut`, `holds`, `Pace`, `Rush`
//! - `gpu`: `LiquidGpu`, `GpuLens`, `Bitmap`, `Liquid`, `Shape` (verbatim HLSL shaders)
//! - `capture`: `MagCapture`, `glass_worker`, `set_glass_target`, `set_glass_areas`, `glass_frame_done`, `stop_glass`
//! - `glass`: `SmoothGlass`, `SmoothPalette`, `pop_in`, `pop_out`, `put`, `drive`, `fade`, `zoom`
//! - `popup`: `SmoothGlassPopup` (out-of-window OS-level floating Liquid Glass menu)

pub mod capture;
pub mod glass;
pub mod gpu;
pub mod live;
pub mod motion;
pub mod popup;
pub mod sidebar;

pub use capture::{
    clear_glass_slot, drain_glass_frames, glass_epoch, glass_frame_done, glass_from_scratch,
    glass_soon, glass_stir, glass_worker, set_glass_areas, set_glass_target, stop_glass,
    upsert_glass_slot, GlassAreas, GlassPiece, MagCapture, WM_SMOOTH_GLASS_FRAME,
};
pub use glass::{SmoothGlass, SmoothPalette};
pub use gpu::{Bitmap, GpuLens, Liquid, LiquidGpu, Shape};
pub use live::{around, changed, cut, holds, roaming, touch, Area, Pace, Rush};
pub use motion::{Animated, Motion, Speed, Spring, Style};
pub use popup::{
    PopupDrawFn, PopupOutcome, PopupPlacement, SmoothGlassPopup, SMOOTH_POPUP_SCREEN_ID,
};
pub use sidebar::{
    shutdown_glass_runtime, SidebarFrameResult, SidebarLiquid, SMOOTH_SIDEBAR_SCREEN_ID,
};

/// Ensures a `DispatcherQueue` exists on the current thread for `Windows.UI.Composition`.
pub fn ensure_dispatcher_queue() -> windows::core::Result<()> {
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DispatcherQueueOptions, DQTAT_COM_STA,
        DQTYPE_THREAD_CURRENT,
    };
    thread_local! {
        static DQ_INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    DQ_INIT.with(|done| {
        if done.get() {
            return Ok(());
        }
        let opts = DispatcherQueueOptions {
            dwSize: std::mem::size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        };
        if let Ok(ctrl) = unsafe { CreateDispatcherQueueController(opts) } {
            std::mem::forget(ctrl);
        }
        done.set(true);
        Ok(())
    })
}
