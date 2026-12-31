//! Compile-time + behavioural regression checks for the public declarative API surface.

use glass_core::{ChromeMetrics, FocusChain, FocusKey, Rect, StackAlign, StackBuilder};
use glass_ui::{
    ButtonOptions, GlassButtonStyle, Icon, InputKey, InputSession, Response, ScrollViewState,
    SidebarNavItem, SidebarOptions, SliderState, ToggleState,
};

#[test]
fn public_declarative_surface_is_exported_and_usable_without_a_gpu() {
    let header = Rect::new(0.0, 0.0, 1280.0, 52.0);
    let chrome = ChromeMetrics::for_header(header, 232.0, 1.0);
    assert_eq!(chrome.sidebar_toggle().w, chrome.sidebar_toggle().h);
    assert_eq!(chrome.traffic_lights().len(), 3);

    let children = StackBuilder::hstack(8.0)
        .child(40.0, 22.0)
        .flexible(60.0, 22.0, 1.0)
        .cross_align(StackAlign::Center)
        .layout(Rect::new(0.0, 0.0, 240.0, 44.0));
    assert_eq!(children.len(), 2);
    assert_eq!(children[1].w, 192.0);

    let mut toggle = ToggleState::new(false);
    toggle.toggle();
    for _ in 0..240 {
        toggle.step(1.0 / 120.0);
    }
    assert!((toggle.progress() - 1.0).abs() < 0.01);
    let mut slider = SliderState::new(0.5);
    slider.set(0.75);
    for _ in 0..240 {
        slider.step(1.0 / 120.0);
    }
    assert!((slider.value_01() - 0.75).abs() < 0.02);

    let mut scroll = ScrollViewState::new();
    scroll.set_metrics(200.0, 900.0);
    scroll.handle_wheel(3.0, 40.0);
    assert_eq!(scroll.offset(), 120.0);
    assert!(!scroll.visible_range(30.0, 10.0, 50).is_empty());

    let mut focus = FocusChain::new(vec![1, 2, 3]);
    assert_eq!(focus.handle_key(FocusKey::Tab), Some(1));
    assert_eq!(focus.handle_key(FocusKey::End), Some(3));

    let mut session = InputSession::new(1.0);
    let mut text = glass_ui::TextInputState::new("hi");
    assert!(session.handle_char(&mut text, '!', false));
    assert_eq!(text.value, "hi!");
    assert!(session.handle_key(
        &mut text,
        windows::Win32::Foundation::HWND::default(),
        InputKey::Backspace,
        false,
        false,
        false
    ));
    assert_eq!(text.value, "hi");

    let items = [SidebarNavItem {
        icon: Icon::Lock,
        label: "Locked",
        label_en: "Locked",
    }];
    let options = SidebarOptions::new("Demo", &items).section_title("Section");
    assert_eq!(options.items.len(), 1);

    let button = ButtonOptions::new("Save")
        .icon(Icon::Check)
        .style(GlassButtonStyle::Prominent);
    assert_eq!(button.label, "Save");
    let response = Response::new(Rect::new(0.0, 0.0, 80.0, 32.0)).hovered(true);
    assert!(response.hit(20.0, 10.0));
    assert!(button.enabled);
}
