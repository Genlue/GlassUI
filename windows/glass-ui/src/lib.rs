//! `glass-ui` — Reusable native Windows Liquid Glass component library.
//!
//! Provides SwiftUI 27-inspired and Android miuix-glass-derived components on the native
//! Windows D3D11/Direct2D renderer. It is **not** a retained-view runtime: rendering is
//! immediate-mode with optional implicit-spring state objects and content-closure hosts.
//! See `docs/GLASSUI_WINDOWS_API.md` for exact signatures, phase rules and current limits.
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
pub mod hit;
mod icons;
pub mod input;
pub mod inspector;
pub mod navigation;
pub mod overlays;
pub mod panel;
pub mod pickers_ext;
pub mod popovers;
pub mod primitives;
pub mod response;
pub mod scroll_view;
pub mod scrollbar;
pub mod selectors;
pub mod sidebar;
pub mod state;
pub mod text;
pub mod toolbar;
pub mod widgets;

pub use advanced_inputs::{
    GlassComboBox, GlassNumberPicker, GlassRangeSlider, GlassTickSlider, GlassTokenField,
};
pub use button::{
    icon_button_icon_size, icon_button_icon_size_dp, icon_button_radius, ButtonContentAlign,
    ButtonContentRects, ButtonOptions, GlassButton, GlassButtonStyle, GlassIconButton,
    IconButtonOptions,
};
pub use card::{GlassBadge, GlassCard, GlassSectionHeader};
pub use chrome::{
    DockedSidebar, HistoryNavCapsule, SidebarNavItem, SidebarToggleCapsule, TrafficLights,
};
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
pub use glass_win::{
    ensure_dispatcher_queue, shutdown_glass_runtime, smooth_liquid, LiquidGpu, PopupDrawFn,
    PopupOutcome, PopupPlacement, SidebarFrameResult, SidebarLiquid, SmoothGlass, SmoothGlassPopup,
    SMOOTH_POPUP_SCREEN_ID, SMOOTH_SIDEBAR_SCREEN_ID,
};
pub use hit::HitMap;
pub use input::{
    draw_input_label, position_ime_candidate, read_ime_comp_str, read_ime_cursor,
    read_ime_result_str, search_field_font_size, GlassSearchField, GlassSecureField,
    GlassTextField, InputKey, InputSession, SearchFieldFrame, TextInputState,
    h_scroll_to_keep_caret, map_selection_over_preedit, word_range_at,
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
pub use panel::{GlassPanel, GlassPanelFrame, GlassPanelOptions};
pub use pickers_ext::{
    GlassActionButtons, GlassMultiDatePicker, GlassRating, GlassTimePicker, TimePickerFrame,
};
pub use popovers::{
    GlassAlert, GlassConfirmationDialog, GlassDisclosureGroup, GlassPopover, GlassSheet,
    GlassTooltip, PopoverFrame, PopoverPlacement, SheetFrame, SheetOptions,
    CONTENT_REVEAL_THRESHOLD,
};
pub use primitives::{
    concentric_radius, d2d_session, draw_icon, draw_text, fill_rect, fill_rrect,
    make_linear_gradient, make_radial_gradient, press_intensity, press_veil, raw_brush,
    raw_draw_text, raw_fill_rect, raw_fill_rrect, raw_then_controls, rounded_clip,
    rounded_clip_radius, scale_about_center, stroke_rrect, vertical_fade_mask, GlassContext, Icon,
    IconPath, IconPathCommand,
};
pub use response::Response;
pub use scroll_view::{GlassScrollView, ScrollViewState, SCROLL_DECELERATION, SCROLL_MAX_VELOCITY};
pub use scrollbar::{GlassScrollbar, ScrollbarState};
pub use selectors::{
    GlassColorPicker, GlassGauge, GlassPicker, GlassProgressView, GlassStepper, PickerMenuFrame,
};
pub use sidebar::{
    sidebar_extra_content_top, sidebar_layout, tag_columns, GlassSidebar, SidebarBrandImage,
    SidebarContentArea, SidebarFooter, SidebarLayout, SidebarOptions, SidebarSurface,
};
pub use state::{
    CheckboxState, DisclosureState, OverlayState, SegmentedState, SliderState, ToggleState,
};
pub use text::{
    measure_text, measure_text_weighted, truncate_text, truncate_text_weighted, FontWeight, Text,
    TextMetrics,
};
pub use toolbar::{
    GlassOverflowMenu, GlassToolbar, ResponsiveToolbarFrame, ResponsiveToolbarItem, ToolbarFrame,
    ToolbarItem,
};
pub use widgets::{
    GlassAvatar, GlassDatePicker, GlassDesktopWidget, GlassEmptyState, GlassFilterChips,
    GlassMenuButton, GlassSkeleton, GlassSparkline, GlassStatusBanner,
};
