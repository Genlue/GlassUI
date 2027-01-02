//! Headless tests for the "§7 limits" batch (no GPU needed):
//! A text caret hit-testing / drag selection / double-click words in every text widget,
//! B scrollbar thumb dragging + horizontal scroll views, C `.alert` dialog + overlay focus
//! trap / restore, D node-level `.dark(bool)` material resolution, E `.transition` exit
//! ghosts + `.on_drag` / `.on_double_click` gestures, F queued toasts.

use std::cell::RefCell;
use std::rc::Rc;

use glass_view::prelude::*;
use glass_view::{Rect};
use glass_view::render::{
    h_scrollbar_thumb, h_scrollbar_thumb_hit, resolve_appearance, scrollbar_drag_horizontal,
    scrollbar_drag_vertical, scrollbar_thumb, scrollbar_thumb_hit,
};
use glass_view::runtime::{Runtime, RuntimeOptions};
use glass_view::{DragAxis, DragPhase};

mod common;
use common::{approx_tol as approx, fake};

// ============================================================================ A. text

const EDITOR_TEXT: &str = "hello world\n第二行abc 结束";

struct TextApp {
    single: State<String>,
    drag: State<String>,
    words: State<String>,
    cjk: State<String>,
    editor: State<String>,
}

type TextStates = (
    State<String>,
    State<String>,
    State<String>,
    State<String>,
    State<String>,
);

thread_local! {
    static TEXT: RefCell<Option<TextStates>> =
        const { RefCell::new(None) };
}

impl App for TextApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            single: cx.use_state(|| "上海周末".to_string()),
            drag: cx.use_state(|| "abcdefgh".to_string()),
            words: cx.use_state(|| "hello world".to_string()),
            cjk: cx.use_state(|| "中文abc".to_string()),
            editor: cx.use_state(|| EDITOR_TEXT.to_string()),
        };
        TEXT.with(|t| {
            *t.borrow_mut() = Some((
                app.single.clone(),
                app.drag.clone(),
                app.words.clone(),
                app.cjk.clone(),
                app.editor.clone(),
            ))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            text("label").key("label").height(20.0),
            text_field(self.single.clone()).key("single").width(300.0),
            text_field(self.drag.clone()).key("drag").width(300.0),
            text_field(self.words.clone()).key("words").width(300.0),
            text_field(self.cjk.clone()).key("cjk").width(300.0),
            text_editor(self.editor.clone())
                .key("editor")
                .width(300.0)
                .height(120.0),
        ])
        .padding(20.0)
        .spacing(8.0)
    }
}

