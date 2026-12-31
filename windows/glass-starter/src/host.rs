//! Win32 + DirectComposition 宿主模板：窗口、DWM、DPI/resize、帧定时器、消息循环与输入转发。
//!
//! 业务代码在 app.rs；本文件不包含页面布局或组件绘制。

use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Instant;

use glass_core::Rect;
use glass_ui::smooth_liquid::{SidebarLiquid, WM_SMOOTH_GLASS_FRAME};
use glass_win::GlassEngine;
use windows::core::{w, Result};
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMSBT_NONE, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, ScreenToClient, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, VK_CONTROL, VK_ESCAPE, VK_RETURN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW, GetWindowRect,
    IsZoomed, KillTimer, LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassW, SetTimer,
    ShowWindow, TranslateMessage, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, HTBOTTOM, HTBOTTOMLEFT,
    HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, IDC_ARROW,
    MINMAXINFO, MSG, NCCALCSIZE_PARAMS, SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, WM_ACTIVATE, WM_CHAR, WM_CLOSE, WM_DESTROY,
    WM_DPICHANGED, WM_GETMINMAXINFO, WM_IME_COMPOSITION, WM_IME_ENDCOMPOSITION,
    WM_IME_STARTCOMPOSITION, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_MOVE, WM_NCCALCSIZE, WM_NCHITTEST, WM_SIZE, WM_TIMER, WNDCLASSW, WS_EX_NOREDIRECTIONBITMAP,
    WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
};

use crate::app::{self, AppState, HostAction};

const TIMER_ID: usize = 1;
const FRAME_TIMER_MS: u32 = 8;

/// 窗口过程通过这个静态指针访问宿主状态（单 UI 线程、先 install 后跑消息循环）。
static HOST: AtomicIsize = AtomicIsize::new(0);

pub struct Host {
    pub engine: GlassEngine,
    pub app: AppState,
    pub sidebar_liquid: SidebarLiquid,
    pub shot: Option<String>,
    pub last_frame: Instant,
}

pub fn install_host(host: &mut Host) {
    HOST.store(host as *mut Host as isize, Ordering::Release);
}

pub fn uninstall_host() {
    HOST.store(0, Ordering::Release);
}

fn host<'a>() -> Option<&'a mut Host> {
    let ptr = HOST.load(Ordering::Acquire) as *mut Host;
    if ptr.is_null() {
        None
    } else {
        unsafe { ptr.as_mut() }
    }
}

fn loword(l: isize) -> i16 {
    (l & 0xFFFF) as i16
}
fn hiword(l: isize) -> i16 {
    ((l >> 16) & 0xFFFF) as i16
}

fn client_dp(h: &Host, lparam: LPARAM) -> (f32, f32) {
    let s = h.engine.dpi_scale;
    (loword(lparam.0) as f32 / s, hiword(lparam.0) as f32 / s)
}

/// 创建无边框（保留 WS_THICKFRAME 以便系统缩放/贴靠）的 DComp 窗口。
pub fn create_window(hinstance: HMODULE, dark: bool) -> Result<HWND> {
    let class_name = w!("GlassUIStarterHost");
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
    let scale = unsafe { GetDpiForSystem() as f32 }.max(96.0) / 96.0;
    let width = (app::DEFAULT_WIN_W * scale).round() as i32;
    let height = (app::DEFAULT_WIN_H * scale).round() as i32;
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP,
            class_name,
            w!("GlassUI Starter · 任务清单"),
            WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU,
            100,
            60,
            width,
            height,
            None,
            None,
            Some(hinstance.into()),
            None,
        )?
    };
    apply_dwm_attributes(hwnd, dark);
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
    }
    Ok(hwnd)
}

/// DWM 圆角 + 沉浸式深色标题栏 + 关闭系统 Acrylic 底（自绘玻璃不叠加系统模糊）。
pub fn apply_dwm_attributes(hwnd: HWND, is_dark: bool) {
    unsafe {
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
        let backdrop = DWMSBT_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const _ as *const _,
            std::mem::size_of_val(&backdrop) as u32,
        );
    }
}

fn sync_engine_size(h: &mut Host, hwnd: HWND, explicit_dpi: Option<f32>) {
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    let w = (rc.right - rc.left).max(1) as u32;
    let hh = (rc.bottom - rc.top).max(1) as u32;
    let dpi = explicit_dpi
        .unwrap_or_else(|| unsafe { GetDpiForWindow(hwnd) as f32 })
        .max(96.0);
    if let Err(e) = h.engine.resize(w, hh, dpi) {
        eprintln!("GlassEngine::resize failed: {e:?}");
    }
    h.app.input.dpi_scale = h.engine.dpi_scale;
    h.app.set_viewport(
        w as f32 / h.engine.dpi_scale,
        hh as f32 / h.engine.dpi_scale,
    );
}

