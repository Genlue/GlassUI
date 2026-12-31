//! Platform-agnostic shared core for the merged Liquid Glass UI architecture.
//!
//! Zero platform dependencies: compiles cleanly to Windows `.dll`, Android `.so`,
//! and macOS `.xcframework`, providing a single source of truth for:
//! - Optical glass tokens (`LiquidGlassTokens` / `LiquidGlass`)
//! - Theme contract & accent presets (`follow_system_accent = false`)
//! - Folme-compatible physics springs (`GlassMotion`)
//! - 16-byte aligned GPU constant buffer structs & C ABI (`extern "C"`)
//! - Lightweight layout primitives

pub mod abi;
pub mod chrome;
pub mod layout;
pub mod motion;
pub mod theme;
pub mod tokens;

pub use abi::*;
pub use chrome::*;
pub use layout::*;
pub use motion::*;
pub use theme::*;
pub use tokens::*;
