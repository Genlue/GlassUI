//! Showcase & headless verification app for Windows P2 features:
//! - A1: HStack flex(1) 2-pass wrapped height re-measure (zero sibling overlap)
//! - A2: VStack Align::Start preserving compact buttons while expanding divider / .fill() / spacer rows
//! - A4/A5: .on_right_click / .menu_aligned(Align::End) + selectable_list / list_row
//! - B1: chart_palette + bar_chart / area_chart / donut_chart axes, X labels, legends, hover readout
//! - C1: grid(columns, ..), wrap(..), and bounded scroll_view

use glass_view::host::{launch, AppOptions};
use glass_view::prelude::*;

const MUTED: ColorF = ColorF::rgba(0.45, 0.48, 0.54, 0.95);

struct P2ShowcaseApp {
    selected_item: State<usize>,
    menu_open: State<bool>,
    status: State<String>,
}

impl App for P2ShowcaseApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            selected_item: cx.use_state(|| 1usize),
            menu_open: cx.use_state(|| false),
            status: cx.use_state(|| "右键列表项或点击右侧菜单按钮".to_string()),
        }
    }

    fn body(&mut self, cx: &mut Cx) -> Element {
        let dark = cx.dark();
        let accent = ColorF::from_hex(0x007AFF);
        let palette = chart_palette(accent, None);
        let menu_open = self.menu_open.get();
        let dismiss = self.menu_open.clone();
        let open_btn = self.menu_open.clone();
        let open_rc = self.menu_open.clone();
        let status_dup = self.status.clone();
        let status_del = self.status.clone();

        let menu_items = vec![
            MenuItem::new("设为当前项目")
                .icon(Icon::Check)
                .selected(true)
                .shortcut("Enter"),
            MenuItem::new("复制配置")
                .icon(Icon::Copy)
                .shortcut("Ctrl+D")
                .on_select(move || status_dup.set("已复制配置".to_string())),
            MenuItem::separator(),
            MenuItem::new("归档移除")
                .icon(Icon::Trash)
                .on_select(move || status_del.set("已归档移除".to_string())),
        ];

        let projects = [
            ("液态玻璃光学管线", "AGSL + DirectComposition"),
            ("SwiftUI 27 声明式布局", "HStack 二阶段折行与 Grid/Wrap"),
            ("数据可视化与交互", "轴刻度 · 图例 · Hover 提示"),
            ("跨端设计 Token 同步", "sync_glass_tokens.py 校验"),
        ];

        let header = top_bar(
            "GlassUI Windows P2 验收台",
            vec![badge("P2 全量")],
            vec![
                icon_button(Icon::Ellipsis)
                    .key("more-menu")
                    .on_click(move || open_btn.set(!menu_open))
                    .menu_aligned(menu_open, Align::End, &menu_items, move || dismiss.set(false)),
            ],
        );

        // Left column: A1 (flex wrap), A2 (Align::Start), A4/A5 (selectable_list + right-click)
        let left_col = vstack(vec![
            card(
                vstack(vec![
                    text("A1 / A2 布局回归验证")
                        .font_size(18.0)
                        .font_weight(FontWeight::Bold),
                    hstack(vec![
                        text("超长说明文本在 flex(1.0) 收缩到剩余宽度后会自动进行二阶段折行高度重测，彻底避免与下方分割线或紧凑按钮重叠。")
                            .font_size(13.0)
                            .fg(MUTED)
                            .wrap(true)
                            .flex(1.0),
                        badge("无重叠"),
                    ])
                    .spacing(10.0)
                    .align(Align::Start),
                    divider(),
                    hstack(vec![
                        text("含 spacer 的行在 Align::Start 下自动撑满").font_size(13.0),
                        spacer(),
                        text("右对齐状态").font_size(12.0).fg(MUTED),
                    ]),
                    button("紧凑按钮保留固有宽").key("compact-btn"),
                    button("显式 .fill() 按钮撑满整行").fill(),
                ])
                .align(Align::Start)
                .spacing(10.0),
            ),
            card(
                vstack(vec![
                    hstack(vec![
                        text("A4 / A5 声明式列表与右键菜单")
                            .font_size(18.0)
                            .font_weight(FontWeight::Bold),
                        spacer(),
                        text(self.status.get()).font_size(12.0).fg(MUTED),
                    ]),
                    selectable_list(
                        &projects,
                        self.selected_item.clone(),
                        |(title, _)| format!("proj-{title}"),
                        |(title, sub), sel| {
                            hstack(vec![
                                vstack(vec![
                                    text(*title)
                                        .font_size(14.0)
                                        .font_weight(if sel { FontWeight::SemiBold } else { FontWeight::Medium }),
                                    text(*sub).font_size(12.0).fg(MUTED),
                                ])
                                .spacing(2.0)
                                .align(Align::Start)
                                .flex(1.0),
                                optional(sel.then(|| icon(Icon::Check).icon_size(16.0).fg(accent))),
                            ])
                            .align(Align::Center)
                        },
                    )
                    .key("proj-list")
                    .on_right_click(move || open_rc.set(true)),
                ])
                .spacing(10.0),
            ),
        ])
        .spacing(12.0)
        .flex(1.0);

        // Right column: B1 (Charts + palette) & C1 (Grid + Wrap)
        let swatches: Vec<Element> = palette
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                hstack(vec![
                    rectangle().width(12.0).height(12.0).radius(6.0).fg(c),
                    text(format!("色板 {}", i + 1)).font_size(12.0),
                ])
                .spacing(6.0)
                .padding(6.0)
                .background(
                    if dark {
                        ColorF::rgba(1.0, 1.0, 1.0, 0.06)
                    } else {
                        ColorF::rgba(0.0, 0.0, 0.0, 0.04)
                    },
                    8.0,
                )
            })
            .collect();

        let grid_cards: Vec<Element> = [
            ("帧率稳定", "120 Hz"),
            ("模糊路径", "AGSL / D3D"),
            ("单测覆盖", "双端全绿"),
        ]
        .iter()
        .map(|(k, v)| {
            vstack(vec![
                text(*k).font_size(12.0).fg(MUTED),
                text(*v).font_size(16.0).font_weight(FontWeight::Bold),
            ])
            .spacing(4.0)
            .padding(10.0)
            .background(
                if dark {
                    ColorF::rgba(1.0, 1.0, 1.0, 0.06)
                } else {
                    ColorF::rgba(0.0, 0.0, 0.0, 0.04)
                },
                10.0,
            )
        })
        .collect();

        let right_col = vstack(vec![
            card(
                vstack(vec![
                    text("B1 图表增强（刻度 · X轴 · 图例 · Hover）")
                        .font_size(18.0)
                        .font_weight(FontWeight::Bold),
                    bar_chart(&[24.0, 42.0, 31.0, 58.0, 49.0, 66.0])
                        .key("p2-bar")
                        .height(145.0)
                        .chart_axes(true)
                        .x_labels(&["1月", "2月", "3月", "4月", "5月", "6月"])
                        .chart_legend(&["月度吞吐"])
                        .chart_unit("k"),
                    hstack(vec![
                        area_chart(&[18.0, 26.0, 22.0, 38.0, 34.0, 52.0])
                            .key("p2-area")
                            .height(126.0)
                            .chart_axes(true)
                            .x_labels(&["周一", "周二", "周三", "周四", "周五", "周六"])
                            .flex(1.0),
                        donut_chart(&[42.0, 28.0, 18.0, 12.0])
                            .key("p2-donut")
                            .width(215.0)
                            .height(110.0)
                            .chart_legend(&["玻璃", "布局", "交互", "图标"]),
                    ])
                    .spacing(12.0)
                    .align(Align::Center),
                ])
                .spacing(10.0),
            ),
            card(
                vstack(vec![
                    text("C1 Grid 与 Wrap 流式容器")
                        .font_size(18.0)
                        .font_weight(FontWeight::Bold),
                    grid(3, grid_cards).spacing(8.0),
                    wrap(swatches).spacing(6.0),
                ])
                .spacing(10.0),
            ),
        ])
        .spacing(12.0)
        .flex(1.15);

        vstack(vec![
            header,
            scroll_view(
                hstack(vec![left_col, right_col])
                    .spacing(14.0)
                    .align(Align::Start)
                    .padding(14.0),
            )
            .flex(1.0),
        ])
        .spacing(0.0)
    }
}

fn main() {
    launch::<P2ShowcaseApp>(AppOptions {
        title: "GlassUI Windows P2 验收".to_string(),
        width: 1120.0,
        height: 760.0,
        ..AppOptions::default()
    });
}