/// 同步独立侧栏透镜（仅在运行模式；截图模式保持实底）。
pub fn sync_sidebar_liquid(h: &mut Host, hwnd: HWND) {
    if h.shot.is_some() {
        return;
    }
    let (_, win_h) = h.app.viewport();
    let sidebar = Rect::new(0.0, 0.0, app::SIDEBAR_W * h.app.sidebar_fraction(), win_h);
    let visible = h.app.sidebar_open && sidebar.w > 2.0;
    h.sidebar_liquid.sync_window(
        &mut h.engine,
        hwnd,
        sidebar,
        visible,
        h.app.dark,
        vec![hwnd.0 as isize],
    );
}

/// 画一帧并同步 IME 候选窗位置（焦点输入框的 caret 在绘制时被更新）。
pub fn render_now(h: &mut Host, hwnd: HWND) {
    h.app.render(&mut h.engine);
    if h.app.input.has_focus() {
        h.app.input.sync_candidate(hwnd, &h.app.new_task);
    }
}

/// 画一帧但不 present（截图模式：随后由 `capture_after_present` 先暂存再提交）。
pub fn render_without_present(h: &mut Host, hwnd: HWND) {
    h.app.render_without_present(&mut h.engine);
    if h.app.input.has_focus() {
        h.app.input.sync_candidate(hwnd, &h.app.new_task);
    }
}

fn tick(h: &mut Host, hwnd: HWND) {
    let now = Instant::now();
    let dt = (now - h.last_frame).as_secs_f32().clamp(0.0005, 0.05);
    h.last_frame = now;
    if h.app.step(dt) {
        sync_sidebar_liquid(h, hwnd);
        render_now(h, hwnd);
    }
}

fn apply_action(hwnd: HWND, h: &mut Host, action: Option<HostAction>) {
    match action {
        Some(HostAction::Close) => unsafe {
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        },
        Some(HostAction::Minimize) => unsafe {
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
        },
        Some(HostAction::Maximize) => unsafe {
            let _ = ShowWindow(
                hwnd,
                if IsZoomed(hwnd).as_bool() {
                    SW_RESTORE
                } else {
                    SW_MAXIMIZE
                },
            );
        },
        None => {}
    }
    apply_dwm_attributes(hwnd, h.app.dark); // 主题切换后同步 DWM 深色属性
}

fn key_down(vk: u16) -> bool {
    unsafe { (GetKeyState(vk as i32) & -32768i16) != 0 }
}

