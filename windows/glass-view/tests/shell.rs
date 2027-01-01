//! Headless tests for the standard window shell (`window_shell`): docked sidebar layout,
//! collapse width spring, navigation selection pill, window chrome hit-testing and the
//! window action log (traffic lights). No GPU needed.

use glass_view::layout::layout_elements;
use glass_view::prelude::*;
use glass_view::{RuntimeOptions, Rect};
use glass_view::runtime::Runtime;
use glass_view::shell::{shell_sidebar_layout, sidebar_toggle_rect, traffic_light_rects};

mod common;
use common::{approx, fake};

const W: f32 = 1000.0;
const H: f32 = 700.0;

struct ShellApp {
    page: State<usize>,
    status: State<String>,
}

impl App for ShellApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            page: cx.use_state(|| 0usize),
            status: cx.use_state(String::new),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let page = self.page.get();
        let status = self.status.get();
        let items = [
            (Icon::Check, "任务清单"),
            (Icon::Gear, "偏好"),
            (Icon::Frame, "空白模板"),
        ];
        let mut spec = SidebarSpec::new("GlassUI")
            .section_title("导航")
            .footer("声明式 · glass-view", "Ctrl+B 折叠侧栏")
            .active(page);
        for (i, (icon, label)) in items.iter().enumerate() {
            let p = self.page.clone();
            let mut item = SidebarItem::new(*icon, *label).on_select(move || p.set(i));
            if i == 0 {
                item = item.badge(3);
            }
            spec = spec.item(item);
        }
        let detail = vstack(vec![
            text(format!("Page {page}")).key("page-label"),
            button(format!("detail {status}"))
                .key("detail-btn")
                .width(120.0)
                .height(32.0)
                .on_click({
                    let s = self.status.clone();
                    move || s.set("clicked".to_string())
                }),
            text_field(self.status.clone()).key("detail-status"),
        ])
        .key("detail")
        .padding(20.0)
        .spacing(8.0);
        window_shell(spec, detail)
    }
}

fn mount() -> Runtime {
    let mut rt = Runtime::mount::<ShellApp>(RuntimeOptions {
        viewport: (W, H),
        ..RuntimeOptions::default()
    });
    rt.set_measure(Box::new(fake()));
    rt.settle_animations();
    rt
}

fn settle(rt: &mut Runtime) {
    rt.settle_animations();
}

fn test_spec(active: usize) -> SidebarSpec {
    let mut spec = SidebarSpec::new("GlassUI")
        .section_title("导航")
        .footer("声明式 · glass-view", "Ctrl+B 折叠侧栏")
        .active(active);
    for (i, (icon, label)) in [
        (Icon::Check, "任务清单"),
        (Icon::Gear, "偏好"),
        (Icon::Frame, "空白模板"),
    ]
    .iter()
    .enumerate()
    {
        let mut item = SidebarItem::new(*icon, *label);
        if i == 0 {
            item = item.badge(3);
        }
        spec = spec.item(item);
    }
    spec
}

fn status_of(rt: &Runtime) -> String {
    rt.id_of_key("detail-status")
        .and_then(|id| rt.text_state(id))
        .map(|t| t.value.clone())
        .unwrap_or_default()
}

// ---------------------------------------------------------------- layout

#[test]
fn shell_layout_docks_sidebar_full_height_and_detail_fills_the_rest() {
    let tree = window_shell(
        test_spec(0),
        vstack(vec![text("x").key("x")]).key("detail"),
    );
    let l = layout_elements(&tree, (W, H), &fake());
    // Root shell fills the viewport; the single child (detail) starts right of the 232dp sidebar.
    assert_eq!(l.root(), Rect::new(0.0, 0.0, W, H));
    assert_eq!(l.rect(1), Rect::new(232.0, 0.0, W - 232.0, H));
}

