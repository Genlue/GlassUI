//! Declarative widget tests (no GPU needed): `picker` / `checkbox` / `radio_group` /
//! `stepper` / `progress` / `progress_ring` / `gauge` / chart family (`bar_chart`,
//! `area_chart`, `donut_chart`, `sparkline`) / `disclosure` — intrinsic layout sizes,
//! hit-testing, two-way bindings, keyboard behaviour, disabled state and animation.

use std::cell::RefCell;

use glass_view::layout::layout_elements;
use glass_view::prelude::*;
use glass_view::{Rect};
use glass_view::runtime::Runtime;

mod common;
use common::{approx, fake};

// ============================================================ pure layout

#[test]
fn layout_form_controls_intrinsic_sizes() {
    // FakeTextMeasure: 0.5 * size per char, line height 1.0 * size.
    let tree = vstack(vec![
        picker(State::new(0usize), &["标准", "混合", "卫星"]),
        checkbox(State::new(false), "接受条款"),
        radio_group(State::new(0usize), &["低", "中", "高"]),
        radio_group(State::new(0usize), &["是", "否"]).horizontal(true),
        stepper(State::new(1.0f32), 0.0..=10.0, 1.0),
    ])
    .align(Align::Start)
    .spacing(4.0)
    .frame(320.0, 420.0);
    let l = layout_elements(&tree, (500.0, 600.0), &fake());
    assert_eq!(l.root(), Rect::new(0.0, 0.0, 320.0, 420.0));

    let close = |r: Rect, x: f32, y: f32, w: f32, h: f32| {
        approx(r.x, x) && approx(r.y, y) && approx(r.w, w) && approx(r.h, h)
    };
    // picker: max(120, widest label 2 * 0.5 * 13.5 = 13.5 + 52) = 120 wide, 34.2 tall.
    assert!(close(l.rect(1), 0.0, 0.0, 120.0, 34.2));
    // checkbox: box 16 + gap 9 + label 4 * 0.5 * 13.5 = 27 -> 52 x 28.
    assert!(close(l.rect(2), 0.0, 38.2, 52.0, 28.0));
    // vertical radio: 22 + tail 4 + widest label 6.75 = 32.75 wide; 3 * 28 + 2 * 8 = 100 tall.
    assert!(close(l.rect(3), 0.0, 70.2, 32.75, 100.0));
    // horizontal radio: 2 slots * max(44, 22 + 4 + 6.75) = 88 wide, 28 tall.
    assert!(close(l.rect(4), 0.0, 174.2, 88.0, 28.0));
    // stepper: fixed 150 x 34.2.
    assert!(close(l.rect(5), 0.0, 206.2, 150.0, 34.2));

    // A longer option label widens the picker instead of clipping the text:
    // 16 chars * 0.5 * 13.5 = 108 + 52 = 160 > 120 (min).
    let long = layout_elements(
        &picker(State::new(0usize), &["abcdefghijklmnop", "b"]),
        (400.0, 300.0),
        &fake(),
    );
    assert!(close(long.root(), 0.0, 0.0, 160.0, 34.2));

    // A labelled stepper widens when the label + value area exceed the base width:
    // 7 chars * 0.5 * 13.5 = 47.25 -> 47.25 + 26 + 78 + 12 = 163.25 > 150.
    let lab = layout_elements(
        &stepper(State::new(1.0f32), 0.0..=10.0, 1.0).label("每次递增的数量"),
        (400.0, 300.0),
        &fake(),
    );
    assert!(approx(lab.root().w, 163.25));
    assert!(approx(lab.root().h, 34.2));
}

