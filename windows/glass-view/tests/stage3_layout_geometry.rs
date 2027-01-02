//! Stage 3 Layout & Geometry integration tests (Charter Chapter 7).

use std::cell::Cell;
use std::rc::Rc;

use glass_view::geometry::{
    virtual_grid, virtual_list, CoordinateSpace, CustomLayout, LayoutProposal, LayoutSubview,
    VirtualWindow,
};
use glass_view::prelude::*;
use glass_view::runtime::Runtime;
use glass_view::{FakeTextMeasure, Rect};

struct DiagonalLayout {
    step_x: f32,
    step_y: f32,
}

impl CustomLayout for DiagonalLayout {
    fn size_that_fits(
        &self,
        _proposal: LayoutProposal,
        subviews: &[LayoutSubview<'_>],
    ) -> (f32, f32) {
        let mut max_w = 0.0f32;
        let mut max_h = 0.0f32;
        for (i, sv) in subviews.iter().enumerate() {
            let (w, h) = sv.size_that_fits(LayoutProposal::UNSPECIFIED);
            max_w = max_w.max(i as f32 * self.step_x + w);
            max_h = max_h.max(i as f32 * self.step_y + h);
        }
        (max_w, max_h)
    }

    fn place_subviews(
        &self,
        bounds: Rect,
        _proposal: LayoutProposal,
        subviews: &[LayoutSubview<'_>],
    ) -> Vec<Rect> {
        subviews
            .iter()
            .enumerate()
            .map(|(i, sv)| {
                let (w, h) = sv.size_that_fits(LayoutProposal::UNSPECIFIED);
                Rect::new(
                    bounds.x + i as f32 * self.step_x,
                    bounds.y + i as f32 * self.step_y,
                    w,
                    h,
                )
            })
            .collect()
    }
}

struct CustomLayoutApp {
    clicks: Rc<Cell<u32>>,
}

impl App for CustomLayoutApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self {
            clicks: Rc::new(Cell::new(0)),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let clicks = self.clicks.clone();
        vstack(vec![custom_layout(
            DiagonalLayout {
                step_x: 100.0,
                step_y: 60.0,
            },
            vec![
                rectangle().width(80.0).height(40.0).key("d0"),
                button("HitMe")
                    .width(90.0)
                    .height(36.0)
                    .key("d1")
                    .on_click(move || clicks.set(clicks.get() + 1)),
            ],
        )
        .key("diag")])
        .padding(20.0)
    }
}

#[test]
fn custom_layout_measures_places_and_hit_tests_children() {
    let mut rt = Runtime::new::<CustomLayoutApp>((500.0, 400.0));
    rt.set_measure(Box::new(FakeTextMeasure::default()));
    rt.sync();

    let g0 = rt.geometry_of_key("d0").expect("d0 geometry");
    let g1 = rt.geometry_of_key("d1").expect("d1 geometry");

    // Parent vstack has 20dp padding, so d0 is at (20, 20) and d1 is at (120, 80).
    assert_eq!(g0.frame_in(CoordinateSpace::Window), Rect::new(20.0, 20.0, 80.0, 40.0));
    assert_eq!(g1.frame_in(CoordinateSpace::Window), Rect::new(120.0, 80.0, 90.0, 36.0));
    assert_eq!(g1.frame_in(CoordinateSpace::Parent), Rect::new(100.0, 60.0, 90.0, 36.0));
    assert_eq!(g1.frame_in(CoordinateSpace::Local), Rect::new(0.0, 0.0, 90.0, 36.0));

    // Verify hit-testing hits d1 at its custom-laid-out position (150, 95).
    let hit = rt.hit_test(150.0, 95.0);
    assert_eq!(hit.as_ref().map(|h| h.id), rt.id_of_key("d1"));
}

#[test]
fn geometry_snapshot_converts_screen_and_dpi_consistently() {
    let mut rt = Runtime::new::<CustomLayoutApp>((500.0, 400.0));
    rt.set_measure(Box::new(FakeTextMeasure::default()));
    rt.sync();

    let mut snap = rt.geometry_of_key("d1").expect("d1 geometry");
    snap.dpi_scale = 1.5;
    snap.window_origin_px = (100.0, 50.0);

    let screen = snap.frame_in(CoordinateSpace::Screen);
    assert!((screen.x - (100.0 + 120.0 * 1.5)).abs() < 1e-3);
    assert!((screen.y - (50.0 + 80.0 * 1.5)).abs() < 1e-3);
    assert!((screen.w - 90.0 * 1.5).abs() < 1e-3);
    assert!((screen.h - 36.0 * 1.5).abs() < 1e-3);
    assert!((snap.px_to_dp(snap.dp_to_px(42.0)) - 42.0).abs() < 1e-3);
}

struct VirtualListApp {
    scroll_y: State<f32>,
}

impl App for VirtualListApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            scroll_y: cx.use_state(|| 0.0f32),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let offset = self.scroll_y.get();
        virtual_list(100_000, 40.0, 4.0, offset, 400.0, 2, |i| {
            text(format!("Row {i}")).height(40.0).key(format!("row-{i}"))
        })
        .key("vlist")
    }
}

