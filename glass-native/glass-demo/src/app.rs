//! Application state, hit-testing, and Q弹 spring physics for the 4-page `glass-ui` showcase.

use glass_core::{
    ColorMode, LiquidGlassTokens, Rect, SplitViewLayout, SpringParams, SpringValue, ThemeConfig,
    ACCENT_PRESETS,
};
use glass_ui::{ScrollbarState, TextInputState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarPage {
    Overview = 0,
    Controls = 1,
    Optics = 2,
    Mapping = 3,
}

impl SidebarPage {
    pub const ALL: [Self; 4] = [Self::Overview, Self::Controls, Self::Optics, Self::Mapping];

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "概览",
            Self::Controls => "组件库",
            Self::Optics => "光学材质",
            Self::Mapping => "三端映射",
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
    SliderSidebarVeil,
    SliderBlur,
    SliderTint,
    SliderRefraction,
    SliderDarkHighlight,
    ToggleAutoContrast,
    ToggleTopPyramid,
    ToggleAppearsActive,
    ResetDefaults,
    DemoSwitch(usize),
    FusionToggle,
    FusionItem(usize),
    FusionSlider,
    ShowcaseBtn(usize),
    ShowcaseIconBtn(usize),
    ShowcaseToolbarItem(usize),
    ShowcaseSlider,
    TextField(usize),       // 0 = text, 1 = search, 2 = secure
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
}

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
    pub inspector_toggle_anim: [SpringValue; 3],
    pub demo_switch_anim: [SpringValue; 3],
    pub toggle_press_anim: [SpringValue; 3],
    pub demo_switch_press_anim: [SpringValue; 3],
    pub slider_grab_anim: [SpringValue; 5],
    pub showcase_slider_val: f32,
    pub showcase_slider_grab: SpringValue,
    pub fusion_slider_grab: SpringValue,
    pub force_grab_preview: bool,
    pub press_scale: SpringValue,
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
    pub text_inputs: [TextInputState; 3], // 0 = GlassTextField, 1 = GlassSearchField, 2 = GlassSecureField
    pub focused_input: Option<usize>,
    pub stepper_value: i32,
    pub picker_open: bool,
    pub picker_selected: usize,
    pub picker_anim: SpringValue,
    pub disclosure_open: bool,
    pub disclosure_anim: SpringValue,
    pub show_popover: bool,
    pub popover_anim: SpringValue,
    pub show_sheet: bool,
    pub sheet_anim: SpringValue,
    pub show_alert: bool,
    pub alert_anim: SpringValue,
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

    // Logical dp geometry cache
    pub win_w_dp: f32,
    pub win_h_dp: f32,
    pub split: SplitViewLayout,
    pub toolbar_rect: Rect,
    pub sidebar_toggle_rect: Rect,
    pub history_nav_rect: Rect,
    pub traffic_rects: [Rect; 3],
    pub traffic_group_rect: Rect,
    pub header_title_x: f32,
    pub primary_btn_rect: Rect,
    pub secondary_btn_rect: Rect,
    pub inspector_controls: Vec<(HitTarget, Rect)>,
    pub sidebar_rects: [Rect; 4],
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
            inspector_open: true,
            sidebar_anim: SpringValue::new(1.0),
            inspector_anim: SpringValue::new(1.0),

            sidebar_pill_top: SpringValue::new(108.0),
            sidebar_pill_bot: SpringValue::new(144.0),
            seg_thumb_x: SpringValue::new(0.0),
            inspector_toggle_anim: [SpringValue::new(1.0), SpringValue::new(1.0), SpringValue::new(1.0)],
            demo_switch_anim: [SpringValue::new(1.0), SpringValue::new(0.0), SpringValue::new(1.0)],
            toggle_press_anim: [SpringValue::new(0.0); 3],
            demo_switch_press_anim: [SpringValue::new(0.0); 3],
            slider_grab_anim: [SpringValue::new(0.0); 5],
            showcase_slider_val: 0.62,
            showcase_slider_grab: SpringValue::new(0.0),
            fusion_slider_grab: SpringValue::new(0.0),
            force_grab_preview: false,
            press_scale: SpringValue::new(1.0),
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
            disclosure_open: true,
            disclosure_anim: SpringValue::new(1.0),
            show_popover: false,
            popover_anim: SpringValue::new(0.0),
            show_sheet: false,
            sheet_anim: SpringValue::new(0.0),
            show_alert: false,
            alert_anim: SpringValue::new(0.0),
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
            sidebar_toggle_rect: Rect::default(),
            history_nav_rect: Rect::default(),
            traffic_rects: [Rect::default(); 3],
            traffic_group_rect: Rect::default(),
            header_title_x: 260.0,
            primary_btn_rect: Rect::default(),
            secondary_btn_rect: Rect::default(),
            inspector_controls: Vec::with_capacity(28),
            sidebar_rects: [Rect::default(); 4],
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

        let header_cy = 26.0_f32;
        let cap_h = 34.0_f32;

        // Pixel-accurate macOS 27 Traffic Lights (measured 2x Retina: 28px->14dp diam, 46px->23dp pitch, 32px->16dp left margin)
        let d = 14.0_f32;
        let pitch = 23.0_f32;
        let first_cx = 16.0 + d * 0.5;
        for i in 0..3 {
            let cx = first_cx + i as f32 * pitch;
            self.traffic_rects[i] = Rect::new(cx - d * 0.5, header_cy - d * 0.5, d, d);
        }
        let lights_right = self.traffic_rects[2].right();
        self.traffic_group_rect = Rect::new(
            self.traffic_rects[0].x - 6.0,
            header_cy - 12.0,
            lights_right - self.traffic_rects[0].x + 12.0,
            24.0,
        );

        // Sidebar toggle glass capsule glides mathematically between sidebar top-right & traffic lights
        let toggle_w = 34.0_f32;
        let toggle_collapsed_x = lights_right + 14.0;
        let toggle_expanded_x = LiquidGlassTokens::SIDEBAR_WIDTH_DP - 14.0 - toggle_w;
        let toggle_x = toggle_collapsed_x + (toggle_expanded_x - toggle_collapsed_x) * sb_frac;
        self.sidebar_toggle_rect = Rect::new(toggle_x, header_cy - cap_h * 0.5, toggle_w, cap_h);

        // Permanent SwiftUI 27 Back / Forward (`< | >`) glass capsule on left of top blur bar!
        let nav_w = 66.0_f32;
        let nav_expanded_x = self.split.sidebar.right() + 20.0;
        let nav_collapsed_x = self.sidebar_toggle_rect.right() + 10.0;
        let nav_x = nav_collapsed_x + (nav_expanded_x - nav_collapsed_x) * sb_frac;
        self.history_nav_rect = Rect::new(nav_x, header_cy - cap_h * 0.5, nav_w, cap_h);

        self.header_title_x = self.history_nav_rect.right() + 14.0;

        let tb_w = 114.0;
        let tb_x = if self.split.show_inspector && self.split.inspector.w > 120.0 {
            self.split.content.right() - tb_w - 20.0
        } else {
            w - tb_w - 18.0
        };
        self.toolbar_rect = Rect::new(tb_x, header_cy - cap_h * 0.5, tb_w, cap_h);

        let pw = 468.0_f32.min(w - 80.0);
        let ph = 312.0;
        self.palette_rect = Rect::new(self.split.content.center_x() - pw * 0.5, (h - ph) * 0.34, pw, ph);

        let tw = 440.0_f32.min(self.split.content.w - 40.0).max(260.0);
        let th = 42.0;
        self.toast_rect = Rect::new(self.split.content.center_x() - tw * 0.5, h - th - 22.0, tw, th);
        self.toast_action_rect = Rect::new(self.toast_rect.right() - 74.0, self.toast_rect.y + 7.0, 64.0, 28.0);

        let mw = 216.0;
        let mh = 228.0;
        let min_mx = self.split.content.x + 12.0;
        let max_mx = (self.split.content.right() - mw - 12.0).max(min_mx);
        let mx = self.context_menu_pos.0.clamp(min_mx, max_mx);
        let my = self.context_menu_pos.1.clamp(56.0, (h - mh - 20.0).max(56.0));
        self.menu_rect = Rect::new(mx, my, mw, mh);

        let sx = self.split.sidebar.x + 12.0;
        let sw = (self.split.sidebar.w - 24.0).max(0.0);
        let mut sy = 108.0;
        for i in 0..4 {
            self.sidebar_rects[i] = Rect::new(sx, sy, sw, 36.0);
            sy += 40.0;
        }

        self.inspector_controls.clear();
        if self.split.show_inspector && self.split.inspector.w > 120.0 {
            let p = self.split.inspector;
            let ix = p.x + 18.0;
            let iw = p.w - 36.0;
            let mut y = 58.0;

            let half = (iw - 6.0) * 0.5;
            self.inspector_controls.push((HitTarget::ThemeLight, Rect::new(ix, y, half, 29.0)));
            self.inspector_controls.push((HitTarget::ThemeDark, Rect::new(ix + half + 6.0, y, half, 29.0)));
            y += 58.0;

            let sw_sz = 24.0;
            let gap = (iw - sw_sz * 4.0) / 3.0;
            for i in 0..8 {
                let col = (i % 4) as f32;
                let row = (i / 4) as f32;
                self.inspector_controls.push((
                    HitTarget::AccentSwatch(i),
                    Rect::new(ix + col * (sw_sz + gap), y + row * (sw_sz + 10.0), sw_sz, sw_sz),
                ));
            }
            y += 78.0;

            for target in [
                HitTarget::SliderSidebarVeil,
                HitTarget::SliderBlur,
                HitTarget::SliderTint,
                HitTarget::SliderRefraction,
                HitTarget::SliderDarkHighlight,
            ] {
                self.inspector_controls.push((target, Rect::new(ix, y + 16.0, iw, 20.0)));
                y += 44.0;
            }
            y += 10.0;

            for target in [
                HitTarget::ToggleAutoContrast,
                HitTarget::ToggleTopPyramid,
                HitTarget::ToggleAppearsActive,
            ] {
                self.inspector_controls.push((target, Rect::new(ix, y, iw, 28.0)));
                y += 34.0;
            }
            y += 18.0;

            self.inspector_controls.push((HitTarget::ResetDefaults, Rect::new(ix, y, iw, 34.0)));
        }
    }

    pub fn select_tab(&mut self, index: usize) {
        let idx = index.min(3);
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
        self.selected_accent_idx = 0;
        self.segmented_idx = 0;
        self.fusion_merged = true;
        self.fusion_strength = 0.78;
        self.show_toast("已恢复默认参数 (侧栏62%遮罩 · 纯上下高光 · 4dp/24%)");
    }

    pub fn slider_index(target: HitTarget) -> Option<usize> {
        match target {
            HitTarget::SliderSidebarVeil => Some(0),
            HitTarget::SliderBlur => Some(1),
            HitTarget::SliderTint => Some(2),
            HitTarget::SliderRefraction => Some(3),
            HitTarget::SliderDarkHighlight => Some(4),
            _ => None,
        }
    }

    pub fn slider_value(&self, target: HitTarget) -> f32 {
        match target {
            HitTarget::SliderSidebarVeil => (self.theme.sidebar_veil_alpha - 0.40) / 0.54,
            HitTarget::SliderBlur => self.theme.glass_blur_dp / 16.0,
            HitTarget::SliderTint => self.theme.glass_tint_alpha / 0.65,
            HitTarget::SliderRefraction => self.theme.outer_refraction_amount_dp / 24.0,
            HitTarget::SliderDarkHighlight => self.theme.dark_highlight_strength / 1.2,
            HitTarget::FusionSlider => self.fusion_strength,
            HitTarget::ShowcaseSlider => self.showcase_slider_val,
            _ => 0.0,
        }
    }

    pub fn set_slider_from_x(&mut self, target: HitTarget, rect: Rect, px: f32) {
        let t = ((px - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
        match target {
            HitTarget::SliderSidebarVeil => self.theme.sidebar_veil_alpha = 0.40 + t * 0.54,
            HitTarget::SliderBlur => self.theme.glass_blur_dp = t * 16.0,
            HitTarget::SliderTint => self.theme.glass_tint_alpha = t * 0.65,
            HitTarget::SliderRefraction => {
                self.theme.outer_refraction_amount_dp = t * 24.0;
                self.theme.outer_refraction_height_dp = (t * 24.0 * 1.2).clamp(0.0, 28.0);
            }
            HitTarget::SliderDarkHighlight => self.theme.dark_highlight_strength = t * 1.2,
            HitTarget::FusionSlider => {
                self.fusion_strength = t;
                self.fusion_merged = t > 0.35;
                self.fusion_anim.target = t;
            }
            HitTarget::ShowcaseSlider => self.showcase_slider_val = t,
            _ => {}
        }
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
        anim |= self.seg_thumb_x.step(dt, SpringParams::new(0.70, 0.30));

        // Metaball liquid glass fusion spring
        self.fusion_anim.target = if self.fusion_merged { self.fusion_strength.max(0.55) } else { 0.0 };
        anim |= self.fusion_anim.step(dt, SpringParams::new(0.68, 0.42));

        let toggle_p = SpringParams::new(0.66, 0.26);
        let insp_targets = [
            self.theme.auto_contrast_foreground,
            self.theme.top_blur_pyramid_enabled,
            self.theme.appears_active,
        ];
        for i in 0..3 {
            self.inspector_toggle_anim[i].target = if insp_targets[i] { 1.0 } else { 0.0 };
            anim |= self.inspector_toggle_anim[i].step(dt, toggle_p);
            self.demo_switch_anim[i].target = if self.demo_switches[i] { 1.0 } else { 0.0 };
            anim |= self.demo_switch_anim[i].step(dt, toggle_p);
        }

        let grab_p = SpringParams::new(0.66, 0.24);
        let active_slider = if self.pointer_down {
            Self::slider_index(self.active_drag)
        } else {
            None
        };
        for i in 0..5 {
            self.slider_grab_anim[i].target = if active_slider == Some(i) { 1.0 } else { 0.0 };
            anim |= self.slider_grab_anim[i].step(dt, grab_p);
        }
        let showcase_grabbed = self.force_grab_preview
            || (self.pointer_down && self.active_drag == HitTarget::ShowcaseSlider);
        self.showcase_slider_grab.target = if showcase_grabbed { 1.0 } else { 0.0 };
        anim |= self.showcase_slider_grab.step(dt, grab_p);

        let fusion_grabbed = self.pointer_down && self.active_drag == HitTarget::FusionSlider;
        self.fusion_slider_grab.target = if fusion_grabbed { 1.0 } else { 0.0 };
        anim |= self.fusion_slider_grab.step(dt, grab_p);

        let insp_toggle_targets = [HitTarget::ToggleAutoContrast, HitTarget::ToggleTopPyramid, HitTarget::ToggleAppearsActive];
        for i in 0..3 {
            let p_insp = self.pointer_down && self.pressed_target == insp_toggle_targets[i];
            self.toggle_press_anim[i].target = if p_insp { 1.0 } else { 0.0 };
            anim |= self.toggle_press_anim[i].step(dt, grab_p);
            let p_demo = self.pointer_down && self.pressed_target == HitTarget::DemoSwitch(i);
            self.demo_switch_press_anim[i].target = if p_demo { 1.0 } else { 0.0 };
            anim |= self.demo_switch_press_anim[i].step(dt, grab_p);
        }

        self.press_scale.target = if self.pointer_down && !matches!(self.pressed_target, HitTarget::None) {
            0.93
        } else {
            1.0
        };
        let press_p = if self.pointer_down { SpringParams::PRESS_DOWN } else { SpringParams::new(0.60, 0.28) };
        anim |= self.press_scale.step(dt, press_p);

        self.menu_anim.target = if self.show_context_menu { 1.0 } else { 0.0 };
        anim |= self.menu_anim.step(dt, if self.show_context_menu { SpringParams::POPUP_ENTER } else { SpringParams::POPUP_EXIT });
        self.palette_anim.target = if self.show_command_palette { 1.0 } else { 0.0 };
        anim |= self.palette_anim.step(dt, if self.show_command_palette { SpringParams::POPUP_ENTER } else { SpringParams::POPUP_EXIT });

        if self.toast_timer > 0.0 {
            self.toast_timer = (self.toast_timer - dt).max(0.0);
            anim = true;
        }
        self.toast_anim.target = if self.toast_timer > 0.0 { 1.0 } else { 0.0 };
        anim |= self.toast_anim.step(dt, SpringParams::new(0.70, 0.32));

        self.picker_anim.target = if self.picker_open { 1.0 } else { 0.0 };
        anim |= self.picker_anim.step(dt, SpringParams::POPUP_ENTER);
        self.disclosure_anim.target = if self.disclosure_open { 1.0 } else { 0.0 };
        anim |= self.disclosure_anim.step(dt, SpringParams::new(0.78, 0.32));
        self.popover_anim.target = if self.show_popover { 1.0 } else { 0.0 };
        anim |= self.popover_anim.step(dt, SpringParams::POPUP_ENTER);
        self.sheet_anim.target = if self.show_sheet { 1.0 } else { 0.0 };
        anim |= self.sheet_anim.step(dt, if self.show_sheet { SpringParams::POPUP_ENTER } else { SpringParams::POPUP_EXIT });
        self.alert_anim.target = if self.show_alert { 1.0 } else { 0.0 };
        anim |= self.alert_anim.step(dt, if self.show_alert { SpringParams::POPUP_ENTER } else { SpringParams::POPUP_EXIT });

        self.progress_phase = (self.progress_phase + dt) % 100.0;
        if let Some(idx) = self.focused_input {
            self.text_inputs[idx].step(dt);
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
        if self.picker_open && self.picker_menu_rect.contains(px, py) {
            let row_h = 32.0;
            let idx = (((py - self.picker_menu_rect.y - 6.0) / row_h).floor() as usize).min(3);
            return HitTarget::PickerOption(idx);
        }
        if self.show_command_palette {
            if self.palette_rect.contains(px, py) {
                for i in 0..5 {
                    let row = Rect::new(self.palette_rect.x + 12.0, self.palette_rect.y + 58.0 + i as f32 * 44.0, self.palette_rect.w - 24.0, 38.0);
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
                if i == 3 { y += 10.0; }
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

        for (i, target) in [HitTarget::TrafficClose, HitTarget::TrafficMin, HitTarget::TrafficZoom].iter().enumerate() {
            let r = self.traffic_rects[i];
            if Rect::new(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0).contains(px, py) {
                return *target;
            }
        }
        if self.sidebar_toggle_rect.contains(px, py) {
            return HitTarget::SidebarToggle;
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
        if self.split.show_inspector && self.split.inspector.w > 120.0 {
            for (target, r) in &self.inspector_controls {
                if r.contains(px, py) {
                    return *target;
                }
            }
        }
        if self.content_scrollbar.last_track_rect.contains(px, py) {
            return HitTarget::ContentScrollbar;
        }
        if self.sidebar_scrollbar.last_track_rect.contains(px, py) {
            return HitTarget::SidebarScrollbar;
        }
        if self.split.show_sidebar && self.split.sidebar.w > 80.0 && py >= 50.0 && py < self.split.sidebar.h - 68.0 {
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
        HitTarget::None
    }

    pub fn set_color_mode(&mut self, mode: ColorMode) {
        self.theme.color_mode = mode;
    }
}
