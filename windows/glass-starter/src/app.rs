//! GlassUI Starter 的应用层：业务状态、输入路由与声明式渲染。
//!
//! 宿主代码（Win32 / DWM / DPI / 定时器 / 消息循环）在 host.rs；
//! 本文件只关心“画什么”和“点哪里做什么”。

use glass_core::{
    ChromeMetrics, ColorF, ColorMode, GlassSurfaceRole, MaskTarget, Rect, SpringParams,
    SpringValue, ThemeConfig,
};
use glass_ui::{
    draw_icon, fill_rect, fill_rrect, sidebar_layout, truncate_text, ButtonOptions,
    DisclosureState, GlassButton, GlassButtonStyle, GlassCard, GlassConfirmationDialog,
    GlassContext, GlassSheet, GlassSidebar, GlassTextField, HistoryNavCapsule, Icon, InputKey,
    InputSession, SegmentedState, SidebarFooter, SidebarNavItem, SidebarOptions, SidebarSurface,
    SidebarToggleCapsule, SliderState, Text, TextInputState, ToggleState, TrafficLights,
};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD,
};

pub const DEFAULT_WIN_W: f32 = 1180.0;
pub const DEFAULT_WIN_H: f32 = 760.0;
pub const MIN_WIN_W: f32 = 900.0;
pub const MIN_WIN_H: f32 = 600.0;
pub const HEADER_H: f32 = 52.0;
pub const SIDEBAR_W: f32 = 232.0;
pub const PAGE_COUNT: usize = 2;

const PAD: f32 = 28.0;
const TASK_ROW_PITCH: f32 = 42.0;
const PAGE_TITLES: [&str; PAGE_COUNT] = ["任务清单", "偏好"];
const PRIORITIES: [&str; 3] = ["低", "中", "高"];
const NAV_ITEMS: [SidebarNavItem<'static>; PAGE_COUNT] = [
    SidebarNavItem {
        icon: Icon::Check,
        label: "任务",
        label_en: "Tasks",
    },
    SidebarNavItem {
        icon: Icon::Gear,
        label: "偏好",
        label_en: "Settings",
    },
];

#[derive(Debug, Clone)]
pub struct Task {
    pub title: String,
    pub done: bool,
    pub priority: usize,
}

fn sample_tasks() -> Vec<Task> {
    vec![
        Task { title: "搭建 GlassUI Starter 并运行 cargo run -p glass-starter".into(), done: true, priority: 1 },
        Task { title: "在输入框中添加第一条任务，按 Enter 提交".into(), done: false, priority: 1 },
        Task { title: "打开「偏好」页，拖动滑块、切换分段控件、展开高级选项".into(), done: false, priority: 2 },
        Task { title: "这是一条故意写得很长的任务标题：用来演示 truncate_text 在窄列中的单行截断与省略号效果，即使内容继续变长，也应当保持单行稳定，不挤压右侧的优先级标签".into(), done: false, priority: 0 },
    ]
}

/// 可由 pointer_up 返回给宿主的窗口级动作（其余交互都在应用层完成）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostAction {
    Close,
    Minimize,
    Maximize,
}

/// 参与命中测试与按压缩放的控件 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    TrafficClose,
    TrafficMinimize,
    TrafficMaximize,
    SidebarToggle,
    NavBack,
    NavForward,
    SidebarItem(usize),
    InputFocus,
    AddButton,
    OpenSheet,
    ClearDone,
    ToggleFilter,
    TaskRow(usize),
    ToggleNotify,
    SliderGoal,
    Segmented(usize),
    DisclosureHeader,
    ThemeButton,
    ResetButton,
    SheetCancel,
    SheetOk,
    ConfirmAction(usize),
    ConfirmCancel,
}

/// 每帧布局时写入、供下一帧命中测试使用的矩形缓存（立即模式宿主的常见做法）。
#[derive(Clone, Default)]
struct Hits {
    chrome: ChromeMetrics,
    sidebar_toggle: Rect,
    history_nav: Rect,
    sidebar_items: Vec<Rect>,
    input: Rect,
    add: Rect,
    open_sheet: Rect,
    clear_done: Rect,
    toggle_filter: Rect,
    task_rows: Vec<Rect>,
    task_ids: Vec<usize>,
    toggle_notify: Rect,
    slider: Rect,
    segmented: Rect,
    segmented_cells: [Rect; 3],
    disclosure_header: Rect,
    theme_button: Rect,
    reset_button: Rect,
    sheet_input: Rect,
    sheet_cancel: Rect,
    sheet_ok: Rect,
    confirm_actions: Vec<Rect>,
    confirm_cancel: Rect,
}

struct Layout {
    win_w: f32,
    win_h: f32,
    sidebar: Rect,
    content: Rect,
    hits: Hits,
}

pub struct AppState {
    pub theme: ThemeConfig,
    pub dark: bool,
    pub shot: bool,
    pub sidebar_open: bool,
    pub input: InputSession,
    pub new_task: TextInputState,
    pub dirty: bool,
    page: usize,
    win_w: f32,
    win_h: f32,
    hover: Option<Control>,
    pressed: Option<Control>,
    hits: Hits,
    tasks: Vec<Task>,
    status: String,
    sidebar_anim: SpringValue,
    filter_open_only: ToggleState,
    notify: ToggleState,
    weekly_goal: SliderState,
    priority: SegmentedState,
    details: DisclosureState,
    sheet_open: bool,
    sheet_anim: SpringValue,
    confirm_open: bool,
    confirm_anim: SpringValue,
    /// `--blank` 模式：Some 时整个窗口交给 `blank::BlankPage`（画布 + 浮层最小模板）。
    blank: Option<crate::blank::BlankPage>,
}

