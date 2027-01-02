//! Headless tests for the §7.2 finalizer batch: search-field horizontal scrolling,
//! triple click (select logical line / select all), stacked overlay focus stack,
//! action sheet primitive, and layout-following exit ghosts.

use std::cell::RefCell;
use std::rc::Rc;

use glass_ui::SearchFieldFrame;
use glass_view::prelude::*;
use glass_view::runtime::Runtime;

mod common;
use common::{approx_tol as approx, fake};

// ============================================================ 2. search_field h-scroll

struct SearchApp {
    q: State<String>,
}

thread_local! {
    static SEARCH: RefCell<Option<State<String>>> = const { RefCell::new(None) };
}

const LONG_QUERY: &str = "abcdefghijklmnopqrstuvwxyz0123456789"; // 36 chars

impl App for SearchApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            q: cx.use_state(|| LONG_QUERY.to_string()),
        };
        SEARCH.with(|s| *s.borrow_mut() = Some(app.q.clone()));
        app
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            search_field(self.q.clone()).key("q").width(190.0),
            text("tail").key("tail").height(20.0),
        ])
        .padding(20.0)
        .spacing(8.0)
    }
}

#[test]
fn search_field_long_text_scrolls_to_keep_caret_and_hit_tests_follow_offset() {
    let mut rt = Runtime::new::<SearchApp>((320.0, 160.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let q = SEARCH.with(|s| s.borrow().clone().unwrap());
    let r = rt.rect_of_key("q").unwrap();
    let id = rt.id_of_key("q").unwrap();
    // Search field text box with the clear button active: x+34, w-68.
    let tr = SearchFieldFrame::text_rect(r, true, false);
    assert!(approx(tr.w, 122.0));

    // Click inside the text area: focus + caret land where clicked; text still fits → no scroll.
    rt.click(tr.x + tr.w - 4.0, r.y + r.h * 0.5);
    assert_eq!(rt.focused(), Some(id));
    {
        let t = rt.text_state(id).unwrap();
        assert!(t.cursor >= 15 && t.cursor <= 17, "caret near click: {}", t.cursor);
        assert_eq!(t.h_scroll, 0.0, "short caret position needs no scroll");
    }

    // End: caret to the end of the 36-char text (270dp wide at 7.5dp/char in a 122dp box) → scrolls 148dp.
    rt.key_down(0x23, false, false);
    {
        let t = rt.text_state(id).unwrap();
        assert_eq!(t.cursor, 36);
        assert!(approx(t.h_scroll, 270.0 - 122.0), "h_scroll = {}", t.h_scroll);
    }

    // Clicking at the left edge of the visible box now maps through the same offset:
    // visible x = 3dp → logical x = 3 + 148 = 151dp → char 20 (not 0).
    rt.click(tr.x + 3.0, r.y + r.h * 0.5);
    {
        let t = rt.text_state(id).unwrap();
        assert_eq!(t.cursor, 20, "hit testing applies the scroll offset");
        assert_eq!(t.selection_range(), None);
        assert!(approx(t.h_scroll, 148.0), "offset kept while caret stays visible");
    }

    // Typing inserts at the clicked (scrolled) position, consistent with the hit test.
    rt.char('Z');
    assert_eq!(q.peek().chars().nth(20), Some('Z'));
    assert_eq!(q.peek().chars().count(), 37);

    // End again after the edit: offset grows to keep the new end caret visible.
    rt.key_down(0x23, false, false);
    {
        let t = rt.text_state(id).unwrap();
        assert_eq!(t.cursor, 37);
        assert!(approx(t.h_scroll, 277.5 - 122.0), "h_scroll = {}", t.h_scroll);
    }
}

// ============================================================ 3. triple click

struct TripleApp {
    single: State<String>,
    editor: State<String>,
}

thread_local! {
    static TRIPLE: RefCell<Option<(State<String>, State<String>)>> = const { RefCell::new(None) };
}

const EDITOR_TEXT: &str = "first line\nsecond line abc\nthird line";

impl App for TripleApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            single: cx.use_state(|| "hello world".to_string()),
            editor: cx.use_state(|| EDITOR_TEXT.to_string()),
        };
        TRIPLE.with(|t| *t.borrow_mut() = Some((app.single.clone(), app.editor.clone())));
        app
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            text_field(self.single.clone()).key("single").width(300.0),
            text_editor(self.editor.clone())
                .key("editor")
                .width(300.0)
                .height(150.0),
        ])
        .padding(20.0)
        .spacing(8.0)
    }
}

