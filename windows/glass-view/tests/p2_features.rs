//! Regression and feature tests for Windows P2 (A1, A2, A4/A5, B1, C1).

use std::cell::RefCell;
use std::rc::Rc;

use glass_view::layout::layout_elements;
use glass_view::prelude::*;
use glass_view::runtime::Runtime;

mod common;
use common::{approx, fake};

// ============================================================ A1: HStack 2-pass flex re-measure

#[test]
fn a1_hstack_flex_remeasures_wrapped_height_without_sibling_overlap() {
    // 60 chars at 10dp with FakeTextMeasure (5dp/char => 300dp unwrapped).
    // Inside a 260dp HStack alongside a 140dp fixed badge (gap 8dp), the flex(1.0) child
    // shrinks to 112dp => ceil(300 / 112) = 3 lines => 30dp tall (not 10dp).
    let long = "a".repeat(60);
    let tree = vstack(vec![
        hstack(vec![
            text(long).font_size(10.0).wrap(true).flex(1.0),
            rectangle().width(140.0).height(20.0),
        ])
        .spacing(8.0),
        rectangle().width(80.0).height(20.0),
    ])
    .spacing(8.0)
    .frame(260.0, 200.0);

    let l = layout_elements(&tree, (260.0, 200.0), &fake());
    let row = l.rect(1);
    let wrapped_text = l.rect(2);
    let badge_box = l.rect(3);
    let next_sibling = l.rect(4);

    assert!(approx(wrapped_text.w, 112.0), "flex width should shrink to 112, got {}", wrapped_text.w);
    assert!(wrapped_text.h >= 30.0 - 0.1, "wrapped text should re-measure >= 30dp, got {}", wrapped_text.h);
    assert!(row.h >= wrapped_text.h - 0.1, "HStack height ({}) must enclose re-measured text ({})", row.h, wrapped_text.h);
    assert!(
        next_sibling.y >= row.bottom() + 8.0 - 0.1,
        "next sibling y={} must not overlap HStack bottom={}",
        next_sibling.y,
        row.bottom()
    );
    assert!(approx(badge_box.w, 140.0));
}

#[test]
fn a1_hstack_flex_nested_vstack_remeasures_wrapped_height() {
    let long = "w".repeat(80); // 400dp unwrapped at 10dp
    let tree = vstack(vec![
        hstack(vec![
            vstack(vec![
                text("Title").font_size(12.0),
                text(long).font_size(10.0).wrap(true),
            ])
            .spacing(4.0)
            .flex(1.0),
            button("Go").width(120.0),
        ])
        .spacing(10.0),
        text("Below").font_size(12.0),
    ])
    .spacing(10.0)
    .frame(250.0, 300.0);

    let l = layout_elements(&tree, (250.0, 300.0), &fake());
    let row = l.rect(1);
    let nested_v = l.rect(2);
    let below = l.rect(6);

    // Available width for nested VStack = 250 - 120 - 10 = 120dp -> 400/120 = 4 lines = 40dp + 12 + 4 = 56dp
    assert!(approx(nested_v.w, 120.0), "nested_v.w={}", nested_v.w);
    assert!(nested_v.h >= 55.0, "nested_v.h should reflect wrapped height >= 56, got {}", nested_v.h);
    assert!(row.h >= nested_v.h - 0.1);
    assert!(below.y >= row.bottom() + 10.0 - 0.1);
}

// ============================================================ A2: VStack Align::Start width semantics

#[test]
fn a2_vstack_align_start_preserves_compact_controls_and_expands_fill_divider_flex_rows() {
    let tree = vstack(vec![
        button("Save"),
        checkbox(State::new(false), "Auto"),
        divider(),
        button("Full").fill(),
        hstack(vec![text("Left"), spacer(), text("Right")]),
        hstack(vec![text("Flex").flex(1.0), button("OK")]),
        list_row(true, text("Item 1")),
    ])
    .align(Align::Start)
    .spacing(6.0)
    .frame(400.0, 500.0);

    let l = layout_elements(&tree, (400.0, 500.0), &fake());
    let compact_btn = l.rect(1);
    let compact_chk = l.rect(2);
    let div_rect = l.rect(3);
    let fill_btn = l.rect(4);
    let spacer_row = l.rect(5);
    let flex_row = l.rect(9);
    let row_item = l.rect(12);

    assert!(compact_btn.w < 200.0, "compact button should stay intrinsic, got {}", compact_btn.w);
    assert!(compact_chk.w < 200.0, "compact checkbox should stay intrinsic, got {}", compact_chk.w);
    assert!(approx(div_rect.w, 400.0), "divider must span content width, got {}", div_rect.w);
    assert!(approx(fill_btn.w, 400.0), ".fill() button must span content width, got {}", fill_btn.w);
    assert!(approx(spacer_row.w, 400.0), "hstack with spacer() must span content width, got {}", spacer_row.w);
    assert!(approx(flex_row.w, 400.0), "hstack with flex child must span content width, got {}", flex_row.w);
    assert!(approx(row_item.w, 400.0), "list_row must span content width, got {}", row_item.w);
}