impl AppState {
    pub fn new(win_w: f32, win_h: f32, dark: bool, shot: bool) -> Self {
        let mut theme = ThemeConfig::default();
        theme.color_mode = if dark {
            ColorMode::Dark
        } else {
            ColorMode::Light
        };
        Self {
            theme,
            dark,
            shot,
            sidebar_open: true,
            input: InputSession::new(1.0),
            new_task: TextInputState::new(""),
            dirty: true,
            page: 0,
            win_w: win_w.max(1.0),
            win_h: win_h.max(1.0),
            hover: None,
            pressed: None,
            hits: Hits::default(),
            tasks: sample_tasks(),
            status: "提示：Enter 添加任务 · Ctrl+B 折叠侧栏 · Esc 关闭弹层".into(),
            sidebar_anim: SpringValue::new(1.0),
            filter_open_only: ToggleState::new(false),
            notify: ToggleState::new(true),
            weekly_goal: SliderState::with_range(8.0, 0.0, 20.0),
            priority: SegmentedState::new(1, 3),
            details: DisclosureState::new(false),
            sheet_open: false,
            sheet_anim: SpringValue::new(0.0),
            confirm_open: false,
            confirm_anim: SpringValue::new(0.0),
            blank: None,
        }
    }

    /// 切到空白最小模板页（`--blank`）：画布 + 一个 `GlassPanel` + 一个按钮/图标按钮。
    pub fn set_blank(&mut self) {
        self.blank = Some(crate::blank::BlankPage::new(self.win_w, self.win_h));
        self.hover = None;
        self.pressed = None;
        self.dirty = true;
    }

