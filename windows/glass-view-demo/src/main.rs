//! Declarative demo app: standard window shell (docked high-concentration glass sidebar +
//! macOS 27 chrome) with the task demo in the detail column.
//!
//! Everything below is pure `state -> Element` description. There is no manual `Rect`,
//! no `layout()`, no `hit_test`, no `pointer_down`, no `begin_d2d` / `present`.
//!
//! Structure:
//! - `window_shell(SidebarSpec, detail)`: docked full-height sidebar (traffic lights +
//!   sidebar toggle capsule + navigation rows; footer copy is opt-in via `.footer(..)`)
//!   on the left, detail on the right.
//! - Detail: a 52dp titlebar row + a control card (search / toggle / slider / segmented /
//!   quick-add / keyed task list in a `scroll_view`) and the overview cards.

use glass_view::host::{launch, AppOptions};
use glass_view::prelude::*;

const ACCENT: ColorF = ColorF::from_hex(0x4C8DFF);
const MUTED: ColorF = ColorF::rgba(0.55, 0.58, 0.65, 0.95);

#[derive(Clone)]
struct Task {
    id: u32,
    title: String,
    done: State<bool>,
}

struct DemoApp {
    tasks: State<Vec<Task>>,
    draft: State<String>,
    query: State<String>,
    filter: State<usize>,
    only_open: State<bool>,
    priority: State<f32>,
    hover_hint: State<bool>,
    next_id: State<u32>,
}

fn seed(done_ids: &[u32]) -> Vec<Task> {
    let titles = [
        "设计声明式 Element API",
        "实现纯 Rust 自动布局引擎",
        "接通命中、事件与焦点路由",
        "验证弹簧动画与 keyed diff",
    ];
    titles
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let id = i as u32 + 1;
            Task {
                id,
                title: (*title).to_string(),
                done: State::new(done_ids.contains(&id)),
            }
        })
        .collect()
}

impl App for DemoApp {
    fn new(cx: &mut AppCx) -> Self {
        let preset = cx.arg_value("--preset").unwrap_or("").to_string();
        let active = preset == "active";
        Self {
            tasks: cx.use_state(|| seed(if active { &[2] } else { &[] })),
            draft: cx.use_state(|| {
                if active {
                    "整理发布说明".to_string()
                } else {
                    String::new()
                }
            }),
            query: cx.use_state(String::new),
            filter: cx.use_state(|| if active { 1 } else { 0 }),
            only_open: cx.use_state(|| active),
            priority: cx.use_state(|| if active { 0.78 } else { 0.5 }),
            hover_hint: cx.use_state(|| preset == "hover"),
            next_id: cx.use_state(|| 5),
        }
    }