#[test]
fn runtime_sidebar_rect_is_docked_left_and_detail_does_not_overlap() {
    let rt = mount();
    let sb = rt.sidebar_rect().expect("sidebar rect");
    assert_eq!(sb, Rect::new(0.0, 0.0, 232.0, H));
    let detail = rt.detail_rect().expect("detail rect");
    assert_eq!(detail, Rect::new(232.0, 0.0, W - 232.0, H));
    assert!(sb.right() <= detail.x + 0.001);
    // The detail tree root is laid out exactly at the detail rect.
    assert_eq!(rt.rect_of_key("detail"), Some(detail));
    assert!(!rt.sidebar_collapsed());
    assert!(approx(rt.sidebar_width(), 232.0));
}

#[test]
fn declared_collapsed_spec_starts_with_zero_width_sidebar() {
    struct CollapsedApp;
    impl App for CollapsedApp {
        fn new(_cx: &mut AppCx) -> Self {
            Self
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            window_shell(
                SidebarSpec::new("GlassUI")
                    .item(SidebarItem::new(Icon::Check, "A"))
                    .collapsed(true),
                vstack(vec![text("detail")]).key("detail"),
            )
        }
    }
    let mut rt = Runtime::mount::<CollapsedApp>(RuntimeOptions {
        viewport: (W, H),
        ..RuntimeOptions::default()
    });
    rt.set_measure(Box::new(fake()));
    settle(&mut rt);
    assert!(rt.sidebar_collapsed());
    assert_eq!(rt.sidebar_rect().unwrap().w, 0.0);
    assert_eq!(rt.detail_rect().unwrap(), Rect::new(0.0, 0.0, W, H));
    // The toggle capsule glides next to the traffic lights when collapsed.
    let shell = Rect::new(0.0, 0.0, W, H);
    assert_eq!(sidebar_toggle_rect(shell, 232.0, 0.0), Rect::new(90.0, 9.0, 34.0, 34.0));
}

// ---------------------------------------------------------------- collapse / toggle

#[test]
fn toggle_capsule_click_collapses_with_spring_and_detail_shifts_left() {
    let mut rt = mount();
    let shell = Rect::new(0.0, 0.0, W, H);
    let toggle = sidebar_toggle_rect(shell, 232.0, 1.0);
    assert_eq!(toggle, Rect::new(184.0, 9.0, 34.0, 34.0));
    rt.click(toggle.center_x(), toggle.center_y());
    // Target state flips immediately; the width spring is still in flight.
    assert!(rt.sidebar_collapsed());
    assert_eq!(rt.sidebar_width(), 232.0, "spring starts at the expanded width");
    let mut prev = rt.sidebar_width();
    let mut steps = 0;
    while rt.sidebar_width() > 0.0 && steps < 240 {
        rt.tick(1.0 / 60.0);
        let w = rt.sidebar_width();
        assert!(w <= prev + 0.001, "sidebar width must shrink monotonically ({w} > {prev})");
        prev = w;
        steps += 1;
    }
    assert!(steps > 2, "collapse must be animated, took {steps} ticks");
    assert_eq!(rt.sidebar_width(), 0.0, "width spring snaps to 0");
    // Detail reflows left as the sidebar collapses and ends flush with the window edge.
    assert_eq!(rt.sidebar_rect().unwrap().w, 0.0);
    assert_eq!(rt.detail_rect().unwrap(), Rect::new(0.0, 0.0, W, H));
    settle(&mut rt);
    assert_eq!(rt.sidebar_rect().unwrap(), Rect::new(0.0, 0.0, 0.0, H));
    assert_eq!(rt.sidebar_width(), 0.0);
}

#[test]
fn toggle_capsule_glides_back_and_expands_to_full_width() {
    let mut rt = mount();
    let shell = Rect::new(0.0, 0.0, W, H);
    let expanded = sidebar_toggle_rect(shell, 232.0, 1.0);
    rt.click(expanded.center_x(), expanded.center_y());
    settle(&mut rt);
    assert!(rt.sidebar_collapsed());
    // Collapsed: the capsule now sits right of the traffic lights.
    let collapsed = sidebar_toggle_rect(shell, 232.0, 0.0);
    assert_eq!(collapsed, Rect::new(90.0, 9.0, 34.0, 34.0));
    rt.click(collapsed.center_x(), collapsed.center_y());
    assert!(!rt.sidebar_collapsed());
    for _ in 0..240 {
        rt.tick(1.0 / 60.0);
        if rt.sidebar_width() >= 232.0 - 0.01 {
            break;
        }
    }
    assert!(approx(rt.sidebar_width(), 232.0));
    settle(&mut rt);
    assert_eq!(rt.sidebar_rect().unwrap(), Rect::new(0.0, 0.0, 232.0, H));
    assert_eq!(rt.detail_rect().unwrap(), Rect::new(232.0, 0.0, W - 232.0, H));
}

