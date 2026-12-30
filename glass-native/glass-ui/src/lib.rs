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

pub mod advanced_inputs;
pub mod button;
pub mod card;
pub mod chrome;
pub mod color_picker;
pub mod container;
pub mod controls;
pub mod data_views;
pub mod forms;
pub mod input;
pub mod inspector;
pub mod navigation;
pub mod overlays;
pub mod pickers_ext;
pub mod popovers;
pub mod primitives;
pub mod scrollbar;
pub mod selectors;
pub mod toolbar;
pub mod widgets;

pub use advanced_inputs::{
    GlassComboBox, GlassNumberPicker, GlassRangeSlider, GlassTickSlider, GlassTokenField,
};
pub use button::{GlassButton, GlassButtonStyle, GlassIconButton};
pub use card::{GlassBadge, GlassCard, GlassSectionHeader};
pub use chrome::{DockedSidebar, HistoryNavCapsule, SidebarNavItem, SidebarToggleCapsule, TrafficLights};
pub use color_picker::{ColorPickerFrame, GlassColorPickerPanel};
pub use container::GlassEffectContainer;
pub use controls::{GlassSegmentedPicker, GlassSlider, GlassToggle};
pub use data_views::{
    GlassAccordion, GlassAreaChart, GlassBadgeOverlay, GlassBarChart, GlassDonutChart,
    GlassDropZone, GlassImageFrame, GlassPagination, GlassReorderList, GlassSwipeRow,
    GlassVirtualGrid, ImageLoadState,
};
pub use forms::{
    GlassCheckbox, GlassDivider, GlassFormSection, GlassKeyHint, GlassLabel, GlassLabeledContent,
    GlassLink, GlassRadioGroup, GlassSearchScopeBar, GlassTextEditor,
};
pub use input::{
    draw_input_label, position_ime_candidate, read_ime_comp_str, read_ime_cursor,
    read_ime_result_str, GlassSearchField, GlassSecureField, GlassTextField, TextInputState,
};
pub use inspector::{GlassInspector, InspectorFrame};
pub use navigation::{
    GlassBreadcrumbBar, GlassListRow, GlassSplitHandle, GlassTabItem, GlassTabItemExt,
    GlassTabView, GlassTable, GlassTreeNode, GlassTreeRow, GlassTreeView,
};
pub use overlays::{
    CommandEntry, ContextMenuItem, GlassCommandPalette, GlassContextMenu, GlassMenuBar,
    GlassSubmenu, GlassToast, RichMenuItem,
};
pub use pickers_ext::{
    GlassActionButtons, GlassMultiDatePicker, GlassRating, GlassTimePicker, TimePickerFrame,
};
pub use popovers::{
    GlassAlert, GlassConfirmationDialog, GlassDisclosureGroup, GlassPopover, GlassSheet,
    GlassTooltip,
};
pub use primitives::{
    concentric_radius, draw_icon, draw_text, fill_rect, fill_rrect, make_linear_gradient,
    make_radial_gradient, press_intensity, press_veil, raw_brush, raw_draw_text, raw_fill_rect,
    raw_fill_rrect, scale_about_center, stroke_rrect, GlassContext, Icon,
};
pub use scrollbar::{GlassScrollbar, ScrollbarState};
pub use selectors::{GlassColorPicker, GlassGauge, GlassPicker, GlassProgressView, GlassStepper};
pub use glass_win::{
    ensure_dispatcher_queue, smooth_liquid, LiquidGpu, PopupDrawFn, PopupOutcome, PopupPlacement,
    SmoothGlass, SmoothGlassPopup, SMOOTH_POPUP_SCREEN_ID,
};
pub use toolbar::{GlassOverflowMenu, GlassToolbar, ResponsiveToolbarFrame, ResponsiveToolbarItem, ToolbarItem};
pub use widgets::{
    GlassAvatar, GlassDatePicker, GlassDesktopWidget, GlassEmptyState, GlassFilterChips,
    GlassMenuButton, GlassSkeleton, GlassSparkline, GlassStatusBanner,
};