#[test]
fn virtual_list_keeps_100k_items_o_visible_and_preserves_total_height() {
    let win = VirtualWindow::compute(100_000, 40.0, 4.0, 4400.0, 400.0, 2);
    assert_eq!(win.start, 98);
    assert_eq!(win.end, 112);
    assert_eq!(win.visible_count(), 14);
    assert!((win.total_height - (100_000.0 * 40.0 + 99_999.0 * 4.0)).abs() < 1.0);

    let mut rt = Runtime::new::<VirtualListApp>((400.0, 400.0));
    rt.set_measure(Box::new(FakeTextMeasure::default()));
    rt.sync();

    // Only ~12 visible rows + spacers + root vstack are materialized out of 100,000 items.
    assert!(
        rt.node_count() < 25,
        "expected O(visible) nodes, got {}",
        rt.node_count()
    );
    assert!(rt.geometry_of_key("row-0").is_some());
    assert!(rt.geometry_of_key("row-99999").is_none());
}

struct VirtualGridApp;

impl App for VirtualGridApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        virtual_grid(50_000, 4, 80.0, 8.0, 880.0, 320.0, 1, |i| {
            rectangle().height(80.0).key(format!("cell-{i}"))
        })
    }
}

#[test]
fn virtual_grid_materializes_only_visible_rows_for_50k_items() {
    let mut rt = Runtime::new::<VirtualGridApp>((600.0, 320.0));
    rt.set_measure(Box::new(FakeTextMeasure::default()));
    rt.sync();

    // At scroll=880 (row 10), viewport=320 (~4 rows), overscan=1 => rows 9..15 => 24 cells + container/spacers.
    assert!(
        rt.node_count() < 40,
        "expected O(visible) grid nodes, got {}",
        rt.node_count()
    );
    assert!(rt.geometry_of_key("cell-40").is_some());
    assert!(rt.geometry_of_key("cell-0").is_none());
    assert!(rt.geometry_of_key("cell-49999").is_none());
}

struct AutoVirtualScrollApp;

impl App for AutoVirtualScrollApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self
    }

    fn body(&mut self, cx: &mut Cx) -> Element {
        virtual_scroll_list(cx, "vscroll", 20_000, 40.0, 0.0, 1, |i| {
            rectangle().height(40.0).key(format!("vrow-{i}"))
        })
        .height(200.0)
    }
}

#[test]
fn virtual_scroll_list_auto_reslices_when_scroll_view_moves() {
    let mut rt = Runtime::new::<AutoVirtualScrollApp>((400.0, 200.0));
    rt.set_measure(Box::new(FakeTextMeasure::default()));
    rt.sync();

    assert!(rt.geometry_of_key("vrow-0").is_some());
    assert!(rt.geometry_of_key("vrow-100").is_none());

    // Scroll down via mouse wheel inside the scroll_view; no manual scroll_offset passed by app.
    for _ in 0..40 {
        rt.wheel(100.0, 100.0, -3.0);
        rt.tick(0.05);
    }
    rt.settle_animations();
    rt.sync();

    let (off, _) = rt.scroll_offset_of_key("vscroll").expect("vscroll offset");
    assert!(off > 400.0, "expected scroll offset > 400dp, got {off}");
    let expected_row = (off / 40.0).floor() as usize;
    assert!(
        rt.geometry_of_key(&format!("vrow-{expected_row}")).is_some(),
        "expected vrow-{expected_row} to be materialized at scroll offset {off}"
    );
    assert!(rt.geometry_of_key("vrow-0").is_none());
}