#[test]
fn ctrl_b_toggles_the_docked_sidebar() {
    let mut rt = mount();
    rt.key_down(b'B' as u16, true, false);
    assert!(rt.sidebar_collapsed());
    settle(&mut rt);
    assert_eq!(rt.sidebar_rect().unwrap().w, 0.0);
    rt.key_down(b'B' as u16, true, false);
    assert!(!rt.sidebar_collapsed());
    settle(&mut rt);
    assert!(approx(rt.sidebar_rect().unwrap().w, 232.0));
}

#[test]
fn empty_sidebar_surface_swallows_clicks() {
    let mut rt = mount();
    let sb = rt.sidebar_rect().unwrap();
    // Empty sidebar surface (left of the rows / below them) is claimed by the shell node.
    let hit = rt.hit_test(sb.center_x(), sb.h - 20.0).expect("docked sidebar surface claims hits");
    assert_eq!(hit.path, "r", "shell node is the tree root (path \"r\")");
    rt.click(sb.center_x(), sb.h - 20.0);
    settle(&mut rt);
    assert!(!rt.sidebar_collapsed());
    assert!(status_of(&rt).is_empty(), "sidebar clicks never reach the detail tree");
    assert!(rt.window_actions().is_empty());
}

// ---------------------------------------------------------------- navigation rows

#[test]
fn sidebar_nav_click_selects_page_and_pill_springs_to_the_row() {
    let mut rt = mount();
    let sb = rt.sidebar_rect().unwrap();
    let rows = shell_sidebar_layout(&test_spec(0), sb).item_rects;
    assert_eq!(rows.len(), 3);
    // Initial pill spans row 0 (108..144).
    let (top, bot) = rt.sidebar_pill().expect("pill");
    assert!(approx(top, 108.0) && approx(bot, 144.0));
    // Click row 1 ("偏好") → on_select sets page = 1.
    let row1 = rows[1];
    rt.click(row1.center_x(), row1.center_y());
    // Pill target moved to row 1; the spring converges to it after settle.
    settle(&mut rt);
    let (top, bot) = rt.sidebar_pill().unwrap();
    assert!(approx(top, row1.y), "pill top {top} vs row {}", row1.y);
    assert!(approx(bot, row1.bottom()), "pill bottom {bot} vs row {}", row1.bottom());
    // Clicking row 2 moves the pill again.
    let row2 = rows[2];
    rt.click(row2.center_x(), row2.center_y());
    settle(&mut rt);
    let (top, bot) = rt.sidebar_pill().unwrap();
    assert!(approx(top, row2.y), "pill top {top} vs row {}", row2.y);
    assert!(approx(bot, row2.bottom()));
    // The detail tree was not clicked and no window action was requested.
    assert!(status_of(&rt).is_empty());
    assert!(rt.window_actions().is_empty());
}

#[test]
fn sidebar_nav_click_is_animated_and_only_fires_for_same_row_release() {
    let mut rt = mount();
    let rows = shell_sidebar_layout(&test_spec(0), rt.sidebar_rect().unwrap()).item_rects;
    // Press on row 1, release on row 2 → no selection change.
    rt.pointer_down(rows[1].center_x(), rows[1].center_y());
    rt.pointer_up(rows[2].center_x(), rows[2].center_y());
    settle(&mut rt);
    let (top, _) = rt.sidebar_pill().unwrap();
    assert!(approx(top, rows[0].y), "cross-row press/release must not select, pill at {top}");
    // Press + release on row 2 → animated spring (in-flight value differs from target
    // before settle) and lands on row 2 after settle.
    rt.pointer_down(rows[2].center_x(), rows[2].center_y());
    rt.pointer_up(rows[2].center_x(), rows[2].center_y());
    rt.sync();
    rt.tick(1.0 / 60.0);
    let (mid, _) = rt.sidebar_pill().unwrap();
    assert!(mid > rows[0].y, "pill target already moved to row 2 (got {mid})");
    settle(&mut rt);
    let (top, bot) = rt.sidebar_pill().unwrap();
    assert!(approx(top, rows[2].y));
    assert!(approx(bot, rows[2].bottom()));
}

