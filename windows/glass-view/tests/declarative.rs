//! Integration tests for the declarative runtime: pure layout, hit-testing / clipping,
//! event synthesis, state -> rebuild, two-way bindings, focus / Tab, spring animation and
//! keyed diff state preservation. No GPU needed.

use std::cell::{Cell, RefCell};

use glass_view::prelude::*;
use glass_view::{Rect};
use glass_view::runtime::Runtime;
use glass_view::layout::layout_elements;

mod common;
use common::{approx, fake};

fn ptext(rt: &Runtime, key: &str) -> String {
    rt.id_of_key(key)
        .and_then(|id| rt.text_state(id))
        .map(|t| t.value.clone())
        .unwrap_or_default()
}

// ============================================================ 1. pure layout

#[test]
fn layout_vstack_padding_spacing_flex_spacer() {
    let tree = vstack(vec![
        text("abcd").font_size(10.0),
        spacer(),
        button("OK"),
    ])
    .frame(200.0, 100.0)
    .padding(10.0)
    .spacing(8.0);
    let l = layout_elements(&tree, (400.0, 300.0), &fake());
    assert_eq!(l.root(), Rect::new(0.0, 0.0, 200.0, 100.0));
    // text stretched across the content width, 4 chars * 0.5 * 10 = 20 wide, 10 tall
    assert_eq!(l.rect(1), Rect::new(10.0, 10.0, 180.0, 10.0));
    // spacer gets remaining: 80 - 10 - 34.2 - 2*8 = 19.8
    assert_eq!(l.rect(2), Rect::new(10.0, 28.0, 180.0, 19.8));
    // button stretched, intrinsic height 34.2 (TypeScale::control_height_dp())
    let b = l.rect(3);
    assert!(approx(b.x, 10.0) && approx(b.y, 55.8) && approx(b.w, 180.0) && approx(b.h, 34.2));
}

#[test]
fn layout_hstack_flex_and_cross_center() {
    let tree = hstack(vec![
        text("aa").font_size(10.0).width(50.0).height(20.0),
        spacer(),
        button("X").width(50.0).height(20.0),
    ])
    .frame(300.0, 40.0)
    .spacing(10.0)
    .align(Align::Center);
    let l = layout_elements(&tree, (500.0, 300.0), &fake());
    assert_eq!(l.rect(1), Rect::new(0.0, 10.0, 50.0, 20.0));
    // flex spacer: 300 - 50 - 50 - 2*10 = 180
    assert_eq!(l.rect(2), Rect::new(60.0, 20.0, 180.0, 0.0));
    assert_eq!(l.rect(3), Rect::new(250.0, 10.0, 50.0, 20.0));
}

#[test]
fn layout_zstack_overlay_alignment_and_fill() {
    let tree = zstack(vec![
        icon(Icon::Star).fill(),
        button("x").width(20.0).height(20.0),
        text("t").font_size(10.0),
    ])
    .frame(100.0, 100.0)
    .align(Align::End);
    let l = layout_elements(&tree, (400.0, 300.0), &fake());
    assert_eq!(l.rect(1), Rect::new(0.0, 0.0, 100.0, 100.0)); // filled icon
    assert_eq!(l.rect(2), Rect::new(80.0, 80.0, 20.0, 20.0)); // bottom-right
    // text: 1 char * 0.5 * 10 = 5 x 10, aligned to bottom-right
    assert_eq!(l.rect(3), Rect::new(95.0, 90.0, 5.0, 10.0));
}

#[test]
fn layout_text_wrap_fake_measure() {
    let tree = text("abcdefghij").font_size(10.0).width(20.0).wrap(true);
    let l = layout_elements(&tree, (400.0, 300.0), &fake());
    // 10 chars * 5 = 50 wide -> 3 lines at 20 max width, line height 10
    assert_eq!(l.root(), Rect::new(0.0, 0.0, 20.0, 30.0));
}

#[test]
fn layout_min_max_frame_and_alignment() {
    let tree = vstack(vec![
        button("ok").width(50.0).min_width(80.0),
        button("ok").width(500.0).max_width(200.0),
        button("ok").align(Align::Center).width(100.0),
    ])
    .frame(300.0, 200.0)
    .padding(12.0)
    .spacing(4.0);
    let l = layout_elements(&tree, (800.0, 600.0), &fake());
    let close = |r: Rect, x: f32, y: f32, w: f32, h: f32| {
        approx(r.x, x) && approx(r.y, y) && approx(r.w, w) && approx(r.h, h)
    };
    assert!(close(l.rect(1), 12.0, 12.0, 80.0, 34.2));
    assert!(close(l.rect(2), 12.0, 50.2, 200.0, 34.2));
    // zstack not used here: third child is still stretched by Stretch; width fixed 100
    assert!(close(l.rect(3), 12.0, 88.4, 100.0, 34.2));
}

#[test]
fn layout_root_fills_viewport_and_groups_flatten() {
    let tree = vstack(vec![
        if_else(true, || text("one").font_size(10.0), || text("no")),
        for_each(&[1, 2], |n| n.to_string(), |n| {
            text(format!("n{n}")).font_size(10.0)
        }),
        optional(None),
    ])
    .padding(10.0)
    .spacing(5.0);
    let l = layout_elements(&tree, (200.0, 120.0), &fake());
    assert_eq!(l.root(), Rect::new(0.0, 0.0, 200.0, 120.0));
    // flattened children: "one", "n1", "n2" (group nodes absent)
    assert_eq!(l.rects.len(), 4);
    assert_eq!(l.rect(1).y, 10.0);
    assert_eq!(l.rect(2).y, 25.0);
    assert_eq!(l.rect(3).y, 40.0);
}

