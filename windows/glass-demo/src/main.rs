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

use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Instant;

use app::{AppState, HitTarget, ROLE_BLUR_MAX_DP, TOP_BAR_DRAG_H};
use glass_core::{ColorMode, MaskTarget, ACCENT_PRESETS};
use glass_ui::{
    position_ime_candidate, read_ime_comp_str, read_ime_cursor, read_ime_result_str,
    smooth_liquid::{
        self, glass_worker, shutdown_glass_runtime, SidebarLiquid, SmoothGlassPopup,
        WM_SMOOTH_GLASS_FRAME,
    },
    ContextMenuItem, GlassColorPickerPanel, GlassComboBox, GlassContextMenu, GlassDatePicker,
    GlassOverflowMenu, GlassPicker, GlassPopover, GlassSubmenu, GlassTimePicker, GlassTooltip,
    Icon, PopupOutcome, PopupPlacement, ResponsiveToolbarItem, RichMenuItem,
};
use glass_win::GlassEngine;
use windows::core::{w, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMSBT_NONE, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, EnumDisplaySettingsW, GetDC, GetMonitorInfoW, GetPixel, MonitorFromWindow,
    ReleaseDC, ScreenToClient, DEVMODEW, ENUM_CURRENT_SETTINGS, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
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
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetCursorPos,
    GetMessageW, GetWindowRect, IsZoomed, KillTimer, LoadCursorW, PostMessageW, PostQuitMessage,
    RegisterClassW, SetCursor, SetTimer, SetWindowPos, SetWindowsHookExW, ShowWindow,
    TranslateMessage, UnhookWindowsHookEx, WindowFromPoint, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW,
    HHOOK, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP,
    HTTOPLEFT, HTTOPRIGHT, IDC_ARROW, IDC_CROSS, MSG, NCCALCSIZE_PARAMS, SWP_FRAMECHANGED,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOW,
    WH_MOUSE_LL, WM_ACTIVATE, WM_APP, WM_CHAR, WM_DESTROY, WM_DPICHANGED, WM_IME_COMPOSITION,
    WM_IME_ENDCOMPOSITION, WM_IME_STARTCOMPOSITION, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_MOVE, WM_NCCALCSIZE, WM_NCHITTEST,
    WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SETCURSOR, WM_SIZE, WM_TIMER, WNDCLASSW,
    WS_EX_NOREDIRECTIONBITMAP, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
};

#[link(name = "winmm", kind = "raw-dylib")]
extern "system" {
    fn timeBeginPeriod(u_period: u32) -> u32;
    fn timeEndPeriod(u_period: u32) -> u32;
}

/// Detects the active monitor refresh rate (floor 120 Hz) for silky high-refresh animations.
fn query_target_hz() -> u32 {
    let mut dm = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    let ok = unsafe { EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut dm) }.as_bool();
    if ok && dm.dmDisplayFrequency >= 120 {
        dm.dmDisplayFrequency.min(240)
    } else {
        120
    }
}

const MENU_ITEMS: [ContextMenuItem<'static>; 5] = [
    ContextMenuItem {
        icon: Icon::Copy,
        label: "复制主题 JSON",
        shortcut: "Ctrl+C",
        destructive: false,
        divider_before: false,
    },
    ContextMenuItem {
        icon: Icon::Palette,
        label: "切换强调色",
        shortcut: "Ctrl+P",
        destructive: false,
        divider_before: false,
    },
    ContextMenuItem {
        icon: Icon::Sliders,
        label: "打开参数调节",
        shortcut: "Ctrl+I",
        destructive: false,
        divider_before: false,
    },
    ContextMenuItem {
        icon: Icon::SidebarLeft,
        label: "折叠侧边栏",
        shortcut: "Ctrl+B",
        destructive: false,
        divider_before: true,
    },
    ContextMenuItem {
        icon: Icon::Trash,
        label: "重置默认参数",
        shortcut: "Del",
        destructive: true,
        divider_before: false,
    },
];

const PICKER_OPTIONS: [&str; 4] = [
    "标准 Regular (4dp)",
    "极清 Clear (2dp)",
    "弹层 Overlay (8dp)",
    "无玻璃 Identity",
];

const COMBO_OPTIONS: [&str; 4] = [
    "Liquid Glass Regular",
    "Liquid Glass Clear",
    "SwiftUI 27 Toolbar",
    "GlassInspector",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActivePopup {
    ContextMenu,
    MenuButton,
    Picker,
    MenuBar(usize),
    OverflowMenu,
    ComboBox,
    DateCalendar,
    TimePicker,
    Popover,
    ColorPicker,
    Tooltip,
}

struct RuntimeHost {
    engine: GlassEngine,
    state: AppState,
    last_frame: Instant,
    shot_path: Option<String>,
    smooth_menu: Option<SmoothGlassPopup>,
    active_popup: Option<ActivePopup>,
    active_tooltip_text: Option<&'static str>,
    color_picker_drag_slider: Option<usize>,
    last_popup_dismiss: Option<(ActivePopup, Instant)>,
    main_hwnd: HWND,
    sidebar_liquid: SidebarLiquid,
}

fn menu_btn_items(picker_selected: usize) -> [RichMenuItem<'static>; 4] {
    [
        RichMenuItem::item(Icon::Sparkle, "标准玻璃", "⌘1").checked(picker_selected == 0),
        RichMenuItem::item(Icon::Palette, "切换强调色", "⌘P"),
        RichMenuItem::item(Icon::SidebarLeft, "折叠侧边栏", "⌘B").divider_before(true),
        RichMenuItem::item(Icon::Trash, "重置默认", "").destructive(true),
    ]
}

fn menubar_items(
    mi: usize,
    sidebar_open: bool,
    inspector_open: bool,
) -> Vec<RichMenuItem<'static>> {
    match mi {
        0 => vec![
            RichMenuItem::item(Icon::Plus, "新建窗口", "⌘N"),
            RichMenuItem::item(Icon::Copy, "导出参数 JSON", "⌘E"),
            RichMenuItem::item(Icon::Trash, "清空缓存", "")
                .divider_before(true)
                .destructive(true),
        ],
        1 => vec![
            RichMenuItem::item(Icon::Copy, "复制", "⌘C"),
            RichMenuItem::item(Icon::Search, "全局搜索", "⌘K"),
        ],
        2 => vec![
            RichMenuItem::item(Icon::SidebarLeft, "切换侧边栏", "⌘B").checked(sidebar_open),
            RichMenuItem::item(Icon::Sliders, "切换检视面板", "⌘I").checked(inspector_open),
        ],
        _ => vec![
            RichMenuItem::item(Icon::Info, "关于 GlassUI", ""),
            RichMenuItem::item(Icon::Link, "查看三端映射", ""),
        ],
    }
}

fn overflow_items() -> [ResponsiveToolbarItem<'static>; 4] {
    [
        ResponsiveToolbarItem {
            icon: Icon::Search,
            label: "搜索",
            active: false,
            press_scale: 1.0,
            visibility_priority: 30,
            pinned_trailing: false,
        },
        ResponsiveToolbarItem {
            icon: Icon::Share,
            label: "分享",
            active: false,
            press_scale: 1.0,
            visibility_priority: 10,
            pinned_trailing: false,
        },
        ResponsiveToolbarItem {
            icon: Icon::Bookmark,
            label: "收藏",
            active: false,
            press_scale: 1.0,
            visibility_priority: 5,
            pinned_trailing: false,
        },
        ResponsiveToolbarItem {
            icon: Icon::Plus,
            label: "新建",
            active: true,
            press_scale: 1.0,
            visibility_priority: 100,
            pinned_trailing: true,
        },
    ]
}

fn dp_to_screen(hwnd: HWND, scale: f32, x_dp: f32, y_dp: f32) -> POINT {
    let mut pt = POINT {
        x: (x_dp * scale).round() as i32,
        y: (y_dp * scale).round() as i32,
    };
    unsafe {
        let _ = ClientToScreen(hwnd, &mut pt);
    }
    pt
}

fn clear_open_popup_flags(state: &mut AppState) {
    state.show_context_menu = false;
    state.menu_btn_open = false;
    state.picker_open = false;
    state.ext_menubar_open = false;
    state.ext_menubar_active = None;
    state.ext_overflow_open = false;
    state.ext_combo_open = false;
    state.show_calendar = false;
    state.ext_time_open = false;
    state.show_popover = false;
    state.floating_popup_active = false;
}

fn close_floating_popup(h: &mut RuntimeHost) {
    h.active_popup = None;
    h.active_tooltip_text = None;
    h.color_picker_drag_slider = None;
    h.state.mask_picker = None;
    clear_open_popup_flags(&mut h.state);
    if let Some(menu) = h.smooth_menu.as_mut() {
        menu.begin_close();
    }
}

fn was_just_dismissed(h: &mut RuntimeHost, kind: ActivePopup) -> bool {
    if let Some((prev, at)) = h.last_popup_dismiss {
        if prev == kind && at.elapsed() < std::time::Duration::from_millis(220) {
            h.last_popup_dismiss = None;
            return true;
        }
    }
    false
}