#[test]
fn sidebar_rows_scroll_with_the_wheel_when_they_overflow() {
    struct ManyItems;
    impl App for ManyItems {
        fn new(_cx: &mut AppCx) -> Self {
            Self
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let mut spec = SidebarSpec::new("GlassUI").section_title("项目");
            for i in 0..24 {
                spec = spec.item(SidebarItem::new(Icon::Folder, format!("项目 {i}")));
            }
            window_shell(spec, vstack(vec![text("detail")]).key("detail"))
        }
    }
    let mut rt = Runtime::mount::<ManyItems>(RuntimeOptions {
        viewport: (900.0, 420.0),
        ..RuntimeOptions::default()
    });
    rt.set_measure(Box::new(fake()));
    settle(&mut rt);
    let (offset, max) = rt.sidebar_scroll_offset().expect("sidebar scroll state");
    assert_eq!(offset, 0.0);
    assert!(max > 100.0, "24 rows must overflow a 420dp window, max = {max}");
    // Wheel down over the sidebar scrolls the navigation list.
    rt.wheel(60.0, 250.0, -3.0);
    settle(&mut rt);
    let (offset, max2) = rt.sidebar_scroll_offset().unwrap();
    assert!(offset > 100.0, "wheel must scroll the sidebar rows, offset = {offset}");
    assert_eq!(max, max2);
    // Wheel is clamped to max_scroll and never panics.
    rt.wheel(60.0, 250.0, -1000.0);
    settle(&mut rt);
    assert!((rt.sidebar_scroll_offset().unwrap().0 - max).abs() < 0.01);
}

// ---------------------------------------------------------------- chrome hit + window actions

#[test]
fn traffic_lights_emit_close_minimize_maximize_window_actions() {
    let mut rt = mount();
    let shell = Rect::new(0.0, 0.0, W, H);
    let lights = traffic_light_rects(shell, 232.0, 1.0);
    assert!(rt.window_actions().is_empty());
    rt.click(lights[0].center_x(), lights[0].center_y());
    assert_eq!(rt.take_window_actions(), vec![WindowAction::Close]);
    rt.click(lights[1].center_x(), lights[1].center_y());
    assert_eq!(rt.take_window_actions(), vec![WindowAction::Minimize]);
    rt.click(lights[2].center_x(), lights[2].center_y());
    assert_eq!(rt.take_window_actions(), vec![WindowAction::Maximize]);
    // Press on one bead and release on another: no action.
    rt.pointer_down(lights[0].center_x(), lights[0].center_y());
    rt.pointer_up(lights[1].center_x(), lights[1].center_y());
    assert!(rt.take_window_actions().is_empty());
    // Clicking the traffic lights never toggles the sidebar.
    assert!(!rt.sidebar_collapsed());
}

#[test]
fn chrome_hits_are_claimed_before_caption_drag_and_detail_events_still_work() {
    let mut rt = mount();
    let shell = Rect::new(0.0, 0.0, W, H);
    let lights = traffic_light_rects(shell, 232.0, 1.0);
    let toggle = sidebar_toggle_rect(shell, 232.0, 1.0);
    // Chrome controls report a hit (host returns HTCLIENT instead of HTCAPTION).
    assert!(rt.hit_test(lights[0].center_x(), lights[0].center_y()).is_some());
    assert!(rt.hit_test(lights[1].center_x(), lights[1].center_y()).is_some());
    assert!(rt.hit_test(lights[2].center_x(), lights[2].center_y()).is_some());
    assert!(rt.hit_test(toggle.center_x(), toggle.center_y()).is_some());
    // Empty detail header (top 44dp strip) has no hit → the host drags the window there.
    assert!(rt.hit_test(650.0, 12.0).is_none());
    // Sidebar rows claim their own hits.
    let rows = shell_sidebar_layout(&test_spec(0), rt.sidebar_rect().unwrap()).item_rects;
    assert!(rt.hit_test(rows[0].center_x(), rows[0].center_y()).is_some());
    // Detail controls still receive their own clicks.
    let btn = rt.rect_of_key("detail-btn").expect("detail button");
    let (x, y) = (btn.x + 8.0, btn.y + btn.h * 0.5);
    assert!(rt.hit_test(x, y).is_some());
    rt.click(x, y);
    settle(&mut rt);
    assert_eq!(status_of(&rt), "clicked", "detail button received the click");
    let btn = rt.rect_of_key("detail-btn").unwrap();
    assert!(btn.x >= 232.0, "detail must stay right of the docked sidebar");
    assert!(rt.window_actions().is_empty());
}

