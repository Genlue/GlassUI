//! Native Windows Liquid Glass Demo v2 (macOS SwiftUI 27 × Android Miuix).
//!
//! Features:
//! - Clean opaque macOS-style docked sidebar (`#ECEEF2` / `#15161A`) included in `pool.page`
//!   so floating glass capsules over the sidebar refract exact real pixels
//! - Clean monochrome white/black surfaces with subtle accent punctuation
//! - Strict pure vertical TOP & BOTTOM specular highlights (zero left/right glow)
//! - Q弹 Folme/SwiftUI 27 spring micro-interactions throughout
//! - DirectComposition + rounded Windows 11 frame

mod app;
mod scene;

use std::time::Instant;

use app::{AppState, HitTarget};
use glass_core::{ColorMode, ACCENT_PRESETS};
use glass_ui::{position_ime_candidate, read_ime_comp_str, read_ime_cursor, read_ime_result_str};
use glass_win::GlassEngine;
use windows::core::{w, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMSBT_NONE,
    DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, ScreenToClient, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::Ime::{GCS_COMPSTR, GCS_RESULTSTR};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, VK_BACK, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END,
    VK_ESCAPE, VK_HOME, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetWindowRect, IsZoomed,
    LoadCursorW, PeekMessageW, PostQuitMessage, RegisterClassW, SetWindowPos, ShowWindow,
    TranslateMessage, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT,
    HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, IDC_ARROW, MSG,
    NCCALCSIZE_PARAMS, PM_REMOVE, SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOW, WM_ACTIVATE, WM_CHAR, WM_DESTROY,
    WM_DPICHANGED, WM_IME_COMPOSITION, WM_IME_ENDCOMPOSITION, WM_IME_STARTCOMPOSITION,
    WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_NCCALCSIZE, WM_NCHITTEST, WM_QUIT, WM_RBUTTONUP, WM_SIZE, WNDCLASSW,
    WS_EX_NOREDIRECTIONBITMAP, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
};

struct RuntimeHost {
    engine: GlassEngine,
    state: AppState,
    last_frame: Instant,
    shot_path: Option<String>,
}

static mut HOST_PTR: *mut RuntimeHost = std::ptr::null_mut();

#[inline]
fn host<'a>() -> Option<&'a mut RuntimeHost> {
    unsafe { HOST_PTR.as_mut() }
}

fn loword(l: isize) -> i16 {
    (l & 0xFFFF) as i16
}
fn hiword(l: isize) -> i16 {
    ((l >> 16) & 0xFFFF) as i16
}

fn apply_dwm_attributes(hwnd: HWND, is_dark: bool) {
    unsafe {
        // Keep only a 1px bottom margin for native DWM drop shadow; top stays 0 so the
        // client surface sits 100% flush against the top edge of the rounded window frame.
        let margins = MARGINS {
            cxLeftWidth: 0,
            cxRightWidth: 0,
            cyTopHeight: 0,
            cyBottomHeight: 1,
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);

        let dark_val: i32 = if is_dark { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const _,
            std::mem::size_of_val(&corner) as u32,
        );
        // Disable behind-window Acrylic so the opaque macOS sidebar surface integrates cleanly
        // with `pool.page` and floating glass capsules refract the exact real pixels underneath.
        let backdrop = DWMSBT_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const _ as *const _,
            std::mem::size_of_val(&backdrop) as u32,
        );
    }
}

fn execute_context_action(h: &mut RuntimeHost, idx: usize) {
    h.state.show_context_menu = false;
    match idx {
        0 => {
            println!("{}", h.state.theme.to_contract_json());
            h.state.show_toast("主题契约 JSON 已输出到控制台");
        }
        1 => {
            let next = (h.state.selected_accent_idx + 1) % ACCENT_PRESETS.len();
            h.state.apply_accent(next);
        }
        2 => h.state.inspector_open = !h.state.inspector_open,
        3 => h.state.sidebar_open = !h.state.sidebar_open,
        4 => h.state.reset_defaults(),
        _ => {}
    }
}

