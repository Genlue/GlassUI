//! 组件库页（`--page components` / `1`）：索引搜索 + 左右两列 6 个分组的完整控件集。
//!
//! - 顶部 `search_field` 绑定 `comp_query`，实时过滤组件索引（keyed `for_each`）并按分组隐藏 / 显示下方分节；
//! - 左列：01 按钮 / 02 选择 / 03 输入；右列：04 进度与图表 / 05 其它 / 06 浮层与反馈；
//! - 所有数值型演示（进度、环形、仪表、柱状 / 面积 / 环形 / 趋势线）都由页面内的 State 实时驱动：
//!   `level`（slider 演示强度）× `range_mode`（segmented 每日/每周/每月）× `palette_idx`（picker 配色）。

use glass_view::prelude::*;

use super::{inset, muted, page_header, page_scroll, section_panel, surface, titlebar, tone_color, ACCENT, AMBER, GREEN, PINK, PURPLE, TEAL};
use crate::app::{DemoApp, Flash};
use crate::data::{self, Page};

pub fn components_page(app: &DemoApp, cx: &mut Cx) -> Element {
    // ---- 读状态 ----
    let dark = cx.dark();
    let muted_c = muted(dark);
    let radius = app.radius.get().clamp(4.0, 24.0);
    let compact = app.compact.get();
    let show_subtitle = app.show_subtitle.get();
    let query = app.comp_query.get();
    let entries = data::filter_entries(&query);
    let total = data::component_entries().len();
    let demos_done = app.demos_done.get();

    // ---- 52dp 标题栏：右上角「记录一次演示」写 demos_done → 概览统计卡与侧栏 badge 同步 ----
    let tb = titlebar(
        cx,
        Page::Components.title(),
        vec![
            text("实时搜索 · 分组展示 · 浮层与反馈").font_size(13.0).fg(muted_c),
            text(format!("演示 {}/{}", demos_done, data::DEMO_GOAL)).font_size(14.0).fg(muted_c),
            button("记录一次演示").icon(Icon::Check).leading(true).style(GlassButtonStyle::Bordered).key("comp-record-demo").on_click_cx({
                let d = app.demos_done.clone();
                move |cx: &mut ActionCx| {
                    let next = (d.peek() + 1).min(data::DEMO_GOAL);
                    d.set(next);
                    cx.toast_with(format!("已记录组件演示 {next}/{}，概览「组件演示」统计卡同步变化", data::DEMO_GOAL), ToastOptions::new().kind(ToastKind::Success));
                }
            }),
        ],
    );

    let header = page_header(dark, show_subtitle, "组件库", Page::Components.subtitle(), vec![badge("glass-view · 纯声明式").tint(ACCENT)]);

    // ---- 组件索引：搜索框 + 计数 + keyed for_each 列表（高 96dp 的 scroll_view） ----
    let index_rows = for_each(
        &entries,
        |e| format!("{}:{}", e.group_id, e.name),
        |e| {
            let row_h = if compact { 26.0 } else { 32.0 };
            let dot = data::group_color(e.group_id);
            hstack(vec![
                rectangle().frame(6.0, 6.0).radius(3.0).fg(dot),
                icon(e.icon).icon_size(18.0).fg(muted_c),
                text(e.name).font_size(15.0).font_weight(FontWeight::Medium),
                text(e.group).font_size(13.0).fg(muted_c),
                text(e.hint).font_size(13.0).fg(muted_c).flex(1.0).truncate(true).text_align(TextAlign::End),
            ])
            .height(row_h)
            .padding(6.0)
            .spacing(8.0)
            .align(Align::Center)
            .background(surface(dark), 8.0)
        },
    );

    let index_body = if_else(
        entries.is_empty(),
        || {
            vstack(vec![
                icon(Icon::Search).icon_size(24.0).fg(muted_c),
                text(format!("没有匹配「{}」的组件条目 —— 清空搜索即可恢复全部 {} 条", query.trim(), total)).font_size(14.0).fg(muted_c).wrap(true).text_align(TextAlign::Center),
            ])
            .spacing(4.0)
            .align(Align::Center)
            .main_align(Align::Center)
            .height(96.0)
        },
        || scroll_view(vstack(vec![index_rows]).spacing(4.0).key("comp-index-list")).key("comp-index-scroll").height(96.0),
    );

    let index_panel = card(
        vstack(vec![
            hstack(vec![
                icon(Icon::Filter).icon_size(18.0).fg(ACCENT),
                text("组件索引").font_size(17.0).font_weight(FontWeight::SemiBold),
                search_field(app.comp_query.clone()).key("comp-search").placeholder("过滤组件条目：picker / 图表 / 按钮 …").flex(1.0),
                text(format!("{} / {} 条", entries.len(), total)).font_size(13.0).fg(muted_c),
            ])
            .spacing(10.0)
            .align(Align::Center),
            index_body,
        ])
        .spacing(8.0),
    )
    .key("comp-index-panel")
    .radius(radius)
    .padding(14.0);

    // ---- 分组分节：按查询词决定每个分节是否挂载（空查询显示全部 6 个） ----
    let q = query.as_str();
    let empty_card = card(
        vstack(vec![
            icon(Icon::Search).icon_size(30.0).fg(muted_c),
            text("没有找到匹配的组件").font_size(20.0).font_weight(FontWeight::SemiBold),
            text(format!("查询「{}」没有命中任何分组条目；清空搜索即可恢复全部控件。", query.trim())).font_size(14.0).fg(muted_c).wrap(true).text_align(TextAlign::Center),
            button("清空搜索").style(GlassButtonStyle::Prominent).key("comp-clear-empty").on_click({
                let q = app.comp_query.clone();
                move || q.set(String::new())
            }),
        ])
        .spacing(8.0)
        .align(Align::Center)
        .padding(26.0),
    )
    .key("comp-empty")
    .radius(radius)
    .padding(8.0);

    let left_col = vstack(vec![
        optional(data::group_visible(q, data::G_BUTTONS).then(|| buttons_section(app, dark, radius))),
        optional(data::group_visible(q, data::G_SELECTION).then(|| selection_section(app, dark, radius))),
        optional(data::group_visible(q, data::G_INPUT).then(|| input_section(app, dark, radius))),
    ])
    .spacing(14.0)
    .flex(1.0);

    let right_col = vstack(vec![
        optional(data::group_visible(q, data::G_CHARTS).then(|| charts_section(app, dark, radius))),
        optional(data::group_visible(q, data::G_SHAPES).then(|| shapes_section(app, dark, radius))),
        optional(data::group_visible(q, data::G_OVERLAYS).then(|| overlays_section(app, dark, radius))),
    ])
    .spacing(14.0)
    .flex(1.0);

    let sections = if_else(entries.is_empty(), || empty_card, || hstack(vec![left_col, right_col]).spacing(14.0));

    let content = vstack(vec![header, index_panel, sections]).padding(18.0).spacing(12.0);

    page_scroll(tb, "components", content)
}