#[test]
fn window_shell_reflows_on_viewport_resize() {
    let mut rt = mount();
    rt.set_viewport(800.0, 560.0);
    settle(&mut rt);
    assert_eq!(rt.sidebar_rect().unwrap(), Rect::new(0.0, 0.0, 232.0, 560.0));
    assert_eq!(rt.detail_rect().unwrap(), Rect::new(232.0, 0.0, 568.0, 560.0));
    // Collapsed: detail fills the narrower window.
    rt.set_sidebar_collapsed(true);
    settle(&mut rt);
    assert_eq!(rt.sidebar_rect().unwrap(), Rect::new(0.0, 0.0, 0.0, 560.0));
    assert_eq!(rt.detail_rect().unwrap(), Rect::new(0.0, 0.0, 800.0, 560.0));
}

// ---------------------------------------------------------------- declarative state bridge

struct ReactiveApp;
impl App for ReactiveApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self
    }
    fn body(&mut self, cx: &mut Cx) -> Element {
        // The detail reacts to the runtime-owned sidebar state (no app State needed): when
        // the sidebar is collapsed the leading inset widens to clear traffic lights + capsule.
        let inset = if cx.sidebar_collapsed() { 124.0 } else { 0.0 };
        let detail = vstack(vec![
            rectangle().width(6.0 + inset).height(1.0).key("inset"),
            button("收起侧栏")
                .key("collapse-btn")
                .width(120.0)
                .height(32.0)
                .on_click_cx(|cx: &mut ActionCx| cx.toggle_sidebar()),
        ])
        .key("detail")
        .padding(16.0)
        .spacing(8.0);
        window_shell(
            SidebarSpec::new("GlassUI")
                .item(SidebarItem::new(Icon::Check, "任务清单"))
                .footer("GlassUI", "Ctrl+B"),
            detail,
        )
    }
}

#[test]
fn cx_sidebar_collapsed_reruns_body_and_action_cx_toggle_sidebar_collapses() {
    let mut rt = Runtime::mount::<ReactiveApp>(RuntimeOptions {
        viewport: (W, H),
        ..RuntimeOptions::default()
    });
    rt.set_measure(Box::new(fake()));
    settle(&mut rt);
    let inset = rt.rect_of_key("inset").expect("inset");
    assert_eq!(inset.w, 6.0, "expanded: no extra leading inset needed");
    // A button in the detail calls `ActionCx::toggle_sidebar` → collapse.
    let btn = rt.rect_of_key("collapse-btn").expect("collapse button");
    rt.click(btn.x + 8.0, btn.y + btn.h * 0.5);
    assert!(rt.sidebar_collapsed());
    settle(&mut rt);
    // The runtime re-ran `body` with `cx.sidebar_collapsed() == true` → inset widened to 130.
    assert_eq!(rt.rect_of_key("inset").unwrap().w, 130.0);
    assert_eq!(rt.sidebar_rect().unwrap().w, 0.0);
    // Ctrl+B (runtime default) expands it again and re-runs `body`.
    rt.key_down(b'B' as u16, true, false);
    assert!(!rt.sidebar_collapsed());
    settle(&mut rt);
    assert_eq!(rt.rect_of_key("inset").unwrap().w, 6.0);
    assert!(approx(rt.sidebar_rect().unwrap().w, 232.0));
}