#[test]
fn virtual_scroll_list_auto_reslices_on_scroll() {
    struct AutoVirtualApp;
    impl App for AutoVirtualApp {
        fn new(_cx: &mut AppCx) -> Self {
            Self
        }
        fn body(&mut self, cx: &mut Cx) -> Element {
            virtual_scroll_list(cx, "vscroll", 2_000, 40.0, 4.0, 1, |i| {
                text(format!("Row {i}")).height(40.0).key(format!("vrow-{i}"))
            })
            .height(200.0)
        }
    }

    let mut rt = Runtime::new::<AutoVirtualApp>((400.0, 200.0));
    rt.set_measure(Box::new(FakeTextMeasure::default()));
    rt.sync();
    rt.settle_animations();
    assert!(rt.geometry_of_key("vrow-0").is_some());
    assert!(rt.geometry_of_key("vrow-100").is_none());

    // Scroll down strongly inside the virtual scroll container and settle.
    for _ in 0..30 {
        rt.wheel(100.0, 100.0, -5.0);
    }
    for _ in 0..40 {
        rt.tick(0.016);
    }
    rt.sync();
    let (off, _) = rt.scroll_offset_of_key("vscroll").expect("vscroll offset");
    assert!(off > 200.0, "expected scroll offset > 200, got {off}");
    assert!(
        rt.node_count() < 30,
        "expected O(visible) nodes after scroll, got {}",
        rt.node_count()
    );
    assert!(rt.geometry_of_key("vrow-0").is_none());
}