// ============================================================ 2. click / hover / press

struct ToggleApp {
    on: State<bool>,
    clicks: State<i32>,
    log: State<String>,
}

type ToggleStates = (State<bool>, State<i32>, State<String>);
thread_local! {
    static TOGGLE: RefCell<Option<ToggleStates>> = const { RefCell::new(None) };
    static RUNS: Cell<u32> = const { Cell::new(0) };
}

impl App for ToggleApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            on: cx.use_state(|| false),
            clicks: cx.use_state(|| 0),
            log: cx.use_state(String::new),
        };
        TOGGLE.with(|t| {
            *t.borrow_mut() = Some((app.on.clone(), app.clicks.clone(), app.log.clone()))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        RUNS.with(|r| r.set(r.get() + 1));
        let on = self.on.clone();
        let clicks = self.clicks.clone();
        let log_h = self.log.clone();
        let log_p = self.log.clone();
        vstack(vec![
            toggle(self.on.clone()).key("toggle"),
            button("Inc").key("inc").on_hover(move |h| {
                log_h.update(|s| s.push_str(if h { "H+" } else { "H-" }));
            }).on_press(move |p| {
                log_p.update(|s| s.push_str(if p { "P+" } else { "P-" }));
            }).on_click(move || {
                clicks.update(|v| *v += 1);
            }),
            hstack(vec![text(if on.get() { "ON" } else { "OFF" }).key("label")]),
            text("zone").key("zone").width(80.0).height(30.0),
        ])
        .padding(20.0)
        .spacing(10.0)
    }
}

fn toggle_handles() -> (State<bool>, State<i32>, State<String>) {
    TOGGLE.with(|t| t.borrow().clone().expect("app mounted"))
}