// ============================================================ A4/A5: Right-click, Menu alignment, Selectable list

struct ContextAndListApp {
    selected: State<usize>,
    menu_open: State<bool>,
    menu_align: State<u8>,
    rc_count: Rc<RefCell<usize>>,
    rc_cx_toast: Rc<RefCell<usize>>,
}

impl App for ContextAndListApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            selected: cx.use_state(|| 0usize),
            menu_open: cx.use_state(|| false),
            menu_align: cx.use_state(|| 2u8), // End
            rc_count: Rc::new(RefCell::new(0)),
            rc_cx_toast: Rc::new(RefCell::new(0)),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let items = ["Alpha", "Beta", "Gamma"];
        let open = self.menu_open.get();
        let align = match self.menu_align.get() {
            0 => Align::Start,
            1 => Align::Center,
            _ => Align::End,
        };
        let dismiss = self.menu_open.clone();
        let rc_count = self.rc_count.clone();
        let rc_cx = self.rc_cx_toast.clone();
        let open_on_rc = self.menu_open.clone();

        let menu_items = vec![
            MenuItem::new("Duplicate").shortcut("Ctrl+D"),
            MenuItem::new("Delete"),
        ];

        vstack(vec![
            hstack(vec![
                spacer(),
                button("More")
                    .key("anchor")
                    .width(60.0)
                    .height(34.0)
                    .menu_aligned(open, align, &menu_items, move || dismiss.set(false)),
            ])
            .height(36.0),
            selectable_list(&items, self.selected.clone(), |s| format!("row-{s}"), |s, sel| {
                hstack(vec![
                    text(*s).key(format!("lbl-{s}")),
                    spacer(),
                    text(if sel { "Active" } else { "" }),
                ])
            })
            .key("list"),
            card(text("Right-click child").key("rc-child"))
                .key("rc-target")
                .height(60.0)
                .on_right_click(move || {
                    *rc_count.borrow_mut() += 1;
                    open_on_rc.set(true);
                })
                .on_right_click_cx(move |cx| {
                    *rc_cx.borrow_mut() += 1;
                    cx.toast("Context opened");
                }),
        ])
        .padding(12.0)
        .spacing(10.0)
    }
}

#[test]
fn a4_a5_right_click_menu_alignment_and_selectable_list() {
    let mut rt = Runtime::new::<ContextAndListApp>((320.0, 420.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();

    // Selectable list: clicking row-Beta selects index 1.
    let beta = rt.rect_of_key("row-Beta").expect("row-Beta");
    rt.click(beta.center_x(), beta.center_y());
    rt.sync();
    // Clicking row-Gamma selects index 2.
    let gamma = rt.rect_of_key("row-Gamma").expect("row-Gamma");
    rt.click(gamma.center_x(), gamma.center_y());
    rt.sync();

    // Right-click on child inside card bubbles to ancestor .on_right_click + .on_right_click_cx
    let target = rt.rect_of_key("rc-target").expect("rc-target");
    rt.right_click(target.center_x(), target.center_y());
    rt.sync();

    // Menu opened with Align::End on right-edge anchor: must align to anchor.right() and stay inside viewport!
    let anchor = rt.rect_of_key("anchor").expect("anchor");
    let menu_r = rt.menu_panel_rect().expect("menu should be open after right-click");
    assert!(
        menu_r.right() <= 320.0 - 8.0 + 0.1,
        "End-aligned menu must not overflow right viewport edge: {menu_r:?}"
    );
    assert!(
        (menu_r.right() - anchor.right()).abs() <= 1.0,
        "End-aligned menu right ({}) should align with anchor right ({})",
        menu_r.right(),
        anchor.right()
    );

    // Right-clicking outside dismisses the open menu cleanly.
    rt.right_click(4.0, 4.0);
    rt.sync();
    assert!(rt.menu_panel_rect().is_none(), "outside right-click should dismiss open menu");
}

// ============================================================ B1: chart_palette & chart options

struct ChartApp;

impl App for ChartApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            bar_chart(&[10.0, 25.0, 18.0, 40.0])
                .key("bar")
                .chart_axes(true)
                .x_labels(&["Q1", "Q2", "Q3", "Q4"])
                .chart_legend(&["Revenue"])
                .chart_unit("k"),
            area_chart(&[4.0, 9.0, 6.0, 12.0])
                .key("area")
                .chart_axes(true)
                .x_labels(&["M", "T", "W", "T"]),
            donut_chart(&[40.0, 30.0, 20.0, 10.0])
                .key("donut")
                .chart_legend(&["UI", "Core", "Blur", "Tests"]),
        ])
        .align(Align::Start)
        .padding(12.0)
        .spacing(12.0)
    }
}