#[test]
fn triple_click_selects_logical_line_in_editor_and_all_in_single_line() {
    let mut rt = Runtime::new::<TripleApp>((420.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (single, editor) = TRIPLE.with(|t| t.borrow().clone().unwrap());

    // --- single-line field: 3 rapid clicks at the same spot select the whole value.
    let sr = rt.rect_of_key("single").unwrap();
    let sid = rt.id_of_key("single").unwrap();
    let sx = sr.x + 12.0 + 2.0 * 6.0 + 1.0; // gap 2 ("he|llo world")
    let sy = sr.y + 16.0;
    rt.click(sx, sy);
    assert_eq!(rt.text_state(sid).unwrap().selection_range(), None);
    rt.click(sx, sy); // 2nd click → word "hello"
    assert_eq!(rt.text_state(sid).unwrap().selection_range(), Some((0, 5)));
    rt.click(sx, sy); // 3rd click → select all
    {
        let t = rt.text_state(sid).unwrap();
        assert_eq!(t.selection_range(), Some((0, 11)));
        assert_eq!(t.cursor, 11);
    }
    rt.char('X');
    assert_eq!(single.peek(), "X", "typing replaces the triple-click selection");

    // A 4th click starts a new run (single click → collapses selection to the caret).
    rt.click(sx, sy);
    rt.click(sx, sy); // double → word
    assert_eq!(rt.text_state(sid).unwrap().selection_range(), Some((0, 1)));
    rt.click(sx, sy); // triple → all
    assert_eq!(rt.text_state(sid).unwrap().selection_range(), Some((0, 1)));

    // --- multi-line editor: 3 clicks on the 2nd logical line select that line only.
    let er = rt.rect_of_key("editor").unwrap();
    let eid = rt.id_of_key("editor").unwrap();
    let ix = er.x + 10.0; // EDITOR_PAD_X
    let iy = er.y + 8.0; // EDITOR_PAD_Y
    let line2 = iy + 13.0 * 1.35 + 5.0;
    let ex = ix + 3.0 * 6.5 + 1.0;
    rt.click(ex, line2);
    rt.click(ex, line2); // double → word "second"
    assert_eq!(rt.text_state(eid).unwrap().selection_range(), Some((11, 17)));
    rt.click(ex, line2); // triple → whole 2nd line (11..26), newline excluded
    {
        let t = rt.text_state(eid).unwrap();
        assert_eq!(t.selection_range(), Some((11, 26)));
        assert_eq!(t.cursor, 26);
    }
    rt.char('Y');
    assert_eq!(editor.peek(), "first line\nY\nthird line");
}

// ============================================================ 4. overlay focus stack

struct StackOverlayApp {
    sheet: State<bool>,
    alert: State<bool>,
}

thread_local! {
    static STACK: RefCell<Option<(State<bool>, State<bool>)>> = const { RefCell::new(None) };
}

impl App for StackOverlayApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            sheet: cx.use_state(|| false),
            alert: cx.use_state(|| false),
        };
        STACK.with(|s| *s.borrow_mut() = Some((app.sheet.clone(), app.alert.clone())));
        app
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        let sheet_open = self.sheet.get();
        let alert_open = self.alert.get();
        let opener = self.sheet.clone();
        let sheet_dismiss = self.sheet.clone();
        let open_alert = self.alert.clone();
        let alert_dismiss = self.alert.clone();
        vstack(vec![
            button("Open Sheet").key("opener").on_click(move || opener.set(true)),
            text("background").key("bg").height(20.0),
        ])
        .padding(20.0)
        .spacing(8.0)
        .sheet(
            sheet_open,
            move || sheet_dismiss.set(false),
            move || {
                let open_alert = open_alert.clone();
                vstack(vec![
                    button("Sheet Action").key("sheet-a"),
                    button("Open Alert").key("open-alert")
                        .on_click(move || open_alert.set(true)),
                ])
                .padding(16.0)
                .spacing(8.0)
            },
        )
        .alert(
            alert_open,
            AlertOptions::new("确认操作").button(AlertButton::new("好", || {})),
            move || alert_dismiss.set(false),
        )
    }
}