// =====================================================================================
// 01 按钮
// =====================================================================================

fn buttons_section(app: &DemoApp, dark: bool, radius: f32) -> Element {
    let muted_c = muted(dark);
    let n = app.counter.get();

    let kids = vec![
        text("三种 GlassButtonStyle + leading 图标").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c),
        hstack(vec![
            button("Glass 默认").icon(Icon::Star).leading(true).key("comp-btn-glass").on_click({
                let c = app.counter.clone();
                move || c.update(|v| *v += 1)
            }),
            button("Prominent").icon(Icon::Plus).leading(true).style(GlassButtonStyle::Prominent).key("comp-btn-prominent").on_click({
                let c = app.counter.clone();
                move || c.update(|v| *v += 1)
            }),
            button("Bordered").icon(Icon::Download).leading(true).style(GlassButtonStyle::Bordered).key("comp-btn-bordered").on_click({
                let c = app.counter.clone();
                move || c.update(|v| *v += 1)
            }),
        ])
        .spacing(8.0)
        .align(Align::Center),
        hstack(vec![
            button("trailing 图标").trailing_icon(Icon::ChevronDown).key("comp-btn-trailing"),
            button("禁用").key("comp-btn-disabled").enabled(false),
            button("Destructive").style(GlassButtonStyle::Destructive).key("comp-btn-destructive").on_click({
                let c = app.counter.clone();
                move || c.update(|v| *v -= 1)
            }),
            spacer(),
        ])
        .spacing(8.0)
        .align(Align::Center),
        divider(),
        hstack(vec![
            text("计数器").font_size(14.0).font_weight(FontWeight::Medium).fg(muted_c),
            text(n.to_string()).font_size(26.0).font_weight(FontWeight::Bold).fg(ACCENT).key("comp-counter-value"),
            spacer(),
            button("−1").key("comp-counter-dec").on_click({
                let c = app.counter.clone();
                move || c.update(|v| *v -= 1)
            }),
            button("+1").icon(Icon::Plus).leading(true).style(GlassButtonStyle::Prominent).key("comp-counter-inc").on_click({
                let c = app.counter.clone();
                move || c.update(|v| *v += 1)
            }),
            button("清零").style(GlassButtonStyle::Bordered).key("comp-counter-reset").enabled(n != 0).on_click({
                let c = app.counter.clone();
                move || c.set(0)
            }),
        ])
        .spacing(8.0)
        .align(Align::Center),
        divider(),
        text("icon_button：prominent / radius(9) / radius(8) / icon_size(16.0)").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c),
        hstack(vec![
            icon_button(Icon::Star).prominent(true).key("comp-ic-star").tooltip("prominent(true)").on_click_cx(|cx: &mut ActionCx| cx.toast_with("已收藏（icon_button）", ToastOptions::new().kind(ToastKind::Success))),
            icon_button(Icon::Heart).radius(9.0).key("comp-ic-heart").tooltip("radius(9)"),
            icon_button(Icon::Share).radius(8.0).key("comp-ic-share").tooltip("radius(8)"),
            icon_button(Icon::Refresh).icon_size(16.0).key("comp-ic-refresh").tooltip("icon_size(16.0)"),
            icon_button(Icon::Trash).key("comp-ic-trash").tooltip("默认圆形（Chrome 角色圆角）"),
            spacer(),
        ])
        .spacing(8.0)
        .align(Align::Center),
    ];

    section_panel(dark, "01", "按钮 Buttons", "三种按钮样式、leading / trailing 图标、禁用态与不同圆角 / 大小 / 强调态的 icon_button；计数器由两排按钮共同读写同一个 State<i32>。", radius, kids)
}

