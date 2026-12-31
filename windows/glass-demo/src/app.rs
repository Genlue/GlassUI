//! `DemoApp`：展示应用的全部持久状态与 `App` 实现。
//!
//! 一个声明式应用只有两件事：
//! 1. **状态**：一组 `State<T>` 句柄（`App::new` 里用 `cx.use_state` 创建一次，之后永久复用）；
//! 2. **视图**：`App::body` 把状态映射成 `Element` 树（纯函数；`State::get()` 读取即订阅）。
//!
//! 这里没有手算 `Rect`、没有 `layout()`、没有命中测试 / 指针事件 / Direct2D 阶段调用：
//! 那些全部由 `glass-view` 运行时拥有（见 `docs/GLASSUI_DECLARATIVE.md` §2）。

use glass_view::prelude::*;

use crate::data::{self, Activity, OverlayPreset, Page};
use crate::pages;

/// 普通回调（`.on_click`）拿不到 `ActionCx` 时，把要发的 Toast 放进 `flash`，
/// 由 `App::body` 在下一次构建开头用 `cx.toast_with` 发出（与 `glass-starter` 同一模式）。
#[derive(Clone, Debug)]
pub struct Flash {
    pub kind: ToastKind,
    pub message: String,
}

impl Flash {
    pub fn info(message: impl Into<String>) -> Self {
        Self { kind: ToastKind::Info, message: message.into() }
    }
    pub fn success(message: impl Into<String>) -> Self {
        Self { kind: ToastKind::Success, message: message.into() }
    }
    pub fn warning(message: impl Into<String>) -> Self {
        Self { kind: ToastKind::Warning, message: message.into() }
    }
}

/// 应用的全部持久状态。字段都是 `State<T>` 句柄（Clone 的共享引用），可在回调里随意克隆。
pub struct DemoApp {
    // ---- 外壳 / 全局偏好（设置页与材质页共用） ----
    /// 当前页面（侧栏导航 / `Ctrl+1..4` / `--page` 切换）。
    pub page: State<Page>,
    /// 应用标题：改它 → 侧栏品牌标题实时变化。
    pub app_title: State<String>,
    /// 外观：0 浅色 / 1 深色；`body` 读到后同步给 `cx.set_dark(bool)`。
    /// 材质页的「深色外观」开关与设置页的 `segmented` 绑的是同一个 State。
    pub theme: State<usize>,
    /// 预览卡片圆角 4..=24 dp（设置页滑块；概览统计卡也跟着变）。
    pub radius: State<f32>,
    /// 紧凑列表：活动行 54→40dp、组件索引行 32→26dp、长列表行 32→26dp。
    pub compact: State<bool>,
    /// 显示副标题：页面副标题 + 活动行说明文字。
    pub show_subtitle: State<bool>,

    // ---- 概览 ----
    /// 最近活动（keyed 列表的数据源；Sheet 确认后新增，删除按钮移除）。
    pub activities: State<Vec<Activity>>,
    /// 当前悬停的活动 id（0 = 无）；行背景据此高亮。
    pub hover_activity: State<u32>,
    /// 概览页「这个演示是怎么搭起来的？」折叠提示。
    pub help_open: State<bool>,

    // ---- 组件库：搜索与各控件状态 ----
    /// 顶部组件过滤关键词（`search_field` 双向绑定）。
    pub comp_query: State<String>,
    /// 按钮区计数器。
    pub counter: State<i32>,
    /// 选择区：开关 / 复选框（含禁用示例）/ 单选。
    pub notify: State<bool>,
    pub agree: State<bool>,
    pub offline: State<bool>,
    pub quality: State<usize>,
    /// 选择区：`slider`（0..=1 演示强度）与 `slider_range`（0..=100 数值范围）。
    pub level: State<f32>,
    pub range_val: State<f32>,
    /// 分段：图表范围 0 每日 / 1 每周 / 2 每月。
    pub range_mode: State<usize>,
    /// Picker：配色 0 极光蓝 / 1 森林绿 / 2 日落橙。
    pub palette_idx: State<usize>,
    /// Stepper：0..=20 步长 1。
    pub zoom: State<f32>,
    /// Disclosure 折叠区：展开态 / 内部复选框 / 内部 Picker。
    pub advanced_open: State<bool>,
    pub experimental: State<bool>,
    pub cache_mode: State<usize>,
    /// 输入区四个控件。
    pub name: State<String>,
    pub token: State<String>,
    pub demo_search: State<String>,
    pub notes: State<String>,
    /// 「已完成演示次数」——组件库页每次「记录一次演示」+1，联动概览统计卡与侧栏 badge。
    pub demos_done: State<u32>,

