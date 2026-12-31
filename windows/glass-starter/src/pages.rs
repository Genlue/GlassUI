//! 页面构造函数：`fn(&StarterApp, &mut Cx) -> Element` —— 官方 `glass-view` 声明式 starter 的全部视图。
//!
//! 页面只**读**状态并返回 Element 树；所有写操作都在回调里（双向绑定或 `.on_click_cx`），
//! 运行时负责 diff、自动布局、命中测试、焦点、动画与渲染。注释标出每个构造 / 修饰符在做什么。

use glass_view::prelude::*;

use crate::app::StarterApp;
use crate::model::{self, Page};

const ACCENT: ColorF = ColorF::from_hex(0x4C8DFF);
const MUTED_LIGHT: ColorF = ColorF::rgba(0.40, 0.43, 0.50, 0.95);
const MUTED_DARK: ColorF = ColorF::rgba(0.72, 0.75, 0.82, 0.86);
const HIGH: ColorF = ColorF::from_hex(0xF97316);

/// 次要文字色（跟随明暗）。
fn muted_color(dark: bool) -> ColorF {
    if dark { MUTED_DARK } else { MUTED_LIGHT }
}

/// 任务行 / 折叠标题的浅色底（跟随明暗）。
fn surface_color(dark: bool) -> ColorF {
    if dark { ColorF::rgba(1.0, 1.0, 1.0, 0.07) } else { ColorF::rgba(1.0, 1.0, 1.0, 0.60) }
}

/// 优先级徽标颜色：低灰 / 中 accent / 高橙。
fn priority_color(priority: u8) -> ColorF {
    match priority {
        0 => ColorF::from_hex(0x8A8F98),
        1 => ACCENT,
        _ => HIGH,
    }
}

// =====================================================================================
// 任务清单页（`--page 0`，默认）
// =====================================================================================