/// Opens any menu / picker / calendar / time-picker as an OS-level floating `SmoothGlassPopup`
/// that overflows freely outside the main window and clamps ONLY to desktop `rcWork`.
fn open_floating_popup(h: &mut RuntimeHost, hwnd: HWND, kind: ActivePopup) -> bool {
    if h.state.is_shot_mode || h.smooth_menu.is_none() {
        return false;
    }
    sync_glass_params(h);
    let scale = h.engine.dpi_scale;
    let dpi = h.engine.dpi;
    let is_dark = h.state.is_dark();
    let menu_rad = h
        .state
        .theme
        .corner_radius_for(glass_core::GlassSurfaceRole::ContextMenu)
        .max(0.0);
    let pop_rad = h
        .state
        .theme
        .corner_radius_for(glass_core::GlassSurfaceRole::Popover)
        .max(0.0);

    let (pt, w, h_dp, rad, rects, placement, close_on_item) = match kind {
        ActivePopup::ContextMenu => return false,
        ActivePopup::MenuButton => {
            let anchor = h.state.menu_btn_rect;
            let items = menu_btn_items(h.state.picker_selected);
            let (mh, ir) = GlassSubmenu::measure(178.0, &items);
            (
                dp_to_screen(hwnd, scale, anchor.x, anchor.bottom() + 6.0),
                178.0,
                mh,
                menu_rad,
                ir,
                PopupPlacement::DesktopClamp {
                    anchor_x: 0.0,
                    anchor_y: 0.0,
                },
                true,
            )
        }
        ActivePopup::Picker => {
            let anchor = h.state.picker_trigger_rect;
            let (mw, mh, sel_off, ir) =
                GlassPicker::measure(anchor.w, &PICKER_OPTIONS, h.state.picker_selected);
            (
                dp_to_screen(hwnd, scale, anchor.x, anchor.center_y() - sel_off),
                mw,
                mh,
                menu_rad,
                ir,
                PopupPlacement::DesktopClamp {
                    anchor_x: 0.5,
                    anchor_y: (sel_off / mh.max(1.0)).clamp(0.0, 1.0),
                },
                true,
            )
        }
        ActivePopup::MenuBar(mi) => {
            let Some(anchor) = h.state.ext_menubar_rects.get(mi).copied() else {
                return false;
            };
            let items = menubar_items(mi, h.state.sidebar_open, h.state.inspector_open);
            let (mh, ir) = GlassSubmenu::measure(174.0, &items);
            (
                dp_to_screen(hwnd, scale, anchor.x, anchor.bottom() + 4.0),
                174.0,
                mh,
                menu_rad,
                ir,
                PopupPlacement::DesktopClamp {
                    anchor_x: 0.0,
                    anchor_y: 0.0,
                },
                true,
            )
        }
        ActivePopup::OverflowMenu => {
            let Some(anchor) = h.state.ext_overflow_trigger else {
                return false;
            };
            let (mw, mh, ir) = GlassOverflowMenu::measure(2);
            (
                dp_to_screen(hwnd, scale, anchor.right() - mw, anchor.bottom() + 6.0),
                mw,
                mh,
                menu_rad,
                ir,
                PopupPlacement::DesktopClamp {
                    anchor_x: 1.0,
                    anchor_y: 0.0,
                },
                true,
            )
        }
        ActivePopup::ComboBox => {
            let anchor = h.state.ext_combo_rect;
            let (mh, ir) = GlassComboBox::measure(anchor.w, &COMBO_OPTIONS);
            (
                dp_to_screen(hwnd, scale, anchor.x, anchor.bottom() + 4.0),
                anchor.w,
                mh,
                menu_rad,
                ir,
                PopupPlacement::DesktopClamp {
                    anchor_x: 0.0,
                    anchor_y: 0.0,
                },
                true,
            )
        }
        ActivePopup::DateCalendar => {
            let anchor = h.state.date_picker_rect;
            let (cw, ch, prev_r, next_r, days) =
                GlassDatePicker::measure_calendar(h.state.calendar_year, h.state.calendar_month);
            let mut ir = Vec::with_capacity(2 + days.len());
            ir.push(prev_r);
            ir.push(next_r);
            for (_, dr) in days {
                ir.push(dr);
            }
            (
                dp_to_screen(hwnd, scale, anchor.right() - cw, anchor.bottom() + 6.0),
                cw,
                ch,
                pop_rad,
                ir,
                PopupPlacement::DesktopClamp {
                    anchor_x: 1.0,
                    anchor_y: 0.0,
                },
                false,
            )
        }
        ActivePopup::TimePicker => {
            let anchor = h.state.ext_time_rect;
            let (tw, th, btns) = GlassTimePicker::measure_popover();
            (
                dp_to_screen(
                    hwnd,
                    scale,
                    anchor.center_x() - tw * 0.5,
                    anchor.bottom() + 6.0,
                ),
                tw,
                th,
                pop_rad,
                btns.to_vec(),
                PopupPlacement::DesktopClamp {
                    anchor_x: 0.5,
                    anchor_y: 0.0,
                },
                false,
            )
        }
        ActivePopup::Popover => {
            let anchor = h.state.trigger_popover_rect;
            let (pw, ph) = (248.0, 96.0);
            (
                dp_to_screen(
                    hwnd,
                    scale,
                    anchor.center_x() - pw * 0.5,
                    anchor.y - ph - 10.0,
                ),
                pw,
                ph,
                pop_rad,
                Vec::new(),
                PopupPlacement::DesktopClamp {
                    anchor_x: 0.5,
                    anchor_y: 1.0,
                },
                false,
            )
        }
        ActivePopup::ColorPicker => {
            let Some(mp) = h.state.mask_picker else {
                return false;
            };
            let anchor = h.state.mask_custom_rect(mp.target, mp.dark);
            let pw = GlassColorPickerPanel::WIDTH;
            let ph = GlassColorPickerPanel::HEIGHT;
            let frame = GlassColorPickerPanel::measure();
            let ir = vec![
                frame.close,
                frame.eyedropper,
                frame.sliders[0],
                frame.sliders[1],
                frame.sliders[2],
            ];
            (
                dp_to_screen(hwnd, scale, anchor.right() - pw, anchor.y - ph - 8.0),
                pw,
                ph,
                pop_rad,
                ir,
                PopupPlacement::DesktopClamp {
                    anchor_x: 1.0,
                    anchor_y: 1.0,
                },
                false,
            )
        }
        ActivePopup::Tooltip => return false,
    };

    h.active_tooltip_text = None;
    h.color_picker_drag_slider = None;
    clear_open_popup_flags(&mut h.state);
    let ok = h
        .smooth_menu
        .as_mut()
        .unwrap()
        .show_at_with_placement(
            hwnd,
            pt,
            w,
            h_dp,
            rad,
            rects,
            dpi,
            is_dark,
            placement,
            close_on_item,
        )
        .is_ok();
    if ok {
        h.smooth_menu
            .as_mut()
            .unwrap()
            .set_allow_drag_capture(kind == ActivePopup::ColorPicker);
        h.active_popup = Some(kind);
        h.state.floating_popup_active = true;
        match kind {
            ActivePopup::MenuButton => h.state.menu_btn_open = true,
            ActivePopup::Picker => h.state.picker_open = true,
            ActivePopup::MenuBar(mi) => {
                h.state.ext_menubar_open = true;
                h.state.ext_menubar_active = Some(mi);
            }
            ActivePopup::OverflowMenu => h.state.ext_overflow_open = true,
            ActivePopup::ComboBox => h.state.ext_combo_open = true,
            ActivePopup::DateCalendar => h.state.show_calendar = true,
            ActivePopup::TimePicker => h.state.ext_time_open = true,
            ActivePopup::Popover => h.state.show_popover = true,
            ActivePopup::ColorPicker | ActivePopup::Tooltip | ActivePopup::ContextMenu => {}
        }
    }
    ok
}

fn sync_floating_tooltip(h: &mut RuntimeHost) {
    if h.state.is_shot_mode || h.smooth_menu.is_none() {
        return;
    }
    if matches!(h.active_popup, Some(k) if k != ActivePopup::Tooltip) {
        return;
    }
    let is_dark = h.state.is_dark();
    let tip = if h.state.hover_timer > 0.45
        && !h.state.show_command_palette
        && !h.state.show_sheet
        && !h.state.show_alert
    {
        match h.state.hovered {
            HitTarget::SidebarToggle => Some((
                h.state.sidebar_toggle_rect.center_x(),
                h.state.sidebar_toggle_rect.bottom() + 8.0,
                "折叠 / 展开侧边栏 (Ctrl+B)",
            )),
            HitTarget::ThemeToggle => Some((
                h.state.theme_toggle_rect.center_x(),
                h.state.theme_toggle_rect.bottom() + 8.0,
                if is_dark {
                    "切换浅色模式"
                } else {
                    "切换深色模式"
                },
            )),
            HitTarget::ToolbarSearch => Some((
                h.state.toolbar_rect.x + 19.0,
                h.state.toolbar_rect.bottom() + 8.0,
                "命令面板 (Ctrl+K)",
            )),
            HitTarget::ToolbarInspector => Some((
                h.state.toolbar_rect.right() - 19.0,
                h.state.toolbar_rect.bottom() + 8.0,
                "前往参数调节 (Ctrl+I)",
            )),
            _ => None,
        }
    } else {
        None
    };
    match tip {
        Some((ax, ay, text)) => {
            if h.active_popup == Some(ActivePopup::Tooltip) && h.active_tooltip_text == Some(text) {
                return;
            }
            let (tw, th) = GlassTooltip::measure(text);
            let scale = h.engine.dpi_scale;
            let dpi = h.engine.dpi;
            let pt = dp_to_screen(h.main_hwnd, scale, ax - tw * 0.5, ay);
            let pop_rad = h
                .state
                .theme
                .corner_radius_for(glass_core::GlassSurfaceRole::Popover)
                .min(th * 0.5)
                .max(0.0);
            sync_glass_params(h);
            if h.smooth_menu
                .as_mut()
                .unwrap()
                .show_at_with_placement(
                    h.main_hwnd,
                    pt,
                    tw,
                    th,
                    pop_rad,
                    Vec::new(),
                    dpi,
                    is_dark,
                    PopupPlacement::DesktopClamp {
                        anchor_x: 0.5,
                        anchor_y: 0.0,
                    },
                    false,
                )
                .is_ok()
            {
                h.smooth_menu.as_mut().unwrap().set_passive(true);
                h.active_popup = Some(ActivePopup::Tooltip);
                h.active_tooltip_text = Some(text);
                h.state.floating_popup_active = true;
            }
        }
        None => {
            if h.active_popup == Some(ActivePopup::Tooltip) {
                h.active_popup = None;
                h.active_tooltip_text = None;
                h.state.floating_popup_active = false;
                if let Some(m) = h.smooth_menu.as_mut() {
                    m.hide_immediate();
                }
            }
        }
    }
}

