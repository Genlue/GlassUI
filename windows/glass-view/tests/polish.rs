//! P2 polish tests (no GPU needed): `ActionCx` click/select/submit callbacks, toast
//! kind/duration/action, rich menu items (icon / shortcut / disabled / separator), and
//! `text_editor` selection + precise caret / double-click word selection.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use glass_view::layout::FakeTextMeasure;
use glass_view::prelude::*;
use glass_view::render::{
    toast_action_hit_rect, toast_action_rect, toast_action_width, toast_base_rect,
    toast_content_width, toast_kind_color, toast_kind_icon, toast_message_rect,
};
use glass_view::{
    ActionCx, Runtime, ToastKind, ToastOptions, TOAST_DURATION, TOAST_FADE, TOAST_MAX_DURATION,
    TOAST_MIN_DURATION,
};

fn fake() -> FakeTextMeasure {
    FakeTextMeasure::default()
}

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.6
}

// ============================================================ ① ActionCx

struct ActionApp {
    undo: State<i32>,
    submitted: State<i32>,
}

thread_local! {
    static ACTION: RefCell<Option<(State<i32>, State<i32>)>> = const { RefCell::new(None) };
    static SAW_DARK: Cell<bool> = const { Cell::new(false) };
}

impl App for ActionApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            undo: cx.use_state(|| 0),
            submitted: cx.use_state(|| 0),
        };
        ACTION.with(|a| *a.borrow_mut() = Some((app.undo.clone(), app.submitted.clone())));
        app
    }

    fn body(&mut self, cx: &mut Cx) -> Element {
        SAW_DARK.set(cx.dark());
        let undo = self.undo.clone();
        let sub = self.submitted.clone();
        vstack(vec![
            button("go")
                .key("act")
                .on_click_cx(|cx: &mut ActionCx| {
                    // No State queue: commands are applied right after this callback returns.
                    cx.toast("from click");
                    cx.set_dark(true);
                    cx.request_focus("field");
                }),
            button("save")
                .key("act2")
                .on_click_cx(move |cx: &mut ActionCx| {
                    let undo = undo.clone();
                    cx.toast_with(
                        "已保存",
                        ToastOptions::new()
                            .kind(ToastKind::Success)
                            .duration(0.8)
                            .action("撤销", move || undo.update(|v| *v += 1)),
                    );
                }),
            text_field(State::new("hello".to_string()))
                .key("field")
                .on_submit_cx(move |cx: &mut ActionCx| {
                    sub.update(|v| *v += 1);
                    cx.toast("submitted");
                }),
        ])
        .padding(20.0)
        .spacing(10.0)
        .frame(420.0, 260.0)
    }

    fn on_key(&mut self, cx: &mut Cx, key: KeyEvent) -> bool {
        if key.vk == 0x57 {
            // 'W' → Cx::toast_with (default 2.4dp lifetime warning toast).
            cx.toast_with("warn", ToastOptions::new().kind(ToastKind::Warning));
            return true;
        }
        false
    }
}