    fn body(&mut self, cx: &mut Cx) -> Element {
        let tasks = self.tasks.get();
        let query = self.query.get().to_lowercase();
        let filter = self.filter.get();
        let only_open = self.only_open.get();
        let draft_text = self.draft.get();
        let hovered = self.hover_hint.get();

        let total = tasks.len();
        let done_count = tasks.iter().filter(|t| t.done.get()).count();
        let open_count = total.saturating_sub(done_count);
        let pct = if total == 0 {
            0.0
        } else {
            done_count as f32 / total as f32 * 100.0
        };

        let visible: Vec<Task> = tasks
            .iter()
            .filter(|t| {
                let done = t.done.get();
                let matches_query = query.is_empty() || t.title.to_lowercase().contains(&query);
                let matches_segment = match filter {
                    1 => !done,
                    2 => done,
                    _ => true,
                };
                let matches_toggle = !only_open || !done;
                matches_query && matches_segment && matches_toggle
            })
            .cloned()
            .collect();

        // ---- callbacks capture cloned State handles (no runtime borrows) ----
        let add_task = {
            let tasks = self.tasks.clone();
            let draft = self.draft.clone();
            let priority = self.priority.clone();
            let next_id = self.next_id.clone();
            move || {
                let raw = draft.peek().trim().to_string();
                let id = next_id.peek();
                let title = if raw.is_empty() {
                    format!("新任务 {id}")
                } else {
                    raw
                };
                let p = priority.peek();
                next_id.set(id + 1);
                draft.set(String::new());
                tasks.update(|list| {
                    let task = Task {
                        id,
                        title,
                        done: State::new(false),
                    };
                    if p > 0.66 {
                        list.insert(0, task);
                    } else if p < 0.33 {
                        list.push(task);
                    } else {
                        let mid = list.len() / 2;
                        list.insert(mid, task);
                    }
                });
            }
        };
        let finish_all = {
            let tasks = self.tasks.clone();
            move || {
                tasks.update(|list| {
                    for t in list.iter() {
                        t.done.set(true);
                    }
                });
            }
        };
        let clear_done = {
            let tasks = self.tasks.clone();
            move || tasks.update(|list| list.retain(|t| !t.done.peek()))
        };
        let toggle_open = {
            let only = self.only_open.clone();
            move || only.update(|v| *v = !*v)
        };

        // ---- sidebar navigation rows (each selects a filter; pill springs to the active row)
        let nav = |target: usize| {
            let filter = self.filter.clone();
            let only_open = self.only_open.clone();
            move || {
                filter.set(target);
                only_open.set(false);
            }
        };
        let active_nav = if only_open {
            1
        } else {
            match filter {
                2 => 2,
                1 => 1,
                _ => 0,
            }
        };
        let sidebar = SidebarSpec::new("任务")
            .section_title("导航")
            .item(SidebarItem::new(Icon::Grid, "全部任务").badge(total).on_select(nav(0)))
            .item(SidebarItem::new(Icon::Sliders, "进行中").badge(open_count).on_select(nav(1)))
            .item(SidebarItem::new(Icon::Check, "已完成").badge(done_count).on_select(nav(2)))
            .active(active_nav);
        // No `.footer(..)` on purpose: the footer is opt-in. Declare
        // `.footer("title", "subtitle")` / `.footer_title("title")` only when the sidebar needs
        // pinned bottom copy; the default reserves no height and paints nothing.

        // ---- task rows (keyed list) ----
        let rows: Vec<Element> = visible
            .iter()
            .map(|task| {
                let id = task.id;
                let done = task.done.get();
                let title_color = if done { Some(MUTED) } else { None };
                let mut title = text(task.title.clone())
                    .font_size(16.0)
                    .flex(1.0)
                    .truncate(true);
                if let Some(c) = title_color {
                    title = title.fg(c);
                }
                let tasks_ref = self.tasks.clone();
                hstack(vec![
                    toggle(task.done.clone()).key(format!("done-{id}")),
                    title,
                    icon_button(Icon::Close)
                        .icon_size(16.0)
                        .radius(13.0)
                        .key(format!("remove-{id}"))
                        .on_click(move || {
                            tasks_ref.update(|list| list.retain(|t| t.id != id));
                        }),
                ])
                .key(format!("row-{id}"))
                .height(34.0)
                .spacing(8.0)
                .align(Align::Center)
            })
            .collect();

        let list: Element = if_else(
            visible.is_empty(),
            || {
                vstack(vec![
                    icon(Icon::Search).icon_size(24.0).fg(MUTED),
                    text("没有匹配的任务").font_size(15.0).fg(MUTED),
                ])
                .padding(12.0)
                .spacing(6.0)
                .align(Align::Center)
            },
            || vstack(rows).spacing(5.0),
        );

        // ---- detail: titlebar row (52dp, same centerline as the sidebar chrome) ----
        // Collapsed sidebar: the traffic lights + toggle capsule move to the window's top-left
        // corner (x ≤ 124dp), so the title shifts right to clear them (`Cx::sidebar_collapsed`
        // re-runs `body` on every toggle).
        let chrome_inset = if cx.sidebar_collapsed() { 124.0 } else { 0.0 };
        let titlebar = hstack(vec![
            rectangle().width(6.0 + chrome_inset).height(1.0), // 16dp inset (shapes are not interactive)
            text("任务").font_size(22.0).font_weight(FontWeight::SemiBold),
            text("· state → Element → 自动布局 / 命中 / 动画 / 渲染")
                .font_size(14.0)
                .fg(MUTED),
            spacer(),
            text(format!("{done_count}/{total} 完成")).font_size(14.0).fg(MUTED),
        ])
        .height(52.0)
        .padding(10.0)
        .align(Align::Center)
        .spacing(8.0);

        // ---- detail left column: the task controls (a floating card inside the detail) ----
        let controls = card(
            vstack(vec![
                search_field(self.query.clone())
                    .placeholder("搜索任务…")
                    .key("search"),
                hstack(vec![
                    text("仅显示未完成").font_size(15.0),
                    spacer(),
                    toggle(self.only_open.clone()).key("only_open"),
                ])
                .align(Align::Center),
                slider(self.priority.clone())
                    .label("新任务优先级")
                    .key("priority"),
                segmented(&["全部", "进行中", "已完成"], self.filter.clone()).key("filter"),
                text("新任务").font_size(14.0).fg(MUTED),
                hstack(vec![
                    text_field(self.draft.clone())
                        .placeholder("输入标题，点击 + 添加…")
                        .key("draft")
                        .flex(1.0),
                    icon_button(Icon::Plus)
                        .prominent(true)
                        .key("add")
                        .on_click(add_task.clone()),
                ])
                .align(Align::Center)
                .spacing(8.0),
                text(format!("任务列表 · {} 项", visible.len()))
                    .font_size(14.0)
                    .fg(MUTED),
                // The task list lives in a scroll view: it fills the remaining column height,
                // clips rows to the viewport and shows an overlay thumb once they overflow.
                scroll_view(list.key("task-list"))
                    .key("task-list-scroll")
                    .flex(1.0),
                hstack(vec![
                    button("全部完成")
                        .style(GlassButtonStyle::Prominent)
                        .key("finish-all")
                        .flex(1.0)
                        .on_click(finish_all),
                    button("清除已完成")
                        .style(GlassButtonStyle::Bordered)
                        .key("clear-done")
                        .flex(1.0)
                        .on_click(clear_done),
                ])
                .spacing(8.0),
            ])
            .spacing(11.0),
        )
        .key("controls")
        .padding(16.0)
        .width(340.0);

        // ---- detail right column: overview cards ----
        let stat = |label: &str, value: usize, color: ColorF| {
            vstack(vec![
                text(value.to_string())
                    .font_size(32.0)
                    .font_weight(FontWeight::Bold)
                    .fg(color),
                text(label).font_size(14.0).fg(MUTED),
            ])
            .spacing(2.0)
        };

        let overview = card(
            vstack(vec![
                hstack(vec![
                    text("今日概览")
                        .font_size(20.0)
                        .font_weight(FontWeight::SemiBold),
                    spacer(),
                    text(format!("完成率 {pct:.0}%")).font_size(15.0).fg(MUTED),
                ])
                .align(Align::Center),
                hstack(vec![
                    stat("全部", total, ACCENT),
                    stat("待办", open_count, ColorF::from_hex(0xF59E0B)),
                    stat("已完成", done_count, ColorF::from_hex(0x22C55E)),
                ])
                .spacing(36.0),
            ])
            .spacing(10.0),
        )
        .key("overview")
        .padding(18.0);

        let hint_card = card(
            vstack(vec![
                hstack(vec![
                    icon(Icon::Sparkle).icon_size(22.0).fg(ACCENT),
                    text("悬停这块卡片")
                        .font_size(17.0)
                        .font_weight(FontWeight::Medium),
                    spacer(),
                    text(if hovered { "弹簧激活" } else { "静止" })
                        .font_size(14.0)
                        .fg(if hovered { ACCENT } else { MUTED }),
                ])
                .align(Align::Center)
                .spacing(8.0),
                text(if hovered {
                    "opacity → 1.0 · scale → 1.015，由 SpringSpec::snappy(0.30) 驱动"
                } else {
                    "把鼠标移上来：opacity / scale 由 .animation(SpringSpec) 弹簧驱动"
                })
                .font_size(15.0)
                .fg(MUTED)
                .wrap(true),
            ])
            .spacing(8.0),
        )
        .key("hint")
        .padding(16.0)
        .on_hover({
            let hover = self.hover_hint.clone();
            move |on| hover.set(on)
        })
        .opacity(if hovered { 1.0 } else { 0.80 })
        .scale(if hovered { 1.016 } else { 1.0 })
        .animation(SpringSpec::snappy(0.30));

        let tips = card(
            vstack(vec![
                hstack(vec![
                    text("输入与条件视图")
                        .font_size(20.0)
                        .font_weight(FontWeight::SemiBold),
                    spacer(),
                    icon_button(Icon::Star)
                        .prominent(self.only_open.get())
                        .key("star")
                        .on_click(toggle_open),
                    icon_button(Icon::Trash).key("trash").on_click({
                        let tasks = self.tasks.clone();
                        move || tasks.update(|list| list.retain(|t| !t.done.peek()))
                    }),
                ])
                .align(Align::Center)
                .spacing(8.0),
                if_else(
                    draft_text.is_empty(),
                    || {
                        text("在左侧「新任务」输入框打字（支持 IME 与粘贴），这里会实时出现草稿")
                            .font_size(15.0)
                            .fg(MUTED)
                            .wrap(true)
                    },
                    || {
                        hstack(vec![
                            text("草稿：").font_size(15.0).fg(MUTED),
                            text(draft_text.clone())
                                .font_size(15.0)
                                .font_weight(FontWeight::Medium)
                                .fg(ACCENT)
                                .flex(1.0)
                                .truncate(true),
                        ])
                        .align(Align::Center)
                    },
                ),
                text("Tab / Shift+Tab 切换焦点 · 点击文本或搜索框自动聚焦 · 全部控件由运行时命中")
                    .font_size(14.0)
                    .fg(MUTED)
                    .wrap(true),
            ])
            .spacing(8.0),
        )
        .key("tips")
        .padding(16.0);

        let right = vstack(vec![overview, hint_card, tips, spacer()])
            .spacing(14.0)
            .flex(1.0);

        let columns = hstack(vec![controls, right])
            .padding(14.0)
            .spacing(16.0)
            .align(Align::Stretch)
            .flex(1.0);

        let detail = vstack(vec![titlebar, columns]).spacing(0.0).flex(1.0);

        window_shell(sidebar, detail)
    }
}

fn main() {
    launch::<DemoApp>(AppOptions {
        title: "GlassUI · Declarative".into(),
        width: 1080.0,
        height: 700.0,
        min_width: 820.0,
        min_height: 560.0,
        dark: false,
        ..Default::default()
    });
}
