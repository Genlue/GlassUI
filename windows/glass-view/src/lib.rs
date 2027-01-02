//! `glass-view` — declarative retained-view runtime for GlassUI on Windows.
//!
//! Describe `state -> UI` with an [`Element`] tree; the runtime owns reconciliation,
//! layout, hit-testing, event dispatch, focus / text input, animation and the render
//! bridge into `glass-ui` / `glass-win`. Applications never compute rects by hand and
//! never call `layout()`, `hit_test`, `pointer_down`, `begin_d2d`, `present` or
//! `GlassContext`.
//!
//! ```ignore
//! use glass_view::prelude::*;
//!
//! fn main() {
//!     glass_view::host::launch::<MyApp>(Default::default());
//! }
//! ```
//!
//! See `docs/GLASSUI_DECLARATIVE.md` for the full guide, SwiftUI 27 comparison and limits.

mod editor;
pub mod element;
pub mod host;
pub mod layout;
pub mod render;
pub mod runtime;
pub mod shell;
pub mod state;
mod tree;
pub mod uia;

pub use shell::{
    shell_chrome_metrics, shell_detail_rect, shell_nav_items, shell_sidebar_layout,
    shell_sidebar_options, shell_sidebar_rect, sidebar_badge_rect, sidebar_toggle_rect,
    traffic_group_rect, traffic_light_at, traffic_light_rects, window_shell, SidebarItem,
    SidebarSpec, SHELL_HEADER_HEIGHT_DP, SIDEBAR_WIDTH_DP,
};

pub use element::{
    ambient_mesh, area_chart, badge, bar_chart, button, card, checkbox, color_picker, date_picker,
    disclosure,
    divider, donut_chart, for_each, gauge, glass_panel, gregorian_days_in_month,
    gregorian_first_day_weekday, grid, heatmap_chart, hstack, icon, icon_button, if_else,
    image_bgra, list_row, optional, picker, progress, progress_ring, radio_group, rectangle, scatter_chart,
    scroll_view, search_field, secure_field, segmented, selectable_list, slider, slider_range,
    sparkline, spacer, stepper, table, text, text_editor, text_field, top_bar, toggle, tree_view,
    vstack, wrap, zstack, ActionSheetOptions, AlertButton, AlertButtonStyle, AlertOptions,
    DragPhase, Element, KeyEvent, MenuItem, PopoverPlacement, SpringSpec, TextAlign, TreeNode,
};
pub use render::chart_palette;
pub use layout::{
    layout_elements, Align, ApproxTextMeasure, ElementLayout, EngineTextMeasure, FakeTextMeasure,
    Measured, TextMeasure, TextRequest,
};
pub use runtime::{
    BackdropPrimitive, DragAxis, DragState, ActionCx, App, Cx, HitInfo, Runtime, RuntimeOptions,
    ToastKind, ToastOptions, UiaNodeInfo, WindowAction, TOAST_DURATION, TOAST_FADE,
    TOAST_MAX_DURATION, TOAST_MIN_DURATION, TOOLTIP_DELAY,
};
pub use state::{AppCx, Binding, State};

// Re-export the value types declarative apps need (no `glass-ui` imports required).
pub use glass_core::{ColorF, GlassSurfaceRole, IconScale, Rect, TypeScale};
pub use glass_ui::{FontWeight, GlassButtonStyle, Icon};

/// Convenience imports for declarative application code: `use glass_view::prelude::*;`.
///
/// Intentionally excludes low-level layout geometry (`Rect`, `shell_*_rect`), test measurers
/// (`FakeTextMeasure`), and host runtime internals (`Runtime`, `RuntimeOptions`), which remain
/// available under `glass_view::{layout, runtime, shell}` for tests and custom hosts.
pub mod prelude {
    pub use crate::element::*;
    pub use crate::render::chart_palette;
    pub use crate::shell::{
        window_shell, SidebarItem, SidebarSpec, SHELL_HEADER_HEIGHT_DP, SIDEBAR_WIDTH_DP,
    };
    pub use crate::layout::Align;
    pub use crate::runtime::{ActionCx, App, Cx, ToastKind, ToastOptions, WindowAction};
    pub use crate::state::{AppCx, Binding, State};
    pub use glass_core::{
        set_ui_scale, ui_scale, ColorF, GlassSurfaceRole, IconScale, TypeScale,
    };
    pub use glass_ui::{FontWeight, GlassButtonStyle, Icon};
}