/// Pushes current master tuning parameters to BOTH `GlassEngine` (all in-app glass + sidebar `GpuLens`)
/// and `SmoothGlassPopup` (OS-level out-of-window right-click menu).
fn sync_glass_params(h: &mut RuntimeHost) {
    h.engine.smooth_liquid = h.state.liquid;
    h.engine.apple_edge = h.state.apple_edge;
    h.engine.use_smooth_optics = h.state.use_smooth_optics;
    let is_dark = h.state.is_dark();
    let sb_res = h
        .state
        .theme
        .resolve_role(glass_core::GlassSurfaceRole::Sidebar, is_dark);
    h.engine.sidebar_frost_dp = sb_res.blur_dp;
    let role = match h.active_popup {
        Some(
            ActivePopup::DateCalendar
            | ActivePopup::TimePicker
            | ActivePopup::Popover
            | ActivePopup::ColorPicker
            | ActivePopup::Tooltip,
        ) => glass_core::GlassSurfaceRole::Popover,
        _ => glass_core::GlassSurfaceRole::ContextMenu,
    };
    let menu_res = h.state.theme.resolve_role(role, is_dark);
    if let Some(menu) = h.smooth_menu.as_mut() {
        let mut menu_liq = h.state.liquid;
        menu_liq.frost = menu_res.blur_dp.clamp(0.0, ROLE_BLUR_MAX_DP);
        menu.set_liquid(menu_liq);
        menu.set_tint(menu_res.tint_color);
        menu.set_apple_edge(h.state.apple_edge);
    }
}

/// The library runtime owns monitor capture, slot pinning, lens updates and frame patching.
fn sync_sidebar_liquid(h: &mut RuntimeHost, hwnd: HWND) {
    if h.state.is_shot_mode {
        return;
    }
    let visible = h.state.split.show_sidebar
        && h.state.split.sidebar.w > 2.0
        && h.state.split.sidebar.h > 2.0;
    let mut exclude = vec![hwnd.0 as isize];
    if let Some(menu) = h.smooth_menu.as_ref() {
        exclude.push(menu.hwnd().0 as isize);
    }
    h.sidebar_liquid.sync_window(
        &mut h.engine,
        hwnd,
        h.state.split.sidebar,
        visible,
        h.state.is_dark(),
        exclude,
    );
}

fn tick_smooth_menu(h: &mut RuntimeHost) {
    let mut clicked_item: Option<(ActivePopup, usize)> = None;
    let mut drag_pt: Option<(ActivePopup, f32, f32)> = None;
    let mut released = false;
    let mut dismissed_kind: Option<ActivePopup> = None;
    let mut closed = false;
    if h.smooth_menu.as_ref().map(|m| m.is_open()).unwrap_or(false) {
        let kind = h.active_popup.unwrap_or(ActivePopup::ContextMenu);
        let theme_snap = h.state.theme;
        let is_dark = h.state.is_dark();
        let picker_sel = h.state.picker_selected;
        let combo_sel = h.state.ext_combo_selected;
        let sidebar_open = h.state.sidebar_open;
        let inspector_open = h.state.inspector_open;
        let cal_y = h.state.calendar_year;
        let cal_m = h.state.calendar_month;
        let cal_d = h.state.calendar_day;
        let time_h = h.state.ext_time_hour;
        let time_m = h.state.ext_time_min;
        let tip_txt = h.active_tooltip_text.unwrap_or("");
        let mp_snap = h.state.mask_picker;

        let outcome = {
            let menu = h.smooth_menu.as_mut().unwrap();
            let mut draw_fn = |dc: &windows::Win32::Graphics::Direct2D::ID2D1DeviceContext,
                               factory: &windows::Win32::Graphics::Direct2D::ID2D1Factory1,
                               dwrite: &windows::Win32::Graphics::DirectWrite::IDWriteFactory,
                               menu_rect: glass_core::Rect,
                               hovered: Option<usize>| {
                match kind {
                    ActivePopup::ContextMenu => {
                        GlassContextMenu::draw_items_raw(
                            dc,
                            factory,
                            dwrite,
                            menu_rect,
                            &MENU_ITEMS,
                            hovered,
                            &theme_snap,
                            is_dark,
                        );
                    }
                    ActivePopup::MenuButton => {
                        let items = menu_btn_items(picker_sel);
                        let _ = GlassSubmenu::draw_items_raw(
                            dc,
                            factory,
                            dwrite,
                            menu_rect,
                            &items,
                            hovered,
                            &theme_snap,
                            is_dark,
                        );
                    }
                    ActivePopup::Picker => {
                        GlassPicker::draw_items_raw(
                            dc,
                            factory,
                            dwrite,
                            menu_rect,
                            &PICKER_OPTIONS,
                            picker_sel,
                            hovered,
                            &theme_snap,
                            is_dark,
                        );
                    }
                    ActivePopup::MenuBar(mi) => {
                        let items = menubar_items(mi, sidebar_open, inspector_open);
                        let _ = GlassSubmenu::draw_items_raw(
                            dc,
                            factory,
                            dwrite,
                            menu_rect,
                            &items,
                            hovered,
                            &theme_snap,
                            is_dark,
                        );
                    }
                    ActivePopup::OverflowMenu => {
                        let items = overflow_items();
                        let _ = GlassOverflowMenu::draw_items_raw(
                            dc,
                            factory,
                            dwrite,
                            menu_rect,
                            &items,
                            &[1, 2],
                            hovered,
                            &theme_snap,
                            is_dark,
                        );
                    }
                    ActivePopup::ComboBox => {
                        let _ = GlassComboBox::draw_items_raw(
                            dc,
                            dwrite,
                            menu_rect,
                            &COMBO_OPTIONS,
                            hovered.or(Some(combo_sel)),
                            &theme_snap,
                            is_dark,
                        );
                    }
                    ActivePopup::DateCalendar => {
                        let _ = GlassDatePicker::draw_calendar_raw(
                            dc,
                            factory,
                            dwrite,
                            menu_rect,
                            cal_y,
                            cal_m,
                            cal_d,
                            "",
                            &theme_snap,
                            is_dark,
                        );
                    }
                    ActivePopup::TimePicker => {
                        let _ = GlassTimePicker::draw_popover_raw(
                            dc,
                            factory,
                            dwrite,
                            menu_rect,
                            time_h,
                            time_m,
                            &theme_snap,
                            is_dark,
                        );
                    }
                    ActivePopup::Popover => {
                        GlassPopover::draw_raw(
                            dc,
                            dwrite,
                            menu_rect,
                            "GlassPopover · 锚定气泡",
                            "OS 级浮层液态玻璃气泡，可自由溢出窗口边界，仅避让桌面工作区。",
                            &theme_snap,
                            is_dark,
                        );
                    }
                    ActivePopup::ColorPicker => {
                        if let Some(mp) = mp_snap {
                            let target_label = match mp.target {
                                MaskTarget::Role(role) => role.label(),
                                MaskTarget::TopBlurBar => "顶部模糊栏",
                            };
                            let title = format!(
                                "自定义遮罩色 · {}（{}）",
                                target_label,
                                if mp.dark { "深色" } else { "浅色" }
                            );
                            let _ = GlassColorPickerPanel::draw_raw(
                                dc,
                                factory,
                                dwrite,
                                menu_rect,
                                &title,
                                (mp.h, mp.s, mp.v),
                                mp.eyedropper,
                                hovered == Some(0),
                                hovered == Some(1),
                                &theme_snap,
                                is_dark,
                            );
                        }
                    }
                    ActivePopup::Tooltip => {
                        GlassTooltip::draw_raw(
                            dc,
                            dwrite,
                            menu_rect,
                            tip_txt,
                            &theme_snap,
                            is_dark,
                        );
                    }
                }
            };
            menu.tick(&mut draw_fn)
        };
        match outcome {
            PopupOutcome::Clicked(idx) => clicked_item = Some((kind, idx)),
            PopupOutcome::Drag(lx, ly) => drag_pt = Some((kind, lx, ly)),
            PopupOutcome::Release => released = true,
            PopupOutcome::Dismissed => dismissed_kind = Some(kind),
            PopupOutcome::Closed => closed = true,
            PopupOutcome::Open => {}
        }
    }
    if released {
        h.color_picker_drag_slider = None;
    }
    if let Some((ActivePopup::ColorPicker, lx, _ly)) = drag_pt {
        if let Some(si) = h.color_picker_drag_slider {
            let sr = GlassColorPickerPanel::measure().sliders[si];
            let t = ((lx - sr.x) / sr.w.max(1.0)).clamp(0.0, 1.0);
            h.state.set_mask_picker_channel(si, t);
            sync_glass_params(h);
            if let Some(m) = h.smooth_menu.as_mut() {
                m.mark_overlay_dirty();
            }
        }
    }
    if let Some((kind, idx)) = clicked_item {
        match kind {
            ActivePopup::ContextMenu => {
                h.active_popup = None;
                clear_open_popup_flags(&mut h.state);
                execute_context_action(h, idx);
            }
            ActivePopup::MenuButton => {
                h.active_popup = None;
                clear_open_popup_flags(&mut h.state);
                match idx {
                    0 => h.state.picker_selected = 0,
                    1 => {
                        let next = (h.state.selected_accent_idx + 1) % ACCENT_PRESETS.len();
                        h.state.apply_accent(next);
                    }
                    2 => h.state.sidebar_open = !h.state.sidebar_open,
                    _ => h.state.reset_defaults(),
                }
            }
            ActivePopup::Picker => {
                h.active_popup = None;
                clear_open_popup_flags(&mut h.state);
                h.state.picker_selected = idx.min(3);
            }
            ActivePopup::MenuBar(mi) => {
                h.active_popup = None;
                clear_open_popup_flags(&mut h.state);
                match (mi, idx) {
                    (2, 0) => h.state.sidebar_open = !h.state.sidebar_open,
                    (2, 1) => h.state.inspector_open = !h.state.inspector_open,
                    (3, 1) => h.state.select_tab(3),
                    _ => h.state.show_toast("已执行菜单栏命令"),
                }
            }
            ActivePopup::OverflowMenu => {
                h.active_popup = None;
                clear_open_popup_flags(&mut h.state);
                let orig = [1usize, 2].get(idx).copied().unwrap_or(1);
                h.state.show_toast(if orig == 1 {
                    "已触发溢出项「分享」"
                } else {
                    "已触发溢出项「收藏」"
                });
            }
            ActivePopup::ComboBox => {
                h.active_popup = None;
                clear_open_popup_flags(&mut h.state);
                h.state.ext_combo_selected = idx.min(3);
            }
            ActivePopup::DateCalendar => {
                if idx == 0 || idx == 1 {
                    let (ny, nm) = if idx == 0 {
                        glass_core::CalendarMath::prev_month(
                            h.state.calendar_year,
                            h.state.calendar_month,
                        )
                    } else {
                        glass_core::CalendarMath::next_month(
                            h.state.calendar_year,
                            h.state.calendar_month,
                        )
                    };
                    h.state.calendar_year = ny;
                    h.state.calendar_month = nm;
                    let max_d = glass_core::CalendarMath::days_in_month(ny, nm);
                    h.state.calendar_day = h.state.calendar_day.min(max_d);
                    let (_, _, prev_r, next_r, days) = GlassDatePicker::measure_calendar(ny, nm);
                    let mut ir = Vec::with_capacity(2 + days.len());
                    ir.push(prev_r);
                    ir.push(next_r);
                    for (_, dr) in days {
                        ir.push(dr);
                    }
                    if let Some(menu) = h.smooth_menu.as_mut() {
                        menu.set_item_rects_local_dp(ir);
                        menu.mark_overlay_dirty();
                    }
                } else {
                    h.state.calendar_day = (idx - 1) as u32;
                    close_floating_popup(h);
                }
            }
            ActivePopup::TimePicker => {
                match idx {
                    0 => h.state.ext_time_hour = (h.state.ext_time_hour + 1) % 24,
                    1 => h.state.ext_time_hour = (h.state.ext_time_hour + 23) % 24,
                    2 => h.state.ext_time_min = (h.state.ext_time_min + 5) % 60,
                    _ => h.state.ext_time_min = (h.state.ext_time_min + 55) % 60,
                }
                if let Some(menu) = h.smooth_menu.as_mut() {
                    menu.mark_overlay_dirty();
                }
            }
            ActivePopup::ColorPicker => match idx {
                0 => close_floating_popup(h),
                1 => {
                    let on = !h.state.mask_picker.map(|m| m.eyedropper).unwrap_or(false);
                    if let Some(mp) = h.state.mask_picker.as_mut() {
                        mp.eyedropper = on;
                    }
                    set_eyedropper(h.main_hwnd, on);
                    if let Some(m) = h.smooth_menu.as_mut() {
                        m.mark_overlay_dirty();
                    }
                }
                2..=4 => {
                    h.color_picker_drag_slider = Some(idx - 2);
                }
                _ => {}
            },
            ActivePopup::Popover | ActivePopup::Tooltip => {}
        }
    }
    if let Some(kind) = dismissed_kind {
        h.last_popup_dismiss = Some((kind, Instant::now()));
        h.active_popup = None;
        h.active_tooltip_text = None;
        h.color_picker_drag_slider = None;
        h.state.mask_picker = None;
        clear_open_popup_flags(&mut h.state);
    } else if closed {
        h.active_popup = None;
        h.active_tooltip_text = None;
        h.color_picker_drag_slider = None;
        clear_open_popup_flags(&mut h.state);
    }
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
        2 => h.state.select_tab(4),
        3 => h.state.sidebar_open = !h.state.sidebar_open,
        4 => h.state.reset_defaults(),
        _ => {}
    }
}