fn text_rt() -> (Runtime, TextStates) {
    let mut rt = Runtime::new::<TextApp>((420.0, 460.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let s = TEXT.with(|t| t.borrow().clone().unwrap());
    (rt, s)
}

/// Char width of the fake 12dp single-line input font (0.5 * 12).
// Single-line input glyph advance in the fake measure: 0.5 * 15dp input font.
const SW: f32 = 7.5;
/// Char width of the fake 13dp editor font (0.5 * 13).
const EW: f32 = 6.5;
/// Editor line height: max(13, 13 * 1.35).
const LH: f32 = 17.55;

#[test]
fn single_line_click_places_caret_at_clicked_gap() {
    let (mut rt, (single, _drag, _words, _cjk, _editor)) = text_rt();
    let r = rt.rect_of_key("single").unwrap();
    let text_x = r.x + 12.0;
    let id = rt.id_of_key("single").unwrap();

    // Caret gaps of "上海周末": 0 → +0, 1 → +6, 2 → +12, 3 → +18, 4 → +24.
    rt.click(text_x + 2.0 * SW + 1.0, r.y + 16.0);
    assert_eq!(rt.focused(), Some(id));
    assert_eq!(rt.text_state(id).unwrap().cursor, 2, "click between 上海 and 周末");
    assert_eq!(rt.text_state(id).unwrap().selection_range(), None);

    // Typing inserts at the clicked gap: 上海|周末 + X → 上海X周末.
    rt.char('X');
    assert_eq!(single.peek(), "上海X周末");

    // Clicking right of the text clamps the caret to the end; typing appends.
    rt.click(text_x + 5.0 * SW + 20.0, r.y + 16.0);
    assert_eq!(rt.text_state(id).unwrap().cursor, 5);
    rt.char('!');
    assert_eq!(single.peek(), "上海X周末!");

    // Clicking left of the text (inside the field padding) clamps to index 0.
    rt.click(r.x + 3.0, r.y + 16.0);
    assert_eq!(rt.text_state(id).unwrap().cursor, 0);
    rt.char('>');
    assert_eq!(single.peek(), ">上海X周末!");

    // An empty field always maps clicks to index 0.
    single.set(String::new());
    rt.sync();
    rt.click(text_x + 40.0, r.y + 16.0);
    assert_eq!(rt.text_state(id).unwrap().cursor, 0);
}

#[test]
fn drag_selects_text_keeps_selection_and_typing_replaces_it() {
    let (mut rt, (_single, drag, _words, _cjk, _editor)) = text_rt();
    let r = rt.rect_of_key("drag").unwrap();
    let tx = r.x + 12.0;
    let cy = r.y + 16.0;
    let id = rt.id_of_key("drag").unwrap();

    // Press at gap 2 ("ab|cdefgh"), drag to gap 5 ("abcde|fgh"), release outside the field.
    rt.pointer_move(tx + 2.0 * SW + 1.0, cy);
    rt.pointer_down(tx + 2.0 * SW + 1.0, cy);
    rt.pointer_move(tx + 3.0 * SW, cy);
    rt.pointer_move(tx + 5.0 * SW, cy);
    // Dragging far past the right edge clamps to the end of the text.
    rt.pointer_move(tx + 400.0, cy + 80.0);
    {
        let t = rt.text_state(id).unwrap();
        assert_eq!(t.selection_range(), Some((2, 8)), "anchor 2, caret clamped to 8");
    }
    // Move back to gap 5 and release: the selection stays after pointer-up.
    rt.pointer_move(tx + 5.0 * SW, cy);
    rt.pointer_up(tx + 5.0 * SW, cy);
    {
        let t = rt.text_state(id).unwrap();
        assert_eq!(t.selection_range(), Some((2, 5)));
        assert_eq!(t.selected_text(), "cde");
    }
    assert_eq!(rt.focused(), Some(id));

    // Typing replaces the whole selection.
    rt.char('Z');
    assert_eq!(drag.peek(), "abZfgh");
    assert_eq!(rt.text_state(id).unwrap().selection_range(), None);

    // Drag again, then Backspace deletes the selection.
    rt.pointer_move(tx + 1.0 * SW, cy);
    rt.pointer_down(tx + 1.0 * SW, cy);
    rt.pointer_move(tx + 4.0 * SW, cy);
    rt.pointer_up(tx + 4.0 * SW, cy);
    assert_eq!(rt.text_state(id).unwrap().selection_range(), Some((1, 4)));
    rt.key_down(0x08, false, false); // Backspace
    assert_eq!(drag.peek(), "agh", "abZfgh without chars 1..4 (bZf)");

    // Selection survives blur (unfocused fields keep painting a softer highlight).
    rt.pointer_down(tx + 0.0, cy);
    rt.pointer_move(tx + 3.0 * SW, cy);
    rt.pointer_up(tx + 3.0 * SW, cy);
    assert_eq!(rt.text_state(id).unwrap().selection_range(), Some((0, 3)));
    let label = rt.rect_of_key("label").unwrap();
    rt.click(label.x + 5.0, label.y + 5.0);
    assert_ne!(rt.focused(), Some(id), "clicking the label blurs the field");
    assert_eq!(
        rt.text_state(id).unwrap().selection_range(),
        Some((0, 3)),
        "selection is kept (and still painted) while unfocused"
    );

    // Clicking back inside the field clears the old selection and repositions the caret.
    rt.click(tx + 2.0 * SW, cy);
    let t = rt.text_state(id).unwrap();
    assert_eq!(t.cursor, 2);
    assert_eq!(t.selection_range(), None);
}

#[test]
fn double_click_selects_words_in_single_line_fields() {
    let (mut rt, (_single, _drag, words, cjk, _editor)) = text_rt();
    let r = rt.rect_of_key("words").unwrap();
    let cy = r.y + 16.0;
    let id = rt.id_of_key("words").unwrap();

    // Double-click inside "world" (chars 6..11).
    rt.double_click(r.x + 12.0 + 7.0 * SW, cy);
    assert_eq!(rt.focused(), Some(id));
    {
        let t = rt.text_state(id).unwrap();
        assert_eq!(t.selection_range(), Some((6, 11)));
        assert_eq!(t.selected_text(), "world");
    }
    // Typing replaces the selected word.
    rt.char('W');
    assert_eq!(words.peek(), "hello W");

    // Second word by double-clicking on "hello" (chars 0..5).
    rt.double_click(r.x + 12.0 + 1.0 * SW, cy);
    assert_eq!(rt.text_state(id).unwrap().selection_range(), Some((0, 5)));
    rt.char('H');
    assert_eq!(words.peek(), "H W");

    // CJK / Latin boundary: "中文abc" → CJK char is its own word, "abc" is one run.
    let c = rt.rect_of_key("cjk").unwrap();
    let cid = rt.id_of_key("cjk").unwrap();
    let cy2 = c.y + 16.0;
    rt.double_click(c.x + 12.0 + 1.0 * SW + 1.0, cy2);
    assert_eq!(rt.text_state(cid).unwrap().selection_range(), Some((1, 2)));
    assert_eq!(rt.text_state(cid).unwrap().selected_text(), "文");
    rt.double_click(c.x + 12.0 + 3.0 * SW, cy2);
    assert_eq!(rt.text_state(cid).unwrap().selection_range(), Some((2, 5)));
    assert_eq!(rt.text_state(cid).unwrap().selected_text(), "abc");
    rt.char('X');
    assert_eq!(cjk.peek(), "中文X");
}

#[test]
fn editor_click_drag_and_double_click_use_wrapped_geometry() {
    let (mut rt, (_single, _drag, _words, _cjk, editor)) = text_rt();
    let r = rt.rect_of_key("editor").unwrap();
    let id = rt.id_of_key("editor").unwrap();
    let ix = r.x + 10.0; // EDITOR_PAD_X
    let iy = r.y + 8.0; // EDITOR_PAD_Y
    let line2 = iy + LH + 5.0;

    // Single click: line 0, column 3 → caret 3.
    rt.click(ix + 3.0 * EW + 1.0, iy + 5.0);
    assert_eq!(rt.focused(), Some(id));
    assert_eq!(rt.text_state(id).unwrap().cursor, 3);
    rt.char('!');
    assert_eq!(editor.peek().chars().take(6).collect::<String>(), "hel!lo");
    // Undo the edit through the state (keeps the test text aligned with EDITOR_TEXT).
    editor.set(EDITOR_TEXT.to_string());
    rt.sync();

    // Click on line 1 (second paragraph, starts at char 12): column 2 → char 14.
    rt.click(ix + 2.0 * EW + 1.0, line2);
    assert_eq!(rt.text_state(id).unwrap().cursor, 14);
    assert_eq!(rt.text_state(id).unwrap().selection_range(), None);

    // Press-drag from line 0 col 2 to line 1 col 3 selects 2..15 across the newline.
    rt.pointer_move(ix + 2.0 * EW + 1.0, iy + 5.0);
    rt.pointer_down(ix + 2.0 * EW + 1.0, iy + 5.0);
    rt.pointer_move(ix + 4.0 * EW, iy + 5.0);
    rt.pointer_move(ix + 3.0 * EW + 1.0, line2);
    rt.pointer_up(ix + 3.0 * EW + 1.0, line2);
    {
        let t = rt.text_state(id).unwrap();
        assert_eq!(t.selection_range(), Some((2, 15)), "multi-line drag selection");
        assert_eq!(t.selected_text(), "llo world\n第二行");
    }
    // Backspace removes the drag-selected range.
    rt.key_down(0x08, false, false);
    assert_eq!(editor.peek().chars().count(), EDITOR_TEXT.chars().count() - 13);

    // Restore and double-click "world" (line 0, chars 6..11).
    editor.set(EDITOR_TEXT.to_string());
    rt.sync();
    rt.double_click(ix + 7.0 * EW - 2.0, iy + 5.0);
    assert_eq!(rt.text_state(id).unwrap().selection_range(), Some((6, 11)));
    rt.char('W');
    assert_eq!(
        editor.peek().chars().take(7).collect::<String>(),
        "hello W",
        "the selected word world (6..11) was replaced by W"
    );
    assert!(editor.peek().ends_with("\n第二行abc 结束"));
}

// ============================================================================ B. scrollbars

struct ScrollApp {
    row_clicks: State<i32>,
}

thread_local! {
    static SCROLL: RefCell<Option<State<i32>>> = const { RefCell::new(None) };
}

impl App for ScrollApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            row_clicks: cx.use_state(|| 0),
        };
        SCROLL.with(|s| *s.borrow_mut() = Some(app.row_clicks.clone()));
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let clicks = self.row_clicks.clone();
        let rows: Vec<Element> = (0..10)
            .map(|i| {
                let c = clicks.clone();
                rectangle()
                    .key(format!("row{i}"))
                    .height(30.0)
                    .on_click(move || c.update(|v| *v += 1))
            })
            .collect();
        let items: Vec<Element> = (0..6)
            .map(|i| rectangle().key(format!("col{i}")).width(80.0).height(40.0))
            .collect();
        vstack(vec![
            scroll_view(vstack(rows).spacing(0.0))
                .key("sv")
                .frame(100.0, 100.0)
                .on_click(move || {
                    // never fires: the scroll bar / rows swallow presses inside the viewport
                }),
            scroll_view(hstack(items).spacing(12.0))
                .key("hs")
                .horizontal(true)
                .frame(150.0, 60.0),
            text("tail").key("tail").height(20.0),
        ])
        .padding(20.0)
        .spacing(10.0)
        .align(Align::Start)
    }
}

