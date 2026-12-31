//! 纯逻辑模型：任务数据、统计 / 过滤 / 增删 / 校验，以及应用级 CLI 解析。
//!
//! 这里没有任何 GPU / 窗口 / 运行时依赖，全部是普通函数，可直接在 `cargo test` 里断言。
//! （写自己的 App 时也建议照这个习惯：把业务规则抽成纯函数，`App::body` 只负责把状态映射成 Element。）

/// 应用级页面：`--page 0|1|blank`、`--blank` 与侧栏导航都切换它。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// 任务清单页（`--page 0`，默认）。
    Tasks,
    /// 偏好页（`--page 1`）：主题 / 圆角 / 紧凑模式 / 显示已完成 / 应用标题。
    Prefs,
    /// 空白模板页（`--blank` 或 `--page blank`）：整窗画布 + 居中浮动面板。
    Blank,
}

/// 优先级标签，下标 = `Task::priority`（0 低 / 1 中 / 2 高）。
pub const PRIORITY_LABELS: [&str; 3] = ["低", "中", "高"];

/// 一条任务。`done` / `title` / `priority` 都是普通字段，整体放在 `State<Vec<Task>>` 里。
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
    /// 0 低 / 1 中 / 2 高。
    pub priority: u8,
}

/// 任务统计（全部 / 进行中 / 已完成）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    pub total: usize,
    pub open: usize,
    pub done: usize,
}

/// 示例任务：第一行就是「怎么用」，其中一条故意设为已完成（灰色 + 让「清除已完成」有内容可清）。
pub fn seed_tasks() -> Vec<Task> {
    vec![
        Task { id: 1, title: "在输入框中添加第一条任务，按 Enter 提交".into(), done: false, priority: 1 },
        Task { id: 2, title: "打开「偏好」页，切换主题、圆角与紧凑模式".into(), done: true, priority: 0 },
        Task { id: 3, title: "试试「新建任务」Sheet 与「清除已完成」确认框".into(), done: false, priority: 2 },
    ]
}

/// 下一个可用的任务 id（当前最大 id + 1）。
pub fn next_id(tasks: &[Task]) -> u32 {
    tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1
}

/// 校验并添加一条任务：标题 `trim()` 后为空则拒绝并返回 `false`；否则追加到末尾并返回 `true`。
pub fn add_task(tasks: &mut Vec<Task>, title: &str, priority: u8) -> bool {
    let title = title.trim();
    if title.is_empty() {
        return false;
    }
    tasks.push(Task { id: next_id(tasks), title: title.to_string(), done: false, priority: priority.min(2) });
    true
}

/// 设置某条任务的完成态；找不到 id 返回 `false`。
pub fn set_done(tasks: &mut [Task], id: u32, done: bool) -> bool {
    match tasks.iter_mut().find(|t| t.id == id) {
        Some(t) => {
            t.done = done;
            true
        }
        None => false,
    }
}

/// 删除一条任务。
pub fn remove_task(tasks: &mut Vec<Task>, id: u32) {
    tasks.retain(|t| t.id != id);
}

/// 清除所有已完成任务，返回清掉的条数。
pub fn clear_done(tasks: &mut Vec<Task>) -> usize {
    let before = tasks.len();
    tasks.retain(|t| !t.done);
    before - tasks.len()
}

/// 统计全部 / 进行中 / 已完成。
pub fn stats(tasks: &[Task]) -> Stats {
    let done = tasks.iter().filter(|t| t.done).count();
    Stats { total: tasks.len(), open: tasks.len() - done, done }
}

/// 任务清单页的可见任务（克隆出来给 `for_each` 用）。
///
/// `filter`：0 全部 / 1 进行中 / 2 已完成；`show_done == false`（偏好页「显示已完成」关闭）时
/// 把已完成项从列表里隐藏（统计里仍然计入）。
pub fn visible(tasks: &[Task], filter: usize, show_done: bool) -> Vec<Task> {
    tasks
        .iter()
        .filter(|t| {
            let by_filter = match filter {
                1 => !t.done,
                2 => t.done,
                _ => true,
            };
            by_filter && (show_done || !t.done)
        })
        .cloned()
        .collect()
}

/// 「新建任务」Sheet 的优先级滑块（0.0..=1.0）→ 低 / 中 / 高。
pub fn priority_of(slider: f32) -> u8 {
    if slider < 0.33 { 0 } else if slider < 0.67 { 1 } else { 2 }
}

/// 应用级启动参数（宿主 `glass_view::host` 只消费 `--shot / --dark / --size / --click / --type /
/// --key / --wheel / --drag / --dblclick`，其余参数原样留在 `AppCx::args()` 里由应用自己解析）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Startup {
    pub page: Page,
    pub sheet: bool,
    pub details: bool,
    pub confirm: bool,
}