#[test]
fn stacked_overlays_restore_focus_to_each_layer_then_the_opener() {
    let mut rt = Runtime::new::<StackOverlayApp>((480.0, 360.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (sheet, alert) = STACK.with(|s| s.borrow().clone().unwrap());
    let opener_id = rt.id_of_key("opener").unwrap();

    // Open the sheet through a real click on the opener button.
    let ob = rt.rect_of_key("opener").unwrap();
    rt.click(ob.x + ob.w * 0.5, ob.y + ob.h * 0.5);
    rt.sync();
    rt.settle_animations();
    assert!(sheet.peek());
    // A sheet moves focus into its first focusable node, not the opener.
    let sheet_a = rt.id_of_key("sheet-a").unwrap();
    let open_alert_id = rt.id_of_key("open-alert").unwrap();
    assert_eq!(rt.focused(), Some(sheet_a), "first focusable in the sheet takes focus");

    // Open the alert from inside the sheet: focus moves into the alert.
    let ab = rt.rect_of_key("open-alert").unwrap();
    rt.click(ab.x + ab.w * 0.5, ab.y + ab.h * 0.5);
    rt.sync();
    rt.settle_animations();
    assert!(alert.peek(), "alert opened from the sheet");
    assert_eq!(rt.focused(), None, "alert takes focus");
    assert_eq!(rt.alert_focus_index(), Some(0));
    assert!(rt.tab_order().is_empty(), "Tab trapped in the alert");

    // Close the alert: focus returns to the element inside the sheet that opened it.
    rt.key_down(0x1B, false, false); // Esc → Cancel/on_dismiss
    rt.sync();
    rt.settle_animations();
    assert!(!alert.peek());
    assert!(sheet.peek(), "sheet still open below");
    assert_eq!(
        rt.focused(),
        Some(open_alert_id),
        "focus restored to the sheet element that opened the alert"
    );
    let order = rt.tab_order();
    assert!(order.contains(&open_alert_id) && order.contains(&sheet_a));
    assert!(!order.contains(&opener_id), "background still outside Tab order");

    // Close the sheet: focus returns to the original opener in the main tree.
    rt.key_down(0x1B, false, false);
    rt.sync();
    rt.settle_animations();
    assert!(!sheet.peek());
    assert_eq!(rt.focused(), Some(opener_id), "focus restored to the opener");
    assert!(rt.tab_order().contains(&opener_id));
}

// ============================================================ 5. action sheet

struct ActionSheetApp {
    open: State<bool>,
    log: Rc<RefCell<Vec<String>>>,
}

type SheetAppStates = (State<bool>, Rc<RefCell<Vec<String>>>);
thread_local! {
    static SHEET_APP: RefCell<Option<SheetAppStates>> =
        const { RefCell::new(None) };
}

impl App for ActionSheetApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            open: cx.use_state(|| false),
            log: Rc::new(RefCell::new(Vec::new())),
        };
        SHEET_APP.with(|a| *a.borrow_mut() = Some((app.open.clone(), app.log.clone())));
        app
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        let open = self.open.get();
        let opener = self.open.clone();
        let dismiss_open = self.open.clone();
        let dismiss_log = self.log.clone();
        let mk = |name: &'static str, log: Rc<RefCell<Vec<String>>>| {
            move || log.borrow_mut().push(name.to_string())
        };
        let options = AlertOptions::new("删除该项目？")
            .message("删除后无法恢复。")
            .buttons(vec![
                AlertButton::new("归档", mk("archive", self.log.clone())),
                AlertButton::destructive("删除", mk("delete", self.log.clone())),
                AlertButton::cancel("取消", mk("cancel", self.log.clone())),
            ]);
        vstack(vec![
            button("opener")
                .key("opener")
                .on_click(move || opener.set(true)),
            text("background").key("bg").height(20.0),
        ])
        .padding(20.0)
        .spacing(8.0)
        .action_sheet(open, options, move || {
            dismiss_log.borrow_mut().push("dismiss".to_string());
            dismiss_open.set(false);
        })
    }
}

fn sheet_log(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    log.borrow().clone()
}