pub fn tasks_page(app: &StarterApp, cx: &mut Cx) -> Element {
    let dark = cx.dark();
    let muted = muted_color(dark);
    let surface = surface_color(dark);

    // ---- 读状态：`get()` 读取即订阅；任一 State 变化 → 运行时重跑 App::body ----
    let tasks = app.tasks.get();
    let stats = model::stats(&tasks);
    let filter = app.filter.get();
    let show_done = app.show_done.get();
    let compact = app.compact.get();
    let radius = app.radius.get();
    let details_open = app.details_open.get();
    let goal = app.goal.get();

    let visible = model::visible(&tasks, filter, show_done);
    // 紧凑模式：行高 / 内边距 / 行距都变小（内容高固定 24，不会挤到 toggle 与图标按钮）
    let (row_h, row_pad, row_gap) = if compact { (36.0, 6.0, 4.0) } else { (46.0, 11.0, 8.0) };

    // 快速添加：输入框 Enter（on_submit_cx）与 + 按钮（on_click_cx）共用。
    // ActionCx 是命令句柄：回调返回后立即执行 request_focus（焦点还给输入框）与 toast。
    let add_from_draft = {
        let tasks = app.tasks.clone();
        let draft = app.draft.clone();
        move |cx: &mut ActionCx| {
            let title = draft.peek().trim().to_string();
            if title.is_empty() {
                cx.toast("请先输入任务标题"); // 空标题：不添加，给一次 toast 反馈
                return;
            }
            let mut list = tasks.peek();
            if model::add_task(&mut list, &title, 1) {
                tasks.set(list);
                draft.set(String::new());
                cx.request_focus("quick-add");
                cx.toast(format!("已添加「{title}」"));
            }
        }
    };

    // ---- 顶部：标题 + 计数 + 两个动作按钮（按钮只是写 State，浮层挂在根节点上）----
    let header = hstack(vec![
        vstack(vec![
            text("任务清单").font_size(22.0).font_weight(FontWeight::Bold),
            text(format!("共 {} 项 · {} 进行中 · {} 已完成", stats.total, stats.open, stats.done))
                .font_size(11.5).fg(muted),
        ]).spacing(2.0).align(Align::Start),
        spacer(),
        button("新建任务").icon(Icon::Plus).leading(true).style(GlassButtonStyle::Prominent)
            .key("new-task-btn")
            .on_click({ let open = app.sheet_open.clone(); move || open.set(true) }),
        button("清除已完成").icon(Icon::Trash).leading(true).style(GlassButtonStyle::Bordered)
            .key("clear-done-btn")
            .enabled(stats.done > 0) // 没有已完成任务时禁用（变灰、不可点）
            .on_click({ let open = app.confirm_open.clone(); move || open.set(true) }),
    ]).align(Align::Center).spacing(8.0);

    // ---- 过滤：segmented 双向绑定 `app.filter`（0 全部 / 1 进行中 / 2 已完成）----
    let filter_row = hstack(vec![
        segmented(&["全部", "进行中", "已完成"], app.filter.clone()).key("filter").width(228.0),
        text(format!("当前显示 {} 项", visible.len())).font_size(11.5).fg(muted),
        spacer(),
        text("Tab 切换焦点 · Ctrl+N 新建任务").font_size(11.0).fg(muted),
    ]).align(Align::Center).spacing(10.0);

    // ---- 快速添加：text_field（flex(1) 占满剩余宽）+ icon_button（prominent 蓝底）----
    let quick_add = hstack(vec![
        text_field(app.draft.clone()).key("quick-add")
            .placeholder("快速添加任务，按 Enter 或点右侧 + …")
            .flex(1.0)
            .on_submit_cx(add_from_draft.clone()),
        icon_button(Icon::Plus).prominent(true).key("quick-add-btn").on_click_cx(add_from_draft),
    ]).spacing(8.0).align(Align::Center);

    // ---- 高级选项（Disclosure）：整行 hstack 挂 on_click（行内文字/图标没有回调 → 命中整行）----
    let details_header = hstack(vec![
        icon(if details_open { Icon::ChevronDown } else { Icon::ChevronRight }).icon_size(12.0).fg(muted),
        text("高级选项").font_size(12.0).font_weight(FontWeight::Medium),
        text("每周目标 · 重置示例数据").font_size(11.0).fg(muted),
        spacer(),
    ]).padding(8.0).spacing(6.0).align(Align::Center)
        .background(surface, 9.0)
        .on_click({ let open = app.details_open.clone(); move || open.update(|v| *v = !*v) });

    // 展开内容用 optional(cond.then(|| ..)) 条件挂载（`--details` 启动时即展开）
    let goal_n = goal.round() as i32;
    let advanced = optional(details_open.then(|| {
        let pct = if goal > 0.5 { (stats.done as f32 / goal * 100.0).min(100.0) } else { 0.0 };
        card(vstack(vec![
            hstack(vec![
                text("每周目标").font_size(12.0).font_weight(FontWeight::Medium),
                spacer(),
                text(format!("{goal_n} 项")).font_size(12.0).font_weight(FontWeight::Medium).fg(ACCENT),
            ]).align(Align::Center),
            // slider_range：双向绑定 app.goal（0..=20），拖动直接写 State → body 重跑
            slider_range(app.goal.clone(), 0.0, 20.0).key("goal"),
            hstack(vec![
                text(format!("已完成 {} / {goal_n} 项 · 达成 {pct:.0}%", stats.done)).font_size(11.5).fg(muted),
                spacer(),
                button("重置示例数据").style(GlassButtonStyle::Bordered).key("reset-btn")
                    .on_click_cx({
                        let tasks = app.tasks.clone();
                        let draft = app.draft.clone();
                        move |cx: &mut ActionCx| {
                            tasks.set(model::seed_tasks());
                            draft.set(String::new());
                            cx.toast("已重置为示例任务");
                        }
                    }),
            ]).align(Align::Center).spacing(10.0),
        ]).spacing(8.0)).key("advanced-card").padding(12.0).radius(radius)
    }));

    // ---- 任务列表：for_each 自动给每行加 key（id），增删 / 排序后行内控件状态跟着 key 走 ----
    let rows = for_each(&visible, |t| t.id.to_string(), |task| {
        let id = task.id;
        // toggle 的双向绑定：get 读 tasks 里的完成态；set 写回 tasks → 通知 → body 重跑
        let done_binding = Binding::new(
            { let tasks = app.tasks.clone(); move || tasks.get().iter().any(|t| t.id == id && t.done) },
            { let tasks = app.tasks.clone(); move |v| tasks.update(|list| { model::set_done(list, id, v); }) },
        );
        let mut title = text(task.title.clone()).font_size(if compact { 12.5 } else { 13.0 }).flex(1.0).truncate(true);
        if task.done { title = title.fg(muted); } // 完成项变灰
        hstack(vec![
            toggle(done_binding).key(format!("done-{id}")),
            title,
            badge(model::PRIORITY_LABELS[task.priority.min(2) as usize]).tint(priority_color(task.priority)),
            icon_button(Icon::Close).icon_size(11.0).radius(13.0).key(format!("remove-{id}"))
                .on_click({ let tasks = app.tasks.clone(); move || tasks.update(|list| model::remove_task(list, id)) }),
        ]).height(row_h).padding(row_pad).spacing(8.0).align(Align::Center)
            .background(surface, radius) // 行底色 + 圆角（圆角半径来自偏好页滑块）
    });

    // 空状态：if_else 条件视图（Group 透明展开，不引入额外布局节点）
    let empty_msg = if !show_done && stats.done > 0 && filter != 1 {
        "已完成的任务已隐藏 —— 在「偏好」里打开「显示已完成」".to_string()
    } else {
        match filter {
            1 => "没有进行中的任务".to_string(),
            2 => "还没有已完成的任务".to_string(),
            _ => "还没有任务，在上方输入框写一条吧".to_string(),
        }
    };
    let list = if_else(
        visible.is_empty(),
        || vstack(vec![icon(Icon::Search).icon_size(20.0).fg(muted), text(empty_msg).font_size(12.5).fg(muted)])
            .padding(18.0).spacing(6.0).align(Align::Center),
        || vstack(vec![rows]).spacing(row_gap),
    );
    // 列表放进 scroll_view：占满剩余高度，超出视口自动裁剪 + 右侧 overlay thumb（滚轮 / 拖 thumb）
    let list_scroll = scroll_view(list.key("task-list")).key("task-list-scroll").flex(1.0);
    let list_hint = text("列表在 scroll_view 里：条目超过可视高度时右侧出现可拖动的滚动条 thumb（滚轮也能滚）")
        .font_size(11.0).fg(muted);

    let main = vstack(vec![header, filter_row, quick_add, details_header, advanced, list_scroll, list_hint])
        .spacing(12.0).flex(1.0);

    hstack(vec![sidebar(app, dark, stats.open), main])
        .padding(18.0).spacing(18.0).align(Align::Stretch)
}

