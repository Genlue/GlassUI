//! `StarterApp`：官方 `glass-view` 声明式 starter 的应用状态与 `App` 实现。
//!
//! 一个声明式应用只有两件事：
//! 1. **状态**：一组 `State<T>` 句柄（`App::new` 里用 `cx.use_state` 创建一次，之后永久复用）；
//! 2. **视图**：`App::body` 把状态映射成 `Element` 树（纯函数；`State::get()` 读取即订阅）。
//!
//! 不需要手算 `Rect`、不需要 `layout()` / `hit_test` / `pointer_down` / `begin_d2d` / `present`。

use glass_view::prelude::*;

use crate::model::{self, Page, Task};
use crate::pages;

/// 应用的全部持久状态。字段都是 `State<T>` 句柄（Clone 的共享引用），可在回调里随意克隆。
pub struct StarterApp {
    /// 当前页面：任务清单 / 偏好 / 空白模板。
    pub(crate) page: State<Page>,
    /// 任务表：唯一数据源（标题、完成态、优先级都在 `Task` 上）。
    pub(crate) tasks: State<Vec<Task>>,
    /// 任务清单页过滤：0 全部 / 1 进行中 / 2 已完成（绑定到 `segmented`）。
    pub(crate) filter: State<usize>,
    /// 快速添加输入框的草稿（绑定到 `text_field`）。
    pub(crate) draft: State<String>,
    /// 「新建任务」Sheet：是否打开 / 标题输入 / 优先级滑块 0..=1。
    pub(crate) sheet_open: State<bool>,
    pub(crate) sheet_title: State<String>,
    pub(crate) sheet_priority: State<f32>,
    /// 「清除已完成」确认框是否打开。
    pub(crate) confirm_open: State<bool>,
    /// 偏好页：显示已完成 / 紧凑模式 / 圆角(dp) / 主题(0 浅色 1 深色 2 跟随系统) / 应用标题。
    pub(crate) show_done: State<bool>,
    pub(crate) compact: State<bool>,
    pub(crate) radius: State<f32>,
    pub(crate) theme: State<usize>,
    pub(crate) app_title: State<String>,
    /// 「高级选项」是否展开（`--details` 启动时即展开）。
    pub(crate) details_open: State<bool>,
    /// 高级选项：每周目标（0..=20）。
    pub(crate) goal: State<f32>,
    /// 一次性提示：Sheet / Alert 的普通回调拿不到 `ActionCx`，把消息放这里，由 `body` 用 `cx.toast` 发出。
    pub(crate) flash: State<Option<String>>,
    /// 启动时的系统外观（主题选「跟随系统」时回到它；`--dark` 也计入其中）。
    system_dark: bool,
}

impl App for StarterApp {
    fn new(cx: &mut AppCx) -> Self {
        // 应用级参数自己解析：`--page 0|1|blank`、`--blank`、`--sheet`、`--details`、`--confirm`。
        let startup = model::parse_startup(cx.args());
        let system_dark = cx.dark();
        Self {
            page: cx.use_state(|| startup.page),
            tasks: cx.use_state(model::seed_tasks),
            filter: cx.use_state(|| 0usize),
            draft: cx.use_state(String::new),
            sheet_open: cx.use_state(|| startup.sheet),
            sheet_title: cx.use_state(String::new),
            sheet_priority: cx.use_state(|| 0.5_f32),
            confirm_open: cx.use_state(|| startup.confirm),
            show_done: cx.use_state(|| true),
            compact: cx.use_state(|| false),
            radius: cx.use_state(|| 12.0_f32),
            theme: cx.use_state(|| if system_dark { 1usize } else { 0 }),
            app_title: cx.use_state(|| "GlassUI".to_string()),
            details_open: cx.use_state(|| startup.details),
            goal: cx.use_state(|| 8.0_f32),
            flash: cx.use_state(|| None::<String>),
            system_dark,
        }
    }

    fn body(&mut self, cx: &mut Cx) -> Element {
        // ① 一次性提示：`flash` 里有消息就用 `Cx::toast` 发出（运行时计时、底部居中、非模态）。
        if let Some(msg) = self.flash.get() {
            self.flash.set(None);
            cx.toast(msg);
        }
        // ② 主题偏好 → 全局明暗：偏好页的 segmented 只写 `theme`，这里把它同步给运行时。
        let want_dark = self.want_dark();
        if cx.dark() != want_dark {
            cx.set_dark(want_dark);
        }
        // ③ 页面分发：body 只是「状态 → Element」。detail = 三页之一；根节点用标准窗口外壳
        //     `window_shell(侧栏描述, detail)`：贴左缘通高的高浓玻璃侧栏 + 交通灯 / 切换胶囊
        //    + 导航，右侧 detail 填满剩余宽度。.sheet / .alert 浮层挂在 shell 根节点上。
        let detail = match self.page.get() {
            Page::Blank => pages::blank_page(cx),
            Page::Tasks => pages::tasks_page(self, cx),
            Page::Prefs => pages::prefs_page(self, cx),
        };
        let root = window_shell(pages::sidebar_spec(self), detail);
        pages::with_dialogs(root, self, cx.dark())
    }

    fn on_key(&mut self, _cx: &mut Cx, key: KeyEvent) -> bool {
        // Ctrl+N：打开「新建任务」Sheet。未被输入框 / 菜单消费的键才冒泡到这里；返回 true 表示已消费。
        if key.ctrl && key.letter() == Some('n') {
            self.sheet_open.set(true);
            return true;
        }
        false
    }
}

impl StarterApp {
    /// 主题偏好 → 目标明暗：0 浅色 / 1 深色 / 2 跟随系统（以启动时的系统外观为准）。
    fn want_dark(&self) -> bool {
        match self.theme.get() {
            0 => false,
            1 => true,
            _ => self.system_dark,
        }
    }
}