#[test]
fn action_sheet_bottom_stacked_buttons_focus_trap_enter_esc_and_click() {
    let mut rt = Runtime::new::<ActionSheetApp>((480.0, 420.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (open, log) = SHEET_APP.with(|a| a.borrow().clone().unwrap());
    let opener_id = rt.id_of_key("opener").unwrap();

    // Open through the opener button.
    let ob = rt.rect_of_key("opener").unwrap();
    rt.click(ob.x + ob.w * 0.5, ob.y + ob.h * 0.5);
    rt.sync();
    rt.settle_animations();
    assert!(open.peek());
    assert_eq!(rt.focused(), None, "action sheet takes focus");
    assert_eq!(rt.alert_focus_index(), Some(0), "first non-Cancel button focused");
    assert!(rt.tab_order().is_empty());

    // Geometry: bottom-centered panel, vertical full-width button stack, Cancel separated.
    let (panel, layout) = rt.action_sheet_geometry().expect("action sheet geometry");
    assert!(approx(panel.w, 360.0), "panel w = {}", panel.w);
    assert!(approx(panel.x, (480.0 - 360.0) * 0.5), "horizontally centered");
    assert!(approx(panel.bottom(), 420.0 - 20.0), "20dp above the bottom");
    assert_eq!(layout.len(), 3);
    let mut by_y = layout.clone();
    by_y.sort_by(|a, b| a.1.y.partial_cmp(&b.1.y).unwrap());
    let order: Vec<usize> = by_y.iter().map(|(i, _)| *i).collect();
    assert_eq!(order, vec![0, 1, 2], "regular buttons top, Cancel group at the bottom");
    for (i, r) in &layout {
        assert!(approx(r.x, panel.x + 18.0), "button {i} inset");
        assert!(approx(r.w, 360.0 - 36.0), "button {i} full width");
        assert!(approx(r.h, 40.0), "button {i} height");
    }
    let r0 = layout[0].1;
    let r1 = layout[1].1;
    let r2 = layout[2].1;
    assert!(approx(r1.y, r0.bottom() + 8.0), "regular gap 8dp");
    assert!(approx(r2.y, r1.bottom() + 14.0), "Cancel group gap 14dp");
    assert!(r2.bottom() < panel.bottom());

    // Tab cycles inside the sheet buttons only.
    rt.key_down(0x09, false, false);
    assert_eq!(rt.alert_focus_index(), Some(1));
    rt.key_down(0x09, false, false);
    assert_eq!(rt.alert_focus_index(), Some(2));
    rt.key_down(0x09, false, false);
    assert_eq!(rt.alert_focus_index(), Some(0), "Tab wraps");
    rt.key_down(0x09, false, true);
    assert_eq!(rt.alert_focus_index(), Some(2), "Shift+Tab wraps backwards");
    assert_eq!(rt.focused(), None);

    // Scrim click outside the action sheet dismisses it without clicking through to background.
    rt.click(4.0, 4.0);
    assert!(!open.peek(), "scrim click dismisses action sheet");
    assert_eq!(sheet_log(&log), vec!["dismiss"]);
    rt.sync();
    assert!(rt.action_sheet_geometry().is_none());
    assert_eq!(rt.focused(), Some(opener_id), "focus restored to opener");

    // Reopen; Enter activates the focused (default) button → action + dismiss + restore focus.
    open.set(true);
    rt.sync();
    rt.settle_animations();
    assert_eq!(rt.alert_focus_index(), Some(0));
    rt.key_down(0x0D, false, false);
    assert_eq!(sheet_log(&log), vec!["dismiss", "archive", "dismiss"]);
    assert!(!open.peek());
    rt.sync();
    assert!(rt.action_sheet_geometry().is_none());
    assert_eq!(rt.focused(), Some(opener_id), "focus restored to opener");
    assert_eq!(rt.alert_focus_index(), None);

    // Reopen; clicking a stacked button (Destructive at index 1) runs it and dismisses.
    open.set(true);
    rt.sync();
    rt.settle_animations();
    let (_, layout) = rt.action_sheet_geometry().unwrap();
    let del = layout.iter().find(|(i, _)| *i == 1).unwrap().1;
    rt.click(del.x + del.w * 0.5, del.y + del.h * 0.5);
    assert_eq!(sheet_log(&log), vec!["dismiss", "archive", "dismiss", "delete", "dismiss"]);
    rt.sync();
    assert!(!open.peek());
    assert_eq!(rt.focused(), Some(opener_id));

    // Reopen; Esc triggers the Cancel button + on_dismiss.
    open.set(true);
    rt.sync();
    rt.key_down(0x1B, false, false);
    assert_eq!(
        sheet_log(&log),
        vec!["dismiss", "archive", "dismiss", "delete", "dismiss", "cancel", "dismiss"]
    );
    rt.sync();
    assert!(!open.peek());
    assert_eq!(rt.focused(), Some(opener_id));
}

// ============================================================ 6. ghost follows reflow

struct GhostApp {
    items: State<Vec<String>>,
    banner: State<bool>,
}

type GhostAppStates = (State<Vec<String>>, State<bool>);
thread_local! {
    static GHOST: RefCell<Option<GhostAppStates>> = const { RefCell::new(None) };
}

impl App for GhostApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            items: cx.use_state(|| vec!["a".to_string(), "b".to_string(), "c".to_string()]),
            banner: cx.use_state(|| true),
        };
        GHOST.with(|g| *g.borrow_mut() = Some((app.items.clone(), app.banner.clone())));
        app
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        let mut kids = Vec::new();
        if self.banner.get() {
            kids.push(text("Banner").key("banner").height(20.0));
        }
        kids.push(for_each(
            &self.items.get(),
            |s| s.clone(),
            |s| {
                text(format!("Row {s}"))
                    .height(30.0)
                    .transition(SpringSpec::smooth(0.3))
            },
        ));
        vstack(kids).padding(10.0).spacing(8.0)
    }
}

