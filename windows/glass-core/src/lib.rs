//! Platform-agnostic shared core for the merged Liquid Glass UI architecture.
//!
//! Zero platform dependencies: compiles cleanly to Windows `.dll`, Android `.so`,
//! and macOS `.xcframework`, providing a single source of truth for:
//! - Optical glass tokens (`LiquidGlassTokens` / `LiquidGlassEffect` / `ResolvedGlassSurface`)
//! - Theme contract & accent presets (`follow_system_accent = false`)
//! - Folme-compatible physics springs (`GlassMotion`)
//! - 16-byte aligned GPU constant buffer structs
//! - Corner-shape resolution (square glass shapes are perfect circles)
//! - Lightweight layout primitives

pub mod appearance;
pub mod chrome;
pub mod contract_generated;
pub mod corner;
pub mod gpu_cb;
pub mod layout;
pub mod motion;
pub mod theme;
pub mod tokens;
pub mod type_scale;

pub use appearance::*;
pub use chrome::*;
pub use contract_generated::*;
pub use corner::*;
pub use gpu_cb::*;
pub use layout::*;
pub use motion::*;
pub use theme::*;
pub use tokens::*;
pub use type_scale::*;
