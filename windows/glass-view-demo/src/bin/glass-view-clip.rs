//! R8 clip / press-overdraw verification scene.
//!
//! Every control in this scene sits **flush against a container edge** (a card with zero
//! padding, or the first row / panel of a `scroll_view`). Pressing one makes it swell
//! (`PressFeedback` 1.085) and cast its glass shadow beyond its layout rect; before the
//! R8 clip fix those pixels were sliced off by the container / scroll clip.
//!
//! Region map (all keys are stable for `GLASS_VIEW_DUMP=1`):
//! - `edge-card-btn`  — prominent button filling a zero-padding card exactly (A).
//! - `edge-card-icon` — circular icon button flush with the card's right edge (B).
//! - `scroll-row-0`   — glass button row flush with the top edge of a scroll viewport (C).
//! - `scroll-panel-0` — floating glass panel (with shadow) at the top of a scroll viewport (D).
//!
//! Reproduce a pressed capture (coordinates in dp, printed by `GLASS_VIEW_DUMP=1`):
//!
//! ```text
//! cargo run -p glass-view-demo --bin glass-view-clip -- --shot clip.png --press <x,y>
//! cargo run -p glass-view-demo --bin glass-view-clip -- --shot clip-dark.png --dark --press <x,y>
//! ```
//!
//! `--press x,y` (host flag) performs pointer-move + pointer-down without release and
//! settles the springs, so the capture shows the held press swell.

use glass_view::host::{launch, AppOptions};
use glass_view::prelude::*;

fn muted(dark: bool) -> ColorF {
    if dark {
        ColorF::rgba(0.66, 0.69, 0.76, 0.92)
    } else {
        ColorF::rgba(0.38, 0.41, 0.48, 0.92)
    }
}

struct ClipApp {
    edge_clicks: State<i32>,
    scroll_clicks: State<i32>,
}

impl App for ClipApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self {
            edge_clicks: _cx.use_state(|| 0),
            scroll_clicks: _cx.use_state(|| 0),
        }
    }

    fn body(&mut self, cx: &mut Cx) -> Element {
        let dark = cx.dark();
        let muted_c = muted(dark);
        let edge_clicks = self.edge_clicks.clone();
        let edge_clicks2 = self.edge_clicks.clone();
        let scroll_clicks = self.scroll_clicks.clone();
        let edge_n = self.edge_clicks.get();
        let scroll_n = self.scroll_clicks.get();

        // ---- A: button that fills a zero-padding card exactly -------------------------
        let region_a = card(
            hstack(vec![
                button("A · 贴卡片四边（按下放大 1.085）")
                    .icon(Icon::Sparkle)
                    .leading(true)
                    .style(GlassButtonStyle::Prominent)
                    .key("edge-card-btn")
                    .height(56.0)
                    .flex(1.0)
                    .on_click({
                        let c = edge_clicks.clone();
                        move || c.update(|v| *v += 1)
                    }),
            ]),
        )
        .key("region-a")
        .padding(0.0)
        .radius(18.0)
        .frame(420.0, 56.0);

        // ---- B: icon button flush with the card's right edge --------------------------
        let region_b = card(
            hstack(vec![
                text("B · 图标按钮贴右边").font_size(15.0).font_weight(FontWeight::Medium).fg(muted_c),
                spacer(),
                icon_button(Icon::Star)
                    .key("edge-card-icon")
                    .prominent(true)
                    .on_click({
                        let c = edge_clicks2.clone();
                        move || c.update(|v| *v += 1)
                    }),
            ])
            .padding(0.0)
            .align(Align::Center),
        )
        .key("region-b")
        .padding(0.0)
        .radius(18.0)
        .frame(420.0, 54.0);

        // ---- C: scroll viewport whose first row is flush with the viewport top --------
        let rows: Vec<Element> = (0..5)
            .map(|i| {
                let click = scroll_clicks.clone();
                button(format!("C · 滚动列表行 {i}（首行贴视口顶边）"))
                    .icon(if i == 0 { Icon::BookOpen } else { Icon::Folder })
                    .leading(true)
                    .style(GlassButtonStyle::Glass)
                    .key(format!("scroll-row-{i}"))
                    .height(48.0)
                    .flex(1.0)
                    .on_click(move || click.update(|v| *v += 1))
            })
            .collect();
        let region_c = card(
            scroll_view(vstack(rows).spacing(0.0).key("clip-list"))
                .key("clip-scroll")
                .height(150.0),
        )
        .key("region-c")
        .padding(0.0)
        .radius(18.0)
        .frame(420.0, 150.0);

        // ---- D: shadowed glass panel flush with the top of a scroll viewport ----------
        let panels: Vec<Element> = (0..3)
            .map(|i| {
                glass_panel(
                    hstack(vec![
                        icon(if i == 0 { Icon::Layers } else { Icon::Wallet }).icon_size(IconScale::inline_dp()).fg(muted_c),
                        text(format!("D · 悬浮玻璃面板 {i}（阴影外扩不裁剪）")).font_size(14.0).font_weight(FontWeight::Medium),
                    ])
                    .spacing(8.0)
                    .align(Align::Center)
                    .padding(14.0),
                )
                .key(format!("scroll-panel-{i}"))
                .frame(358.0, 56.0)
            })
            .collect();
        let region_d = card(
            scroll_view(
                vstack(panels)
                    .spacing(14.0)
                    .padding(16.0)
                    .key("clip-panel-list"),
            )
            .key("clip-panel-scroll")
            .height(118.0),
        )
        .key("region-d")
        .padding(0.0)
        .radius(18.0)
        .frame(420.0, 118.0);

        // ---- layout ----------------------------------------------------------------
        vstack(vec![
            vstack(vec![
                text("R8 · 容器边界按压 / 阴影裁剪验证").font_size(TypeScale::title2_dp()).font_weight(FontWeight::Bold),
                text("每个控件都贴容器边缘：卡片零内距或滚动视口首行/首个面板。按住它（--press x,y）时，放大与阴影应完整越出容器边界。")
                    .font_size(13.0)
                    .fg(muted_c)
                    .wrap(true),
                text(format!("点击计数：卡片贴边 {edge_n} · 滚动行 {scroll_n}"))
                    .font_size(13.0)
                    .fg(muted_c),
            ])
            .spacing(4.0),
            hstack(vec![
                vstack(vec![
                    text("A / B · 卡片边界").font_size(13.0).font_weight(FontWeight::SemiBold).fg(muted_c),
                    region_a,
                    region_b,
                ])
                .spacing(10.0),
                vstack(vec![
                    text("C / D · 滚动视口边界").font_size(13.0).font_weight(FontWeight::SemiBold).fg(muted_c),
                    region_c,
                    region_d,
                ])
                .spacing(10.0),
            ])
            .spacing(28.0)
            .align(Align::Start),
        ])
        .padding(24.0)
        .spacing(18.0)
        .key("clip-root")
    }
}

fn main() {
    launch::<ClipApp>(AppOptions {
        title: "GlassUI Clip / Press Check".into(),
        width: 960.0,
        height: 560.0,
        min_width: 720.0,
        min_height: 480.0,
        ..Default::default()
    });
}