// =====================================================================================
// 02 选择
// =====================================================================================

fn selection_section(app: &DemoApp, dark: bool, radius: f32) -> Element {
    let muted_c = muted(dark);
    let notify = app.notify.get();
    let agree = app.agree.get();
    let offline = app.offline.get();
    let quality = app.quality.get();
    let level = app.level.get().clamp(0.0, 1.0);
    let range_val = app.range_val.get();
    let mode = app.range_mode.get().min(2);
    let palette = app.palette_idx.get().min(2);
    let zoom = app.zoom.get();
    let adv_open = app.advanced_open.get();
    let quality_label = ["性能优先", "均衡", "画质优先"][quality.min(2)];

    // Disclosure 的内容闭包：把两个 State 克隆进去（闭包只在展开时构建内容）。
    let adv_experimental = app.experimental.clone();
    let adv_cache = app.cache_mode.clone();
    let adv_muted = muted_c;

    let summary = format!(
        "当前值：通知 {} · 同意 {} · 离线 {} · 强度 {} · 范围 {:.0} · 范围档 {} · 配色 {} · 路线 {} · 缩放 ×{:.0} · 高级 {}",
        if notify { "开" } else { "关" },
        if agree { "是" } else { "否" },
        if offline { "是" } else { "否" },
        data::percent(level),
        range_val,
        data::RANGE_LABELS[mode],
        data::PALETTE_LABELS[palette],
        quality_label,
        zoom,
        if adv_open { "展开" } else { "折叠" },
    );

    let kids = vec![
        hstack(vec![
            vstack(vec![text("Toggle 开关").font_size(15.0), text("双向绑定 State<bool>，由运行时驱动弹簧动画").font_size(13.0).fg(muted_c)]).spacing(1.0).flex(1.0),
            toggle(app.notify.clone()).key("comp-notify"),
        ])
        .spacing(10.0)
        .align(Align::Center),
        // slider 带 .label：轨道上方显示标题 + 实时数值；拖动直接写 app.level → 本页图表与概览联动
        slider(app.level.clone()).label("演示强度（驱动进度与图表）").key("comp-level"),
        slider_range(app.range_val.clone(), 0.0, 100.0).label("slider_range 0–100").key("comp-range-val"),
        hstack(vec![segmented(&["每日", "每周", "每月"], app.range_mode.clone()).key("comp-range-mode").flex(1.0), picker(app.palette_idx.clone(), &["极光蓝", "森林绿", "日落橙"]).key("comp-palette").width(150.0)])
            .spacing(8.0)
            .align(Align::Center),
        checkbox(app.agree.clone(), "接收更新通知（整行可点）").key("comp-agree"),
        checkbox(app.offline.clone(), "离线模式（禁用示例）").key("comp-offline").enabled(false),
        text("路线偏好 · radio_group(...).horizontal(true)").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c),
        radio_group(app.quality.clone(), &["性能优先", "均衡", "画质优先"]).horizontal(true).key("comp-quality"),
        hstack(vec![stepper(app.zoom.clone(), 0.0..=20.0, 1.0).label("缩放").key("comp-zoom").width(210.0), text(format!("当前 ×{:.0}", zoom)).font_size(13.0).fg(muted_c), spacer()]).spacing(8.0).align(Align::Center),
        // disclosure：折叠头可点 / 可聚焦（Space / Enter），展开内容带淡入 + 上浮过渡
        disclosure("高级选项（Disclosure 折叠）", app.advanced_open.clone(), move || {
            vstack(vec![
                checkbox(adv_experimental.clone(), "启用实验性渲染管线").key("comp-advanced-experimental"),
                hstack(vec![text("缓存策略").font_size(13.0).font_weight(FontWeight::Medium).fg(adv_muted), picker(adv_cache.clone(), &["自动缓存", "始终缓存", "从不缓存"]).key("comp-cache").width(150.0)])
                    .spacing(8.0)
                    .align(Align::Center),
                text("这段内容只在折叠头展开时才挂载（if_else + transition）。").font_size(13.0).fg(adv_muted).wrap(true),
            ])
            .spacing(8.0)
            .key("comp-advanced-content")
        })
        .key("comp-advanced"),
        text(summary).font_size(13.0).fg(muted_c).wrap(true),
    ];

    section_panel(
        dark,
        "02",
        "选择 Selection",
        "toggle / slider / slider_range / segmented / picker（点击触发器弹出运行时选项弹层）/ checkbox（含禁用）/ radio_group（单行等宽槽）/ stepper / disclosure，全部直接绑定 State。",
        radius,
        kids,
    )
}