#[test]
fn scrollbar_thumb_geometry_and_drag_math_are_pure() {
    let vp = Rect::new(0.0, 0.0, 200.0, 100.0);
    // Vertical: 100/300 of the 94dp track → 31.33dp thumb at y = 3.
    let th = scrollbar_thumb(vp, 300.0, 0.0, 200.0).unwrap();
    assert!(approx(th.h, 94.0 / 3.0));
    assert!(approx(th.y, 3.0));
    assert!(approx(th.x, 200.0 - 3.0 - 4.0));
    // Half way scrolled → thumb centre of the travel.
    let mid = scrollbar_thumb(vp, 300.0, 100.0, 200.0).unwrap();
    assert!(approx(mid.y, 3.0 + (94.0 - th.h) * 0.5));
    // None when the content fits or the viewport is too small.
    assert!(scrollbar_thumb(vp, 100.0, 0.0, 0.0).is_none());
    assert!(scrollbar_thumb(Rect::new(0.0, 0.0, 8.0, 100.0), 300.0, 0.0, 200.0).is_none());

    // Hit zone is wider than the 4dp capsule (12dp wide, +3dp vertical padding).
    let hit = scrollbar_thumb_hit(th);
    assert!(hit.w >= 12.0);
    assert!(hit.y < th.y && hit.bottom() > th.bottom());
    assert!(hit.x < th.x && hit.right() > th.right());

    // Drag math: grabbing 5dp below the thumb top and moving the pointer down by half of
    // the thumb travel yields half of max_scroll.
    let travel = 94.0 - th.h;
    let y0 = th.y + 5.0;
    let off = scrollbar_drag_vertical(vp, th.h, 5.0, y0 + travel * 0.5, 200.0);
    assert!(approx(off, 100.0));
    // Clamped to 0..max.
    assert_eq!(scrollbar_drag_vertical(vp, th.h, 5.0, -500.0, 200.0), 0.0);
    assert_eq!(scrollbar_drag_vertical(vp, th.h, 5.0, 5000.0, 200.0), 200.0);

    // Horizontal: 200/500 of the 194dp track → 77.6dp thumb at x = 3, bottom edge.
    let hth = h_scrollbar_thumb(vp, 500.0, 0.0, 300.0).unwrap();
    assert!(approx(hth.w, 194.0 * 0.4));
    assert!(approx(hth.x, 3.0));
    assert!(approx(hth.y, 100.0 - 3.0 - 4.0));
    let hend = h_scrollbar_thumb(vp, 500.0, 300.0, 300.0).unwrap();
    assert!(approx(hend.x, 3.0 + (194.0 - hth.w)));
    assert!(h_scrollbar_thumb(vp, 200.0, 0.0, 0.0).is_none());
    let hhit = h_scrollbar_thumb_hit(hth);
    assert!(hhit.h >= 12.0);
    let htravel = 194.0 - hth.w;
    let hoff = scrollbar_drag_horizontal(vp, hth.w, 3.0, 3.0 + 3.0 + htravel * 0.25, 300.0);
    assert!(approx(hoff, 75.0));
}