    // ---- 浮层与反馈 ----
    pub sheet_open: State<bool>,
    pub alert_open: State<bool>,
    pub action_open: State<bool>,
    pub popover_open: State<bool>,
    pub menu_open: State<bool>,
    /// Popover 里的复选框（独立 State，证明浮层内容也是普通 Element 树）。
    pub popover_only: State<bool>,
    /// 菜单当前选中项（0 复制链接 / 1 导出 PNG / 2 归档会话）。
    pub menu_choice: State<usize>,
    /// Sheet 表单：名称 / 邮箱。
    pub sheet_name: State<String>,
    pub sheet_email: State<String>,
    pub flash: State<Option<Flash>>,

    // ---- 材质与光学 ----
    /// 示例玻璃浓度 0..=1：驱动材质页「当前示例」的 tint，并联动概览「材质浓度」统计卡。
    pub sample_tint: State<f32>,
    /// 节点级 `.dark(true)` 深色岛内的输入框与开关。
    pub island_field: State<String>,
    pub island_toggle: State<bool>,

    // ---- 设置页实时预览 ----
    pub preview_toggle: State<bool>,
}

impl App for DemoApp {
    fn new(cx: &mut AppCx) -> Self {
        // 应用级参数在 AppCx 阶段解析一次：`--page` / `--overlay` / `--filter` / `--expand`。
        // 宿主级参数（--shot / --dark / --size / --click / --type / --key / --wheel）由 host 消费。
        let startup = data::parse_startup(cx.args());
        let dark = cx.dark();
        let overlay = startup.overlay;
        Self {
            page: cx.use_state(|| startup.page),
            app_title: cx.use_state(|| "GlassUI".to_string()),
            theme: cx.use_state(|| if dark { 1usize } else { 0usize }),
            radius: cx.use_state(|| 14.0_f32),
            compact: cx.use_state(|| false),
            show_subtitle: cx.use_state(|| true),

            activities: cx.use_state(data::seed_activities),
            hover_activity: cx.use_state(|| 0u32),
            help_open: cx.use_state(|| startup.expand),

            comp_query: cx.use_state(|| startup.filter.clone()),
            counter: cx.use_state(|| 0i32),
            notify: cx.use_state(|| true),
            agree: cx.use_state(|| true),
            offline: cx.use_state(|| false),
            quality: cx.use_state(|| 1usize),
            level: cx.use_state(|| 0.62_f32),
            range_val: cx.use_state(|| 42.0_f32),
            range_mode: cx.use_state(|| 0usize),
            palette_idx: cx.use_state(|| 0usize),
            zoom: cx.use_state(|| 8.0_f32),
            advanced_open: cx.use_state(|| startup.expand),
            experimental: cx.use_state(|| false),
            cache_mode: cx.use_state(|| 0usize),
            name: cx.use_state(|| "GlassUI 演示".to_string()),
            token: cx.use_state(String::new),
            demo_search: cx.use_state(String::new),
            notes: cx.use_state(|| "GlassUI 的声明式视图层把「状态 → UI」交给运行时：\n· Enter 换行，自动增高\n· 超过 max_height 后内部滚动\n· 支持拖选 / 双击选词 / Ctrl+A".to_string()),
            demos_done: cx.use_state(|| 0u32),

            sheet_open: cx.use_state(|| overlay == Some(OverlayPreset::Sheet)),
            alert_open: cx.use_state(|| overlay == Some(OverlayPreset::Alert)),
            action_open: cx.use_state(|| overlay == Some(OverlayPreset::ActionSheet)),
            popover_open: cx.use_state(|| overlay == Some(OverlayPreset::Popover)),
            menu_open: cx.use_state(|| overlay == Some(OverlayPreset::Menu)),
            popover_only: cx.use_state(|| true),
            menu_choice: cx.use_state(|| 0usize),
            sheet_name: cx.use_state(String::new),
            sheet_email: cx.use_state(String::new),
            flash: cx.use_state(|| None::<Flash>),

            sample_tint: cx.use_state(|| 0.55_f32),
            island_field: cx.use_state(|| "深色岛里的输入框".to_string()),
            island_toggle: cx.use_state(|| true),

            preview_toggle: cx.use_state(|| true),
        }
    }

    fn body(&mut self, cx: &mut Cx) -> Element {
        // ① 一次性提示：普通回调把消息放进 flash，这里统一用运行时 Toast 发出（kind 可选）。
        if let Some(flash) = self.flash.get() {
            self.flash.set(None);
            cx.toast_with(flash.message, ToastOptions::new().kind(flash.kind));
        }
        // ② 外观单一数据源：theme（设置页 segmented / 材质页开关）→ 全局明暗。
        //    用 cx.set_dark 后 cx.dark() 立即反映，后续页面构建直接读到新外观。
        let want_dark = self.theme.get() == 1;
        if cx.dark() != want_dark {
            cx.set_dark(want_dark);
        }
        // ③ 页面分发 + 标准窗口外壳：
        //    window_shell(侧栏描述, detail) = 贴左缘通高的浓玻璃侧栏（交通灯 + 切换胶囊 + 导航；footer 可选声明）
        //    右侧 detail = 四个页面之一；.sheet / .alert / .action_sheet 挂在 shell 根节点上。
        let detail = pages::page(self, cx);
        let root = window_shell(pages::sidebar_spec(self), detail);
        pages::with_overlays(root, self, cx.dark())
    }