#[test]
fn b1_chart_palette_exported_and_chart_options_layout_and_hover() {
    let accent = ColorF::from_hex(0x007AFF);
    let custom = ColorF::from_hex(0xFF3B30);
    let p_default = chart_palette(accent, None);
    let p_custom = chart_palette(accent, Some(custom));
    assert_eq!(p_default[0], accent);
    assert_eq!(p_custom[0], custom);
    assert_eq!(p_default.len(), 6);

    let mut rt = Runtime::new::<ChartApp>((460.0, 520.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();

    let bar = rt.rect_of_key("bar").expect("bar");
    let area = rt.rect_of_key("area").expect("area");
    let donut = rt.rect_of_key("donut").expect("donut");

    // bar has both x_labels (+18) and legend (+20) => 110 + 38 = 148
    assert!(approx(bar.h, 148.0), "bar.h={}", bar.h);
    // area has x_labels (+18) => 110 + 18 = 128
    assert!(approx(area.h, 128.0), "area.h={}", area.h);
    // donut with legend widens by +110 => 220 x 110
    assert!(approx(donut.w, 220.0), "donut.w={}", donut.w);
    assert!(approx(donut.h, 110.0), "donut.h={}", donut.h);

    // Charts are interactive for hover highlight readouts.
    rt.pointer_move(bar.center_x(), bar.center_y());
    assert!(rt.hit_test(bar.center_x(), bar.center_y()).is_some());
    rt.tick(0.016);
    rt.pointer_move(bar.center_x() + 20.0, bar.center_y());
    assert!(rt.needs_redraw(), "moving pointer across chart must trigger redraw for hover highlight");
}

// ============================================================ C1: grid, wrap, bounded scroll_view

#[test]
fn c1_grid_wrap_and_bounded_scroll_view_measurement() {
    // 1. Grid: 3 columns, 5 items -> 2 rows, equal column widths.
    let g = grid(
        3,
        vec![
            rectangle().height(30.0),
            rectangle().height(40.0),
            rectangle().height(20.0),
            rectangle().height(25.0),
            rectangle().height(50.0),
        ],
    )
    .spacing(10.0)
    .frame(320.0, 200.0);
    let lg = layout_elements(&g, (320.0, 200.0), &fake());
    // cell_w = (320 - 20) / 3 = 100
    assert!(approx(lg.rect(1).w, 100.0));
    assert!(approx(lg.rect(2).x, 110.0));
    assert!(approx(lg.rect(3).x, 220.0));
    // Row 1 height = max(30, 40, 20) = 40 -> Row 2 starts at 40 + 10 = 50
    assert!(approx(lg.rect(4).y, 50.0));
    assert!(approx(lg.rect(5).x, 110.0));
    assert!(approx(lg.rect(5).y, 50.0));

    // 2. Wrap: 4 items of width 90dp inside 200dp -> 2 per line (90 + 8 + 90 = 188 <= 200; +90 wraps).
    let w = wrap(vec![
        rectangle().width(90.0).height(24.0),
        rectangle().width(90.0).height(24.0),
        rectangle().width(90.0).height(30.0),
        rectangle().width(90.0).height(24.0),
    ])
    .spacing(8.0)
    .align(Align::Start);
    let lw = layout_elements(&w, (200.0, 200.0), &fake());
    assert!(approx(lw.rect(1).x, 0.0) && approx(lw.rect(1).y, 0.0));
    assert!(approx(lw.rect(2).x, 98.0) && approx(lw.rect(2).y, 0.0));
    assert!(approx(lw.rect(3).x, 0.0) && approx(lw.rect(3).y, 32.0));
    assert!(approx(lw.rect(4).x, 98.0) && approx(lw.rect(4).y, 32.0));

    // 3. Bounded scroll_view: adapts to content height when smaller than container, and caps to
    // available container height when taller (no longer hardcoded 200x160).
    let short_sv = vstack(vec![
        scroll_view(vstack(vec![rectangle().height(40.0), rectangle().height(40.0)]).spacing(8.0)),
    ])
    .frame(360.0, 300.0);
    let l_short = layout_elements(&short_sv, (360.0, 300.0), &fake());
    assert!(approx(l_short.rect(1).w, 360.0));
    assert!(approx(l_short.rect(1).h, 88.0), "short scroll_view should hug 88dp content, got {}", l_short.rect(1).h);

    let tall_sv = vstack(vec![
        scroll_view(vstack((0..20).map(|_| rectangle().height(30.0)).collect()).spacing(0.0)),
    ])
    .frame(360.0, 280.0);
    let l_tall = layout_elements(&tall_sv, (360.0, 280.0), &fake());
    assert!(approx(l_tall.rect(1).w, 360.0));
    assert!(approx(l_tall.rect(1).h, 280.0), "tall scroll_view should cap to bounded avail_h 280, got {}", l_tall.rect(1).h);
}

// ============================================================ D1: AlertButton ActionCx & Overlay Animations

struct AlertAnimApp {
    open: State<bool>,
}

impl App for AlertAnimApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            open: cx.use_state(|| false),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let open = self.open.clone();
        let close = self.open.clone();
        let options = AlertOptions::new("删除确认")
            .message("确认后通过 ActionCx 直接弹出 Toast")
            .buttons(vec![
                AlertButton::destructive_cx("确认删除", |acx| {
                    acx.toast("已删除");
                }),
                AlertButton::cancel("取消", || {}),
            ]);
        vstack(vec![
            button("打开弹窗").key("open-btn").on_click(move || open.set(true)),
        ])
        .padding(16.0)
        .alert(self.open.get(), options, move || close.set(false))
    }
}