// =====================================================================================
// 03 输入
// =====================================================================================

fn input_section(app: &DemoApp, dark: bool, radius: f32) -> Element {
    let muted_c = muted(dark);
    let name = app.name.get();
    let dsearch = app.demo_search.get();
    let notes = app.notes.get();

    let greeting = if name.trim().is_empty() { "你好，访客！".to_string() } else { format!("你好，{}！", name.trim()) };
    let search_line = if dsearch.trim().is_empty() { "（空）在搜索框里输入试试".to_string() } else { format!("「{}」", dsearch.trim()) };
    let stats_line = format!("{} 字 · {} 行", notes.chars().count(), notes.lines().count().max(1));

    let kids = vec![
        text("单行输入：text_field / secure_field / search_field").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c),
        text_field(app.name.clone()).key("comp-name").placeholder("输入名称，下方实时预览…"),
        hstack(vec![icon(Icon::Sparkle).icon_size(18.0).fg(ACCENT), text(greeting).font_size(15.0).font_weight(FontWeight::Medium).fg(ACCENT).flex(1.0).truncate(true)]).spacing(6.0).align(Align::Center),
        secure_field(app.token.clone()).key("comp-token").placeholder("访问令牌（掩码显示 ••••••）"),
        search_field(app.demo_search.clone()).key("comp-demo-search").placeholder("搜索示例（独立 State，不影响顶部组件过滤）"),
        text(format!("搜索框实时内容：{search_line}")).font_size(13.0).fg(muted_c).truncate(true),
        divider(),
        vstack(vec![
            text("多行编辑：text_editor（.min_height / .max_height）").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c),
            text_editor(app.notes.clone()).key("comp-notes").placeholder("写点备注…（Enter 换行，自动增高，超过 max_height 内部滚动）").min_height(84.0).max_height(132.0),
            text(stats_line).font_size(13.0).fg(muted_c),
        ])
        .spacing(6.0),
    ];

    section_panel(dark, "03", "输入 Input", "单击定位光标、拖选 / 双击选词、IME 与粘贴由运行时输入会话处理；text_editor 自动换行增高，超出 max_height 后内部滚动。", radius, kids)
}