    pub fn viewport(&self) -> (f32, f32) {
        (self.win_w, self.win_h)
    }
    pub fn sidebar_fraction(&self) -> f32 {
        self.sidebar_anim.value.clamp(0.0, 1.0)
    }
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }
    pub fn modal_visible(&self) -> bool {
        if self.blank.is_some() {
            return false;
        }
        self.sheet_visible() || self.confirm_visible()
    }
    fn sheet_visible(&self) -> bool {
        self.sheet_open || self.sheet_anim.value > 0.02
    }
    fn confirm_visible(&self) -> bool {
        self.confirm_open || self.confirm_anim.value > 0.02
    }
    fn focus_input(&mut self, focused: bool) {
        self.input.set_focus(if focused { Some(1) } else { None });
        self.dirty = true;
    }

    pub fn set_viewport(&mut self, w_dp: f32, h_dp: f32) {
        let (w, h) = (w_dp.max(1.0), h_dp.max(1.0));
        if (w - self.win_w).abs() > 0.01 || (h - self.win_h).abs() > 0.01 {
            self.win_w = w;
            self.win_h = h;
            self.pressed = None;
            self.hover = None;
            if let Some(blank) = self.blank.as_mut() {
                blank.set_viewport(w, h);
            }
            self.dirty = true;
        }
    }

    pub fn set_active(&mut self, active: bool) {
        if self.theme.appears_active != active {
            self.theme.appears_active = active;
            self.dirty = true;
        }
    }

    pub fn set_page(&mut self, index: usize) {
        let index = index.min(PAGE_COUNT - 1);
        if self.page != index {
            self.page = index;
            self.hover = None;
            self.pressed = None;
            self.status = format!("已切换到「{}」页。", PAGE_TITLES[index]);
            self.dirty = true;
        }
    }

    pub fn toggle_sidebar(&mut self) {
        if self.blank.is_some() || self.modal_visible() {
            return;
        }
        self.sidebar_open = !self.sidebar_open;
        self.sidebar_anim.target = if self.sidebar_open { 1.0 } else { 0.0 };
        self.dirty = true;
    }

    pub fn open_sheet(&mut self) {
        self.sheet_open = true;
        self.sheet_anim.target = 1.0;
        if self.shot {
            self.sheet_anim.snap(1.0);
        }
        self.confirm_open = false;
        self.confirm_anim.target = 0.0;
        self.input.set_focus(Some(1));
        self.dirty = true;
    }

    fn close_sheet(&mut self) {
        self.sheet_open = false;
        self.sheet_anim.target = 0.0;
        self.focus_input(false);
    }

    pub fn open_confirm(&mut self) {
        self.confirm_open = true;
        self.confirm_anim.target = 1.0;
        if self.shot {
            self.confirm_anim.snap(1.0);
        }
        self.focus_input(false);
    }

    /// 截图/演示用：立即展开“高级选项”，方便一次截到 Text 测量与截断内容。
    pub fn expand_details(&mut self) {
        self.details.snap(true);
        self.dirty = true;
    }

    fn close_confirm(&mut self) {
        self.confirm_open = false;
        self.confirm_anim.target = 0.0;
        self.dirty = true;
    }

    pub fn escape(&mut self) {
        if let Some(blank) = self.blank.as_mut() {
            let _ = blank.escape();
            self.dirty = true;
            return;
        }
        if self.sheet_open {
            self.close_sheet();
        } else if self.confirm_open {
            self.close_confirm();
        } else if self.input.has_focus() {
            self.focus_input(false);
        }
        self.dirty = true;
    }

    /// 把输入框内容加入清单；由“添加”按钮、Enter 或 Sheet 的“完成”调用。
    pub fn submit_task(&mut self) {
        let title = self.new_task.value.trim().to_string();
        if title.is_empty() {
            self.status = "请先输入任务标题（支持中文 IME）。".into();
            self.dirty = true;
            return;
        }
        let priority = self.priority.selected().min(2);
        self.tasks.push(Task {
            title,
            done: false,
            priority,
        });
        self.new_task = TextInputState::new("");
        self.status = format!("已添加任务，共 {} 项。", self.tasks.len());
        if self.sheet_open {
            self.close_sheet();
        }
        self.dirty = true;
    }

    /// 所有内置弹簧 + 面板弹簧 + 光标闪烁都从这里推进；返回是否需要重绘。
    pub fn step(&mut self, dt: f32) -> bool {
        if let Some(blank) = self.blank.as_mut() {
            let animating = blank.step(dt);
            let redraw = animating || self.dirty;
            self.dirty = false;
            return redraw;
        }
        let mut animating = false;
        animating |= self.sidebar_anim.step(dt, SpringParams::PANEL_TOGGLE);
        animating |= self.sheet_anim.step(dt, SpringParams::SHEET_ENTER);
        animating |= self.confirm_anim.step(dt, SpringParams::ALERT_ENTER);
        animating |= self.filter_open_only.step(dt);
        animating |= self.notify.step(dt);
        animating |= self.weekly_goal.step(dt);
        animating |= self.priority.step(dt);
        animating |= self.details.step(dt);
        if self.input.has_focus() {
            self.new_task.step(dt);
            animating = true; // caret blink
        }
        let redraw = animating || self.dirty;
        self.dirty = false;
        redraw
    }

    fn layout(&self) -> Layout {
        let win_w = self.win_w.max(1.0);
        let win_h = self.win_h.max(1.0);
        let fraction = self.sidebar_fraction();
        let sidebar = Rect::new(0.0, 0.0, SIDEBAR_W * fraction, win_h);
        let content = Rect::new(
            sidebar.right(),
            0.0,
            (win_w - sidebar.right()).max(0.0),
            win_h,
        );
        let chrome =
            ChromeMetrics::for_header(Rect::new(0.0, 0.0, win_w, HEADER_H), SIDEBAR_W, fraction)
                .with_content_right(content.right());
        let x = content.x + PAD;
        let w = (content.w - PAD * 2.0).max(320.0);
        let mut hits = Hits {
            chrome,
            sidebar_toggle: chrome.sidebar_toggle(),
            history_nav: chrome.history_nav(),
            ..Hits::default()
        };
        hits.sidebar_items =
            sidebar_layout(sidebar, &SidebarOptions::new("GlassUI Starter", &NAV_ITEMS)).item_rects;
        match self.page {
            0 => {
                hits.input = Rect::new(x, 126.0, (w - 104.0).max(160.0), 36.0);
                hits.add = Rect::new(x + w - 92.0, 126.0, 92.0, 36.0);
                hits.open_sheet = Rect::new(x, 178.0, 128.0, 34.0);
                hits.clear_done = Rect::new(x + 140.0, 178.0, 128.0, 34.0);
                let card = Rect::new(x, 232.0, w, (win_h - 232.0 - PAD - 28.0).max(160.0));
                hits.toggle_filter = Rect::new(card.right() - 60.0, card.y + 16.0, 40.0, 22.0);
                let rows_top = card.y + 54.0;
                let max_rows = ((card.bottom() - 36.0 - rows_top) / TASK_ROW_PITCH)
                    .floor()
                    .max(0.0) as usize;
                let filter = self.filter_open_only.is_on();
                let visible = self
                    .tasks
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| !filter || !t.done)
                    .map(|(i, _)| i);
                for (row, id) in visible.take(max_rows).enumerate() {
                    hits.task_ids.push(id);
                    hits.task_rows.push(Rect::new(
                        card.x + 14.0,
                        rows_top + row as f32 * TASK_ROW_PITCH,
                        card.w - 28.0,
                        36.0,
                    ));
                }
            }
            _ => {
                hits.toggle_notify = Rect::new(x + w - 60.0, 141.0, 40.0, 22.0);
                hits.slider = Rect::new(x + 24.0, 200.0, (w - 48.0).max(160.0), 14.0);
                hits.segmented = Rect::new(x + 24.0, 252.0, 246.0, 32.0);
                for (i, cell) in hits.segmented_cells.iter_mut().enumerate() {
                    *cell = Rect::new(
                        hits.segmented.x + 3.0 + i as f32 * 80.0,
                        hits.segmented.y + 3.0,
                        80.0,
                        26.0,
                    );
                }
                hits.theme_button = Rect::new(x, 338.0, 136.0, 34.0);
                hits.open_sheet = Rect::new(x + 146.0, 338.0, 128.0, 34.0);
                hits.reset_button = Rect::new(x + 284.0, 338.0, 112.0, 34.0);
                hits.disclosure_header = Rect::new(x, 392.0, w, 40.0);
            }
        }
        Layout {
            win_w,
            win_h,
            sidebar,
            content,
            hits,
        }
    }

    /// 命中测试：正在淡出的弹层仍优先拦截点击。
    fn hit_control(&self, x: f32, y: f32) -> Option<Control> {
        if self.blank.is_some() {
            return None;
        }
        if self.sheet_visible() {
            if self.hits.sheet_cancel.contains(x, y) {
                return Some(Control::SheetCancel);
            }
            if self.hits.sheet_ok.contains(x, y) {
                return Some(Control::SheetOk);
            }
            if self.hits.sheet_input.contains(x, y) {
                return Some(Control::InputFocus);
            }
            return None;
        }
        if self.confirm_visible() {
            if let Some(i) = self
                .hits
                .confirm_actions
                .iter()
                .position(|r| r.contains(x, y))
            {
                return Some(Control::ConfirmAction(i));
            }
            if self.hits.confirm_cancel.contains(x, y) {
                return Some(Control::ConfirmCancel);
            }
            return None;
        }
        let hits = self.layout().hits;
        let lights = hits.chrome.traffic_lights();
        if lights[0].contains(x, y) {
            return Some(Control::TrafficClose);
        }
        if lights[1].contains(x, y) {
            return Some(Control::TrafficMinimize);
        }
        if lights[2].contains(x, y) {
            return Some(Control::TrafficMaximize);
        }
        if hits.sidebar_toggle.contains(x, y) {
            return Some(Control::SidebarToggle);
        }
        if hits.history_nav.contains(x, y) {
            return Some(if x < hits.history_nav.center_x() {
                Control::NavBack
            } else {
                Control::NavForward
            });
        }
        if self.sidebar_anim.value > 0.5 {
            if let Some(i) = hits.sidebar_items.iter().position(|r| r.contains(x, y)) {
                return Some(Control::SidebarItem(i));
            }
        }
        match self.page {
            0 => {
                if hits.input.contains(x, y) {
                    return Some(Control::InputFocus);
                }
                if hits.add.contains(x, y) {
                    return Some(Control::AddButton);
                }
                if hits.open_sheet.contains(x, y) {
                    return Some(Control::OpenSheet);
                }
                if hits.clear_done.contains(x, y) {
                    return Some(Control::ClearDone);
                }
                if hits.toggle_filter.contains(x, y) {
                    return Some(Control::ToggleFilter);
                }
                if let Some(i) = hits.task_rows.iter().position(|r| r.contains(x, y)) {
                    return Some(Control::TaskRow(i));
                }
            }
            _ => {
                if hits.toggle_notify.contains(x, y) {
                    return Some(Control::ToggleNotify);
                }
                if hits.slider.contains(x, y) {
                    return Some(Control::SliderGoal);
                }
                if let Some(i) = hits.segmented_cells.iter().position(|r| r.contains(x, y)) {
                    return Some(Control::Segmented(i));
                }
                if hits.disclosure_header.contains(x, y) {
                    return Some(Control::DisclosureHeader);
                }
                if hits.theme_button.contains(x, y) {
                    return Some(Control::ThemeButton);
                }
                if hits.open_sheet.contains(x, y) {
                    return Some(Control::OpenSheet);
                }
                if hits.reset_button.contains(x, y) {
                    return Some(Control::ResetButton);
                }
            }
        }
        None
    }

    pub fn hit_test(&self, x: f32, y: f32) -> Option<Control> {
        self.hit_control(x, y)
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) {
        if let Some(blank) = self.blank.as_mut() {
            let _ = blank.pointer_down(x, y);
            self.dirty = true;
            return;
        }
        let control = self.hit_control(x, y);
        self.pressed = control;
        self.hover = control;
        match control {
            Some(Control::InputFocus) => self.focus_input(true),
            Some(Control::SliderGoal) => {
                self.focus_input(false);
                self.weekly_goal.begin_drag();
                self.drag_slider(x);
            }
            _ => self.focus_input(false),
        }
        self.dirty = true;
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) {
        if let Some(blank) = self.blank.as_mut() {
            if blank.pointer_move(x, y) {
                self.dirty = true;
            }
            return;
        }
        if self.pressed == Some(Control::SliderGoal) {
            self.drag_slider(x);
            return;
        }
        let hover = self.hit_control(x, y);
        if hover != self.hover {
            self.hover = hover;
            self.dirty = true;
        }
    }

    /// 滚轮转发（`host.rs` 的 `WM_MOUSEWHEEL`）：`delta` 以 120 为一格，向上滚为正。
    /// 默认页面不消费滚轮（空实现，不产生任何副作用）；模板里的 `--blank` 页用它做画布缩放。
    pub fn on_wheel(&mut self, x: f32, y: f32, delta: f32) {
        if let Some(blank) = self.blank.as_mut() {
            if blank.on_wheel(x, y, delta) {
                self.dirty = true;
            }
        }
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) -> Option<HostAction> {
        if let Some(blank) = self.blank.as_mut() {
            let _ = blank.pointer_up(x, y);
            self.dirty = true;
            return None;
        }
        let control = self.pressed.take()?;
        let over = self.hit_control(x, y) == Some(control);
        self.hover = self.hit_control(x, y);
        self.dirty = true;
        if control == Control::SliderGoal {
            self.weekly_goal.end_drag();
            return None;
        }
        if !over {
            return None;
        }
        self.hover = Some(control);
        self.activate(control)
    }

    fn drag_slider(&mut self, x: f32) {
        let r = self.hits.slider;
        if r.w > 0.0 {
            self.weekly_goal.drag_to(((x - r.x) / r.w).clamp(0.0, 1.0));
            self.dirty = true;
        }
    }

    fn toggle_theme(&mut self) {
        self.dark = !self.dark;
        self.theme.color_mode = if self.dark {
            ColorMode::Dark
        } else {
            ColorMode::Light
        };
        self.status = if self.dark {
            "已切换到深色外观。"
        } else {
            "已切换到浅色外观。"
        }
        .into();
        self.dirty = true;
    }

    fn reset_data(&mut self) {
        self.tasks = sample_tasks();
        self.new_task = TextInputState::new("");
        self.filter_open_only.snap(false);
        self.notify.snap(true);
        self.weekly_goal = SliderState::with_range(8.0, 0.0, 20.0);
        self.priority = SegmentedState::new(1, 3);
        self.details.snap(false);
        self.status = "已重置示例数据与默认值。".into();
        self.dirty = true;
    }

    fn activate(&mut self, control: Control) -> Option<HostAction> {
        match control {
            Control::TrafficClose => return Some(HostAction::Close),
            Control::TrafficMinimize => return Some(HostAction::Minimize),
            Control::TrafficMaximize => return Some(HostAction::Maximize),
            Control::SidebarToggle => self.toggle_sidebar(),
            Control::NavBack => self.set_page(self.page.saturating_sub(1)),
            Control::NavForward => self.set_page((self.page + 1).min(PAGE_COUNT - 1)),
            Control::SidebarItem(i) => self.set_page(i.min(PAGE_COUNT - 1)),
            Control::ToggleFilter => {
                self.filter_open_only.toggle();
                self.hover = None;
                self.status = if self.filter_open_only.is_on() {
                    "仅显示未完成任务。".into()
                } else {
                    "显示全部任务。".into()
                };
            }
            Control::TaskRow(row) => {
                if let Some(&id) = self.hits.task_ids.get(row) {
                    if let Some(t) = self.tasks.get_mut(id) {
                        t.done = !t.done;
                        let title = t.title.clone();
                        self.status =
                            format!("{}：{title}", if t.done { "已完成" } else { "重新打开" });
                    }
                }
                self.hover = None;
            }
            Control::AddButton => self.submit_task(),
            Control::OpenSheet => self.open_sheet(),
            Control::ClearDone => {
                if self.tasks.iter().any(|t| t.done) {
                    self.open_confirm();
                } else {
                    self.status = "没有已完成的任务可以清除。".into();
                }
            }
            Control::ToggleNotify => self.notify.toggle(),
            Control::Segmented(i) => self.priority.select(i),
            Control::DisclosureHeader => self.details.toggle(),
            Control::ThemeButton => self.toggle_theme(),
            Control::ResetButton => self.reset_data(),
            Control::SheetCancel => self.close_sheet(),
            Control::SheetOk => {
                if self.new_task.value.trim().is_empty() {
                    self.close_sheet();
                } else {
                    self.submit_task();
                }
            }
            Control::ConfirmAction(_) => {
                self.tasks.retain(|t| !t.done);
                self.confirm_open = false;
                self.confirm_anim.target = 0.0;
                self.hover = None;
                self.status = "已清除所有已完成任务。".into();
            }
            Control::ConfirmCancel => self.close_confirm(),
            Control::SliderGoal | Control::InputFocus => {}
        }
        self.dirty = true;
        None
    }

    // ------------------------------------------------------------------ rendering

    pub fn render(&mut self, engine: &mut GlassEngine) {
        self.render_frame(engine, true);
    }

    /// 与 [`Self::render`] 完全相同，但结尾不调用 `present`。
    ///
    /// 截图模式用：最后一帧由宿主通过 `GlassEngine::capture_after_present` 先拷贝当前
    /// backbuffer 到 staging、再 present，避免 `Present` 后读回已被回收的旧缓冲。
    pub fn render_without_present(&mut self, engine: &mut GlassEngine) {
        self.render_frame(engine, false);
    }

    fn render_frame(&mut self, engine: &mut GlassEngine, present: bool) {
        if let Some(blank) = self.blank.as_mut() {
            blank.render(engine, &self.theme, self.dark, present);
            return;
        }
        let layout = self.layout();
        let mut hits = layout.hits.clone();
        let (win_w, win_h) = (layout.win_w, layout.win_h);
        let theme = self.theme;
        let dark = self.dark;
        let accent = theme.accent_color();
        let bg = theme.window_bg(dark);
        let (sidebar, content) = (layout.sidebar, layout.content);
        let live =
            engine.sidebar_liquid_ready && !self.shot && self.sidebar_open && sidebar.w > 2.0;

        // 1) Backbuffer：live 侧栏时透明，让独立 GpuLens 透出；否则铺实底。
        if live {
            engine.clear_backbuffer([0.0; 4]);
        } else {
            engine.clear_backbuffer([bg.r, bg.g, bg.b, 1.0]);
        }

        // 2) page 层：硬表面、文字、侧栏（所有会切 offscreen 的控件都不在这里调用）。
        engine.begin_d2d(
            Some(&engine.pool.page),
            Some(if live {
                [0.0; 4]
            } else {
                [bg.r, bg.g, bg.b, 1.0]
            }),
        );
        if live {
            fill_rect(
                engine,
                Rect::new(
                    sidebar.right(),
                    0.0,
                    (win_w - sidebar.right()).max(0.0),
                    win_h,
                ),
                bg,
            );
        }
        {
            let page_ctx = page_context(engine, &theme, dark, accent);
            self.draw_hard_content(engine, &page_ctx, content, &hits);
            self.draw_sidebar(engine, &page_ctx, sidebar, live, dark);
        }
        engine.end_d2d();
        engine.blit_to_backbuffer(&engine.pool.page, false);

        // 3) 顶部滚动边缘模糊（对应 SwiftUI 的 scrollEdgeEffectStyle）。
        if theme.top_blur_pyramid_enabled {
            engine.build_top_blur_pyramid(theme.top_blur_radius_scale);
            let tint =
                ColorF::from_hex(theme.mask_rgb(MaskTarget::TopBlurBar, dark)).with_alpha(0.55);
            engine.draw_top_blur_pyramid_in_rect(content, theme.top_blur_height_dp, 0.85, tint);
        }

        // 4) 标准上下文：from_engine 会完成 Chrome 角色模糊并绑定 backdrop。
        let ctx = GlassContext::from_engine(engine, &theme, dark, accent);
        self.draw_top_chrome(engine, &ctx, &hits);
        match self.page {
            0 => self.draw_tasks_glass(engine, &ctx, &mut hits),
            _ => self.draw_prefs_glass(engine, &ctx, &mut hits),
        }
        self.draw_overlays(engine, &ctx, &mut hits);
        if present {
            engine.present(false);
        }
        self.hits = hits;
    }

    fn draw_hard_content(
        &self,
        engine: &GlassEngine,
        ctx: &GlassContext,
        content: Rect,
        hits: &Hits,
    ) {
        let x = content.x + PAD;
        let w = (content.w - PAD * 2.0).max(320.0);
        let (pri, sec) = (ctx.txt_primary(), ctx.txt_secondary());
        let status = truncate_text(engine, &self.status, w, 11.0, DWRITE_FONT_WEIGHT_NORMAL);
        Text::new(status)
            .size(11.0)
            .color(sec)
            .draw(engine, Rect::new(x, self.win_h - 34.0, w, 18.0));
        if self.page == 0 {
            Text::new("任务清单")
                .size(24.0)
                .weight(DWRITE_FONT_WEIGHT_BOLD)
                .color(pri)
                .draw(engine, Rect::new(x, 62.0, w, 34.0));
            Text::new("GlassUI Starter · 最小可运行的声明式桌面宿主模板")
                .size(12.0)
                .color(sec)
                .draw(engine, Rect::new(x, 98.0, w, 18.0));
            let card = Rect::new(x, 232.0, w, (self.win_h - 232.0 - PAD - 28.0).max(160.0));
            GlassCard::draw(engine, ctx, card, 16.0);
            Text::new("全部任务")
                .size(13.0)
                .weight(DWRITE_FONT_WEIGHT_SEMI_BOLD)
                .color(pri)
                .draw(engine, Rect::new(card.x + 18.0, card.y + 13.0, 180.0, 28.0));
            let toggle = hits.toggle_filter;
            Text::new("仅显示未完成")
                .size(11.5)
                .color(sec)
                .trailing()
                .draw(
                    engine,
                    Rect::new(toggle.x - 8.0 - 120.0, toggle.y, 120.0, toggle.h),
                );
            let rows_top = card.y + 54.0;
            let row_count = hits.task_rows.len();
            if row_count == 0 {
                Text::new("没有任务。在输入框写下第一项，按 Enter 或点击“添加”。")
                    .size(12.0)
                    .color(sec)
                    .draw(
                        engine,
                        Rect::new(card.x + 18.0, rows_top + 8.0, card.w - 36.0, 22.0),
                    );
            }
            for (row, &id) in hits.task_ids.iter().enumerate() {
                let Some(task) = self.tasks.get(id) else {
                    continue;
                };
                let r = hits.task_rows[row];
                if self.hover == Some(Control::TaskRow(row)) {
                    fill_rrect(engine, r, 10.0, ctx.subtle_fill());
                }
                let mark = Rect::new(r.x + 10.0, r.center_y() - 9.0, 18.0, 18.0);
                let mark_bg = if task.done {
                    ctx.accent
                } else if ctx.is_dark {
                    ColorF::rgba(1.0, 1.0, 1.0, 0.16)
                } else {
                    ColorF::rgba(0.0, 0.0, 0.0, 0.12)
                };
                fill_rrect(engine, mark, 9.0, mark_bg);
                if task.done {
                    if let Ok(brush) = engine.brush(ColorF::WHITE) {
                        draw_icon(
                            &engine.d2d_dc,
                            &engine.d2d_factory,
                            Icon::Check,
                            mark.center_x(),
                            mark.center_y(),
                            10.0,
                            1.8,
                            &brush,
                        );
                    }
                }
                let title_w = (r.w - 118.0).max(40.0);
                let title = truncate_text(
                    engine,
                    &task.title,
                    title_w,
                    12.5,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                );
                Text::new(title)
                    .size(12.5)
                    .weight(DWRITE_FONT_WEIGHT_SEMI_BOLD)
                    .color(if task.done { sec } else { pri })
                    .draw(engine, Rect::new(r.x + 38.0, r.y, title_w, r.h));
                Text::new(PRIORITIES[task.priority.min(2)])
                    .size(10.5)
                    .color(sec)
                    .trailing()
                    .draw(engine, Rect::new(r.right() - 70.0, r.y, 62.0, r.h));
                if row + 1 < row_count {
                    fill_rect(
                        engine,
                        Rect::new(r.x + 38.0, r.bottom() + 3.0, r.w - 38.0, 1.0),
                        ctx.separator(),
                    );
                }
            }
            let visible_total = if self.filter_open_only.is_on() {
                self.tasks.iter().filter(|t| !t.done).count()
            } else {
                self.tasks.len()
            };
            if visible_total > row_count {
                let more = format!(
                    "还有 {} 项未显示：本模板未包含滚动列表。",
                    visible_total - row_count
                );
                Text::new(more).size(10.5).color(sec).draw(
                    engine,
                    Rect::new(card.x + 18.0, card.bottom() - 28.0, card.w - 36.0, 16.0),
                );
            }
        } else {
            Text::new("偏好")
                .size(24.0)
                .weight(DWRITE_FONT_WEIGHT_BOLD)
                .color(pri)
                .draw(engine, Rect::new(x, 62.0, w, 34.0));
            Text::new("状态对象自带弹簧：改逻辑值 → step(dt) → 再绘制，无需宿主管理 progress。")
                .size(12.0)
                .color(sec)
                .draw(engine, Rect::new(x, 98.0, w, 18.0));
            let card = Rect::new(x, 124.0, w, 196.0);
            GlassCard::draw(engine, ctx, card, 16.0);
            Text::new("计划与节奏")
                .size(13.0)
                .weight(DWRITE_FONT_WEIGHT_SEMI_BOLD)
                .color(pri)
                .draw(engine, Rect::new(card.x + 18.0, card.y + 13.0, 200.0, 28.0));
            let toggle = hits.toggle_notify;
            Text::new("专注时通知")
                .size(11.5)
                .color(sec)
                .trailing()
                .draw(
                    engine,
                    Rect::new(toggle.x - 8.0 - 100.0, toggle.y, 100.0, toggle.h),
                );
            Text::new("新任务默认优先级")
                .size(11.0)
                .weight(DWRITE_FONT_WEIGHT_MEDIUM)
                .color(sec)
                .draw(engine, Rect::new(x + 24.0, 228.0, 240.0, 16.0));
            Text::new("未包含：滚动列表、多浮窗、系统托盘与通用 View/状态框架。")
                .size(10.5)
                .color(sec)
                .draw(engine, Rect::new(x, 534.0, w, 16.0));
        }
    }

    fn draw_sidebar(
        &self,
        engine: &GlassEngine,
        ctx: &GlassContext,
        sidebar: Rect,
        live: bool,
        dark: bool,
    ) {
        if sidebar.w < 20.0 {
            return;
        }
        let footer = SidebarFooter {
            title: if live {
                "Live Liquid 侧栏"
            } else {
                "实底侧栏 · 模板演示"
            },
            subtitle: Some("Ctrl+B 折叠 · 点击导航"),
        };
        let surface = if live {
            let res = self.theme.resolve_role(GlassSurfaceRole::Sidebar, dark);
            SidebarSurface::Veil(res.tint_color.with_alpha(res.tint_alpha.clamp(0.0, 1.0)))
        } else {
            SidebarSurface::Solid
        };
        let hovered = match self.hover {
            Some(Control::SidebarItem(i)) => Some(i),
            _ => None,
        };
        let options = SidebarOptions::new("GlassUI Starter", &NAV_ITEMS)
            .section_title("工作区")
            .active(self.page)
            .hovered(hovered)
            .footer(footer)
            .surface(surface);
        let _ = GlassSidebar::draw(engine, ctx, sidebar, options, |_, _, _| 0.0);
    }

    fn draw_top_chrome(&self, engine: &GlassEngine, ctx: &GlassContext, hits: &Hits) {
        let chrome = hits.chrome;
        let hover_lights = matches!(
            self.hover,
            Some(Control::TrafficClose | Control::TrafficMinimize | Control::TrafficMaximize)
        );
        TrafficLights::draw(
            engine,
            &chrome.traffic_lights(),
            hover_lights,
            ctx.appears_active,
            ctx.is_dark,
        );
        let toggle_press = if self.pressed == Some(Control::SidebarToggle) {
            0.94
        } else {
            1.0
        };
        SidebarToggleCapsule::draw(
            engine,
            ctx,
            hits.sidebar_toggle,
            self.sidebar_open,
            toggle_press,
        );
        let hover_side = match self.hover {
            Some(Control::NavBack) => Some(0),
            Some(Control::NavForward) => Some(1),
            _ => None,
        };
        let pressed_side = match self.pressed {
            Some(Control::NavBack) => Some(0),
            Some(Control::NavForward) => Some(1),
            _ => None,
        };
        HistoryNavCapsule::draw(
            engine,
            ctx,
            hits.history_nav,
            self.page > 0,
            self.page + 1 < PAGE_COUNT,
            hover_side,
            pressed_side,
            if pressed_side.is_some() { 0.94 } else { 1.0 },
        );
        let title_x = chrome.header_title_x();
        let title_w = (chrome.toolbar().x - chrome.theme_gap - title_x).max(40.0);
        let title = truncate_text(
            engine,
            PAGE_TITLES[self.page],
            title_w,
            13.5,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
        );
        engine.begin_d2d(None, None);
        Text::new(title)
            .size(13.5)
            .weight(DWRITE_FONT_WEIGHT_SEMI_BOLD)
            .color(ctx.txt_primary())
            .draw(engine, Rect::new(title_x, 9.0, title_w, 34.0));
        engine.end_d2d();
    }

    fn draw_tasks_glass(&mut self, engine: &GlassEngine, ctx: &GlassContext, hits: &mut Hits) {
        self.filter_open_only.draw(engine, ctx, hits.toggle_filter);
        let focused = self.input.has_focus();
        let hover_input = self.hover == Some(Control::InputFocus);
        GlassTextField::draw(
            engine,
            ctx,
            hits.input,
            &mut self.new_task,
            "写下新任务，回车添加（支持中文 IME）",
            focused,
            hover_input,
        );
        GlassButton::draw_with(
            engine,
            ctx,
            hits.add,
            ButtonOptions::new("添加")
                .icon(Icon::Plus)
                .style(GlassButtonStyle::Prominent)
                .hovered(self.hover == Some(Control::AddButton)),
        );
        GlassButton::draw_with(
            engine,
            ctx,
            hits.open_sheet,
            ButtonOptions::new("新建任务…")
                .icon(Icon::Sparkle)
                .style(GlassButtonStyle::Glass)
                .hovered(self.hover == Some(Control::OpenSheet)),
        );
        GlassButton::draw_with(
            engine,
            ctx,
            hits.clear_done,
            ButtonOptions::new("清除已完成")
                .icon(Icon::Trash)
                .style(GlassButtonStyle::Bordered)
                .hovered(self.hover == Some(Control::ClearDone)),
        );
    }

    fn draw_prefs_glass(&mut self, engine: &GlassEngine, ctx: &GlassContext, hits: &mut Hits) {
        self.notify.draw(engine, ctx, hits.toggle_notify);
        self.weekly_goal
            .draw(engine, ctx, hits.slider, Some("每周目标（项）"));
        let labels = ["低", "中", "高"];
        let mut cells = [Rect::default(); 3];
        self.priority
            .draw(engine, ctx, hits.segmented, &labels, &mut cells);
        hits.segmented_cells = cells;
        let header = hits.disclosure_header;
        let (hdr, _) = self.details.draw_with(engine, ctx, header.x, header.y, header.w,
            "高级选项", "展开查看 Text 测量与截断", 86.0, |engine, ctx, area| {
                // 内容闭包在折叠组结束自己的 D2D 会话后才被调用（无 active D2D、无 clip），
                // 且仅在完全展开时触发。Text 的 measure / draw_auto_height / draw 走原始
                // Direct2D 路径，因此在闭包内自行开启并结束一个 D2D 会话。
                engine.begin_d2d(None, None);
                let note = Text::new("这段说明由 Text 的 wrap + max_lines(2) + truncate 绘制：宽度不足时自动换成两行并在末尾省略；下方是 measure() 和 draw_auto_height() 的实时结果。")
                    .size(11.5).color(ctx.txt_secondary()).wrap(true).max_lines(2).truncate(true);
                let m = note.measure(engine, area.w);
                let used = note.draw_auto_height(engine, area.x, area.y, area.w);
                let info = format!("measure() → {} 行 / {:.1} dp；draw_auto_height() → {:.1} dp", m.line_count, m.height, used);
                Text::new(info).size(10.5).color(ctx.txt_secondary())
                    .draw(engine, Rect::new(area.x, area.y + used + 2.0, area.w, 16.0));
                engine.end_d2d();
            });
        hits.disclosure_header = Rect::new(hdr.x, hdr.y, hdr.w, 40.0);
        let theme_label = if self.dark {
            "切换为浅色"
        } else {
            "切换为深色"
        };
        let theme_icon = if self.dark { Icon::Sun } else { Icon::Moon };
        GlassButton::draw_with(
            engine,
            ctx,
            hits.theme_button,
            ButtonOptions::new(theme_label)
                .icon(theme_icon)
                .style(GlassButtonStyle::Glass)
                .hovered(self.hover == Some(Control::ThemeButton)),
        );
        GlassButton::draw_with(
            engine,
            ctx,
            hits.open_sheet,
            ButtonOptions::new("新建任务…")
                .icon(Icon::Plus)
                .style(GlassButtonStyle::Glass)
                .hovered(self.hover == Some(Control::OpenSheet)),
        );
        GlassButton::draw_with(
            engine,
            ctx,
            hits.reset_button,
            ButtonOptions::new("重置示例")
                .icon(Icon::Refresh)
                .style(GlassButtonStyle::Bordered)
                .hovered(self.hover == Some(Control::ResetButton)),
        );
    }

    fn draw_overlays(&mut self, engine: &GlassEngine, ctx: &GlassContext, hits: &mut Hits) {
        let (win_w, win_h) = (self.win_w, self.win_h);
        if self.sheet_visible() {
            let focused = self.input.has_focus();
            let hover_input = self.hover == Some(Control::InputFocus);
            let priority = PRIORITIES[self.priority.selected().min(2)];
            let (cancel, confirm) = GlassSheet::draw_with(
                engine,
                ctx,
                win_w,
                win_h,
                440.0,
                260.0,
                "新建任务",
                "输入标题后点“完成”，或在输入框里按 Enter。",
                self.sheet_anim.value,
                |engine, ctx, area| {
                    let field = Rect::new(area.x, area.y + 2.0, area.w, 34.0);
                    hits.sheet_input = field;
                    // 标准控件直接调用（GlassTextField::draw 自己管理 D2D 会话）。
                    GlassTextField::draw(
                        engine,
                        ctx,
                        field,
                        &mut self.new_task,
                        "任务标题",
                        focused,
                        hover_input,
                    );
                    let hint = format!("新任务将使用优先级「{priority}」。");
                    // 原始 Text::draw 需要 active D2D：在 Sheet 闭包内自行包裹 begin/end。
                    engine.begin_d2d(None, None);
                    Text::new(hint)
                        .size(11.0)
                        .color(ctx.txt_secondary())
                        .draw(engine, Rect::new(area.x, area.y + 46.0, area.w, 18.0));
                    engine.end_d2d();
                },
            );
            hits.sheet_cancel = cancel;
            hits.sheet_ok = confirm;
        }
        if self.confirm_visible() {
            let actions: [(&str, bool); 1] = [("移除已完成任务", true)];
            let (action_rects, cancel) = GlassConfirmationDialog::draw(
                engine,
                ctx,
                win_w,
                win_h,
                "清除已完成任务？",
                "这会从清单中移除所有已完成的任务，且无法撤销。",
                &actions,
                "取消",
                self.confirm_anim.value,
            );
            hits.confirm_actions = action_rects;
            hits.confirm_cancel = cancel;
        }
    }
}