fn execute_command_action(h: &mut RuntimeHost, idx: usize, hwnd: HWND) {
    h.state.show_command_palette = false;
    match idx {
        0 => {
            let next = if h.state.is_dark() {
                ColorMode::Light
            } else {
                ColorMode::Dark
            };
            h.state.set_color_mode(next);
            apply_dwm_attributes(hwnd, h.state.is_dark());
        }
        1 => {
            let next = (h.state.selected_accent_idx + 1) % ACCENT_PRESETS.len();
            h.state.apply_accent(next);
        }
        2 => h.state.select_tab(1),
        3 => h.state.select_tab(4),
        4 => h.state.sidebar_open = !h.state.sidebar_open,
        _ => {}
    }
}

/// Samples the screen pixel under the cursor for the eyedropper and returns `0xRRGGBB`.
fn sample_screen_hex() -> Option<u32> {
    unsafe {
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let hdc = GetDC(None);
        if hdc.is_invalid() {
            return None;
        }
        let c = GetPixel(hdc, pt.x, pt.y);
        let _ = ReleaseDC(None, hdc);
        if c.0 == u32::MAX {
            return None;
        }
        let c = c.0;
        Some(((c & 0xFF) << 16) | (((c >> 8) & 0xFF) << 8) | ((c >> 16) & 0xFF))
    }
}

/// Custom message posted by the low-level mouse hook: `wparam` 0 = hover sample, 1 = commit, 2 = cancel.
const WM_EYEDROP_MSG: u32 = WM_APP + 0x21;
static EYEDROP_HWND: AtomicIsize = AtomicIsize::new(0);
static EYEDROP_HOOK: AtomicIsize = AtomicIsize::new(0);

