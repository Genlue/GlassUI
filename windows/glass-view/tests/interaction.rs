//! Interaction tests for the second / third fix batch (no GPU needed):
//! keyboard routing (`App::on_key`, `.on_submit`), `Cx::set_dark`, overlay layer
//! (`.overlay` / `.popover` / `.sheet` / `.menu`), `.tooltip(..)` delay, `Cx::toast(..)`
//! timer, `.focused(bool)` / `Cx::request_focus`, multi-line `text_editor`, button
//! intrinsic width with a trailing icon, flex `max_width` clamping, stable group paths,
//! hover bubbling, scrollbar thumb math and the first-frame hit of entering nodes.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use glass_view::layout::layout_elements;
use glass_view::prelude::*;
use glass_view::{Rect};
use glass_view::render::scrollbar_thumb;
use glass_view::runtime::Runtime;
use glass_view::TOAST_DURATION;

mod common;
use common::{approx, fake, BoolIntIntIntStates};

// ============================================================ 1. keyboard / App::on_key

struct KeyApp {
    log: State<String>,
    name: State<String>,
    other: State<String>,
    submitted: State<i32>,
    consumed_ctrl_enter: State<i32>,
    btn_clicks: State<i32>,
    consume_esc: State<bool>,
    consume_tab: State<bool>,
}

type KeyAppStates = (
    State<String>,
    State<String>,
    State<String>,
    State<i32>,
    State<i32>,
    State<i32>,
    State<bool>,
    State<bool>,
);

thread_local! {
    static KEY: RefCell<Option<KeyAppStates>> = const { RefCell::new(None) };
    static BODY_KEYS: RefCell<Vec<(u16, bool, bool)>> = const { RefCell::new(Vec::new()) };
}

impl App for KeyApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            log: cx.use_state(String::new),
            name: cx.use_state(String::new),
            other: cx.use_state(String::new),
            submitted: cx.use_state(|| 0),
            consumed_ctrl_enter: cx.use_state(|| 0),
            btn_clicks: cx.use_state(|| 0),
            consume_esc: cx.use_state(|| false),
            consume_tab: cx.use_state(|| false),
        };
        KEY.with(|k| {
            *k.borrow_mut() = Some((
                app.log.clone(),
                app.name.clone(),
                app.other.clone(),
                app.submitted.clone(),
                app.consumed_ctrl_enter.clone(),
                app.btn_clicks.clone(),
                app.consume_esc.clone(),
                app.consume_tab.clone(),
            ))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let submitted = self.submitted.clone();
        let btn = self.btn_clicks.clone();
        vstack(vec![
            text_field(self.name.clone())
                .key("name")
                .on_submit(move || submitted.update(|v| *v += 1)),
            text_field(self.other.clone()).key("other"),
            text("label").key("label").height(20.0),
            button("go").key("go").on_click(move || btn.update(|v| *v += 1)),
        ])
        .padding(20.0)
        .spacing(8.0)
    }

    fn on_key(&mut self, cx: &mut Cx, key: KeyEvent) -> bool {
        BODY_KEYS.with(|b| b.borrow_mut().push((key.vk, key.ctrl, key.shift)));
        self.log.update(|s| {
            s.push_str(&format!("{}:{}:{};", key.vk, key.ctrl as u8, key.shift as u8))
        });
        if key.ctrl && key.is_enter() {
            self.consumed_ctrl_enter.update(|v| *v += 1);
            return true;
        }
        if key.is_escape() && self.consume_esc.get() {
            return true;
        }
        if key.is_tab() && self.consume_tab.get() {
            let _ = cx;
            return true;
        }
        false
    }
}