#[test]
fn d1_alert_action_cx_and_overlay_enter_exit_animations() {
    let mut rt = Runtime::new::<AlertAnimApp>((420.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();

    // Open alert via button click -> enter animation starts at 0.0 and springs toward 1.0.
    let btn = rt.rect_of_key("open-btn").expect("open-btn");
    rt.click(btn.center_x(), btn.center_y());
    rt.sync();
    assert!(rt.alert_geometry().is_some(), "alert should be open");
    let p0 = rt.overlay_anim_progress(0);
    assert!(p0 < 0.1, "newly opened alert should start enter animation near 0, got {p0}");

    rt.tick(1.0 / 60.0);
    rt.tick(1.0 / 60.0);
    let p_mid = rt.overlay_anim_progress(0);
    assert!(p_mid > p0 && p_mid < 1.0, "alert enter spring should advance smoothly: p0={p0}, p_mid={p_mid}");

    rt.settle_animations();
    assert!(approx(rt.overlay_anim_progress(0), 1.0));

    // Click Destructive button ("确认删除", index 0) -> triggers ActionCx::toast directly and spawns exit animation!
    let rects = rt.alert_button_rects();
    let del_r = rects[0];
    rt.click(del_r.center_x(), del_r.center_y());
    rt.sync();
    assert!(rt.alert_geometry().is_none(), "alert should dismiss after clicking button");
    assert_eq!(rt.toast_count(), 1, "AlertButton::destructive_cx should emit toast directly via ActionCx");
    assert_eq!(rt.exiting_overlay_count(), 1, "closing alert should animate out via exiting_overlays");

    // Step exit animation until it converges and drops cleanly.
    for _ in 0..45 {
        rt.tick(1.0 / 60.0);
    }
    assert_eq!(rt.exiting_overlay_count(), 0, "exiting alert should settle and clean up");
}

// ============================================================ D2: preferred_color_scheme, on_dismiss_cx, full_screen_cover & cross-platform composites

struct ParityCompositesApp {
    dark_pref: State<bool>,
    cover_open: State<bool>,
    table_sel: State<Option<usize>>,
    tree_exp: State<Vec<String>>,
    tree_sel: State<Option<String>>,
    picked_day: State<u32>,
    picked_color: State<ColorF>,
}

impl App for ParityCompositesApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            dark_pref: cx.use_state(|| false),
            cover_open: cx.use_state(|| false),
            table_sel: cx.use_state(|| None),
            tree_exp: cx.use_state(|| vec!["root".to_string()]),
            tree_sel: cx.use_state(|| None),
            picked_day: cx.use_state(|| 15u32),
            picked_color: cx.use_state(|| ColorF::from_hex(0x007AFF)),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let dark_s = self.dark_pref.clone();
        let open_cover = self.cover_open.clone();
        let close_cover = self.cover_open.clone();
        let palette = [ColorF::from_hex(0x007AFF), ColorF::from_hex(0x34C759), ColorF::from_hex(0xFF9F0A)];
        let tree_nodes = vec![TreeNode::new("root", "Root").children(vec![
            TreeNode::new("child-a", "Child A"),
            TreeNode::new("child-b", "Child B"),
        ])];
        vstack(vec![
            button("Dark").key("toggle-dark").on_click(move || dark_s.set(true)),
            button("Cover").key("open-cover").on_click(move || open_cover.set(true)),
            table(
                &["Name", "Role"],
                &[vec!["GlassUI", "Core"], vec!["SwiftUI", "27"]],
                self.table_sel.clone(),
            ),
            tree_view(&tree_nodes, self.tree_exp.clone(), self.tree_sel.clone()),
            date_picker(2026, 12, self.picked_day.clone()),
            color_picker(&palette, self.picked_color.clone()),
            heatmap_chart(&[vec![0.2, 0.8], vec![0.5, 1.0]], ColorF::from_hex(0x007AFF)),
            scatter_chart(&[(0.2, 0.3), (0.8, 0.9)], 180.0, 90.0, ColorF::from_hex(0x34C759)),
        ])
        .spacing(8.0)
        .padding(10.0)
        .preferred_color_scheme(if self.dark_pref.get() {
            ColorMode::Dark
        } else {
            ColorMode::Light
        })
        .full_screen_cover_cx(
            self.cover_open.get(),
            move |acx| {
                close_cover.set(false);
                acx.toast("Cover dismissed");
            },
            || vstack(vec![text("Full Screen Cover").key("cover-title")]).padding(20.0),
        )
    }
}

