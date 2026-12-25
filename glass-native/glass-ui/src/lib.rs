//! `glass-ui` — Reusable native Windows Liquid Glass component library.
//!
//! Strictly maps 1:1 to:
//! - macOS **SwiftUI 27** (`GlassEffectContainer`, `.buttonStyle(.glass / .glassProminent)`,
//!   `.toolbar`, `NavigationSplitView`, `Toggle`, `Slider`, `Picker(.segmented)`, etc.)
//! - Android **miuix-glass** (`GlassEffectContainer`, `GlassIconButton`, `GlassFloatingToolbar`,
//!   `GlassContextMenu`, `GlassCommandPalette`, `GlassToast`, `GlassCard`, etc.)
//!
//! Every interactive glass control is rendered through `glass-win`'s D3D11/HLSL optical core
//! with pure vertical top/bottom specular highlights and zero CPU readback auto-contrast.

pub mod button;
pub mod card;
pub mod chrome;
pub mod container;
pub mod controls;
pub mod input;
pub mod overlays;
pub mod popovers;
pub mod primitives;
pub mod scrollbar;
pub mod selectors;
pub mod toolbar;

pub use button::{GlassButton, GlassButtonStyle, GlassIconButton};
pub use card::{GlassBadge, GlassCard, GlassSectionHeader};
pub use chrome::{DockedSidebar, HistoryNavCapsule, SidebarNavItem, SidebarToggleCapsule, TrafficLights};
pub use container::GlassEffectContainer;
pub use controls::{GlassSegmentedPicker, GlassSlider, GlassToggle};
pub use input::{
    draw_input_label, position_ime_candidate, read_ime_comp_str, read_ime_cursor,
    read_ime_result_str, GlassSearchField, GlassSecureField, GlassTextField, TextInputState,
};
pub use overlays::{CommandEntry, ContextMenuItem, GlassCommandPalette, GlassContextMenu, GlassToast};
pub use popovers::{GlassAlert, GlassDisclosureGroup, GlassPopover, GlassSheet, GlassTooltip};
pub use primitives::{
    draw_icon, draw_text, fill_rect, fill_rrect, make_linear_gradient, make_radial_gradient,
    scale_about_center, stroke_rrect, GlassContext, Icon,
};
pub use scrollbar::{GlassScrollbar, ScrollbarState};
pub use selectors::{GlassColorPicker, GlassGauge, GlassPicker, GlassProgressView, GlassStepper};
pub use toolbar::{GlassToolbar, ToolbarItem};
