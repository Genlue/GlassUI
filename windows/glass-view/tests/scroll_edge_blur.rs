//! `.scroll_edge_blur()` is a paint-only modifier: the scroll-edge frost band is composited
//! in paint order (under the node's own content) and must never change layout geometry.

use glass_view::layout::layout_elements;
use glass_view::prelude::*;
use glass_view::runtime::Runtime;

mod common;
use common::{approx, fake};

fn page(frosted: bool) -> Element {
    let bar = top_bar("标题", vec![], vec![]);
    let bar = if frosted { bar.scroll_edge_blur() } else { bar };
    zstack(vec![
        scroll_view(text("内容").font_size(16.0)).fill(),
        vstack(vec![bar, spacer()]).fill(),
    ])
    .frame(400.0, 300.0)
}

#[test]
fn scroll_edge_blur_keeps_layout_and_top_bar_geometry() {
    let plain = layout_elements(&page(false), (400.0, 300.0), &fake());
    let frosted = layout_elements(&page(true), (400.0, 300.0), &fake());
    assert_eq!(plain.rects.len(), frosted.rects.len());
    for (i, (a, b)) in plain.rects.iter().zip(frosted.rects.iter()).enumerate() {
        assert!(
            approx(a.x, b.x) && approx(a.y, b.y) && approx(a.w, b.w) && approx(a.h, b.h),
            "node {i} moved: {a:?} vs {b:?}"
        );
    }
    // Pre-order: 0 zstack, 1 scroll, 2 text, 3 vstack, 4 top_bar zstack, 5 title, 6 side,
    // 7 spacer. The overlaid top bar stays pinned to the top edge at the 56 dp bar height
    // and spans the whole detail width.
    let bar = frosted.rect(4);
    assert!(approx(bar.x, 0.0) && approx(bar.y, 0.0), "top bar pinned top-left: {bar:?}");
    assert!(approx(bar.w, 400.0), "top bar spans the window width: {bar:?}");
    assert!(approx(bar.h, TypeScale::top_bar_height_dp()), "top bar height: {bar:?}");
    // The trailing spacer of the overlay column fills the rest of the window below the bar
    // (default VStack spacing 8dp sits between the bar and the spacer).
    let tail = frosted.rect(7);
    assert!(tail.y >= TypeScale::top_bar_height_dp(), "spacer below the bar: {tail:?}");
    assert!(approx(tail.y + tail.h, 300.0), "overlay column reaches the bottom: {tail:?}");
}

#[test]
fn scroll_edge_blur_overlay_passes_wheel_and_reacts_to_dynamic_ui_scale() {
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            set_ui_scale(1.0);
        }
    }
    let _restore = Restore;

    struct Demo;
    impl App for Demo {
        fn new(_cx: &mut AppCx) -> Self {
            Self
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let rows: Vec<Element> = (0..20)
                .map(|i| text(format!("Row {i}")).height(40.0))
                .collect();
            let bar = top_bar("标题", vec![], vec![]).key("tb").scroll_edge_blur();
            zstack(vec![
                scroll_view(vstack(rows).spacing(4.0)).key("sc").fill(),
                vstack(vec![bar, spacer()]).spacing(0.0).fill(),
            ])
            .fill()
        }
    }

    let mut rt = Runtime::new::<Demo>((400.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();

    let h0 = rt.rect_of_key("tb").expect("top bar rect").h;
    assert!(approx(h0, TypeScale::TOP_BAR_HEIGHT_BASE_DP), "base bar height: {h0}");

    // Wheel over the body beneath the overlaid vstack([top_bar, spacer]).fill() must scroll `sc`.
    rt.wheel(200.0, 200.0, -3.0);
    rt.settle_animations();
    let (off, max) = rt.scroll_offset_of_key("sc").expect("scroll state");
    assert!(max > 100.0 && off > 50.0, "expected scroll under top bar, got ({off}, {max})");

    // Dynamic `set_ui_scale` at runtime must automatically trigger rebuild + relayout on tick.
    set_ui_scale(1.25);
    let redraw = rt.tick(0.016);
    assert!(redraw, "changing ui_scale must request a redraw");
    let h1 = rt.rect_of_key("tb").expect("scaled top bar rect").h;
    assert!(
        approx(h1, TypeScale::TOP_BAR_HEIGHT_BASE_DP * 1.25),
        "expected scaled bar height {}, got {h1}",
        TypeScale::TOP_BAR_HEIGHT_BASE_DP * 1.25
    );
}
