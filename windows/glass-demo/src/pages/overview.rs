//! 概览页（`--page overview` / `0`，默认）：统计卡 + 图表 + 快捷操作 + 最近活动 + 折叠提示。
//!
//! 这一页演示「跨页联动」：统计卡的数字不是写死的，而是从其他页面的 State 派生——
//! 组件库页点「记录一次演示」→「组件演示」+1；材质页拖 tint 滑块 →「材质浓度」变化；
//! 设置页拖圆角滑块 →「卡片圆角」与统计卡本身的圆角一起变。

use glass_view::prelude::*;

use super::{muted, page_header, page_scroll, surface, titlebar, tone_color, ACCENT, AMBER, GREEN, PURPLE};
use crate::app::DemoApp;
use crate::data::{self, Page};

/// 统计卡里的「小图表槽」：迷你趋势线或线性进度，高度统一 26dp。
enum StatVisual {
    Spark(Vec<f32>, ColorF),
    Progress(f32),
}

/// 一张玻璃统计卡：标签 + 右侧图标 / 大数字 + 单位 / 小图表 / 说明。
/// `.flex(1.0)` 让四张卡在 HStack 里等宽；`.radius(radius)` 跟随设置页的圆角 State。
fn stat_card(dark: bool, radius: f32, label: &str, value: String, unit: &str, caption: &str, glyph: Icon, color: ColorF, visual: StatVisual) -> Element {
    let muted_c = muted(dark);
    let extra = match visual {
        // sparkline 放在 flex(1) 的 HStack 里：占满剩余宽度，高度 26dp
        StatVisual::Spark(values, c) => hstack(vec![sparkline(&values).flex(1.0).height(26.0).fg(c)]).height(26.0).align(Align::Center),
        StatVisual::Progress(v) => hstack(vec![progress(v).flex(1.0)]).height(26.0).align(Align::Center),
    };
    panel(
        vstack(vec![
            hstack(vec![text(label.to_string()).font_size(11.5).font_weight(FontWeight::Medium).fg(muted_c), spacer(), icon(glyph).icon_size(14.0).fg(color)]).align(Align::Center),
            hstack(vec![text(value).font_size(24.0).font_weight(FontWeight::Bold).fg(color), text(unit.to_string()).font_size(11.0).fg(muted_c)]).spacing(4.0).align(Align::End),
            extra,
            text(caption.to_string()).font_size(10.0).fg(muted_c).truncate(true),
        ])
        .spacing(4.0),
    )
    .key(format!("ov-stat-{label}"))
    .radius(radius)
    .padding(13.0)
    .flex(1.0)
}

