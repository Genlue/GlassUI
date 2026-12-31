//! 设置页（`--page settings` / `3`）：应用标题、外观、圆角、密度、恢复默认与关于。
//!
//! 每一项都真实影响别处：
//! - 应用标题 `text_field` → 侧栏品牌标题实时变化；
//! - 外观 `segmented`（浅色 / 深色）→ `theme` State → `body` 里同步 `cx.set_dark(bool)`；
//! - 圆角 `slider_range`（4–24 dp）→ 预览卡、概览统计卡、本页卡片圆角一起变；
//! - 紧凑列表 / 显示副标题两个 `toggle` → 概览活动行与组件索引行 / 页头副标题实时变化；
//! - 「恢复默认」→ `DemoApp::reset_action()` 一次性重置全部演示 State（保留当前页面）。

use glass_view::prelude::*;

use super::{labeled_row, muted, page_header, page_scroll, titlebar, ACCENT, GREEN, PURPLE};
use crate::app::DemoApp;
use crate::data::{self, Page};

pub fn settings_page(app: &DemoApp, cx: &mut Cx) -> Element {
    // ---- 读状态 ----
    let dark = cx.dark();
    let muted_c = muted(dark);
    let radius = app.radius.get().clamp(4.0, 24.0);
    let compact = app.compact.get();
    let show_subtitle = app.show_subtitle.get();

    let tb = titlebar(cx, Page::Settings.title(), vec![text("修改即写入 State 并重算 body").font_size(11.0).fg(muted_c)]);

    let header = page_header(dark, show_subtitle, "设置", Page::Settings.subtitle(), vec![badge(format!("v{}", data::APP_VERSION)).tint(ACCENT)]);

    // =================================================================================
    // 卡片 A：品牌与外观（应用标题 / 外观 segmented / 圆角 slider_range）
    // =================================================================================
    let brand_card = card(
        vstack(vec![
            hstack(vec![icon(Icon::Palette).icon_size(15.0).fg(ACCENT), text("品牌与外观").font_size(14.5).font_weight(FontWeight::SemiBold), spacer(), text("实时写入 State").font_size(10.5).fg(muted_c)])
                .spacing(8.0)
                .align(Align::Center),
            // text_field 直接绑定 app_title：侧栏顶部品牌标题实时跟着变
            hstack(vec![
                vstack(vec![text("应用标题").font_size(12.5), text("直接改左侧栏品牌标题；留空时回退为 GlassUI").font_size(10.5).fg(muted_c).wrap(true)]).spacing(1.0).flex(1.0),
                text_field(app.app_title.clone()).key("set-title").placeholder("应用标题").width(236.0),
            ])
            .spacing(12.0)
            .align(Align::Center),
            divider(),
            // segmented 写 theme：body 读到后调用 cx.set_dark（与材质页「深色外观」开关同一 State）
            hstack(vec![
                vstack(vec![text("外观").font_size(12.5), text("segmented → theme State → body 同步 cx.set_dark(bool)，与材质页开关同一数据源").font_size(10.5).fg(muted_c).wrap(true)]).spacing(1.0).flex(1.0),
                segmented(&["浅色", "深色"], app.theme.clone()).key("set-theme").width(176.0),
            ])
            .spacing(12.0)
            .align(Align::Center),
            divider(),
            // slider_range 绑定 radius：预览卡 / 概览统计卡 / 本页卡片圆角一起变
            vstack(vec![
                hstack(vec![
                    vstack(vec![text("卡片圆角").font_size(12.5), text("4–24 dp：右侧预览卡、概览统计卡、本页卡片圆角实时变化").font_size(10.5).fg(muted_c).wrap(true)]).spacing(1.0).flex(1.0),
                    text(format!("{radius:.0} dp")).font_size(12.0).font_weight(FontWeight::Medium).fg(ACCENT),
                ])
                .align(Align::Center),
                slider_range(app.radius.clone(), 4.0, 24.0).key("set-radius"),
            ])
            .spacing(8.0),
        ])
        .spacing(12.0),
    )
    .key("set-brand-card")
    .radius(radius)
    .padding(16.0)
    .flex(1.0);

    // =================================================================================
    // 卡片 B：列表密度与显示 + 恢复默认
    // =================================================================================
    let density_card = card(
        vstack(vec![
            hstack(vec![icon(Icon::Columns).icon_size(15.0).fg(PURPLE), text("列表密度与显示").font_size(14.5).font_weight(FontWeight::SemiBold), spacer(), text("真实影响其它页面").font_size(10.5).fg(muted_c)])
                .spacing(8.0)
                .align(Align::Center),
            labeled_row(dark, "紧凑列表", "开启后：概览活动行 54→40 dp、组件索引行 32→26 dp、长列表行 32→26 dp，预览卡内边距 16→10 dp", toggle(app.compact.clone()).key("set-compact")),
            divider(),
            labeled_row(dark, "显示副标题", "关闭后：页头副标题与概览活动行的说明文字隐藏，只保留标题", toggle(app.show_subtitle.clone()).key("set-subtitle")),
            divider(),
            // 恢复默认：reset_action() 把所有 State 句柄克隆进 'static 回调，一次重置 + Success Toast
            hstack(vec![
                vstack(vec![text("恢复默认").font_size(12.5), text("一次性重置所有演示 State（保留当前页面）并弹出 Success Toast").font_size(10.5).fg(muted_c).wrap(true)]).spacing(1.0).flex(1.0),
                button("恢复默认").icon(Icon::Refresh).leading(true).style(GlassButtonStyle::Bordered).key("set-reset").on_click_cx(app.reset_action()),
            ])
            .spacing(12.0)
            .align(Align::Center),
        ])
        .spacing(12.0),
    )
    .key("set-density-card")
    .radius(radius)
    .padding(16.0)
    .flex(1.0);

    let top_row = hstack(vec![brand_card, density_card]).spacing(14.0).align(Align::Stretch);

    // =================================================================================
    // 预览卡片：圆角 / 密度 / 副标题 / 外观开关的实时预览（内部是普通 panel + 控件）
    // =================================================================================
    let preview_panel = panel(
        hstack(vec![
            zstack(vec![rectangle().frame(34.0, 34.0).radius(10.0).fg(ACCENT.with_alpha(0.18)), icon(Icon::Sparkle).icon_size(16.0).fg(ACCENT)]).frame(34.0, 34.0),
            vstack(vec![
                text(format!("实时预览 · 圆角 {radius:.0} dp · {} 密度", if compact { "紧凑" } else { "舒适" })).font_size(13.0).font_weight(FontWeight::Medium),
                optional(show_subtitle.then(|| text("这一行是副标题：关闭「显示副标题」后消失；圆角 / 密度 / 外观也都在这里实时生效。").font_size(10.5).fg(muted_c).truncate(true))),
            ])
            .spacing(2.0)
            .flex(1.0),
            badge(format!("{radius:.0} dp")).tint(ACCENT),
            toggle(app.preview_toggle.clone()).key("set-preview-toggle"),
            button("示例按钮").style(GlassButtonStyle::Prominent).key("set-preview-btn"),
        ])
        .spacing(10.0)
        .align(Align::Center),
    )
    .key("set-preview-panel")
    .role(GlassSurfaceRole::Popover)
    .radius(radius)
    .padding(if compact { 10.0 } else { 16.0 });

    let preview_card = card(
        vstack(vec![
            hstack(vec![
                icon(Icon::Eye).icon_size(15.0).fg(ACCENT),
                text("预览卡片").font_size(14.5).font_weight(FontWeight::SemiBold),
                spacer(),
                text(format!("radius {radius:.0} dp · padding {} dp", if compact { 10 } else { 16 })).font_size(10.5).fg(muted_c),
            ])
            .spacing(8.0)
            .align(Align::Center),
            preview_panel,
        ])
        .spacing(10.0),
    )
    .key("set-preview-card")
    .radius(radius)
    .padding(16.0);

    // =================================================================================
    // 关于：版本 / 依赖 / 测试 / 结构说明
    // =================================================================================
    let about_row = |key: &str, value: &str| -> Element { hstack(vec![text(key.to_string()).font_size(11.0).fg(muted_c).width(64.0), text(value.to_string()).font_size(11.5).flex(1.0).wrap(true)]).spacing(10.0) };

    let about_card = card(
        vstack(vec![
            hstack(vec![icon(Icon::Info).icon_size(15.0).fg(ACCENT), text("关于 GlassUI Demo").font_size(14.5).font_weight(FontWeight::SemiBold), spacer(), badge("声明式").tint(GREEN)]).spacing(8.0).align(Align::Center),
            about_row("版本", &format!("v{} · 包名 glass-demo（默认 bin：glass-demo，无头截图用 --shot）", data::APP_VERSION)),
            about_row("依赖", "Cargo.toml 的 [dependencies] 只有 glass-view = { path = \"../glass-view\" }；Win32 宿主 / 自动布局 / 渲染桥都在 glass-view 内。"),
            about_row("测试", "data.rs 的 5 个纯逻辑单元测试：页面与 CLI 解析、邀请校验与活动列表、组件过滤、图表缩放、比例与配色。"),
            about_row("结构", "src/main.rs（一行启动）· src/app.rs（State + App）· src/pages/*.rs（四页 Element 树 + 共享助手）· src/data.rs（纯逻辑）。"),
            about_row("说明", "整个 src 没有手算布局、命中测试或绘制阶段调用；所有界面都是 State → Element 的纯函数，由 glass-view 运行时布局、分发事件并渲染。"),
        ])
        .spacing(8.0),
    )
    .key("set-about-card")
    .radius(radius)
    .padding(16.0);

    let content = vstack(vec![header, top_row, preview_card, about_card]).padding(18.0).spacing(12.0);

    page_scroll(tb, "settings", content)
}