#[test]
fn layout_data_controls_and_disclosure_intrinsic_sizes() {
    let tree = vstack(vec![
        progress(0.4),
        progress(0.4).label("下载"),
        progress_ring(0.3, 44.0),
        progress_ring(0.3, f32::NAN),
        gauge(0.5),
        bar_chart(&[1.0, 2.0, 3.0]),
        area_chart(&[1.0, 2.0, 3.0]),
        donut_chart(&[1.0, 2.0, 3.0]),
        sparkline(&[1.0, 2.0, 3.0]),
        disclosure("标题", State::new(false), || text("内容").font_size(10.0)),
        disclosure("标题", State::new(true), || text("内容").font_size(10.0)),
    ])
    .align(Align::Start)
    .spacing(4.0)
    .frame(360.0, 720.0);
    let l = layout_elements(&tree, (500.0, 800.0), &fake());

    // progress: 200 x 14 unlabelled, 200 x 36 with a label row.
    assert_eq!(l.rect(1), Rect::new(0.0, 0.0, 200.0, 14.0));
    assert_eq!(l.rect(2), Rect::new(0.0, 18.0, 200.0, 36.0));
    // ring: size x size (non-finite size falls back to 44).
    assert_eq!(l.rect(3), Rect::new(0.0, 58.0, 44.0, 44.0));
    assert_eq!(l.rect(4), Rect::new(0.0, 106.0, 44.0, 44.0));
    // gauge 120 x 104; bar / area 180 x 110; donut 110 x 110; sparkline 90 x 28.
    assert_eq!(l.rect(5), Rect::new(0.0, 154.0, 120.0, 104.0));
    assert_eq!(l.rect(6), Rect::new(0.0, 262.0, 180.0, 110.0));
    assert_eq!(l.rect(7), Rect::new(0.0, 376.0, 180.0, 110.0));
    assert_eq!(l.rect(8), Rect::new(0.0, 490.0, 110.0, 110.0));
    assert_eq!(l.rect(9), Rect::new(0.0, 604.0, 90.0, 28.0));
    // disclosure closed (node index 10): only the 38dp header (width title 2 * 6.75 + 48).
    let closed = l.rect(10);
    assert!(approx(closed.y, 636.0));
    assert!(approx(closed.w, 61.5));
    assert!(approx(closed.h, 38.0));
    assert!(approx(l.rect(11).h, 38.0), "closed disclosure has no body node");
    // disclosure open (node index 12): header 38 + spacing 6 + text 10 = 54 tall.
    let open = l.rect(12);
    assert!(approx(open.y, 678.0));
    assert!(approx(open.w, 61.5));
    assert!(approx(open.h, 54.0));
    // 15 nodes: root + 9 controls + (closed root + header) + (open root + header + text).
    assert_eq!(l.rects.len(), 15);
}

// ============================================================ form App

struct FormApp {
    pick: State<usize>,
    checked: State<bool>,
    radio: State<usize>,
    amount: State<f32>,
    progress: State<f32>,
    ring: State<f32>,
    gauge: State<f32>,
    enabled: State<bool>,
    expanded: State<bool>,
    outside_hits: State<i32>,
}

type FormStates = (
    State<usize>,
    State<bool>,
    State<usize>,
    State<f32>,
    State<f32>,
    State<f32>,
    State<f32>,
    State<bool>,
    State<bool>,
    State<i32>,
);

thread_local! {
    static FORM: RefCell<Option<FormStates>> = const { RefCell::new(None) };
}

impl App for FormApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            pick: cx.use_state(|| 0usize),
            checked: cx.use_state(|| false),
            radio: cx.use_state(|| 1usize),
            amount: cx.use_state(|| 9.0f32),
            progress: cx.use_state(|| 0.25f32),
            ring: cx.use_state(|| 0.6f32),
            gauge: cx.use_state(|| 0.4f32),
            enabled: cx.use_state(|| true),
            expanded: cx.use_state(|| false),
            outside_hits: cx.use_state(|| 0i32),
        };
        FORM.with(|f| {
            *f.borrow_mut() = Some((
                app.pick.clone(),
                app.checked.clone(),
                app.radio.clone(),
                app.amount.clone(),
                app.progress.clone(),
                app.ring.clone(),
                app.gauge.clone(),
                app.enabled.clone(),
                app.expanded.clone(),
                app.outside_hits.clone(),
            ))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let enabled = self.enabled.get();
        let outside_hits = self.outside_hits.clone();
        vstack(vec![
            picker(self.pick.clone(), &["标准", "混合", "卫星"])
                .key("pick")
                .enabled(enabled),
            checkbox(self.checked.clone(), "接受条款")
                .key("check")
                .enabled(enabled),
            radio_group(self.radio.clone(), &["低", "中", "高"])
                .key("radio")
                .enabled(enabled),
            stepper(self.amount.clone(), 0.0..=10.0, 1.0)
                .key("stepper")
                .enabled(enabled),
            progress(self.progress.get()).key("progress"),
            progress(self.progress.get())
                .label("下载")
                .key("progress-label"),
            progress_ring(self.ring.get(), 44.0).key("ring"),
            gauge(self.gauge.get()).key("gauge"),
            bar_chart(&[3.0, 5.0, 2.0, 8.0]).key("bar"),
            area_chart(&[1.0, 4.0, 2.0, 6.0]).key("area"),
            donut_chart(&[4.0, 2.0, 6.0]).key("donut"),
            sparkline(&[2.0, 5.0, 3.0, 8.0, 6.0]).key("spark"),
            disclosure("高级选项", self.expanded.clone(), || {
                text("内部内容").key("disc-body")
            })
            .key("disc"),
            button("外部按钮")
                .key("outside")
                .on_click(move || outside_hits.update(|v| *v += 1)),
        ])
        .padding(10.0)
        .spacing(8.0)
    }
}