pub fn overview_page(app: &DemoApp, cx: &mut Cx) -> Element {
    // ---- 读状态（get() 读取即订阅：任一变化都会重跑 body） ----
    let dark = cx.dark();
    let muted_c = muted(dark);
    let radius = app.radius.get().clamp(4.0, 24.0);
    let compact = app.compact.get();
    let show_subtitle = app.show_subtitle.get();
    let activities = app.activities.get();
    let hovered_id = app.hover_activity.get();
    let demos_done = app.demos_done.get();
    let tint = app.sample_tint.get().clamp(0.0, 1.0);

    // ---- 52dp 标题栏 ----
    let tb = titlebar(cx, Page::Overview.title(), vec![text("Ctrl+1..4 切页 · Ctrl+B 折叠侧栏").font_size(11.0).fg(muted_c)]);

    // ---- 页头：大标题 + 副标题（受「显示副标题」控制）+ 跳转到组件库的按钮 ----
    let header = page_header(
        dark,
        show_subtitle,
        "概览",
        Page::Overview.subtitle(),
        vec![button("浏览组件库").trailing_icon(Icon::ChevronRight).style(GlassButtonStyle::Bordered).key("ov-go-components").on_click({
            let page = app.page.clone();
            move || page.set(Page::Components)
        })],
    );

    // ---- 顶部一排 4 张玻璃 panel 统计卡（数字全部由 State 派生） ----
    let stat_row = hstack(vec![
        stat_card(dark, radius, "最近活动", activities.len().to_string(), "条", "删除下方活动行后数量与趋势实时变化", Icon::Bell, ACCENT, StatVisual::Spark(data::activity_trend(activities.len()), ACCENT)),
        stat_card(
            dark,
            radius,
            "组件演示",
            demos_done.to_string(),
            &format!("/ {} 次", data::DEMO_GOAL),
            "组件库页「记录一次演示」→ 此处 +1",
            Icon::Grid,
            GREEN,
            StatVisual::Progress(data::done_ratio(demos_done, data::DEMO_GOAL)),
        ),
        stat_card(dark, radius, "材质浓度", format!("{:.0}", tint * 100.0), "%", "材质与光学页 tint 滑块实时联动", Icon::Sparkle, PURPLE, StatVisual::Progress(tint)),
        stat_card(dark, radius, "卡片圆角", format!("{:.0}", radius), "dp", "设置页圆角滑块 · 统计卡圆角同步", Icon::Sliders, AMBER, StatVisual::Progress((radius - 4.0) / 20.0)),
    ])
    .spacing(12.0)
    .align(Align::Stretch);

    // ---- 可展开的概览提示（Disclosure）：点击折叠头切换 help_open ----
    let help = disclosure("这个演示是怎么搭起来的？", app.help_open.clone(), || {
        vstack(vec![
            text("① App::body 只是「状态 → Element」的纯函数：读取 State 即订阅，写入即触发重跑；没有手算坐标、命中测试或绘制阶段。").font_size(11.5).fg(muted_c).wrap(true),
            text("② window_shell 提供贴边、通栏全高的高浓度玻璃侧栏（交通灯 + 切换胶囊 + 导航；底部无 footer，需要时自行 `.footer(..)` 声明）；detail 是当前页面。").font_size(11.5).fg(muted_c).wrap(true),
            text("③ 图表、进度、列表与浮层全部是普通 Element：State 变化 → body 重跑 → keyed diff 保留控件状态 → 自动布局并重绘。").font_size(11.5).fg(muted_c).wrap(true),
            text("④ 联动试试：组件库页点「记录一次演示」→ 上面「组件演示」+1；材质页拖 tint 滑块 →「材质浓度」变化；删除下方活动 →「最近活动」与图表重算。").font_size(11.5).fg(ACCENT).wrap(true),
        ])
        .spacing(4.0)
        .padding(10.0)
        .background(surface(dark), 10.0)
        .key("ov-help-content")
    })
    .key("ov-help");

    // ---- 图表卡（bar_chart + area_chart）：热度系数随活动条数变化 ----
    let heat = (0.45 + activities.len() as f32 * 0.08).min(1.0);
    let bars = data::bar_data(0, heat);
    let areas = data::area_data(0, heat);
    let charts = panel(
        vstack(vec![
            hstack(vec![
                icon(Icon::TrendUp).icon_size(15.0).fg(ACCENT),
                text("本周趋势").font_size(14.5).font_weight(FontWeight::SemiBold),
                text("bar_chart · area_chart").font_size(10.5).fg(muted_c),
                spacer(),
                text(format!("热度系数 {:.0}%", heat * 100.0)).font_size(10.5).fg(muted_c),
            ])
            .spacing(8.0)
            .align(Align::Center),
            hstack(vec![
                vstack(vec![text("每日操作次数 · bar_chart").font_size(10.5).fg(muted_c), bar_chart(&bars).key("ov-bar").height(98.0)]).spacing(5.0).flex(1.0),
                vstack(vec![text("累计完成趋势 · area_chart").font_size(10.5).fg(muted_c), area_chart(&areas).key("ov-area").height(98.0).fg(GREEN)]).spacing(5.0).flex(1.0),
            ])
            .spacing(18.0),
            divider(),
            hstack(vec![
                rectangle().frame(8.0, 8.0).radius(4.0).fg(ACCENT),
                text("每日操作").font_size(10.5).fg(muted_c),
                rectangle().frame(8.0, 8.0).radius(4.0).fg(GREEN),
                text("累计完成").font_size(10.5).fg(muted_c),
                spacer(),
                text("数据由活动 State 派生 · 删除活动行看图表重算").font_size(10.5).fg(muted_c),
            ])
            .spacing(6.0)
            .align(Align::Center),
        ])
        .spacing(8.0),
    )
    .key("ov-charts")
    .radius(radius)
    .padding(14.0)
    .flex(1.7);

    // ---- 快捷操作面板：Prominent / Glass / Bordered + icon_button，全部走 ActionCx → toast_with ----
    let quick = panel(
        vstack(vec![
            hstack(vec![icon(Icon::Sparkle).icon_size(15.0).fg(ACCENT), text("快捷操作").font_size(14.5).font_weight(FontWeight::SemiBold), spacer(), text("ActionCx → toast").font_size(10.5).fg(muted_c)])
                .spacing(6.0)
                .align(Align::Center),
            text("三种按钮样式 + 图标按钮：回调拿到 ActionCx 句柄，直接 cx.toast_with(Success / Info)，运行时负责计时与动效。").font_size(10.5).fg(muted_c).wrap(true),
            hstack(vec![
                button("新建").icon(Icon::Plus).leading(true).style(GlassButtonStyle::Prominent).key("ov-new").on_click_cx(|cx: &mut ActionCx| {
                    cx.toast_with("已新建演示会话", ToastOptions::new().kind(ToastKind::Success));
                }),
                button("分享").icon(Icon::Share).leading(true).key("ov-share").on_click_cx(|cx: &mut ActionCx| {
                    cx.toast_with("链接已复制到剪贴板", ToastOptions::new().kind(ToastKind::Info));
                }),
            ])
            .spacing(8.0)
            .align(Align::Center),
            hstack(vec![
                button("删除草稿").icon(Icon::Trash).leading(true).style(GlassButtonStyle::Bordered).key("ov-delete").on_click_cx(|cx: &mut ActionCx| {
                    cx.toast_with("草稿已移入回收站", ToastOptions::new().kind(ToastKind::Info));
                }),
                spacer(),
                icon_button(Icon::Star).prominent(true).key("ov-star").tooltip("收藏（prominent icon_button）").on_click_cx(|cx: &mut ActionCx| {
                    cx.toast_with("已收藏", ToastOptions::new().kind(ToastKind::Success));
                }),
                icon_button(Icon::Heart).radius(9.0).key("ov-heart").tooltip("喜欢（radius 9）").on_click_cx(|cx: &mut ActionCx| {
                    cx.toast_with("已标记喜欢", ToastOptions::new().kind(ToastKind::Info));
                }),
                icon_button(Icon::Refresh).icon_size(12.0).key("ov-refresh").tooltip("刷新（icon_size 12）").on_click_cx(|cx: &mut ActionCx| {
                    cx.toast_with("已刷新概览数据", ToastOptions::new().kind(ToastKind::Info));
                }),
            ])
            .spacing(6.0)
            .align(Align::Center),
            divider(),
            text("提示：按钮 / 图标按钮 / Toast 的配色由运行时按明暗主题自动解析。").font_size(10.5).fg(muted_c).truncate(true),
        ])
        .spacing(8.0),
    )
    .key("ov-quick")
    .radius(radius)
    .padding(14.0)
    .flex(1.0);

    // HStack align(Stretch)：右侧快捷操作面板与图表卡等高
    let main_row = hstack(vec![charts, quick]).spacing(14.0).align(Align::Stretch);

    // ---- 最近活动：keyed for_each + hover 高亮 + 删除 + 空状态（都在 scroll_view 里） ----
    let row_h = if compact { 40.0 } else { 54.0 };
    let row_pad = if compact { 7.0 } else { 10.0 };
    let rows = for_each(
        &activities,
        |a| format!("ov-act-{}", a.id),
        |act| {
            let id = act.id;
            let tone = tone_color(act.tone);
            let hovered = hovered_id == id;
            let bg = if hovered { ACCENT.with_alpha(if dark { 0.22 } else { 0.13 }) } else { surface(dark) };
            // 左侧彩色图标砖：rectangle 圆角底 + icon 叠在 zstack 里
            let tile = zstack(vec![rectangle().frame(30.0, 30.0).radius(9.0).fg(tone.with_alpha(0.18)), icon(act.icon).icon_size(15.0).fg(tone)]).frame(30.0, 30.0);
            let mut texts = vec![text(act.title.clone()).font_size(12.5).font_weight(FontWeight::Medium).flex(1.0).truncate(true)];
            if show_subtitle {
                texts.push(text(act.detail.clone()).font_size(10.5).fg(muted_c).flex(1.0).truncate(true));
            }
            hstack(vec![
                tile,
                vstack(texts).spacing(1.0).flex(1.0),
                text(act.time.clone()).font_size(10.5).fg(muted_c),
                icon_button(Icon::Close).icon_size(10.0).radius(12.0).key(format!("ov-act-del-{id}")).tooltip("删除这条活动").on_click({
                    let acts = app.activities.clone();
                    move || {
                        acts.update(|list| {
                            data::remove_activity(list, id);
                        });
                    }
                }),
            ])
            .height(row_h)
            .padding(row_pad)
            .spacing(10.0)
            .align(Align::Center)
            .background(bg, 11.0)
            .on_hover({
                // hover 沿祖先链冒泡：进入行内任意子节点都保持高亮，离开整行才取消
                let hover = app.hover_activity.clone();
                move |on| {
                    if on {
                        hover.set(id);
                    } else if hover.peek() == id {
                        hover.set(0);
                    }
                }
            })
        },
    );

    let list_body = if_else(
        activities.is_empty(),
        || {
            vstack(vec![
                icon(Icon::Archive).icon_size(22.0).fg(muted_c),
                text("暂无活动").font_size(13.0).font_weight(FontWeight::SemiBold),
                text("在「组件库 → Sheet 表单」发送一封邀请，活动会出现在这里；也可以恢复示例活动。").font_size(11.0).fg(muted_c).wrap(true).text_align(TextAlign::Center),
                button("恢复示例活动").style(GlassButtonStyle::Bordered).key("ov-restore-acts").on_click({
                    let acts = app.activities.clone();
                    move || acts.set(data::seed_activities())
                }),
            ])
            .spacing(6.0)
            .align(Align::Center)
            .main_align(Align::Center)
            .padding(12.0)
            .height(180.0)
        },
        || vstack(vec![rows]).spacing(if compact { 4.0 } else { 6.0 }),
    );

    let activity_panel = panel(
        vstack(vec![
            hstack(vec![
                icon(Icon::Bell).icon_size(15.0).fg(ACCENT),
                text("最近活动").font_size(14.5).font_weight(FontWeight::SemiBold),
                badge(format!("{} 条", activities.len())).tint(ACCENT),
                spacer(),
                text("悬停高亮 · 点 × 删除 · keyed for_each + 空状态").font_size(10.5).fg(muted_c),
            ])
            .spacing(8.0)
            .align(Align::Center),
            // 固定高度 180dp 的 scroll_view：5 条活动超出视口 → 右侧出现可拖 thumb，滚轮也能滚
            scroll_view(list_body).key("ov-activity-scroll").height(180.0),
        ])
        .spacing(8.0),
    )
    .key("ov-activity-panel")
    .radius(radius)
    .padding(14.0);

    let content = vstack(vec![header, stat_row, help, main_row, activity_panel]).padding(18.0).spacing(11.0);

    page_scroll(tb, "overview", content)
}
