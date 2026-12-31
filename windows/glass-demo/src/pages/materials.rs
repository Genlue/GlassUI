//! 材质与光学页（`--page materials` / `2`）：8 种 GlassSurfaceRole 对比 + 实时 tint / 深色 / 节点级深色岛。
//!
//! 布局三块：
//! 1. 「彩色背景舞台」：一块 `rectangle().fill()` 圆角底板 + 5 个暖 / 冷色圆角色块作 backdrop，
//!    上面并排放 8 个不同 `.role(GlassSurfaceRole)` 的 `panel`（2 行 × 4 列，各带角色名）；
//! 2. 三列：实时调节（tint 滑块 + 深色外观开关）/ 当前示例（`.tint(..)` 实时生效）/ 节点级 `.dark(true)` 岛；
//! 3. 观察点：blur / tint / rim 三段文字说明 + 侧栏实底回退说明。

use glass_view::prelude::*;

use super::{labeled_row, muted, page_header, page_scroll, titlebar, ACCENT, GREEN, PURPLE};
use crate::app::DemoApp;
use crate::data::{self, Page};

/// 「材质与光学」页的**窗口背景舞台**（由 `DemoApp::backdrop` 显式声明，仅本页返回）：
/// 全视口 `zstack` + 4 块大圆角色块（蓝 / 紫 / 橙 / 青，明暗两套透明度）。渲染在 page 层
/// ——所有玻璃面板与停靠侧栏之下，供 8 个 `GlassSurfaceRole` 面板做模糊 / 着色 / 折射取样。
///
/// 位置与尺寸按视口比例给出：`offset` 相对 ZStack 中心（`frame(w, h)` 先居中再偏移），
/// 因此 `(cx, cy)` 是该色块中心相对视口中心的偏移比例（-0.5..0.5）。
pub fn materials_backdrop(dark: bool, vw: f32, vh: f32) -> Element {
    let (w, h) = (vw.max(1.0), vh.max(1.0));
    let blob = |fw: f32, fh: f32, cx: f32, cy: f32, r: f32, color: ColorF| -> Element {
        rectangle().frame(w * fw, h * fh).radius(h * r).fg(color).offset(w * cx, h * cy)
    };
    let a = |light: f32, dark_a: f32| if dark { dark_a } else { light };
    zstack(vec![
        // 蓝：右上大片
        blob(0.66, 0.82, 0.35, -0.37, 0.40, ColorF::rgba(0.23, 0.48, 0.98, a(0.18, 0.30))),
        // 紫：左下
        blob(0.62, 0.66, -0.35, 0.35, 0.32, ColorF::rgba(0.50, 0.36, 0.95, a(0.15, 0.26))),
        // 橙：右下
        blob(0.34, 0.52, 0.27, 0.18, 0.24, ColorF::rgba(0.97, 0.56, 0.40, a(0.14, 0.22))),
        // 青：左上
        blob(0.26, 0.30, -0.19, -0.25, 0.15, ColorF::rgba(0.20, 0.82, 0.72, a(0.10, 0.18))),
    ])
    .key("materials-backdrop")
}