#[test]
fn action_cx_click_toasts_switches_dark_and_requests_focus_without_state_queue() {
    let mut rt = Runtime::new::<ActionApp>((440.0, 280.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (undo, submitted) = ACTION.with(|a| a.borrow().clone().unwrap());
    assert!(!rt.dark());
    assert!(!SAW_DARK.get());

    let act = rt.rect_of_key("act").unwrap();
    rt.click(act.x + 12.0, act.y + 12.0);
    // Commands from on_click_cx were applied when the callback returned (inside the click).
    assert_eq!(rt.toast_count(), 1, "ActionCx::toast queues a toast directly");
    assert_eq!(rt.toast_messages(), vec![("from click".to_string(), ToastKind::Info)]);
    assert!(rt.dark(), "ActionCx::set_dark switched the runtime appearance");
    assert_eq!(rt.focused(), rt.id_of_key("field"), "ActionCx::request_focus focused the field");
    rt.sync();
    assert!(SAW_DARK.get(), "next body rebuild sees the new appearance");

    // ActionCx::toast_with with kind / duration / action (action closes the toast on click).
    let act2 = rt.rect_of_key("act2").unwrap();
    rt.click(act2.x + 12.0, act2.y + 12.0);
    assert_eq!(rt.toast_count(), 2);
    assert_eq!(
        rt.toast_messages().last().unwrap(),
        &("已保存".to_string(), ToastKind::Success)
    );
    let hit = rt.toast_action_rect().expect("toast with action exposes its hit rect");
    rt.click(hit.x + hit.w * 0.5, hit.y + hit.h * 0.5);
    assert_eq!(undo.peek(), 1, "clicking the toast action runs its callback");
    assert_eq!(rt.toast_count(), 1, "and closes that toast");

    // on_submit_cx: Enter in the focused field runs the callback + toast.
    let field = rt.rect_of_key("field").unwrap();
    rt.click(field.x + 12.0, field.y + 12.0);
    assert_eq!(rt.focused(), rt.id_of_key("field"));
    rt.key_down(0x0D, false, false);
    assert_eq!(submitted.peek(), 1);
    assert_eq!(
        rt.toast_messages().last().unwrap(),
        &("submitted".to_string(), ToastKind::Info)
    );

    // Cx::toast_with (no lifetime override → default TOAST_DURATION), kind Warning.
    rt.key_down(0x57, false, false);
    assert_eq!(
        rt.toast_messages().last().unwrap(),
        &("warn".to_string(), ToastKind::Warning)
    );
    let _ = TOAST_DURATION;
}

struct HoverPressApp;

thread_local! {
    static HP: RefCell<Option<State<i32>>> = const { RefCell::new(None) };
}

impl App for HoverPressApp {
    fn new(cx: &mut AppCx) -> Self {
        HP.with(|h| *h.borrow_mut() = Some(cx.use_state(|| 0)));
        Self
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        let n = HP.with(|h| h.borrow().clone().unwrap());
        vstack(vec![rectangle()
            .key("zone")
            .frame(80.0, 40.0)
            .on_hover_cx(move |cx: &mut ActionCx, hovered: bool| {
                if hovered {
                    n.update(|v| *v += 1);
                    cx.toast("hovered");
                }
            })])
        .padding(20.0)
    }
}

#[test]
fn action_cx_hover_variant_fires_and_drains_immediately() {
    let mut rt = Runtime::new::<HoverPressApp>((300.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let n = HP.with(|h| h.borrow().clone().unwrap());
    rt.pointer_move(40.0, 30.0);
    assert_eq!(n.peek(), 1, "on_hover_cx receives true on enter");
    assert_eq!(rt.toast_count(), 1, "commands from on_hover_cx are applied immediately");
    rt.pointer_move(280.0, 180.0);
    assert_eq!(n.peek(), 1, "leaving only fires false (no toast)");
    assert_eq!(rt.toast_count(), 1);
}

// ============================================================ ② toast kinds / duration / geometry

#[test]
fn toast_kind_icons_colours_and_pure_geometry() {
    assert_eq!(toast_kind_icon(ToastKind::Info), Icon::Info);
    assert_eq!(toast_kind_icon(ToastKind::Success), Icon::Check);
    assert_eq!(toast_kind_icon(ToastKind::Warning), Icon::Warning);

    let accent = ColorF::rgba(0.2, 0.4, 0.9, 1.0);
    assert_eq!(toast_kind_color(ToastKind::Info, false, accent), accent);
    assert_eq!(toast_kind_color(ToastKind::Info, true, accent), accent);
    let s_light = toast_kind_color(ToastKind::Success, false, accent);
    let s_dark = toast_kind_color(ToastKind::Success, true, accent);
    let w_light = toast_kind_color(ToastKind::Warning, false, accent);
    let w_dark = toast_kind_color(ToastKind::Warning, true, accent);
    assert_ne!(s_light, s_dark, "success colour follows the light/dark theme");
    assert_ne!(w_light, w_dark, "warning colour follows the light/dark theme");
    assert_ne!(s_light, w_light);
    assert_ne!(s_light, accent);

    // No action: width = lead 36 + text + trail 14.
    assert!(approx(toast_content_width(100.0, None), 150.0));
    // Action: + gap 12 + action width (>= 56 min, or label + 24).
    assert!(approx(toast_action_width(20.0), 56.0));
    assert!(approx(toast_action_width(50.0), 74.0));
    let content = toast_content_width(100.0, Some(60.0));
    assert!(approx(content, 150.0 + 12.0 + 60.0));

    // Bottom-centre, stacked upward.
    let base = toast_base_rect((400.0, 300.0), 0, 150.0);
    assert!(approx(base.x, 125.0) && approx(base.y, 300.0 - 26.0 - 38.0));
    assert!(approx(base.w, 150.0) && approx(base.h, 38.0));
    let stacked = toast_base_rect((400.0, 300.0), 1, 150.0);
    assert!(approx(stacked.y, base.y - 38.0 - 8.0));
    // Clamped to the viewport width minus 12dp per side.
    let clamped = toast_base_rect((200.0, 300.0), 0, 500.0);
    assert!(approx(clamped.w, 176.0) && approx(clamped.x, 12.0));

    let with_action = toast_base_rect((400.0, 300.0), 0, content);
    let msg = toast_message_rect(with_action, Some(60.0));
    assert!(approx(msg.x, with_action.x + 36.0));
    assert!(approx(msg.w, 100.0), "message keeps its full measured width");
    let act = toast_action_rect(with_action, 60.0);
    assert!(approx(act.w, 60.0) && approx(act.h, 26.0));
    assert!(approx(act.right(), with_action.right() - 14.0));
    assert!(approx(act.center_y(), with_action.center_y()));
    assert!(msg.right() <= act.x, "message rect never overlaps the action button");
    let hit = toast_action_hit_rect(with_action, 60.0);
    assert!(approx(hit.x, act.x - 4.0) && approx(hit.w, 68.0) && approx(hit.h, 34.0));
    // No action: message spans to the trailing inset.
    let plain = toast_base_rect((400.0, 300.0), 0, 150.0);
    assert!(approx(toast_message_rect(plain, None).w, 100.0));
}

#[test]
fn toast_options_duration_is_clamped_and_custom_duration_expires() {
    let d = ToastOptions::default();
    assert_eq!(d.kind, ToastKind::Info);
    assert!(approx(d.duration, TOAST_DURATION));
    assert!(d.action.is_none());
    assert!(approx(ToastOptions::new().duration(0.01).duration, TOAST_MIN_DURATION));
    assert!(approx(ToastOptions::new().duration(9999.0).duration, TOAST_MAX_DURATION));
    let o = ToastOptions::new()
        .kind(ToastKind::Warning)
        .duration(1.5)
        .action("重试", || {});
    assert_eq!(o.kind, ToastKind::Warning);
    assert!(approx(o.duration, 1.5));
    assert_eq!(o.action.as_ref().map(|(l, _)| l.as_str()), Some("重试"));

    let mut rt = Runtime::new::<EmptyApp>((300.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    rt.toast_with(
        "quick",
        ToastOptions::new().kind(ToastKind::Success).duration(1.0),
    );
    rt.toast_with("warn", ToastOptions::new().kind(ToastKind::Warning));
    assert_eq!(
        rt.toast_messages(),
        vec![
            ("quick".to_string(), ToastKind::Success),
            ("warn".to_string(), ToastKind::Warning)
        ]
    );
    // 1.0s toast dies after ~1.0s; default 2.4s toast survives.
    rt.tick(0.6);
    assert_eq!(rt.toast_count(), 2);
    rt.tick(0.5);
    assert_eq!(rt.toast_count(), 1);
    assert_eq!(rt.toast_messages()[0].0, "warn");
    // settle keeps toasts visible (screenshot settle special case).
    rt.settle_animations();
    assert_eq!(rt.toast_count(), 1);
    // Default lifetime still auto-dismisses at TOAST_DURATION.
    rt.tick(TOAST_DURATION);
    assert_eq!(rt.toast_count(), 0);
    // A toast's fade clock can never leave it invisible right after `settle`.
    rt.toast_with("min", ToastOptions::new().duration(0.05));
    rt.settle_animations();
    let t_age = rt.toast_age(0).unwrap();
    assert!(t_age > TOAST_FADE && t_age < TOAST_MIN_DURATION);
    assert_eq!(rt.toast_count(), 1);
}

#[test]
fn toast_action_click_outside_does_not_fire_and_closes_only_on_button() {
    let fired = Rc::new(Cell::new(0));
    let f = fired.clone();
    let mut rt = Runtime::new::<EmptyApp>((320.0, 200.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    rt.toast_with(
        "已删除",
        ToastOptions::new()
            .kind(ToastKind::Warning)
            .action("撤销", move || f.set(f.get() + 1)),
    );
    rt.sync();
    let hit = rt.toast_action_rect().unwrap();
    // Press inside, release outside → no action, toast stays.
    rt.pointer_down(hit.x + hit.w * 0.5, hit.y + hit.h * 0.5);
    rt.pointer_up(10.0, 10.0);
    assert_eq!(fired.get(), 0);
    assert_eq!(rt.toast_count(), 1);
    // Clicking elsewhere on the pill / viewport does not trigger the action.
    rt.click(5.0, 5.0);
    assert_eq!(fired.get(), 0);
    assert_eq!(rt.toast_count(), 1);
    // Full click on the action rect fires it once and dismisses the toast.
    rt.click(hit.x + hit.w * 0.5, hit.y + hit.h * 0.5);
    assert_eq!(fired.get(), 1);
    assert_eq!(rt.toast_count(), 0);
    assert!(rt.toast_action_rect().is_none());
}

struct EmptyApp;
impl App for EmptyApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![text("empty")]).padding(20.0)
    }
}

// ============================================================ ③ MenuItem

struct RichMenuApp {
    open: State<bool>,
    picked: State<i32>,
    dismissed: State<i32>,
    disabled_hits: State<i32>,
}

thread_local! {
    static RM: RefCell<Option<(State<bool>, State<i32>, State<i32>, State<i32>)>> =
        const { RefCell::new(None) };
}

impl App for RichMenuApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            open: cx.use_state(|| false),
            picked: cx.use_state(|| 0),
            dismissed: cx.use_state(|| 0),
            disabled_hits: cx.use_state(|| 0),
        };
        RM.with(|m| {
            *m.borrow_mut() = Some((
                app.open.clone(),
                app.picked.clone(),
                app.dismissed.clone(),
                app.disabled_hits.clone(),
            ))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let open = self.open.get();
        let toggle = self.open.clone();
        let close = self.open.clone();
        let dismissed = self.dismissed.clone();
        let p1 = self.picked.clone();
        let p3 = self.picked.clone();
        let p4 = self.picked.clone();
        let bad = self.disabled_hits.clone();
        let items = vec![
            MenuItem::new("New")
                .icon(Icon::Plus)
                .shortcut("Ctrl+N")
                .selected(true)
                .on_select_cx(move |cx: &mut ActionCx| {
                    p1.set(1);
                    cx.toast("new");
                    cx.set_dark(true);
                }),
            MenuItem::separator(),
            MenuItem::new("Delete")
                .icon(Icon::Trash)
                .shortcut("Del")
                .disabled(true)
                .on_select(move || bad.update(|v| *v += 1)),
            MenuItem::new("Settings")
                .icon(Icon::Gear)
                .hint("Ctrl+,")
                .on_select(move || p3.set(3)),
            MenuItem::new("About").on_select(move || p4.set(4)),
        ];
        let trigger = button("menu")
            .key("trigger")
            .on_click(move || {
                let next = !toggle.peek();
                toggle.set(next);
            })
            .menu(open, &items, move || {
                dismissed.update(|v| *v += 1);
                close.set(false);
            });
        vstack(vec![trigger]).padding(20.0).frame(420.0, 320.0)
    }
}

fn rich_menu() -> (
    State<bool>,
    State<i32>,
    State<i32>,
    State<i32>,
    Runtime,
) {
    let mut rt = Runtime::new::<RichMenuApp>((440.0, 340.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (open, picked, dismissed, bad) = RM.with(|m| m.borrow().clone().unwrap());
    (open, picked, dismissed, bad, rt)
}

#[test]
fn rich_menu_geometry_adaptive_width_separator_and_disabled() {
    let (open, picked, dismissed, bad, mut rt) = rich_menu();
    let trig = rt.rect_of_key("trigger").unwrap();
    rt.click(trig.x + 12.0, trig.y + 12.0);
    assert!(open.peek());
    rt.sync();

    // Panel: label_x 50 (inset 10 + check 16 + icon 24) + widest label "Settings" 52
    // + gap 14 + widest shortcut "Ctrl+N"/"Ctrl+," 34.5 + inset 10 = 160.5.
    let panel = rt.menu_panel_rect().expect("menu open");
    assert!(approx(panel.x, 20.0));
    assert!(approx(panel.y, 20.0 + 32.0 + 4.0), "anchored below the trigger");
    assert!(approx(panel.w, 160.5), "width adapts to icon + shortcut columns: {}", panel.w);
    // 4 item rows (32) + 1 separator (9) + 4 gaps (2) + 2*6 padding = 157.
    assert!(approx(panel.h, 157.0), "panel height {}", panel.h);
    let rows = rt.menu_row_rects();
    assert_eq!(rows.len(), 5);
    assert!(approx(rows[0].h, 32.0) && approx(rows[0].w, panel.w - 12.0));
    assert!(approx(rows[1].h, 9.0), "separator row is a thin hairline row");
    assert!(approx(rows[2].h, 32.0));
    assert!(approx(rows[3].y, rows[2].y + 34.0));
    assert!(approx(rows[4].y, rows[3].y + 34.0));
    assert!(approx(rows[4].bottom(), panel.bottom() - 6.0));

    // Clicking the disabled row does nothing: no callback, menu stays open.
    rt.click(rows[2].x + 30.0, rows[2].y + 16.0);
    assert_eq!(bad.peek(), 0, "disabled row never fires on_select");
    assert_eq!(picked.peek(), 0);
    assert_eq!(dismissed.peek(), 0, "disabled click is not an outside dismiss");
    assert!(rt.menu_panel_rect().is_some(), "menu stays open");
    assert_eq!(rt.toast_count(), 0);

    // Clicking the separator also does nothing.
    rt.click(rows[1].x + 30.0, rows[1].y + 4.0);
    assert_eq!(dismissed.peek(), 0);
    assert!(rt.menu_panel_rect().is_some());
    assert_eq!(bad.peek(), 0);

    // Clicking an enabled row with plain on_select still works.
    rt.click(rows[3].x + 30.0, rows[3].y + 16.0);
    assert_eq!(picked.peek(), 3);
    assert_eq!(dismissed.peek(), 1);
    rt.sync();
    assert!(rt.menu_panel_rect().is_none());
}

#[test]
fn rich_menu_keyboard_skips_disabled_and_separator_and_select_cx_runs() {
    let (open, picked, dismissed, bad, mut rt) = rich_menu();
    let trig = rt.rect_of_key("trigger").unwrap();
    let trig_c = (trig.x + 12.0, trig.y + 12.0);

    // Open; Down from "no cursor" lands on row 0, Down again skips separator (1) and
    // disabled row (2) → row 3 (Settings); Enter activates it.
    rt.click(trig_c.0, trig_c.1);
    rt.key_down(0x28, false, false); // Down → 0
    rt.key_down(0x28, false, false); // Down → 3
    rt.key_down(0x0D, false, false); // Enter
    assert_eq!(picked.peek(), 3, "keyboard skips separator + disabled rows");
    assert_eq!(dismissed.peek(), 1);
    assert!(!open.peek());
    rt.sync();

    // Re-open; Up from "no cursor" lands on the last selectable row (4 About).
    rt.click(trig_c.0, trig_c.1);
    rt.key_down(0x26, false, false); // Up → 4
    rt.key_down(0x0D, false, false); // Enter
    assert_eq!(picked.peek(), 4);
    assert_eq!(dismissed.peek(), 2);
    rt.sync();

    // Re-open; cursor goes 0 → 3 → 4 → (wrap) 0; Enter on row 0 runs on_select_cx:
    // toast + set_dark applied immediately, menu dismissed.
    rt.click(trig_c.0, trig_c.1);
    rt.key_down(0x28, false, false); // 0
    rt.key_down(0x28, false, false); // 3
    rt.key_down(0x28, false, false); // 4
    rt.key_down(0x28, false, false); // wrap → 0
    rt.key_down(0x0D, false, false);
    assert_eq!(picked.peek(), 1, "row 0 on_select_cx ran");
    assert_eq!(dismissed.peek(), 3);
    assert_eq!(rt.toast_count(), 1);
    assert_eq!(rt.toast_messages()[0].0, "new");
    assert!(rt.dark(), "ActionCx::set_dark from a menu item took effect");
    assert_eq!(bad.peek(), 0);

    // Re-open; clicking row 0 directly also runs on_select_cx and dismisses.
    rt.click(trig_c.0, trig_c.1);
    rt.sync();
    let rows = rt.menu_row_rects();
    assert_eq!(rows.len(), 5);
    rt.click(rows[0].x + 30.0, rows[0].y + 16.0);
    assert_eq!(rt.toast_count(), 2);
    assert_eq!(dismissed.peek(), 4);
    rt.sync();
    assert!(rt.menu_panel_rect().is_none());
}

// ============================================================ ④ text_editor selection

struct SelEditorApp {
    value: State<String>,
}

thread_local! {
    static SEL: RefCell<Option<State<String>>> = const { RefCell::new(None) };
}

const SEL_TEXT: &str = "hello world\n第二行abc 结束";

impl App for SelEditorApp {
    fn new(cx: &mut AppCx) -> Self {
        let value = cx.use_state(|| SEL_TEXT.to_string());
        SEL.with(|s| *s.borrow_mut() = Some(value.clone()));
        Self { value }
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![text_editor(self.value.clone()).key("editor")])
            .padding(20.0)
            .frame(300.0, 200.0)
    }
}

#[test]
fn text_editor_selection_shift_ctrl_a_and_double_click_word() {
    let mut rt = Runtime::new::<SelEditorApp>((340.0, 240.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let value = SEL.with(|s| s.borrow().clone().unwrap());
    let id = rt.id_of_key("editor").unwrap();
    let r = rt.rect_of_key("editor").unwrap();
    let inner_x = r.x + 10.0;
    let inner_y = r.y + 8.0;
    let total = SEL_TEXT.chars().count();
    assert_eq!(total, 21);

    // Click focuses the editor; no selection yet.
    rt.click(inner_x + 20.0, inner_y + 6.0);
    assert_eq!(rt.focused(), Some(id));
    assert_eq!(rt.text_state(id).unwrap().selection_range(), None);

    // Shift+Right extends a selection character by character (from the caret line start).
    rt.key_down(0x24, false, false); // Home → start of the caret line
    rt.key_down(0x27, false, true); // Shift+Right
    let (a, b) = rt.text_state(id).unwrap().selection_range().unwrap();
    assert_eq!(b, a + 1, "Shift+Right selects one char");
    rt.key_down(0x27, false, true);
    rt.key_down(0x27, false, true);
    let (a2, b2) = rt.text_state(id).unwrap().selection_range().unwrap();
    assert_eq!(b2, a2 + 3, "Shift+Right keeps extending");
    assert_eq!(rt.text_state(id).unwrap().selected_text().chars().count(), 3);

    // Ctrl+A selects the whole document.
    rt.key_down(0x41, true, false);
    assert_eq!(rt.text_state(id).unwrap().selection_range(), Some((0, total)));

    // Resetting the bound value replaces the edit state (clears the selection); the
    // selection path is independent from any State queue.
    rt.key_down(0x1B, false, false); // Esc blurs
    value.set("reset".to_string());
    rt.sync();
    value.set(SEL_TEXT.to_string());
    rt.sync();
    assert_eq!(rt.text_state(id).unwrap().selection_range(), None);
    assert_eq!(value.peek(), SEL_TEXT);

    // Double-click "world" on line 1: char 6..11.
    let world_x = inner_x + 7.0 * 6.5 - 2.0;
    rt.double_click(world_x, inner_y + 6.0);
    assert_eq!(rt.focused(), Some(id), "double click focuses the editor");
    assert_eq!(rt.text_state(id).unwrap().selection_range(), Some((6, 11)));
    assert_eq!(rt.text_state(id).unwrap().selected_text(), "world");

    // Double-click CJK char "结" on the second paragraph (line top = 17.55): with the sharpened
    // word segmentation every CJK ideograph is its own word.
    let line2_y = inner_y + 17.55 + 6.0;
    let end_x = inner_x + (19.0 - 12.0) * 6.5 + 2.0;
    rt.double_click(end_x, line2_y);
    assert_eq!(rt.text_state(id).unwrap().selection_range(), Some((19, 20)));
    assert_eq!(rt.text_state(id).unwrap().selected_text(), "结");

    // Double-click on "abc" right after the CJK run selects only the Latin run "abc"
    // (chars 15..18): CJK and Latin/digit runs never merge into one word.
    let abc_x = inner_x + 4.0 * 6.5;
    rt.double_click(abc_x, line2_y);
    assert_eq!(rt.text_state(id).unwrap().selection_range(), Some((15, 18)));

    // Double-click on whitespace selects only that space.
    let space_x = inner_x + (18.0 - 12.0) * 6.5 + 1.0;
    rt.double_click(space_x, line2_y);
    assert_eq!(rt.text_state(id).unwrap().selection_range(), Some((18, 19)));
}