fn form_runtime() -> (Runtime, FormStates) {
    let mut rt = Runtime::new::<FormApp>((420.0, 920.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let states = FORM.with(|f| f.borrow().clone().unwrap());
    (rt, states)
}

#[test]
fn form_layout_rects_match_intrinsic_sizes() {
    let (rt, _st) = form_runtime();
    // Stretch cross axis: picker / checkbox / radio / progress / bar / area / disclosure
    // span the 400dp content width; stepper / ring / gauge / donut / sparkline stay intrinsic.
    let close = |key: &str, x: f32, y: f32, w: f32, h: f32| {
        let r = rt.rect_of_key(key).unwrap_or_else(|| panic!("missing {key}"));
        assert!(
            approx(r.x, x) && approx(r.y, y) && approx(r.w, w) && approx(r.h, h),
            "{key}: expected ({x}, {y}, {w}, {h}), got {r:?}"
        );
    };
    close("pick", 10.0, 10.0, 400.0, 34.2);
    close("check", 10.0, 52.2, 400.0, 28.0);
    close("radio", 10.0, 88.2, 400.0, 100.0);
    close("stepper", 10.0, 196.2, 150.0, 34.2);
    close("progress", 10.0, 238.4, 400.0, 14.0);
    close("progress-label", 10.0, 260.4, 400.0, 36.0);
    close("ring", 10.0, 304.4, 44.0, 44.0);
    close("gauge", 10.0, 356.4, 120.0, 104.0);
    close("bar", 10.0, 468.4, 400.0, 110.0);
    close("area", 10.0, 586.4, 400.0, 110.0);
    close("donut", 10.0, 704.4, 110.0, 110.0);
    close("spark", 10.0, 822.4, 90.0, 28.0);
    close("disc", 10.0, 858.4, 400.0, 38.0);
    close("outside", 10.0, 904.4, 400.0, 34.2);
    assert!(rt.id_of_key("disc-body").is_none(), "collapsed disclosure has no body node");
}

#[test]
fn picker_click_opens_selects_closes_and_esc_swallows() {
    let (mut rt, (pick, _checked, radio, _amount, _p, _r, _g, _en, _exp, outside)) = form_runtime();
    let picker_id = rt.id_of_key("pick").unwrap();
    assert!(!rt.picker_menu_open());
    assert!(rt.picker_menu_rect().is_none());
    assert!(rt.picker_menu_rows().is_empty());

    // --- click the trigger: opens the popup anchored to the trigger's visual rect ---
    rt.click(30.0, 26.0);
    assert!(rt.picker_menu_open());
    // anchor (10, 10, 400, 34.2), selected 0 -> base y = center 27.1 - (6 + 16) = 5.1, h = 3*32+12.
    let menu_rect = rt.picker_menu_rect().expect("picker menu open");
    assert!(
        approx(menu_rect.x, 10.0)
            && approx(menu_rect.y, 5.1)
            && approx(menu_rect.w, 400.0)
            && approx(menu_rect.h, 108.0),
        "picker menu rect: {menu_rect:?}"
    );
    let rows = rt.picker_menu_rows();
    for (row, y) in rows.iter().zip([11.1, 43.1, 75.1]) {
        assert!(
            approx(row.x, 16.0) && approx(row.y, y) && approx(row.w, 388.0) && approx(row.h, 32.0),
            "picker row: {row:?}"
        );
    }
    assert_eq!(rt.picker_open_id(), Some(picker_id));
    assert_eq!(pick.peek(), 0);

    // --- hover / click the third row: writes the binding and closes ---
    rt.pointer_move(30.0, 93.0);
    rt.click(30.0, 93.0);
    assert_eq!(pick.peek(), 2);
    assert!(!rt.picker_menu_open());
    assert!(rt.picker_menu_rect().is_none());
    rt.sync();

    // --- reopen: the selected row (index 2) now sits on the trigger's centre y ---
    rt.click(30.0, 26.0);
    assert!(rt.picker_menu_open());
    // base y = 27.1 - (6 + 2*32 + 16) = -58.9; rows start at base.y + 6 = -52.9.
    let menu_rect = rt.picker_menu_rect().expect("picker menu open");
    assert!(
        approx(menu_rect.x, 10.0)
            && approx(menu_rect.y, -58.9)
            && approx(menu_rect.w, 400.0)
            && approx(menu_rect.h, 108.0),
        "picker menu rect: {menu_rect:?}"
    );
    let row2 = rt.picker_menu_rows()[2];
    assert!(approx(row2.x, 16.0) && approx(row2.y, 11.1) && approx(row2.w, 388.0) && approx(row2.h, 32.0));

    // --- clicking outside closes the popup and is swallowed (radio / button untouched) ---
    assert!(rt.hit_test(100.0, 160.0).is_none(), "open picker popup blocks the tree");
    rt.click(100.0, 160.0);
    assert!(!rt.picker_menu_open());
    assert_eq!(pick.peek(), 2);
    assert_eq!(radio.peek(), 1, "outside click must not reach the radio group");
    assert_eq!(outside.peek(), 0);
    assert_eq!(rt.focused(), None);

    // --- Esc closes without changing the selection ---
    rt.click(30.0, 26.0);
    assert!(rt.picker_menu_open());
    rt.key_down(0x1B, false, false);
    assert!(!rt.picker_menu_open());
    assert_eq!(pick.peek(), 2);
    assert_eq!(outside.peek(), 0);

    // --- click the outside button while closed: normal click goes through ---
    rt.click(100.0, 930.0);
    assert_eq!(outside.peek(), 1);
}

#[test]
fn picker_keyboard_arrows_enter_space_and_tab() {
    let (mut rt, (pick, ..)) = form_runtime();
    // Clicking the trigger focuses it and opens the popup.
    rt.click(30.0, 26.0);
    assert_eq!(rt.focused(), rt.id_of_key("pick"));
    assert!(rt.picker_menu_open());

    // Cursor starts on the selected option (0): Down -> 1, Down -> 2, Up -> 1.
    rt.key_down(0x28, false, false); // Down
    rt.key_down(0x28, false, false); // Down -> 2
    rt.key_down(0x26, false, false); // Up -> 1
    // Tab never escapes an open picker popup.
    rt.key_down(0x09, false, false);
    assert!(rt.picker_menu_open());
    assert_eq!(rt.focused(), rt.id_of_key("pick"));
    // Enter activates the cursor row (1) and closes the popup.
    rt.key_down(0x0D, false, false);
    assert_eq!(pick.peek(), 1);
    assert!(!rt.picker_menu_open());
    rt.sync();

    // Esc closed the popup keeps focus on the trigger; Space reopens it.
    rt.click(30.0, 26.0);
    rt.key_down(0x1B, false, false);
    assert!(!rt.picker_menu_open());
    assert_eq!(rt.focused(), rt.id_of_key("pick"), "Esc keeps focus on the trigger");
    rt.key_down(0x20, false, false); // Space on the focused (closed) picker opens it
    assert!(rt.picker_menu_open());
    // Space inside the open popup selects the current option and closes.
    rt.key_down(0x20, false, false);
    assert!(!rt.picker_menu_open());
    assert_eq!(pick.peek(), 1);
}

#[test]
fn checkbox_click_whole_row_and_space_toggle_binding() {
    let (mut rt, (_pick, checked, ..)) = form_runtime();
    let id = rt.id_of_key("check").unwrap();
    assert!(!checked.peek());

    // Click on the label part of the row -> true, and the row takes keyboard focus.
    rt.click(100.0, 70.0);
    assert!(checked.peek());
    assert_eq!(rt.focused(), Some(id));
    rt.sync();

    // Click near the far right edge of the stretched row -> still toggles (whole row hits).
    rt.click(390.0, 70.0);
    assert!(!checked.peek());
    rt.sync();

    // Space on the focused checkbox toggles again (Enter too).
    rt.click(20.0, 70.0);
    assert!(checked.peek());
    rt.key_down(0x20, false, false);
    assert!(!checked.peek());
    rt.key_down(0x0D, false, false);
    assert!(checked.peek());
}

#[test]
fn radio_group_click_selects_option_and_hover_tracks_pointer() {
    let (mut rt, (_pick, _checked, radio, ..)) = form_runtime();
    assert_eq!(radio.peek(), 1, "initial selection from State");

    // Vertical rows: 28dp tall with 8dp gaps starting at y = 92 (row i at 92 + 36*i).
    rt.pointer_move(100.0, 178.0); // hover row 2
    rt.click(100.0, 178.0);
    assert_eq!(radio.peek(), 2);
    rt.sync();
    rt.click(100.0, 106.0); // row 0
    assert_eq!(radio.peek(), 0);
    rt.sync();
    rt.click(390.0, 142.0); // row 1, far right of the stretched group
    assert_eq!(radio.peek(), 1);

    // Clicking the gap between rows does not change the selection.
    rt.click(100.0, 124.0);
    assert_eq!(radio.peek(), 1);
}

#[test]
fn stepper_plus_minus_clamps_to_range_and_ignores_value_area() {
    let (mut rt, (_pick, _checked, _radio, amount, ..)) = form_runtime();
    assert_eq!(amount.peek(), 9.0);
    // Capsule: min(78, 150) = 78 wide, right-aligned at x = 160 -> minus center ~101.5,
    // plus center ~140.5, both at y = 219.
    let plus_x = 140.5;
    let minus_x = 101.5;

    rt.click(plus_x, 219.0);
    assert_eq!(amount.peek(), 10.0);
    rt.sync();
    rt.click(plus_x, 219.0); // already at max -> clamped, stays 10
    assert_eq!(amount.peek(), 10.0);
    rt.sync();
    rt.click(minus_x, 219.0);
    assert_eq!(amount.peek(), 9.0);
    rt.sync();

    // Clicking the value text area (left of the capsule) changes nothing.
    rt.click(30.0, 219.0);
    assert_eq!(amount.peek(), 9.0);
    rt.sync();

    // At the lower bound minus clamps to 0; plus then steps by 1.
    amount.set(0.0);
    rt.sync();
    rt.click(minus_x, 219.0);
    assert_eq!(amount.peek(), 0.0);
    rt.click(plus_x, 219.0);
    assert_eq!(amount.peek(), 1.0);
}

#[test]
fn disabled_controls_ignore_clicks_and_open_picker_closes_when_disabled() {
    let (mut rt, (pick, checked, radio, amount, _p, _r, _g, enabled, _e, _o)) = form_runtime();
    enabled.set(false);
    rt.sync();

    for (x, y) in [(30.0, 26.0), (100.0, 70.0), (100.0, 178.0), (140.5, 219.0)] {
        assert!(rt.hit_test(x, y).is_none(), "disabled control must not be hittable at {x},{y}");
        rt.click(x, y);
    }
    assert_eq!(pick.peek(), 0);
    assert!(!checked.peek());
    assert_eq!(radio.peek(), 1);
    assert_eq!(amount.peek(), 9.0);
    assert!(!rt.picker_menu_open());

    // Re-enabled: the same clicks work again.
    enabled.set(true);
    rt.sync();
    rt.click(30.0, 26.0);
    assert!(rt.picker_menu_open());
    rt.key_down(0x1B, false, false);
    rt.click(100.0, 70.0);
    assert!(checked.peek());

    // Opening a picker and then disabling it closes the popup on the next sync.
    rt.click(30.0, 26.0);
    assert!(rt.picker_menu_open());
    enabled.set(false);
    rt.sync();
    assert!(!rt.picker_menu_open(), "disabled picker popup must not linger");
    assert!(rt.picker_menu_rect().is_none());
}

#[test]
fn disclosure_click_space_transition_and_collapse() {
    let (mut rt, (.., expanded, _outside)) = form_runtime();
    assert!(!expanded.peek());
    assert!(rt.id_of_key("disc-body").is_none());

    // --- click the header: expanded, body enters with a fade + rise transition ---
    rt.click(100.0, 880.0);
    assert!(expanded.peek());
    rt.sync();
    assert!(rt.focused().is_some(), "header row takes focus on click");
    assert_ne!(rt.focused(), rt.id_of_key("disc"), "focus lands on the header, not the container");
    let body_id = rt.id_of_key("disc-body").expect("body present when expanded");
    assert!(body_id > 0);
    let entering = rt.rect_of_key("disc-body").unwrap();
    assert!(approx(entering.y, 912.4), "enter transition starts 10dp lower: {entering:?}");
    assert!(approx(entering.h, 14.4));
    assert!(rt.opacity_of_key("disc-body").unwrap() < 0.05);
    // The disclosure container grew by header 38 + spacing 6 + body 14.4 = 58.4.
    assert!(approx(rt.rect_of_key("disc").unwrap().h, 58.4));

    rt.settle_animations();
    let settled = rt.rect_of_key("disc-body").unwrap();
    assert!(approx(settled.y, 902.4));
    assert!(approx(settled.w, 400.0));
    assert!(approx(rt.opacity_of_key("disc-body").unwrap(), 1.0));

    // --- click the header again: collapse -> body leaves as a ghost, then released ---
    rt.click(100.0, 880.0);
    assert!(!expanded.peek());
    rt.sync();
    assert!(rt.id_of_key("disc-body").is_none());
    assert!(rt.ghost_count() >= 1, "removed body fades out as a ghost");
    assert!(approx(rt.rect_of_key("disc").unwrap().h, 38.0));
    rt.settle_animations();
    assert_eq!(rt.ghost_count(), 0, "settle_animations releases the exit ghost");

    // --- keyboard: Space on the focused header toggles closed -> open ---
    rt.key_down(0x20, false, false);
    assert!(expanded.peek());
    rt.sync();
    assert!(rt.id_of_key("disc-body").is_some());
    rt.key_down(0x20, false, false);
    assert!(!expanded.peek());
    rt.settle_animations();
    assert!(rt.id_of_key("disc-body").is_none());
}

// ============================================================ progress animation

struct ProgressApp {
    plain: State<f32>,
    anim: State<f32>,
}

thread_local! {
    static PROGRESS: RefCell<Option<(State<f32>, State<f32>)>> = const { RefCell::new(None) };
}

impl App for ProgressApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            plain: cx.use_state(|| 0.2f32),
            anim: cx.use_state(|| 0.2f32),
        };
        PROGRESS.with(|p| *p.borrow_mut() = Some((app.plain.clone(), app.anim.clone())));
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            progress(self.plain.get()).key("plain"),
            progress(self.anim.get())
                .animation(SpringSpec::snappy(0.25))
                .key("anim"),
            progress_ring(self.anim.get(), 40.0)
                .animation(SpringSpec::smooth(0.3))
                .key("ring"),
        ])
        .padding(10.0)
    }
}