#[test]
fn d2_preferred_color_scheme_full_screen_cover_and_composites() {
    assert_eq!(gregorian_days_in_month(2024, 2), 29);
    assert_eq!(gregorian_first_day_weekday(2026, 12), 2);
    assert_eq!(gregorian_first_day_weekday(2027, 1), 5);

    let mut rt = Runtime::new::<ParityCompositesApp>((480.0, 900.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    assert!(!rt.dark(), "initial preferred_color_scheme is light");

    // 1. Declarative .preferred_color_scheme switches window dark mode without cx.set_dark
    let dark_btn = rt.rect_of_key("toggle-dark").expect("toggle-dark");
    rt.click(dark_btn.center_x(), dark_btn.center_y());
    rt.sync();
    assert!(rt.dark(), "preferred_color_scheme(Some(true)) must switch runtime to dark mode");

    // 2. Table row, tree node, date cell, color swatch all lay out cleanly and respond to clicks
    let row1 = rt.rect_of_key("table-row-1").expect("table-row-1");
    rt.click(row1.center_x(), row1.center_y());
    rt.sync();
    let child_a = rt.rect_of_key("tree-node-child-a").expect("tree-node-child-a");
    rt.click(child_a.center_x(), child_a.center_y());
    rt.sync();
    let day10 = rt.rect_of_key("date-2026-12-10").expect("date-2026-12-10");
    rt.click(day10.center_x(), day10.center_y());
    rt.sync();
    let sw1 = rt.rect_of_key("color-swatch-1").expect("color-swatch-1");
    rt.click(sw1.center_x(), sw1.center_y());
    rt.sync();
    assert!(rt.rect_of_key("scatter-pt-1").is_some());

    // 3. FullScreenCover opens full viewport and Esc invokes on_dismiss_cx -> toast!
    let cover_btn = rt.rect_of_key("open-cover").expect("open-cover");
    rt.click(cover_btn.center_x(), cover_btn.center_y());
    rt.sync();
    assert!(rt.rect_of_key("cover-title").is_some(), "full_screen_cover content must be mounted");
    rt.key_down(0x1B, false, false); // VK_ESCAPE
    rt.sync();
    assert!(rt.rect_of_key("cover-title").is_none(), "Esc must dismiss full_screen_cover");
    assert_eq!(rt.toast_count(), 1, "full_screen_cover_cx on_dismiss must emit toast via ActionCx");
}