#[test]
fn rtl_layout_direction_mirrors_hstack_vstack_grid_wrap_with_subtree_isolation() {
    struct RtlApp;
    impl App for RtlApp {
        fn new(_cx: &mut AppCx) -> Self {
            Self
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            vstack(vec![
                hstack(vec![
                    rectangle().width(50.0).height(20.0).key("root-h-a"),
                    rectangle().width(80.0).height(20.0).key("root-h-b"),
                ])
                .spacing(10.0),
                vstack(vec![rectangle().width(60.0).height(20.0).key("root-v-start")])
                    .align(Align::Start),
                grid(
                    2,
                    vec![
                        rectangle().height(20.0).key("root-g-0"),
                        rectangle().height(20.0).key("root-g-1"),
                    ],
                )
                .spacing(10.0),
                wrap(vec![
                    rectangle().width(60.0).height(20.0).key("root-w-0"),
                    rectangle().width(40.0).height(20.0).key("root-w-1"),
                ])
                .spacing(10.0),
                // Subtree explicitly overrides back to LTR inside an RTL root.
                hstack(vec![
                    rectangle().width(50.0).height(20.0).key("sub-ltr-a"),
                    rectangle().width(80.0).height(20.0).key("sub-ltr-b"),
                ])
                .spacing(10.0)
                .environment(|e| e.layout_direction = glass_view::LayoutDirection::Ltr),
            ])
            .spacing(8.0)
        }
    }

    let mut rt = Runtime::new::<RtlApp>((400.0, 300.0));
    rt.set_measure(Box::new(FakeTextMeasure::default()));
    rt.sync();

    // Baseline LTR checks.
    let ha_ltr = rt.geometry_of_key("root-h-a").unwrap().window_rect;
    let hb_ltr = rt.geometry_of_key("root-h-b").unwrap().window_rect;
    assert!((ha_ltr.x - 0.0).abs() < 0.1);
    assert!((hb_ltr.x - 60.0).abs() < 0.1);

    // Flip root environment to RTL.
    let rtl_env = rt
        .environment()
        .clone()
        .with_layout_direction(glass_view::LayoutDirection::Rtl);
    rt.set_environment(rtl_env);
    rt.sync();

    // HStack mirrored: first item hugs right edge (400 - 50 = 350), second sits left of it (350 - 10 - 80 = 260).
    let ha = rt.geometry_of_key("root-h-a").unwrap().window_rect;
    let hb = rt.geometry_of_key("root-h-b").unwrap().window_rect;
    assert!((ha.x - 350.0).abs() < 0.1, "expected root-h-a x=350, got {}", ha.x);
    assert!((hb.x - 260.0).abs() < 0.1, "expected root-h-b x=260, got {}", hb.x);

    // VStack Align::Start mirrors to the right edge (400 - 60 = 340).
    let vs = rt.geometry_of_key("root-v-start").unwrap().window_rect;
    assert!((vs.x - 340.0).abs() < 0.1, "expected root-v-start x=340, got {}", vs.x);

    // Grid column 0 mirrors to the right of column 1.
    let g0 = rt.geometry_of_key("root-g-0").unwrap().window_rect;
    let g1 = rt.geometry_of_key("root-g-1").unwrap().window_rect;
    assert!(g0.x > g1.x, "expected grid col 0 right of col 1 in RTL: g0={} g1={}", g0.x, g1.x);

    // Wrap item 0 mirrors to the right edge (400 - 60 = 340).
    let w0 = rt.geometry_of_key("root-w-0").unwrap().window_rect;
    let w1 = rt.geometry_of_key("root-w-1").unwrap().window_rect;
    assert!((w0.x - 340.0).abs() < 0.1, "expected root-w-0 x=340, got {}", w0.x);
    assert!((w1.x - 290.0).abs() < 0.1, "expected root-w-1 x=290, got {}", w1.x);

    // Subtree overriding back to LTR stays left-to-right without polluting root RTL.
    let sa = rt.geometry_of_key("sub-ltr-a").unwrap().window_rect;
    let sb = rt.geometry_of_key("sub-ltr-b").unwrap().window_rect;
    assert!((sa.x - 0.0).abs() < 0.1, "expected sub-ltr-a x=0, got {}", sa.x);
    assert!((sb.x - 60.0).abs() < 0.1, "expected sub-ltr-b x=60, got {}", sb.x);
}

#[test]
fn custom_layout_place_subviews_in_receives_environment_direction() {
    struct EnvAwareLayout;
    impl CustomLayout for EnvAwareLayout {
        fn size_that_fits(
            &self,
            proposal: LayoutProposal,
            _subviews: &[LayoutSubview<'_>],
        ) -> (f32, f32) {
            (proposal.width_or(200.0), 40.0)
        }
        fn place_subviews(
            &self,
            bounds: Rect,
            _proposal: LayoutProposal,
            subviews: &[LayoutSubview<'_>],
        ) -> Vec<Rect> {
            subviews
                .iter()
                .map(|_| Rect::new(bounds.x, bounds.y, 40.0, 20.0))
                .collect()
        }
        fn place_subviews_in(
            &self,
            bounds: Rect,
            _proposal: LayoutProposal,
            subviews: &[LayoutSubview<'_>],
            env: &glass_view::Environment,
        ) -> Vec<Rect> {
            let x = if env.layout_direction == LayoutDirection::Rtl {
                bounds.right() - 40.0
            } else {
                bounds.x
            };
            subviews
                .iter()
                .map(|_| Rect::new(x, bounds.y, 40.0, 20.0))
                .collect()
        }
    }

    struct EnvLayoutApp;
    impl App for EnvLayoutApp {
        fn new(_cx: &mut AppCx) -> Self {
            Self
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            custom_layout(EnvAwareLayout, vec![rectangle().key("env-child")])
                .layout_direction(LayoutDirection::Rtl)
        }
    }

    let mut rt = Runtime::new::<EnvLayoutApp>((200.0, 100.0));
    rt.set_measure(Box::new(FakeTextMeasure::default()));
    rt.sync();
    let r = rt.geometry_of_key("env-child").unwrap().window_rect;
    assert!((r.x - 160.0).abs() < 0.1, "expected RTL custom_layout x=160, got {}", r.x);
}