#[test]
fn progress_animation_springs_only_with_animation_modifier_and_settles() {
    let mut rt = Runtime::new::<ProgressApp>((320.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (plain, anim) = PROGRESS.with(|p| p.borrow().clone().unwrap());
    // The first tick after mounting flushes the initial redraw flag; then the frame is clean.
    let _ = rt.tick(0.016);
    assert!(!rt.tick(0.016), "clean frame requests no redraw");

    // Change both values: only the `.animation(..)` progress / ring springs keep ticking.
    plain.set(0.9);
    anim.set(0.85);
    assert!(rt.tick(0.016), "state change drives a frame");
    let mut frames = 0;
    while rt.tick(0.016) && frames < 400 {
        frames += 1;
    }
    assert!(frames > 0, "animated progress must request follow-up frames");
    assert!(frames < 400, "springs must converge (got {frames} frames)");
    assert!(!rt.tick(0.016), "settled progress stops requesting frames");

    // Layout is unchanged by the value change (only painted fill changes).
    assert_eq!(rt.rect_of_key("plain").unwrap().w, 300.0);
    assert_eq!(rt.rect_of_key("ring").unwrap().w, 40.0);

    // settle_animations snaps every spring immediately.
    plain.set(0.1);
    anim.set(0.05);
    rt.settle_animations();
    assert!(!rt.tick(0.016));
}

// ============================================================ degenerate data

struct DegenerateApp;

impl App for DegenerateApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            progress(f32::NAN).key("p-nan"),
            progress(2.5).key("p-over"),
            progress(-3.0).key("p-under"),
            progress_ring(0.0, 0.0).key("ring-min"),
            progress_ring(f32::NAN, f32::NAN).key("ring-nan"),
            gauge(f32::INFINITY).key("gauge-inf"),
            bar_chart(&[]).key("bar-empty"),
            bar_chart(&[0.0, 0.0, 0.0]).key("bar-zero"),
            bar_chart(&[-2.0, 3.0, f32::NAN]).key("bar-mixed"),
            area_chart(&[5.0]).key("area-single"),
            area_chart(&[]).key("area-empty"),
            area_chart(&[-1.0, -2.0, -3.0]).key("area-neg"),
            donut_chart(&[]).key("donut-empty"),
            donut_chart(&[0.0, 0.0]).key("donut-zero"),
            donut_chart(&[-1.0, f32::NAN, 2.0]).key("donut-mixed"),
            sparkline(&[3.0]).key("spark-single"),
            sparkline(&[]).key("spark-empty"),
            sparkline(&[f32::NAN, 1.0, f32::INFINITY]).key("spark-mixed"),
        ])
        .padding(12.0)
        .spacing(6.0)
    }
}

