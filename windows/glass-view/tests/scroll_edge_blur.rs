//! `.scroll_edge_blur()` is a paint-only modifier: the scroll-edge frost band is composited
//! in paint order (under the node's own content) and must never change layout geometry.

use glass_view::layout::layout_elements;
use glass_view::prelude::*;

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