#[test]
fn exit_ghost_follows_layout_reflow_while_siblings_move_up() {
    let mut rt = Runtime::new::<GhostApp>((360.0, 260.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (items, banner) = GHOST.with(|g| g.borrow().clone().unwrap());
    let a0 = rt.rect_of_key("a").unwrap();
    let b0 = rt.rect_of_key("b").unwrap();
    let c0 = rt.rect_of_key("c").unwrap();
    // Rows stacked below the banner: banner 10..30, a 38..68, b 76..106, c 114..144.
    assert!(approx(a0.y, 38.0) && approx(b0.y, 76.0) && approx(c0.y, 114.0));

    // Delete the middle row: `c` moves up into the freed slot; `b` becomes an exiting ghost
    // sitting in its layout slot (its old rect) and not hit-testable.
    items.set(vec!["a".to_string(), "c".to_string()]);
    rt.sync();
    assert_eq!(rt.ghost_count(), 1);
    let c1 = rt.rect_of_key("c").unwrap();
    assert!(approx(c1.y, b0.y), "sibling c moved up to b's old slot: {}", c1.y);
    let g0 = rt.ghost_rects()[0];
    assert!(approx(g0.y, b0.y), "ghost sits in the freed slot: {}", g0.y);
    assert!(approx(g0.h, b0.h));
    // Ghost never participates in hit-testing or queries: its key left the live key map /
    // keyed rects, and a hit at the ghost slot resolves to no node (text rows are passive).
    assert!(rt.id_of_key("b").is_none(), "removed row leaves the live key map");
    assert!(rt.rect_of_key("b").is_none());
    assert!(rt.key_rects().iter().all(|(k, _)| k != "b"));
    assert!(rt.hit_test(g0.x + 5.0, g0.y + 5.0).is_none(), "ghost is never hit");

    // Reflow above the list (banner removed): the list moves up 28dp and the ghost's slot
    // is recomputed from the new layout — it moves with the rows instead of staying frozen.
    banner.set(false);
    rt.sync();
    assert_eq!(rt.ghost_count(), 1, "ghost still fading");
    let a2 = rt.rect_of_key("a").unwrap();
    let c2 = rt.rect_of_key("c").unwrap();
    assert!(approx(a2.y, 10.0), "list moved up: {}", a2.y);
    assert!(approx(c2.y, a2.y + 38.0), "c follows a");
    let g1 = rt.ghost_rects()[0];
    assert!(
        approx(g1.y, b0.y - 28.0),
        "ghost slot recomputed by the new layout: {} (was {})",
        g1.y,
        b0.y
    );
    assert!(approx(g1.y, a2.bottom() + 8.0), "ghost directly after a");
    assert!(rt.ghost_opacity().unwrap() > 0.0);

    // Stepping time fades the ghost out; once the exit spring converges it is released.
    let mut released = false;
    for _ in 0..400 {
        rt.tick(0.016);
        if rt.ghost_count() == 0 {
            released = true;
            break;
        }
    }
    assert!(released, "ghost released after its spring settled");
    assert!(rt.ghost_rects().is_empty());
}