// =====================================================================================
// 偏好页（`--page 1`）：双向绑定 + ActionCx + cx.set_dark
// =====================================================================================

pub fn prefs_page(app: &StarterApp, cx: &mut Cx) -> Element {
    let dark = cx.dark();
    let muted = muted_color(dark);
    let radius = app.radius.get();
    let open_count = model::stats(&app.tasks.get()).open;

    // 行首「标题 + 说明」两行小标签 / 卡片小标题
    let label = |title: &str, hint: &str| -> Element {
        vstack(vec![
            text(title).font_size(13.0).font_weight(FontWeight::Medium),
            text(hint).font_size(11.0).fg(muted),
        ]).spacing(1.0).align(Align::Start)
    };
    let section = |title: &str| -> Element {
        text(title).font_size(11.5).font_weight(FontWeight::SemiBold).fg(muted)
    };

    let header = vstack(vec![
        text("偏好").font_size(22.0).font_weight(FontWeight::Bold),
        text("每个控件都直接绑定一个 State：改动即时写回并重跑 App::body（双向绑定 / ActionCx / cx.set_dark）")
            .font_size(11.5).fg(muted),
    ]).spacing(2.0).align(Align::Start);

    // 卡片 1：外观
    let appearance = card(vstack(vec![
        section("外观"),
        // text_field 直接绑定 app.app_title：侧栏顶部标题实时跟着变
        hstack(vec![
            label("应用标题", "直接改侧栏顶部标题，即时生效"),
            spacer(),
            text_field(app.app_title.clone()).key("app-title").placeholder("应用标题").width(260.0),
        ]).align(Align::Center).spacing(12.0),
        divider(),
        // segmented 写 app.theme：App::body 读到 theme 后调 cx.set_dark（浅色 / 深色 / 跟随系统）
        hstack(vec![
            label("主题", "浅色 / 深色 / 跟随系统（以启动时的系统外观为准）"),
            spacer(),
            segmented(&["浅色", "深色", "跟随系统"], app.theme.clone()).key("theme").width(240.0),
        ]).align(Align::Center).spacing(12.0),
        divider(),
        // slider 绑定 app.radius：卡片与任务行的圆角实时变化
        vstack(vec![
            hstack(vec![
                label("圆角", "卡片与任务行的圆角半径"),
                spacer(),
                text(format!("{radius:.0} dp")).font_size(12.0).font_weight(FontWeight::Medium).fg(ACCENT),
            ]).align(Align::Center),
            slider_range(app.radius.clone(), 0.0, 20.0).key("radius"),
        ]).spacing(8.0),
    ]).spacing(12.0)).key("appearance-card").padding(16.0).radius(radius);

    // 卡片 2：任务列表（两个 toggle 都真实影响任务清单页的渲染）
    let list = card(vstack(vec![
        section("任务列表"),
        hstack(vec![
            label("显示已完成", "关闭后在任务清单里隐藏已完成项（顶部统计仍计入）"),
            spacer(),
            toggle(app.show_done.clone()).key("show-done"),
        ]).align(Align::Center).spacing(12.0),
        divider(),
        hstack(vec![
            label("紧凑模式", "更小的任务行高、内边距与行距"),
            spacer(),
            toggle(app.compact.clone()).key("compact"),
        ]).align(Align::Center).spacing(12.0),
    ]).spacing(12.0)).key("list-card").padding(16.0).radius(radius);

    // 卡片 3：这个模板本身
    let about = card(vstack(vec![
        section("关于这个模板"),
        text("· 状态全部是 State<T>：App::new 里 cx.use_state 创建一次，之后永久复用。")
            .font_size(12.0).fg(muted).wrap(true),
        text("· App::body 只做「状态 → Element」：不写 Rect、命中测试、begin_d2d 或 present。")
            .font_size(12.0).fg(muted).wrap(true),
    ]).spacing(6.0)).key("about-card").padding(16.0).radius(radius);

    let main = vstack(vec![header, appearance, list, about, spacer()]).spacing(14.0).flex(1.0);
    hstack(vec![sidebar(app, dark, open_count), main])
        .padding(18.0).spacing(18.0).align(Align::Stretch)
}

