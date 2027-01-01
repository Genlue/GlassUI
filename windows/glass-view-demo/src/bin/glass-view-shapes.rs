//! Shapes showcase for the declarative runtime: solid `rectangle()`, `divider()`,
//! `badge()`, `.background(color, radius)`, `.badge(..)` / `.badge_dot()` overlays and a
//! `scroll_view` whose overflowing rows are visually clipped to the viewport (raw content
//! *and* glass controls).
//!
//! CLI (same host flags as `glass-view-demo`):
//!   cargo run -p glass-view-demo --bin glass-view-shapes -- --shot ..\glass-view-shapes.png
//!   cargo run -p glass-view-demo --bin glass-view-shapes -- --dark --shot ..\glass-view-shapes-dark.png

use glass_view::host::{launch, AppOptions};
use glass_view::prelude::*;

const ACCENT: ColorF = ColorF::from_hex(0x4C8DFF);
const MUTED: ColorF = ColorF::rgba(0.42, 0.45, 0.52, 0.95);

struct ShapesApp {
    selected: State<usize>,
    toggles: Vec<State<bool>>,
}

impl App for ShapesApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            selected: cx.use_state(|| 2usize),
            toggles: (0..8).map(|i| cx.use_state(|| i % 2 == 0)).collect(),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let selected = self.selected.get();

        // ---- left: folder-like list using rectangle() rows, divider(), badges ----
        let folder_rows: Vec<Element> = ["收件箱", "已发送", "草稿箱", "星标", "废纸篓"]
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let sel = selected == i;
                let sel_state = self.selected.clone();
                let bg = if sel {
                    ACCENT.with_alpha(0.22)
                } else {
                    ColorF::rgba(0.0, 0.0, 0.0, 0.0)
                };
                let label_color = if sel { ACCENT } else { ColorF::rgba(0.12, 0.13, 0.16, 0.95) };
                zstack(vec![
                    // Solid highlight bar behind the row (raw Direct2D, no glass pass).
                    rectangle()
                        .key(format!("row-bg-{i}"))
                        .fill()
                        .fg(bg)
                        .radius(9.0)
                        .on_click({
                            let s = sel_state.clone();
                            move || s.set(i)
                        }),
                    hstack(vec![
                        rectangle()
                            .frame(8.0, 8.0)
                            .radius(4.0)
                            .fg(if sel { ACCENT } else { MUTED.with_alpha(0.55) }),
                        text(name.to_string()).font_size(16.0).fg(label_color),
                        spacer(),
                        if *name == "收件箱" {
                            badge("12")
                        } else if *name == "草稿箱" {
                            badge("3")
                        } else {
                            rectangle().frame(0.0, 0.0)
                        },
                    ])
                    .align(Align::Center)
                    .spacing(8.0)
                    .padding(8.0),
                ])
                .key(format!("folder-{i}"))
                .height(32.0)
            })
            .collect();

        // Long list inside a scroll_view: 24 rows × 36dp in a ~250dp viewport -> clipped.
        let mail_rows: Vec<Element> = (0..24)
            .map(|i| {
                let unread = i % 3 == 0;
                hstack(vec![
                    rectangle()
                        .frame(8.0, 8.0)
                        .radius(4.0)
                        .fg(if unread { ACCENT } else { ColorF::rgba(0.0, 0.0, 0.0, 0.0) }),
                    vstack(vec![
                        text(format!("发件人 {}", i + 1)).font_size(15.0).font_weight(FontWeight::SemiBold),
                        text(format!("第 {} 封邮件 · 这一行会随列表一起被滚动视口裁剪", i + 1))
                            .font_size(13.0)
                            .fg(MUTED)
                            .truncate(true),
                    ])
                    .spacing(1.0)
                    .align(Align::Start)
                    .flex(1.0),
                    badge(if i % 3 == 0 { "2" } else { "1" }),
                ])
                .key(format!("mail-{i}"))
                .height(34.0)
                .spacing(8.0)
                .align(Align::Center)
                .padding(6.0)
                .background(
                    if i % 2 == 0 {
                        ColorF::rgba(0.30, 0.45, 0.85, 0.07)
                    } else {
                        ColorF::rgba(0.0, 0.0, 0.0, 0.0)
                    },
                    10.0,
                )
            })
            .collect();

        let left = card(
            vstack(vec![
                hstack(vec![
                    text("邮件文件夹").font_size(22.0).font_weight(FontWeight::Bold),
                    spacer(),
                    badge("12"),
                ])
                .align(Align::Center),
                vstack(folder_rows).spacing(3.0),
                divider(),
                text("scroll_view 裁剪（24 行，仅视口内可见）")
                    .font_size(13.0)
                    .fg(MUTED),
                scroll_view(vstack(mail_rows).spacing(3.0))
                    .key("mail-scroll")
                    .flex(1.0),
            ])
            .spacing(9.0),
        )
        .key("sidebar")
        .role(GlassSurfaceRole::Sidebar)
        .padding(14.0)
        .width(318.0);

        // ---- right: swatches, badges, background, scrim, clipped glass control ----
        let swatches = hstack(vec![
            rectangle().frame(56.0, 34.0).radius(10.0).fg(ACCENT),
            rectangle()
                .frame(56.0, 34.0)
                .radius(10.0)
                .fg(ColorF::rgba(0.98, 0.62, 0.25, 0.92))
                .border(ColorF::rgba(0.6, 0.25, 0.0, 0.9), 2.0),
            rectangle().frame(34.0, 34.0).radius(17.0).fg(ColorF::from_hex(0x22C55E)),
            rectangle().frame(56.0, 12.0).radius(6.0).fg(ColorF::rgba(0.55, 0.36, 0.95, 0.85)),
            rectangle()
                .frame(56.0, 34.0)
                .radius(6.0)
                .fg(ColorF::rgba(0.0, 0.0, 0.0, 0.0))
                .border(ACCENT, 1.5),
        ])
        .spacing(10.0)
        .align(Align::Center);

        let badge_line = hstack(vec![
            icon(Icon::Layers).icon_size(24.0).fg(ACCENT),
            icon(Icon::Star).icon_size(24.0).fg(ColorF::from_hex(0xF59E0B)).badge("3"),
            icon(Icon::Search).icon_size(24.0).badge_dot(),
            button("带徽标按钮").badge("99+"),
            icon_button(Icon::More).badge_dot(),
            text("background(color, radius) 高亮块")
                .font_size(15.0)
                .padding(8.0)
                .background(ACCENT.with_alpha(0.16), 8.0)
                .background_stroke(ACCENT.with_alpha(0.45), 1.0),
            badge("7"),
            badge("120"),
            badge("9").fg(ColorF::rgba(0.45, 0.47, 0.53, 0.92)),
        ])
        .spacing(12.0)
        .align(Align::Center);

        // Clipped glass controls: glass buttons/toggles inside a scroll_view must also be
        // scissored at the viewport edge (not only the raw text around them).
        let glass_rows: Vec<Element> = (0..8)
            .map(|i| {
                hstack(vec![
                    button(format!("玻璃按钮 {}", i + 1))
                        .style(if i % 2 == 0 {
                            GlassButtonStyle::Glass
                        } else {
                            GlassButtonStyle::Bordered
                        }),
                    toggle(self.toggles[i].clone()),
                    spacer(),
                    badge(format!("{}", i + 1)),
                ])
                .align(Align::Center)
                .spacing(8.0)
                .height(38.0)
            })
            .collect();

        let scrim_demo = zstack(vec![
            vstack(vec![
                text("rectangle() 作为 scrim 遮罩").font_size(16.0).font_weight(FontWeight::Medium),
                text("下面一层是纯色 rectangle().fill().fg(rgba(0,0,0,0.35))，无需 Panel")
                    .font_size(13.0)
                    .fg(MUTED)
                    .wrap(true),
            ])
            .spacing(4.0)
            .padding(14.0)
            .align(Align::Start),
            rectangle().fill().fg(ColorF::rgba(0.05, 0.08, 0.16, 0.30)).radius(12.0),
            zstack(vec![text("遮罩层上的卡片内容").font_size(15.0).font_weight(FontWeight::Medium)])
                .padding(10.0)
                .background(ColorF::rgba(1.0, 1.0, 1.0, 0.92), 10.0)
                .align(Align::Center),
        ])
        .frame(440.0, 96.0);

        let right = card(
            vstack(vec![
                text("rectangle / divider / badge / background")
                    .font_size(22.0)
                    .font_weight(FontWeight::Bold),
                text("全部为 raw Direct2D 纯色绘制：不触发玻璃模糊、无阴影，随 opacity / offset / scale / animation / transition 与裁剪链生效")
                    .font_size(14.0)
                    .fg(MUTED)
                    .wrap(true),
                swatches,
                divider().thickness(1.0),
                badge_line,
                divider(),
                scrim_demo,
                text("scroll_view 内的玻璃控件同样被裁剪到视口")
                    .font_size(13.0)
                    .fg(MUTED),
                scroll_view(vstack(glass_rows).spacing(4.0))
                    .key("glass-scroll")
                    .frame(440.0, 118.0),
            ])
            .spacing(10.0)
            .align(Align::Start),
        )
        .key("main-panel")
        .padding(18.0)
        .flex(1.0);

        hstack(vec![left, right])
            .padding(20.0)
            .spacing(16.0)
            .align(Align::Stretch)
    }
}

fn main() {
    launch::<ShapesApp>(AppOptions {
        title: "GlassUI · Shapes / Clipping".into(),
        width: 1010.0,
        height: 690.0,
        min_width: 820.0,
        min_height: 560.0,
        dark: false,
        ..Default::default()
    });
}