/// 运行模式消息循环：SetTimer 驱动帧步进，GetMessageW 等待消息。
pub fn run_message_loop(hwnd: HWND) {
    let mut msg = MSG::default();
    unsafe {
        let _ = SetTimer(Some(hwnd), TIMER_ID, FRAME_TIMER_MS, None);
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = KillTimer(Some(hwnd), TIMER_ID);
    }
}

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE => {
            // 去掉系统非客户区顶部条，同时保留 WS_THICKFRAME 的缩放、贴靠与 DWM 圆角。
            if wparam.0 != 0 && unsafe { IsZoomed(hwnd).as_bool() } {
                unsafe {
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
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            unsafe {
                let mmi = &mut *(lparam.0 as *mut MINMAXINFO);
                let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
                mmi.ptMinTrackSize.x = (app::MIN_WIN_W * scale).round() as i32;
                mmi.ptMinTrackSize.y = (app::MIN_WIN_H * scale).round() as i32;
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
            let (left, right) = (pt.x < wr.left + border, pt.x >= wr.right - border);
            let (top, bottom) = (pt.y < wr.top + border, pt.y >= wr.bottom - border);
            if top && left {
                return LRESULT(HTTOPLEFT as isize);
            }
            if top && right {
                return LRESULT(HTTOPRIGHT as isize);
            }
            if bottom && left {
                return LRESULT(HTBOTTOMLEFT as isize);
            }
            if bottom && right {
                return LRESULT(HTBOTTOMRIGHT as isize);
            }
            if left {
                return LRESULT(HTLEFT as isize);
            }
            if right {
                return LRESULT(HTRIGHT as isize);
            }
            if top {
                return LRESULT(HTTOP as isize);
            }
            if bottom {
                return LRESULT(HTBOTTOM as isize);
            }
            unsafe {
                let _ = ScreenToClient(hwnd, &mut pt);
            }
            if let Some(h) = host() {
                let s = h.engine.dpi_scale;
                let (dx, dy) = (pt.x as f32 / s, pt.y as f32 / s);
                if dy < app::HEADER_H && !h.app.modal_visible() && h.app.hit_test(dx, dy).is_none()
                {
                    return LRESULT(HTCAPTION as isize);
                }
            }
            LRESULT(HTCLIENT as isize)
        }
        WM_SIZE => {
            if let Some(h) = host() {
                sync_engine_size(h, hwnd, None);
                h.app.mark_dirty();
                sync_sidebar_liquid(h, hwnd);
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            if let Some(h) = host() {
                let dpi = (wparam.0 & 0xFFFF) as f32;
                sync_engine_size(h, hwnd, Some(dpi));
                h.app.mark_dirty();
                sync_sidebar_liquid(h, hwnd);
            }
            LRESULT(0)
        }
        WM_MOVE => {
            if let Some(h) = host() {
                sync_sidebar_liquid(h, hwnd);
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if let Some(h) = host() {
                h.app.set_active((wparam.0 & 0xFFFF) != 0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            if let Some(h) = host() {
                let (x, y) = client_dp(h, lparam);
                h.app.pointer_down(x, y);
                unsafe {
                    let _ = SetCapture(hwnd);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if let Some(h) = host() {
                let (x, y) = client_dp(h, lparam);
                h.app.pointer_move(x, y);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            // WM_MOUSEWHEEL 的 lParam 是屏幕坐标（不是客户区），先转客户区再换算成 dp；
            // wParam 高 16 位是有符号滚轮增量（一格 = 120），除以 120 得到“格数”。
            if let Some(h) = host() {
                let delta = ((wparam.0 >> 16) as i16) as f32 / 120.0;
                let mut pt = POINT {
                    x: loword(lparam.0) as i32,
                    y: hiword(lparam.0) as i32,
                };
                unsafe {
                    let _ = ScreenToClient(hwnd, &mut pt);
                }
                let s = h.engine.dpi_scale;
                h.app.on_wheel(pt.x as f32 / s, pt.y as f32 / s, delta);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if let Some(h) = host() {
                let (x, y) = client_dp(h, lparam);
                let action = h.app.pointer_up(x, y);
                apply_action(hwnd, h, action);
            }
            unsafe {
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if let Some(h) = host() {
                tick(h, hwnd);
            }
            LRESULT(0)
        }
        WM_SMOOTH_GLASS_FRAME => {
            if let Some(h) = host() {
                let frame = h.sidebar_liquid.handle_frame(&mut h.engine);
                if frame.became_ready {
                    sync_sidebar_liquid(h, hwnd);
                    render_now(h, hwnd);
                }
                // frame.other 属于独立浮窗（SmoothGlassPopup）；模板不包含浮窗，直接忽略。
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if let Some(h) = host() {
                if h.app.input.has_focus() {
                    if let Some(ch) = char::from_u32(wparam.0 as u32) {
                        if h.app.input.handle_char(&mut h.app.new_task, ch, false) {
                            h.app.mark_dirty();
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if let Some(h) = host() {
                let key = wparam.0 as u16;
                let ctrl = key_down(VK_CONTROL.0);
                let shift = key_down(VK_SHIFT.0);
                if key == VK_ESCAPE.0 {
                    h.app.escape();
                } else if ctrl && key == b'B' as u16 {
                    h.app.toggle_sidebar();
                } else if h.app.input.has_focus() {
                    if key == VK_RETURN.0 && !ctrl {
                        h.app.submit_task();
                    } else {
                        let handled_ctrl = ctrl
                            && char::from_u32(key as u32)
                                .map(|ch| {
                                    h.app.input.handle_ctrl_key(&mut h.app.new_task, hwnd, ch)
                                })
                                .unwrap_or(false);
                        if handled_ctrl {
                            h.app.mark_dirty();
                        } else if let Some(ik) = app::input_key_from_vk(key) {
                            if h.app.input.handle_key(
                                &mut h.app.new_task,
                                hwnd,
                                ik,
                                ctrl,
                                shift,
                                false,
                            ) {
                                h.app.mark_dirty();
                            }
                        }
                    }
                }
                apply_dwm_attributes(hwnd, h.app.dark);
            }
            LRESULT(0)
        }
        WM_IME_STARTCOMPOSITION => {
            // IME 消息转发给 InputSession：preedit/result 解析和候选窗定位都在库内完成。
            if let Some(h) = host() {
                if h.app.input.has_focus() {
                    h.app.input.handle_ime_start(&mut h.app.new_task, hwnd);
                    h.app.mark_dirty();
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_IME_COMPOSITION => {
            if let Some(h) = host() {
                if h.app.input.has_focus() {
                    let flags = lparam.0 as u32;
                    if h.app
                        .input
                        .handle_ime_composition(hwnd, &mut h.app.new_task, flags)
                    {
                        h.app.mark_dirty();
                    }
                }
            }
            LRESULT(0)
        }
        WM_IME_ENDCOMPOSITION => {
            if let Some(h) = host() {
                if h.app.input.has_focus() {
                    h.app.input.handle_ime_end(&mut h.app.new_task);
                    h.app.mark_dirty();
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
