//! Tests for external OS-level popup hosting flags (`set_external_popups`):
//! verifies that when the live Win32 host presents menus / pickers in an out-of-window
//! `SmoothGlassPopup`, clicks reaching the main window NEVER hit phantom clamped in-window
//! menu/picker rects and instead cleanly dismiss the open popup.

mod common;

use std::cell::Cell;
use std::rc::Rc;

use glass_view::prelude::*;
use glass_view::runtime::Runtime;

use common::fake;

thread_local! {
    static FIRED: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    static PICKED: Rc<Cell<usize>> = Rc::new(Cell::new(0));
}

struct ExternalMenuApp {
    open: State<bool>,
}

impl App for ExternalMenuApp {
    fn new(cx: &mut AppCx) -> Self {
        FIRED.with(|f| f.set(0));
        Self {
            open: cx.use_state(|| true),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let dismiss = self.open.clone();
        let items = vec![
            MenuItem::new("First").on_select(|| FIRED.with(|f| f.set(f.get() + 1))),
            MenuItem::separator(),
            MenuItem::new("Disabled").disabled(true),
            MenuItem::new("Second").on_select(|| FIRED.with(|f| f.set(f.get() + 10))),
        ];
        vstack(vec![button("Anchor")
            .key("anchor")
            .menu(self.open.get(), &items, move || dismiss.set(false))])
        .padding(16.0)
    }
}

struct ExternalPickerApp {
    selected: State<usize>,
}

impl App for ExternalPickerApp {
    fn new(cx: &mut AppCx) -> Self {
        PICKED.with(|p| p.set(0));
        Self {
            selected: cx.use_state(|| 0usize),
        }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        PICKED.with(|p| p.set(self.selected.get()));
        vstack(vec![picker(
            self.selected.clone(),
            &["Alpha", "Beta", "Gamma", "Delta"],
        )
        .key("pk")])
        .padding(16.0)
    }
}

#[test]
fn external_menu_swallows_phantom_in_window_clicks_and_dismisses() {
    let mut rt = Runtime::new::<ExternalMenuApp>((320.0, 240.0));
    rt.set_measure(Box::new(fake()));
    rt.set_external_popups(true, true, true);
    rt.sync();

    let rows = rt.menu_row_rects();
    assert_eq!(rows.len(), 4);
    let first = rows[0];

    // Clicking where the clamped in-window menu row would have been must dismiss instead of
    // activating the item, because the live menu is hosted outside the main window.
    rt.click(first.center_x(), first.center_y());
    rt.sync();
    assert!(rt.menu_panel_rect().is_none(), "main-window click must dismiss external menu");
    assert_eq!(FIRED.with(|f| f.get()), 0, "phantom in-window menu click must not activate item");
}

#[test]
fn external_picker_swallows_phantom_in_window_clicks_and_dismisses() {
    let mut rt = Runtime::new::<ExternalPickerApp>((320.0, 240.0));
    rt.set_measure(Box::new(fake()));
    rt.set_external_popups(true, true, true);
    rt.sync();

    let pk = rt.rect_of_key("pk").expect("picker rect");
    rt.click(pk.center_x(), pk.center_y());
    rt.sync();
    assert!(rt.picker_menu_open(), "clicking trigger opens picker");

    let row2 = rt.picker_menu_rows()[2];
    rt.click(row2.center_x(), row2.center_y());
    rt.sync();
    assert!(!rt.picker_menu_open(), "main-window click must dismiss external picker");
    assert_eq!(PICKED.with(|p| p.get()), 0, "phantom in-window picker click must not change selection");

    // Keyboard navigation still works because the owner window keeps focus.
    rt.click(pk.center_x(), pk.center_y());
    rt.sync();
    assert!(rt.picker_menu_open());
    rt.key_down(0x28 /* VK_DOWN */, false, false);
    rt.key_down(0x0D /* VK_RETURN */, false, false);
    rt.sync();
    assert!(!rt.picker_menu_open());
    assert_eq!(PICKED.with(|p| p.get()), 1, "Down + Enter must select next option while owner stays focused");
}