    fn backdrop(&mut self, cx: &mut Cx) -> Option<Element> {
        // 窗口背景：默认纯色（runtime 填 theme.window_bg(dark)）。只有「材质与光学」页
        // 自带彩色舞台，因为那 8 个 GlassSurfaceRole 对比面板需要彩色内容来展示折射。
        pages::backdrop(self, cx)
    }

    fn on_key(&mut self, _cx: &mut Cx, key: KeyEvent) -> bool {
        // Ctrl+1..4 切页（数字键的 VK 是 0x31..=0x34）；输入框 / 菜单消费掉的键不会冒泡到这里。
        if key.ctrl && (0x31..=0x34).contains(&key.vk) {
            self.page.set(Page::from_index((key.vk - 0x31) as usize));
            return true;
        }
        false
    }
}

impl DemoApp {
    /// 侧栏品牌标题：取自 `app_title`，留空时回退 "GlassUI"。
    pub fn brand(&self) -> String {
        let raw = self.app_title.get();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            "GlassUI".to_string()
        } else {
            trimmed.to_string()
        }
    }

    /// 外观开关的双向绑定（材质页 `toggle` 用）：读 `theme == 1`，写回 0 / 1。
    pub fn dark_binding(&self) -> Binding<bool> {
        let theme = self.theme.clone();
        Binding::new(
            {
                let theme = theme.clone();
                move || theme.get() == 1
            },
            move |dark: bool| theme.set(if dark { 1 } else { 0 }),
        )
    }

    /// 「恢复默认」：返回一个可直接交给 `.on_click_cx(..)` 的 `'static` 回调
    /// （把所有 State 句柄克隆进闭包；设置页按钮点一下重置全部演示 State，保留当前页面）。
    pub fn reset_action(&self) -> impl Fn(&mut ActionCx) + 'static {
        // 把全部 State 句柄克隆进 'static 回调（宏只是省去 41 行重复的 `let x = self.x.clone();`）
        macro_rules! clone_states {
            ($($field:ident),* $(,)?) => { $(let $field = self.$field.clone();)* };
        }
        clone_states!(
            app_title,
            theme,
            radius,
            compact,
            show_subtitle,
            activities,
            hover_activity,
            help_open,
            comp_query,
            counter,
            notify,
            agree,
            offline,
            quality,
            level,
            range_val,
            range_mode,
            palette_idx,
            zoom,
            advanced_open,
            experimental,
            cache_mode,
            name,
            token,
            demo_search,
            notes,
            demos_done,
            sheet_open,
            alert_open,
            action_open,
            popover_open,
            menu_open,
            popover_only,
            menu_choice,
            sheet_name,
            sheet_email,
            flash,
            sample_tint,
            island_field,
            island_toggle,
            preview_toggle,
        );

        move |cx: &mut ActionCx| {
            app_title.set("GlassUI".into());
            theme.set(0); // 回到浅色（下一次 body 同步 cx.set_dark(false)）
            radius.set(14.0);
            compact.set(false);
            show_subtitle.set(true);

            activities.set(data::seed_activities());
            hover_activity.set(0);
            help_open.set(false);

            comp_query.set(String::new());
            counter.set(0);
            notify.set(true);
            agree.set(true);
            offline.set(false);
            quality.set(1);
            level.set(0.62);
            range_val.set(42.0);
            range_mode.set(0);
            palette_idx.set(0);
            zoom.set(8.0);
            advanced_open.set(false);
            experimental.set(false);
            cache_mode.set(0);
            name.set("GlassUI 演示".into());
            token.set(String::new());
            demo_search.set(String::new());
            notes.set("GlassUI 的声明式视图层把「状态 → UI」交给运行时：\n· Enter 换行，自动增高\n· 超过 max_height 后内部滚动\n· 支持拖选 / 双击选词 / Ctrl+A".into());
            demos_done.set(0);

            sheet_open.set(false);
            alert_open.set(false);
            action_open.set(false);
            popover_open.set(false);
            menu_open.set(false);
            popover_only.set(true);
            menu_choice.set(0);
            sheet_name.set(String::new());
            sheet_email.set(String::new());
            flash.set(None);

            sample_tint.set(0.55);
            island_field.set("深色岛里的输入框".into());
            island_toggle.set(true);
            preview_toggle.set(true);

            cx.toast_with("已恢复默认设置（保留当前页面）", ToastOptions::new().kind(ToastKind::Success));
        }
    }
}