// =====================================================================================
// 空白模板页（`--blank` / `--page blank`）：从这里开始写你的应用
// =====================================================================================

/// 整窗一块画布 + 居中一个浮动玻璃面板 —— 做画布类应用（地图 / 看板 / 画板）时的最小起点。
///
/// 画布用 `rectangle()`（纯色块：无模糊、无阴影、固有尺寸 0×0，`.fill()` 填满 ZStack 内容盒）；
/// `.frame(w, h).radius(h / 2)` 就是圆形。它们没有回调 → 不参与命中，顶部 44dp 仍可拖动窗口。
pub fn blank_page(cx: &mut Cx) -> Element {
    let dark = cx.dark();
    let muted = muted_color(dark);

    let canvas = rectangle().fill()
        .fg(if dark { ColorF::from_hex(0x10141D) } else { ColorF::from_hex(0xE8EEF7) });
    let blob_a = rectangle().frame(460.0, 460.0).radius(230.0)
        .fg(ACCENT.with_alpha(if dark { 0.14 } else { 0.10 }))
        .offset(-200.0, -170.0);
    let blob_b = rectangle().frame(320.0, 320.0).radius(160.0)
        .fg(ColorF::from_hex(0x7C5CFF).with_alpha(if dark { 0.12 } else { 0.10 }))
        .offset(230.0, 170.0);

    // 居中的浮动面板 —— 一行一行往里加你的控件
    let floating = panel(vstack(vec![
        icon(Icon::Sparkle).icon_size(26.0).fg(ACCENT),
        text("从这里开始写你的应用").font_size(20.0).font_weight(FontWeight::Bold),
        text("整窗只有一块画布和一个浮动玻璃面板：在 App::body 里增删 Element、改 State，运行时负责布局、命中与动画。")
            .font_size(12.5).fg(muted).wrap(true).text_align(TextAlign::Center),
        // on_click_cx：回调拿到 ActionCx，可直接 cx.toast（运行时计时、底部居中、非模态）
        hstack(vec![
            button("点我试试").style(GlassButtonStyle::Prominent).key("blank-toast")
                .on_click_cx(|cx: &mut ActionCx| cx.toast("Hello, GlassUI!")),
            icon_button(Icon::Star).key("blank-star")
                .on_click_cx(|cx: &mut ActionCx| cx.toast("Canvas + Panel + ActionCx")),
        ]).spacing(8.0).align(Align::Center),
    ]).spacing(12.0).align(Align::Center))
    .key("blank-panel").radius(22.0).padding(28.0).width(460.0);

    zstack(vec![canvas, blob_a, blob_b, floating]).align(Align::Center)
}