#[test]
fn vertical_thumb_drag_scrolls_proportionally_without_clicking_content() {
    let mut rt = Runtime::new::<ScrollApp>((420.0, 360.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let clicks = SCROLL.with(|s| s.borrow().clone().unwrap());
    let sv_id = rt.id_of_key("sv").unwrap();
    let v = rt.rect_of_key("sv").unwrap();
    assert_eq!(v, Rect::new(20.0, 20.0, 100.0, 100.0));
    // 10 rows * 30 = 300dp content in a 100dp viewport → max 200.
    assert_eq!(rt.scroll_offset_of_key("sv"), Some((0.0, 200.0)));
    assert_eq!(rt.drag_state(), None);

    let thumb = scrollbar_thumb(v, v.h + 200.0, 0.0, 200.0).unwrap();
    let hit = scrollbar_thumb_hit(thumb);
    // The thumb sits over the first row (which has an on_click and the scroll view itself
    // has an on_click): pressing it must start a thumb drag, not press the content.
    assert!(rt.hit_test(hit.x + 2.0, thumb.y + 5.0).is_some());

    let press_y = thumb.y + 5.0;
    let press_x = thumb.x + 2.0;
    rt.pointer_move(press_x, press_y);
    rt.pointer_down(press_x, press_y);
    assert_eq!(
        rt.drag_state(),
        Some(glass_view::DragState {
            id: sv_id,
            axis: DragAxis::Vertical
        })
    );
    // Half of the thumb travel → half of the scroll range.
    let travel = (v.h - 6.0) - thumb.h;
    rt.pointer_move(press_x, press_y + travel * 0.5);
    let (off, _) = rt.scroll_offset_of_key("sv").unwrap();
    assert!(approx(off, 100.0), "offset follows the thumb: {off}");
    rt.pointer_up(press_x, press_y + travel * 0.5);
    assert_eq!(rt.drag_state(), None, "release ends the thumb drag");
    let (off, _) = rt.scroll_offset_of_key("sv").unwrap();
    assert!(approx(off, 100.0), "offset stays after release");
    assert_eq!(clicks.peek(), 0, "dragging the thumb never clicks the content");

    // Dragging beyond the bottom clamps to the maximum.
    let thumb2 = scrollbar_thumb(v, v.h + 200.0, off, 200.0).unwrap();
    let p2 = (thumb2.x + 2.0, thumb2.y + 4.0);
    rt.pointer_down(p2.0, p2.1);
    rt.pointer_move(p2.0, p2.1 + 500.0);
    rt.pointer_up(p2.0, p2.1 + 500.0);
    assert!(approx(rt.scroll_offset_of_key("sv").unwrap().0, 200.0));

    // A plain click on the content (outside the thumb hot zone, left side) still works.
    rt.click(v.x + 30.0, v.y + 60.0);
    assert_eq!(clicks.peek(), 1, "content clicks are unaffected away from the thumb");
}

#[test]
fn horizontal_scroll_view_wheel_and_bottom_thumb_drag() {
    let mut rt = Runtime::new::<ScrollApp>((420.0, 360.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let hs_id = rt.id_of_key("hs").unwrap();
    let v = rt.rect_of_key("hs").unwrap();
    // Row 1 (sv: 100 tall at y=20), gap 10 → hs at y=130, 150x60.
    assert_eq!(v, Rect::new(20.0, 130.0, 150.0, 60.0));
    // 6 * 80 + 5 * 12 = 540dp content in a 150dp viewport → max 390.
    assert_eq!(rt.scroll_x_offset_of_key("hs"), Some((0.0, 390.0)));
    // Vertical scrolling is unaffected (content 40 tall < 60 viewport).
    assert_eq!(rt.scroll_offset_of_key("hs"), Some((0.0, 0.0)));

    // wheel_xy dx scrolls horizontally: one notch = 56dp.
    rt.wheel_xy(v.x + 40.0, v.y + 20.0, -1.0, 0.0);
    rt.settle_animations();
    let (sx, max_x) = rt.scroll_x_offset_of_key("hs").unwrap();
    assert!(approx(sx, 56.0), "wheel dx scrolls right: {sx}");
    assert!(approx(max_x, 390.0));
    // Plain vertical wheel on a horizontal-only scroll view changes nothing horizontally.
    rt.wheel(v.x + 40.0, v.y + 20.0, -1.0);
    rt.settle_animations();
    assert!(approx(rt.scroll_x_offset_of_key("hs").unwrap().0, 56.0));

    // Bottom thumb: proportional to 150/540, at the bottom inner edge.
    let thumb = h_scrollbar_thumb(v, v.w + max_x, sx, max_x).unwrap();
    assert!(approx(thumb.y, v.bottom() - 3.0 - 4.0));
    // Drag the thumb to the right by half of its travel → ~half of the range.
    let press_x = thumb.x + 6.0;
    let press_y = thumb.y + 2.0;
    rt.pointer_down(press_x, press_y);
    assert_eq!(
        rt.drag_state(),
        Some(glass_view::DragState {
            id: hs_id,
            axis: DragAxis::Horizontal
        })
    );
    let travel = (v.w - 6.0) - thumb.w;
    rt.pointer_move(press_x + travel * 0.5, press_y);
    let (sx2, _) = rt.scroll_x_offset_of_key("hs").unwrap();
    assert!(
        approx(sx2, sx + 195.0),
        "horizontal thumb drag continues from the current offset: {sx2}"
    );
    rt.pointer_up(press_x + travel * 0.5, press_y);
    assert_eq!(rt.drag_state(), None);

    // Clamps at the max on a long drag.
    rt.wheel_xy(v.x + 40.0, v.y + 20.0, -100.0, 0.0);
    rt.settle_animations();
    assert!(approx(rt.scroll_x_offset_of_key("hs").unwrap().0, 390.0));

    // Horizontal scrolling is opt-in: the vertical-only scroll view never scrolls in x.
    assert_eq!(rt.scroll_x_offset_of_key("sv"), Some((0.0, 0.0)));
    let sv = rt.rect_of_key("sv").unwrap();
    rt.wheel_xy(sv.x + 20.0, sv.y + 20.0, -1.0, 0.0);
    rt.settle_animations();
    assert_eq!(rt.scroll_x_offset_of_key("sv").unwrap().0, 0.0);
}

// ============================================================================ C. alert

struct AlertApp {
    open: State<bool>,
    name: State<String>,
    log: Rc<RefCell<Vec<String>>>,
}

type AlertAppStates = (State<bool>, State<String>, Rc<RefCell<Vec<String>>>);
thread_local! {
    static ALERT: RefCell<Option<AlertAppStates>> =
        const { RefCell::new(None) };
}

impl App for AlertApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            open: cx.use_state(|| false),
            name: cx.use_state(|| "mail".to_string()),
            log: Rc::new(RefCell::new(Vec::new())),
        };
        ALERT.with(|a| *a.borrow_mut() = Some((app.open.clone(), app.name.clone(), app.log.clone())));
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let open = self.open.get();
        let open_btn = self.open.clone();
        let open_btn2 = self.open.clone();
        let dismiss = self.open.clone();
        let dismiss_log = self.log.clone();
        let mk = |name: &'static str, log: Rc<RefCell<Vec<String>>>| {
            move || log.borrow_mut().push(name.to_string())
        };
        let options = AlertOptions::new("删除草稿？")
            .message("此操作无法撤销。")
            .buttons(vec![
                AlertButton::new("好", mk("default", self.log.clone())),
                AlertButton::destructive("删除", mk("destructive", self.log.clone())),
                AlertButton::cancel("取消", mk("cancel", self.log.clone())),
            ]);
        vstack(vec![
            button("background")
                .key("bg")
                .on_click(mk("bg", self.log.clone())),
            button("open")
                .key("open")
                .on_click(move || open_btn.set(true)),
            text_field(self.name.clone()).key("name").width(220.0),
            button("open2")
                .key("open2")
                .on_click(move || open_btn2.set(true)),
        ])
        .padding(20.0)
        .spacing(8.0)
        .alert(open, options, move || {
            dismiss_log.borrow_mut().push("dismiss".to_string());
            dismiss.set(false);
        })
    }
}