/// 解析启动页：`--blank` 等价于 `--page blank` 且优先级最高；`--page 0|1|blank`（也接受 `prefs`）。
pub fn parse_page(args: &[String]) -> Page {
    if args.iter().any(|a| a == "--blank") {
        return Page::Blank;
    }
    match args.iter().position(|a| a == "--page").and_then(|i| args.get(i + 1)).map(String::as_str) {
        Some("1") | Some("prefs") => Page::Prefs,
        Some("blank") => Page::Blank,
        _ => Page::Tasks,
    }
}

/// 解析全部应用级启动参数（`--page` / `--blank` / `--sheet` / `--details` / `--confirm`）。
pub fn parse_startup(args: &[String]) -> Startup {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    Startup { page: parse_page(args), sheet: has("--sheet"), details: has("--details"), confirm: has("--confirm") }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }
    fn ids(tasks: &[Task]) -> Vec<u32> {
        tasks.iter().map(|t| t.id).collect()
    }

    #[test]
    fn seed_tasks_have_expected_counts() {
        let t = seed_tasks();
        assert_eq!(stats(&t), Stats { total: 3, open: 2, done: 1 });
        assert!(t.iter().all(|x| !x.title.trim().is_empty() && x.priority <= 2));
        assert_eq!(next_id(&t), 4);
        assert_eq!(next_id(&[]), 1);
    }

    #[test]
    fn add_task_rejects_blank_and_appends_trimmed() {
        let mut t = seed_tasks();
        assert!(!add_task(&mut t, "", 1));
        assert!(!add_task(&mut t, "   \t ", 2));
        assert_eq!(t.len(), 3);

        assert!(add_task(&mut t, "  写发布说明  ", 9)); // 标题 trim、priority 夹到 2
        assert_eq!(t.last().unwrap(), &Task { id: 4, title: "写发布说明".into(), done: false, priority: 2 });
        assert_eq!(stats(&t), Stats { total: 4, open: 3, done: 1 });
    }

    #[test]
    fn toggle_done_updates_stats_filter_and_show_done() {
        let mut t = seed_tasks();
        assert_eq!(ids(&visible(&t, 0, true)), vec![1, 2, 3]);
        assert_eq!(ids(&visible(&t, 1, true)), vec![1, 3]);
        assert_eq!(ids(&visible(&t, 2, true)), vec![2]);
        // 偏好里关掉「显示已完成」→ 已完成项从列表隐藏（统计不变）
        assert_eq!(ids(&visible(&t, 0, false)), vec![1, 3]);
        assert!(visible(&t, 2, false).is_empty());

        assert!(set_done(&mut t, 1, true));
        assert_eq!(stats(&t), Stats { total: 3, open: 1, done: 2 });
        assert_eq!(ids(&visible(&t, 1, true)), vec![3]);
        assert_eq!(ids(&visible(&t, 2, true)), vec![1, 2]);

        assert!(set_done(&mut t, 2, false));
        assert_eq!(stats(&t).open, 2);
        assert!(!set_done(&mut t, 999, true));
    }

    #[test]
    fn clear_done_and_remove_task() {
        let mut t = seed_tasks();
        assert_eq!(clear_done(&mut t), 1);
        assert_eq!(stats(&t), Stats { total: 2, open: 2, done: 0 });
        assert_eq!(clear_done(&mut t), 0);

        remove_task(&mut t, 1);
        assert_eq!(ids(&t), vec![3]);
        remove_task(&mut t, 999); // 不存在的 id 不影响列表
        assert_eq!(ids(&t), vec![3]);
        assert_eq!([priority_of(0.0), priority_of(0.5), priority_of(0.99)], [0, 1, 2]);
    }

    #[test]
    fn cli_parses_page_blank_and_dialog_flags() {
        let start = parse_startup(&args(&["glass-starter.exe"]));
        assert_eq!(start, Startup { page: Page::Tasks, sheet: false, details: false, confirm: false });

        // 宿主自己的参数（--shot / --dark / --size / --click …）混在一起也能解析
        let start = parse_startup(&args(&["app", "--page", "1", "--dark", "--click", "10,20"]));
        assert_eq!(start.page, Page::Prefs);
        assert_eq!(parse_startup(&args(&["app", "--page", "0"])).page, Page::Tasks);
        assert_eq!(parse_startup(&args(&["app", "--page", "blank"])).page, Page::Blank);
        assert_eq!(parse_page(&args(&["app", "--blank"])), Page::Blank);
        assert_eq!(parse_startup(&args(&["app", "--page", "1", "--blank"])).page, Page::Blank); // --blank 优先
        assert_eq!(parse_startup(&args(&["app", "--page", "nope"])).page, Page::Tasks); // 未知值回退

        let start = parse_startup(&args(&["app", "--page", "0", "--sheet", "--details", "--confirm"]));
        assert_eq!(start.page, Page::Tasks);
        assert!(start.sheet && start.details && start.confirm);
    }
}