// =====================================================================================
// 侧栏 + 挂在根节点上的浮层
// =====================================================================================

/// 左侧玻璃侧栏：应用标题 + 三个导航项（选中态 + 未完成计数 badge）+ 底部一行小字。
fn sidebar(app: &StarterApp, dark: bool, open_count: usize) -> Element {
    let muted = muted_color(dark);
    let current = app.page.get();
    let raw_title = app.app_title.get();
    let title = if raw_title.trim().is_empty() { "GlassUI Starter".to_string() } else { raw_title.trim().to_string() };

    panel(vstack(vec![
        hstack(vec![
            icon(Icon::Layers).icon_size(20.0).fg(ACCENT),
            text(title).font_size(18.0).font_weight(FontWeight::Bold).flex(1.0).truncate(true),
        ]).align(Align::Center).spacing(8.0),
        text("声明式模板 · glass-view").font_size(11.0).fg(muted),
        divider(),
        nav_item(Icon::Check, "任务清单", current == Page::Tasks, Some(open_count), dark, {
            let page = app.page.clone(); move || page.set(Page::Tasks)
        }),
        nav_item(Icon::Gear, "偏好", current == Page::Prefs, None, dark, {
            let page = app.page.clone(); move || page.set(Page::Prefs)
        }),
        nav_item(Icon::Frame, "空白模板", current == Page::Blank, None, dark, {
            let page = app.page.clone(); move || page.set(Page::Blank)
        }),
        spacer(),
        text("声明式 · glass-view").font_size(10.5).fg(muted),
    ]).spacing(8.0))
    .key("sidebar").role(GlassSurfaceRole::Sidebar).padding(16.0).width(244.0)
}

/// 一个导航项：整行 `hstack` 挂 `on_click`（行内图标 / 文字 / badge 没有回调 → 命中落到整行）；
/// 选中态 = accent 半透明圆角底（`.background(color, radius)`）+ accent 半粗文字。
fn nav_item(glyph: Icon, label: &str, selected: bool, count: Option<usize>, dark: bool,
            on_click: impl Fn() + 'static) -> Element {
    let muted = muted_color(dark);
    let mut label_el = text(label).font_size(13.0).flex(1.0);
    if selected { label_el = label_el.fg(ACCENT).font_weight(FontWeight::SemiBold); }
    let mut children = vec![icon(glyph).icon_size(15.0).fg(if selected { ACCENT } else { muted }), label_el];
    if let Some(n) = count { children.push(badge(n.to_string())); }
    let row = hstack(children).padding(9.0).spacing(8.0).align(Align::Center).on_click(on_click);
    if selected { row.background(ACCENT.with_alpha(if dark { 0.22 } else { 0.14 }), 10.0) } else { row }
}