#[test]
fn degenerate_progress_gauge_and_chart_data_do_not_panic_and_keep_sizes() {
    let mut rt = Runtime::new::<DegenerateApp>((400.0, 1400.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    // Every keyed widget lays out to a finite, positive rect even for empty / single /
    // negative / all-zero / NaN input.
    for key in [
        "p-nan", "p-over", "p-under", "ring-min", "ring-nan", "gauge-inf", "bar-empty",
        "bar-zero", "bar-mixed", "area-single", "area-empty", "area-neg", "donut-empty",
        "donut-zero", "donut-mixed", "spark-single", "spark-empty", "spark-mixed",
    ] {
        let r = rt.rect_of_key(key).unwrap_or_else(|| panic!("missing key {key}"));
        assert!(r.w.is_finite() && r.h.is_finite() && r.w > 0.0 && r.h > 0.0, "{key}: {r:?}");
    }
    // Degenerate input must not change intrinsic sizes.
    assert_eq!(rt.rect_of_key("ring-min").unwrap().w, 8.0, "ring size clamps to 8");
    assert_eq!(rt.rect_of_key("ring-nan").unwrap().w, 44.0, "non-finite size -> 44");
    assert_eq!(rt.rect_of_key("bar-empty").unwrap().h, 110.0);
    assert_eq!(rt.rect_of_key("area-single").unwrap().h, 110.0);
    assert_eq!(rt.rect_of_key("donut-mixed").unwrap().w, 110.0);
    assert_eq!(rt.rect_of_key("spark-mixed").unwrap().h, 28.0);
    // Settling is a no-op (no springs involved) and must not panic either.
    rt.settle_animations();
    rt.tick(0.016);
}

// ============================================================ explicit sizes / modifiers

struct SizedApp;

impl App for SizedApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            picker(State::new(1usize), &["甲", "乙", "丙"])
                .key("p")
                .width(160.0)
                .height(36.0),
            checkbox(State::new(true), "记住我").key("c"),
            radio_group(State::new(0usize), &["是", "否"])
                .key("r")
                .horizontal(true),
            progress(0.5).key("pr").height(20.0),
            progress_ring(0.25, 60.0).key("ring").width(80.0).height(40.0),
            gauge(0.7).key("g").label("温度").width(200.0).height(150.0),
            bar_chart(&[1.0])
                .key("bar")
                .frame(240.0, 90.0)
                .fg(ColorF::from_hex(0x22C55E)),
            area_chart(&[1.0, 2.0]).key("area").height(60.0),
            donut_chart(&[1.0, 2.0, 3.0]).key("donut").frame(90.0, 90.0),
            sparkline(&[1.0, 2.0]).key("spark").width(120.0),
        ])
        .padding(12.0)
        .spacing(6.0)
        .align(Align::Start)
    }
}