// =====================================================================================
// 04 进度与图表（全部由 level × range_mode × palette_idx 驱动）
// =====================================================================================

fn charts_section(app: &DemoApp, dark: bool, radius: f32) -> Element {
    let muted_c = muted(dark);
    let level = app.level.get().clamp(0.0, 1.0);
    let mode = app.range_mode.get().min(2);
    let palette_idx = app.palette_idx.get().min(2);
    let (palette_name, palette_color) = data::palette(palette_idx);
    let mode_label = data::RANGE_LABELS[mode];
    let bars = data::bar_data(mode, level);
    let areas = data::area_data(mode, level);
    let donut = data::donut_data(level);
    let spark = data::spark_data(level);

    let kids = vec![
        hstack(vec![
            icon(Icon::Sliders).icon_size(18.0).fg(ACCENT),
            text(format!("演示强度 {} · 范围 {} · 配色 {} → 驱动本区全部进度与图表", data::percent(level), mode_label, palette_name)).font_size(13.0).fg(muted_c).wrap(true).flex(1.0),
        ])
        .spacing(6.0)
        .align(Align::Center),
        hstack(vec![
            vstack(vec![progress(level).key("comp-progress").label("下载进度").animation(SpringSpec::snappy(0.35)), text(format!("progress({level:.2}) · 带 .animation 时走弹簧")).font_size(13.0).fg(muted_c).wrap(true)])
                .spacing(6.0)
                .flex(1.0),
            progress_ring(level, 54.0).key("comp-ring").animation(SpringSpec::snappy(0.35)),
            gauge(level).key("comp-gauge").label("负载"),
        ])
        .spacing(14.0)
        .align(Align::Center),
        divider(),
        hstack(vec![
            vstack(vec![text(format!("柱状图 BarChart · {mode_label}")).font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c), bar_chart(&bars).key("comp-bar").height(92.0).fg(palette_color)])
                .spacing(5.0)
                .flex(1.0),
            vstack(vec![text("面积图 AreaChart").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c), area_chart(&areas).key("comp-area").height(92.0).fg(palette_color)]).spacing(5.0).flex(1.0),
        ])
        .spacing(12.0),
        hstack(vec![
            donut_chart(&donut).key("comp-donut").frame(84.0, 86.0).fg(palette_color),
            vstack(vec![
                text(format!("环形图 DonutChart · 首段 {:.0}", donut[0])).font_size(13.0).font_weight(FontWeight::Medium),
                text("首段占比随「演示强度」增长；柱状图在「每月」范围含负值，展示共享 0 基线的有符号柱。").font_size(13.0).fg(muted_c).wrap(true),
                hstack(vec![sparkline(&spark).key("comp-spark").flex(1.0).height(28.0).fg(palette_color)]).height(28.0).align(Align::Center),
            ])
            .spacing(4.0)
            .flex(1.0),
        ])
        .spacing(12.0)
        .align(Align::Center),
    ];

    section_panel(
        dark,
        "04",
        "进度与图表 Progress & Charts",
        "progress / progress_ring / gauge + bar_chart / area_chart / donut_chart / sparkline：数据全部由上方「演示强度」「范围」「配色」State 计算，拖动滑块或切换选项即时重算。",
        radius,
        kids,
    )
}