fn alert_rt() -> Runtime {
    let mut rt = Runtime::new::<AlertApp>((480.0, 380.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    rt
}

fn alert_state() -> (State<bool>, State<String>, Rc<RefCell<Vec<String>>>) {
    ALERT.with(|a| a.borrow().clone().unwrap())
}

fn log_vec(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    log.borrow().clone()
}

#[test]
fn alert_layout_focus_trap_enter_esc_and_restore() {
    let mut rt = alert_rt();
    let (open, _name, log) = alert_state();

    // Focus the name field, then open the alert (state-driven).
    let f = rt.rect_of_key("name").unwrap();
    rt.click(f.x + 20.0, f.y + 16.0);
    let name_id = rt.id_of_key("name").unwrap();
    assert_eq!(rt.focused(), Some(name_id));
    open.set(true);
    rt.sync();
    rt.settle_animations();

    // Dialog is centered, focus left the background and landed on the default button.
    let (panel, layout) = rt.alert_geometry().expect("alert geometry");
    assert!(approx(panel.center_x(), 240.0), "centered horizontally");
    assert!(approx(panel.center_y(), 190.0), "centered vertically");
    assert!(approx(panel.w, 340.0));
    assert_eq!(rt.focused(), None, "no background node keeps focus");
    assert_eq!(rt.alert_focus_index(), Some(0), "default button focused on open");
    assert!(rt.tab_order().is_empty(), "background is not in the Tab order");

    // macOS order: Cancel leftmost, then Default, then Destructive.
    let mut order: Vec<(usize, f32)> = layout.iter().map(|(i, r)| (*i, r.x)).collect();
    order.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    assert_eq!(
        order.iter().map(|(i, _)| *i).collect::<Vec<_>>(),
        vec![2, 0, 1],
        "取消 (Cancel) leftmost, 好 (Default), 删除 (Destructive)"
    );
    let rects = rt.alert_button_rects();
    assert_eq!(rects.len(), 3);
    let cancel_r = rects[2];
    let default_r = rects[0];
    let destructive_r = rects[1];
    assert!(cancel_r.x < default_r.x && default_r.x < destructive_r.x);

    // Tab / Shift+Tab cycle the buttons and never escape to the background.
    rt.key_down(0x09, false, false); // Tab
    assert_eq!(rt.alert_focus_index(), Some(1));
    rt.key_down(0x09, false, false);
    assert_eq!(rt.alert_focus_index(), Some(2));
    rt.key_down(0x09, false, false);
    assert_eq!(rt.alert_focus_index(), Some(0), "Tab wraps around");
    rt.key_down(0x09, false, true); // Shift+Tab
    assert_eq!(rt.alert_focus_index(), Some(2), "Shift+Tab wraps backwards");
    assert_eq!(rt.focused(), None, "Tab never reaches the background");

    // Enter on the focused (default) button runs its action + on_dismiss and restores focus.
    rt.key_down(0x09, false, false); // back to 0 (好, Default)
    assert_eq!(rt.alert_focus_index(), Some(0));
    rt.key_down(0x0D, false, false); // Enter
    assert_eq!(log_vec(&log), vec!["default", "dismiss"]);
    assert!(!open.peek());
    rt.sync();
    assert!(rt.alert_geometry().is_none(), "alert closed");
    assert_eq!(rt.focused(), Some(name_id), "focus restored to the pre-alert node");
    assert_eq!(rt.alert_focus_index(), None);

    // Esc triggers the Cancel button + on_dismiss.
    open.set(true);
    rt.sync();
    assert_eq!(rt.alert_focus_index(), Some(0));
    rt.key_down(0x1B, false, false);
    assert_eq!(log_vec(&log), vec!["default", "dismiss", "cancel", "dismiss"]);
    assert!(!open.peek());
    rt.sync();
    assert_eq!(rt.focused(), Some(name_id));
}

#[test]
fn alert_blocks_background_and_buttons_click() {
    let mut rt = alert_rt();
    let (open, _name, log) = alert_state();

    // Open through a real click on the "open" button: focus is on that button.
    let ob = rt.rect_of_key("open").unwrap();
    rt.click(ob.x + 10.0, ob.y + 10.0);
    let open_id = rt.id_of_key("open").unwrap();
    assert_eq!(rt.focused(), Some(open_id));
    rt.sync();
    assert!(open.peek(), "button opened the alert");
    assert_eq!(rt.alert_focus_index(), Some(0));
    assert_eq!(rt.focused(), None);

    // Clicking the background button underneath the scrim does nothing.
    let bg = rt.rect_of_key("bg").unwrap();
    rt.click(bg.x + 10.0, bg.y + 10.0);
    assert_eq!(log_vec(&log), Vec::<String>::new(), "background is not clickable");
    assert!(open.peek(), "scrim click does not dismiss");
    assert_eq!(rt.alert_focus_index(), Some(0), "focus stays in the dialog");

    // Clicking the Destructive button runs its action and dismisses.
    let r = rt.alert_button_rects()[1];
    rt.click(r.x + 8.0, r.y + r.h * 0.5);
    assert_eq!(log_vec(&log), vec!["destructive", "dismiss"]);
    assert!(!open.peek());
    rt.sync();
    assert_eq!(rt.focused(), Some(open_id), "focus returns to the opener button");

    // Re-open and click Cancel.
    open.set(true);
    rt.sync();
    let cancel = rt.alert_button_rects()[2];
    rt.press_drag_click(cancel.x + 5.0, cancel.y + 5.0);
    assert_eq!(
        log_vec(&log),
        vec!["destructive", "dismiss", "cancel", "dismiss"],
        "cancel button click"
    );
    assert!(!open.peek());
}

trait ClickAt {
    fn press_drag_click(&mut self, x: f32, y: f32);
}

impl ClickAt for Runtime {
    fn press_drag_click(&mut self, x: f32, y: f32) {
        self.pointer_move(x, y);
        self.pointer_down(x, y);
        self.pointer_up(x, y);
    }
}

struct TrapApp {
    popover: State<bool>,
    sheet: State<bool>,
    menu: State<bool>,
    log: State<i32>,
}

type TrapStates = (State<bool>, State<bool>, State<bool>, State<i32>);
thread_local! {
    static TRAP: RefCell<Option<TrapStates>> =
        const { RefCell::new(None) };
}

impl App for TrapApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            popover: cx.use_state(|| false),
            sheet: cx.use_state(|| false),
            menu: cx.use_state(|| false),
            log: cx.use_state(|| 0),
        };
        TRAP.with(|t| {
            *t.borrow_mut() = Some((
                app.popover.clone(),
                app.sheet.clone(),
                app.menu.clone(),
                app.log.clone(),
            ))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let popover = self.popover.get();
        let sheet = self.sheet.get();
        let menu = self.menu.get();
        let dismiss_p = self.popover.clone();
        let dismiss_s = self.sheet.clone();
        let dismiss_m = self.menu.clone();
        let items = vec![MenuItem::new("item a"), MenuItem::new("item b")];
        let anchor = button("anchor")
            .key("m1")
            .popover(
                popover,
                PopoverPlacement::Below,
                move || dismiss_p.set(false),
                || {
                    hstack(vec![
                        button("p1").key("p1").on_click(|| {}),
                        button("p2").key("p2").on_click(|| {}),
                    ])
                    .padding(12.0)
                    .spacing(8.0)
                },
            )
            .sheet(
                sheet,
                move || dismiss_s.set(false),
                || {
                    hstack(vec![
                        button("s1").key("s1"),
                        button("s2").key("s2"),
                    ])
                    .padding(16.0)
                    .spacing(8.0)
                },
            )
            .menu(menu, &items, move || dismiss_m.set(false));
        let anchor2 = button("second").key("m2").on_click(|| {});
        vstack(vec![anchor, anchor2]).padding(20.0).spacing(10.0)
    }
}

#[test]
fn popover_sheet_menu_trap_tab_esc_and_restore_focus() {
    let mut rt = Runtime::new::<TrapApp>((520.0, 420.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (popover, sheet, menu, _log) = TRAP.with(|t| t.borrow().clone().unwrap());
    let m1_id = rt.id_of_key("m1").unwrap();

    // ---- popover -------------------------------------------------------------
    rt.click(rt.rect_of_key("m2").unwrap().x + 5.0, rt.rect_of_key("m2").unwrap().y + 5.0);
    let m2_id = rt.id_of_key("m2").unwrap();
    assert_eq!(rt.focused(), Some(m2_id));
    popover.set(true);
    rt.sync();
    rt.settle_animations();
    let p1 = rt.id_of_key("p1").unwrap();
    let p2 = rt.id_of_key("p2").unwrap();
    assert_eq!(rt.focused(), Some(p1), "focus moves into the popover");
    assert_eq!(rt.tab_order(), vec![p1, p2], "background nodes are not tabbable");
    rt.focus_next(false);
    assert_eq!(rt.focused(), Some(p2));
    rt.focus_next(false);
    assert_eq!(rt.focused(), Some(p1), "Tab wraps inside the popover");
    rt.focus_next(true);
    assert_eq!(rt.focused(), Some(p2), "Shift+Tab wraps inside the popover");
    rt.key_down(0x1B, false, false); // Esc
    assert!(!popover.peek(), "Esc dismisses the popover");
    rt.sync();
    assert_eq!(rt.focused(), Some(m2_id), "focus restored to the pre-popover node");

    // ---- sheet ---------------------------------------------------------------
    rt.click(rt.rect_of_key("m1").unwrap().x + 5.0, rt.rect_of_key("m1").unwrap().y + 5.0);
    assert_eq!(rt.focused(), Some(m1_id));
    sheet.set(true);
    rt.sync();
    rt.settle_animations();
    let s1 = rt.id_of_key("s1").unwrap();
    let s2 = rt.id_of_key("s2").unwrap();
    assert_eq!(rt.focused(), Some(s1));
    assert_eq!(rt.tab_order(), vec![s1, s2]);
    rt.focus_next(false);
    assert_eq!(rt.focused(), Some(s2));
    rt.focus_next(false);
    assert_eq!(rt.focused(), Some(s1));
    let _ = &m2_id;
    rt.key_down(0x1B, false, false);
    assert!(!sheet.peek());
    rt.sync();
    assert_eq!(rt.focused(), Some(m1_id), "focus restored after the sheet closes");

    // ---- menu ----------------------------------------------------------------
    menu.set(true);
    rt.sync();
    rt.settle_animations();
    assert_eq!(rt.focused(), None, "menu takes the keyboard away from the background");
    assert!(rt.tab_order().is_empty());
    rt.key_down(0x09, false, false); // Tab is swallowed by the menu
    assert_eq!(rt.focused(), None, "Tab does not escape the menu to the background");
    rt.key_down(0x1B, false, false);
    assert!(!menu.peek());
    rt.sync();
    assert_eq!(rt.focused(), Some(m1_id), "focus restored after the menu closes");
    assert!(rt.tab_order().contains(&m1_id), "Tab order is global again");
}

// ============================================================================ D. dark

struct DarkApp {
    field: State<String>,
}

impl App for DarkApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            field: cx.use_state(|| "local".to_string()),
        }
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![
            card(
                vstack(vec![
                    text("dark card").key("darktext"),
                    button("dark button").key("darkbtn"),
                    text_field(self.field.clone()).key("darkfield").width(160.0),
                    vstack(vec![button("nested light").key("lightbtn")])
                        .dark(false)
                        .key("lightbox"),
                    button("overlay anchor")
                        .key("darkanchor")
                        .overlay(Align::Center, || glass_panel(text("pop")).key("darkpop")),
                ])
                .spacing(8.0),
            )
            .key("darkcard")
            .dark(true)
            .width(240.0),
            button("global").key("globalbtn"),
        ])
        .padding(20.0)
        .spacing(10.0)
        .align(Align::Start)
    }
}