pub fn materials_page(app: &DemoApp, cx: &mut Cx) -> Element {
    // ---- 读状态 ----
    let dark = cx.dark();
    let muted_c = muted(dark);
    let radius = app.radius.get().clamp(4.0, 24.0);
    let show_subtitle = app.show_subtitle.get();
    let tint = app.sample_tint.get().clamp(0.0, 1.0);
    let preview_toggle = app.preview_toggle.get();

    let tb = titlebar(cx, Page::Materials.title(), vec![text("8 种 GlassSurfaceRole 同台对比 · tint / 深色外观 / 节点级 .dark(true)").font_size(11.0).fg(muted_c)]);

    let header = page_header(dark, show_subtitle, "材质与光学", Page::Materials.subtitle(), vec![badge(format!("tint {}", data::percent(tint))).tint(ACCENT)]);

    // =================================================================================
    // 1) 彩色背景舞台：rectangle().fill() + 圆角色块 backdrop + 8 个角色的 panel
    // =================================================================================
    let stage_base = rectangle().fill().fg(if dark { ColorF::from_hex(0x151A26) } else { ColorF::from_hex(0xDCE9FA) }).radius(22.0);

    // 圆角色块：`.frame(w, w).radius(w / 2)` = 圆形；offset 相对 ZStack 中心；zstack.clip(true) 裁掉出界部分
    let blob = |size: f32, color: ColorF, x: f32, y: f32| -> Element { rectangle().frame(size, size).radius(size / 2.0).fg(color).offset(x, y) };
    let warm = ColorF::from_hex(0xFF9A62).with_alpha(if dark { 0.78 } else { 0.95 });
    let cool = ColorF::from_hex(0x4C8DFF).with_alpha(if dark { 0.82 } else { 0.86 });
    let violet = ColorF::from_hex(0x9B6BFF).with_alpha(if dark { 0.75 } else { 0.82 });
    let aqua = ColorF::from_hex(0x22C7B8).with_alpha(if dark { 0.75 } else { 0.86 });
    let rose = ColorF::from_hex(0xFF6B9A).with_alpha(if dark { 0.75 } else { 0.84 });

    // 单个角色样本卡：名字 + 观察点 + `GlassSurfaceRole::X` 说明；`.role(role)` 决定模糊 / 着色 / 圆角。
    let role_panel = |name: &str, role: GlassSurfaceRole, note: &str| -> Element {
        panel(
            vstack(vec![
                hstack(vec![text(name.to_string()).font_size(12.0).font_weight(FontWeight::SemiBold), spacer(), text(note.to_string()).font_size(10.0).fg(muted_c)]).align(Align::Center),
                text(format!("GlassSurfaceRole::{name}")).font_size(9.8).fg(muted_c).truncate(true),
            ])
            .spacing(2.0),
        )
        .role(role)
        .radius(12.0)
        .padding(10.0)
        .height(62.0)
        .flex(1.0)
    };

    let role_row_1 = hstack(vec![
        role_panel("Sidebar", GlassSurfaceRole::Sidebar, "贴边侧栏 · 高浓"),
        role_panel("Popover", GlassSurfaceRole::Popover, "气泡 / 浮层 · 中等"),
        role_panel("ContextMenu", GlassSurfaceRole::ContextMenu, "菜单 · 保留模糊"),
        role_panel("Toolbar", GlassSurfaceRole::Toolbar, "工具栏 · 轻透"),
    ])
    .spacing(10.0)
    .align(Align::Stretch);
    let role_row_2 = hstack(vec![
        role_panel("Chrome", GlassSurfaceRole::Chrome, "控件 / 胶囊 · 最轻"),
        role_panel("Toast", GlassSurfaceRole::Toast, "通知条 · 轻量"),
        role_panel("Modal", GlassSurfaceRole::Modal, "Sheet / Alert · 最浓"),
        role_panel("Inspector", GlassSurfaceRole::Inspector, "检查器 · 高可读"),
    ])
    .spacing(10.0)
    .align(Align::Stretch);

    let ink = if dark { ColorF::rgba(1.0, 1.0, 1.0, 0.94) } else { ColorF::rgba(0.09, 0.11, 0.17, 0.92) };
    let stage_header = hstack(vec![
        hstack(vec![icon(Icon::Sparkle).icon_size(15.0).fg(ink)]).padding(2.0).key("mat-stage-icon"),
        text("彩色背景舞台 · 8 种 GlassSurfaceRole 同台对比").font_size(13.5).font_weight(FontWeight::SemiBold).fg(ink),
        spacer(),
        text("玻璃实时采样身后的暖 / 冷色块 → 模糊 + tint + rim").font_size(10.5).fg(ink.with_alpha(0.72)),
    ])
    .spacing(8.0)
    .align(Align::Center);

    // ZStack：底板 + 5 个色块 + 内容层（.fill().padding(16) 铺满舞台内缘）；.clip(true) 把色块裁在舞台矩形内
    let stage = zstack(vec![
        stage_base,
        blob(236.0, warm, -345.0, 0.0),
        blob(224.0, cool, 342.0, -4.0),
        blob(150.0, violet, 60.0, 12.0),
        blob(150.0, aqua, -118.0, -10.0),
        blob(136.0, rose, 205.0, 26.0),
        vstack(vec![stage_header, role_row_1, role_row_2]).spacing(10.0).main_align(Align::Center).fill().padding(16.0),
    ])
    .align(Align::Center)
    .height(212.0)
    .clip(true)
    .key("mat-stage");

    // =================================================================================
    // 2) 三列：实时调节 / 当前示例（tint 实时生效）/ 节点级 .dark(true) 岛
    // =================================================================================

    // ---- 2a. 实时调节：tint 滑块 + 深色外观开关（绑定 theme → body 同步 cx.set_dark） ----
    let control = panel(
        vstack(vec![
            hstack(vec![icon(Icon::Sliders).icon_size(15.0).fg(ACCENT), text("实时调节").font_size(14.5).font_weight(FontWeight::SemiBold), spacer()]).spacing(8.0).align(Align::Center),
            // slider 的 .label 自带「标题 + 数值」行；拖动直接写 sample_tint State
            slider(app.sample_tint.clone()).label("示例浓度 tint").key("mat-tint"),
            text("拖动滑块：本页「当前示例」面板的 .tint(..) 与概览「材质浓度」统计卡同步变化。").font_size(10.5).fg(muted_c).wrap(true),
            divider(),
            labeled_row(dark, "深色外观", "toggle 绑定 theme State → body 里调用 cx.set_dark(bool)，与设置页 segmented 同一数据源", toggle(app.dark_binding()).key("mat-dark")),
            divider(),
            hstack(vec![text(format!("当前全局外观：{}", if dark { "深色" } else { "浅色" })).font_size(11.5), spacer(), badge(if dark { "DARK" } else { "LIGHT" }).tint(if dark { PURPLE } else { ACCENT })])
                .align(Align::Center),
            text("节点级 .dark(true) 岛始终按深色解析，不受全局外观影响（见右侧卡片）。").font_size(10.5).fg(muted_c).wrap(true),
        ])
        .spacing(10.0),
    )
    .key("mat-control")
    .radius(radius)
    .padding(15.0)
    .flex(1.0);

    // ---- 2b. 当前示例：panel(...).tint(accent × 浓度) —— 滑块拖动时着色实时变浓 / 变淡 ----
    let tint_strength = 0.10 + 0.55 * tint;
    let sample = panel(
        vstack(vec![
            hstack(vec![
                icon(Icon::Sparkle).icon_size(15.0).fg(ACCENT),
                text("当前示例 · Popover").font_size(14.5).font_weight(FontWeight::SemiBold),
                spacer(),
                badge(format!("tint {}", data::percent(tint))).tint(ACCENT),
            ])
            .spacing(6.0)
            .align(Align::Center),
            text(format!("panel(...).tint(accent × {tint_strength:.2})：tint 会替换角色解析出的着色，浓度越大底色越实、背景透出越少。")).font_size(10.5).fg(muted_c).wrap(true),
            divider(),
            hstack(vec![
                icon(Icon::Info).icon_size(13.0).fg(muted_c),
                text(format!("预览开关：{}", if preview_toggle { "开" } else { "关" })).font_size(11.5).flex(1.0).truncate(true),
                toggle(app.preview_toggle.clone()).key("mat-preview"),
            ])
            .spacing(8.0)
            .align(Align::Center),
            hstack(vec![button("Glass 按钮").key("mat-btn-glass"), button("Prominent").style(GlassButtonStyle::Prominent).key("mat-btn-prom"), spacer()]).spacing(8.0).align(Align::Center),
            text(format!("圆角跟随设置页：{radius:.0} dp（当前示例与统计卡同步）")).font_size(10.5).fg(muted_c).truncate(true),
        ])
        .spacing(10.0),
    )
    .key("mat-sample")
    .role(GlassSurfaceRole::Popover)
    .radius(radius)
    .padding(15.0)
    .tint(ACCENT.with_alpha(tint_strength))
    .flex(1.0);

    // ---- 2c. 节点级 .dark(true) 岛：浅色页面里的深色材质卡（内部控件一律用深色主题解析） ----
    let island_muted = muted(true);
    let island = panel(
        vstack(vec![
            hstack(vec![icon(Icon::Moon).icon_size(15.0).fg(ColorF::from_hex(0xA78BFA)), text("节点级 .dark(true) 岛").font_size(14.5).font_weight(FontWeight::SemiBold), spacer(), badge("dark").tint(PURPLE)])
                .spacing(8.0)
                .align(Align::Center),
            text("浅色页面里的深色材质卡：Panel / 文字 / 按钮 / 输入框 / 开关全部按局部 is_dark 重新解析；嵌套 .dark(false) 可以再切回浅色。").font_size(10.5).fg(island_muted).wrap(true),
            divider(),
            hstack(vec![
                button("Prominent").style(GlassButtonStyle::Prominent).key("island-btn-prominent"),
                button("Glass").key("island-btn-glass"),
                icon_button(Icon::Star).prominent(true).key("island-icon-btn"),
                spacer(),
            ])
            .spacing(8.0)
            .align(Align::Center),
            text_field(app.island_field.clone()).key("island-field").placeholder("深色岛里的输入框"),
            hstack(vec![text("岛内开关").font_size(12.0), spacer(), toggle(app.island_toggle.clone()).key("island-toggle")]).align(Align::Center),
            // 嵌套 .dark(false)：在深色岛内部再切回浅色材质
            hstack(vec![text("嵌套 .dark(false)：").font_size(10.5).fg(island_muted), button("浅色按钮").key("island-light-btn"), spacer()]).spacing(6.0).align(Align::Center).dark(false),
        ])
        .spacing(10.0),
    )
    .key("mat-island")
    .role(GlassSurfaceRole::Popover)
    .radius(radius.max(14.0))
    .padding(15.0)
    .dark(true)
    .flex(1.0);

    // HStack align(Stretch)：三列卡片等高
    let controls_row = hstack(vec![control, sample, island]).spacing(14.0).align(Align::Stretch);

    // =================================================================================
    // 3) 观察点：blur / tint / rim 三段说明
    // =================================================================================
    let observation = |title: &str, body: &str, color: ColorF| -> Element {
        hstack(vec![
            hstack(vec![rectangle().frame(8.0, 8.0).radius(4.0).fg(color), text(title.to_string()).font_size(12.0).font_weight(FontWeight::SemiBold)]).spacing(6.0).align(Align::Center).width(104.0),
            text(body.to_string()).font_size(11.0).fg(muted_c).flex(1.0).wrap(true),
        ])
        .spacing(8.0)
        .align(Align::Center)
    };

    let notes = panel(
        vstack(vec![
            hstack(vec![
                icon(Icon::Info).icon_size(15.0).fg(ACCENT),
                text("观察点 · blur / tint / rim").font_size(14.5).font_weight(FontWeight::SemiBold),
                spacer(),
                text("AppleGlass-17 · 同一套光学模型").font_size(10.5).fg(muted_c),
            ])
            .spacing(8.0)
            .align(Align::Center),
            // 三行观察点：每行「彩色圆点 + 标题（固定宽对齐）+ 说明（占满剩余宽度）」
            vstack(vec![
                observation("blur 模糊", "GlassSurfaceRole 决定模糊半径区间：Chrome 最轻（0–5 dp），Sidebar / Modal / Inspector 最浓（10–22 dp）；角色越「靠近用户」，背景越柔。", ACCENT),
                observation("tint 着色", "拖动 tint 滑块：低浓度时几乎只剩模糊与高光，高浓度时 accent 着色盖住背景；实际浓度由主题按明暗与角色解析。", PURPLE),
                observation("rim 边缘", "玻璃边缘高光与内侧阴影来自同一套光学模型：在彩色舞台的暖 / 冷交界处最容易看到折射边与描边高光。", GREEN),
            ])
            .spacing(7.0),
            divider(),
            text("说明：--shot 截图与无实时镜头时，停靠侧栏使用 macOS 实底回退（#ECEEF2 / #15161A）；交互窗口里由宿主实时透镜叠加 75–85% 浓 veil。").font_size(10.5).fg(muted_c).wrap(true),
        ])
        .spacing(10.0),
    )
    .key("mat-notes")
    .radius(radius)
    .padding(15.0);

    let content = vstack(vec![header, stage, controls_row, notes]).padding(18.0).spacing(12.0);

    page_scroll(tb, "materials", content)
}