// =====================================================================================
// 05 其它：徽标 / 分隔线 / rectangle / scroll_view 长列表
// =====================================================================================

fn shapes_section(app: &DemoApp, dark: bool, radius: f32) -> Element {
    let muted_c = muted(dark);
    let level = app.level.get().clamp(0.0, 1.0);
    let compact = app.compact.get();
    let rows = data::demo_rows();

    // 14 行长列表：for_each 自动给每行加 key（comp-row-<id>）
    let list_rows = for_each(
        &rows,
        |r| format!("comp-row-{}", r.id),
        |r| {
            let tone = tone_color(r.tone);
            let row_h = if compact { 26.0 } else { 32.0 };
            hstack(vec![icon(r.icon).icon_size(18.0).fg(tone), text(format!("{:02} · {}", r.id, r.title)).font_size(14.0).flex(1.0).truncate(true), badge(format!("{}", r.id % 5 + 1)).tint(tone)])
                .height(row_h)
                .padding(6.0)
                .spacing(8.0)
                .align(Align::Center)
                .background(surface(dark), 8.0)
        },
    );

    let kids = vec![
        hstack(vec![
            text("Badge").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c),
            badge("3"),
            badge("12").tint(PURPLE),
            badge("128"),
            spacer(),
            text("badge() 元素 · .badge(..) · .badge_dot()").font_size(13.0).fg(muted_c),
        ])
        .spacing(8.0)
        .align(Align::Center),
        hstack(vec![
            icon_button(Icon::Bell).key("comp-bell").badge("2").tooltip("右上角胶囊徽标 .badge(\"2\")"),
            icon_button(Icon::Mail).key("comp-mail").badge_dot().tooltip("右上角 8dp 圆点 .badge_dot()"),
            text("徽标是叠加层：不参与布局 / 命中，画在节点右上角。").font_size(13.0).fg(muted_c).flex(1.0).truncate(true),
        ])
        .spacing(8.0)
        .align(Align::Center),
        divider(),
        text("Rectangle 色块 / 圆点 / 描边（.fg / .radius / .border）").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c),
        hstack(vec![
            rectangle().frame(26.0, 26.0).radius(8.0).fg(ACCENT),
            rectangle().frame(26.0, 26.0).radius(8.0).fg(GREEN),
            rectangle().frame(26.0, 26.0).radius(8.0).fg(AMBER),
            rectangle().frame(26.0, 26.0).radius(8.0).fg(PURPLE),
            rectangle().frame(26.0, 26.0).radius(8.0).fg(PINK),
            rectangle().frame(26.0, 26.0).radius(8.0).fg(TEAL),
            spacer(),
            rectangle().frame(10.0, 10.0).radius(5.0).fg(ACCENT),
            rectangle().frame(10.0, 10.0).radius(5.0).fg(GREEN),
            rectangle().frame(10.0, 10.0).radius(5.0).fg(AMBER),
            rectangle().frame(24.0, 24.0).radius(12.0).fg(ColorF::TRANSPARENT).border(ACCENT, 2.0),
        ])
        .spacing(6.0)
        .align(Align::Center),
        vstack(vec![
            hstack(vec![text("rectangle 自绘进度条（HStack + flex 按 level 分配宽度）").font_size(13.0).fg(muted_c), spacer(), text(data::percent(level)).font_size(13.0).fg(muted_c)]).align(Align::Center),
            hstack(vec![rectangle().height(8.0).radius(4.0).fg(ACCENT).flex(level.max(0.02)), rectangle().height(8.0).radius(4.0).fg(inset(dark)).flex((1.0 - level).max(0.02))]).spacing(2.0).align(Align::Center),
        ])
        .spacing(5.0),
        divider(),
        hstack(vec![text("ScrollView 长列表 · 14 条").font_size(13.0).font_weight(FontWeight::Medium).fg(muted_c), spacer(), text("高 122dp · 右侧 thumb 可拖 / 滚轮").font_size(13.0).fg(muted_c)]).align(Align::Center),
        scroll_view(vstack(vec![list_rows]).spacing(4.0).key("comp-long-list")).key("comp-list-scroll").height(122.0),
    ];

    section_panel(dark, "05", "其它 Indicators & Shapes", "badge / badge_dot 叠加层、divider、rectangle 色板与描边、自绘进度条，以及可滚动的长列表（for_each + scroll_view）。", radius, kids)
}