#[test]
fn explicit_width_height_frame_and_keys_override_intrinsic_sizes() {
    let mut rt = Runtime::new::<SizedApp>((500.0, 720.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    assert_eq!(rt.rect_of_key("p").unwrap(), Rect::new(12.0, 12.0, 160.0, 36.0));
    // checkbox "记住我" 3 chars -> 16 + 9 + 3*0.5*13.5 = 45.25 x 28.
    assert_eq!(rt.rect_of_key("c").unwrap(), Rect::new(12.0, 54.0, 45.25, 28.0));
    // horizontal radio: 2 slots * 44 = 88 x 28.
    assert_eq!(rt.rect_of_key("r").unwrap(), Rect::new(12.0, 88.0, 88.0, 28.0));
    assert_eq!(rt.rect_of_key("pr").unwrap(), Rect::new(12.0, 122.0, 200.0, 20.0));
    assert_eq!(rt.rect_of_key("ring").unwrap(), Rect::new(12.0, 148.0, 80.0, 40.0));
    assert_eq!(rt.rect_of_key("g").unwrap(), Rect::new(12.0, 194.0, 200.0, 150.0));
    assert_eq!(rt.rect_of_key("bar").unwrap(), Rect::new(12.0, 350.0, 240.0, 90.0));
    assert_eq!(rt.rect_of_key("area").unwrap(), Rect::new(12.0, 446.0, 180.0, 60.0));
    assert_eq!(rt.rect_of_key("donut").unwrap(), Rect::new(12.0, 512.0, 90.0, 90.0));
    assert_eq!(rt.rect_of_key("spark").unwrap(), Rect::new(12.0, 608.0, 120.0, 28.0));
    // `.key` identity resolves through `id_of_key`.
    assert!(rt.id_of_key("bar").is_some());
    assert_eq!(rt.id_of_key("missing"), None);
}

// ============================================================ horizontal radio hit test

struct HorizontalRadioApp {
    choice: State<usize>,
}

thread_local! {
    static HRADIO: RefCell<Option<State<usize>>> = const { RefCell::new(None) };
}

impl App for HorizontalRadioApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            choice: cx.use_state(|| 0usize),
        };
        HRADIO.with(|c| *c.borrow_mut() = Some(app.choice.clone()));
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![radio_group(self.choice.clone(), &["是", "否"])
            .key("hr")
            .horizontal(true)
            .width(120.0)])
        .padding(10.0)
        .align(Align::Start)
    }
}

#[test]
fn horizontal_radio_group_hit_tests_equal_slots() {
    let mut rt = Runtime::new::<HorizontalRadioApp>((200.0, 120.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let choice = HRADIO.with(|c| c.borrow().clone().unwrap());
    assert_eq!(rt.rect_of_key("hr").unwrap(), Rect::new(10.0, 10.0, 120.0, 28.0));
    // Equal slots: 60dp each -> option 0 spans x 10..70, option 1 spans x 70..130.
    rt.click(40.0, 20.0);
    assert_eq!(choice.peek(), 0);
    rt.click(100.0, 20.0);
    assert_eq!(choice.peek(), 1);
    rt.sync();
    rt.click(40.0, 20.0);
    assert_eq!(choice.peek(), 0);
    // Clicking below the 28dp row does not select anything.
    rt.click(100.0, 60.0);
    assert_eq!(choice.peek(), 0);
}