fn page_context<'a>(
    engine: &'a GlassEngine,
    theme: &'a ThemeConfig,
    dark: bool,
    accent: ColorF,
) -> GlassContext<'a> {
    let res = theme.resolve_role(GlassSurfaceRole::Chrome, dark);
    GlassContext {
        theme,
        is_dark: dark,
        accent,
        appears_active: theme.appears_active,
        glass: theme.glass_for_role(GlassSurfaceRole::Chrome, dark),
        overlay_glass: theme.glass_for_role(GlassSurfaceRole::Popover, dark),
        tint: res.tint_color,
        backdrop: &engine.pool.blur_b,
        crisp_backdrop: &engine.pool.page,
        overlay_backdrop: &engine.pool.pyr_8,
    }
}

/// 供宿主在按键处理中引用，避免在 host.rs 重复映射键码。
pub fn input_key_from_vk(vk: u16) -> Option<InputKey> {
    match vk {
        0x08 => Some(InputKey::Backspace),
        0x2E => Some(InputKey::Delete),
        0x25 => Some(InputKey::Left),
        0x27 => Some(InputKey::Right),
        0x26 => Some(InputKey::Up),
        0x28 => Some(InputKey::Down),
        0x24 => Some(InputKey::Home),
        0x23 => Some(InputKey::End),
        _ => None,
    }
}
