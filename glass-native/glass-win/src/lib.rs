//! Native Windows D3D11 + Direct2D + DirectWrite + Windows.UI.Composition Liquid Glass engine.
//!
//! Unified architecture:
//! - `smooth_liquid`: verbatim `Walifun/Smooth-U` Liquid Glass engine (`Glass::Liquid`),
//!   live `MagCapture` subprocess (`MW_FILTERMODE_EXCLUDE`), and OS-level `SmoothGlassPopup`.
//! - `engine` + `shaders` + `backdrop`: hardware-accelerated in-app D3D11/D2D renderer running
//!   Smooth-U optics + verbatim `AppleGlass-17` highlight & side-darkening.

pub mod backdrop;
pub mod engine;
pub mod png;
pub mod shaders;
pub mod smooth_liquid;

pub use backdrop::{BackdropPool, GpuTarget};
pub use engine::GlassEngine;
pub use smooth_liquid::{
    ensure_dispatcher_queue, LiquidGpu, PopupDrawFn, PopupOutcome, PopupPlacement, SmoothGlass,
    SmoothGlassPopup, SMOOTH_POPUP_SCREEN_ID,
};