// =====================================================================================
// 06 浮层与反馈：sheet / alert / action_sheet / popover / menu / tooltip / toast
// =====================================================================================

fn overlays_section(app: &DemoApp, dark: bool, radius: f32) -> Element {
    let muted_c = muted(dark);
    let pop_open = app.popover_open.get();
    let menu_open = app.menu_open.get();
    let choice = app.menu_choice.get().min(2);
    let choice_label = ["复制链接", "导出 PNG", "归档会话"][choice];

    // ---- Popover 锚定在触发按钮上：内容是一棵普通 Element 树（含 checkbox 与按钮） ----
    let pop_trigger = button("Popover 气泡")
        .icon(Icon::Filter)
        .leading(true)
        .key("comp-open-popover")
        .on_click({
            let open = app.popover_open.clone();
            move || open.update(|v| *v = !*v)
        })
        .popover(
            pop_open,
            PopoverPlacement::Below,
            {
                let open = app.popover_open.clone();
                move || open.set(false)
            },
            {
                let only = app.popover_only.clone();
                let open = app.popover_open.clone();
                let muted_pop = muted_c;
                move || {
                    glass_panel(
                        vstack(vec![
                            text("Popover 筛选").font_size(16.0).font_weight(FontWeight::SemiBold),
                            text("锚定在触发按钮下方；点击外部或 Esc 关闭，外部点击被吞掉不穿透；Tab 只在气泡内循环。").font_size(13.0).fg(muted_pop).wrap(true),
                            checkbox(only.clone(), "只显示未读").key("comp-pop-only"),
                            hstack(vec![
                                spacer(),
                                button("完成").style(GlassButtonStyle::Prominent).key("comp-pop-done").on_click({
                                    let open = open.clone();
                                    move || open.set(false)
                                }),
                            ])
                            .align(Align::End),
                        ])
                        .spacing(8.0),
                    )
                    .key("comp-pop-panel")
                    .role(GlassSurfaceRole::Popover)
                    .radius(14.0)
                    .padding(14.0)
                    .width(250.0)
                }
            },
        );

    // ---- Menu 锚定在触发按钮上：图标 + 快捷键 + 选中 ✓ + 分隔线 + 禁用项 ----
    let menu_items = vec![
        MenuItem::new("新建窗口").icon(Icon::Plus).shortcut("Ctrl+N").on_select_cx(|cx: &mut ActionCx| {
            cx.toast_with("新建窗口（菜单项回调）", ToastOptions::new().kind(ToastKind::Info));
        }),
        MenuItem::new("复制链接").icon(Icon::Link).shortcut("Ctrl+C").selected(choice == 0).on_select({
            let c = app.menu_choice.clone();
            move || c.set(0)
        }),
        MenuItem::new("导出为 PNG").icon(Icon::Download).shortcut("Ctrl+E").selected(choice == 1).on_select({
            let c = app.menu_choice.clone();
            move || c.set(1)
        }),
        MenuItem::new("归档会话").icon(Icon::Archive).shortcut("Ctrl+Shift+A").selected(choice == 2).on_select({
            let c = app.menu_choice.clone();
            move || c.set(2)
        }),
        MenuItem::separator(),
        MenuItem::new("删除草稿").icon(Icon::Trash).shortcut("Del").disabled(true),
    ];
    let menu_trigger = button(format!("Menu 菜单 · {choice_label}"))
        .trailing_icon(Icon::ChevronDown)
        .key("comp-open-menu")
        .on_click({
            let open = app.menu_open.clone();
            move || open.update(|v| *v = !*v)
        })
        .menu(menu_open, &menu_items, {
            let open = app.menu_open.clone();
            move || open.set(false)
        });

    let kids = vec![
        text("运行时浮层：scrim 阻断、焦点陷阱、Esc 关闭、点击外部关闭、关闭后焦点还原，全部由 glass-view 拥有；应用只写 open State 与内容 Element。").font_size(13.0).fg(muted_c).wrap(true),
        hstack(vec![
            button("Sheet 表单").icon(Icon::Pencil).leading(true).style(GlassButtonStyle::Prominent).key("comp-open-sheet").on_click({
                let open = app.sheet_open.clone();
                move || open.set(true)
            }),
            button("Alert 确认").icon(Icon::Warning).leading(true).key("comp-open-alert").on_click({
                let open = app.alert_open.clone();
                move || open.set(true)
            }),
            button("ActionSheet").icon(Icon::Share).leading(true).key("comp-open-action").on_click({
                let open = app.action_open.clone();
                move || open.set(true)
            }),
        ])
        .spacing(8.0)
        .align(Align::Center),
        hstack(vec![pop_trigger, menu_trigger, spacer()]).spacing(8.0).align(Align::Center),
        divider(),
        // 三种 Toast + 带 action 的 Success Toast
        hstack(vec![
            button("默认 Toast").key("comp-toast-default").on_click_cx(|cx: &mut ActionCx| {
                cx.toast("已复制到剪贴板（默认 Info · 运行时计时 2.4s）");
            }),
            button("Success + 撤销").key("comp-toast-success").on_click_cx({
                let flash = app.flash.clone();
                move |cx: &mut ActionCx| {
                    let f = flash.clone();
                    cx.toast_with("草稿已保存", ToastOptions::new().kind(ToastKind::Success).duration(5.0).action("撤销", move || f.set(Some(Flash::info("已撤销保存")))));
                }
            }),
            button("Warning").key("comp-toast-warning").on_click_cx(|cx: &mut ActionCx| {
                cx.toast_with("网络连接不稳定，已切换离线模式", ToastOptions::new().kind(ToastKind::Warning).duration(3.5));
            }),
        ])
        .spacing(8.0)
        .align(Align::Center),
        // Tooltip：悬停约 500ms 出现；图标与按钮都可以挂
        hstack(vec![
            hstack(vec![icon(Icon::Info).icon_size(20.0).fg(muted_c)]).padding(4.0).key("comp-tooltip-anchor").tooltip("Tooltip 由运行时计时（TOOLTIP_DELAY ≈ 0.5s），移开即隐藏"),
            text("Tooltip：悬停左侧图标或右侧按钮约 0.5 秒").font_size(13.0).fg(muted_c),
            spacer(),
            button("悬停看提示").key("comp-tooltip-btn").tooltip("这是 .tooltip(\"...\")：超出底部会自动翻到上方"),
        ])
        .spacing(8.0)
        .align(Align::Center),
    ];

    section_panel(
        dark,
        "06",
        "浮层与反馈 Overlays & Feedback",
        "Sheet（表单 + 校验）、Alert（确认对话框）、ActionSheet（底部操作表）挂在 window_shell 根节点；Popover 与 Menu 锚定在各自触发按钮上；Toast 由运行时计时。",
        radius,
        kids,
    )
}