/// Low-level mouse hook active only while the eyedropper is armed: streams cursor moves for live
/// preview and swallows clicks outside our window (picking a color without activating whatever
/// window is underneath). Clicks inside our window pass through so the picker stays interactive.
unsafe extern "system" fn eyedrop_mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let raw = EYEDROP_HWND.load(Ordering::Relaxed);
        if raw != 0 {
            let hwnd = HWND(raw as *mut core::ffi::c_void);
            let msg = wparam.0 as u32;
            let over_self = if matches!(msg, WM_LBUTTONDOWN | WM_RBUTTONDOWN) {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                WindowFromPoint(pt) == hwnd
            } else {
                false
            };
            if !over_self {
                let action = match msg {
                    WM_MOUSEMOVE => Some(0usize),
                    WM_LBUTTONDOWN => Some(1),
                    WM_RBUTTONDOWN => Some(2),
                    WM_LBUTTONUP | WM_RBUTTONUP => Some(usize::MAX),
                    _ => None,
                };
                if let Some(a) = action {
                    if a != usize::MAX {
                        let _ = PostMessageW(Some(hwnd), WM_EYEDROP_MSG, WPARAM(a), LPARAM(0));
                    }
                    return LRESULT(1);
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// Arms / disarms the global eyedropper (installs the low-level mouse hook while armed).
fn set_eyedropper(hwnd: HWND, on: bool) {
    unsafe {
        if on {
            EYEDROP_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
            if EYEDROP_HOOK.load(Ordering::Relaxed) == 0 {
                if let Ok(module) = GetModuleHandleW(None) {
                    if let Ok(hook) = SetWindowsHookExW(
                        WH_MOUSE_LL,
                        Some(eyedrop_mouse_hook),
                        Some(module.into()),
                        0,
                    ) {
                        EYEDROP_HOOK.store(hook.0 as isize, Ordering::Relaxed);
                    }
                }
            }
        } else {
            EYEDROP_HWND.store(0, Ordering::Relaxed);
            let hook = EYEDROP_HOOK.swap(0, Ordering::Relaxed);
            if hook != 0 {
                let _ = UnhookWindowsHookEx(HHOOK(hook as *mut core::ffi::c_void));
            }
        }
    }
}

/// Handles a left-button press on the client area. Shared by `WM_LBUTTONDOWN` and
/// `WM_LBUTTONDBLCLK` so fast repeated clicks (steppers, toggles, list rows, ...) are never
/// swallowed by `CS_DBLCLKS` turning the second press into a double-click message.
fn handle_left_press(h: &mut RuntimeHost, hwnd: HWND, lparam: LPARAM) -> LRESULT {
    let s = h.engine.dpi_scale;
    let px = loword(lparam.0) as f32 / s;
    let py = hiword(lparam.0) as f32 / s;
    let hit = h.state.hit_test(px, py);

    // Any click inside the window other than the eyedropper toggle itself disarms the eyedropper
    // and proceeds as a normal click.
    if h.state.mask_picker.map(|m| m.eyedropper).unwrap_or(false)
        && hit != HitTarget::ColorPickerEyedropper
    {
        set_eyedropper(hwnd, false);
    }

    h.state.pointer_dp = (px, py);
    h.state.pointer_down = true;
    unsafe {
        SetCapture(hwnd);
    }
    h.state.active_drag = hit;
    h.state.begin_press(hit);

    if h.state.mask_picker.is_some() && matches!(hit, HitTarget::None) {
        h.state.mask_picker = None;
        return LRESULT(0);
    }
    if h.state.show_command_palette && matches!(hit, HitTarget::None) {
        h.state.show_command_palette = false;
        return LRESULT(0);
    }
    if h.state.show_context_menu && matches!(hit, HitTarget::None) {
        h.state.show_context_menu = false;
        return LRESULT(0);
    }
    if h.state.picker_open && !matches!(hit, HitTarget::PickerOption(_) | HitTarget::PickerTrigger)
    {
        h.state.picker_open = false;
    }
    if h.state.show_popover
        && hit != HitTarget::TriggerPopover
        && !h.state.popover_rect.contains(px, py)
    {
        h.state.show_popover = false;
    }
    if h.state.show_calendar
        && !matches!(
            hit,
            HitTarget::TriggerDateCalendar
                | HitTarget::CalendarPrevMonth
                | HitTarget::CalendarNextMonth
                | HitTarget::CalendarDay(_)
        )
    {
        h.state.show_calendar = false;
    }
    if h.state.ext_time_open
        && !matches!(
            hit,
            HitTarget::ExtTimeTrigger
                | HitTarget::ExtTimeHourUp
                | HitTarget::ExtTimeHourDn
                | HitTarget::ExtTimeMinUp
                | HitTarget::ExtTimeMinDn
        )
    {
        h.state.ext_time_open = false;
    }
    if h.state.ext_overflow_open
        && !matches!(
            hit,
            HitTarget::ExtOverflowToggle | HitTarget::ExtOverflowItem(_)
        )
    {
        h.state.ext_overflow_open = false;
    }
    if h.state.ext_combo_open
        && !matches!(
            hit,
            HitTarget::ExtComboToggle | HitTarget::ExtComboOption(_)
        )
    {
        h.state.ext_combo_open = false;
    }
    if h.state.menu_btn_open
        && !matches!(
            hit,
            HitTarget::MenuBtnTrigger | HitTarget::MenuBtnDropdownItem(_)
        )
    {
        h.state.menu_btn_open = false;
    }
    if h.state.ext_menubar_open
        && !matches!(
            hit,
            HitTarget::ExtMenuBarItem(_) | HitTarget::ExtMenuBarDropdownItem(_)
        )
    {
        h.state.ext_menubar_open = false;
        h.state.ext_menubar_active = None;
    }
    if !matches!(
        hit,
        HitTarget::TextField(_) | HitTarget::SearchClear | HitTarget::SecureReveal
    ) {
        h.state.focused_input = None;
    }

    match hit {
        HitTarget::TrafficMin => unsafe {
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
        },
        HitTarget::TrafficZoom => {
            h.state.is_maximized = !h.state.is_maximized;
            unsafe {
                let _ = ShowWindow(
                    hwnd,
                    if h.state.is_maximized {
                        SW_MAXIMIZE
                    } else {
                        SW_RESTORE
                    },
                );
            }
        }
        HitTarget::TrafficClose => unsafe {
            PostQuitMessage(0);
        },
        HitTarget::SidebarToggle => h.state.sidebar_open = !h.state.sidebar_open,
        HitTarget::ThemeToggle => {
            let next = if h.state.is_dark() {
                ColorMode::Light
            } else {
                ColorMode::Dark
            };
            h.state.set_color_mode(next);
            apply_dwm_attributes(hwnd, h.state.is_dark());
        }
        HitTarget::NavBack => h.state.go_back(),
        HitTarget::NavForward => h.state.go_forward(),
        HitTarget::SidebarItem(i) => h.state.select_tab(i),
        HitTarget::ToolbarSearch | HitTarget::SecondaryAction => {
            h.state.show_command_palette = !h.state.show_command_palette;
            h.state.show_context_menu = false;
        }
        HitTarget::ToolbarToast => {
            h.state
                .show_toast("已同步三端契约 · 纯上下高光 · followSystemAccent = false");
        }
        HitTarget::ToolbarInspector => h.state.select_tab(4),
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
            h.state.set_fusion_slider_from_x(r, px);
        }
        HitTarget::ShowcaseSlider => {
            let r = h.state.showcase_slider_rect;
            h.state.set_showcase_slider_from_x(r, px);
        }
        HitTarget::ShowcaseIconBtn(i) => {
            h.state.showcase_active_icon = i;
        }
        HitTarget::ShowcaseToolbarItem(i) => {
            h.state.showcase_toolbar_active = i;
        }
        HitTarget::ShowcaseBtn(i) => match i {
            0 => h.state.show_toast("已触发 .buttonStyle(.glass) 按钮"),
            1 => {
                let next = (h.state.selected_accent_idx + 1) % ACCENT_PRESETS.len();
                h.state.apply_accent(next);
            }
            2 => h.state.show_toast("已触发常规描边按钮"),
            _ => h.state.reset_defaults(),
        },
        HitTarget::SegmentedTab(i) => h.state.segmented_idx = i,
        HitTarget::ThemeLight => {
            h.state.set_color_mode(ColorMode::Light);
            apply_dwm_attributes(hwnd, false);
        }
        HitTarget::ThemeDark => {
            h.state.set_color_mode(ColorMode::Dark);
            apply_dwm_attributes(hwnd, true);
        }
        HitTarget::AccentSwatch(i) => h.state.apply_accent(i),
        HitTarget::DemoSwitch(i) => h.state.demo_switches[i] = !h.state.demo_switches[i],
        HitTarget::CheckboxItem(i) => h.state.checkbox_states[i] = !h.state.checkbox_states[i],
        HitTarget::RadioItem(i) => h.state.radio_selected = i,
        HitTarget::ChipItem(i) => h.state.chip_active = i,
        HitTarget::DemoTabItem(i) => {
            // Press aims the lens at this slot (the spring glides it over while it swells);
            // the actual selection is committed on release (`WM_LBUTTONUP`).
            h.state.demo_tab_press_at(i);
        }
        HitTarget::MaskColorCustom(target, dark) => {
            h.state.open_mask_picker(target, dark);
            let _ = open_floating_popup(h, hwnd, ActivePopup::ColorPicker);
        }
        HitTarget::ColorPickerClose => h.state.mask_picker = None,
        HitTarget::ColorPickerEyedropper => {
            let on = !h.state.mask_picker.map(|m| m.eyedropper).unwrap_or(false);
            if let Some(mp) = h.state.mask_picker.as_mut() {
                mp.eyedropper = on;
            }
            set_eyedropper(hwnd, on);
        }
        HitTarget::ColorPickerSlider(_) | HitTarget::ColorPickerPanel => {}
        HitTarget::ListRowItem(i) => h.state.selected_list_row = i,
        HitTarget::TextField(i) => {
            h.state.focused_input = Some(i);
            if i < 3 {
                let tr = h.state.text_field_rects[i];
                let pad = if i == 1 { 34.0 } else { 12.0 };
                let inner =
                    glass_core::Rect::new(tr.x + pad, tr.y, (tr.w - pad - 12.0).max(16.0), tr.h);
                h.state.text_inputs[i].hit_test_click(&h.engine, inner, px, 12.0);
                let (cx, cy) = h.state.text_inputs[i].last_caret_dp;
                position_ime_candidate(hwnd, cx, cy, h.engine.dpi_scale);
            }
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
            if h.active_popup == Some(ActivePopup::Picker) {
                close_floating_popup(h);
            } else if was_just_dismissed(h, ActivePopup::Picker) {
                // Already dismissed by the same click edge.
            } else if !open_floating_popup(h, hwnd, ActivePopup::Picker) {
                h.state.picker_open = !h.state.picker_open;
            }
        }
        HitTarget::PickerOption(i) => {
            h.state.picker_selected = i;
            h.state.picker_open = false;
        }
        HitTarget::ColorPickerSwatch(i) => h.state.apply_accent(i),
        HitTarget::DisclosureHeader => h.state.disclosure.toggle(),
        HitTarget::TriggerPopover => {
            if h.active_popup == Some(ActivePopup::Popover) {
                close_floating_popup(h);
            } else if was_just_dismissed(h, ActivePopup::Popover) {
            } else if !open_floating_popup(h, hwnd, ActivePopup::Popover) {
                h.state.show_popover = !h.state.show_popover;
            }
        }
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
                h.state.scroll_target =
                    (h.state.scroll_target + dir * page).clamp(0.0, h.state.max_scroll);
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
                h.state.sidebar_scroll_target = (h.state.sidebar_scroll_target + dir * page)
                    .clamp(0.0, h.state.sidebar_max_scroll);
            }
            h.state.sidebar_scrollbar.notify_scroll();
        }
        HitTarget::ContextMenuItem(i) => execute_context_action(h, i),
        HitTarget::CommandItem(i) => execute_command_action(h, i, hwnd),
        HitTarget::ToastAction => h.state.toast_timer = 0.0,
        HitTarget::TuningSlider(idx) => {
            let r = h.state.tuning_slider_rects[idx];
            h.state.set_tuning_slider_from_x(idx, r, px);
            sync_glass_params(h);
        }
        HitTarget::TopBlurSlider(idx) => {
            let r = h.state.top_blur_slider_rects[idx];
            h.state.set_top_blur_slider_from_x(idx, r, px);
        }
        HitTarget::TuningPreset(idx) => {
            h.state.apply_tuning_preset(idx);
            sync_glass_params(h);
        }
        HitTarget::TuningToggle(idx) => {
            match idx {
                0 => {
                    h.state.theme.reduce_transparency = !h.state.theme.reduce_transparency;
                    let c = h.state.theme.glass_clarity;
                    h.state.theme.set_glass_clarity(c);
                }
                1 => {
                    h.state.theme.auto_contrast_foreground = !h.state.theme.auto_contrast_foreground
                }
                2 => {
                    h.state.theme.top_blur_pyramid_enabled = !h.state.theme.top_blur_pyramid_enabled
                }
                _ => h.state.theme.appears_active = !h.state.theme.appears_active,
            }
            sync_glass_params(h);
        }
        HitTarget::TuningGlobalClarity => {
            let r = h.state.tuning_clarity_rect;
            let t = ((px - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
            h.state.theme.set_glass_clarity(t);
            sync_glass_params(h);
        }
        HitTarget::TuningRoleTab(i) => {
            h.state.selected_tuning_role = i.min(glass_core::GlassSurfaceRole::COUNT - 1);
        }
        HitTarget::TuningRoleSlider(idx) => {
            let r = h.state.tuning_role_slider_rects[idx];
            let role_idx = h.state.selected_tuning_role;
            h.state.set_role_slider_from_x(role_idx, idx, r, px);
            sync_glass_params(h);
        }
        HitTarget::TuningRoleLightColor(i) => {
            let role = h.state.selected_role();
            h.state.set_mask_color(MaskTarget::Role(role), i, false);
            sync_glass_params(h);
        }
        HitTarget::TuningRoleDarkColor(i) => {
            let role = h.state.selected_role();
            h.state.set_mask_color(MaskTarget::Role(role), i, true);
            sync_glass_params(h);
        }
        HitTarget::TopBlurLightColor(i) => h.state.set_mask_color(MaskTarget::TopBlurBar, i, false),
        HitTarget::TopBlurDarkColor(i) => h.state.set_mask_color(MaskTarget::TopBlurBar, i, true),
        HitTarget::TuningExportSpecs => {
            println!("{}", h.state.theme.to_role_specs_rust());
            println!("{}", h.state.theme.to_contract_json());
            h.state.show_toast("参数已导出到控制台，确认后即可锁定");
        }
        HitTarget::TriggerConfirmDialog => {
            h.state.show_confirm_dialog = true;
            h.state.show_popover = false;
        }
        HitTarget::TriggerDateCalendar => {
            if h.active_popup == Some(ActivePopup::DateCalendar) {
                close_floating_popup(h);
            } else if was_just_dismissed(h, ActivePopup::DateCalendar) {
            } else if !open_floating_popup(h, hwnd, ActivePopup::DateCalendar) {
                h.state.show_calendar = !h.state.show_calendar;
            }
        }
        HitTarget::CalendarPrevMonth => {
            let (ny, nm) =
                glass_core::CalendarMath::prev_month(h.state.calendar_year, h.state.calendar_month);
            h.state.calendar_year = ny;
            h.state.calendar_month = nm;
            let max_d = glass_core::CalendarMath::days_in_month(ny, nm);
            h.state.calendar_day = h.state.calendar_day.min(max_d);
        }
        HitTarget::CalendarNextMonth => {
            let (ny, nm) =
                glass_core::CalendarMath::next_month(h.state.calendar_year, h.state.calendar_month);
            h.state.calendar_year = ny;
            h.state.calendar_month = nm;
            let max_d = glass_core::CalendarMath::days_in_month(ny, nm);
            h.state.calendar_day = h.state.calendar_day.min(max_d);
        }
        HitTarget::CalendarDay(d) => {
            h.state.calendar_day = d;
            h.state.show_calendar = false;
        }
        HitTarget::ExtRangeSlider => {
            let r = h.state.ext_range_rect;
            let t = ((px - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
            if (t - h.state.ext_range_lo).abs() <= (t - h.state.ext_range_hi).abs() {
                h.state.ext_range_active_thumb = 0;
                h.state.ext_range_lo = t.min(h.state.ext_range_hi - 0.04).max(0.0);
            } else {
                h.state.ext_range_active_thumb = 1;
                h.state.ext_range_hi = t.max(h.state.ext_range_lo + 0.04).min(1.0);
            }
        }
        HitTarget::ExtTickSlider => {
            let r = h.state.ext_tick_rect;
            let t = ((px - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
            h.state.ext_tick_idx = (t * 4.0).round() as usize;
        }
        HitTarget::ExtNumberPrev => {
            h.state.ext_number_val = (h.state.ext_number_val - 1).max(10);
            h.state.ext_number_offset.value = -0.65;
        }
        HitTarget::ExtNumberNext => {
            h.state.ext_number_val = (h.state.ext_number_val + 1).min(48);
            h.state.ext_number_offset.value = 0.65;
        }
        HitTarget::ExtTimeTrigger => {
            if h.active_popup == Some(ActivePopup::TimePicker) {
                close_floating_popup(h);
            } else if was_just_dismissed(h, ActivePopup::TimePicker) {
            } else if !open_floating_popup(h, hwnd, ActivePopup::TimePicker) {
                h.state.ext_time_open = !h.state.ext_time_open;
            }
        }
        HitTarget::ExtTimeHourUp => h.state.ext_time_hour = (h.state.ext_time_hour + 1) % 24,
        HitTarget::ExtTimeHourDn => h.state.ext_time_hour = (h.state.ext_time_hour + 23) % 24,
        HitTarget::ExtTimeMinUp => h.state.ext_time_min = (h.state.ext_time_min + 5) % 60,
        HitTarget::ExtTimeMinDn => h.state.ext_time_min = (h.state.ext_time_min + 55) % 60,
        HitTarget::ExtRatingStar(s) => {
            h.state.ext_rating = s;
            let idx = s.saturating_sub(1).min(4) as usize;
            h.state.ext_rating_scales[idx].value = 1.38;
        }
        HitTarget::ExtPaginationPrev => h.state.ext_page = h.state.ext_page.saturating_sub(1),
        HitTarget::ExtPaginationNext => h.state.ext_page = (h.state.ext_page + 1).min(4),
        HitTarget::ExtPaginationPage(p) => h.state.ext_page = p.min(4),
        HitTarget::ExtAccordionHeader(i) => {
            h.state.ext_accordion_open = if h.state.ext_accordion_open == Some(i) {
                None
            } else {
                Some(i)
            };
        }
        HitTarget::ExtOverflowToggle => {
            if h.active_popup == Some(ActivePopup::OverflowMenu) {
                close_floating_popup(h);
            } else if was_just_dismissed(h, ActivePopup::OverflowMenu) {
            } else if !open_floating_popup(h, hwnd, ActivePopup::OverflowMenu) {
                h.state.ext_overflow_open = !h.state.ext_overflow_open;
            }
        }
        HitTarget::ExtInspectorToggle => h.state.inspector_open = !h.state.inspector_open,
        HitTarget::ExtInspectorClose => h.state.inspector_open = false,
        HitTarget::ExtCopyAction => {
            h.state.ext_copy_confirmed = 1.6;
            h.state.show_toast("已复制示例内容");
        }
        HitTarget::ExtSwipeToggle => h.state.ext_swipe_open = !h.state.ext_swipe_open,
        HitTarget::ExtSwipeAction(i) => {
            h.state.ext_swipe_open = false;
            h.state.show_toast(if i == 0 {
                "已点击「删除」操作"
            } else {
                "已点击「置顶」操作"
            });
        }
        HitTarget::ExtTokenRemove(i) => {
            if i < h.state.ext_tokens.len() {
                h.state.ext_tokens.remove(i);
            }
        }
        HitTarget::ExtTokenAdd => {
            let pool = ["SwiftUI 27", "Liquid", "Rust", "D3D11", "Windows"];
            if let Some(next) = pool.iter().find(|&&t| !h.state.ext_tokens.contains(&t)) {
                h.state.ext_tokens.push(next);
            }
        }
        HitTarget::ExtComboToggle => {
            if h.active_popup == Some(ActivePopup::ComboBox) {
                close_floating_popup(h);
            } else if was_just_dismissed(h, ActivePopup::ComboBox) {
            } else if !open_floating_popup(h, hwnd, ActivePopup::ComboBox) {
                h.state.ext_combo_open = !h.state.ext_combo_open;
            }
        }
        HitTarget::ExtComboOption(i) => {
            h.state.ext_combo_selected = i.min(3);
            h.state.ext_combo_open = false;
        }
        HitTarget::ExtOverflowItem(orig) => {
            h.state.ext_overflow_open = false;
            h.state.show_toast(if orig == 1 {
                "已触发溢出项「分享」"
            } else {
                "已触发溢出项「收藏」"
            });
        }
        HitTarget::ExtRespToolbarItem(orig) => {
            if orig == 0 {
                h.state.show_command_palette = true;
            } else {
                h.state.show_toast("已触发响应式工具栏「新建」");
            }
        }
        HitTarget::ExtMenuBarItem(i) => {
            if h.active_popup == Some(ActivePopup::MenuBar(i)) {
                close_floating_popup(h);
            } else if was_just_dismissed(h, ActivePopup::MenuBar(i)) {
            } else if !open_floating_popup(h, hwnd, ActivePopup::MenuBar(i)) {
                if h.state.ext_menubar_open && h.state.ext_menubar_active == Some(i) {
                    h.state.ext_menubar_open = false;
                    h.state.ext_menubar_active = None;
                } else {
                    h.state.ext_menubar_active = Some(i);
                    h.state.ext_menubar_open = true;
                }
            }
        }
        HitTarget::ExtMenuBarDropdownItem(i) => {
            let menu = h.state.ext_menubar_active.unwrap_or(0);
            h.state.ext_menubar_open = false;
            h.state.ext_menubar_active = None;
            match (menu, i) {
                (2, 0) => h.state.sidebar_open = !h.state.sidebar_open,
                (2, 1) => h.state.inspector_open = !h.state.inspector_open,
                (3, 1) => h.state.select_tab(3),
                _ => h.state.show_toast("已执行菜单栏命令"),
            }
        }
        HitTarget::ExtReorderItem(i) => {
            h.state.ext_reorder_drag = Some(i);
            h.state.ext_reorder_insert = Some(i);
        }
        HitTarget::ExtDropZone => h
            .state
            .show_toast("已触发文件拖拽区（支持接入 WM_DROPFILES）"),
        HitTarget::ExtHelpBtn => h
            .state
            .show_toast("帮助：拖动滑块或点击控件体验实时玻璃与阻尼"),
        HitTarget::MenuBtnTrigger => {
            if h.active_popup == Some(ActivePopup::MenuButton) {
                close_floating_popup(h);
            } else if was_just_dismissed(h, ActivePopup::MenuButton) {
            } else if !open_floating_popup(h, hwnd, ActivePopup::MenuButton) {
                h.state.menu_btn_open = !h.state.menu_btn_open;
            }
        }
        HitTarget::MenuBtnDropdownItem(i) => {
            h.state.menu_btn_open = false;
            match i {
                0 => h.state.picker_selected = 0,
                1 => {
                    let next = (h.state.selected_accent_idx + 1) % ACCENT_PRESETS.len();
                    h.state.apply_accent(next);
                }
                2 => h.state.sidebar_open = !h.state.sidebar_open,
                _ => h.state.reset_defaults(),
            }
        }
        HitTarget::BreadcrumbItem(i) => match i {
            0 => h.state.select_tab(0),
            1 => h.state.select_tab(3),
            _ => {}
        },
        HitTarget::TableHeader(col) => {
            h.state.table_sort = match h.state.table_sort {
                Some((c, asc)) if c == col => Some((col, !asc)),
                _ => Some((col, true)),
            };
        }
        HitTarget::TableRow(ri) => {
            if let Some(pos) = h.state.table_selected_rows.iter().position(|&r| r == ri) {
                h.state.table_selected_rows.remove(pos);
            } else {
                h.state.table_selected_rows.push(ri);
            }
        }
        HitTarget::TreeRowItem(i) => {
            if i == 0 {
                h.state.tree_expanded = !h.state.tree_expanded;
            }
            h.state.tree_selected = Some(i);
        }
        HitTarget::DocsLink => h.state.select_tab(3),
        HitTarget::ConfirmDialogCancel => {
            h.state.show_confirm_dialog = false;
        }
        HitTarget::ConfirmDialogAction(i) => {
            h.state.show_confirm_dialog = false;
            if i == 0 {
                println!("{}", h.state.theme.to_role_specs_rust());
                h.state.show_toast("已导出当前分角色参数至控制台");
            } else {
                h.state.reset_defaults();
            }
        }
        _ => {}
    }
    LRESULT(0)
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
                if dy < TOP_BAR_DRAG_H
                    && matches!(h.state.hit_test(dx, dy), HitTarget::None)
                    && !h.state.show_command_palette
                {
                    return LRESULT(HTCAPTION as isize);
                }
            }
            LRESULT(HTCLIENT as isize)
        }
        WM_LBUTTONDBLCLK => {
            // Title-bar double click toggles maximize; anywhere else a fast second click is a normal press
            // (CS_DBLCLKS turns the 2nd WM_LBUTTONDOWN into WM_LBUTTONDBLCLK — it must not be swallowed).
            if let Some(h) = host() {
                let s = h.engine.dpi_scale;
                let dy = hiword(lparam.0) as f32 / s;
                if dy < TOP_BAR_DRAG_H
                    && matches!(
                        h.state.hit_test(loword(lparam.0) as f32 / s, dy),
                        HitTarget::None
                    )
                {
                    h.state.is_maximized = !h.state.is_maximized;
                    unsafe {
                        let _ = ShowWindow(
                            hwnd,
                            if h.state.is_maximized {
                                SW_MAXIMIZE
                            } else {
                                SW_RESTORE
                            },
                        );
                    }
                    return LRESULT(0);
                }
            }
            // Anywhere else a fast second click is a normal press.
            if let Some(h) = host() {
                return handle_left_press(h, hwnd, lparam);
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if let Some(h) = host() {
                let active = (wparam.0 & 0xFFFF) != 0;
                let other_hwnd = lparam.0;
                let is_own_popup = h
                    .smooth_menu
                    .as_ref()
                    .map(|m| other_hwnd != 0 && m.hwnd().0 as isize == other_hwnd)
                    .unwrap_or(false);
                // Ignore spurious deactivation notices caused by our own no-activate floating popups.
                if active || !is_own_popup {
                    h.state.theme.appears_active = active;
                }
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
                    h.state.scroll_target =
                        (h.state.scroll_target - delta * 0.65).clamp(0.0, h.state.max_scroll);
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
                        HitTarget::DemoTabItem(_) => {
                            h.state.demo_tab_drag_to(px);
                            h.state.pressed_target =
                                HitTarget::DemoTabItem(h.state.demo_tab_nearest());
                        }
                        HitTarget::ColorPickerSlider(idx) => {
                            let r = h.state.mask_picker_slider_rects[idx];
                            let t = ((px - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
                            h.state.set_mask_picker_channel(idx, t);
                            sync_glass_params(h);
                        }
                        HitTarget::FusionSlider => {
                            let r = h.state.fusion_slider_rect;
                            h.state.set_fusion_slider_from_x(r, px);
                        }
                        HitTarget::ShowcaseSlider => {
                            let r = h.state.showcase_slider_rect;
                            h.state.set_showcase_slider_from_x(r, px);
                        }
                        HitTarget::ExtRangeSlider => {
                            let r = h.state.ext_range_rect;
                            let t = ((px - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
                            if h.state.ext_range_active_thumb == 0 {
                                h.state.ext_range_lo = t.min(h.state.ext_range_hi - 0.04).max(0.0);
                            } else {
                                h.state.ext_range_hi = t.max(h.state.ext_range_lo + 0.04).min(1.0);
                            }
                        }
                        HitTarget::ExtTickSlider => {
                            let r = h.state.ext_tick_rect;
                            let t = ((px - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
                            h.state.ext_tick_idx = (t * 4.0).round() as usize;
                        }
                        HitTarget::ExtReorderItem(_) => {
                            if let Some(pos) = h
                                .state
                                .ext_reorder_rects
                                .iter()
                                .position(|r| py <= r.center_y())
                            {
                                h.state.ext_reorder_insert = Some(pos);
                            } else {
                                h.state.ext_reorder_insert = Some(h.state.ext_reorder_items.len());
                            }
                        }
                        HitTarget::TuningGlobalClarity => {
                            let r = h.state.tuning_clarity_rect;
                            let t = ((px - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
                            h.state.theme.set_glass_clarity(t);
                            sync_glass_params(h);
                        }
                        HitTarget::TuningRoleSlider(idx) => {
                            let r = h.state.tuning_role_slider_rects[idx];
                            let role_idx = h.state.selected_tuning_role;
                            h.state.set_role_slider_from_x(role_idx, idx, r, px);
                            sync_glass_params(h);
                        }
                        HitTarget::TuningSlider(idx) => {
                            let r = h.state.tuning_slider_rects[idx];
                            h.state.set_tuning_slider_from_x(idx, r, px);
                            sync_glass_params(h);
                        }
                        HitTarget::TopBlurSlider(idx) => {
                            let r = h.state.top_blur_slider_rects[idx];
                            h.state.set_top_blur_slider_from_x(idx, r, px);
                        }
                        HitTarget::ContentScrollbar => {
                            let sy = h
                                .state
                                .content_scrollbar
                                .scroll_from_drag(py, h.state.max_scroll);
                            h.state.scroll_target = sy;
                            h.state.scroll_y = sy;
                            h.state.content_scrollbar.notify_scroll();
                        }
                        HitTarget::SidebarScrollbar => {
                            let sy = h
                                .state
                                .sidebar_scrollbar
                                .scroll_from_drag(py, h.state.sidebar_max_scroll);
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
                return handle_left_press(h, hwnd, lparam);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if let Some(h) = host() {
                if let HitTarget::DemoTabItem(_) = h.state.active_drag {
                    // Release commits the tab nearest to the lens's final position; the lens
                    // then springs onto it while shrinking back into the resting selection pill.
                    h.state.demo_tab_release();
                }
                if let (Some(from), Some(to_raw)) = (
                    h.state.ext_reorder_drag.take(),
                    h.state.ext_reorder_insert.take(),
                ) {
                    let len = h.state.ext_reorder_items.len();
                    if from < len {
                        let item = h.state.ext_reorder_items.remove(from);
                        let mut dst = to_raw.min(len);
                        if dst > from {
                            dst -= 1;
                        }
                        dst = dst.min(h.state.ext_reorder_items.len());
                        h.state.ext_reorder_items.insert(dst, item);
                    }
                }
                h.state.pointer_down = false;
                h.state.active_drag = HitTarget::None;
                h.state.end_press();
                h.state.content_scrollbar.dragging = false;
                h.state.sidebar_scrollbar.dragging = false;
                unsafe {
                    let _ = ReleaseCapture();
                }
            }
            LRESULT(0)
        }
        WM_EYEDROP_MSG => {
            if let Some(h) = host() {
                let action = wparam.0 as usize;
                if h.state.mask_picker.map(|m| m.eyedropper).unwrap_or(false) {
                    if action == 2 {
                        if let Some(mp) = h.state.mask_picker.as_mut() {
                            mp.eyedropper = false;
                        }
                        set_eyedropper(hwnd, false);
                    } else if let Some(hex) = sample_screen_hex() {
                        h.state.set_mask_picker_hex(hex);
                        sync_glass_params(h);
                        if action == 1 {
                            if let Some(mp) = h.state.mask_picker.as_mut() {
                                mp.eyedropper = false;
                            }
                            set_eyedropper(hwnd, false);
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_SETCURSOR => {
            if let Some(h) = host() {
                if h.state.mask_picker.map(|m| m.eyedropper).unwrap_or(false) {
                    unsafe {
                        if let Ok(cur) = LoadCursorW(None, IDC_CROSS) {
                            SetCursor(Some(cur));
                        }
                    }
                    return LRESULT(1);
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_MOVE => {
            if let Some(h) = host() {
                // Zero main-window redraw! Updates ONLY the independent `Smooth-U` `GpuLens` swapchain!
                sync_sidebar_liquid(h, hwnd);
            }
            LRESULT(0)
        }
        WM_SMOOTH_GLASS_FRAME => {
            if let Some(h) = host() {
                let frame = h.sidebar_liquid.handle_frame(&mut h.engine);
                if frame.became_ready {
                    sync_sidebar_liquid(h, hwnd);
                    scene::render_frame(&mut h.engine, &mut h.state);
                }
                if let Some(menu) = h.smooth_menu.as_mut() {
                    if !frame.other.is_empty() {
                        menu.patch_pieces(&frame.other);
                    }
                }
                tick_smooth_menu(h);
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            if let Some(h) = host() {
                // Right click cancels the eyedropper / closes the custom color picker first.
                if h.state.mask_picker.map(|m| m.eyedropper).unwrap_or(false) {
                    if let Some(mp) = h.state.mask_picker.as_mut() {
                        mp.eyedropper = false;
                    }
                    set_eyedropper(hwnd, false);
                    return LRESULT(0);
                }
                if h.state.mask_picker.is_some() {
                    h.state.mask_picker = None;
                    return LRESULT(0);
                }
                h.state.show_command_palette = false;
                let client_x = loword(lparam.0) as i32;
                let client_y = hiword(lparam.0) as i32;
                let mut opened_floating = false;
                if !h.state.is_shot_mode {
                    sync_glass_params(h);
                    let menu_rad = h
                        .state
                        .theme
                        .corner_radius_for(glass_core::GlassSurfaceRole::ContextMenu)
                        .max(0.0);
                    if let Some(menu) = h.smooth_menu.as_mut() {
                        let mut pt = POINT {
                            x: client_x,
                            y: client_y,
                        };
                        unsafe {
                            let _ = ClientToScreen(hwnd, &mut pt);
                        }
                        let (menu_h, item_rects) = GlassContextMenu::measure(212.0, &MENU_ITEMS);
                        match menu.show_at(
                            hwnd,
                            pt,
                            212.0,
                            menu_h,
                            menu_rad,
                            item_rects,
                            h.engine.dpi,
                            h.state.is_dark(),
                        ) {
                            Ok(()) => {
                                clear_open_popup_flags(&mut h.state);
                                h.active_popup = Some(ActivePopup::ContextMenu);
                                h.state.floating_popup_active = true;
                                opened_floating = true;
                            }
                            Err(e) => {
                                eprintln!("SmoothGlassPopup::show_at failed: {e:?}");
                            }
                        }
                    }
                }
                if !opened_floating {
                    let s = h.engine.dpi_scale;
                    h.state.context_menu_pos = (client_x as f32 / s, client_y as f32 / s);
                    h.state.show_context_menu = true;
                    h.state.recompute_layout();
                }
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if let Some(h) = host() {
                let now = Instant::now();
                let dt = (now - h.last_frame).as_secs_f32().clamp(0.0005, 0.05);
                h.last_frame = now;
                h.state.step(dt);
                sync_glass_params(h);
                sync_sidebar_liquid(h, hwnd);
                sync_floating_tooltip(h);
                tick_smooth_menu(h);
                scene::render_frame(&mut h.engine, &mut h.state);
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
                            let inp = if fi < 3 {
                                &mut h.state.text_inputs[fi]
                            } else {
                                &mut h.state.editor_input
                            };
                            inp.insert_str(ch.encode_utf8(&mut buf));
                        }
                    } else if code == 0x0D && fi == 3 {
                        h.state.editor_input.insert_newline();
                    }
                }
            }
            LRESULT(0)
        }
        WM_IME_STARTCOMPOSITION => {
            if let Some(h) = host() {
                if let Some(fi) = h.state.focused_input {
                    let inp = if fi < 3 {
                        &h.state.text_inputs[fi]
                    } else {
                        &h.state.editor_input
                    };
                    let (cx, cy) = inp.last_caret_dp;
                    position_ime_candidate(hwnd, cx, cy, h.engine.dpi_scale);
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_IME_COMPOSITION => {
            if let Some(h) = host() {
                if let Some(fi) = h.state.focused_input {
                    let flags = lparam.0 as u32;
                    let inp = if fi < 3 {
                        &mut h.state.text_inputs[fi]
                    } else {
                        &mut h.state.editor_input
                    };
                    if (flags & GCS_RESULTSTR.0) != 0 {
                        if let Some(res) = read_ime_result_str(hwnd) {
                            inp.commit_ime_result(&res);
                        }
                    }
                    if (flags & GCS_COMPSTR.0) != 0 {
                        let comp = read_ime_comp_str(hwnd);
                        let cur = read_ime_cursor(hwnd);
                        inp.set_ime_composition(comp, cur);
                    }
                    let (cx, cy) = inp.last_caret_dp;
                    position_ime_candidate(hwnd, cx, cy, h.engine.dpi_scale);
                }
            }
            LRESULT(0)
        }
        WM_IME_ENDCOMPOSITION => {
            if let Some(h) = host() {
                if let Some(fi) = h.state.focused_input {
                    let inp = if fi < 3 {
                        &mut h.state.text_inputs[fi]
                    } else {
                        &mut h.state.editor_input
                    };
                    inp.clear_ime();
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
                    let eyedrop = h.state.mask_picker.map(|m| m.eyedropper).unwrap_or(false);
                    if eyedrop {
                        if let Some(mp) = h.state.mask_picker.as_mut() {
                            mp.eyedropper = false;
                        }
                        set_eyedropper(hwnd, false);
                    } else if h.state.mask_picker.is_some() {
                        h.state.mask_picker = None;
                    }
                    h.state.show_command_palette = false;
                    close_floating_popup(h);
                    h.state.show_sheet = false;
                    h.state.show_alert = false;
                    h.state.show_popover = false;
                    h.state.picker_open = false;
                    h.state.focused_input = None;
                } else if let Some(fi) = h.state.focused_input {
                    let inp = if fi < 3 {
                        &mut h.state.text_inputs[fi]
                    } else {
                        &mut h.state.editor_input
                    };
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
                    } else if key == VK_UP.0 {
                        inp.move_up(shift);
                    } else if key == VK_DOWN.0 {
                        inp.move_down(shift);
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
            set_eyedropper(hwnd, false);
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn parse_hex(s: &str) -> Option<u32> {
    u32::from_str_radix(s.trim_start_matches('#'), 16)
        .ok()
        .map(|h| h & 0xFFFFFF)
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
            "--picker-idx" if i + 1 < args.len() => {
                if let Ok(pi) = args[i + 1].parse::<usize>() {
                    state.picker_selected = pi.min(3);
                }
                i += 1;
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
            "--clarity" if i + 1 < args.len() => {
                if let Ok(c) = args[i + 1].parse::<f32>() {
                    state.theme.set_glass_clarity(c);
                    state.liquid.frost = state.theme.glass_blur_dp;
                }
                i += 1;
            }
            "--mask-light" if i + 1 < args.len() => {
                if let Some(hex) = parse_hex(&args[i + 1]) {
                    state
                        .theme
                        .role_specs
                        .iter_mut()
                        .for_each(|s| s.tint_rgb_light = hex);
                }
                i += 1;
            }
            "--mask-dark" if i + 1 < args.len() => {
                if let Some(hex) = parse_hex(&args[i + 1]) {
                    state
                        .theme
                        .role_specs
                        .iter_mut()
                        .for_each(|s| s.tint_rgb_dark = hex);
                }
                i += 1;
            }
            "--reduce-transparency" => {
                state.theme.reduce_transparency = true;
                let c = state.theme.glass_clarity;
                state.theme.set_glass_clarity(c);
                state.tuning_toggle_anim[0].snap(1.0);
            }
            "--confirm-dialog" => {
                state.show_confirm_dialog = true;
                state.confirm_anim.snap(1.0);
            }
            "--calendar" => {
                state.show_calendar = true;
                state.calendar_anim.snap(1.0);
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
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    // Isolated Magnification capture subprocess entrypoint (verbatim Smooth-U!).
    if std::env::args().nth(1).as_deref() == Some("--glass-worker") {
        let _ = glass_worker();
        return Ok(());
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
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
    unsafe {
        RegisterClassW(&wc);
    }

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
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    let width = (rc.right - rc.left).max(1) as u32;
    let height = (rc.bottom - rc.top).max(1) as u32;

    let engine = GlassEngine::new(hwnd, width, height, dpi)?;
    initial_state.win_w_dp = width as f32 / engine.dpi_scale;
    initial_state.win_h_dp = height as f32 / engine.dpi_scale;
    initial_state.recompute_layout();
    let sr = initial_state.sidebar_rects[initial_state.active_tab];
    initial_state.sidebar_pill_top.snap(sr.y);
    initial_state.sidebar_pill_bot.snap(sr.bottom());

    let smooth_menu = if !initial_state.is_shot_mode {
        match SmoothGlassPopup::new(dpi) {
            Ok(m) => Some(m),
            Err(e) => {
                eprintln!("SmoothGlassPopup::new failed: {e:?}");
                None
            }
        }
    } else {
        None
    };

    let mut host_box = Box::new(RuntimeHost {
        engine,
        state: initial_state,
        last_frame: Instant::now(),
        shot_path,
        smooth_menu,
        active_popup: None,
        active_tooltip_text: None,
        color_picker_drag_slider: None,
        last_popup_dismiss: None,
        main_hwnd: hwnd,
        sidebar_liquid: SidebarLiquid::new(),
    });
    sync_glass_params(&mut host_box);
    unsafe {
        HOST_PTR = host_box.as_mut() as *mut RuntimeHost;
    }

    if !host_box.state.is_shot_mode {
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        smooth_liquid::glass_soon();
        sync_sidebar_liquid(&mut host_box, hwnd);
    }

    if let Some(path) = host_box.shot_path.clone() {
        scene::render_frame(&mut host_box.engine, &mut host_box.state);
        scene::render_frame(&mut host_box.engine, &mut host_box.state);
        host_box.engine.capture_png(&path)?;
        println!("Saved screenshot to {path}");
        unsafe {
            HOST_PTR = std::ptr::null_mut();
        }
        let RuntimeHost {
            ref mut engine,
            ref mut sidebar_liquid,
            ref mut smooth_menu,
            ..
        } = *host_box;
        shutdown_glass_runtime(engine, sidebar_liquid, smooth_menu.take());
        drop(host_box);
        return Ok(());
    }

    // Unlock native high refresh rate (floor 120 Hz) via 1ms multimedia timer + GetMessageW!
    let target_hz = query_target_hz();
    let timer_ms = (1000 / target_hz).max(4);
    unsafe {
        timeBeginPeriod(1);
        let _ = SetTimer(Some(hwnd), 1, timer_ms, None);
    }
    let mut msg = MSG::default();
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = KillTimer(Some(hwnd), 1);
        timeEndPeriod(1);
        HOST_PTR = std::ptr::null_mut();
    }
    // Library-enforced order: stop_glass() -> drop popup/sidebar lens -> LiquidGpu::close().
    let RuntimeHost {
        ref mut engine,
        ref mut sidebar_liquid,
        ref mut smooth_menu,
        ..
    } = *host_box;
    shutdown_glass_runtime(engine, sidebar_liquid, smooth_menu.take());
    drop(host_box);
    Ok(())
}
