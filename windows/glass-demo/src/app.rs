//! Application state, hit-testing, and Q弹 spring physics for the 4-page `glass-ui` showcase.

use glass_core::{
    AppleGlassEdgeParams, ChromeMetrics, ColorF, ColorMode, GlassSurfaceRole, LiquidGlassTokens,
    MaskTarget, PressFeedback, Rect, SplitViewLayout, SpringParams, SpringValue, ThemeConfig,
    ACCENT_PRESETS,
};
use glass_ui::{smooth_liquid::Liquid, DisclosureState, ScrollbarState, TextInputState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarPage {
    Overview = 0,
    Controls = 1,
    Optics = 2,
    Mapping = 3,
    Tuning = 4,
}

impl SidebarPage {
    pub const ALL: [Self; 5] = [
        Self::Overview,
        Self::Controls,
        Self::Optics,
        Self::Mapping,
        Self::Tuning,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "概览",
            Self::Controls => "组件库",
            Self::Optics => "光学材质",
            Self::Mapping => "三端映射",
            Self::Tuning => "参数调节",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTarget {
    None,
    TrafficClose,
    TrafficMin,
    TrafficZoom,
    SidebarToggle,
    ThemeToggle,
    NavBack,
    NavForward,
    SidebarItem(usize),
    ToolbarSearch,
    ToolbarToast,
    ToolbarInspector,
    PrimaryAction,
    SecondaryAction,
    SegmentedTab(usize),
    ThemeLight,
    ThemeDark,
    AccentSwatch(usize),
    DemoSwitch(usize),
    CheckboxItem(usize),
    RadioItem(usize),
    ChipItem(usize),
    DemoTabItem(usize),
    ListRowItem(usize),
    FusionToggle,
    FusionItem(usize),
    FusionSlider,
    ShowcaseBtn(usize),
    ShowcaseIconBtn(usize),
    ShowcaseToolbarItem(usize),
    ShowcaseSlider,
    TextField(usize), // 0 = text, 1 = search, 2 = secure
    SearchClear,
    SecureReveal,
    StepperMinus,
    StepperPlus,
    PickerTrigger,
    PickerOption(usize),
    ColorPickerSwatch(usize),
    DisclosureHeader,
    TriggerPopover,
    TriggerSheet,
    TriggerAlert,
    SheetCancel,
    SheetConfirm,
    AlertCancel,
    AlertConfirm,
    ContextMenuItem(usize),
    CommandItem(usize),
    ToastAction,
    ContentScrollbar,
    SidebarScrollbar,
    TuningSlider(usize),
    TopBlurSlider(usize),
    TuningPreset(usize),
    TuningToggle(usize),
    TuningGlobalClarity,
    TuningRoleTab(usize),
    TuningRoleSlider(usize),
    TuningRoleLightColor(usize),
    TuningRoleDarkColor(usize),
    TopBlurLightColor(usize),
    TopBlurDarkColor(usize),
    TuningExportSpecs,
    TriggerConfirmDialog,
    TriggerDateCalendar,
    CalendarPrevMonth,
    CalendarNextMonth,
    CalendarDay(u32),
    ConfirmDialogCancel,
    ConfirmDialogAction(usize),
    ExtRangeSlider,
    ExtTickSlider,
    ExtNumberPrev,
    ExtNumberNext,
    ExtTimeTrigger,
    ExtTimeHourUp,
    ExtTimeHourDn,
    ExtTimeMinUp,
    ExtTimeMinDn,
    ExtRatingStar(u32),
    ExtPaginationPrev,
    ExtPaginationNext,
    ExtPaginationPage(usize),
    ExtAccordionHeader(usize),
    ExtOverflowToggle,
    ExtInspectorToggle,
    ExtInspectorClose,
    ExtCopyAction,
    ExtSwipeToggle,
    ExtSwipeAction(usize),
    ExtTokenRemove(usize),
    ExtTokenAdd,
    ExtComboToggle,
    ExtComboOption(usize),
    ExtOverflowItem(usize),
    ExtRespToolbarItem(usize),
    ExtMenuBarItem(usize),
    ExtMenuBarDropdownItem(usize),
    ExtReorderItem(usize),
    ExtDropZone,
    ExtHelpBtn,
    MenuBtnTrigger,
    MenuBtnDropdownItem(usize),
    BreadcrumbItem(usize),
    TableHeader(usize),
    TableRow(usize),
    TreeRowItem(usize),
    DocsLink,
    /// Opens the custom HSV mask-color picker for `target`'s light (`false`) / dark (`true`) row.
    MaskColorCustom(MaskTarget, bool),
    ColorPickerPanel,
    ColorPickerClose,
    ColorPickerEyedropper,
    ColorPickerSlider(usize),
}

/// Height (dp) of the floating top chrome. Page content scrolls underneath it, so nothing below
/// that line may steal hits from the title-bar drag zone / top capsules.
pub const TOP_BAR_DRAG_H: f32 = 48.0;

/// Floating HSV picker state for a surface's light/dark mask color.
#[derive(Debug, Clone, Copy)]
pub struct MaskColorPicker {
    pub target: MaskTarget,
    pub dark: bool,
    pub h: f32,
    pub s: f32,
    pub v: f32,
    pub eyedropper: bool,
}

pub const TUNING_SLIDER_COUNT: usize = 9;
pub const TOP_BLUR_SLIDER_COUNT: usize = 5;
pub const TUNING_ROLE_SLIDER_COUNT: usize = 11;
pub const TUNING_TOGGLE_COUNT: usize = 4;
pub const TUNING_PRESET_COUNT: usize = 4;
/// Upper ends of the per-role blur / corner-radius sliders (also the Smooth-U `frost` ceiling).
pub const ROLE_BLUR_MAX_DP: f32 = 24.0;
pub const ROLE_RADIUS_MAX_DP: f32 = 32.0;
/// Press-lens (`ControlLens`) slider ranges.
pub const LENS_BOUNCE_MAX: f32 = 0.75;
pub const LENS_DEPTH_MIN_DP: f32 = 4.0;
pub const LENS_DEPTH_SPAN_DP: f32 = 20.0;
pub const LENS_REFR_MIN_DP: f32 = 4.0;
pub const LENS_REFR_SPAN_DP: f32 = 24.0;

/// Mask (veil) color swatches shared by the light and dark rows of the tuning panel.
/// Defaults: light = `#FFFFFF` (index 0), dark = `#000000` (index 4).
pub const MASK_PRESETS: [u32; 8] = [
    0xFFFFFF, // 纯白 (浅色默认)
    0xF2F2F7, // 雾白
    0xE5E7EB, // 冷灰
    0x2C2C2E, // 石墨
    0x000000, // 纯黑 (深色默认)
    0x3482FF, // 海蓝
    0x7C4DFF, // 极光紫
    0xFF5722, // 落日橙
];

pub struct AppState {
    pub theme: ThemeConfig,
    pub selected_accent_idx: usize,
    pub active_tab: usize,
    pub nav_history: Vec<usize>,
    pub nav_cursor: usize,
    pub segmented_idx: usize,
    pub scroll_y: f32,
    pub scroll_target: f32,
    pub max_scroll: f32,
    pub sidebar_scroll_y: f32,
    pub sidebar_scroll_target: f32,
    pub sidebar_max_scroll: f32,
    pub content_scrollbar: ScrollbarState,
    pub sidebar_scrollbar: ScrollbarState,

    pub sidebar_open: bool,
    pub inspector_open: bool,
    pub sidebar_anim: SpringValue,
    pub inspector_anim: SpringValue,

    // Q弹 micro-interaction springs
    pub sidebar_pill_top: SpringValue,
    pub sidebar_pill_bot: SpringValue,
    pub seg_thumb_x: SpringValue,
    pub demo_switch_anim: [SpringValue; 3],
    pub demo_switch_press_anim: [SpringValue; 3],
    pub demo_switch_press_hold: [f32; 3],
    pub showcase_slider_val: f32,
    pub showcase_slider_grab: SpringValue,
    pub showcase_slider_hold: f32,
    pub fusion_slider_grab: SpringValue,
    pub force_grab_preview: bool,
    pub press_feedback: PressFeedback,
    pub pressed_target: HitTarget,
    pub menu_anim: SpringValue,
    pub palette_anim: SpringValue,
    pub toast_anim: SpringValue,

    // Interactive `GlassEffectContainer` liquid fusion lab state!
    pub fusion_merged: bool,
    pub fusion_anim: SpringValue, // 0.0 = separated, 1.0 = deeply fused metaball!
    pub fusion_strength: f32,     // manual spacing/k override 0.0..=1.0
    pub fusion_active_idx: usize,
    pub showcase_active_icon: usize,
    pub showcase_toolbar_active: usize,

    pub demo_switches: [bool; 3],
    // Extended SwiftUI 27 controls state
    pub checkbox_states: [bool; 3],
    pub checkbox_anim: [SpringValue; 3],
    pub radio_selected: usize,
    pub chip_active: usize,
    pub demo_tab_selected: usize,
    /// Tab index pressed / nearest to the drag pointer — committed on release.
    demo_tab_pressed_idx: usize,
    /// Lens slot-space position (same spring drives the resting pill and the press lens).
    pub demo_tab_lens: SpringValue,
    demo_tab_lens_prev: f32,
    /// Press progress (`0` resting pill .. `1` swollen lens; may overshoot slightly for jelly).
    pub demo_tab_press: SpringValue,
    demo_tab_pointer_moved: bool,
    /// Signed squash / stretch handed to the lens (derived from its own velocity).
    pub demo_tab_stretch: f32,
    pub demo_tab_bar_rect: Rect,
    pub selected_list_row: usize,
    pub editor_input: TextInputState,
    pub text_inputs: [TextInputState; 3], // 0 = GlassTextField, 1 = GlassSearchField, 2 = GlassSecureField
    pub focused_input: Option<usize>,     // 0..2 = text_inputs, 3 = editor_input
    pub stepper_value: i32,
    pub picker_open: bool,
    pub picker_selected: usize,
    pub picker_anim: SpringValue,
    pub disclosure: DisclosureState,
    pub show_popover: bool,
    pub popover_anim: SpringValue,
    pub popover_rect: Rect,
    pub show_sheet: bool,
    pub sheet_anim: SpringValue,
    pub show_alert: bool,
    pub alert_anim: SpringValue,
    pub show_confirm_dialog: bool,
    pub confirm_anim: SpringValue,
    pub show_calendar: bool,
    pub calendar_anim: SpringValue,
    pub calendar_day: u32,
    pub calendar_year: i32,
    pub calendar_month: u32,
    pub calendar_prev_rect: Rect,
    pub calendar_next_rect: Rect,
    pub calendar_day_rects: Vec<(u32, Rect)>,
    // Extended SwiftUI 27 showcase state (Page 1 Card 10 + Inspector)
    pub ext_range_lo: f32,
    pub ext_range_hi: f32,
    pub ext_range_active_thumb: usize, // 0 = low, 1 = high
    pub ext_range_lo_grab: SpringValue,
    pub ext_range_hi_grab: SpringValue,
    pub ext_range_rect: Rect,
    pub ext_tick_idx: usize,
    pub ext_tick_pos: SpringValue,
    pub ext_tick_grab: SpringValue,
    pub ext_tick_rect: Rect,
    pub ext_number_val: i32,
    pub ext_number_offset: SpringValue,
    pub ext_number_prev_rect: Rect,
    pub ext_number_next_rect: Rect,
    pub ext_time_hour: u32,
    pub ext_time_min: u32,
    pub ext_time_open: bool,
    pub ext_time_anim: SpringValue,
    pub ext_time_rect: Rect,
    pub ext_time_frame: glass_ui::TimePickerFrame,
    pub ext_rating: u32,
    pub ext_rating_scales: [SpringValue; 5],
    pub ext_rating_rects: Vec<Rect>,
    pub ext_page: usize,
    pub ext_page_pill: SpringValue,
    pub ext_page_prev: Rect,
    pub ext_page_next: Rect,
    pub ext_page_rects: Vec<(usize, Rect)>,
    pub ext_accordion_open: Option<usize>,
    pub ext_accordion_anims: [SpringValue; 2],
    pub ext_accordion_rects: Vec<Rect>,
    pub ext_overflow_open: bool,
    pub ext_overflow_anim: SpringValue,
    pub ext_overflow_trigger: Option<Rect>,
    pub ext_copy_confirmed: f32,
    pub ext_copy_rect: Rect,
    pub ext_inspector_btn_rect: Rect,
    pub ext_inspector_close_rect: Rect,
    pub ext_swipe_open: bool,
    pub ext_swipe_anim: SpringValue,
    pub ext_swipe_rect: Rect,
    pub ext_swipe_action_rects: Vec<Rect>,
    pub ext_tokens: Vec<&'static str>,
    pub ext_token_field_rect: Rect,
    pub ext_token_remove_rects: Vec<Rect>,
    pub ext_combo_open: bool,
    pub ext_combo_anim: SpringValue,
    pub ext_combo_selected: usize,
    pub ext_combo_rect: Rect,
    pub ext_combo_item_rects: Vec<Rect>,
    pub ext_overflow_item_rects: Vec<(usize, Rect)>,
    pub ext_resp_visible_rects: Vec<(usize, Rect)>,
    pub ext_menubar_active: Option<usize>,
    pub ext_menubar_open: bool,
    pub ext_menubar_anim: SpringValue,
    pub ext_menubar_rects: Vec<Rect>,
    pub ext_menubar_item_rects: Vec<Rect>,
    pub ext_reorder_items: Vec<&'static str>,
    pub ext_reorder_rects: Vec<Rect>,
    pub ext_reorder_drag: Option<usize>,
    pub ext_reorder_insert: Option<usize>,
    pub ext_dropzone_rect: Rect,
    pub ext_help_rect: Rect,
    pub menu_btn_open: bool,
    pub menu_btn_anim: SpringValue,
    pub menu_btn_rect: Rect,
    pub menu_btn_item_rects: Vec<Rect>,
    pub breadcrumb_rects: Vec<Rect>,
    pub table_selected_rows: Vec<usize>,
    pub table_sort: Option<(usize, bool)>,
    pub table_header_rects: Vec<Rect>,
    pub table_row_rects: Vec<Rect>,
    pub tree_expanded: bool,
    pub tree_selected: Option<usize>,
    pub tree_row_rects: Vec<Rect>,
    pub docs_link_rect: Rect,
    pub selected_tuning_role: usize,
    pub progress_phase: f32,
    pub hover_timer: f32,
    pub last_hovered: HitTarget,

    pub show_context_menu: bool,
    pub context_menu_pos: (f32, f32),
    pub show_command_palette: bool,
    pub command_selected: usize,
    pub toast_timer: f32,
    pub toast_message: &'static str,

    pub pointer_dp: (f32, f32),
    pub pointer_down: bool,
    pub active_drag: HitTarget,
    pub hovered: HitTarget,

    pub system_dark: bool,
    pub is_maximized: bool,
    pub is_shot_mode: bool,
    pub floating_popup_active: bool,

    // Logical dp geometry cache
    pub win_w_dp: f32,
    pub win_h_dp: f32,
    pub split: SplitViewLayout,
    pub toolbar_rect: Rect,
    pub theme_toggle_rect: Rect,
    pub sidebar_toggle_rect: Rect,
    pub history_nav_rect: Rect,
    pub traffic_rects: [Rect; 3],
    pub traffic_group_rect: Rect,
    pub header_title_x: f32,
    pub primary_btn_rect: Rect,
    pub secondary_btn_rect: Rect,
    pub sidebar_rects: [Rect; 5],
    // Master tuning state (synced live to GlassEngine + Sidebar + SmoothGlassPopup!)
    pub liquid: Liquid,
    pub apple_edge: AppleGlassEdgeParams,
    pub use_smooth_optics: bool,
    pub tuning_slider_rects: [Rect; TUNING_SLIDER_COUNT],
    pub tuning_slider_grab: [SpringValue; TUNING_SLIDER_COUNT],
    pub top_blur_slider_rects: [Rect; TOP_BLUR_SLIDER_COUNT],
    pub top_blur_slider_grab: [SpringValue; TOP_BLUR_SLIDER_COUNT],
    pub tuning_preset_rects: [Rect; TUNING_PRESET_COUNT],
    pub tuning_toggle_rects: [Rect; TUNING_TOGGLE_COUNT],
    pub tuning_toggle_anim: [SpringValue; TUNING_TOGGLE_COUNT],
    pub tuning_toggle_press_anim: [SpringValue; TUNING_TOGGLE_COUNT],
    pub tuning_toggle_press_hold: [f32; TUNING_TOGGLE_COUNT],
    pub tuning_clarity_rect: Rect,
    pub tuning_clarity_grab: SpringValue,
    pub tuning_theme_light_rect: Rect,
    pub tuning_theme_dark_rect: Rect,
    pub tuning_accent_rects: [Rect; 8],
    pub tuning_export_rect: Rect,
    pub tuning_role_tab_rects: [Rect; GlassSurfaceRole::COUNT],
    pub tuning_role_row_rects: [Rect; GlassSurfaceRole::COUNT],
    pub tuning_role_slider_rects: [Rect; TUNING_ROLE_SLIDER_COUNT],
    pub tuning_role_slider_grab: [SpringValue; TUNING_ROLE_SLIDER_COUNT],
    pub tuning_role_light_swatch_rects: [Rect; 8],
    pub tuning_role_dark_swatch_rects: [Rect; 8],
    /// Custom-color swatch buttons trailing the 8 presets (light / dark rows).
    pub mask_picker_custom_light_rect: Rect,
    pub mask_picker_custom_dark_rect: Rect,
    /// Top blur bar mask-color swatch rows + their custom picker buttons.
    pub top_blur_light_swatch_rects: [Rect; 8],
    pub top_blur_dark_swatch_rects: [Rect; 8],
    pub top_blur_custom_light_rect: Rect,
    pub top_blur_custom_dark_rect: Rect,
    /// Active custom mask-color picker popover (None = closed) + its live geometry.
    pub mask_picker: Option<MaskColorPicker>,
    pub mask_picker_rect: Rect,
    pub mask_picker_slider_rects: [Rect; 3],
    pub mask_picker_close_rect: Rect,
    pub mask_picker_eyedrop_rect: Rect,
    pub mask_picker_grab: [SpringValue; 3],
    pub trigger_confirm_rect: Rect,
    pub confirm_action_rects: Vec<Rect>,
    pub confirm_cancel_rect: Rect,
    pub date_picker_rect: Rect,
    pub segmented_rects: [Rect; 3],
    pub seg_track_rect: Rect,
    pub switch_rects: [Rect; 3],
    pub fusion_toggle_rect: Rect,
    pub fusion_slider_rect: Rect,
    pub fusion_item_rects: [Rect; 4],
    pub showcase_btn_rects: [Rect; 4],
    pub showcase_icon_rects: [Rect; 4],
    pub showcase_toolbar_rect: Rect,
    pub showcase_slider_rect: Rect,
    pub checkbox_rects: [Rect; 3],
    pub radio_rects: [Rect; 3],
    pub chip_rects: [Rect; 4],
    pub demo_tab_rects: [Rect; 4],
    pub list_row_rects: [Rect; 3],
    pub editor_rect: Rect,
    pub text_field_rects: [Rect; 3],
    pub search_clear_rect: Rect,
    pub secure_eye_rect: Rect,
    pub stepper_minus_rect: Rect,
    pub stepper_plus_rect: Rect,
    pub picker_trigger_rect: Rect,
    pub picker_menu_rect: Rect,
    pub color_picker_rects: [Rect; 8],
    pub disclosure_header_rect: Rect,
    pub trigger_popover_rect: Rect,
    pub trigger_sheet_rect: Rect,
    pub trigger_alert_rect: Rect,
    pub sheet_cancel_rect: Rect,
    pub sheet_confirm_rect: Rect,
    pub alert_cancel_rect: Rect,
    pub alert_confirm_rect: Rect,
    pub palette_rect: Rect,
    pub toast_rect: Rect,
    pub toast_action_rect: Rect,
    pub menu_rect: Rect,
}

impl AppState {
    pub fn new(win_w_dp: f32, win_h_dp: f32) -> Self {
        let mut s = Self {
            theme: ThemeConfig::default(),
            selected_accent_idx: 0,
            active_tab: 0,
            nav_history: vec![0],
            nav_cursor: 0,
            segmented_idx: 0,
            scroll_y: 0.0,
            scroll_target: 0.0,
            max_scroll: 400.0,
            sidebar_scroll_y: 0.0,
            sidebar_scroll_target: 0.0,
            sidebar_max_scroll: 260.0,
            content_scrollbar: ScrollbarState::new(),
            sidebar_scrollbar: ScrollbarState::new(),

            sidebar_open: true,
            inspector_open: false,
            sidebar_anim: SpringValue::new(1.0),
            inspector_anim: SpringValue::new(0.0),

            sidebar_pill_top: SpringValue::new(108.0),
            sidebar_pill_bot: SpringValue::new(144.0),
            seg_thumb_x: SpringValue::new(0.0),
            demo_switch_anim: [
                SpringValue::new(1.0),
                SpringValue::new(0.0),
                SpringValue::new(1.0),
            ],
            demo_switch_press_anim: [SpringValue::new(0.0); 3],
            demo_switch_press_hold: [0.0; 3],
            showcase_slider_val: 0.62,
            showcase_slider_grab: SpringValue::new(0.0),
            showcase_slider_hold: 0.0,
            fusion_slider_grab: SpringValue::new(0.0),
            force_grab_preview: false,
            press_feedback: PressFeedback::new(),
            pressed_target: HitTarget::None,
            menu_anim: SpringValue::new(0.0),
            palette_anim: SpringValue::new(0.0),
            toast_anim: SpringValue::new(0.0),

            fusion_merged: true,
            fusion_anim: SpringValue::new(1.0),
            fusion_strength: 0.78,
            fusion_active_idx: 0,
            showcase_active_icon: 1,
            showcase_toolbar_active: 2,

            demo_switches: [true, false, true],
            checkbox_states: [true, false, true],
            checkbox_anim: [
                SpringValue::new(1.0),
                SpringValue::new(0.0),
                SpringValue::new(1.0),
            ],
            radio_selected: 1,
            chip_active: 0,
            demo_tab_selected: 0,
            demo_tab_pressed_idx: 0,
            demo_tab_lens: SpringValue::new(0.0),
            demo_tab_lens_prev: 0.0,
            demo_tab_press: SpringValue::new(0.0),
            demo_tab_pointer_moved: false,
            demo_tab_stretch: 0.0,
            demo_tab_bar_rect: Rect::default(),
            selected_list_row: 0,
            editor_input: TextInputState::new(
                "统一通透度滑块调节全应用玻璃。\n桌面组件 0% 时无模糊，右键菜单仍保留 6dp 模糊。",
            ),
            text_inputs: [
                TextInputState::new("液态玻璃 · Liquid Glass"),
                TextInputState::new(""),
                TextInputState::secure("SwiftUI27"),
            ],
            focused_input: None,
            stepper_value: 4,
            picker_open: false,
            picker_selected: 0,
            picker_anim: SpringValue::new(0.0),
            disclosure: DisclosureState::new(true),
            show_popover: false,
            popover_anim: SpringValue::new(0.0),
            popover_rect: Rect::default(),
            show_sheet: false,
            sheet_anim: SpringValue::new(0.0),
            show_alert: false,
            alert_anim: SpringValue::new(0.0),
            show_confirm_dialog: false,
            confirm_anim: SpringValue::new(0.0),
            show_calendar: false,
            calendar_anim: SpringValue::new(0.0),
            calendar_day: 30,
            calendar_year: 2026,
            calendar_month: 12,
            calendar_prev_rect: Rect::default(),
            calendar_next_rect: Rect::default(),
            calendar_day_rects: Vec::new(),
            ext_range_lo: 0.22,
            ext_range_hi: 0.76,
            ext_range_active_thumb: 0,
            ext_range_lo_grab: SpringValue::new(0.0),
            ext_range_hi_grab: SpringValue::new(0.0),
            ext_range_rect: Rect::default(),
            ext_tick_idx: 2,
            ext_tick_pos: SpringValue::new(0.5),
            ext_tick_grab: SpringValue::new(0.0),
            ext_tick_rect: Rect::default(),
            ext_number_val: 24,
            ext_number_offset: SpringValue::new(0.0),
            ext_number_prev_rect: Rect::default(),
            ext_number_next_rect: Rect::default(),
            ext_time_hour: 20,
            ext_time_min: 45,
            ext_time_open: false,
            ext_time_anim: SpringValue::new(0.0),
            ext_time_rect: Rect::default(),
            ext_time_frame: glass_ui::TimePickerFrame::default(),
            ext_rating: 4,
            ext_rating_scales: [SpringValue::new(1.0); 5],
            ext_rating_rects: Vec::new(),
            ext_page: 1,
            ext_page_pill: SpringValue::new(1.0),
            ext_page_prev: Rect::default(),
            ext_page_next: Rect::default(),
            ext_page_rects: Vec::new(),
            ext_accordion_open: Some(0),
            ext_accordion_anims: [SpringValue::new(1.0), SpringValue::new(0.0)],
            ext_accordion_rects: Vec::new(),
            ext_overflow_open: false,
            ext_overflow_anim: SpringValue::new(0.0),
            ext_overflow_trigger: None,
            ext_copy_confirmed: 0.0,
            ext_copy_rect: Rect::default(),
            ext_inspector_btn_rect: Rect::default(),
            ext_inspector_close_rect: Rect::default(),
            ext_swipe_open: false,
            ext_swipe_anim: SpringValue::new(0.0),
            ext_swipe_rect: Rect::default(),
            ext_swipe_action_rects: Vec::new(),
            ext_tokens: vec!["SwiftUI 27", "Liquid", "Rust"],
            ext_token_field_rect: Rect::default(),
            ext_token_remove_rects: Vec::new(),
            ext_combo_open: false,
            ext_combo_anim: SpringValue::new(0.0),
            ext_combo_selected: 0,
            ext_combo_rect: Rect::default(),
            ext_combo_item_rects: Vec::new(),
            ext_overflow_item_rects: Vec::new(),
            ext_resp_visible_rects: Vec::new(),
            ext_menubar_active: None,
            ext_menubar_open: false,
            ext_menubar_anim: SpringValue::new(0.0),
            ext_menubar_rects: Vec::new(),
            ext_menubar_item_rects: Vec::new(),
            ext_reorder_items: vec!["拖拽重排 · 项 A", "拖拽重排 · 项 B", "拖拽重排 · 项 C"],
            ext_reorder_rects: Vec::new(),
            ext_reorder_drag: None,
            ext_reorder_insert: None,
            ext_dropzone_rect: Rect::default(),
            ext_help_rect: Rect::default(),
            menu_btn_open: false,
            menu_btn_anim: SpringValue::new(0.0),
            menu_btn_rect: Rect::default(),
            menu_btn_item_rects: Vec::new(),
            breadcrumb_rects: Vec::new(),
            table_selected_rows: vec![1],
            table_sort: Some((0, true)),
            table_header_rects: Vec::new(),
            table_row_rects: Vec::new(),
            tree_expanded: false,
            tree_selected: None,
            tree_row_rects: Vec::new(),
            docs_link_rect: Rect::default(),
            selected_tuning_role: 0,
            progress_phase: 0.25,
            hover_timer: 0.0,
            last_hovered: HitTarget::None,

            show_context_menu: false,
            context_menu_pos: (500.0, 260.0),
            show_command_palette: false,
            command_selected: 0,
            toast_timer: 0.0,
            toast_message: "已同步三端契约 · 纯上下高光 · followSystemAccent = false",

            pointer_dp: (win_w_dp * 0.5, win_h_dp * 0.5),
            pointer_down: false,
            active_drag: HitTarget::None,
            hovered: HitTarget::None,

            system_dark: false,
            is_maximized: false,
            is_shot_mode: false,
            floating_popup_active: false,

            win_w_dp,
            win_h_dp,
            split: SplitViewLayout::compute(
                win_w_dp,
                win_h_dp,
                0.0,
                0.0,
                1.0,
                1.0,
                LiquidGlassTokens::SIDEBAR_WIDTH_DP,
                LiquidGlassTokens::INSPECTOR_WIDTH_DP,
            ),
            toolbar_rect: Rect::default(),
            theme_toggle_rect: Rect::default(),
            sidebar_toggle_rect: Rect::default(),
            history_nav_rect: Rect::default(),
            traffic_rects: [Rect::default(); 3],
            traffic_group_rect: Rect::default(),
            header_title_x: 260.0,
            primary_btn_rect: Rect::default(),
            secondary_btn_rect: Rect::default(),
            sidebar_rects: [Rect::default(); 5],
            liquid: Liquid::default(),
            apple_edge: AppleGlassEdgeParams::default(),
            use_smooth_optics: true,
            tuning_slider_rects: [Rect::default(); TUNING_SLIDER_COUNT],
            tuning_slider_grab: [SpringValue::new(0.0); TUNING_SLIDER_COUNT],
            top_blur_slider_rects: [Rect::default(); TOP_BLUR_SLIDER_COUNT],
            top_blur_slider_grab: [SpringValue::new(0.0); TOP_BLUR_SLIDER_COUNT],
            tuning_preset_rects: [Rect::default(); TUNING_PRESET_COUNT],
            tuning_toggle_rects: [Rect::default(); TUNING_TOGGLE_COUNT],
            tuning_toggle_anim: [
                SpringValue::new(0.0),
                SpringValue::new(1.0),
                SpringValue::new(1.0),
                SpringValue::new(1.0),
            ],
            tuning_toggle_press_anim: [SpringValue::new(0.0); TUNING_TOGGLE_COUNT],
            tuning_toggle_press_hold: [0.0; TUNING_TOGGLE_COUNT],
            tuning_clarity_rect: Rect::default(),
            tuning_clarity_grab: SpringValue::new(0.0),
            tuning_theme_light_rect: Rect::default(),
            tuning_theme_dark_rect: Rect::default(),
            tuning_accent_rects: [Rect::default(); 8],
            tuning_export_rect: Rect::default(),
            tuning_role_tab_rects: [Rect::default(); GlassSurfaceRole::COUNT],
            tuning_role_row_rects: [Rect::default(); GlassSurfaceRole::COUNT],
            tuning_role_slider_rects: [Rect::default(); TUNING_ROLE_SLIDER_COUNT],
            tuning_role_slider_grab: [SpringValue::new(0.0); TUNING_ROLE_SLIDER_COUNT],
            tuning_role_light_swatch_rects: [Rect::default(); 8],
            tuning_role_dark_swatch_rects: [Rect::default(); 8],
            mask_picker_custom_light_rect: Rect::default(),
            mask_picker_custom_dark_rect: Rect::default(),
            top_blur_light_swatch_rects: [Rect::default(); 8],
            top_blur_dark_swatch_rects: [Rect::default(); 8],
            top_blur_custom_light_rect: Rect::default(),
            top_blur_custom_dark_rect: Rect::default(),
            mask_picker: None,
            mask_picker_rect: Rect::default(),
            mask_picker_slider_rects: [Rect::default(); 3],
            mask_picker_close_rect: Rect::default(),
            mask_picker_eyedrop_rect: Rect::default(),
            mask_picker_grab: [SpringValue::new(0.0); 3],
            trigger_confirm_rect: Rect::default(),
            confirm_action_rects: Vec::new(),
            confirm_cancel_rect: Rect::default(),
            date_picker_rect: Rect::default(),
            segmented_rects: [Rect::default(); 3],
            seg_track_rect: Rect::default(),
            switch_rects: [Rect::default(); 3],
            fusion_toggle_rect: Rect::default(),
            fusion_slider_rect: Rect::default(),
            fusion_item_rects: [Rect::default(); 4],
            showcase_btn_rects: [Rect::default(); 4],
            showcase_icon_rects: [Rect::default(); 4],
            showcase_toolbar_rect: Rect::default(),
            showcase_slider_rect: Rect::default(),
            checkbox_rects: [Rect::default(); 3],
            radio_rects: [Rect::default(); 3],
            chip_rects: [Rect::default(); 4],
            demo_tab_rects: [Rect::default(); 4],
            list_row_rects: [Rect::default(); 3],
            editor_rect: Rect::default(),
            text_field_rects: [Rect::default(); 3],
            search_clear_rect: Rect::default(),
            secure_eye_rect: Rect::default(),
            stepper_minus_rect: Rect::default(),
            stepper_plus_rect: Rect::default(),
            picker_trigger_rect: Rect::default(),
            picker_menu_rect: Rect::default(),
            color_picker_rects: [Rect::default(); 8],
            disclosure_header_rect: Rect::default(),
            trigger_popover_rect: Rect::default(),
            trigger_sheet_rect: Rect::default(),
            trigger_alert_rect: Rect::default(),
            sheet_cancel_rect: Rect::default(),
            sheet_confirm_rect: Rect::default(),
            alert_cancel_rect: Rect::default(),
            alert_confirm_rect: Rect::default(),
            palette_rect: Rect::default(),
            toast_rect: Rect::default(),
            toast_action_rect: Rect::default(),
            menu_rect: Rect::default(),
        };
        s.recompute_layout();
        let sr = s.sidebar_rects[s.active_tab];
        s.sidebar_pill_top.snap(sr.y);
        s.sidebar_pill_bot.snap(sr.bottom());
        s
    }

    pub fn is_dark(&self) -> bool {
        self.theme.is_dark(self.system_dark)
    }

    pub fn reset_page_hit_rects(&mut self) {
        self.primary_btn_rect = Rect::default();
        self.secondary_btn_rect = Rect::default();
        self.segmented_rects = [Rect::default(); 3];
        self.switch_rects = [Rect::default(); 3];
        self.fusion_toggle_rect = Rect::default();
        self.fusion_slider_rect = Rect::default();
        self.fusion_item_rects = [Rect::default(); 4];
        self.showcase_btn_rects = [Rect::default(); 4];
        self.showcase_icon_rects = [Rect::default(); 4];
        self.showcase_toolbar_rect = Rect::default();
        self.showcase_slider_rect = Rect::default();
        self.checkbox_rects = [Rect::default(); 3];
        self.radio_rects = [Rect::default(); 3];
        self.chip_rects = [Rect::default(); 4];
        self.demo_tab_rects = [Rect::default(); 4];
        self.list_row_rects = [Rect::default(); 3];
        self.editor_rect = Rect::default();
        self.text_field_rects = [Rect::default(); 3];
        self.search_clear_rect = Rect::default();
        self.secure_eye_rect = Rect::default();
        self.stepper_minus_rect = Rect::default();
        self.stepper_plus_rect = Rect::default();
        self.picker_trigger_rect = Rect::default();
        self.picker_menu_rect = Rect::default();
        self.color_picker_rects = [Rect::default(); 8];
        self.disclosure_header_rect = Rect::default();
        self.trigger_popover_rect = Rect::default();
        self.trigger_sheet_rect = Rect::default();
        self.trigger_alert_rect = Rect::default();
        self.tuning_slider_rects = [Rect::default(); TUNING_SLIDER_COUNT];
        self.tuning_preset_rects = [Rect::default(); TUNING_PRESET_COUNT];
        self.tuning_toggle_rects = [Rect::default(); TUNING_TOGGLE_COUNT];
        self.tuning_clarity_rect = Rect::default();
        self.tuning_theme_light_rect = Rect::default();
        self.tuning_theme_dark_rect = Rect::default();
        self.tuning_accent_rects = [Rect::default(); 8];
        self.tuning_export_rect = Rect::default();
        self.tuning_role_tab_rects = [Rect::default(); GlassSurfaceRole::COUNT];
        self.tuning_role_row_rects = [Rect::default(); GlassSurfaceRole::COUNT];
        self.ext_range_rect = Rect::default();
        self.ext_tick_rect = Rect::default();
        self.ext_number_prev_rect = Rect::default();
        self.ext_number_next_rect = Rect::default();
        self.ext_time_rect = Rect::default();
        self.ext_rating_rects.clear();
        self.ext_page_prev = Rect::default();
        self.ext_page_next = Rect::default();
        self.ext_page_rects.clear();
        self.ext_accordion_rects.clear();
        self.ext_overflow_trigger = None;
        self.ext_copy_rect = Rect::default();
        self.ext_inspector_btn_rect = Rect::default();
        self.ext_swipe_rect = Rect::default();
        self.ext_swipe_action_rects.clear();
        self.ext_token_field_rect = Rect::default();
        self.ext_token_remove_rects.clear();
        self.ext_combo_rect = Rect::default();
        self.ext_combo_item_rects.clear();
        self.ext_overflow_item_rects.clear();
        self.ext_resp_visible_rects.clear();
        self.ext_menubar_rects.clear();
        self.ext_menubar_item_rects.clear();
        self.ext_reorder_rects.clear();
        self.ext_dropzone_rect = Rect::default();
        self.ext_help_rect = Rect::default();
        self.menu_btn_rect = Rect::default();
        self.menu_btn_item_rects.clear();
        self.breadcrumb_rects.clear();
        self.table_header_rects.clear();
        self.table_row_rects.clear();
        self.tree_row_rects.clear();
        self.docs_link_rect = Rect::default();
        self.tuning_role_slider_rects = [Rect::default(); TUNING_ROLE_SLIDER_COUNT];
        self.top_blur_slider_rects = [Rect::default(); TOP_BLUR_SLIDER_COUNT];
        self.tuning_role_light_swatch_rects = [Rect::default(); 8];
        self.tuning_role_dark_swatch_rects = [Rect::default(); 8];
        self.mask_picker_custom_light_rect = Rect::default();
        self.mask_picker_custom_dark_rect = Rect::default();
        self.top_blur_light_swatch_rects = [Rect::default(); 8];
        self.top_blur_dark_swatch_rects = [Rect::default(); 8];
        self.top_blur_custom_light_rect = Rect::default();
        self.top_blur_custom_dark_rect = Rect::default();
        self.mask_picker_rect = Rect::default();
        self.mask_picker_slider_rects = [Rect::default(); 3];
        self.mask_picker_close_rect = Rect::default();
        self.mask_picker_eyedrop_rect = Rect::default();
        self.trigger_confirm_rect = Rect::default();
        self.date_picker_rect = Rect::default();
    }

    pub fn recompute_layout(&mut self) {
        let w = self.win_w_dp;
        let h = self.win_h_dp;
        let sb_frac = self.sidebar_anim.value.clamp(0.0, 1.0);

        self.split = SplitViewLayout::compute(
            w,
            h,
            0.0,
            0.0,
            sb_frac,
            self.inspector_anim.value.clamp(0.0, 1.0),
            LiquidGlassTokens::SIDEBAR_WIDTH_DP,
            LiquidGlassTokens::INSPECTOR_WIDTH_DP,
        );

        // All macOS 27 chrome geometry comes from the shared, tested `ChromeMetrics`.
        let chrome = ChromeMetrics::for_window(w, LiquidGlassTokens::SIDEBAR_WIDTH_DP, sb_frac)
            .with_content_right(self.split.content.right());
        self.traffic_rects = chrome.traffic_lights();
        self.traffic_group_rect = chrome.traffic_group();
        self.sidebar_toggle_rect = chrome.sidebar_toggle();
        self.history_nav_rect = chrome.history_nav();
        self.header_title_x = chrome.header_title_x();
        self.toolbar_rect = chrome.toolbar();
        self.theme_toggle_rect = chrome.theme_toggle();

        let pw = 468.0_f32.min(w - 80.0);
        let ph = 312.0;
        self.palette_rect = Rect::new(
            self.split.content.center_x() - pw * 0.5,
            (h - ph) * 0.34,
            pw,
            ph,
        );

        let tw = 440.0_f32.min(self.split.content.w - 40.0).max(260.0);
        let th = 42.0;
        self.toast_rect = Rect::new(
            self.split.content.center_x() - tw * 0.5,
            h - th - 22.0,
            tw,
            th,
        );
        self.toast_action_rect = Rect::new(
            self.toast_rect.right() - 74.0,
            self.toast_rect.y + 7.0,
            64.0,
            28.0,
        );

        let mw = 216.0;
        let mh = 228.0;
        let min_mx = self.split.content.x + 12.0;
        let max_mx = (self.split.content.right() - mw - 12.0).max(min_mx);
        let mx = self.context_menu_pos.0.clamp(min_mx, max_mx);
        let my = self
            .context_menu_pos
            .1
            .clamp(56.0, (h - mh - 20.0).max(56.0));
        self.menu_rect = Rect::new(mx, my, mw, mh);

        let sx = self.split.sidebar.x + 12.0;
        let sw = (self.split.sidebar.w - 24.0).max(0.0);
        let mut sy = 108.0;
        for i in 0..5 {
            self.sidebar_rects[i] = Rect::new(sx, sy, sw, 36.0);
            sy += 40.0;
        }
    }

    pub fn select_tab(&mut self, index: usize) {
        let idx = index.min(4);
        self.mask_picker = None;
        if self.active_tab != idx {
            self.active_tab = idx;
            self.scroll_y = 0.0;
            self.scroll_target = 0.0;
            if self.nav_cursor + 1 < self.nav_history.len() {
                self.nav_history.truncate(self.nav_cursor + 1);
            }
            self.nav_history.push(idx);
            self.nav_cursor = self.nav_history.len() - 1;
        }
        let r = self.sidebar_rects[idx];
        self.sidebar_pill_top.target = r.y;
        self.sidebar_pill_bot.target = r.bottom();
    }

    pub fn can_go_back(&self) -> bool {
        self.nav_cursor > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.nav_cursor + 1 < self.nav_history.len()
    }

    pub fn go_back(&mut self) {
        if self.can_go_back() {
            self.nav_cursor -= 1;
            let idx = self.nav_history[self.nav_cursor];
            self.active_tab = idx;
            self.scroll_y = 0.0;
            self.scroll_target = 0.0;
            let r = self.sidebar_rects[idx];
            self.sidebar_pill_top.target = r.y;
            self.sidebar_pill_bot.target = r.bottom();
        }
    }

    pub fn go_forward(&mut self) {
        if self.can_go_forward() {
            self.nav_cursor += 1;
            let idx = self.nav_history[self.nav_cursor];
            self.active_tab = idx;
            self.scroll_y = 0.0;
            self.scroll_target = 0.0;
            let r = self.sidebar_rects[idx];
            self.sidebar_pill_top.target = r.y;
            self.sidebar_pill_bot.target = r.bottom();
        }
    }

    pub fn apply_accent(&mut self, index: usize) {
        let i = index.min(ACCENT_PRESETS.len() - 1);
        self.selected_accent_idx = i;
        self.theme.accent_hex = ACCENT_PRESETS[i].hex;
        self.show_toast("强调色已同步 · 三端强制忽略系统主题色");
    }

    pub fn show_toast(&mut self, msg: &'static str) {
        self.toast_message = msg;
        self.toast_timer = 3.2;
    }

    pub fn reset_defaults(&mut self) {
        let mode = self.theme.color_mode;
        self.theme = ThemeConfig::default();
        self.theme.color_mode = mode;
        self.liquid = Liquid::default();
        self.apple_edge = AppleGlassEdgeParams::default();
        self.use_smooth_optics = true;
        self.selected_accent_idx = 0;
        self.segmented_idx = 0;
        self.fusion_merged = true;
        self.fusion_strength = 0.78;
        self.show_toast("已恢复默认参数 (Smooth-U 原版光学 + AppleGlass-17 预览原版高光/压黑)");
    }

    pub fn tuning_slider_value(&self, idx: usize) -> f32 {
        match idx {
            // Smooth-U global optical base (0..4)
            0 => (self.liquid.refraction / 100.0).clamp(0.0, 1.0),
            1 => ((self.liquid.depth - 4.0) / 56.0).clamp(0.0, 1.0),
            2 => (self.liquid.dispersion / 100.0).clamp(0.0, 1.0),
            3 => ((self.liquid.light_angle + 180.0) / 360.0).clamp(0.0, 1.0),
            // AppleGlass-17 highlight & side-darkening (4..9)
            4 => (self.apple_edge.highlight_scale / 2.0).clamp(0.0, 1.0),
            5 => (self.apple_edge.rim_scale / 2.0).clamp(0.0, 1.0),
            6 => (self.apple_edge.edge_bias_scale / 2.0).clamp(0.0, 1.0),
            7 => (self.apple_edge.arc_spread_scale / 2.0).clamp(0.0, 1.0),
            8 => (self.apple_edge.ring_scale / 2.0).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    pub fn set_tuning_slider_from_x(&mut self, idx: usize, rect: Rect, px: f32) {
        let t = ((px - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
        match idx {
            0 => {
                self.liquid.refraction = t * 100.0;
                self.theme.outer_refraction_amount_dp = t * 24.0;
                self.theme.outer_refraction_height_dp = (t * 24.0 * 1.2).clamp(0.0, 28.0);
            }
            1 => self.liquid.depth = 4.0 + t * 56.0,
            2 => self.liquid.dispersion = t * 100.0,
            3 => self.liquid.light_angle = -180.0 + t * 360.0,
            4 => self.apple_edge.highlight_scale = t * 2.0,
            5 => self.apple_edge.rim_scale = t * 2.0,
            6 => self.apple_edge.edge_bias_scale = t * 2.0,
            7 => self.apple_edge.arc_spread_scale = (t * 2.0).max(0.05),
            8 => self.apple_edge.ring_scale = t * 2.0,
            _ => {}
        }
    }

    /// Applies a `MASK_PRESETS` swatch to `target`'s light or dark mask color.
    pub fn set_mask_color(&mut self, target: MaskTarget, swatch: usize, dark: bool) {
        let hex = MASK_PRESETS[swatch.min(MASK_PRESETS.len() - 1)];
        self.theme.set_mask_rgb(target, dark, hex);
    }

    /// Anchor rect of the trailing custom-color button for `target`'s light / dark row.
    pub fn mask_custom_rect(&self, target: MaskTarget, dark: bool) -> Rect {
        match (target, dark) {
            (MaskTarget::Role(_), false) => self.mask_picker_custom_light_rect,
            (MaskTarget::Role(_), true) => self.mask_picker_custom_dark_rect,
            (MaskTarget::TopBlurBar, false) => self.top_blur_custom_light_rect,
            (MaskTarget::TopBlurBar, true) => self.top_blur_custom_dark_rect,
        }
    }

    /// Opens the custom HSV picker seeded with `target`'s current light/dark mask color.
    pub fn open_mask_picker(&mut self, target: MaskTarget, dark: bool) {
        let hex = self.theme.mask_rgb(target, dark);
        let (h, s, v) = ColorF::from_hex(hex).to_hsv();
        self.mask_picker = Some(MaskColorPicker {
            target,
            dark,
            h,
            s,
            v,
            eyedropper: false,
        });
    }

    /// Writes the picker's current HSV back into its target (light or dark row).
    pub fn apply_mask_picker_color(&mut self) {
        if let Some(mp) = self.mask_picker {
            let hex = ColorF::from_hsv(mp.h, mp.s, mp.v).to_hex();
            self.theme.set_mask_rgb(mp.target, mp.dark, hex);
        }
    }

    /// Sets one HSV channel of the open picker (clamped) and applies it live.
    pub fn set_mask_picker_channel(&mut self, channel: usize, t: f32) {
        let t = t.clamp(0.0, 1.0);
        if let Some(mp) = self.mask_picker.as_mut() {
            match channel {
                0 => mp.h = t * 360.0,
                1 => mp.s = t,
                2 => mp.v = t,
                _ => {}
            }
        }
        self.apply_mask_picker_color();
    }

    /// Seeds the open picker from a picked RGB hex (eyedropper) and applies it live.
    pub fn set_mask_picker_hex(&mut self, hex: u32) {
        let (h, s, v) = ColorF::from_hex(hex & 0xFFFFFF).to_hsv();
        if let Some(mp) = self.mask_picker.as_mut() {
            mp.h = h;
            mp.s = s;
            mp.v = v;
        }
        self.apply_mask_picker_color();
    }

    /// Pressing a tab starts the lens growing out of the currently selected (grey) pill and
    /// travelling to the clicked slot; the click target is remembered so even an instant click
    /// selects the clicked tab.
    pub fn demo_tab_press_at(&mut self, idx: usize) {
        self.demo_tab_pointer_moved = false;
        self.demo_tab_pressed_idx = idx;
        self.demo_tab_lens.target = idx as f32;
        self.demo_tab_lens.velocity = 0.0;
        self.demo_tab_lens_prev = self.demo_tab_lens.value;
    }

    /// Pointer-driven drag: the lens follows the pointer continuously across slots.
    pub fn demo_tab_drag_to(&mut self, px: f32) {
        let r = self.demo_tab_bar_rect;
        let n = self.demo_tab_rects.len().max(1) as f32;
        let pad = 4.0;
        let slot_w = ((r.w - pad * 2.0) / n).max(1.0);
        let pos = ((px - r.x - pad) / slot_w - 0.5).clamp(0.0, n - 1.0);
        self.demo_tab_pointer_moved = true;
        self.demo_tab_lens.value = pos;
        self.demo_tab_lens.target = pos;
        self.demo_tab_pressed_idx = self.demo_tab_nearest();
    }

    /// Nearest tab slot for the lens's current position (used when releasing a press/drag).
    pub fn demo_tab_nearest(&self) -> usize {
        (self.demo_tab_lens.value.round().max(0.0) as usize)
            .min(self.demo_tab_rects.len().saturating_sub(1))
    }

    /// Release commits the clicked slot (or the slot nearest the pointer after a drag); the lens
    /// then springs onto it while shrinking back into the resting selection pill.
    pub fn demo_tab_release(&mut self) {
        self.demo_tab_pointer_moved = false;
        self.demo_tab_selected = self.demo_tab_pressed_idx;
    }

    /// Currently edited role in the `参数调节` panel.
    pub fn selected_role(&self) -> GlassSurfaceRole {
        GlassSurfaceRole::ALL[self
            .selected_tuning_role
            .min(GlassSurfaceRole::ALL.len() - 1)]
    }

    pub fn role_slider_value(&self, role_idx: usize, slider_idx: usize) -> f32 {
        let r = self.theme.role_specs
            [GlassSurfaceRole::ALL[role_idx.min(GlassSurfaceRole::COUNT - 1)] as usize];
        match slider_idx {
            0 => (r.blur_min_dp / ROLE_BLUR_MAX_DP).clamp(0.0, 1.0),
            1 => (r.blur_max_dp / ROLE_BLUR_MAX_DP).clamp(0.0, 1.0),
            2 => r.tint_min_light.clamp(0.0, 1.0),
            3 => r.tint_max_light.clamp(0.0, 1.0),
            4 => (r.corner_radius_dp / ROLE_RADIUS_MAX_DP).clamp(0.0, 1.0),
            5 => (self.theme.lens_press_scale - 1.0).clamp(0.0, 1.0),
            6 => (self.theme.lens_bounce / LENS_BOUNCE_MAX).clamp(0.0, 1.0),
            7 => self.theme.lens_squash.clamp(0.0, 1.0),
            8 => ((self.theme.lens_refraction_height_dp - LENS_DEPTH_MIN_DP) / LENS_DEPTH_SPAN_DP)
                .clamp(0.0, 1.0),
            9 => ((self.theme.lens_refraction_amount_dp - LENS_REFR_MIN_DP) / LENS_REFR_SPAN_DP)
                .clamp(0.0, 1.0),
            10 => self.theme.pill_chromatic_aberration.clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    /// Maps a slider position to the selected role's spec. Light & dark tint endpoints move
    /// together, so the slider value is exactly what both appearances resolve to.
    pub fn set_role_slider_from_x(
        &mut self,
        role_idx: usize,
        slider_idx: usize,
        rect: Rect,
        px: f32,
    ) {
        let t = ((px - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
        let role = GlassSurfaceRole::ALL[role_idx.min(GlassSurfaceRole::COUNT - 1)];
        let r = &mut self.theme.role_specs[role as usize];
        match slider_idx {
            0 => {
                r.blur_min_dp = t * ROLE_BLUR_MAX_DP;
                r.blur_max_dp = r.blur_max_dp.max(r.blur_min_dp);
            }
            1 => r.blur_max_dp = (t * ROLE_BLUR_MAX_DP).max(r.blur_min_dp),
            2 => {
                r.tint_min_light = t;
                r.tint_min_dark = t;
                r.tint_max_light = r.tint_max_light.max(t);
                r.tint_max_dark = r.tint_max_dark.max(t);
            }
            3 => {
                r.tint_max_light = t.max(r.tint_min_light);
                r.tint_max_dark = t.max(r.tint_min_dark);
            }
            // Docked sidebar is flush-edged; it has no corner radius to tune.
            4 if role != GlassSurfaceRole::Sidebar => r.corner_radius_dp = t * ROLE_RADIUS_MAX_DP,
            // Press-lens params only apply to the `ControlLens` role.
            5 if role == GlassSurfaceRole::ControlLens => self.theme.lens_press_scale = 1.0 + t,
            6 if role == GlassSurfaceRole::ControlLens => {
                self.theme.lens_bounce = t * LENS_BOUNCE_MAX
            }
            7 if role == GlassSurfaceRole::ControlLens => self.theme.lens_squash = t,
            8 if role == GlassSurfaceRole::ControlLens => {
                self.theme.lens_refraction_height_dp = LENS_DEPTH_MIN_DP + t * LENS_DEPTH_SPAN_DP;
            }
            9 if role == GlassSurfaceRole::ControlLens => {
                self.theme.lens_refraction_amount_dp = LENS_REFR_MIN_DP + t * LENS_REFR_SPAN_DP;
            }
            10 if role == GlassSurfaceRole::ControlLens => self.theme.pill_chromatic_aberration = t,
            _ => {}
        }
        let c = self.theme.glass_clarity;
        self.theme.set_glass_clarity(c);
    }

    pub fn top_blur_slider_value(&self, idx: usize) -> f32 {
        match idx {
            0 => ((self.theme.top_blur_height_dp - 24.0) / 96.0).clamp(0.0, 1.0),
            1 => ((self.theme.sidebar_blur_height_dp - 24.0) / 116.0).clamp(0.0, 1.0),
            2 => ((self.theme.top_blur_radius_scale - 0.4) / 1.6).clamp(0.0, 1.0),
            3 => (self.theme.top_blur_strength / 1.5).clamp(0.0, 1.0),
            4 => self.theme.top_blur_veil_alpha.clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    pub fn set_top_blur_slider_from_x(&mut self, idx: usize, rect: Rect, px: f32) {
        let t = ((px - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
        match idx {
            0 => self.theme.top_blur_height_dp = 24.0 + t * 96.0,
            1 => self.theme.sidebar_blur_height_dp = 24.0 + t * 116.0,
            2 => self.theme.top_blur_radius_scale = 0.4 + t * 1.6,
            3 => self.theme.top_blur_strength = t * 1.5,
            4 => self.theme.top_blur_veil_alpha = t,
            _ => {}
        }
    }

    pub fn apply_tuning_preset(&mut self, idx: usize) {
        match idx {
            0 => {
                self.apple_edge = AppleGlassEdgeParams::default();
                self.show_toast("已应用：AppleGlass-17 预览原版 (100% 高光/压黑)");
            }
            1 => {
                self.apple_edge = AppleGlassEdgeParams::module_preset();
                self.show_toast("已应用：AppleGlass-17 模块预设 (30%高光 / 25%暗弧 / 120%亮边)");
            }
            2 => {
                self.liquid.refraction = 85.0;
                self.liquid.dispersion = 35.0;
                self.liquid.frost = 0.0;
                self.show_toast("已应用：高透水晶预设 (85 折射 / 35 色散)");
            }
            _ => self.reset_defaults(),
        }
    }

    /// Drag handler for the `GlassEffectContainer` fusion-lab slider.
    pub fn set_fusion_slider_from_x(&mut self, rect: Rect, px: f32) {
        let t = ((px - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
        self.fusion_strength = t;
        self.fusion_merged = t > 0.35;
        self.fusion_anim.target = t;
    }

    /// Starts a tactile press on `target` (with minimum hold so even brief clicks bloom clearly).
    pub fn begin_press(&mut self, target: HitTarget) {
        self.pressed_target = target;
        if !matches!(target, HitTarget::None) {
            self.press_feedback.press();
        }
        match target {
            HitTarget::DemoSwitch(i) if i < 3 => self.demo_switch_press_hold[i] = 0.16,
            HitTarget::TuningToggle(i) if i < TUNING_TOGGLE_COUNT => {
                self.tuning_toggle_press_hold[i] = 0.16;
            }
            HitTarget::ShowcaseSlider => self.showcase_slider_hold = 0.14,
            _ => {}
        }
    }

    /// Ends pointer contact while keeping `pressed_target` bound until the elastic rebound settles.
    pub fn end_press(&mut self) {
        self.press_feedback.release();
    }

    /// Returns the animated press scale for `target` (retains rebound animation after release).
    #[inline]
    pub fn press_scale_for(&self, target: HitTarget) -> f32 {
        if self.pressed_target == target {
            self.press_feedback.scale.value
        } else {
            1.0
        }
    }

    /// Drag handler for the showcase thumb-slider demo on the controls page.
    pub fn set_showcase_slider_from_x(&mut self, rect: Rect, px: f32) {
        self.showcase_slider_val = ((px - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
    }

    pub fn step(&mut self, dt: f32) -> bool {
        let mut anim = false;

        self.sidebar_anim.target = if self.sidebar_open { 1.0 } else { 0.0 };
        self.inspector_anim.target = if self.inspector_open { 1.0 } else { 0.0 };
        anim |= self.sidebar_anim.step(dt, SpringParams::PANEL_TOGGLE);
        anim |= self.inspector_anim.step(dt, SpringParams::PANEL_TOGGLE);

        let diff = self.scroll_target - self.scroll_y;
        if diff.abs() > 0.2 {
            self.scroll_y += diff * (1.0 - (-15.0 * dt).exp());
            anim = true;
        } else {
            self.scroll_y = self.scroll_target;
        }
        let sdiff = self.sidebar_scroll_target - self.sidebar_scroll_y;
        if sdiff.abs() > 0.2 {
            self.sidebar_scroll_y += sdiff * (1.0 - (-15.0 * dt).exp());
            anim = true;
        } else {
            self.sidebar_scroll_y = self.sidebar_scroll_target;
        }

        // Authentic macOS overlay scrollbar hover detection & fade timers
        let (px, py) = self.pointer_dp;
        self.content_scrollbar.hovered = self.content_scrollbar.last_track_rect.contains(px, py);
        self.sidebar_scrollbar.hovered = self.sidebar_scrollbar.last_track_rect.contains(px, py);
        anim |= self.content_scrollbar.step(dt);
        anim |= self.sidebar_scrollbar.step(dt);

        self.recompute_layout();

        let moving_down = self.sidebar_pill_top.target >= self.sidebar_pill_top.value;
        let (p_top, p_bot) = if moving_down {
            (SpringParams::NAV_TRAILING, SpringParams::NAV_LEADING)
        } else {
            (SpringParams::NAV_LEADING, SpringParams::NAV_TRAILING)
        };
        anim |= self.sidebar_pill_top.step(dt, p_top);
        anim |= self.sidebar_pill_bot.step(dt, p_bot);

        self.seg_thumb_x.target = self.segmented_idx as f32;
        anim |= self.seg_thumb_x.step(dt, SpringParams::SEGMENT_SLIDE);

        // Metaball liquid glass fusion spring
        self.fusion_anim.target = if self.fusion_merged {
            self.fusion_strength.max(0.55)
        } else {
            0.0
        };
        anim |= self.fusion_anim.step(dt, SpringParams::GLASS_MORPH);

        let toggle_p = SpringParams::TOGGLE_SWITCH;
        for i in 0..3 {
            self.demo_switch_anim[i].target = if self.demo_switches[i] { 1.0 } else { 0.0 };
            anim |= self.demo_switch_anim[i].step(dt, toggle_p);
            self.checkbox_anim[i].target = if self.checkbox_states[i] { 1.0 } else { 0.0 };
            anim |= self.checkbox_anim[i].step(dt, SpringParams::TOGGLE_SWITCH);
        }
        // Tab-bar lens: one object = resting pill + press lens (position & swell both springy).
        let lens_bounce = self.theme.lens_bounce.clamp(0.0, 0.75);
        let lens_spring = SpringParams::swiftui(0.34, lens_bounce);
        let press_spring = SpringParams::swiftui(0.30, lens_bounce);
        let tab_dragging =
            self.pointer_down && matches!(self.active_drag, HitTarget::DemoTabItem(_));
        if tab_dragging {
            if self.demo_tab_pointer_moved {
                // Pointer-driven: value is written by mouse moves; derive velocity for fling inertia.
                let v = (self.demo_tab_lens.value - self.demo_tab_lens_prev) / dt.max(0.001);
                self.demo_tab_lens.velocity = self.demo_tab_lens.velocity * 0.5 + v * 0.5;
                self.demo_tab_lens.target = self.demo_tab_lens.value;
            } else {
                anim |= self.demo_tab_lens.step(dt, lens_spring);
            }
        } else {
            self.demo_tab_lens.target = self.demo_tab_selected as f32;
            anim |= self.demo_tab_lens.step(dt, lens_spring);
        }
        self.demo_tab_lens_prev = self.demo_tab_lens.value;
        self.demo_tab_press.target =
            if self.pointer_down && matches!(self.pressed_target, HitTarget::DemoTabItem(_)) {
                1.0
            } else {
                0.0
            };
        anim |= self.demo_tab_press.step(dt, press_spring);
        // Jelly squash / stretch from the lens's own linear + swell velocity.
        let squash = self.theme.lens_squash.clamp(0.0, 1.0);
        self.demo_tab_stretch =
            ((self.demo_tab_lens.velocity * 0.05 + self.demo_tab_press.velocity * 0.045) * squash)
                .clamp(-0.28, 0.28);

        let grab_p = SpringParams::PILL_PRESS;
        let active_tuning = if self.pointer_down {
            if let HitTarget::TuningSlider(idx) = self.active_drag {
                Some(idx)
            } else {
                None
            }
        } else {
            None
        };
        for i in 0..TUNING_SLIDER_COUNT {
            self.tuning_slider_grab[i].target = if active_tuning == Some(i) { 1.0 } else { 0.0 };
            anim |= self.tuning_slider_grab[i].step(dt, grab_p);
        }
        let tuning_targets = [
            self.theme.reduce_transparency,
            self.theme.auto_contrast_foreground,
            self.theme.top_blur_pyramid_enabled,
            self.theme.appears_active,
        ];
        for i in 0..TUNING_TOGGLE_COUNT {
            self.tuning_toggle_anim[i].target = if tuning_targets[i] { 1.0 } else { 0.0 };
            anim |= self.tuning_toggle_anim[i].step(dt, toggle_p);
            if self.tuning_toggle_press_hold[i] > 0.0 {
                self.tuning_toggle_press_hold[i] = (self.tuning_toggle_press_hold[i] - dt).max(0.0);
            }
            let p_tog = (self.pointer_down && self.pressed_target == HitTarget::TuningToggle(i))
                || self.tuning_toggle_press_hold[i] > 0.0;
            self.tuning_toggle_press_anim[i].target = if p_tog { 1.0 } else { 0.0 };
            anim |= self.tuning_toggle_press_anim[i].step(dt, grab_p);
        }
        let cg = self.pointer_down && self.active_drag == HitTarget::TuningGlobalClarity;
        self.tuning_clarity_grab.target = if cg { 1.0 } else { 0.0 };
        anim |= self.tuning_clarity_grab.step(dt, grab_p);
        for i in 0..TUNING_ROLE_SLIDER_COUNT {
            let rg = self.pointer_down && self.active_drag == HitTarget::TuningRoleSlider(i);
            self.tuning_role_slider_grab[i].target = if rg { 1.0 } else { 0.0 };
            anim |= self.tuning_role_slider_grab[i].step(dt, grab_p);
        }
        for i in 0..TOP_BLUR_SLIDER_COUNT {
            let bg = self.pointer_down && self.active_drag == HitTarget::TopBlurSlider(i);
            self.top_blur_slider_grab[i].target = if bg { 1.0 } else { 0.0 };
            anim |= self.top_blur_slider_grab[i].step(dt, grab_p);
        }
        for i in 0..3 {
            let pg = self.pointer_down && self.active_drag == HitTarget::ColorPickerSlider(i);
            self.mask_picker_grab[i].target = if pg { 1.0 } else { 0.0 };
            anim |= self.mask_picker_grab[i].step(dt, grab_p);
        }

        if self.showcase_slider_hold > 0.0 {
            self.showcase_slider_hold = (self.showcase_slider_hold - dt).max(0.0);
        }
        let showcase_grabbed = self.force_grab_preview
            || (self.pointer_down && self.active_drag == HitTarget::ShowcaseSlider)
            || self.showcase_slider_hold > 0.0;
        self.showcase_slider_grab.target = if showcase_grabbed { 1.0 } else { 0.0 };
        anim |= self.showcase_slider_grab.step(dt, grab_p);

        let fusion_grabbed = self.pointer_down && self.active_drag == HitTarget::FusionSlider;
        self.fusion_slider_grab.target = if fusion_grabbed { 1.0 } else { 0.0 };
        anim |= self.fusion_slider_grab.step(dt, grab_p);

        for i in 0..3 {
            if self.demo_switch_press_hold[i] > 0.0 {
                self.demo_switch_press_hold[i] = (self.demo_switch_press_hold[i] - dt).max(0.0);
            }
            let p_demo = (self.pointer_down && self.pressed_target == HitTarget::DemoSwitch(i))
                || self.demo_switch_press_hold[i] > 0.0;
            self.demo_switch_press_anim[i].target = if p_demo { 1.0 } else { 0.0 };
            anim |= self.demo_switch_press_anim[i].step(dt, grab_p);
        }

        // Tactile click/press feedback: held briefly for crisp peak depression, then fluid elastic rebound!
        anim |= self.press_feedback.step(dt);
        if !self.press_feedback.is_active() {
            self.pressed_target = HitTarget::None;
        }

        self.menu_anim.target = if self.show_context_menu { 1.0 } else { 0.0 };
        anim |= self.menu_anim.step(
            dt,
            if self.show_context_menu {
                SpringParams::MENU_ENTER
            } else {
                SpringParams::MENU_EXIT
            },
        );
        self.palette_anim.target = if self.show_command_palette { 1.0 } else { 0.0 };
        anim |= self.palette_anim.step(
            dt,
            if self.show_command_palette {
                SpringParams::PALETTE_ENTER
            } else {
                SpringParams::PALETTE_EXIT
            },
        );

        if self.toast_timer > 0.0 {
            self.toast_timer = (self.toast_timer - dt).max(0.0);
            anim = true;
        }
        self.toast_anim.target = if self.toast_timer > 0.0 { 1.0 } else { 0.0 };
        anim |= self.toast_anim.step(
            dt,
            if self.toast_timer > 0.0 {
                SpringParams::TOAST_ENTER
            } else {
                SpringParams::TOAST_EXIT
            },
        );

        self.picker_anim.target = if self.picker_open { 1.0 } else { 0.0 };
        anim |= self.picker_anim.step(
            dt,
            if self.picker_open {
                SpringParams::MENU_ENTER
            } else {
                SpringParams::MENU_EXIT
            },
        );
        anim |= self.disclosure.step(dt);
        self.popover_anim.target = if self.show_popover { 1.0 } else { 0.0 };
        anim |= self.popover_anim.step(
            dt,
            if self.show_popover {
                SpringParams::POPUP_ENTER
            } else {
                SpringParams::POPUP_EXIT
            },
        );
        self.sheet_anim.target = if self.show_sheet { 1.0 } else { 0.0 };
        anim |= self.sheet_anim.step(
            dt,
            if self.show_sheet {
                SpringParams::SHEET_ENTER
            } else {
                SpringParams::SHEET_EXIT
            },
        );
        self.alert_anim.target = if self.show_alert { 1.0 } else { 0.0 };
        anim |= self.alert_anim.step(
            dt,
            if self.show_alert {
                SpringParams::ALERT_ENTER
            } else {
                SpringParams::ALERT_EXIT
            },
        );
        self.confirm_anim.target = if self.show_confirm_dialog { 1.0 } else { 0.0 };
        anim |= self.confirm_anim.step(
            dt,
            if self.show_confirm_dialog {
                SpringParams::SHEET_ENTER
            } else {
                SpringParams::SHEET_EXIT
            },
        );
        self.calendar_anim.target = if self.show_calendar { 1.0 } else { 0.0 };
        anim |= self.calendar_anim.step(
            dt,
            if self.show_calendar {
                SpringParams::MENU_ENTER
            } else {
                SpringParams::MENU_EXIT
            },
        );
        self.ext_time_anim.target = if self.ext_time_open { 1.0 } else { 0.0 };
        anim |= self.ext_time_anim.step(
            dt,
            if self.ext_time_open {
                SpringParams::MENU_ENTER
            } else {
                SpringParams::MENU_EXIT
            },
        );
        self.ext_overflow_anim.target = if self.ext_overflow_open { 1.0 } else { 0.0 };
        anim |= self.ext_overflow_anim.step(
            dt,
            if self.ext_overflow_open {
                SpringParams::MENU_ENTER
            } else {
                SpringParams::MENU_EXIT
            },
        );
        self.ext_combo_anim.target = if self.ext_combo_open { 1.0 } else { 0.0 };
        anim |= self.ext_combo_anim.step(
            dt,
            if self.ext_combo_open {
                SpringParams::MENU_ENTER
            } else {
                SpringParams::MENU_EXIT
            },
        );
        self.ext_menubar_anim.target = if self.ext_menubar_open { 1.0 } else { 0.0 };
        anim |= self.ext_menubar_anim.step(
            dt,
            if self.ext_menubar_open {
                SpringParams::MENU_ENTER
            } else {
                SpringParams::MENU_EXIT
            },
        );
        self.menu_btn_anim.target = if self.menu_btn_open { 1.0 } else { 0.0 };
        anim |= self.menu_btn_anim.step(
            dt,
            if self.menu_btn_open {
                SpringParams::MENU_ENTER
            } else {
                SpringParams::MENU_EXIT
            },
        );
        self.ext_swipe_anim.target = if self.ext_swipe_open { 1.0 } else { 0.0 };
        anim |= self.ext_swipe_anim.step(dt, SpringParams::PANEL_TOGGLE);
        self.ext_range_lo_grab.target = if self.pointer_down
            && self.active_drag == HitTarget::ExtRangeSlider
            && self.ext_range_active_thumb == 0
        {
            1.0
        } else {
            0.0
        };
        self.ext_range_hi_grab.target = if self.pointer_down
            && self.active_drag == HitTarget::ExtRangeSlider
            && self.ext_range_active_thumb == 1
        {
            1.0
        } else {
            0.0
        };
        self.ext_tick_grab.target =
            if self.pointer_down && self.active_drag == HitTarget::ExtTickSlider {
                1.0
            } else {
                0.0
            };
        anim |= self.ext_range_lo_grab.step(dt, grab_p);
        anim |= self.ext_range_hi_grab.step(dt, grab_p);
        anim |= self.ext_tick_grab.step(dt, grab_p);
        if self.ext_copy_confirmed > 0.0 {
            self.ext_copy_confirmed = (self.ext_copy_confirmed - dt).max(0.0);
            anim = true;
        }
        self.ext_tick_pos.target = (self.ext_tick_idx.min(4) as f32) / 4.0;
        anim |= self.ext_tick_pos.step(dt, SpringParams::SEGMENT_SLIDE);
        self.ext_number_offset.target = 0.0;
        anim |= self.ext_number_offset.step(dt, SpringParams::TOGGLE_SWITCH);
        self.ext_page_pill.target = self.ext_page.min(4) as f32;
        anim |= self.ext_page_pill.step(dt, SpringParams::SEGMENT_SLIDE);
        for i in 0..5 {
            self.ext_rating_scales[i].target = 1.0;
            anim |= self.ext_rating_scales[i].step(dt, SpringParams::BOUNCY);
        }
        for i in 0..2 {
            self.ext_accordion_anims[i].target = if self.ext_accordion_open == Some(i) {
                1.0
            } else {
                0.0
            };
            anim |= self.ext_accordion_anims[i].step(dt, SpringParams::DISCLOSURE);
        }

        self.progress_phase = (self.progress_phase + dt) % 100.0;
        if let Some(idx) = self.focused_input {
            if idx < 3 {
                self.text_inputs[idx].step(dt);
            } else {
                self.editor_input.step(dt);
            }
        }
        if self.hovered == self.last_hovered && !matches!(self.hovered, HitTarget::None) {
            self.hover_timer += dt;
        } else {
            self.hover_timer = 0.0;
            self.last_hovered = self.hovered;
        }

        anim
    }

    pub fn hit_test(&self, px: f32, py: f32) -> HitTarget {
        if self.show_confirm_dialog {
            if self.confirm_cancel_rect.contains(px, py) {
                return HitTarget::ConfirmDialogCancel;
            }
            for (i, r) in self.confirm_action_rects.iter().enumerate() {
                if r.contains(px, py) {
                    return HitTarget::ConfirmDialogAction(i);
                }
            }
            return HitTarget::None;
        }
        if self.show_alert {
            if self.alert_cancel_rect.contains(px, py) {
                return HitTarget::AlertCancel;
            }
            if self.alert_confirm_rect.contains(px, py) {
                return HitTarget::AlertConfirm;
            }
            return HitTarget::None;
        }
        if self.show_sheet {
            if self.sheet_cancel_rect.contains(px, py) {
                return HitTarget::SheetCancel;
            }
            if self.sheet_confirm_rect.contains(px, py) {
                return HitTarget::SheetConfirm;
            }
            return HitTarget::None;
        }
        // The custom mask-color picker is a modal popover: it swallows every click while open.
        if self.mask_picker.is_some() {
            if self.mask_picker_close_rect.contains(px, py) {
                return HitTarget::ColorPickerClose;
            }
            if self.mask_picker_eyedrop_rect.contains(px, py) {
                return HitTarget::ColorPickerEyedropper;
            }
            for (i, r) in self.mask_picker_slider_rects.iter().enumerate() {
                if r.contains(px, py) {
                    return HitTarget::ColorPickerSlider(i);
                }
            }
            if self.mask_picker_rect.contains(px, py) {
                return HitTarget::ColorPickerPanel;
            }
            return HitTarget::None;
        }
        if self.picker_open && self.picker_menu_rect.contains(px, py) {
            let row_h = 32.0;
            let idx = (((py - self.picker_menu_rect.y - 6.0) / row_h).floor() as usize).min(3);
            return HitTarget::PickerOption(idx);
        }
        if self.show_command_palette {
            if self.palette_rect.contains(px, py) {
                for i in 0..5 {
                    let row = Rect::new(
                        self.palette_rect.x + 12.0,
                        self.palette_rect.y + 58.0 + i as f32 * 44.0,
                        self.palette_rect.w - 24.0,
                        38.0,
                    );
                    if row.contains(px, py) {
                        return HitTarget::CommandItem(i);
                    }
                }
            }
            return HitTarget::None;
        }

        if self.show_context_menu && self.menu_rect.contains(px, py) {
            let mut y = self.menu_rect.y + 10.0;
            for i in 0..5 {
                if i == 3 {
                    y += 10.0;
                }
                let row = Rect::new(self.menu_rect.x + 8.0, y, self.menu_rect.w - 16.0, 36.0);
                if row.contains(px, py) {
                    return HitTarget::ContextMenuItem(i);
                }
                y += 40.0;
            }
            return HitTarget::None;
        }

        if self.toast_timer > 0.0 && self.toast_action_rect.contains(px, py) {
            return HitTarget::ToastAction;
        }

        for (i, target) in [
            HitTarget::TrafficClose,
            HitTarget::TrafficMin,
            HitTarget::TrafficZoom,
        ]
        .iter()
        .enumerate()
        {
            let r = self.traffic_rects[i];
            if Rect::new(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0).contains(px, py) {
                return *target;
            }
        }
        if self.sidebar_toggle_rect.contains(px, py) {
            return HitTarget::SidebarToggle;
        }
        if self.theme_toggle_rect.contains(px, py) {
            return HitTarget::ThemeToggle;
        }
        if self.history_nav_rect.contains(px, py) {
            return if px < self.history_nav_rect.center_x() {
                HitTarget::NavBack
            } else {
                HitTarget::NavForward
            };
        }
        if self.toolbar_rect.contains(px, py) {
            let w = self.toolbar_rect.w / 3.0;
            let rel = px - self.toolbar_rect.x;
            return if rel < w {
                HitTarget::ToolbarSearch
            } else if rel < w * 2.0 {
                HitTarget::ToolbarToast
            } else {
                HitTarget::ToolbarInspector
            };
        }
        // Floating top chrome overlays the scrolling page: page content sliding underneath it
        // must never steal hits — above this line only the title-bar drag zone (or the capsules
        // handled above) is reachable.
        if py < TOP_BAR_DRAG_H {
            return HitTarget::None;
        }
        if self.content_scrollbar.last_track_rect.contains(px, py) {
            return HitTarget::ContentScrollbar;
        }
        if self.sidebar_scrollbar.last_track_rect.contains(px, py) {
            return HitTarget::SidebarScrollbar;
        }
        if self.split.show_sidebar
            && self.split.sidebar.w > 80.0
            && py >= 50.0
            && py < self.split.sidebar.h - 68.0
        {
            for (i, r) in self.sidebar_rects.iter().enumerate() {
                let sr = Rect::new(r.x, r.y - self.sidebar_scroll_y, r.w, r.h);
                if sr.contains(px, py) {
                    return HitTarget::SidebarItem(i);
                }
            }
        }

        // Active page interactive hit tests
        if self.primary_btn_rect.contains(px, py) {
            return HitTarget::PrimaryAction;
        }
        if self.secondary_btn_rect.contains(px, py) {
            return HitTarget::SecondaryAction;
        }
        if self.fusion_toggle_rect.contains(px, py) {
            return HitTarget::FusionToggle;
        }
        if self.fusion_slider_rect.contains(px, py) {
            return HitTarget::FusionSlider;
        }
        for (i, r) in self.fusion_item_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::FusionItem(i);
            }
        }
        for (i, r) in self.showcase_btn_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::ShowcaseBtn(i);
            }
        }
        for (i, r) in self.showcase_icon_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::ShowcaseIconBtn(i);
            }
        }
        if self.showcase_toolbar_rect.contains(px, py) {
            let w = self.showcase_toolbar_rect.w / 4.0;
            let idx = (((px - self.showcase_toolbar_rect.x) / w).floor() as usize).min(3);
            return HitTarget::ShowcaseToolbarItem(idx);
        }
        if self.showcase_slider_rect.contains(px, py) {
            return HitTarget::ShowcaseSlider;
        }
        if self.search_clear_rect.contains(px, py) && !self.text_inputs[1].value.is_empty() {
            return HitTarget::SearchClear;
        }
        if self.secure_eye_rect.contains(px, py) {
            return HitTarget::SecureReveal;
        }
        for (i, r) in self.text_field_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TextField(i);
            }
        }
        if self.stepper_minus_rect.contains(px, py) {
            return HitTarget::StepperMinus;
        }
        if self.stepper_plus_rect.contains(px, py) {
            return HitTarget::StepperPlus;
        }
        if self.picker_trigger_rect.contains(px, py) {
            return HitTarget::PickerTrigger;
        }
        for (i, r) in self.color_picker_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::ColorPickerSwatch(i);
            }
        }
        if self.disclosure_header_rect.contains(px, py) {
            return HitTarget::DisclosureHeader;
        }
        if self.trigger_popover_rect.contains(px, py) {
            return HitTarget::TriggerPopover;
        }
        if self.trigger_sheet_rect.contains(px, py) {
            return HitTarget::TriggerSheet;
        }
        if self.trigger_alert_rect.contains(px, py) {
            return HitTarget::TriggerAlert;
        }
        for (i, r) in self.segmented_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::SegmentedTab(i);
            }
        }
        for (i, r) in self.switch_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::DemoSwitch(i);
            }
        }
        for (i, r) in self.checkbox_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::CheckboxItem(i);
            }
        }
        for (i, r) in self.radio_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::RadioItem(i);
            }
        }
        for (i, r) in self.chip_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::ChipItem(i);
            }
        }
        for (i, r) in self.demo_tab_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::DemoTabItem(i);
            }
        }
        for (i, r) in self.list_row_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::ListRowItem(i);
            }
        }
        if self.editor_rect.contains(px, py) {
            return HitTarget::TextField(3);
        }
        for (i, r) in self.tuning_preset_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TuningPreset(i);
            }
        }
        for (i, r) in self.tuning_toggle_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TuningToggle(i);
            }
        }
        for (i, r) in self.tuning_slider_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TuningSlider(i);
            }
        }
        for (i, r) in self.top_blur_slider_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TopBlurSlider(i);
            }
        }
        if self.tuning_clarity_rect.contains(px, py) {
            return HitTarget::TuningGlobalClarity;
        }
        if self.tuning_theme_light_rect.contains(px, py) {
            return HitTarget::ThemeLight;
        }
        if self.tuning_theme_dark_rect.contains(px, py) {
            return HitTarget::ThemeDark;
        }
        for (i, r) in self.tuning_accent_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::AccentSwatch(i);
            }
        }
        if self.tuning_export_rect.contains(px, py) {
            return HitTarget::TuningExportSpecs;
        }
        for (i, r) in self.tuning_role_tab_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TuningRoleTab(i);
            }
        }
        for (i, r) in self.tuning_role_row_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TuningRoleTab(i);
            }
        }
        for (i, r) in self.tuning_role_slider_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TuningRoleSlider(i);
            }
        }
        for (i, r) in self.tuning_role_light_swatch_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TuningRoleLightColor(i);
            }
        }
        for (i, r) in self.tuning_role_dark_swatch_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TuningRoleDarkColor(i);
            }
        }
        if self.mask_picker_custom_light_rect.contains(px, py) {
            return HitTarget::MaskColorCustom(MaskTarget::Role(self.selected_role()), false);
        }
        if self.mask_picker_custom_dark_rect.contains(px, py) {
            return HitTarget::MaskColorCustom(MaskTarget::Role(self.selected_role()), true);
        }
        for (i, r) in self.top_blur_light_swatch_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TopBlurLightColor(i);
            }
        }
        for (i, r) in self.top_blur_dark_swatch_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::TopBlurDarkColor(i);
            }
        }
        if self.top_blur_custom_light_rect.contains(px, py) {
            return HitTarget::MaskColorCustom(MaskTarget::TopBlurBar, false);
        }
        if self.top_blur_custom_dark_rect.contains(px, py) {
            return HitTarget::MaskColorCustom(MaskTarget::TopBlurBar, true);
        }
        if self.trigger_confirm_rect.contains(px, py) {
            return HitTarget::TriggerConfirmDialog;
        }
        if self.show_calendar {
            if self.calendar_prev_rect.contains(px, py) {
                return HitTarget::CalendarPrevMonth;
            }
            if self.calendar_next_rect.contains(px, py) {
                return HitTarget::CalendarNextMonth;
            }
            for &(d, dr) in &self.calendar_day_rects {
                if dr.contains(px, py) {
                    return HitTarget::CalendarDay(d);
                }
            }
        }
        if self.ext_time_open {
            if self.ext_time_frame.hour_up.contains(px, py) {
                return HitTarget::ExtTimeHourUp;
            }
            if self.ext_time_frame.hour_dn.contains(px, py) {
                return HitTarget::ExtTimeHourDn;
            }
            if self.ext_time_frame.min_up.contains(px, py) {
                return HitTarget::ExtTimeMinUp;
            }
            if self.ext_time_frame.min_dn.contains(px, py) {
                return HitTarget::ExtTimeMinDn;
            }
        }
        if self.inspector_open && self.ext_inspector_close_rect.contains(px, py) {
            return HitTarget::ExtInspectorClose;
        }
        if self.date_picker_rect.contains(px, py) {
            return HitTarget::TriggerDateCalendar;
        }
        if self.ext_range_rect.contains(px, py) {
            return HitTarget::ExtRangeSlider;
        }
        if self.ext_tick_rect.contains(px, py) {
            return HitTarget::ExtTickSlider;
        }
        if self.ext_number_prev_rect.contains(px, py) {
            return HitTarget::ExtNumberPrev;
        }
        if self.ext_number_next_rect.contains(px, py) {
            return HitTarget::ExtNumberNext;
        }
        if self.ext_time_rect.contains(px, py) {
            return HitTarget::ExtTimeTrigger;
        }
        for (i, r) in self.ext_rating_rects.iter().enumerate() {
            if r.contains(px, py) {
                return HitTarget::ExtRatingStar((i + 1) as u32);
            }
        }
        if self.ext_page_prev.contains(px, py) {
            return HitTarget::ExtPaginationPrev;
        }
        if self.ext_page_next.contains(px, py) {
            return HitTarget::ExtPaginationNext;
        }
        for &(p, pr) in &self.ext_page_rects {
            if pr.contains(px, py) {
                return HitTarget::ExtPaginationPage(p);
            }
        }
        for (i, hr) in self.ext_accordion_rects.iter().enumerate() {
            if hr.contains(px, py) {
                return HitTarget::ExtAccordionHeader(i);
            }
        }
        if self.ext_overflow_open {
            for &(orig_idx, r) in &self.ext_overflow_item_rects {
                if r.contains(px, py) {
                    return HitTarget::ExtOverflowItem(orig_idx);
                }
            }
        }
        if self.ext_combo_open {
            for (i, r) in self.ext_combo_item_rects.iter().enumerate() {
                if r.contains(px, py) {
                    return HitTarget::ExtComboOption(i);
                }
            }
        }
        if self.ext_menubar_open {
            for (i, r) in self.ext_menubar_item_rects.iter().enumerate() {
                if r.contains(px, py) {
                    return HitTarget::ExtMenuBarDropdownItem(i);
                }
            }
        }
        if self.menu_btn_open {
            for (i, r) in self.menu_btn_item_rects.iter().enumerate() {
                if r.contains(px, py) {
                    return HitTarget::MenuBtnDropdownItem(i);
                }
            }
        }
        if let Some(ov) = self.ext_overflow_trigger {
            if ov.contains(px, py) {
                return HitTarget::ExtOverflowToggle;
            }
        }
        for &(orig_idx, r) in &self.ext_resp_visible_rects {
            if r.contains(px, py) {
                return HitTarget::ExtRespToolbarItem(orig_idx);
            }
        }
        if self.ext_copy_rect.contains(px, py) {
            return HitTarget::ExtCopyAction;
        }
        if self.ext_inspector_btn_rect.contains(px, py) {
            return HitTarget::ExtInspectorToggle;
        }
        if self.ext_swipe_open {
            for (i, ar) in self.ext_swipe_action_rects.iter().enumerate() {
                if ar.contains(px, py) {
                    return HitTarget::ExtSwipeAction(i);
                }
            }
        }
        if self.ext_swipe_rect.contains(px, py) {
            return HitTarget::ExtSwipeToggle;
        }
        for (i, rr) in self.ext_reorder_rects.iter().enumerate() {
            if rr.contains(px, py) {
                return HitTarget::ExtReorderItem(i);
            }
        }
        if self.ext_dropzone_rect.contains(px, py) {
            return HitTarget::ExtDropZone;
        }
        if self.ext_help_rect.contains(px, py) {
            return HitTarget::ExtHelpBtn;
        }
        for (i, xr) in self.ext_token_remove_rects.iter().enumerate() {
            if xr.contains(px, py) {
                return HitTarget::ExtTokenRemove(i);
            }
        }
        if self.ext_token_field_rect.contains(px, py) {
            return HitTarget::ExtTokenAdd;
        }
        if self.ext_combo_rect.contains(px, py) {
            return HitTarget::ExtComboToggle;
        }
        for (i, mr) in self.ext_menubar_rects.iter().enumerate() {
            if mr.contains(px, py) {
                return HitTarget::ExtMenuBarItem(i);
            }
        }
        if self.menu_btn_rect.contains(px, py) {
            return HitTarget::MenuBtnTrigger;
        }
        for (i, br) in self.breadcrumb_rects.iter().enumerate() {
            if br.contains(px, py) {
                return HitTarget::BreadcrumbItem(i);
            }
        }
        for (i, hr) in self.table_header_rects.iter().enumerate() {
            if hr.contains(px, py) {
                return HitTarget::TableHeader(i);
            }
        }
        for (i, rr) in self.table_row_rects.iter().enumerate() {
            if rr.contains(px, py) {
                return HitTarget::TableRow(i);
            }
        }
        for (i, tr) in self.tree_row_rects.iter().enumerate() {
            if tr.contains(px, py) {
                return HitTarget::TreeRowItem(i);
            }
        }
        if self.docs_link_rect.contains(px, py) {
            return HitTarget::DocsLink;
        }
        HitTarget::None
    }

    pub fn set_color_mode(&mut self, mode: ColorMode) {
        self.theme.color_mode = mode;
    }
}