#[test]
fn keyboard_routing_widget_then_app_then_runtime() {
    let mut rt = Runtime::new::<KeyApp>((400.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (log, name, other, submitted, ctrl_enter, btn, consume_esc, consume_tab) =
        KEY.with(|k| k.borrow().clone().unwrap());

    // --- focused single-line field with `.on_submit` ---
    let f = rt.rect_of_key("name").unwrap();
    rt.click(f.x + 20.0, f.y + 10.0);
    assert_eq!(rt.focused(), rt.id_of_key("name"));
    rt.char('a');
    rt.char('b');
    assert_eq!(name.peek(), "ab");
    assert_eq!(log.peek(), "", "typed characters never reach App::on_key");

    // Enter: `.on_submit` fires (after the buffer is committed) and is consumed.
    rt.key_down(0x0D, false, false);
    assert_eq!(submitted.peek(), 1);
    assert_eq!(name.peek(), "ab");
    assert_eq!(log.peek(), "", "Enter with on_submit must not bubble");

    // Ctrl+Enter is not an editing key: it bubbles, the app consumes it.
    rt.key_down(0x0D, true, false);
    assert_eq!(log.peek(), "13:1:0;");
    assert_eq!(ctrl_enter.peek(), 1);
    assert_eq!(submitted.peek(), 1, "consumed Ctrl+Enter must not trigger on_submit");
    assert_eq!(name.peek(), "ab");

    // Esc bubbles too. App declines -> runtime blurs the field.
    rt.key_down(0x1B, false, false);
    assert_eq!(log.peek(), "13:1:0;27:0:0;");
    assert_eq!(rt.focused(), None, "unconsumed Esc blurs");
    // App accepts Esc -> focus is kept.
    rt.click(f.x + 20.0, f.y + 10.0);
    assert_eq!(rt.focused(), rt.id_of_key("name"));
    consume_esc.set(true);
    rt.key_down(0x1B, false, false);
    assert_eq!(rt.focused(), rt.id_of_key("name"), "consumed Esc keeps focus");
    consume_esc.set(false);

    // --- focused single-line field WITHOUT `.on_submit` ---
    let g = rt.rect_of_key("other").unwrap();
    rt.click(g.x + 20.0, g.y + 10.0);
    assert_eq!(rt.focused(), rt.id_of_key("other"));
    let before = log.peek().matches("13:0:0;").count();
    rt.key_down(0x0D, false, false);
    assert_eq!(
        log.peek().matches("13:0:0;").count(),
        before + 1,
        "Enter without on_submit must bubble to App::on_key"
    );
    assert_eq!(rt.focused(), rt.id_of_key("other"), "declined Enter changes nothing");

    // Editing keys are owned by the field: Backspace is consumed even when it changes nothing.
    let log_before = log.peek();
    rt.key_down(0x08, false, false);
    assert_eq!(log.peek(), log_before, "Backspace must stay in the field");

    // Tab reaches App::on_key first; declined -> focus traversal to the next focusable.
    rt.key_down(0x09, false, false);
    assert_eq!(rt.focused(), rt.id_of_key("go"), "Tab moves focus to the button");
    assert!(log.peek().contains("9:0:0;"));
    // Consumed Tab suppresses traversal.
    rt.click(g.x + 20.0, g.y + 10.0);
    assert_eq!(rt.focused(), rt.id_of_key("other"));
    consume_tab.set(true);
    rt.key_down(0x09, false, false);
    assert_eq!(rt.focused(), rt.id_of_key("other"), "consumed Tab must not traverse");
    consume_tab.set(false);

    // --- non-text focus: keys bubble; declined Space still activates the button ---
    rt.click(g.x + 20.0, g.y + 10.0);
    rt.key_down(0x09, false, false);
    assert_eq!(rt.focused(), rt.id_of_key("go"));
    let log_before = log.peek();
    rt.key_down(0x44, false, false); // 'D'
    assert!(log.peek().len() > log_before.len(), "keys under non-text focus bubble");
    rt.key_down(0x20, false, false); // Space
    assert_eq!(btn.peek(), 1, "declined Space activates the focused button");

    // --- no focus: keys still bubble ---
    rt.click(390.0, 310.0);
    assert_eq!(rt.focused(), None);
    let log_before = log.peek().len();
    rt.key_down(0x41, false, true);
    assert!(log.peek().len() > log_before);
    assert!(log.peek().ends_with("65:0:1;"));
    assert_eq!(other.peek(), "", "no stray text edits without focus");

    let _ = BODY_KEYS.with(|b| b.borrow().len());
}

#[test]
fn entering_node_is_hittable_and_clickable_on_first_frame() {
    struct EnterApp {
        open: State<bool>,
        clicks: State<i32>,
    }
    thread_local! {
        static ENTER: RefCell<Option<(State<bool>, State<i32>)>> = const { RefCell::new(None) };
    }
    impl App for EnterApp {
        fn new(cx: &mut AppCx) -> Self {
            let app = Self {
                open: cx.use_state(|| false),
                clicks: cx.use_state(|| 0),
            };
            ENTER.with(|e| *e.borrow_mut() = Some((app.open.clone(), app.clicks.clone())));
            app
        }
        fn body(&mut self, _cx: &mut Cx) -> Element {
            let clicks = self.clicks.clone();
            vstack(vec![
                text("header").key("header"),
                optional(self.open.get().then(|| {
                    button("appear")
                        .key("appear")
                        .width(120.0)
                        .height(32.0)
                        .transition(SpringSpec::snappy(0.25))
                        .on_click(move || clicks.update(|v| *v += 1))
                })),
            ])
            .padding(10.0)
            .spacing(8.0)
        }
    }

    let mut rt = Runtime::new::<EnterApp>((300.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (open, clicks) = ENTER.with(|e| e.borrow().clone().unwrap());
    open.set(true);
    rt.sync();
    // First frame of the enter transition: opacity is still 0, offset still +10dp.
    let r = rt.rect_of_key("appear").unwrap();
    assert_eq!(r.y, 42.4);
    let hit = rt.hit_test(r.x + 10.0, r.y + 10.0).expect("entering node must hit on frame 1");
    assert_eq!(hit.id, rt.id_of_key("appear").unwrap());
    rt.click(r.x + 10.0, r.y + 10.0);
    assert_eq!(clicks.peek(), 1, "click on the entering node must fire its callback");
}

// ============================================================ 2. theme: Cx::set_dark + .dark(bool)

struct DarkApp {
    body_dark: Rc<Cell<Option<bool>>>,
    toggles: Rc<Cell<i32>>,
}

type DarkAppStates = (Rc<Cell<Option<bool>>>, Rc<Cell<i32>>);
thread_local! {
    static DARK: RefCell<Option<DarkAppStates>> = const { RefCell::new(None) };
}

impl App for DarkApp {
    fn new(_cx: &mut AppCx) -> Self {
        let app = Self {
            body_dark: Rc::new(Cell::new(None)),
            toggles: Rc::new(Cell::new(0)),
        };
        DARK.with(|d| *d.borrow_mut() = Some((app.body_dark.clone(), app.toggles.clone())));
        app
    }

    fn body(&mut self, cx: &mut Cx) -> Element {
        self.body_dark.set(Some(cx.dark()));
        vstack(vec![
            text(if cx.dark() { "DARK" } else { "LIGHT" }).key("mode"),
            text("forced light").key("forced").dark(false),
            text("forced dark").key("forced-dark").dark(true),
        ])
        .padding(10.0)
    }

    fn on_key(&mut self, cx: &mut Cx, key: KeyEvent) -> bool {
        if key.vk == 0x44 {
            // 'D' toggles the appearance from inside the app.
            let next = !cx.dark();
            cx.set_dark(next);
            self.toggles.set(self.toggles.get() + 1);
            return true;
        }
        false
    }
}

#[test]
fn cx_set_dark_switches_runtime_and_rebuilds_app() {
    let mut rt = Runtime::new::<DarkApp>((300.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (body_dark, toggles) = DARK.with(|d| d.borrow().clone().unwrap());
    assert_eq!(body_dark.get(), Some(false));
    assert!(!rt.dark());

    rt.key_down(0x44, false, false);
    assert_eq!(toggles.get(), 1);
    assert!(rt.dark(), "Cx::set_dark must reach Runtime::dark immediately");
    // The app queued a rebuild; the next sync runs `body` with dark() == true.
    rt.sync();
    rt.sync();
    assert_eq!(body_dark.get(), Some(true), "cx.dark() reflects the new appearance in body");
    assert!(rt.dark());

    rt.key_down(0x44, false, false);
    rt.sync();
    rt.sync();
    assert!(!rt.dark());
    assert_eq!(body_dark.get(), Some(false));

    // Explicit `Runtime::set_dark` is reflected by `cx.dark()` on the next rebuild as well.
    rt.set_dark(true);
    rt.sync();
    assert_eq!(body_dark.get(), Some(true));
}

#[test]
fn node_level_dark_modifier_does_not_change_layout() {
    let plain = vstack(vec![text("a").key("a"), button("b").key("b")])
        .frame(200.0, 100.0)
        .padding(10.0);
    let mixed = vstack(vec![
        text("a").key("a").dark(true),
        button("b").key("b").dark(false),
    ])
    .frame(200.0, 100.0)
    .padding(10.0);
    let a = layout_elements(&plain, (400.0, 300.0), &fake());
    let b = layout_elements(&mixed, (400.0, 300.0), &fake());
    assert_eq!(a.rects, b.rects);
}

// ============================================================ 3. overlays

struct OverlayDecoApp {
    deco_clicks: State<i32>,
}

thread_local! {
    static DECO: RefCell<Option<State<i32>>> = const { RefCell::new(None) };
}

impl App for OverlayDecoApp {
    fn new(cx: &mut AppCx) -> Self {
        let deco_clicks = cx.use_state(|| 0);
        DECO.with(|d| *d.borrow_mut() = Some(deco_clicks.clone()));
        Self { deco_clicks }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let c = self.deco_clicks.clone();
        let c2 = self.deco_clicks.clone();
        vstack(vec![
            // A 100x40 panel whose content is a single text; the overlay attaches to the
            // panel node, centered inside its 100x40 rect, and is 80x80 (overflows the
            // panel bottom by 20dp and is NOT clipped by the panel).
            card(text("inner").key("inner").height(20.0))
                .key("p")
                .frame(100.0, 40.0)
                .overlay(Align::Center, move || {
                    rectangle()
                        .key("deco")
                        .frame(80.0, 80.0)
                        .fg(ColorF::from_hex(0x4C8DFF))
                        .on_click(move || c.update(|v| *v += 1))
                })
                .on_click(move || c2.update(|v| *v += 100)),
            button("after").key("after"),
        ])
        .padding(10.0)
        .spacing(8.0)
    }
}

#[test]
fn overlay_layer_is_unclipped_does_not_affect_layout_and_claims_only_its_own_nodes() {
    let mut rt = Runtime::new::<OverlayDecoApp>((400.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let clicks = DECO.with(|d| d.borrow().clone().unwrap());

    // Layout: panel (10,10,100,40); the overlay takes no layout space; the next sibling
    // starts right below the panel.
    assert_eq!(rt.rect_of_key("p"), Some(Rect::new(10.0, 10.0, 100.0, 40.0)));
    let after = rt.rect_of_key("after").unwrap();
    assert_eq!(after.y, 58.0, "overlay must not consume layout space");
    // Overlay content: centered in the anchor rect -> (20, -10, 80, 80); it overflows the
    // panel bottom (50) down to 70.
    let deco = rt.rect_of_key("deco").unwrap();
    assert_eq!(deco, Rect::new(20.0, -10.0, 80.0, 80.0));
    assert!(deco.bottom() > 50.0);
    // Render clip: overlay content is never clipped by ancestors of its anchor.
    assert_eq!(rt.paint_clip_of_key("deco"), None);
    // Panel inner content is still clipped to the panel.
    assert_eq!(
        rt.paint_clip_of_key("inner"),
        Some(Rect::new(10.0, 10.0, 100.0, 40.0))
    );

    // Hit tests: overflowing part of the overlay outside the panel hits the overlay node.
    let hit = rt.hit_test(deco.x + 40.0, 60.0).expect("overflowing overlay must be hittable");
    assert_eq!(hit.id, rt.id_of_key("deco").unwrap());
    rt.click(deco.x + 40.0, 60.0);
    assert_eq!(clicks.peek(), 1, "overlay node click fires");
    // Inside the panel but outside the overlay: falls through to the panel's own click.
    rt.click(13.0, 45.0);
    assert_eq!(clicks.peek(), 101);
    // The overlay never steals clicks outside its own rect.
    rt.click(after.x + 5.0, after.y + 5.0);
    assert_eq!(clicks.peek(), 101);
}

struct PopoverApp {
    open: State<bool>,
    dismissed: State<i32>,
    inside: State<i32>,
    other: State<i32>,
}

thread_local! {
    static POP: RefCell<Option<BoolIntIntIntStates>> = const { RefCell::new(None) };
}

impl App for PopoverApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            open: cx.use_state(|| false),
            dismissed: cx.use_state(|| 0),
            inside: cx.use_state(|| 0),
            other: cx.use_state(|| 0),
        };
        POP.with(|p| {
            *p.borrow_mut() = Some((
                app.open.clone(),
                app.dismissed.clone(),
                app.inside.clone(),
                app.other.clone(),
            ))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let open = self.open.get();
        let on_open = self.open.clone();
        let dismiss_state = self.open.clone();
        let dismissed = self.dismissed.clone();
        let inside = self.inside.clone();
        let other = self.other.clone();
        let trigger = button("open")
            .key("open")
            .on_click(move || on_open.set(true))
            .popover(
                open,
                PopoverPlacement::Below,
                move || {
                    dismissed.update(|v| *v += 1);
                    dismiss_state.set(false);
                },
                move || {
                    let inside = inside.clone();
                    glass_panel(
                        vstack(vec![
                            text("popover-body").key("pop-body").height(40.0),
                            button("inside")
                                .key("inside")
                                .on_click(move || inside.update(|v| *v += 1)),
                        ])
                        .spacing(8.0),
                    )
                    .key("pop-panel")
                },
            );
        vstack(vec![
            trigger,
            button("other").key("other").on_click(move || other.update(|v| *v += 1)),
        ])
        .padding(20.0)
        .spacing(10.0)
    }
}

#[test]
fn popover_anchors_dismisses_outside_and_blocks_the_tree_behind() {
    let mut rt = Runtime::new::<PopoverApp>((420.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (open, dismissed, inside, other) = POP.with(|p| p.borrow().clone().unwrap());
    assert!(rt.rect_of_key("pop-panel").is_none(), "closed popover attaches nothing");

    let open_btn = rt.rect_of_key("open").unwrap();
    rt.click(open_btn.x + 10.0, open_btn.y + 10.0);
    assert!(open.peek());
    // New overlay content enters with a fade + 10dp rise transition; settle it.
    rt.settle_animations();
    // Anchored below the trigger, leading edges aligned (gap 6dp).
    let panel = rt.rect_of_key("pop-panel").expect("popover content is laid out");
    assert!(approx(panel.x, open_btn.x));
    assert!(approx(panel.y, open_btn.bottom() + 6.0));
    // 40dp body text + 8dp spacing + 34.2dp button
    assert!(approx(panel.h, 82.2), "panel height {}", panel.h);

    // Clicking inside the popover content works and keeps it open.
    let inside_btn = rt.rect_of_key("inside").unwrap();
    rt.click(inside_btn.x + 10.0, inside_btn.y + 10.0);
    assert_eq!(inside.peek(), 1);
    assert!(open.peek(), "clicking inside must not dismiss");
    rt.sync();

    // The "other" button sits UNDER the popover panel: clicking there hits the popover's
    // non-interactive area, which swallows the click (neither dismisses nor leaks through).
    let other_btn = rt.rect_of_key("other").unwrap();
    let other_c = (other_btn.x + 10.0, other_btn.y + 10.0);
    assert!(
        other_c.0 >= panel.x && other_c.0 <= panel.right() && other_c.1 >= panel.y && other_c.1 <= panel.bottom(),
        "test setup: other is behind the popover"
    );
    rt.click(other_c.0, other_c.1);
    assert_eq!(other.peek(), 0, "popover must block the tree behind it");
    assert!(open.peek(), "click on popover padding must not dismiss");
    rt.sync();

    // Clicking outside dismisses via on_dismiss and is swallowed (nothing underneath fires).
    rt.click(380.0, 300.0);
    assert_eq!(dismissed.peek(), 1);
    assert!(!open.peek());
    assert_eq!(other.peek(), 0);
    rt.sync();
    assert!(rt.rect_of_key("pop-panel").is_none(), "dismissed popover detaches");

    // Re-open, then Esc dismisses too.
    let open_btn = rt.rect_of_key("open").unwrap();
    rt.click(open_btn.x + 10.0, open_btn.y + 10.0);
    rt.settle_animations();
    assert!(rt.rect_of_key("pop-panel").is_some());
    rt.key_down(0x1B, false, false);
    assert_eq!(dismissed.peek(), 2, "Esc dismisses the topmost popover");
    assert!(!open.peek());
    rt.sync();
    assert!(rt.rect_of_key("pop-panel").is_none());

    // After it is gone, the "other" button is clickable again.
    let other_btn = rt.rect_of_key("other").unwrap();
    rt.click(other_btn.x + 10.0, other_btn.y + 10.0);
    assert_eq!(other.peek(), 1);
}

struct SheetApp {
    open: State<bool>,
    dismissed: State<i32>,
    bg: State<i32>,
    inner: State<i32>,
}

thread_local! {
    static SHEET: RefCell<Option<BoolIntIntIntStates>> = const { RefCell::new(None) };
}

impl App for SheetApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            open: cx.use_state(|| false),
            dismissed: cx.use_state(|| 0),
            bg: cx.use_state(|| 0),
            inner: cx.use_state(|| 0),
        };
        SHEET.with(|s| {
            *s.borrow_mut() = Some((
                app.open.clone(),
                app.dismissed.clone(),
                app.bg.clone(),
                app.inner.clone(),
            ))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let open = self.open.get();
        let dismiss_state = self.open.clone();
        let dismissed = self.dismissed.clone();
        let bg = self.bg.clone();
        let bg2 = self.bg.clone();
        let inner = self.inner.clone();
        let behind = button("behind")
            .key("behind")
            .on_click(move || bg.update(|v| *v += 10));
        zstack(vec![
            rectangle()
                .key("bg")
                .fill()
                .fg(ColorF::WHITE)
                .on_click(move || bg2.update(|v| *v += 1)),
            hstack(vec![behind]).padding(20.0),
        ])
        .align(Align::Start)
        .sheet(
            open,
            move || {
                dismissed.update(|v| *v += 1);
                dismiss_state.set(false);
            },
            move || {
                let inner = inner.clone();
                glass_panel(
                    vstack(vec![
                        text("sheet-title").key("sheet-title").height(20.0),
                        button("ok")
                            .key("ok")
                            .on_click(move || inner.update(|v| *v += 1)),
                    ])
                    .spacing(8.0),
                )
                .key("sheet-panel")
                .frame(200.0, 120.0)
                .padding(12.0)
            },
        )
    }
}

#[test]
fn sheet_centers_blocks_everything_behind_and_esc_dismisses() {
    let mut rt = Runtime::new::<SheetApp>((400.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (open, dismissed, bg, inner) = SHEET.with(|s| s.borrow().clone().unwrap());

    // Closed: "behind" is clickable. (FakeTextMeasure: 6 chars * 0.5 * 13.5 = 40.5 + 34 = 74.5)
    let behind = rt.rect_of_key("behind").unwrap();
    assert!(
        approx(behind.x, 20.0)
            && approx(behind.y, 20.0)
            && approx(behind.w, 74.5)
            && approx(behind.h, 34.2)
    );
    rt.click(30.0, 30.0);
    assert_eq!(bg.peek(), 10);

    open.set(true);
    rt.settle_animations();
    // Sheet content: 200x120 centered in 400x300 -> (100, 90, 200, 120).
    let sheet = rt.rect_of_key("sheet-panel").unwrap();
    assert_eq!(sheet, Rect::new(100.0, 90.0, 200.0, 120.0));

    // Clicking the sheet panel's non-interactive area is swallowed (stays open, does not leak).
    rt.click(sheet.x + 5.0, sheet.y + 5.0);
    assert_eq!(bg.peek(), 10);
    assert!(open.peek(), "inside-panel padding click must not dismiss a sheet");
    assert_eq!(dismissed.peek(), 0);

    // Interactive nodes inside the sheet still work.
    let ok = rt.rect_of_key("ok").unwrap();
    rt.click(ok.x + 10.0, ok.y + 10.0);
    assert_eq!(inner.peek(), 1);
    assert_eq!(bg.peek(), 10);
    rt.sync();

    // Tab stays inside the modal sheet: only "ok" is focusable.
    rt.focus_next(false);
    assert_eq!(rt.focused(), rt.id_of_key("ok"));

    // Clicking the dimmed scrim outside the centered sheet dismisses it without leaking.
    rt.click(30.0, 30.0);
    assert_eq!(bg.peek(), 10, "scrim click must not leak to the tree behind the sheet");
    assert_eq!(dismissed.peek(), 1);
    assert!(!open.peek(), "scrim click dismisses a sheet");
    rt.sync();
    assert!(rt.rect_of_key("sheet-panel").is_none());

    // Re-open, then Esc also dismisses through on_dismiss.
    open.set(true);
    rt.settle_animations();
    rt.key_down(0x1B, false, false);
    assert_eq!(dismissed.peek(), 2);
    assert!(!open.peek());
    rt.sync();
    assert!(rt.rect_of_key("sheet-panel").is_none());
    // After dismissal the tree behind is interactive again.
    rt.click(30.0, 30.0);
    assert_eq!(bg.peek(), 20);
}

// ============================================================ 4. menu

struct MenuApp {
    open: State<bool>,
    choice: State<i32>,
    dismissed: State<i32>,
    below_clicks: State<i32>,
}

thread_local! {
    static MENU: RefCell<Option<BoolIntIntIntStates>> = const { RefCell::new(None) };
}

impl App for MenuApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            open: cx.use_state(|| false),
            choice: cx.use_state(|| 0),
            dismissed: cx.use_state(|| 0),
            below_clicks: cx.use_state(|| 0),
        };
        MENU.with(|m| {
            *m.borrow_mut() = Some((
                app.open.clone(),
                app.choice.clone(),
                app.dismissed.clone(),
                app.below_clicks.clone(),
            ))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let open = self.open.get();
        let choice = self.choice.get();
        let toggle = self.open.clone();
        let dismiss_state = self.open.clone();
        let dismissed = self.dismissed.clone();
        let c0 = self.choice.clone();
        let c1 = self.choice.clone();
        let below = self.below_clicks.clone();
        let items = vec![
            MenuItem::new("A to Z")
                .selected(choice == 0)
                .on_select(move || c0.set(0)),
            MenuItem::new("Z to A")
                .selected(choice == 1)
                .on_select(move || c1.set(1)),
        ];
        let trigger = button("sort")
            .key("trigger")
            .on_click(move || {
                let next = !toggle.peek();
                toggle.set(next);
            })
            .menu(
                open,
                &items,
                move || {
                    dismissed.update(|v| *v += 1);
                    dismiss_state.set(false);
                },
            );
        vstack(vec![
            trigger,
            text("below")
                .key("below")
                .height(28.0)
                .on_click(move || below.update(|v| *v += 1)),
        ])
        .padding(20.0)
        .spacing(8.0)
    }
}

#[test]
fn menu_opens_anchored_selects_esc_outside_and_keyboard() {
    let mut rt = Runtime::new::<MenuApp>((420.0, 320.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (open, choice, dismissed, below) = MENU.with(|m| m.borrow().clone().unwrap());

    let trig = rt.rect_of_key("trigger").unwrap();
    assert!(approx(trig.x, 20.0));
    assert!(approx(trig.y, 20.0));
    let trig_c = (trig.x + 12.0, trig.y + 12.0);

    // Row geometry: width = max(160, widest label + 44) = 160, height = 12 + 2*32 + 2 = 78.
    // Anchored below the trigger: (20, 20+34.2+4) = (20, 58.2).
    let row0 = Rect::new(20.0 + 6.0, 58.2 + 6.0, 160.0 - 12.0, 32.0);
    let row1 = Rect::new(20.0 + 6.0, 58.2 + 6.0 + 34.0, 160.0 - 12.0, 32.0);

    // Open via the trigger; click the second row.
    rt.click(trig_c.0, trig_c.1);
    assert!(open.peek());
    rt.sync();
    // "below" sits under the menu panel; clicking the row hits the menu, not "below".
    rt.click(row1.x + 20.0, row1.y + 16.0);
    assert_eq!(choice.peek(), 1, "clicking a menu row runs its on_select");
    assert_eq!(dismissed.peek(), 1, "selecting dismisses the menu");
    assert!(!open.peek());
    assert_eq!(below.peek(), 0, "menu swallows clicks over the tree behind it");
    rt.sync();

    // Re-open; click outside -> dismiss without selecting.
    rt.click(trig_c.0, trig_c.1);
    rt.sync();
    rt.click(380.0, 300.0);
    assert_eq!(dismissed.peek(), 2);
    assert!(!open.peek());
    assert_eq!(choice.peek(), 1);
    rt.sync();

    // Re-open; Esc dismisses.
    rt.click(trig_c.0, trig_c.1);
    rt.sync();
    rt.key_down(0x1B, false, false);
    assert_eq!(dismissed.peek(), 3);
    assert!(!open.peek());
    rt.sync();

    // Re-open; keyboard: Down moves the cursor to row 0 (from "none"), Enter activates it.
    rt.click(trig_c.0, trig_c.1);
    rt.sync();
    rt.key_down(0x28, false, false); // Down
    rt.key_down(0x0D, false, false); // Enter
    assert_eq!(choice.peek(), 0, "keyboard Enter activates the menu cursor row");
    assert_eq!(dismissed.peek(), 4);
    assert!(!open.peek());
    rt.sync();

    // Re-open; Up from "none" lands on the last row (1) and Enter confirms it.
    rt.click(trig_c.0, trig_c.1);
    rt.sync();
    rt.key_down(0x26, false, false); // Up
    rt.key_down(0x0D, false, false); // Enter
    assert_eq!(choice.peek(), 1);
    assert!(!open.peek());
    let _ = row0;
}

// ============================================================ 5. tooltip + toast

struct TipToastApp;

thread_local! {
    static TIP: RefCell<Option<State<String>>> = const { RefCell::new(None) };
}

impl App for TipToastApp {
    fn new(cx: &mut AppCx) -> Self {
        let sent = cx.use_state(String::new);
        TIP.with(|t| *t.borrow_mut() = Some(sent));
        Self
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            icon(Icon::Info).key("tip").icon_size(24.0).tooltip("helpful hint"),
            text("plain").key("plain").height(20.0),
        ])
        .padding(20.0)
        .spacing(12.0)
    }

    fn on_key(&mut self, cx: &mut Cx, key: KeyEvent) -> bool {
        if key.vk == 0x54 {
            let msg = format!("toast {}", self.toasts_shown());
            TIP.with(|t| {
                t.borrow().clone().unwrap().set(msg.clone());
            });
            cx.toast(msg);
            return true;
        }
        false
    }
}

impl TipToastApp {
    fn toasts_shown(&self) -> i32 {
        1
    }
}

#[test]
fn tooltip_appears_after_hover_delay_and_toast_auto_dismisses() {
    let mut rt = Runtime::new::<TipToastApp>((400.0, 240.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();

    // ---- tooltip ----
    let tip = rt.rect_of_key("tip").unwrap();
    rt.pointer_move(tip.x + 12.0, tip.y + 12.0);
    assert_eq!(rt.tooltip_visible(), None, "tooltip is not instant");
    // First tick only flushes the hover redraw; hover time accumulates across ticks.
    let _ = rt.tick(0.05);
    assert_eq!(rt.tooltip_visible(), None);
    let _ = rt.tick(0.3);
    assert_eq!(rt.tooltip_visible(), None);
    // Crossing the ~500 ms delay shows it and requests a frame.
    assert!(rt.tick(0.2), "frame that reveals the tooltip must redraw");
    assert_eq!(rt.tooltip_visible().as_deref(), Some("helpful hint"));
    // Staying hovered keeps it without requesting further frames.
    assert!(!rt.tick(0.1));
    assert_eq!(rt.tooltip_visible().as_deref(), Some("helpful hint"));
    // Leaving the node hides it immediately.
    rt.pointer_move(390.0, 230.0);
    assert_eq!(rt.tooltip_visible(), None);

    // ---- toast via Cx::toast in App::on_key ----
    rt.key_down(0x54, false, false); // 'T'
    assert_eq!(rt.toast_count(), 1, "Cx::toast queues a runtime-timed toast");
    assert_eq!(TIP.with(|t| t.borrow().clone().unwrap().peek()), "toast 1");
    // Still alive just before the lifetime ends...
    rt.tick(1.0);
    assert_eq!(rt.toast_count(), 1);
    rt.tick(1.0);
    assert_eq!(rt.toast_count(), 1);
    // ...and auto-dismissed once TOAST_DURATION elapsed (no app timer involved).
    rt.tick(TOAST_DURATION);
    assert_eq!(rt.toast_count(), 0);
    // Public helper as well.
    rt.toast("direct");
    assert_eq!(rt.toast_count(), 1);
    rt.settle_animations();
    assert_eq!(rt.toast_count(), 1, "settle keeps live toasts visible for screenshots");
}

// ============================================================ 6. focus: .focused(bool) / Cx::request_focus

struct FocusApp {
    show: State<bool>,
}

thread_local! {
    static FOCUS: RefCell<Option<State<bool>>> = const { RefCell::new(None) };
}

impl App for FocusApp {
    fn new(cx: &mut AppCx) -> Self {
        let show = cx.use_state(|| true);
        FOCUS.with(|f| *f.borrow_mut() = Some(show.clone()));
        Self { show }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let show = self.show.get();
        vstack(vec![
            text_field(State::new(String::new()))
                .key("name")
                .focused(show),
            text_field(State::new(String::new())).key("other"),
            text("not focusable").key("plain"),
        ])
        .padding(20.0)
        .spacing(8.0)
    }

    fn on_key(&mut self, cx: &mut Cx, key: KeyEvent) -> bool {
        match key.vk {
            // 'F' focuses "other" imperatively; 'N' tries to focus a non-focusable node.
            0x46 => {
                cx.request_focus("other");
                true
            }
            0x4E => {
                cx.request_focus("plain");
                true
            }
            _ => false,
        }
    }
}

#[test]
fn focused_modifier_rising_edge_and_request_focus() {
    let mut rt = Runtime::new::<FocusApp>((360.0, 240.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let show = FOCUS.with(|f| f.borrow().clone().unwrap());
    let name = rt.id_of_key("name").unwrap();
    let other = rt.id_of_key("other").unwrap();

    // First build with `.focused(true)` focuses the field.
    assert_eq!(rt.focused(), Some(name));
    assert!(rt.has_text_focus());

    // User moves focus away; a later rebuild with `.focused(true)` still set must not steal
    // focus back (no rising edge).
    let o = rt.rect_of_key("other").unwrap();
    rt.click(o.x + 20.0, o.y + 10.0);
    assert_eq!(rt.focused(), Some(other));
    rt.mark_dirty();
    rt.sync();
    assert_eq!(rt.focused(), Some(other), "steady .focused(true) must not steal focus");

    // Falling then rising edge moves focus back to "name".
    show.set(false);
    rt.sync();
    assert_eq!(rt.focused(), Some(other), "falling edge only blurs its own node");
    show.set(true);
    rt.sync();
    assert_eq!(rt.focused(), Some(name), "rising edge focuses the node");

    // Cx::request_focus("other") from App::on_key.
    rt.key_down(0x46, false, false); // 'F'
    assert_eq!(rt.focused(), Some(other));
    // Requesting a non-focusable key is ignored.
    rt.key_down(0x4E, false, false); // 'N'
    assert_eq!(rt.focused(), Some(other), "non-focusable target is ignored");
    // Public Runtime helper.
    assert!(rt.request_focus("name"));
    assert_eq!(rt.focused(), Some(name));
    assert!(!rt.request_focus("plain"));
    assert!(!rt.request_focus("missing"));
    assert_eq!(rt.focused(), Some(name));
}

// ============================================================ 7. multi-line text_editor

struct EditorApp {
    body: State<String>,
    sent: State<i32>,
}

thread_local! {
    static EDITOR: RefCell<Option<(State<String>, State<i32>)>> = const { RefCell::new(None) };
}

fn editor_props(body: State<String>, sent: State<i32>) -> Element {
    let sent2 = sent.clone();
    vstack(vec![
        text_editor(body)
            .key("editor")
            .placeholder("write a reply...")
            .on_submit(move || sent2.update(|v| *v += 1)),
        text_editor(State::new("x".repeat(400)))
            .key("bounded")
            .max_height(60.0)
            .min_height(40.0),
        text_editor(State::new(String::new()))
            .key("tall")
            .min_height(90.0),
        button("send")
            .key("send")
            .on_click(move || sent.update(|v| *v += 1)),
    ])
    .padding(20.0)
    .spacing(10.0)
    .frame(300.0, 420.0)
}

impl App for EditorApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            body: cx.use_state(|| "first line".to_string()),
            sent: cx.use_state(|| 0),
        };
        EDITOR.with(|e| *e.borrow_mut() = Some((app.body.clone(), app.sent.clone())));
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        editor_props(self.body.clone(), self.sent.clone())
    }
}

#[test]
fn text_editor_multiline_grows_scrolls_and_submits_on_ctrl_enter() {
    let mut rt = Runtime::new::<EditorApp>((360.0, 460.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (body, sent) = EDITOR.with(|e| e.borrow().clone().unwrap());
    assert_eq!(body.peek(), "first line");

    let r = rt.rect_of_key("editor").unwrap();
    assert_eq!(r.x, 20.0);
    assert_eq!(r.w, 260.0, "editor stretches across the VStack content width");
    // "first line" (10 chars * 0.5 * 13 = 65dp) fits on one 240dp line: 13dp + 2*8 padding = 29
    // -> clamped to the 36dp minimum height.
    assert_eq!(r.h, 36.0);

    // Bounded editor: 400 chars -> many wrapped lines, clamped by max_height(60).
    assert_eq!(rt.rect_of_key("bounded").unwrap().h, 60.0);
    // Min height wins over the natural size.
    assert_eq!(rt.rect_of_key("tall").unwrap().h, 90.0);

    // Focus + typing + Enter inserts a newline (does NOT submit). The click lands right
    // after the measured end of "first line" (10 chars * 6.5dp = 65dp from the inner left
    // edge, 10dp editor padding), so the caret sits at the end of the text.
    rt.click(r.x + 10.0 + 67.0, r.y + 15.0);
    assert_eq!(rt.focused(), rt.id_of_key("editor"));
    assert!(rt.has_text_focus());
    rt.char('!');
    assert_eq!(body.peek(), "first line!");
    rt.key_down(0x0D, false, false); // Enter
    assert_eq!(body.peek(), "first line!\n", "Enter inserts a newline in a text editor");
    assert_eq!(sent.peek(), 0, "plain Enter does not submit");
    rt.char('x');
    assert_eq!(body.peek(), "first line!\nx");
    assert_eq!(rt.focused(), rt.id_of_key("editor"), "Enter keeps focus");

    // Auto-grow: a long wrapped body makes the editor taller than its 36dp minimum.
    let before = rt.rect_of_key("editor").unwrap().h;
    rt.char('y');
    rt.char('y');
    // Direct state write with 120 chars -> 120*6.5 = 780dp / 240dp = 4 lines -> 52 + 16 = 68dp.
    body.set("z".repeat(120));
    rt.sync();
    let grown = rt.rect_of_key("editor").unwrap().h;
    assert!(grown > before, "editor grows with wrapped content: {before} -> {grown}");
    assert_eq!(grown, 4.0 * 13.0 + 16.0);
    // The binding write replaced the edit buffer; typing continues from the new value.
    rt.char('!');
    assert_eq!(body.peek().chars().count(), 121);

    // Ctrl+Enter with `.on_submit` submits and is consumed (no newline appended).
    let len_before = body.peek().chars().count();
    rt.key_down(0x0D, true, false);
    assert_eq!(sent.peek(), 1, "Ctrl+Enter runs on_submit on a text editor");
    assert_eq!(body.peek().chars().count(), len_before);
    assert_eq!(rt.focused(), rt.id_of_key("editor"));

    // Esc bubbles out of the editor and blurs (no app handler).
    rt.key_down(0x1B, false, false);
    assert_eq!(rt.focused(), None);

    // Tab traversal reaches the editor and leaves it toward "bounded".
    rt.focus_next(false);
    assert_eq!(rt.focused(), rt.id_of_key("editor"));
    rt.key_down(0x09, false, false);
    assert_eq!(rt.focused(), rt.id_of_key("bounded"));

    // Click focuses an editor as well.
    let b = rt.rect_of_key("bounded").unwrap();
    rt.click(b.x + 20.0, b.y + 20.0);
    assert_eq!(rt.focused(), rt.id_of_key("bounded"));
}

// ============================================================ 8. layout fixes

#[test]
fn button_intrinsic_width_reserves_trailing_and_leading_icon_slots() {
    // FakeTextMeasure: 1 char = 0.5 * 13.5 = 6.75dp -> "ABCD" = 27dp.
    let tree = hstack(vec![
        button("ABCD"),
        button("ABCD").trailing_icon(Icon::ChevronDown),
        button("ABCD").icon(Icon::Plus),
        button("ABCD").icon(Icon::Plus).trailing_icon(Icon::ChevronDown),
        button("ABCD").icon(Icon::Plus).trailing_icon(Icon::ChevronDown).leading(true),
        button("ABCD").trailing_icon(Icon::ChevronDown).leading(true),
    ])
    .frame(900.0, 40.0)
    .spacing(0.0)
    .align(Align::Center);
    let l = layout_elements(&tree, (900.0, 300.0), &fake());
    let widths: Vec<f32> = (1..=6).map(|i| l.rect(i).w).collect();
    // plain: 17 + 27 + 17 = 61
    assert_eq!(widths[0], 61.0);
    // trailing only: 34 + label + 34 = 95 (was label + 50 -> overlap)
    assert_eq!(widths[1], 95.0);
    // leading icon, centered: 34 + label = 61
    assert_eq!(widths[2], 61.0);
    // icon + trailing, centered: 26 + label + 34 = 87
    assert_eq!(widths[3], 87.0);
    // leading style: 26 + label + 34 = 87
    assert_eq!(widths[4], 87.0);
    // leading style without icon: 14 + label + 34 = 75
    assert_eq!(widths[5], 75.0);
    // The title box of a centered button with a trailing icon is `w - 34 - 34`; it must fit
    // the whole label.
    assert!(widths[1] - 68.0 >= 27.0 - 0.001);
}

#[test]
fn flex_distribution_is_clamped_to_max_width_and_min_wins_over_smaller_max() {
    let make = || {
        hstack(vec![
            // Grows with flex(2) but must stay clamped to max_width(420).
            button("x").width(420.0).max_width(420.0).flex(2.0),
            button("y").flex(1.0),
        ])
        .spacing(0.0)
        .align(Align::Center)
    };
    for (vw, fw) in [(1180.0f32, 1180.0f32), (1500.0, 1500.0)] {
        let l = layout_elements(&make(), (fw, 100.0), &fake());
        let _ = vw;
        assert_eq!(l.rect(1).w, 420.0, "flex-grown width must be clamped to max_width at {fw}");
        assert!(l.rect(2).w > 0.0);
    }
    // Height flex is clamped by max_height in a VStack.
    let tree = vstack(vec![
        text("a").flex(1.0).max_height(50.0),
        text("b").flex(1.0),
    ])
    .frame(100.0, 300.0)
    .spacing(0.0);
    let l = layout_elements(&tree, (400.0, 400.0), &fake());
    assert_eq!(l.rect(1).h, 50.0);

    // max < min: min wins (clamp to [min, min]); documented in GLASSUI_DECLARATIVE §3.5.
    let tree = hstack(vec![
        button("x").width(100.0).min_width(150.0).max_width(120.0).flex(1.0),
        button("y").flex(1.0),
    ])
    .frame(400.0, 40.0)
    .spacing(0.0);
    let l = layout_elements(&tree, (400.0, 300.0), &fake());
    assert_eq!(l.rect(1).w, 150.0, "min_width wins when max_width < min_width");
    // Explicit width below both constraints is lifted to min as well.
    let l = layout_elements(
        &button("x").width(100.0).min_width(150.0).max_width(120.0),
        (400.0, 300.0),
        &fake(),
    );
    assert_eq!(l.root().w, 150.0);
}

// ============================================================ 9. stable group paths

struct DriftApp {
    banner: State<bool>,
    items: State<Vec<(String, State<String>)>>,
}

type DriftStates = (State<bool>, State<Vec<(String, State<String>)>>);
thread_local! {
    static DRIFT: RefCell<Option<DriftStates>> = const { RefCell::new(None) };
}

impl App for DriftApp {
    fn new(cx: &mut AppCx) -> Self {
        let items = cx.use_state(|| {
            vec![
                (String::from("A"), State::new(String::new())),
                (String::from("B"), State::new(String::new())),
                (String::from("C"), State::new(String::new())),
            ]
        });
        let banner = cx.use_state(|| false);
        DRIFT.with(|d| *d.borrow_mut() = Some((banner.clone(), items.clone())));
        Self { banner, items }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let items = self.items.get();
        // Build children conditionally: the optional banner is inserted BEFORE the list,
        // so the list's group slot shifts between 0 and 1.
        let mut kids: Vec<Element> = vec![];
        if self.banner.get() {
            kids.push(optional(Some(text("banner").key("banner").height(20.0))));
        }
        kids.push(for_each(&items, |(n, _)| n.clone(), |(n, st)| {
            text_field(st.clone()).key(n.clone()).height(30.0)
        }));
        vstack(kids).padding(10.0).spacing(6.0).frame(300.0, 260.0)
    }
}

#[test]
fn toggling_an_earlier_conditional_sibling_keeps_list_state_and_focus() {
    let mut rt = Runtime::new::<DriftApp>((360.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (banner, items) = DRIFT.with(|d| d.borrow().clone().unwrap());
    let state_of = |name: &str| {
        items
            .peek()
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, s)| s.clone())
            .unwrap()
    };

    let a0 = rt.rect_of_key("A").unwrap();
    assert_eq!(a0, Rect::new(10.0, 10.0, 280.0, 30.0));
    let a_id = rt.id_of_key("A").unwrap();

    // Type into A.
    rt.click(a0.x + 20.0, a0.y + 10.0);
    assert_eq!(rt.focused(), Some(a_id));
    rt.char('x');
    assert_eq!(state_of("A").peek(), "x");

    // Insert the conditional sibling BEFORE the list: the list's group slot shifts.
    banner.set(true);
    rt.sync();
    let a1 = rt.rect_of_key("A").unwrap();
    assert_eq!(a1.y, 36.0, "row A moved down below the banner (20 + 6)");
    assert_eq!(rt.id_of_key("A"), Some(a_id), "row A must keep its node id");
    assert_eq!(rt.focused(), Some(a_id), "focus must survive the sibling insertion");
    rt.char('y');
    assert_eq!(state_of("A").peek(), "xy", "row A keeps its edit state");
    // Node A is still the same node (no re-created TextInputState).
    let edit = rt.text_state(a_id).unwrap();
    assert_eq!(edit.value, "xy");

    // Remove the conditional sibling again: identity, state and focus stay put.
    banner.set(false);
    rt.sync();
    assert_eq!(rt.rect_of_key("A").unwrap().y, 10.0);
    assert_eq!(rt.id_of_key("A"), Some(a_id));
    assert_eq!(rt.focused(), Some(a_id));
    rt.char('z');
    assert_eq!(state_of("A").peek(), "xyz");
    assert_eq!(state_of("B").peek(), "");
}

// ============================================================ 10. hover bubbling

struct HoverApp {
    row_hover: State<bool>,
    star_hover: State<bool>,
    more_clicks: State<i32>,
}

type HoverStates = (State<bool>, State<bool>, State<i32>);
thread_local! {
    static HOVER: RefCell<Option<HoverStates>> = const { RefCell::new(None) };
}

impl App for HoverApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            row_hover: cx.use_state(|| false),
            star_hover: cx.use_state(|| false),
            more_clicks: cx.use_state(|| 0),
        };
        HOVER.with(|h| {
            *h.borrow_mut() = Some((app.row_hover.clone(), app.star_hover.clone(), app.more_clicks.clone()))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let row_hover = self.row_hover.clone();
        let star_hover = self.star_hover.clone();
        let clicks = self.more_clicks.clone();
        vstack(vec![
            hstack(vec![
                text("row-title").key("row-title").flex(1.0).height(30.0),
                icon(Icon::Star)
                    .key("star")
                    .icon_size(16.0)
                    .on_hover(move |h| star_hover.set(h)),
                icon_button(Icon::More)
                    .key("more")
                    .on_click(move || clicks.update(|v| *v += 1)),
            ])
            .key("row")
            .height(36.0)
            .spacing(6.0)
            .align(Align::Center)
            .on_hover(move |h| row_hover.set(h)),
            text("outside").key("outside").height(20.0),
        ])
        .padding(10.0)
        .spacing(8.0)
    }
}

#[test]
fn hover_bubbles_to_ancestors_and_leaves_only_when_leaving_the_subtree() {
    let mut rt = Runtime::new::<HoverApp>((320.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (row_hover, star_hover, more_clicks) = HOVER.with(|h| h.borrow().clone().unwrap());
    let row = rt.rect_of_key("row").unwrap();
    let star = rt.rect_of_key("star").unwrap();
    let more = rt.rect_of_key("more").unwrap();
    let cy = row.y + row.h * 0.5;

    // Enter the row on its title text: row hover fires, star stays cold.
    rt.pointer_move(row.x + 10.0, cy);
    assert!(row_hover.peek());
    assert!(!star_hover.peek());

    // Move onto the interactive star child: star hover fires AND the row stays hovered.
    rt.pointer_move(star.x + star.w * 0.5, star.y + star.h * 0.5);
    assert!(star_hover.peek(), "nested control gets its own hover");
    assert!(row_hover.peek(), "ancestor keeps hover while pointer is on a child");

    // Move onto the icon button child: row stays hovered, star leaves, click still works.
    rt.pointer_move(more.x + more.w * 0.5, more.y + more.h * 0.5);
    assert!(row_hover.peek(), "row hover must not flicker between interactive children");
    assert!(!star_hover.peek(), "star hover ends when leaving the star");
    rt.click(more.x + more.w * 0.5, more.y + more.h * 0.5);
    assert_eq!(more_clicks.peek(), 1);

    // Leaving the whole subtree (also when a child was the topmost hit) ends row hover.
    rt.pointer_move(row.x + 10.0, cy);
    rt.pointer_move(5.0, 190.0);
    assert!(!row_hover.peek(), "row hover ends once the pointer leaves the row");
    assert!(!star_hover.peek());
}

// ============================================================ 11. scrollbar thumb + scroll offset

#[test]
fn scrollbar_thumb_geometry_is_pure_and_proportional() {
    let vp = Rect::new(10.0, 20.0, 100.0, 200.0);
    // Content fits -> no thumb.
    assert_eq!(scrollbar_thumb(vp, 200.0, 0.0, 0.0), None);
    assert_eq!(scrollbar_thumb(Rect::new(0.0, 0.0, 100.0, 50.0), 50.0, 0.0, 0.0), None);
    // Too small viewport -> no thumb.
    assert_eq!(scrollbar_thumb(Rect::new(0.0, 0.0, 8.0, 100.0), 400.0, 0.0, 300.0), None);

    // Track = viewport inset 3dp: (23 .. 217), 194dp tall. Content 400dp = 2x viewport.
    let t0 = scrollbar_thumb(vp, 400.0, 0.0, 200.0).unwrap();
    assert_eq!(t0, Rect::new(10.0 + 100.0 - 3.0 - 4.0, 23.0, 4.0, 97.0));
    let t1 = scrollbar_thumb(vp, 400.0, 100.0, 200.0).unwrap();
    assert_eq!(t1.h, 97.0);
    assert!((t1.y - (23.0 + 97.0 * 0.5)).abs() < 1e-4);
    let t2 = scrollbar_thumb(vp, 400.0, 200.0, 200.0).unwrap();
    assert!((t2.y - 120.0).abs() < 1e-4, "scrolled to the end -> thumb bottom at track bottom");
    // Out-of-range scroll clamps to the track.
    let t3 = scrollbar_thumb(vp, 400.0, 999.0, 200.0).unwrap();
    assert!((t3.y - 120.0).abs() < 1e-3);
    // Huge content -> thumb shrinks to the 24dp minimum and slides proportionally.
    let t4 = scrollbar_thumb(vp, 10_000.0, 500.0, 9_800.0).unwrap();
    assert_eq!(t4.h, 24.0);
    assert!((t4.y - (23.0 + (194.0 - 24.0) * (500.0 / 9_800.0))).abs() < 1e-3);
    // Thumb never leaves the viewport.
    for s in [0.0, 50.0, 100.0, 150.0, 200.0] {
        let t = scrollbar_thumb(vp, 400.0, s, 200.0).unwrap();
        assert!(t.y >= vp.y + 3.0 - 1e-4 && t.bottom() <= vp.bottom() - 3.0 + 1e-4);
        assert!(t.x >= vp.x && t.right() <= vp.right());
    }
}

struct ScrollOffsetApp;

impl App for ScrollOffsetApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        let rows: Vec<Element> = (0..10)
            .map(|i| text(format!("r{i}")).key(format!("r{i}")).height(30.0))
            .collect();
        vstack(vec![scroll_view(vstack(rows).spacing(0.0)).key("sv").frame(100.0, 100.0)])
            .padding(10.0)
    }
}

#[test]
fn runtime_exposes_scroll_offset_and_scrollbar_thumb_stays_inside_viewport() {
    let mut rt = Runtime::new::<ScrollOffsetApp>((300.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let sv = rt.rect_of_key("sv").unwrap();
    assert_eq!(sv, Rect::new(10.0, 10.0, 100.0, 100.0));
    // 10 rows * 30 = 300dp content in a 100dp viewport -> scroll_max = 200.
    assert_eq!(rt.scroll_offset_of_key("sv"), Some((0.0, 200.0)));
    assert_eq!(rt.scroll_offset_of_key("r0"), None, "non-scroll nodes report None");

    rt.wheel(50.0, 50.0, -1.0);
    rt.settle_animations();
    let (offset, max) = rt.scroll_offset_of_key("sv").unwrap();
    assert_eq!(max, 200.0);
    assert!((offset - 56.0).abs() < 0.01, "one wheel notch scrolls 56dp: {offset}");
    // The thumb math on the live viewport stays inside it and moves with the offset.
    let thumb = scrollbar_thumb(sv, sv.h + max, offset, max).unwrap();
    assert!(thumb.y > sv.y + 3.0);
    assert!(thumb.bottom() <= sv.bottom() - 3.0 + 1e-4);
    assert!(thumb.right() <= sv.right());
    let top = scrollbar_thumb(sv, sv.h + max, 0.0, max).unwrap();
    assert!(thumb.y > top.y);

    // Wheel over the scroll area still works while the pointer is over rows.
    rt.wheel(20.0, 20.0, -1.0);
    rt.settle_animations();
    let (offset2, _) = rt.scroll_offset_of_key("sv").unwrap();
    assert!((offset2 - 112.0).abs() < 0.01);
    let _ = approx(0.0, 0.0);
}

// ============================================================ 9. SwiftUI 27 top bar

struct TopBarApp {
    clicks: State<i32>,
}

thread_local! {
    static TOPBAR: RefCell<Option<State<i32>>> = const { RefCell::new(None) };
}

impl App for TopBarApp {
    fn new(cx: &mut AppCx) -> Self {
        let clicks = cx.use_state(|| 0);
        TOPBAR.with(|t| *t.borrow_mut() = Some(clicks.clone()));
        Self { clicks }
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        let c = self.clicks.clone();
        vstack(vec![
            top_bar(
                "标题",
                vec![icon_button(Icon::ChevronLeft).key("back")],
                vec![button("右侧").key("right").on_click(move || c.update(|v| *v += 1))],
            )
            .key("bar"),
            card(text("内容").key("body")).key("card").flex(1.0),
        ])
        .spacing(0.0)
    }
}

#[test]
fn top_bar_centers_the_title_and_keeps_both_side_slots_clickable() {
    // Pure layout: the title box spans the whole bar (centered text), the side slots are symmetric.
    let l = layout_elements(
        &top_bar("标题", vec![], vec![button("Go").key("go")]),
        (600.0, 200.0),
        &fake(),
    );
    assert_eq!(l.root(), Rect::new(0.0, 0.0, 600.0, TypeScale::top_bar_height_dp()));
    // Child 1 = title text: full bar content width (9dp padding each side) -> text centered in it.
    let title = l.rect(1);
    assert!(
        approx(title.x, 9.0)
            && approx(title.y, 9.0)
            && approx(title.w, 582.0)
            && approx(title.h, TypeScale::top_bar_height_dp() - 18.0)
    );
    assert!((title.center_x() - 300.0).abs() < 0.01, "title box is centered on the bar");

    // Runtime: both side slots accept clicks.
    let mut rt = Runtime::new::<TopBarApp>((600.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let bar = rt.rect_of_key("bar").unwrap();
    assert_eq!(bar, Rect::new(0.0, 0.0, 600.0, TypeScale::top_bar_height_dp()));
    let right = rt.rect_of_key("right").unwrap();
    assert!(right.x > 400.0, "trailing slot sits on the right edge: {right:?}");
    assert!(approx(right.h, TypeScale::top_bar_height_dp() - 18.0));
    let clicks = TOPBAR.with(|t| t.borrow().clone().unwrap());
    rt.click(right.x + right.w * 0.5, right.y + right.h * 0.5);
    rt.sync();
    assert_eq!(clicks.peek(), 1, "trailing top-bar button must be clickable");
    let back = rt.rect_of_key("back").unwrap();
    assert!(back.x < 80.0, "leading slot sits on the left edge: {back:?}");
    // The content card below is solid (no glass) and fills the remaining height.
    let card_rect = rt.rect_of_key("card").unwrap();
    assert!(approx(card_rect.x, 0.0) && approx(card_rect.y, TypeScale::top_bar_height_dp()));
    assert!(
        approx(card_rect.w, 600.0)
            && approx(card_rect.h, 300.0 - TypeScale::top_bar_height_dp()),
        "card fills the rest below the top bar: {card_rect:?}"
    );
}

// ============================================================ v3.2.0: overlay scroll, scroll_to, ambient_mesh & image spin

struct OverlayScrollApp {
    sheet_open: State<bool>,
    scroll_target: State<f32>,
    spinning: State<bool>,
}

thread_local! {
    static OV_SCROLL: RefCell<Option<(State<bool>, State<f32>, State<bool>)>> = const { RefCell::new(None) };
}

impl App for OverlayScrollApp {
    fn new(cx: &mut AppCx) -> Self {
        let sheet_open = cx.use_state(|| true);
        let scroll_target = cx.use_state(|| 0.0f32);
        let spinning = cx.use_state(|| true);
        OV_SCROLL.with(|slot| {
            *slot.borrow_mut() = Some((sheet_open.clone(), scroll_target.clone(), spinning.clone()));
        });
        Self {
            sheet_open,
            scroll_target,
            spinning,
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let target_y = self.scroll_target.get();
        let spin = self.spinning.get();
        let close = self.sheet_open.clone();
        let px: std::sync::Arc<[u8]> = std::sync::Arc::from(vec![255u8; 4 * 4 * 4]);
        zstack(vec![
            ambient_mesh([
                ColorF::rgb(0.2, 0.4, 0.9),
                ColorF::rgb(0.8, 0.2, 0.5),
                ColorF::rgb(0.1, 0.7, 0.8),
                ColorF::rgb(0.05, 0.06, 0.09),
            ])
            .ambient_mode(1)
            .ambient_speed(0.6)
            .key("mesh")
            .fill(),
            image_bgra("spin-test", 4, 4, px)
                .frame(64.0, 64.0)
                .radius(32.0)
                .spin(if spin { 18.0 } else { 0.0 })
                .key("disc"),
        ])
        .fill()
        .sheet(self.sheet_open.get(), move || close.set(false), move || {
            let mut rows = Vec::new();
            for i in 0..40 {
                rows.push(text(format!("Queue row {i}")).height(28.0));
            }
            glass_panel(
                scroll_view(vstack(rows).spacing(4.0))
                    .scroll_to(target_y)
                    .key("sheet_scroll")
                    .height(160.0),
            )
            .width(360.0)
            .padding(12.0)
        })
    }
}

#[test]
fn sheet_scroll_view_accepts_wheel_and_programmatic_scroll_to() {
    let mut rt = Runtime::new::<OverlayScrollApp>((600.0, 480.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    rt.settle_animations();

    let rect = rt.rect_of_key("sheet_scroll").expect("sheet_scroll laid out");
    let (off0, max_s) = rt.scroll_offset_of_key("sheet_scroll").unwrap();
    assert!(max_s > 400.0, "sheet scroll content overflows: max={max_s}");
    assert!(approx(off0, 0.0));

    // Wheel inside the Sheet scrolls `sheet_scroll` directly (never swallowed by Blocked).
    rt.wheel(rect.center_x(), rect.center_y(), -2.0);
    for _ in 0..30 {
        rt.tick(1.0 / 60.0);
    }
    let (off1, _) = rt.scroll_offset_of_key("sheet_scroll").unwrap();
    assert!(off1 > 50.0, "wheel inside sheet must scroll the sheet's scroll_view: {off1}");

    // Programmatic `.scroll_to(y)` springs smoothly to target_y.
    let (_open, scroll_target, _spin) = OV_SCROLL.with(|s| s.borrow().clone().unwrap());
    scroll_target.set(320.0);
    rt.sync();
    for _ in 0..45 {
        rt.tick(1.0 / 60.0);
    }
    let (off2, _) = rt.scroll_offset_of_key("sheet_scroll").unwrap();
    assert!(
        (off2 - 320.0).abs() < 15.0,
        "scroll_to(320.0) must settle near 320.0, got {off2}"
    );
}

#[test]
fn ambient_mesh_and_image_spin_tick_without_rebuilding_app_body() {
    let mut rt = Runtime::new::<OverlayScrollApp>((600.0, 480.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    rt.settle_animations();

    let fp0 = rt.uia_fingerprint();
    let redraw = rt.tick(1.0 / 60.0);
    assert!(redraw, "flowing ambient_mesh / spinning image must request redraw");
    let fp1 = rt.uia_fingerprint();
    assert_eq!(fp0.0, fp1.0, "continuous GPU animations must not rebuild App::body()");
}