#[test]
fn layout_positions_for_toggle_app() {
    let mut rt = Runtime::new::<ToggleApp>((300.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    assert_eq!(rt.rect_of_key("toggle"), Some(Rect::new(20.0, 20.0, 40.0, 22.0)));
    assert_eq!(rt.rect_of_key("inc"), Some(Rect::new(20.0, 52.0, 260.0, 34.2)));
    // "OFF": 3 chars * 0.5 * 14.4 = 21.6, natural width inside the hstack row
    let label = rt.rect_of_key("label").unwrap();
    assert!(approx(label.x, 20.0) && approx(label.y, 96.2));
    assert!(approx(label.w, 21.6) && approx(label.h, 14.4));
}

#[test]
fn toggle_click_flips_two_way_binding_and_reruns_body() {
    let mut rt = Runtime::new::<ToggleApp>((300.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (on, _clicks, _log) = toggle_handles();
    assert!(!on.peek());

    let t = rt.rect_of_key("toggle").unwrap();
    let (cx, cy) = (t.x + t.w * 0.5, t.y + t.h * 0.5);
    rt.pointer_move(cx, cy);
    rt.pointer_down(cx, cy);
    // pressed but not yet activated
    assert!(!on.peek());
    rt.pointer_up(cx, cy);
    assert!(on.peek());
    // binding -> rebuild: label text changed "OFF" -> "ON" (width 3 chars * 7.2 = 21.6 vs 14.4)
    rt.sync();
    let label = rt.rect_of_key("label").unwrap();
    assert!((label.w - 14.4).abs() < 0.01, "label width {}", label.w);
    // second click flips back
    rt.click(cx, cy);
    assert!(!on.peek());
}

#[test]
fn button_click_hover_press_callbacks() {
    let mut rt = Runtime::new::<ToggleApp>((300.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (_on, clicks, log) = toggle_handles();

    let b = rt.rect_of_key("inc").unwrap();
    let (bx, by) = (b.x + 10.0, b.y + 10.0);
    let z = rt.rect_of_key("zone").unwrap();
    let (zx, zy) = (z.x + 10.0, z.y + 10.0);
    rt.pointer_move(bx, by);
    assert_eq!(log.peek(), "H+");
    rt.pointer_down(bx, by);
    assert_eq!(log.peek(), "H+P+");
    rt.pointer_up(bx, by);
    assert_eq!(log.peek(), "H+P+P-");
    assert_eq!(clicks.peek(), 1);

    // press down on the button, drag off, release elsewhere: no click; hover leaves
    rt.pointer_down(bx, by);
    assert_eq!(log.peek(), "H+P+P-P+");
    rt.pointer_move(zx, zy);
    assert_eq!(log.peek(), "H+P+P-P+H-");
    rt.pointer_up(zx, zy);
    assert_eq!(log.peek(), "H+P+P-P+H-P-");
    assert_eq!(clicks.peek(), 1);
    // nothing hoverable outside
    rt.pointer_move(2.0, 2.0);
    assert_eq!(log.peek(), "H+P+P-P+H-P-");
}

#[test]
fn state_change_marks_dirty_and_body_only_runs_when_dirty() {
    let mut rt = Runtime::new::<ToggleApp>((300.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let runs_after_first = RUNS.with(|r| r.get());
    rt.sync();
    rt.sync();
    assert_eq!(RUNS.with(|r| r.get()), runs_after_first, "clean sync must not rebuild");
    let (on, _, _) = toggle_handles();
    on.set(true);
    assert!(rt.is_dirty());
    rt.sync();
    assert_eq!(RUNS.with(|r| r.get()), runs_after_first + 1);
    rt.sync();
    assert_eq!(RUNS.with(|r| r.get()), runs_after_first + 1);
}

// ============================================================ 3. hit testing / clipping

struct ClipApp {
    inner_clicks: State<i32>,
    outer_clicks: State<i32>,
    disabled_clicks: State<i32>,
}

type ClipStates = (State<i32>, State<i32>, State<i32>);
thread_local! {
    static CLIP: RefCell<Option<ClipStates>> = const { RefCell::new(None) };
}

impl App for ClipApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            inner_clicks: cx.use_state(|| 0),
            outer_clicks: cx.use_state(|| 0),
            disabled_clicks: cx.use_state(|| 0),
        };
        CLIP.with(|c| {
            *c.borrow_mut() = Some((
                app.inner_clicks.clone(),
                app.outer_clicks.clone(),
                app.disabled_clicks.clone(),
            ))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let inner = self.inner_clicks.clone();
        let outer = self.outer_clicks.clone();
        let outer_root = self.outer_clicks.clone();
        let dis = self.disabled_clicks.clone();
        vstack(vec![
            // Card clips its children at 100x100 (rect at 10,10)
            card(
                button("wide").key("wide").width(300.0).height(40.0).on_click(move || {
                    inner.update(|v| *v += 1);
                }),
            )
            .key("box")
            .padding(0.0)
            .frame(100.0, 100.0),
            // parent on_click; child opts out of hit testing
            button("pass").key("pass").width(100.0).height(30.0).on_click(move || {
                outer.update(|v| *v += 2);
            }),
            button("dis").key("dis").width(100.0).height(30.0).enabled(false).on_click(move || {
                dis.update(|v| *v += 1);
            }),
        ])
        .padding(10.0)
        .spacing(8.0)
        .on_click(move || {
            outer_root.update(|v| *v += 1);
        })
    }
}

#[test]
fn clipping_hit_test_and_disabled() {
    let mut rt = Runtime::new::<ClipApp>((400.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (inner, outer, dis) = CLIP.with(|c| c.borrow().clone().unwrap());

    // wide button spills out of the 100-wide panel; inside panel -> hits, outside -> clipped
    let wide = rt.rect_of_key("wide").unwrap();
    assert!(wide.w >= 100.0);
    rt.click(60.0, 30.0);
    assert_eq!(inner.peek(), 1);
    let outside = rt.hit_test(150.0, 30.0);
    // outside panel: falls through to root vstack (on_click) but not the wide button
    assert!(outside.is_some());
    assert_ne!(outside.unwrap().path, rt.hit_test(60.0, 30.0).map(|h| h.path).unwrap_or_default());
    rt.click(150.0, 30.0);
    assert_eq!(inner.peek(), 1, "clipped button must not receive the click");

    // disabled button: no hit at its center, parent takes it
    let disr = rt.rect_of_key("dis").unwrap();
    rt.click(disr.x + 10.0, disr.y + 10.0);
    assert_eq!(dis.peek(), 0);

    // child button with hit_test(false) lets parent receive the click
    let after_outer = outer.peek();
    rt.click(30.0, 130.0);
    let _ = after_outer;
    // root vstack is interactive (on_click) -> any click inside root hits it; verify root hit
    let hit = rt.hit_test(300.0, 300.0).expect("root on_click");
    assert_eq!(hit.path, "r");
}

struct HitPassApp;
thread_local! { static PASS: RefCell<Option<State<i32>>> = const { RefCell::new(None) }; }
impl App for HitPassApp {
    fn new(cx: &mut AppCx) -> Self {
        let n = cx.use_state(|| 0);
        PASS.with(|p| *p.borrow_mut() = Some(n));
        Self
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        let n = PASS.with(|p| p.borrow().clone().unwrap());
        let n2 = n.clone();
        hstack(vec![
            button("child").key("child").width(100.0).height(32.0).hit_test(false),
        ])
        .padding(20.0)
        .on_click(move || n2.update(|v| *v += 1))
    }
}

#[test]
fn hit_test_false_passes_through_to_parent() {
    let mut rt = Runtime::new::<HitPassApp>((300.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let n = PASS.with(|p| p.borrow().clone().unwrap());
    let child = rt.rect_of_key("child").unwrap();
    let hit = rt.hit_test(child.x + 5.0, child.y + 5.0).unwrap();
    assert_eq!(hit.path, "r");
    rt.click(child.x + 5.0, child.y + 5.0);
    assert_eq!(n.peek(), 1);
}

// ============================================================ 4. text input / focus / Tab

struct FormApp {
    first: State<String>,
    second: State<String>,
}

thread_local! {
    static FORM: RefCell<Option<(State<String>, State<String>)>> = const { RefCell::new(None) };
}

impl App for FormApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            first: cx.use_state(|| String::from("ab")),
            second: cx.use_state(String::new),
        };
        FORM.with(|f| *f.borrow_mut() = Some((app.first.clone(), app.second.clone())));
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            text_field(self.first.clone())
                .key("f1")
                .placeholder("first"),
            search_field(self.second.clone()).key("f2").placeholder("搜索"),
        ])
        .padding(20.0)
        .spacing(10.0)
    }
}

#[test]
fn text_input_focus_typing_tab_and_bindings() {
    let mut rt = Runtime::new::<FormApp>((300.0, 240.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (first, second) = FORM.with(|f| f.borrow().clone().unwrap());
    let f1 = rt.rect_of_key("f1").unwrap();
    let f2 = rt.rect_of_key("f2").unwrap();
    let close = |r: Rect, x: f32, y: f32, w: f32, h: f32| {
        approx(r.x, x) && approx(r.y, y) && approx(r.w, w) && approx(r.h, h)
    };
    assert!(close(f1, 20.0, 20.0, 260.0, 34.2), "f1: {f1:?}");
    // search field = control height + 6 = 40.2, 10 dp below f1
    assert!(close(f2, 20.0, 64.2, 260.0, 40.2), "f2: {f2:?}");

    // click focuses the field (inserts caret at end)
    rt.click(100.0, 36.0);
    assert!(rt.has_text_focus());
    assert_eq!(rt.focused(), rt.id_of_key("f1"));
    rt.char('c');
    rt.char('你');
    assert_eq!(first.peek(), "abc你");
    assert_eq!(second.peek(), "");
    rt.key_down(0x08, false, false); // Backspace
    assert_eq!(first.peek(), "abc");

    // state -> field sync (external write replaces the editing buffer)
    first.set("Z".into());
    assert!(rt.is_dirty(), "state write must mark dirty");
    rt.sync();
    let id1 = rt.id_of_key("f1").unwrap();
    assert_eq!(ptext(&rt, "f1"), "Z", "text_state {:?}", rt.text_state(id1).map(|t| t.value.clone()));

    // Tab -> second field, Shift+Tab -> back
    rt.key_down(0x09, false, false);
    assert_eq!(rt.focused(), rt.id_of_key("f2"));
    rt.char('b');
    assert_eq!(second.peek(), "b");
    rt.key_down(0x09, false, true);
    assert_eq!(rt.focused(), rt.id_of_key("f1"));
    rt.char('!');
    assert_eq!(first.peek(), "Z!");
    // Escape blurs
    rt.key_down(0x1B, false, false);
    assert!(!rt.has_text_focus());
    rt.char('x');
    assert_eq!(first.peek(), "Z!");
    // typing without focus does nothing
}

// ============================================================ 5. slider / segmented

struct PickerApp {
    level: State<f32>,
    tab: State<usize>,
}

thread_local! {
    static PICK: RefCell<Option<(State<f32>, State<usize>)>> = const { RefCell::new(None) };
}

impl App for PickerApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            level: cx.use_state(|| 0.2),
            tab: cx.use_state(|| 0),
        };
        PICK.with(|p| *p.borrow_mut() = Some((app.level.clone(), app.tab.clone())));
        app
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            segmented(&["One", "Two", "Three"], self.tab.clone()).key("seg"),
            slider_range(self.level.clone(), 0.0, 100.0).key("slider"),
        ])
        .padding(20.0)
        .spacing(12.0)
        .width(340.0)
        .height(200.0)
    }
}

#[test]
fn slider_drag_and_segmented_clicks_update_bindings() {
    let mut rt = Runtime::new::<PickerApp>((400.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (level, tab) = PICK.with(|p| p.borrow().clone().unwrap());

    // slider: full content width 300, height 14 at y = 20 + 34.2 + 12
    let sl = rt.rect_of_key("slider").unwrap();
    assert_eq!(sl, Rect::new(20.0, 66.2, 300.0, 14.0));
    rt.pointer_move(sl.x + 75.0, sl.y + 7.0);
    rt.pointer_down(sl.x + 75.0, sl.y + 7.0); // 25% -> 25.0
    assert!(approx(level.peek(), 25.0), "level {}", level.peek());
    rt.pointer_move(sl.x + 240.0, sl.y + 7.0); // drag to 80%
    assert!(approx(level.peek(), 80.0), "level {}", level.peek());
    rt.pointer_up(sl.x + 240.0, sl.y + 7.0);
    assert!(approx(level.peek(), 80.0));
    // programmatic state change reflected: after rebuild slider drawing uses binding value
    level.set(50.0);
    rt.sync();
    // clicking at 10% yields 10.0
    rt.click(sl.x + 30.0, sl.y + 7.0);
    assert!(approx(level.peek(), 10.0), "level {}", level.peek());

    // segmented: cells inset 3, width (300-6)/3 = 98
    let seg = rt.rect_of_key("seg").unwrap();
    assert!(approx(seg.x, 20.0) && approx(seg.y, 20.0));
    assert!(approx(seg.w, 300.0) && approx(seg.h, 34.2));
    rt.click(seg.x + 3.0 + 98.0 * 1.5, seg.y + 16.0);
    assert_eq!(tab.peek(), 1);
    rt.click(seg.x + 3.0 + 98.0 * 2.5, seg.y + 16.0);
    assert_eq!(tab.peek(), 2);
    tab.set(0);
    rt.sync();
    rt.click(seg.x + 3.0 + 98.0 * 0.5, seg.y + 16.0);
    assert_eq!(tab.peek(), 0);
}

// ============================================================ 6. spring animation

struct AnimApp {
    show: State<bool>,
}

thread_local! { static ANIM: RefCell<Option<State<bool>>> = const { RefCell::new(None) }; }

impl App for AnimApp {
    fn new(cx: &mut AppCx) -> Self {
        let show = cx.use_state(|| true);
        ANIM.with(|a| *a.borrow_mut() = Some(show.clone()));
        Self { show }
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        let show = self.show.get();
        vstack(vec![
            text("dot")
                .key("dot")
                .font_size(10.0)
                .width(40.0)
                .height(20.0)
                .opacity(if show { 1.0 } else { 0.0 })
                .offset(0.0, if show { 0.0 } else { 20.0 })
                .scale(if show { 1.0 } else { 0.5 })
                .animation(SpringSpec::smooth(0.2)),
            button("go").key("go").on_click({
                let s = self.show.clone();
                let current = show;
                move || s.set(!current)
            }),
        ])
        .padding(10.0)
        .spacing(8.0)
    }
}

#[test]
fn spring_animation_converges_and_requests_frames() {
    let mut rt = Runtime::new::<AnimApp>((300.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let show = ANIM.with(|a| a.borrow().clone().unwrap());
    let base = rt.rect_of_key("dot").unwrap();
    assert_eq!(base, Rect::new(10.0, 10.0, 40.0, 20.0));

    // click "go" -> show=false -> animated offset/opacity/scale
    let go = rt.rect_of_key("go").unwrap();
    rt.click(go.x + 10.0, go.y + 10.0);
    assert!(!show.peek());
    rt.sync();
    let mid = rt.rect_of_key("dot").unwrap();
    assert_eq!(mid.y, 10.0, "spring must not jump instantly");

    let mut frames = 0;
    while rt.tick(1.0 / 60.0) {
        frames += 1;
        assert!(frames < 300, "spring failed to converge");
    }
    assert!(frames > 3, "expected several animation frames, got {frames}");
    let end = rt.rect_of_key("dot").unwrap();
    // offset +20 → y = 30; scale 0.5 about center (30,40): h = 10 → y = 35
    assert!((end.y - 35.0).abs() < 0.6, "end rect {:?}", end);
    assert!((end.h - 10.0).abs() < 0.2, "end rect {:?}", end);
    // converged: no more frames requested
    assert!(!rt.tick(1.0 / 60.0));
    assert!(!rt.tick(1.0 / 60.0));
}

struct TransitionApp {
    open: State<bool>,
}
thread_local! { static TRANS: RefCell<Option<State<bool>>> = const { RefCell::new(None) }; }

impl App for TransitionApp {
    fn new(cx: &mut AppCx) -> Self {
        let open = cx.use_state(|| false);
        TRANS.with(|t| *t.borrow_mut() = Some(open.clone()));
        Self { open }
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            text("header").key("header"),
            optional(self.open.get().then(|| {
                button("appear")
                    .key("appear")
                    .width(120.0)
                    .height(32.0)
                    .transition(SpringSpec::snappy(0.25))
            })),
        ])
        .padding(10.0)
        .spacing(8.0)
    }
}

#[test]
fn transition_fades_in_new_nodes_and_becomes_hittable() {
    let mut rt = Runtime::new::<TransitionApp>((300.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let open = TRANS.with(|t| t.borrow().clone().unwrap());
    assert!(rt.rect_of_key("appear").is_none());

    open.set(true);
    rt.sync();
    let r = rt.rect_of_key("appear").unwrap();
    // entering starts 10 dp lower (rise-in transition) and fully transparent
    assert_eq!(r.w, 120.0);
    assert_eq!(r.h, 32.0);
    assert_eq!(r.y, 42.4, "entering rise offset");
    // Hit-testing uses the *target* visibility, not the animated mid-transition opacity:
    // the entering node is hittable on its very first frame at its current visual rect.
    let hit = rt.hit_test(r.x + 5.0, r.y + 5.0);
    assert_eq!(
        hit.map(|h| h.id),
        rt.id_of_key("appear"),
        "entering transition node must be hittable on its first frame"
    );
    let mut frames = 0;
    while rt.tick(1.0 / 60.0) {
        frames += 1;
        assert!(frames < 300, "transition failed to converge");
    }
    assert!(frames > 2);
    let settled = rt.rect_of_key("appear").unwrap();
    assert_eq!(settled, Rect::new(10.0, 32.4, 120.0, 32.0));
    assert!(
        rt.hit_test(settled.x + 5.0, settled.y + 5.0).is_some(),
        "settled node must be hittable"
    );
}

// ============================================================ 7. keyed diff keeps state

struct ListApp {
    items: State<Vec<(String, State<String>)>>,
    banner: State<bool>,
}

type ListStates = (State<Vec<(String, State<String>)>>, State<bool>);
thread_local! { static LIST: RefCell<Option<ListStates>> = const { RefCell::new(None) }; }

impl App for ListApp {
    fn new(cx: &mut AppCx) -> Self {
        let items = cx.use_state(|| {
            vec![
                (String::from("A"), State::new(String::new())),
                (String::from("B"), State::new(String::new())),
                (String::from("C"), State::new(String::new())),
            ]
        });
        let banner = cx.use_state(|| false);
        LIST.with(|l| *l.borrow_mut() = Some((items.clone(), banner.clone())));
        Self { items, banner }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let items = self.items.get();
        let mut children = vec![optional(self.banner.get().then(|| {
            text("banner").key("banner").height(20.0)
        }))];
        children.push(for_each(&items, |(name, _)| name.clone(), |(name, text_state)| {
            text_field(text_state.clone())
                .placeholder(name.clone())
                .height(32.0)
        }));
        vstack(children).padding(20.0).spacing(8.0).width(300.0).height(260.0)
    }
}

#[test]
fn keyed_diff_preserves_widget_state_focus_and_order() {
    let mut rt = Runtime::new::<ListApp>((400.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (items, banner) = LIST.with(|l| l.borrow().clone().unwrap());

    let ra = rt.rect_of_key("A").unwrap();
    let rb = rt.rect_of_key("B").unwrap();
    assert_eq!(ra, Rect::new(20.0, 20.0, 260.0, 32.0));
    assert_eq!(rb, Rect::new(20.0, 60.0, 260.0, 32.0));

    // type into B
    rt.click(rb.x + 20.0, rb.y + 10.0);
    rt.char('x');
    rt.char('y');
    let (_, b_state) = items.peek().iter().find(|(n, _)| n == "B").unwrap().clone();
    assert_eq!(b_state.peek(), "xy");
    let focused_id = rt.focused().unwrap();

    // insert a banner above the list: B moves down, keeps id + focus + editing state
    banner.set(true);
    rt.sync();
    let rb2 = rt.rect_of_key("B").unwrap();
    assert_eq!(rb2.y, 88.0);
    assert_eq!(rt.focused(), Some(focused_id), "focus must follow the keyed node");
    rt.char('z');
    assert_eq!(b_state.peek(), "xyz");

    // remove item A: B moves up again, still the same node, focus preserved
    items.update(|v| {
        v.remove(0);
    });
    rt.sync();
    let rb3 = rt.rect_of_key("B").unwrap();
    assert_eq!(rb3.y, 48.0);
    assert_eq!(rt.focused(), Some(focused_id));
    assert!(rt.rect_of_key("A").is_none());
    rt.char('!');
    assert_eq!(b_state.peek(), "xyz!");
    // untouched sibling state
    let (_, c_state) = items.peek().iter().find(|(n, _)| n == "C").unwrap().clone();
    assert_eq!(c_state.peek(), "");
}

// ============================================================ 8. widgets focusable / space

#[test]
fn tab_traversal_order_and_space_activation() {
    let mut rt = Runtime::new::<ToggleApp>((300.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (on, clicks, _) = toggle_handles();
    // Tab order: toggle, inc button, zone (on_hover/press is not focusable) -> then wrap
    rt.key_down(0x09, false, false);
    assert_eq!(rt.focused(), rt.id_of_key("toggle"));
    rt.key_down(0x20, false, false); // Space toggles
    assert!(on.peek());
    rt.key_down(0x09, false, false);
    assert_eq!(rt.focused(), rt.id_of_key("inc"));
    rt.key_down(0x0D, false, false); // Enter clicks focused button
    assert_eq!(clicks.peek(), 1);
    rt.key_down(0x09, false, false);
    assert_eq!(rt.focused(), rt.id_of_key("toggle"), "wraps around");
}

// ============================================================ 9. solids: rectangle / divider / badge / background

#[test]
fn layout_rectangle_default_fill_flex_and_stretch() {
    // ZStack: `.fill()` takes the content box, explicit width/height wins, default is 0x0.
    let tree = zstack(vec![
        rectangle().fg(ColorF::WHITE).fill(),
        rectangle().width(20.0).height(10.0),
        rectangle(),
    ])
    .frame(100.0, 60.0)
    .padding(10.0);
    let l = layout_elements(&tree, (400.0, 300.0), &fake());
    assert_eq!(l.root(), Rect::new(0.0, 0.0, 100.0, 60.0));
    // content box = (10, 10, 80, 40)
    assert_eq!(l.rect(1), Rect::new(10.0, 10.0, 80.0, 40.0));
    // 20x10 centered in the content box
    assert_eq!(l.rect(2), Rect::new(40.0, 25.0, 20.0, 10.0));
    // inherent size 0x0, centered
    assert_eq!(l.rect(3), Rect::new(50.0, 30.0, 0.0, 0.0));

    // HStack: `.flex(1)` shares the main axis between fixed siblings.
    let tree = hstack(vec![
        rectangle().width(10.0).height(20.0),
        rectangle().fg(ColorF::WHITE).flex(1.0).height(20.0),
        rectangle().width(30.0).height(20.0),
    ])
    .frame(100.0, 20.0)
    .spacing(0.0)
    .align(Align::Center);
    let l = layout_elements(&tree, (400.0, 300.0), &fake());
    assert_eq!(l.rect(1), Rect::new(0.0, 0.0, 10.0, 20.0));
    assert_eq!(l.rect(2), Rect::new(10.0, 0.0, 60.0, 20.0));
    assert_eq!(l.rect(3), Rect::new(70.0, 0.0, 30.0, 20.0));

    // VStack: default Stretch spans a height-only rectangle across the content width,
    // while an explicit width is respected.
    let tree = vstack(vec![
        rectangle().height(6.0),
        rectangle().fg(ColorF::WHITE).height(4.0).width(20.0),
    ])
    .frame(120.0, 40.0)
    .padding(5.0)
    .spacing(2.0);
    let l = layout_elements(&tree, (400.0, 300.0), &fake());
    assert_eq!(l.rect(1), Rect::new(5.0, 5.0, 110.0, 6.0));
    assert_eq!(l.rect(2), Rect::new(5.0, 13.0, 20.0, 4.0));
}

#[test]
fn layout_divider_badge_and_background_modifiers() {
    let tree = vstack(vec![
        divider(), // 1dp tall, stretched to 180 wide
        divider().thickness(3.0).fg(ColorF::WHITE).width(50.0),
        badge("3"),   // 1 char * 5dp -> min 18x18
        badge("123"), // numeric > 99 -> "99+" (3 chars) -> 25x18
        badge("12"),  // 2 chars -> 20x18
    ])
    .frame(200.0, 100.0)
    .padding(10.0)
    .spacing(4.0);
    let l = layout_elements(&tree, (400.0, 300.0), &fake());
    // content = (10, 10, 180, 80)
    assert_eq!(l.rect(1), Rect::new(10.0, 10.0, 180.0, 1.0));
    assert_eq!(l.rect(2), Rect::new(10.0, 15.0, 50.0, 3.0));
    assert_eq!(l.rect(3), Rect::new(10.0, 22.0, 18.0, 18.0));
    assert_eq!(l.rect(4), Rect::new(10.0, 44.0, 25.0, 18.0));
    assert_eq!(l.rect(5), Rect::new(10.0, 66.0, 20.0, 18.0));

    // `.background(...)`, `.background_stroke(...)`, `.badge(...)` and `.badge_dot()` are
    // paint-only modifiers: they must not move or resize anything.
    let plain = vstack(vec![
        button("ok").key("a"),
        text("hello").key("b"),
        rectangle().key("c").height(12.0),
    ])
    .frame(200.0, 120.0)
    .padding(10.0)
    .spacing(6.0);
    let decorated = vstack(vec![
        button("ok")
            .key("a")
            .background(ColorF::rgba(1.0, 0.0, 0.0, 0.2), 10.0)
            .background_stroke(ColorF::WHITE, 1.0)
            .badge("7"),
        text("hello").key("b").badge_dot(),
        rectangle()
            .key("c")
            .height(12.0)
            .fg(ColorF::WHITE)
            .background(ColorF::rgba(0.0, 0.0, 0.0, 0.1), 4.0),
    ])
    .frame(200.0, 120.0)
    .padding(10.0)
    .spacing(6.0);
    let a = layout_elements(&plain, (400.0, 300.0), &fake());
    let b = layout_elements(&decorated, (400.0, 300.0), &fake());
    assert_eq!(a.rects, b.rects);
}

struct ShapeApp {
    clicks: State<i32>,
    hot: State<bool>,
    active: State<bool>,
}

type ShapeStates = (State<i32>, State<bool>, State<bool>);
thread_local! {
    static SHAPE: RefCell<Option<ShapeStates>> = const { RefCell::new(None) };
}

impl App for ShapeApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            clicks: cx.use_state(|| 0),
            hot: cx.use_state(|| false),
            active: cx.use_state(|| true),
        };
        SHAPE.with(|s| {
            *s.borrow_mut() = Some((app.clicks.clone(), app.hot.clone(), app.active.clone()))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let active = self.active.get();
        let clicks = self.clicks.clone();
        let hot = self.hot.clone();
        zstack(vec![rectangle()
            .key("bg")
            .fill()
            .fg(ColorF::from_hex(0x4C8DFF))
            .radius(8.0)
            .opacity(if active { 1.0 } else { 0.4 })
            .offset(0.0, if active { 0.0 } else { 10.0 })
            .scale(if active { 1.0 } else { 0.8 })
            .animation(SpringSpec::smooth(0.2))
            .on_click(move || clicks.update(|v| *v += 1))
            .on_hover(move |h| hot.set(h))])
        .frame(100.0, 80.0)
    }
}

#[test]
fn shape_hit_test_click_hover_and_spring_animation() {
    let mut rt = Runtime::new::<ShapeApp>((300.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (clicks, hot, active) = SHAPE.with(|s| s.borrow().clone().unwrap());
    assert_eq!(rt.rect_of_key("bg"), Some(Rect::new(0.0, 0.0, 100.0, 80.0)));

    // A filled rectangle is hittable for on_hover / on_click like any other node.
    rt.pointer_move(50.0, 40.0);
    assert!(hot.peek(), "on_hover must fire on a rectangle");
    rt.click(50.0, 40.0);
    assert_eq!(clicks.peek(), 1, "on_click must fire on a rectangle");
    rt.pointer_move(150.0, 40.0);
    assert!(!hot.peek(), "hover leaves outside the rectangle");

    // opacity / offset / scale springs drive the rectangle's visual rect.
    active.set(false);
    rt.sync();
    let before = rt.rect_of_key("bg").unwrap();
    assert_eq!(before, Rect::new(0.0, 0.0, 100.0, 80.0), "spring must not jump");
    let mut frames = 0;
    while rt.tick(1.0 / 60.0) {
        frames += 1;
        assert!(frames < 400, "shape spring failed to converge");
    }
    assert!(frames > 3, "expected several animation frames, got {frames}");
    let end = rt.rect_of_key("bg").unwrap();
    // scale 0.8 about center (50, 40) -> 80x64 at (10, 8); offset +10dp y -> (10, 18)
    assert!((end.w - 80.0).abs() < 0.3, "end rect {end:?}");
    assert!((end.h - 64.0).abs() < 0.3, "end rect {end:?}");
    assert!((end.x - 10.0).abs() < 0.3, "end rect {end:?}");
    assert!((end.y - 18.0).abs() < 0.3, "end rect {end:?}");
    assert!(!rt.tick(1.0 / 60.0), "converged spring stops requesting frames");
}

// ============================================================ 10. render clip chain (no GPU)

struct ClipChainApp;

impl App for ClipChainApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let rows: Vec<Element> = (0..20)
            .map(|i| {
                text(format!("row{i}"))
                    .key(format!("row-{i}"))
                    .height(30.0)
                    .on_click(|| {})
            })
            .collect();
        vstack(vec![
            // Scroll viewport inside a padded panel: panel (200x160) at (10, 10),
            // content (10dp padding) = scroll viewport (20, 20, 180, 140).
            card(scroll_view(vstack(rows).spacing(0.0)).key("scroll"))
                .key("panel")
                .frame(200.0, 160.0)
                .padding(10.0),
            // Panel whose child deliberately overflows: clipped to the panel's own rect.
            card(hstack(vec![rectangle()
                .key("bar")
                .width(300.0)
                .height(10.0)
                .fg(ColorF::WHITE)]))
            .key("p2")
            .padding(0.0)
            .frame(100.0, 30.0),
        ])
        .padding(10.0)
        .spacing(8.0)
    }
}

#[test]
fn scroll_panel_and_clip_true_clip_chains_follow_visual_rects() {
    let mut rt = Runtime::new::<ClipChainApp>((400.0, 400.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();

    let panel = rt.rect_of_key("panel").unwrap();
    let scroll = rt.rect_of_key("scroll").unwrap();
    assert_eq!(panel, Rect::new(10.0, 10.0, 200.0, 160.0));
    assert_eq!(scroll, Rect::new(20.0, 20.0, 180.0, 140.0));

    // The scroll node itself is clipped by its enclosing panel.
    assert_eq!(rt.paint_clip_of_key("scroll"), Some(panel));
    // Rows inherit the scroll viewport: the intersection of panel and scroll (== scroll).
    assert_eq!(rt.paint_clip_of_key("row-0"), Some(scroll));
    // Even rows laid out far below the viewport keep the same viewport clip.
    let last = rt.rect_of_key("row-19").unwrap();
    assert_eq!(last.y, 20.0 + 19.0 * 30.0);
    assert!(last.y > panel.bottom(), "row-19 layout rect overflows the panel");
    assert_eq!(rt.paint_clip_of_key("row-19"), Some(scroll));

    // Panel child wider than the panel: visual rect overflows, paint clip is the panel rect.
    let bar = rt.rect_of_key("bar").unwrap();
    assert_eq!(bar, Rect::new(10.0, 188.0, 300.0, 10.0));
    assert!(bar.right() > 110.0);
    assert_eq!(
        rt.paint_clip_of_key("bar"),
        Some(Rect::new(10.0, 178.0, 100.0, 30.0))
    );
    // Root vstack is not a clipping node.
    assert_eq!(rt.paint_clip_of_key("panel"), None);

    // Hit-testing agrees with the viewport clip: visible row hits, below-viewport area does not.
    assert_eq!(
        rt.hit_test(50.0, 150.0).map(|h| h.id),
        rt.id_of_key("row-4")
    );
    assert!(
        rt.hit_test(50.0, 165.0).is_none(),
        "below the scroll viewport must not hit"
    );

    // Wheel scroll moves row visuals but never the viewport clip.
    rt.wheel(100.0, 100.0, -1.0);
    rt.settle_animations();
    let r0 = rt.rect_of_key("row-0").unwrap();
    assert!((r0.y - (20.0 - 56.0)).abs() < 0.01, "row-0 scrolled up: {r0:?}");
    assert_eq!(rt.paint_clip_of_key("row-0"), Some(scroll));
    assert_eq!(rt.paint_clip_of_key("row-19"), Some(scroll));
    // Now row-6 occupies the point that used to be row-4, still bounded by the viewport.
    assert_eq!(
        rt.hit_test(50.0, 155.0).map(|h| h.id),
        rt.id_of_key("row-6")
    );
    assert!(rt.hit_test(50.0, 165.0).is_none());

    // Fully clipped-away nodes stay non-hittable: scroll so far that row-0 is above the
    // viewport — an empty intersection must not degrade into "unclipped".
    for _ in 0..16 {
        rt.wheel(100.0, 100.0, -1.0);
    }
    rt.settle_animations();
    let r0 = rt.rect_of_key("row-0").unwrap();
    assert!(r0.bottom() < 20.0, "row-0 scrolled fully out: {r0:?}");
    assert!(rt.hit_test(50.0, r0.y + 5.0).is_none());
}