/// 挂在根节点上的两个浮层：`.sheet`（新建任务）与 `.alert`（清除已完成确认）。
///
/// 浮层由运行时画在顶层 overlay 层：全视口 scrim 阻断底层、Esc 关闭、Tab 限定在浮层内、
/// 关闭后焦点还原到打开前的节点（见 docs/GLASSUI_DECLARATIVE.md §3.3）。
pub fn with_dialogs(root: Element, app: &StarterApp, dark: bool) -> Element {
    let muted = muted_color(dark);
    let close_sheet = { let open = app.sheet_open.clone(); move || open.set(false) };

    // ---- 新建任务 Sheet：标题输入 + 优先级滑块 + 取消 / 添加（空标题禁用「添加」）----
    let sheet_panel = {
        let tasks = app.tasks.clone();
        let title_s = app.sheet_title.clone();
        let priority_s = app.sheet_priority.clone();
        let open_s = app.sheet_open.clone();
        let flash = app.flash.clone();
        move || {
            let can_add = !title_s.get().trim().is_empty(); // 校验：空标题 → 禁用「添加」
            let prio = model::priority_of(priority_s.get());
            let title_field_state = title_s.clone();
            let priority_field_state = priority_s.clone();
            let cancel = button("取消").key("sheet-cancel").on_click({
                let open = open_s.clone(); move || open.set(false)
            });
            let add = button("添加").style(GlassButtonStyle::Prominent).key("sheet-add")
                .enabled(can_add)
                .on_click(move || {
                    let title = title_s.peek();
                    let priority = model::priority_of(priority_s.peek());
                    let mut list = tasks.peek();
                    if model::add_task(&mut list, &title, priority) {
                        tasks.set(list);
                        title_s.set(String::new());
                        priority_s.set(0.5);
                        open_s.set(false);
                        // 普通回调没有 ActionCx：消息放进 flash，由 App::body 用 cx.toast 发出
                        flash.set(Some(format!("已添加「{}」", title.trim())));
                    }
                });
            panel(vstack(vec![
                hstack(vec![
                    icon(Icon::Plus).icon_size(17.0).fg(ACCENT),
                    text("新建任务").font_size(16.0).font_weight(FontWeight::SemiBold),
                    spacer(),
                ]).align(Align::Center).spacing(8.0),
                text("标题").font_size(11.5).fg(muted),
                text_field(title_field_state).key("sheet-title").placeholder("例如：整理发布说明").focused(true),
                hstack(vec![
                    text("优先级").font_size(12.0),
                    spacer(),
                    text(model::PRIORITY_LABELS[prio as usize]).font_size(12.0)
                        .font_weight(FontWeight::Medium).fg(ACCENT),
                ]).align(Align::Center),
                slider_range(priority_field_state, 0.0, 1.0).key("sheet-priority"),
                text("标题为空时「添加」保持禁用；Esc 关闭，Tab 只在 Sheet 内循环。")
                    .font_size(11.0).fg(muted).wrap(true),
                hstack(vec![spacer(), cancel, add]).align(Align::Center).spacing(8.0),
            ]).spacing(12.0))
            .key("new-task-sheet").role(GlassSurfaceRole::Modal).radius(18.0).padding(22.0).width(430.0)
        }
    };

    // ---- 清除已完成 Alert：Cancel 恒在最左、Destructive 红色；清完把提示放进 flash ----
    let done_now = model::stats(&app.tasks.get()).done;
    let options = AlertOptions::new("清除已完成的任务？")
        .message(format!("将移除 {done_now} 项已完成任务，此操作无法撤销。"))
        .buttons(vec![
            AlertButton::destructive("清除", {
                let tasks = app.tasks.clone();
                let flash = app.flash.clone();
                move || {
                    let mut list = tasks.peek();
                    let removed = model::clear_done(&mut list);
                    tasks.set(list);
                    flash.set(Some(format!("已清除 {removed} 项已完成任务")));
                }
            }),
            AlertButton::cancel("取消", || {}),
        ]);

    root.sheet(app.sheet_open.get(), close_sheet, sheet_panel)
        .alert(app.confirm_open.get(), options, { let open = app.confirm_open.clone(); move || open.set(false) })
}