fn execute_command_action(h: &mut RuntimeHost, idx: usize, hwnd: HWND) {
    h.state.show_command_palette = false;
    match idx {
        0 => {
            let next = if h.state.is_dark() { ColorMode::Light } else { ColorMode::Dark };
            h.state.set_color_mode(next);
            apply_dwm_attributes(hwnd, h.state.is_dark());
        }
        1 => {
            let next = (h.state.selected_accent_idx + 1) % ACCENT_PRESETS.len();
            h.state.apply_accent(next);
        }
        2 => h.state.select_tab(1),
        3 => h.state.inspector_open = !h.state.inspector_open,
        4 => h.state.sidebar_open = !h.state.sidebar_open,
        _ => {}
    }
}

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE => {
            // Eliminate Windows' default ~8px non-client top border strip while keeping
            // WS_THICKFRAME resize, snap, and DWMWCP_ROUND corners intact.
            if wparam.0 != 0 {
                unsafe {
                    if IsZoomed(hwnd).as_bool() {
                        let params = &mut *(lparam.0 as *mut NCCALCSIZE_PARAMS);
                        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                        let mut mi = MONITORINFO {
                            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                            ..Default::default()
                        };
                        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
                            params.rgrc[0] = mi.rcWork;
                        }
                    }
                }
                return LRESULT(0);
            }
            LRESULT(0)
        }
        WM_NCHITTEST => {
            let mut pt = POINT {
                x: loword(lparam.0) as i32,
                y: hiword(lparam.0) as i32,
            };
            let mut wr = RECT::default();
            unsafe {
                let _ = GetWindowRect(hwnd, &mut wr);
            }
            let border = 7;
            let on_left = pt.x < wr.left + border;
            let on_right = pt.x >= wr.right - border;
            let on_top = pt.y < wr.top + border;
            let on_bottom = pt.y >= wr.bottom - border;
            if on_top && on_left {
                return LRESULT(HTTOPLEFT as isize);
            }
            if on_top && on_right {
                return LRESULT(HTTOPRIGHT as isize);
            }
            if on_bottom && on_left {
                return LRESULT(HTBOTTOMLEFT as isize);
            }
            if on_bottom && on_right {
                return LRESULT(HTBOTTOMRIGHT as isize);
            }
            if on_left {
                return LRESULT(HTLEFT as isize);
            }
            if on_right {
                return LRESULT(HTRIGHT as isize);
            }
            if on_top {
                return LRESULT(HTTOP as isize);
            }
            if on_bottom {
                return LRESULT(HTBOTTOM as isize);
            }
            unsafe {
                let _ = ScreenToClient(hwnd, &mut pt);
            }
            if let Some(h) = host() {
                let s = h.engine.dpi_scale;
                let dx = pt.x as f32 / s;
                let dy = pt.y as f32 / s;
                if dy < 48.0 && matches!(h.state.hit_test(dx, dy), HitTarget::None) && !h.state.show_command_palette {
                    return LRESULT(HTCAPTION as isize);
                }
            }
            LRESULT(HTCLIENT as isize)
        }
        WM_LBUTTONDBLCLK => {
            if let Some(h) = host() {
                let s = h.engine.dpi_scale;
                let dy = hiword(lparam.0) as f32 / s;
                if dy < 48.0 {
                    h.state.is_maximized = !h.state.is_maximized;
                    unsafe {
                        let _ = ShowWindow(hwnd, if h.state.is_maximized { SW_MAXIMIZE } else { SW_RESTORE });
                    }
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if let Some(h) = host() {
                h.state.theme.appears_active = (wparam.0 & 0xFFFF) != 0;
            }
            LRESULT(0)
        }
        WM_SIZE => {
            if let Some(h) = host() {
                let mut rc = RECT::default();
                unsafe {
                    let _ = GetClientRect(hwnd, &mut rc);
                }
                let w = (rc.right - rc.left).max(1) as u32;
                let hh = (rc.bottom - rc.top).max(1) as u32;
                let dpi = unsafe { GetDpiForWindow(hwnd) as f32 }.max(96.0);
                let _ = h.engine.resize(w, hh, dpi);
                h.state.win_w_dp = w as f32 / h.engine.dpi_scale;
                h.state.win_h_dp = hh as f32 / h.engine.dpi_scale;
                h.state.recompute_layout();
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            if let Some(h) = host() {
                let dpi = (wparam.0 & 0xFFFF) as f32;
                let mut rc = RECT::default();
                unsafe {
                    let _ = GetClientRect(hwnd, &mut rc);
                }
                let w = (rc.right - rc.left).max(1) as u32;
                let hh = (rc.bottom - rc.top).max(1) as u32;
                let _ = h.engine.resize(w, hh, dpi);
                h.state.win_w_dp = w as f32 / h.engine.dpi_scale;
                h.state.win_h_dp = hh as f32 / h.engine.dpi_scale;
                h.state.recompute_layout();
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            if let Some(h) = host() {
                let delta = hiword(wparam.0 as isize) as f32;
                let (px, _) = h.state.pointer_dp;
                if h.state.split.show_sidebar && px <= h.state.split.sidebar.right() {
                    h.state.sidebar_scroll_target = (h.state.sidebar_scroll_target - delta * 0.55)
                        .clamp(0.0, h.state.sidebar_max_scroll);
                    h.state.sidebar_scrollbar.notify_scroll();
                } else {
                    h.state.scroll_target = (h.state.scroll_target - delta * 0.65)
                        .clamp(0.0, h.state.max_scroll);
                    h.state.content_scrollbar.notify_scroll();
                }
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if let Some(h) = host() {
                let s = h.engine.dpi_scale;
                let px = loword(lparam.0) as f32 / s;
                let py = hiword(lparam.0) as f32 / s;
                h.state.pointer_dp = (px, py);
                h.state.hovered = h.state.hit_test(px, py);
                if h.state.pointer_down {
                    match h.state.active_drag {
                        t if AppState::slider_index(t).is_some() => {
                            if let Some((_, r)) = h
                                .state
                                .inspector_controls
                                .iter()
                                .find(|(it, _)| *it == t)
                                .copied()
                            {
                                h.state.set_slider_from_x(t, r, px);
                            }
                        }
                        HitTarget::FusionSlider => {
                            let r = h.state.fusion_slider_rect;
                            h.state.set_slider_from_x(HitTarget::FusionSlider, r, px);
                        }
                        HitTarget::ShowcaseSlider => {
                            let r = h.state.showcase_slider_rect;
                            h.state.set_slider_from_x(HitTarget::ShowcaseSlider, r, px);
                        }
                        HitTarget::ContentScrollbar => {
                            let sy = h.state.content_scrollbar.scroll_from_drag(py, h.state.max_scroll);
                            h.state.scroll_target = sy;
                            h.state.scroll_y = sy;
                            h.state.content_scrollbar.notify_scroll();
                        }
                        HitTarget::SidebarScrollbar => {
                            let sy = h.state.sidebar_scrollbar.scroll_from_drag(py, h.state.sidebar_max_scroll);
                            h.state.sidebar_scroll_target = sy;
                            h.state.sidebar_scroll_y = sy;
                            h.state.sidebar_scrollbar.notify_scroll();
                        }
                        _ => {}
                    }
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            if let Some(h) = host() {
                let s = h.engine.dpi_scale;
                let px = loword(lparam.0) as f32 / s;
                let py = hiword(lparam.0) as f32 / s;
                h.state.pointer_dp = (px, py);
                h.state.pointer_down = true;
                unsafe { SetCapture(hwnd); }
                let hit = h.state.hit_test(px, py);
                h.state.active_drag = hit;
                h.state.pressed_target = hit;

                if h.state.show_command_palette && matches!(hit, HitTarget::None) {
                    h.state.show_command_palette = false;
                    return LRESULT(0);
                }
                if h.state.show_context_menu && matches!(hit, HitTarget::None) {
                    h.state.show_context_menu = false;
                    return LRESULT(0);
                }
                if h.state.picker_open && !matches!(hit, HitTarget::PickerOption(_) | HitTarget::PickerTrigger) {
                    h.state.picker_open = false;
                }
                if !matches!(hit, HitTarget::TextField(_) | HitTarget::SearchClear | HitTarget::SecureReveal) {
                    h.state.focused_input = None;
                }

                match hit {
                    HitTarget::TrafficMin => unsafe {
                        let _ = ShowWindow(hwnd, SW_MINIMIZE);
                    },
                    HitTarget::TrafficZoom => {
                        h.state.is_maximized = !h.state.is_maximized;
                        unsafe {
                            let _ = ShowWindow(hwnd, if h.state.is_maximized { SW_MAXIMIZE } else { SW_RESTORE });
                        }
                    }
                    HitTarget::TrafficClose => unsafe { PostQuitMessage(0); },
                    HitTarget::SidebarToggle => h.state.sidebar_open = !h.state.sidebar_open,
                    HitTarget::NavBack => h.state.go_back(),
                    HitTarget::NavForward => h.state.go_forward(),
                    HitTarget::SidebarItem(i) => h.state.select_tab(i),
                    HitTarget::ToolbarSearch | HitTarget::SecondaryAction => {
                        h.state.show_command_palette = !h.state.show_command_palette;
                        h.state.show_context_menu = false;
                    }
                    HitTarget::ToolbarToast => {
                        h.state.show_toast("已同步三端契约 · 纯上下高光 · followSystemAccent = false");
                    }
                    HitTarget::ToolbarInspector => h.state.inspector_open = !h.state.inspector_open,
                    HitTarget::PrimaryAction => {
                        h.state.select_tab(1);
                    }
                    HitTarget::FusionToggle => {
                        h.state.fusion_merged = !h.state.fusion_merged;
                        h.state.fusion_strength = if h.state.fusion_merged { 0.80 } else { 0.0 };
                    }
                    HitTarget::FusionItem(i) => {
                        h.state.fusion_active_idx = i;
                    }
                    HitTarget::FusionSlider => {
                        let r = h.state.fusion_slider_rect;
                        h.state.set_slider_from_x(HitTarget::FusionSlider, r, px);
                    }
                    HitTarget::ShowcaseSlider => {
                        let r = h.state.showcase_slider_rect;
                        h.state.set_slider_from_x(HitTarget::ShowcaseSlider, r, px);
                    }
                    HitTarget::ShowcaseIconBtn(i) => {
                        h.state.showcase_active_icon = i;
                    }
                    HitTarget::ShowcaseToolbarItem(i) => {
                        h.state.showcase_toolbar_active = i;
                    }
                    HitTarget::ShowcaseBtn(i) => {
                        match i {
                            0 => h.state.show_toast("已触发 .buttonStyle(.glass) 按钮"),
                            1 => {
                                let next = (h.state.selected_accent_idx + 1) % ACCENT_PRESETS.len();
                                h.state.apply_accent(next);
                            }
                            2 => h.state.show_toast("已触发常规描边按钮"),
                            _ => h.state.reset_defaults(),
                        }
                    }
                    HitTarget::SegmentedTab(i) => {
                        h.state.segmented_idx = i;
                        match i {
                            0 => {
                                h.state.theme.glass_blur_dp = 4.0;
                                h.state.theme.glass_tint_alpha = 0.24;
                            }
                            1 => {
                                h.state.theme.glass_blur_dp = 2.0;
                                h.state.theme.glass_tint_alpha = 0.12;
                            }
                            _ => {
                                h.state.theme.glass_blur_dp = 8.0;
                                h.state.theme.glass_tint_alpha = 0.34;
                            }
                        }
                    }
                    HitTarget::ThemeLight => {
                        h.state.set_color_mode(ColorMode::Light);
                        apply_dwm_attributes(hwnd, false);
                    }
                    HitTarget::ThemeDark => {
                        h.state.set_color_mode(ColorMode::Dark);
                        apply_dwm_attributes(hwnd, true);
                    }
                    HitTarget::AccentSwatch(i) => h.state.apply_accent(i),
                    target if AppState::slider_index(target).is_some() => {
                        if let Some((_, r)) = h
                            .state
                            .inspector_controls
                            .iter()
                            .find(|(t, _)| *t == target)
                            .copied()
                        {
                            h.state.set_slider_from_x(target, r, px);
                        }
                    }
                    HitTarget::ToggleAutoContrast => {
                        h.state.theme.auto_contrast_foreground = !h.state.theme.auto_contrast_foreground;
                    }
                    HitTarget::ToggleTopPyramid => {
                        h.state.theme.top_blur_pyramid_enabled = !h.state.theme.top_blur_pyramid_enabled;
                    }
                    HitTarget::ToggleAppearsActive => {
                        h.state.theme.appears_active = !h.state.theme.appears_active;
                    }
                    HitTarget::ResetDefaults => h.state.reset_defaults(),
                    HitTarget::DemoSwitch(i) => h.state.demo_switches[i] = !h.state.demo_switches[i],
                    HitTarget::TextField(i) => {
                        h.state.focused_input = Some(i);
                        let tr = h.state.text_field_rects[i];
                        let pad = if i == 1 { 34.0 } else { 12.0 };
                        let inner = glass_core::Rect::new(tr.x + pad, tr.y, (tr.w - pad - 12.0).max(16.0), tr.h);
                        h.state.text_inputs[i].hit_test_click(&h.engine, inner, px, 12.0);
                        let (cx, cy) = h.state.text_inputs[i].last_caret_dp;
                        position_ime_candidate(hwnd, cx, cy, h.engine.dpi_scale);
                    }
                    HitTarget::SearchClear => {
                        h.state.text_inputs[1].clear();
                        h.state.focused_input = Some(1);
                    }
                    HitTarget::SecureReveal => {
                        h.state.text_inputs[2].revealed = !h.state.text_inputs[2].revealed;
                    }
                    HitTarget::StepperMinus => {
                        h.state.stepper_value = (h.state.stepper_value - 1).max(1);
                    }
                    HitTarget::StepperPlus => {
                        h.state.stepper_value = (h.state.stepper_value + 1).min(12);
                    }
                    HitTarget::PickerTrigger => {
                        h.state.picker_open = !h.state.picker_open;
                    }
                    HitTarget::PickerOption(i) => {
                        h.state.picker_selected = i;
                        h.state.picker_open = false;
                        match i {
                            0 => { h.state.theme.glass_blur_dp = 4.0; h.state.theme.glass_tint_alpha = 0.24; }
                            1 => { h.state.theme.glass_blur_dp = 2.0; h.state.theme.glass_tint_alpha = 0.12; }
                            2 => { h.state.theme.glass_blur_dp = 8.0; h.state.theme.glass_tint_alpha = 0.34; }
                            _ => { h.state.theme.glass_blur_dp = 0.0; h.state.theme.glass_tint_alpha = 0.04; }
                        }
                    }
                    HitTarget::ColorPickerSwatch(i) => h.state.apply_accent(i),
                    HitTarget::DisclosureHeader => h.state.disclosure_open = !h.state.disclosure_open,
                    HitTarget::TriggerPopover => h.state.show_popover = !h.state.show_popover,
                    HitTarget::TriggerSheet => {
                        h.state.show_sheet = true;
                        h.state.show_popover = false;
                    }
                    HitTarget::TriggerAlert => {
                        h.state.show_alert = true;
                        h.state.show_popover = false;
                    }
                    HitTarget::SheetCancel | HitTarget::SheetConfirm => {
                        h.state.show_sheet = false;
                    }
                    HitTarget::AlertCancel => {
                        h.state.show_alert = false;
                    }
                    HitTarget::AlertConfirm => {
                        h.state.show_alert = false;
                        h.state.reset_defaults();
                    }
                    HitTarget::ContentScrollbar => {
                        let thumb = h.state.content_scrollbar.last_thumb_rect;
                        if thumb.contains(px, py) {
                            h.state.content_scrollbar.dragging = true;
                            h.state.content_scrollbar.drag_offset_y = py - thumb.y;
                        } else {
                            let page = (h.state.content_scrollbar.last_track_rect.h * 0.85).max(120.0);
                            let dir = if py < thumb.y { -1.0 } else { 1.0 };
                            h.state.scroll_target = (h.state.scroll_target + dir * page).clamp(0.0, h.state.max_scroll);
                        }
                        h.state.content_scrollbar.notify_scroll();
                    }
                    HitTarget::SidebarScrollbar => {
                        let thumb = h.state.sidebar_scrollbar.last_thumb_rect;
                        if thumb.contains(px, py) {
                            h.state.sidebar_scrollbar.dragging = true;
                            h.state.sidebar_scrollbar.drag_offset_y = py - thumb.y;
                        } else {
                            let page = (h.state.sidebar_scrollbar.last_track_rect.h * 0.85).max(100.0);
                            let dir = if py < thumb.y { -1.0 } else { 1.0 };
                            h.state.sidebar_scroll_target = (h.state.sidebar_scroll_target + dir * page).clamp(0.0, h.state.sidebar_max_scroll);
                        }
                        h.state.sidebar_scrollbar.notify_scroll();
                    }
                    HitTarget::ContextMenuItem(i) => execute_context_action(h, i),
                    HitTarget::CommandItem(i) => execute_command_action(h, i, hwnd),
                    HitTarget::ToastAction => h.state.toast_timer = 0.0,
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if let Some(h) = host() {
                h.state.pointer_down = false;
                h.state.active_drag = HitTarget::None;
                h.state.pressed_target = HitTarget::None;
                h.state.content_scrollbar.dragging = false;
                h.state.sidebar_scrollbar.dragging = false;
                unsafe {
                    let _ = ReleaseCapture();
                }
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            if let Some(h) = host() {
                let s = h.engine.dpi_scale;
                let px = loword(lparam.0) as f32 / s;
                let py = hiword(lparam.0) as f32 / s;
                h.state.context_menu_pos = (px, py);
                h.state.show_context_menu = true;
                h.state.show_command_palette = false;
                h.state.recompute_layout();
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if let Some(h) = host() {
                if let Some(fi) = h.state.focused_input {
                    let code = wparam.0 as u32;
                    if code >= 0x20 {
                        if let Some(ch) = char::from_u32(code) {
                            let mut buf = [0u8; 4];
                            h.state.text_inputs[fi].insert_str(ch.encode_utf8(&mut buf));
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_IME_STARTCOMPOSITION => {
            if let Some(h) = host() {
                if let Some(fi) = h.state.focused_input {
                    let (cx, cy) = h.state.text_inputs[fi].last_caret_dp;
                    position_ime_candidate(hwnd, cx, cy, h.engine.dpi_scale);
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_IME_COMPOSITION => {
            if let Some(h) = host() {
                if let Some(fi) = h.state.focused_input {
                    let flags = lparam.0 as u32;
                    if (flags & GCS_RESULTSTR.0) != 0 {
                        if let Some(res) = read_ime_result_str(hwnd) {
                            h.state.text_inputs[fi].commit_ime_result(&res);
                        }
                    }
                    if (flags & GCS_COMPSTR.0) != 0 {
                        let comp = read_ime_comp_str(hwnd);
                        let cur = read_ime_cursor(hwnd);
                        h.state.text_inputs[fi].set_ime_composition(comp, cur);
                    }
                    let (cx, cy) = h.state.text_inputs[fi].last_caret_dp;
                    position_ime_candidate(hwnd, cx, cy, h.engine.dpi_scale);
                }
            }
            LRESULT(0)
        }
        WM_IME_ENDCOMPOSITION => {
            if let Some(h) = host() {
                if let Some(fi) = h.state.focused_input {
                    h.state.text_inputs[fi].clear_ime();
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if let Some(h) = host() {
                let ctrl = unsafe { (GetKeyState(VK_CONTROL.0 as i32) & -32768i16) != 0 };
                let alt = unsafe { (GetKeyState(0x12) & -32768i16) != 0 };
                let shift = unsafe { (GetKeyState(VK_SHIFT.0 as i32) & -32768i16) != 0 };
                let key = wparam.0 as u16;
                if alt && key == VK_LEFT.0 {
                    h.state.go_back();
                } else if alt && key == VK_RIGHT.0 {
                    h.state.go_forward();
                } else if ctrl && key == b'K' as u16 {
                    h.state.show_command_palette = !h.state.show_command_palette;
                    h.state.show_context_menu = false;
                } else if ctrl && key == b'I' as u16 {
                    h.state.inspector_open = !h.state.inspector_open;
                } else if ctrl && key == b'B' as u16 {
                    h.state.sidebar_open = !h.state.sidebar_open;
                } else if key == VK_ESCAPE.0 {
                    h.state.show_command_palette = false;
                    h.state.show_context_menu = false;
                    h.state.show_sheet = false;
                    h.state.show_alert = false;
                    h.state.show_popover = false;
                    h.state.picker_open = false;
                    h.state.focused_input = None;
                } else if let Some(fi) = h.state.focused_input {
                    let inp = &mut h.state.text_inputs[fi];
                    if ctrl && key == b'A' as u16 {
                        inp.select_all();
                    } else if ctrl && key == b'C' as u16 {
                        inp.copy_to_clipboard(hwnd);
                    } else if ctrl && key == b'X' as u16 {
                        inp.cut_to_clipboard(hwnd);
                    } else if ctrl && key == b'V' as u16 {
                        inp.paste_from_clipboard(hwnd);
                    } else if key == VK_BACK.0 {
                        inp.backspace();
                    } else if key == VK_DELETE.0 {
                        inp.delete_forward();
                    } else if key == VK_LEFT.0 {
                        inp.move_left(shift);
                    } else if key == VK_RIGHT.0 {
                        inp.move_right(shift);
                    } else if key == VK_HOME.0 {
                        inp.move_home(shift);
                    } else if key == VK_END.0 {
                        inp.move_end(shift);
                    }
                } else if h.state.show_command_palette && key == VK_DOWN.0 {
                    h.state.command_selected = (h.state.command_selected + 1) % 5;
                } else if h.state.show_command_palette && key == VK_UP.0 {
                    h.state.command_selected = (h.state.command_selected + 4) % 5;
                } else if h.state.show_command_palette && key == VK_RETURN.0 {
                    let sel = h.state.command_selected;
                    execute_command_action(h, sel, hwnd);
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn parse_cli(state: &mut AppState) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    let mut shot_path: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--shot" if i + 1 < args.len() => {
                shot_path = Some(args[i + 1].clone());
                i += 1;
            }
            "--dark" => state.set_color_mode(ColorMode::Dark),
            "--accent" if i + 1 < args.len() => {
                if let Ok(idx) = args[i + 1].parse::<usize>() {
                    state.apply_accent(idx);
                    state.toast_timer = 0.0;
                    state.toast_anim.snap(0.0);
                }
                i += 1;
            }
            "--palette" => {
                state.show_command_palette = true;
                state.palette_anim.snap(1.0);
            }
            "--context-menu" => {
                state.show_context_menu = true;
                state.context_menu_pos = (480.0, 260.0);
                state.menu_anim.snap(1.0);
            }
            "--toast" => {
                state.show_toast("已同步三端契约 · 纯上下高光 · followSystemAccent = false");
                state.toast_anim.snap(1.0);
            }
            "--inactive" => state.theme.appears_active = false,
            "--collapsed" => {
                state.sidebar_open = false;
                state.sidebar_anim.snap(0.0);
                state.recompute_layout();
            }
            "--hover-lights" => {
                state.pointer_dp = (38.0, 26.0);
            }
            "--page" if i + 1 < args.len() => {
                if let Ok(idx) = args[i + 1].parse::<usize>() {
                    state.select_tab(idx);
                    let sr = state.sidebar_rects[state.active_tab];
                    state.sidebar_pill_top.snap(sr.y);
                    state.sidebar_pill_bot.snap(sr.bottom());
                }
                i += 1;
            }
            "--unfused" => {
                state.fusion_merged = false;
                state.fusion_strength = 0.0;
                state.fusion_anim.snap(0.0);
            }
            "--grab-slider" => {
                state.force_grab_preview = true;
                state.showcase_slider_grab.snap(1.0);
            }
            "--scroll" if i + 1 < args.len() => {
                if let Ok(sy) = args[i + 1].parse::<f32>() {
                    state.scroll_y = sy;
                    state.scroll_target = sy;
                }
                i += 1;
            }
            "--popover" => {
                state.show_popover = true;
                state.popover_anim.snap(1.0);
            }
            "--sheet" => {
                state.show_sheet = true;
                state.sheet_anim.snap(1.0);
            }
            "--alert" => {
                state.show_alert = true;
                state.alert_anim.snap(1.0);
            }
            "--picker" => {
                state.picker_open = true;
                state.picker_anim.snap(1.0);
            }
            "--focus-input" => {
                state.focused_input = Some(0);
            }
            "--sidebar-scroll" if i + 1 < args.len() => {
                if let Ok(sy) = args[i + 1].parse::<f32>() {
                    state.sidebar_scroll_y = sy;
                    state.sidebar_scroll_target = sy;
                }
                i += 1;
            }
            "--show-scrollbar" => {
                state.content_scrollbar.snap_visible(false);
                state.sidebar_scrollbar.snap_visible(false);
            }
            "--hover-scrollbar" => {
                state.content_scrollbar.snap_visible(true);
                state.sidebar_scrollbar.snap_visible(true);
            }
            _ => {}
        }
        i += 1;
    }
    shot_path
}

fn main() -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let mut initial_state = AppState::new(1280.0, 800.0);
    let shot_path = parse_cli(&mut initial_state);
    initial_state.is_shot_mode = shot_path.is_some();

    let hinstance = unsafe { GetModuleHandleW(None)? };
    let class_name = w!("GlassUINativeDemoV2");
    let wc = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
        lpfnWndProc: Some(wnd_proc),
        hInstance: hinstance.into(),
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW)? },
        lpszClassName: class_name,
        ..Default::default()
    };
    unsafe { RegisterClassW(&wc); }

    let ex_style = WS_EX_NOREDIRECTIONBITMAP;
    let style = WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU;
    let hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            class_name,
            w!("GlassUI Native · macOS 27 Style Demo"),
            style,
            120,
            70,
            1280,
            800,
            None,
            None,
            Some(hinstance.into()),
            None,
        )?
    };

    apply_dwm_attributes(hwnd, initial_state.is_dark());
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
    }
    let dpi = unsafe { GetDpiForWindow(hwnd) as f32 }.max(96.0);
    let mut rc = RECT::default();
    unsafe { let _ = GetClientRect(hwnd, &mut rc); }
    let width = (rc.right - rc.left).max(1) as u32;
    let height = (rc.bottom - rc.top).max(1) as u32;

    let engine = GlassEngine::new(hwnd, width, height, dpi)?;
    initial_state.win_w_dp = width as f32 / engine.dpi_scale;
    initial_state.win_h_dp = height as f32 / engine.dpi_scale;
    initial_state.recompute_layout();
    let sr = initial_state.sidebar_rects[initial_state.active_tab];
    initial_state.sidebar_pill_top.snap(sr.y);
    initial_state.sidebar_pill_bot.snap(sr.bottom());

    let mut host_box = Box::new(RuntimeHost {
        engine,
        state: initial_state,
        last_frame: Instant::now(),
        shot_path,
    });
    unsafe { HOST_PTR = host_box.as_mut() as *mut RuntimeHost; }

    if !host_box.state.is_shot_mode {
        unsafe { let _ = ShowWindow(hwnd, SW_SHOW); }
    }

    if let Some(path) = host_box.shot_path.clone() {
        scene::render_frame(&host_box.engine, &mut host_box.state);
        scene::render_frame(&host_box.engine, &mut host_box.state);
        host_box.engine.capture_png(&path)?;
        println!("Saved screenshot to {path}");
        unsafe { HOST_PTR = std::ptr::null_mut(); }
        return Ok(());
    }

    let mut msg = MSG::default();
    loop {
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() } {
            if msg.message == WM_QUIT {
                unsafe { HOST_PTR = std::ptr::null_mut(); }
                return Ok(());
            }
            unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let now = Instant::now();
        let dt = (now - host_box.last_frame).as_secs_f32().clamp(0.001, 0.05);
        host_box.last_frame = now;
        host_box.state.step(dt);
        scene::render_frame(&host_box.engine, &mut host_box.state);
    }
}