#[test]
fn node_dark_resolves_local_material_and_applies_to_overlays() {
    // Pure appearance resolution: dark glass material / tint differ from light for the
    // same theme, so a `.dark(true)` subtree paints with the dark material even in a light
    // window.
    let theme = glass_core::ThemeConfig::default();
    let accent = theme.accent_color();
    let light = resolve_appearance(&theme, false, accent, false);
    let dark = resolve_appearance(&theme, true, accent, false);
    assert!(!light.is_dark && dark.is_dark);
    assert_ne!(light.tint, dark.tint, "dark tint differs from light tint");
    assert_ne!(light.text_primary, dark.text_primary);
    assert_ne!(light.glass, dark.glass, "dark glass material differs from light");
    assert_eq!(dark.glass, theme.resolve_role(GlassSurfaceRole::Chrome, true));
    assert_eq!(
        dark.overlay_glass,
        theme.resolve_role(GlassSurfaceRole::Popover, true)
    );

    // Runtime: nearest ancestor wins for nodes; overlays inherit it from the anchor chain.
    let mut rt = Runtime::new::<DarkApp>((520.0, 420.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    rt.settle_animations();
    assert!(!rt.dark(), "window is light");
    assert_eq!(rt.effective_dark_of_key("globalbtn"), Some(false));
    assert_eq!(rt.effective_dark_of_key("darkcard"), Some(true));
    assert_eq!(rt.effective_dark_of_key("darktext"), Some(true));
    assert_eq!(rt.effective_dark_of_key("darkbtn"), Some(true));
    assert_eq!(rt.effective_dark_of_key("darkfield"), Some(true));
    assert_eq!(
        rt.effective_dark_of_key("lightbtn"),
        Some(false),
        "nested .dark(false) wins over the outer .dark(true)"
    );
    assert_eq!(
        rt.overlay_dark_for_key("darkanchor"),
        Some(true),
        "overlay attached to a dark node resolves dark materials"
    );
    assert_eq!(rt.overlay_dark_for_key("globalbtn"), None, "no overlay attached");

    // Global dark window: `.dark(false)` subtree still resolves light materials.
    rt.set_dark(true);
    rt.sync();
    assert_eq!(rt.effective_dark_of_key("globalbtn"), Some(true));
    assert_eq!(rt.effective_dark_of_key("lightbtn"), Some(false));
    assert_eq!(rt.effective_dark_of_key("darkbtn"), Some(true));
}

// ============================================================================ E. exit + gestures

struct GhostApp {
    show: State<bool>,
    items: State<Vec<String>>,
    clicks: State<i32>,
}

type GhostStates = (State<bool>, State<Vec<String>>, State<i32>);
thread_local! {
    static GHOST: RefCell<Option<GhostStates>> =
        const { RefCell::new(None) };
}

impl App for GhostApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            show: cx.use_state(|| true),
            items: cx.use_state(|| vec!["a".to_string(), "b".to_string(), "c".to_string()]),
            clicks: cx.use_state(|| 0),
        };
        GHOST.with(|g| {
            *g.borrow_mut() = Some((app.show.clone(), app.items.clone(), app.clicks.clone()))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let show = self.show.get();
        let c = self.clicks.clone();
        let doomed = button("doomed")
            .key("doomed")
            .transition(SpringSpec::snappy(0.2))
            .on_click(move || c.update(|v| *v += 1));
        let rows: Vec<Element> = self
            .items
            .get()
            .into_iter()
            .map(|s| {
                button(s.clone())
                    .transition(SpringSpec::snappy(0.2))
                    .key(format!("item-{s}"))
            })
            .collect();
        vstack(vec![
            text("header").key("header").height(20.0),
            if_else(show, || doomed, || spacer().key("gone")),
            for_each(&self.items.get(), |s| format!("item-{s}"), |_| {
                button("row").transition(SpringSpec::snappy(0.2))
            }),
            vstack(rows).spacing(4.0),
        ])
        .padding(20.0)
        .spacing(8.0)
    }
}

#[test]
fn exit_transition_keeps_ghost_unhittable_then_releases_and_takeover() {
    let mut rt = Runtime::new::<GhostApp>((480.0, 420.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    rt.settle_animations();
    let (show, _items, clicks) = GHOST.with(|g| g.borrow().clone().unwrap());
    let id = rt.id_of_key("doomed").unwrap();
    let r = rt.rect_of_key("doomed").unwrap();
    let (cx, cy) = (r.x + r.w * 0.5, r.y + r.h * 0.5);
    assert_eq!(rt.ghost_count(), 0);
    assert_eq!(rt.hit_test(cx, cy).map(|h| h.id), Some(id));
    assert_eq!(rt.opacity_of_key("doomed"), Some(1.0));

    // Remove the node: a ghost keeps painting it fading out.
    show.set(false);
    rt.sync();
    assert_eq!(rt.ghost_count(), 1, "removed .transition node becomes a ghost");
    assert_eq!(rt.id_of_key("doomed"), None, "it left the live tree");
    assert!(rt.hit_test(cx, cy).is_none(), "ghosts are never hit-tested");
    rt.click(cx, cy);
    assert_eq!(clicks.peek(), 0, "ghosts never receive clicks");
    let g_op = rt.ghost_opacity().unwrap_or(0.0);
    assert!(g_op > 0.2, "exit animation starts from the visible state: {g_op}");

    // Mid-flight: opacity falls, the ghost is still alive after a few frames.
    for _ in 0..3 {
        rt.tick(0.016);
    }
    assert_eq!(rt.ghost_count(), 1, "still animating after 48ms");
    let g_op2 = rt.ghost_opacity().unwrap_or(0.0);
    assert!(g_op2 < g_op, "exit fades out: {g_op2} < {g_op}");
    // Keep ticking until the spring converges and the ghost state is released.
    let mut frames = 0;
    while rt.ghost_count() > 0 && frames < 240 {
        rt.tick(0.016);
        frames += 1;
    }
    assert_eq!(rt.ghost_count(), 0, "ghost released after convergence ({frames} frames)");
    assert!(frames < 200, "exit converges in reasonable time: {frames} frames");

    // settle_animations lands exit transitions immediately.
    show.set(true);
    rt.sync();
    rt.settle_animations();
    assert!(rt.id_of_key("doomed").is_some());
    show.set(false);
    rt.sync();
    assert_eq!(rt.ghost_count(), 1);
    rt.settle_animations();
    assert_eq!(rt.ghost_count(), 0, "settle_animations snaps the exit to its end state");
    assert!(rt.hit_test(cx, cy).is_none());

    // Re-inserting the same key while the ghost is mid-exit takes over its springs
    // (no flash back to opacity 0: the node continues from the ghost's current opacity).
    show.set(true);
    rt.sync();
    rt.settle_animations();
    assert_eq!(rt.opacity_of_key("doomed"), Some(1.0));
    show.set(false);
    rt.sync();
    rt.tick(0.016);
    rt.tick(0.016);
    let ghost_op = rt.ghost_opacity().unwrap_or(0.0);
    assert!(ghost_op > 0.05 && ghost_op < 0.999, "ghost mid-exit: {ghost_op}");
    show.set(true);
    rt.sync();
    assert_eq!(rt.ghost_count(), 0, "ghost taken over by the re-inserted node");
    let op = rt.opacity_of_key("doomed").unwrap();
    assert!(
        (op - ghost_op).abs() < 0.06 && op > 0.05,
        "re-inserted node continues from the ghost opacity: {op} vs {ghost_op}"
    );
    rt.tick(0.016);
    let op_next = rt.opacity_of_key("doomed").unwrap();
    assert!(op_next >= op, "and animates back up to 1.0: {op_next} >= {op}");
    rt.settle_animations();
    assert_eq!(rt.opacity_of_key("doomed"), Some(1.0));
}

#[derive(Clone)]
struct DragLog(Rc<RefCell<Vec<(DragPhase, f32, f32)>>>);

struct GestureApp {
    clicks: State<i32>,
    doubles: State<i32>,
    field: State<String>,
    log: DragLog,
}

type GestureStates = (State<i32>, State<i32>, DragLog);
thread_local! {
    static GESTURE: RefCell<Option<GestureStates>> = const { RefCell::new(None) };
}

impl App for GestureApp {
    fn new(cx: &mut AppCx) -> Self {
        let app = Self {
            clicks: cx.use_state(|| 0),
            doubles: cx.use_state(|| 0),
            field: cx.use_state(|| "word here".to_string()),
            log: DragLog(Rc::new(RefCell::new(Vec::new()))),
        };
        GESTURE.with(|g| {
            *g.borrow_mut() = Some((app.clicks.clone(), app.doubles.clone(), app.log.clone()))
        });
        app
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let c = self.clicks.clone();
        let d = self.doubles.clone();
        let lg = self.log.clone();
        vstack(vec![
            rectangle()
                .key("pad")
                .frame(80.0, 60.0)
                .radius(8.0)
                .fg(ColorF::rgba(0.2, 0.5, 1.0, 1.0))
                .on_click(move || c.update(|v| *v += 1))
                .on_drag(move |phase, dx, dy| lg.0.borrow_mut().push((phase, dx, dy))),
            button("dbl")
                .key("dbl")
                .on_double_click(move || d.update(|v| *v += 1)),
            text_field(self.field.clone()).key("field").width(180.0),
            button("last").key("last"),
        ])
        .padding(20.0)
        .spacing(10.0)
        .align(Align::Start)
    }
}

#[test]
fn on_drag_reports_phases_with_dp_deltas_and_suppresses_click() {
    let mut rt = Runtime::new::<GestureApp>((420.0, 340.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    let (clicks, doubles, log) = GESTURE.with(|g| g.borrow().clone().unwrap());
    let r = rt.rect_of_key("pad").unwrap();
    let (x0, y0) = (r.x + 20.0, r.y + 20.0);

    // Press inside, drag 30/10 inside, then far outside the element, release outside.
    rt.pointer_move(x0, y0);
    rt.pointer_down(x0, y0);
    assert!(rt.gesture_dragging());
    assert_eq!(log.0.borrow().len(), 1);
    rt.pointer_move(x0 + 30.0, y0 + 10.0);
    assert!(rt.gesture_dragging());
    rt.pointer_move(x0 + 200.0, y0 + 100.0); // outside the 80x60 pad
    rt.pointer_up(x0 + 200.0, y0 + 100.0);
    assert!(!rt.gesture_dragging());
    {
        let l = log.0.borrow();
        assert_eq!(l.len(), 4, "Start + 2 Moves + End: {l:?}");
        assert_eq!(l[0], (DragPhase::Start, 0.0, 0.0));
        assert_eq!(l[1].0, DragPhase::Move);
        assert!(approx(l[1].1, 30.0) && approx(l[1].2, 10.0));
        assert_eq!(l[2].0, DragPhase::Move);
        assert!(approx(l[2].1, 200.0) && approx(l[2].2, 100.0));
        assert_eq!(l[3].0, DragPhase::End);
        assert!(approx(l[3].1, 200.0) && approx(l[3].2, 100.0));
    }
    assert_eq!(clicks.peek(), 0, "a dragged press never fires on_click");
    log.0.borrow_mut().clear();

    // A press / release without movement is a normal click: Start → End + on_click.
    rt.click(x0, y0);
    assert_eq!(clicks.peek(), 1);
    {
        let l = log.0.borrow();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0], (DragPhase::Start, 0.0, 0.0));
        assert_eq!(l[1], (DragPhase::End, 0.0, 0.0));
    }

    // Moving less than the 3dp drag threshold still counts as a click.
    log.0.borrow_mut().clear();
    rt.pointer_move(x0, y0);
    rt.pointer_down(x0, y0);
    rt.pointer_move(x0 + 1.0, y0 + 1.0);
    rt.pointer_up(x0 + 1.0, y0 + 1.0);
    assert_eq!(clicks.peek(), 2, "sub-threshold movement still clicks");
    log.0.borrow_mut().clear();

    // `.on_double_click` on a button.
    let d = rt.rect_of_key("dbl").unwrap();
    rt.double_click(d.x + 10.0, d.y + 10.0);
    assert_eq!(doubles.peek(), 1);
    rt.double_click(d.x + 10.0, d.y + 10.0);
    assert_eq!(doubles.peek(), 2);

    // Double-click in a text field selects the word (unchanged behaviour).
    let f = rt.rect_of_key("field").unwrap();
    rt.double_click(f.x + 12.0 + 1.5 * 6.0, f.y + 16.0);
    let fid = rt.id_of_key("field").unwrap();
    assert_eq!(rt.text_state(fid).unwrap().selected_text(), "word");
}

// ============================================================================ F. toasts

struct EmptyApp;

impl App for EmptyApp {
    fn new(_cx: &mut AppCx) -> Self {
        Self
    }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        vstack(vec![text("toasts").key("t").height(20.0)]).padding(20.0)
    }
}

fn msgs(rt: &Runtime) -> Vec<String> {
    rt.toast_messages().into_iter().map(|(m, _)| m).collect()
}

#[test]
fn toasts_visible_limit_is_configurable_and_overflow_queues_fifo() {
    let mut rt = Runtime::new::<EmptyApp>((400.0, 300.0));
    rt.set_measure(Box::new(fake()));
    rt.sync();
    assert_eq!(rt.toast_max_visible(), 3, "default visible limit is 3");

    for m in ["a", "b", "c", "d", "e"] {
        rt.toast(m);
    }
    assert_eq!(rt.toast_count(), 3, "only three visible at once");
    assert_eq!(msgs(&rt), vec!["a", "b", "c"]);
    assert_eq!(rt.toast_queued_count(), 2, "d and e wait in the queue");

    // Non-modal: toasts never take focus or block the tree.
    let _ = &rt.focused();

    // After the first toasts expire the queued ones move in FIFO order.
    rt.tick(1.0);
    rt.tick(1.0);
    assert_eq!(msgs(&rt), vec!["a", "b", "c"], "still alive at 2.0s of 2.4s");
    rt.tick(0.5);
    assert_eq!(msgs(&rt), vec!["d", "e"], "queued toasts replace the expired ones");
    assert_eq!(rt.toast_queued_count(), 0);
    rt.tick(2.5);
    assert_eq!(rt.toast_count(), 0, "queue drained");
    assert_eq!(rt.toast_queued_count(), 0);

    // Raising the visible limit fills free slots from the queue immediately.
    for m in ["1", "2", "3", "4", "5"] {
        rt.toast(m);
    }
    assert_eq!(msgs(&rt), vec!["1", "2", "3"]);
    rt.set_toast_max_visible(4);
    assert_eq!(rt.toast_max_visible(), 4);
    assert_eq!(msgs(&rt), vec!["1", "2", "3", "4"]);
    assert_eq!(rt.toast_queued_count(), 1);
    // Lowering the limit affects new toasts only (already visible ones finish naturally).
    rt.set_toast_max_visible(2);
    rt.toast("6");
    assert_eq!(msgs(&rt), vec!["1", "2", "3", "4"]);
    assert_eq!(rt.toast_queued_count(), 2, "5 and 6 queued");
    rt.tick(1.0);
    rt.tick(1.0);
    assert_eq!(msgs(&rt), vec!["1", "2", "3", "4"], "still alive at 2.0s of 2.4s");
    rt.tick(0.5);
    // 1..4 expired → up to 2 visible, queue FIFO → 5, 6.
    assert_eq!(msgs(&rt), vec!["5", "6"]);

    // RuntimeOptions carries the same setting at mount time.
    let mut rt2 = Runtime::mount::<EmptyApp>(RuntimeOptions {
        viewport: (400.0, 300.0),
        max_visible_toasts: 1,
        ..RuntimeOptions::default()
    });
    rt2.set_measure(Box::new(fake()));
    rt2.sync();
    rt2.toast("x");
    rt2.toast("y");
    assert_eq!(msgs(&rt2), vec!["x"]);
    assert_eq!(rt2.toast_queued_count(), 1);
    rt2.tick(1.0);
    rt2.tick(1.0);
    rt2.tick(0.6);
    assert_eq!(msgs(&rt2), vec!["y"]);
    // settle_animations keeps visible toasts (screenshots) without dropping the queue.
    rt2.toast("z");
    rt2.settle_animations();
    assert_eq!(rt2.toast_count(), 1);
}
