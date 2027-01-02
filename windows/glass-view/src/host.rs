//! Default Win32 host for declarative apps: borderless DComp window, DWM rounded corners,
//! DPI, 8 ms frame timer, mouse / wheel / keyboard / IME forwarding, and trustworthy
//! single-frame `--shot` capture.
//!
//! One-line entry point:
//! ```ignore
//! glass_view::host::launch::<MyApp>(Default::default());
//! ```
//! CLI: `--shot <png>`, `--dark`, `--size WxH` (dp), and scripted input steps replayed in
//! command-line order: `--click x,y` (dp), `--press x,y` (dp, pointer held down — pins the
//! press swell of the control under the point for the capture), `--dblclick x,y`,
//! `--drag x1,y1,x2,y2`, `--type <text>`, `--key <combo>` (`Esc`, `Tab`,
//! `Shift+Tab`, `Enter`, `Ctrl+Enter`, `Ctrl+A`, `Backspace`, ...), `--wheel x,y,delta`.
//! Springs are settled before and after every step, so a step can target a node that a
//! previous step just revealed (e.g. open a menu, then click an item). `GLASS_VIEW_DUMP=1`
//! prints keyed node rects for computing `--click` coordinates.

use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};

use glass_core::{GlassSurfaceRole, Rect};
use glass_ui::{
    measure_text_weighted, shutdown_glass_runtime, smooth_liquid::WM_SMOOTH_GLASS_FRAME,
    FontWeight, GlassPicker, PopupOutcome, PopupPlacement, SidebarLiquid, SmoothGlassPopup,
};
use glass_win::GlassEngine;
use windows::core::{w, Result};
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMSBT_NONE, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MonitorFromWindow, ScreenToClient, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, VK_CONTROL, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW, GetWindowRect,
    IsZoomed, KillTimer, LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassW, SetTimer,
    ShowWindow, TranslateMessage, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, HTBOTTOM, HTBOTTOMLEFT,
    HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, IDC_ARROW,
    MINMAXINFO, MSG, NCCALCSIZE_PARAMS, SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOW, WM_ACTIVATE, WM_CHAR, WM_CLOSE, WM_DESTROY, WM_DPICHANGED,     WM_GETMINMAXINFO,
    WM_GETOBJECT, WM_IME_COMPOSITION, WM_IME_ENDCOMPOSITION, WM_IME_STARTCOMPOSITION,
    WM_KEYDOWN, WM_LBUTTONDBLCLK,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_MOVE, WM_NCCALCSIZE, WM_NCHITTEST,
    WM_RBUTTONUP, WM_SIZE,
    WM_TIMER,
    WNDCLASSW, WS_EX_NOREDIRECTIONBITMAP, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU,
    WS_THICKFRAME,
};

use crate::element::MenuItem;
use crate::layout::{Align, MenuColumns};
use crate::render::{render_menu_items_raw, render_tooltip_raw};
use crate::runtime::{App, Runtime, RuntimeOptions, WindowAction};
use crate::uia::UiaChild;

const TIMER_ID: usize = 1;
const FRAME_TIMER_MS: u32 = 8;
const WM_APP_WAKE: u32 = 0x8000 + 1;
/// Height (dp) of the draggable caption strip at the top of the borderless window.
const CAPTION_DRAG_H: f32 = 44.0;

/// Host options for [`launch`] / [`run`].
#[derive(Debug, Clone)]
pub struct AppOptions {
    /// Window title.
    pub title: String,
    /// Initial client size in dp.
    pub width: f32,
    /// Initial client height in dp.
    pub height: f32,
    /// Minimum client width in dp.
    pub min_width: f32,
    /// Minimum client height in dp.
    pub min_height: f32,
    /// Start in dark appearance (`--dark` also forces this).
    pub dark: bool,
    /// Global UI scale factor for `TypeScale` / `IconScale` sizes (`1.0` default = the base
    /// ramp; `1.1` = 10 % larger, `0.9` = 10 % smaller). `None` leaves the process-wide
    /// `glass_core::ui_scale()` untouched (so an app that already called `set_ui_scale`
    /// keeps its value); `Some(v)` calls `glass_core::set_ui_scale(v)` at launch. The CLI
    /// flag `--ui-scale <f32>` overrides it (useful for `--shot`).
    pub ui_scale: Option<f32>,
    /// GlassUI-owned clarity parameter (`0.0..=1.0`, defaults to `DEFAULT_GLASS_CLARITY`).
    pub clarity: f32,
    /// Optional app accent source policy (defaults to contract `AppDefined`).
    pub accent_policy: Option<glass_core::AccentPolicy>,
    /// Initial Reduce Transparency accessibility preference.
    pub reduce_transparency: bool,
    /// Initial accessibility contrast preference.
    pub contrast: glass_core::ContrastPreference,
    /// Initial Reduce Motion accessibility preference.
    pub reduce_motion: bool,
    /// Initial reading and layout direction (`Ltr` / `Rtl`).
    pub layout_direction: crate::environment::LayoutDirection,
}

impl Default for AppOptions {
    fn default() -> Self {
        Self {
            title: "GlassUI Declarative".to_string(),
            width: 960.0,
            height: 640.0,
            min_width: 520.0,
            min_height: 380.0,
            dark: false,
            ui_scale: None,
            clarity: glass_core::DEFAULT_GLASS_CLARITY,
            accent_policy: None,
            reduce_transparency: false,
            contrast: glass_core::ContrastPreference::Standard,
            reduce_motion: false,
            layout_direction: crate::environment::LayoutDirection::Ltr,
        }
    }
}

/// One scripted input step (`--click / --press / --type / --key / --wheel`), replayed in CLI
/// order with the springs settled between steps before the final `--shot` capture.
#[derive(Debug, Clone)]
enum ScriptStep {
    Click(f32, f32),
    /// Pointer-down without release at `(x, y)` (`--press x,y`): holds the press feedback
    /// (scale-up swell + tint) of the control under the point so a `--shot` captures the
    /// pressed state. Used to verify that press swell and shadows are not clipped at
    /// container edges (see `glass-view-clip`).
    Press(f32, f32),
    /// Double-click at `(x, y)` (`--dblclick x,y`).
    DblClick(f32, f32),
    /// Secondary-button click at `(x, y)` (`--right-click x,y`).
    RightClick(f32, f32),
    /// Move pointer to `(x, y)` without pressing (`--hover x,y`) to capture hover highlights.
    Hover(f32, f32),
    /// Press at `(x1, y1)`, drag through `(x2, y2)` in steps, release (`--drag x1,y1,x2,y2`).
    Drag(f32, f32, f32, f32),
    Type(String),
    Key(u16, bool, bool),
    Wheel(f32, f32, f32),
}

#[derive(Default)]
struct Cli {
    shot: Option<String>,
    dark: bool,
    size: Option<(f32, f32)>,
    /// `--ui-scale <f32>`: overrides `AppOptions::ui_scale` for this run.
    ui_scale: Option<f32>,
    steps: Vec<ScriptStep>,
}

/// Parses `--key` combos such as `Esc`, `Tab`, `Shift+Tab`, `Enter`, `Ctrl+Enter`,
/// `Ctrl+A`, `Backspace`, `Delete`, `Up/Down/Left/Right`, `Home/End`, `Space`, `F1..F12`
/// and single letters / digits. Modifiers: `Ctrl` / `Control`, `Shift` (any order).
fn parse_key_combo(spec: &str) -> Option<(u16, bool, bool)> {
    let mut ctrl = false;
    let mut shift = false;
    let parts: Vec<&str> = spec.split('+').map(|p| p.trim()).filter(|p| !p.is_empty()).collect();
    let key = parts.last()?;
    for m in &parts[..parts.len() - 1] {
        match m.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => ctrl = true,
            "shift" => shift = true,
            _ => {}
        }
    }
    let lower = key.to_ascii_lowercase();
    let vk: u16 = match lower.as_str() {
        "esc" | "escape" => 0x1B,
        "tab" => 0x09,
        "enter" | "return" => 0x0D,
        "space" => 0x20,
        "backspace" | "back" => 0x08,
        "delete" | "del" => 0x2E,
        "up" => 0x26,
        "down" => 0x28,
        "left" => 0x25,
        "right" => 0x27,
        "home" => 0x24,
        "end" => 0x23,
        _ => {
            if key.chars().count() == 1 {
                let c = key.chars().next().unwrap().to_ascii_uppercase();
                if c.is_ascii_alphabetic() || c.is_ascii_digit() {
                    c as u16
                } else {
                    return None;
                }
            } else {
                let n = lower.strip_prefix('f')?.parse::<u16>().ok()?;
                if (1..=12).contains(&n) {
                    0x70 + (n - 1)
                } else {
                    return None;
                }
            }
        }
    };
    Some((vk, ctrl, shift))
}

fn parse_cli(args: &[String]) -> Cli {
    let mut cli = Cli::default();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--shot" if i + 1 < args.len() => {
                cli.shot = Some(args[i + 1].clone());
                i += 1;
            }
            "--dark" => cli.dark = true,
            "--ui-scale" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse::<f32>() {
                    cli.ui_scale = Some(v);
                }
                i += 1;
            }
            "--size" if i + 1 < args.len() => {
                if let Some((w, h)) = args[i + 1].split_once('x') {
                    if let (Ok(w), Ok(h)) = (w.parse::<f32>(), h.parse::<f32>()) {
                        cli.size = Some((w, h));
                    }
                }
                i += 1;
            }
            "--click" if i + 1 < args.len() => {
                if let Some((x, y)) = args[i + 1].split_once(',') {
                    if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                        cli.steps.push(ScriptStep::Click(x, y));
                    }
                }
                i += 1;
            }
            "--press" if i + 1 < args.len() => {
                if let Some((x, y)) = args[i + 1].split_once(',') {
                    if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                        cli.steps.push(ScriptStep::Press(x, y));
                    }
                }
                i += 1;
            }
            "--dblclick" if i + 1 < args.len() => {
                if let Some((x, y)) = args[i + 1].split_once(',') {
                    if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                        cli.steps.push(ScriptStep::DblClick(x, y));
                    }
                }
                i += 1;
            }
            "--right-click" if i + 1 < args.len() => {
                if let Some((x, y)) = args[i + 1].split_once(',') {
                    if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                        cli.steps.push(ScriptStep::RightClick(x, y));
                    }
                }
                i += 1;
            }
            "--hover" if i + 1 < args.len() => {
                if let Some((x, y)) = args[i + 1].split_once(',') {
                    if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                        cli.steps.push(ScriptStep::Hover(x, y));
                    }
                }
                i += 1;
            }
            "--drag" if i + 1 < args.len() => {
                let parts: Vec<&str> = args[i + 1].split(',').collect();
                if parts.len() == 4 {
                    if let (Ok(a), Ok(b), Ok(c), Ok(d)) = (
                        parts[0].trim().parse::<f32>(),
                        parts[1].trim().parse::<f32>(),
                        parts[2].trim().parse::<f32>(),
                        parts[3].trim().parse::<f32>(),
                    ) {
                        cli.steps.push(ScriptStep::Drag(a, b, c, d));
                    }
                }
                i += 1;
            }
            "--type" if i + 1 < args.len() => {
                cli.steps.push(ScriptStep::Type(args[i + 1].clone()));
                i += 1;
            }
            "--key" if i + 1 < args.len() => {
                if let Some((vk, ctrl, shift)) = parse_key_combo(&args[i + 1]) {
                    cli.steps.push(ScriptStep::Key(vk, ctrl, shift));
                } else {
                    eprintln!("glass-view host: unknown --key combo {:?}", args[i + 1]);
                }
                i += 1;
            }
            "--wheel" if i + 1 < args.len() => {
                let parts: Vec<&str> = args[i + 1].split(',').collect();
                if parts.len() == 3 {
                    if let (Ok(x), Ok(y), Ok(d)) = (
                        parts[0].trim().parse::<f32>(),
                        parts[1].trim().parse::<f32>(),
                        parts[2].trim().parse::<f32>(),
                    ) {
                        cli.steps.push(ScriptStep::Wheel(x, y, d));
                    }
                }
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    cli
}

const ROLE_BLUR_MAX_DP: f32 = 24.0;

#[derive(Clone, PartialEq, Eq)]
enum PopupKey {
    Menu {
        anchor_id: u32,
        overlay_idx: usize,
        anchor_px: (i32, i32, i32, i32),
        dark: bool,
        item_count: usize,
        item_sig: u64,
    },
    Picker {
        node_id: u32,
        anchor_px: (i32, i32, i32, i32),
        dark: bool,
        selected: usize,
        option_count: usize,
    },
    Tooltip {
        anchor_px: (i32, i32, i32, i32),
        dark: bool,
        text: String,
    },
}

#[derive(Clone)]
enum ActivePopupData {
    Menu {
        items: Vec<MenuItem>,
        cols: MenuColumns,
        item_map: Vec<usize>,
        dark: bool,
    },
    Picker {
        node_id: u32,
        options: Vec<String>,
        selected: usize,
        dark: bool,
    },
    Tooltip {
        text: String,
        dark: bool,
    },
}

fn menu_items_signature(items: &[MenuItem]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mix = |h: &mut u64, bytes: &[u8]| {
        for &b in bytes {
            *h ^= b as u64;
            *h = h.wrapping_mul(0x100000001b3);
        }
    };
    for it in items {
        mix(&mut h, it.label.as_bytes());
        mix(&mut h, &[it.selected as u8, it.disabled as u8, it.separator as u8]);
        if let Some(sc) = &it.shortcut {
            mix(&mut h, sc.as_bytes());
        }
    }
    h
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

fn rect_to_screen_rect(hwnd: HWND, scale: f32, r: Rect) -> RECT {
    let tl = dp_to_screen(hwnd, scale, r.x, r.y);
    let br = dp_to_screen(hwnd, scale, r.right(), r.bottom());
    RECT {
        left: tl.x,
        top: tl.y,
        right: br.x,
        bottom: br.y,
    }
}

struct Host {
    engine: GlassEngine,
    runtime: Runtime,
    hwnd: HWND,
    last_frame: Instant,
    min_size: (f32, f32),
    /// Live-liquid lens behind a `window_shell` docked sidebar (monitor capture + GpuLens).
    sidebar_liquid: SidebarLiquid,
    /// OS-level floating Liquid Glass popup for menus, pickers, and tooltips. Extends freely
    /// outside the main window frame (clamped only to monitor `rcWork`) and never steals focus.
    smooth_popup: Option<SmoothGlassPopup>,
    popup_key: Option<PopupKey>,
    active_popup: Option<ActivePopupData>,
    /// Retained while `smooth_popup` plays its `pop_out()` close animation so text doesn't blank.
    closing_popup: Option<ActivePopupData>,
    last_popup_cursor: Option<usize>,
    /// `--shot` mode: never spawn the capture worker, never execute window actions.
    shot_mode: bool,
    /// UIA sync throttling state so 60fps animations never rebuild the Win32 UIA tree every frame.
    last_uia_sync: Instant,
    last_uia_fp: (u64, Option<u32>, usize),
}

static HOST: AtomicIsize = AtomicIsize::new(0);

fn install_host(host: &mut Host) {
    HOST.store(host as *mut Host as isize, Ordering::Release);
}

fn uninstall_host() {
    HOST.store(0, Ordering::Release);
}

fn host<'a>() -> Option<&'a mut Host> {
    let ptr = HOST.load(Ordering::Acquire) as *mut Host;
    if ptr.is_null() {
        None
    } else {
        Some(unsafe { &mut *ptr })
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

/// Runs the app in a real window until closed.
pub fn launch<A: App>(options: AppOptions) {
    if let Err(e) = run::<A>(options) {
        eprintln!("glass-view host error: {e:?}");
        std::process::exit(1);
    }
}

/// Runs the app; returns `Ok(())` after the window closes (or after `--shot` completes).
pub fn run<A: App>(options: AppOptions) -> Result<()> {
    unsafe {
        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
            windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        );
    }
    // Isolated Magnification capture subprocess entrypoint: the live-liquid sidebar lens
    // re-launches `current_exe --glass-worker` (`smooth_liquid::glass_loop`). Intercept it
    // before COM init, CLI parsing and window creation, otherwise the child would boot a
    // full app window of its own and spawn another worker in an infinite loop.
    if std::env::args().nth(1).as_deref() == Some("--glass-worker") {
        let _ = glass_ui::smooth_liquid::glass_worker();
        return Ok(());
    }
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
        );
    }
    let args: Vec<String> = std::env::args().collect();
    let cli = parse_cli(&args);
    let dark = options.dark || cli.dark;
    // Global UI scale: `--ui-scale <f32>` overrides `AppOptions::ui_scale`; when neither is
    // set the process-wide factor (`glass_core::ui_scale()`, default 1.0) is left untouched
    // so an app that already called `set_ui_scale` keeps its value.
    if let Some(scale) = cli.ui_scale.or(options.ui_scale) {
        glass_core::set_ui_scale(scale);
    }
    let (win_w, win_h) = cli.size.unwrap_or((options.width, options.height));
    let mut opts = options.clone();
    opts.width = win_w;
    opts.height = win_h;

    let hinstance = unsafe { windows::Win32::System::LibraryLoader::GetModuleHandleW(None)? };
    let hwnd = create_window(hinstance, &opts, dark)?;
    let dpi = unsafe { GetDpiForWindow(hwnd) as f32 }.max(96.0);
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    let (cw, ch) = (
        (rc.right - rc.left).max(1) as u32,
        (rc.bottom - rc.top).max(1) as u32,
    );
    let engine = GlassEngine::new(hwnd, cw, ch, dpi)?;
    let viewport = (cw as f32 / engine.dpi_scale, ch as f32 / engine.dpi_scale);
    let mut theme = glass_core::ThemeConfig::default();
    theme.glass_clarity = opts.clarity.clamp(0.0, 1.0);
    theme.reduce_transparency = opts.reduce_transparency;
    if let Some(glass_core::AccentPolicy::AppDefined(c) | glass_core::AccentPolicy::UserSelected(c)) = opts.accent_policy {
        theme.accent_hex = c.to_hex();
    } else if matches!(opts.accent_policy, Some(glass_core::AccentPolicy::FollowPlatform)) {
        theme.follow_system_accent = true;
    }
    let mut runtime = Runtime::mount::<A>(RuntimeOptions {
        viewport,
        dark,
        args: args.clone(),
        theme,
        ..RuntimeOptions::default()
    });
    let mut root_env = runtime.environment().clone();
    root_env.color.contrast = opts.contrast;
    if let Some(policy) = opts.accent_policy {
        root_env.color.accent_policy = policy;
    }
    if opts.reduce_transparency {
        root_env.color.transparency = glass_core::TransparencyPreference::Reduced;
    }
    root_env.reduce_motion = opts.reduce_motion;
    root_env.layout_direction = opts.layout_direction;
    runtime.set_environment(root_env);
    runtime.set_hwnd(hwnd);
    crate::uia::install(hwnd);
    runtime.set_wake_host(move || unsafe {
        let _ = PostMessageW(Some(hwnd), WM_APP_WAKE, WPARAM(0), LPARAM(0));
    });

    let shot_mode = cli.shot.is_some();
    let smooth_popup = if !shot_mode {
        match SmoothGlassPopup::new(dpi) {
            Ok(p) => {
                runtime.set_external_popups(true, true, true);
                Some(p)
            }
            Err(e) => {
                eprintln!("glass-view host: SmoothGlassPopup unavailable, falling back in-window: {e:?}");
                None
            }
        }
    } else {
        None
    };

    let mut host_box = Box::new(Host {
        engine,
        runtime,
        hwnd,
        last_frame: Instant::now(),
        min_size: (options.min_width, options.min_height),
        sidebar_liquid: SidebarLiquid::new(),
        smooth_popup,
        popup_key: None,
        active_popup: None,
        closing_popup: None,
        last_popup_cursor: None,
        shot_mode,
        last_uia_sync: Instant::now() - Duration::from_secs(1),
        last_uia_fp: (0, None, 0),
    });
    install_host(&mut host_box);

    if let Some(path) = cli.shot.clone() {
        // Screenshot mode: warm frame, scripted input steps (`--click / --type / --key /
        // --wheel`, replayed in CLI order with springs settled between steps), then render
        // the final frame without presenting and capture it via present+staging.
        render_now(&mut host_box);
        {
            let h = &mut *host_box;
            h.runtime.use_engine_measure(&h.engine);
            h.runtime.settle_animations();
        }
        for step in &cli.steps {
            {
                let h = &mut *host_box;
                h.runtime.use_engine_measure(&h.engine);
                match step {
                    ScriptStep::Click(x, y) => h.runtime.click(*x, *y),
                    ScriptStep::Press(x, y) => {
                        let Host {
                            engine, runtime, ..
                        } = h;
                        runtime.pointer_move_with_engine(engine, *x, *y);
                        runtime.pointer_down_with_engine(engine, *x, *y);
                    }
                    ScriptStep::DblClick(x, y) => {
                        h.runtime.click(*x, *y);
                        h.runtime.double_click(*x, *y);
                    }
                    ScriptStep::RightClick(x, y) => {
                        let Host {
                            engine, runtime, ..
                        } = h;
                        runtime.right_click_with_engine(engine, *x, *y);
                    }
                    ScriptStep::Hover(x, y) => {
                        let Host {
                            engine, runtime, ..
                        } = h;
                        runtime.pointer_move_with_engine(engine, *x, *y);
                    }
                    ScriptStep::Drag(x1, y1, x2, y2) => {
                        let Host {
                            engine, runtime, ..
                        } = h;
                        runtime.pointer_move_with_engine(engine, *x1, *y1);
                        runtime.pointer_down_with_engine(engine, *x1, *y1);
                        for i in 1..=8 {
                            let t = i as f32 / 8.0;
                            runtime.pointer_move_with_engine(
                                engine,
                                x1 + (x2 - x1) * t,
                                y1 + (y2 - y1) * t,
                            );
                        }
                        runtime.pointer_up_with_engine(engine, *x2, *y2);
                    }
                    ScriptStep::Type(text) => {
                        for ch in text.chars() {
                            h.runtime.char(ch);
                        }
                    }
                    ScriptStep::Key(vk, ctrl, shift) => {
                        h.runtime.key_down(*vk, *ctrl, *shift);
                    }
                    ScriptStep::Wheel(x, y, delta) => h.runtime.wheel(*x, *y, *delta),
                }
                h.runtime.use_engine_measure(&h.engine);
                // Let transitions / springs / newly opened overlays settle before the next
                // step, so a scripted click can target a node that just appeared.
                h.runtime.settle_animations();
            }
            render_now(&mut host_box);
        }
        if std::env::var("GLASS_VIEW_DUMP").is_ok() {
            for (k, r) in host_box.runtime.key_rects() {
                println!("{k}: x={:.1} y={:.1} w={:.1} h={:.1}", r.x, r.y, r.w, r.h);
            }
            if let Some(v) = host_box.runtime.focused_text_value() {
                println!("focused_text: {v:?}");
            }
            for (k, v, sel, focused) in host_box.runtime.key_text_states() {
                println!("text {k}: value={v:?} selection={sel:?} focused={focused}");
            }
        }
        render_without_present(&mut host_box);
        let capture = host_box.engine.capture_after_present(&path, false);
        if capture.is_ok() {
            println!("Saved screenshot to {path}");
        }
        uninstall_host();
        crate::uia::uninstall(hwnd);
        let Host {
            ref mut engine,
            ref mut runtime,
            ref mut sidebar_liquid,
            ..
        } = *host_box;
        let _ = runtime;
        shutdown_glass_runtime(engine, sidebar_liquid, None);
        drop(host_box);
        capture?;
        return Ok(());
    }

    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
    }
    render_now(&mut host_box);
    // Live-liquid sidebar lens: start monitor capture for the docked sidebar (no-op when the
    // app has no `window_shell`; shot mode never reaches here).
    sync_sidebar_liquid(&mut host_box);
    run_message_loop(hwnd);
    uninstall_host();
    crate::uia::uninstall(hwnd);
    let Host {
        ref mut engine,
        ref mut runtime,
        ref mut sidebar_liquid,
        ref mut smooth_popup,
        ..
    } = *host_box;
    let _ = runtime;
    shutdown_glass_runtime(engine, sidebar_liquid, smooth_popup.take());
    drop(host_box);
    Ok(())
}

fn create_window(hinstance: HMODULE, opts: &AppOptions, dark: bool) -> Result<HWND> {
    let class_name = w!("GlassUIViewHost");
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
    let width = (opts.width * scale).round().max(1.0) as i32;
    let height = (opts.height * scale).round().max(1.0) as i32;
    let title = windows::core::HSTRING::from(opts.title.as_str());
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP,
            class_name,
            &title,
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

/// DWM rounded corners + immersive dark title + system backdrop off (we paint our own glass).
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

fn sync_ime(h: &mut Host) {
    if h.runtime.has_text_focus() {
        let hwnd = h.hwnd;
        h.runtime.sync_ime_candidate(hwnd);
    }
}

fn render_now(h: &mut Host) {
    h.runtime.render(&mut h.engine, true);
    if h.engine.is_device_lost() {
        let w = h.engine.width.max(1);
        let hh = h.engine.height.max(1);
        let dpi = h.engine.dpi.max(96.0);
        match GlassEngine::new(h.hwnd, w, hh, dpi) {
            Ok(new_engine) => {
                h.engine = new_engine;
                h.runtime.use_engine_measure(&h.engine);
                h.runtime.mark_dirty();
                h.runtime.render(&mut h.engine, true);
                eprintln!("GlassUI host: recovered D3D11 device after device loss.");
            }
            Err(e) => {
                eprintln!("GlassUI host: failed to recreate GlassEngine after device loss: {e:?}");
            }
        }
    }
    sync_ime(h);
    sync_uia_throttled(h, false);
}

fn render_without_present(h: &mut Host) {
    h.runtime.render_without_present(&mut h.engine);
    sync_ime(h);
    sync_uia_throttled(h, true);
}

/// Throttles Win32 UIA fragment updates during continuous 60fps animations so `render_now`
/// never stalls the UI thread with 60 full UIA tree rebuilds per second. Focus changes and
/// forced syncs (`--shot`) flush immediately; structural rebuilds coalesce to <= 4 Hz.
fn sync_uia_throttled(h: &mut Host, force: bool) {
    let fp = h.runtime.uia_fingerprint();
    let focus_changed = fp.1 != h.last_uia_fp.1;
    let structure_changed = fp != h.last_uia_fp;
    if !force && !focus_changed {
        if !structure_changed {
            return;
        }
        if h.last_uia_sync.elapsed() < Duration::from_millis(250) {
            return;
        }
    }
    h.last_uia_sync = Instant::now();
    h.last_uia_fp = fp;
    sync_uia(h);
}

/// Publishes the runtime's unified `SemanticTree` (main tree + active overlay/modal layers)
/// to the UIA provider as hierarchical fragments (logical dp rects → screen pixels).
fn sync_uia(h: &mut Host) {
    let scale = h.engine.dpi_scale as f64;
    let mut origin = POINT::default();
    unsafe {
        let _ = ClientToScreen(h.hwnd, &mut origin);
    }
    h.runtime
        .set_window_origin_px(origin.x as f32, origin.y as f32);
    let sem_tree = h.runtime.semantic_tree();
    let children: Vec<UiaChild> =
        crate::uia::from_semantic_tree(&sem_tree, (origin.x as f64, origin.y as f64), scale);
    crate::uia::set_children(h.hwnd, children);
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
    h.runtime.use_engine_measure(&h.engine);
    let mut origin = POINT::default();
    unsafe {
        let _ = ClientToScreen(hwnd, &mut origin);
    }
    h.runtime
        .set_window_origin_px(origin.x as f32, origin.y as f32);
    h.runtime.set_viewport(
        w as f32 / h.engine.dpi_scale,
        hh as f32 / h.engine.dpi_scale,
    );
    h.runtime.mark_dirty();
}

fn tick(h: &mut Host) {
    let now = Instant::now();
    let dt = (now - h.last_frame).as_secs_f32().clamp(0.0005, 0.05);
    h.last_frame = now;
    h.runtime.use_engine_measure(&h.engine);
    for act in crate::uia::drain_actions() {
        if h.runtime.apply_uia_action(act) {
            h.runtime.mark_dirty();
        }
    }
    let redraw = h.runtime.tick(dt);
    // Keep the live-liquid lens region in sync when layout/animations changed (window moves
    // and resizes already call `sync_sidebar_liquid` directly in `wnd_proc`).
    if redraw {
        sync_sidebar_liquid(h);
        render_now(h);
    }
    if redraw || h.active_popup.is_some() || h.closing_popup.is_some() {
        sync_floating_popup(h);
    }
    tick_floating_popup(h);
}

fn configure_popup_material(h: &mut Host, role: GlassSurfaceRole, dark: bool) {
    let res = h.runtime.theme().resolve_role(role, dark);
    let mut liq = h.engine.smooth_liquid;
    liq.frost = res.blur_dp.clamp(0.0, ROLE_BLUR_MAX_DP);
    let edge = h.engine.apple_edge;
    if let Some(p) = h.smooth_popup.as_mut() {
        p.set_liquid(liq);
        p.set_tint(res.tint_color);
        p.set_apple_edge(edge);
    }
}

fn dismiss_floating_popup(h: &mut Host, immediate_tooltip: bool) {
    let had_runtime = h.runtime.dismiss_external_interactive_popup();
    let was_tooltip = matches!(h.active_popup, Some(ActivePopupData::Tooltip { .. }));
    if let Some(data) = h.active_popup.take() {
        if !matches!(data, ActivePopupData::Tooltip { .. }) {
            h.closing_popup = Some(data);
        }
    }
    h.popup_key = None;
    h.last_popup_cursor = None;
    if let Some(p) = h.smooth_popup.as_mut() {
        if was_tooltip && immediate_tooltip {
            p.hide_immediate();
            h.closing_popup = None;
        } else if p.is_open() {
            p.begin_close();
        }
    }
    if had_runtime {
        render_now(h);
    }
}

/// Synchronizes the OS-level `SmoothGlassPopup` with `Runtime`'s active picker / menu / tooltip.
/// Picker > Menu > Tooltip priority matches `Runtime`'s hit-testing and render order.
fn sync_floating_popup(h: &mut Host) {
    if h.shot_mode || h.smooth_popup.is_none() {
        return;
    }
    h.runtime.use_engine_measure(&h.engine);
    h.runtime.sync();
    let hwnd = h.hwnd;
    let scale = h.engine.dpi_scale.max(0.5);
    let dpi = h.engine.dpi.max(72.0);
    let theme = *h.runtime.theme();

    // 1) Picker dropdown (anchored directly to trigger's vertical center; never flips/clamps to window).
    if let Some(info) = h.runtime.active_picker_popup_info() {
        let ar = rect_to_screen_rect(hwnd, scale, info.anchor_rect);
        let key = PopupKey::Picker {
            node_id: info.node_id,
            anchor_px: (ar.left, ar.top, ar.right, ar.bottom),
            dark: info.dark,
            selected: info.selected,
            option_count: info.options.len(),
        };
        if h.popup_key.as_ref() != Some(&key) {
            let refs: Vec<&str> = info.options.iter().map(|s| s.as_str()).collect();
            let (mw, mh, sel_off, ir) =
                GlassPicker::measure(info.anchor_rect.w, &refs, info.selected);
            let screen_pt = dp_to_screen(
                hwnd,
                scale,
                info.anchor_rect.x,
                info.anchor_rect.center_y() - sel_off,
            );
            let rad = theme
                .corner_radius_for(GlassSurfaceRole::ContextMenu)
                .max(0.0);
            configure_popup_material(h, GlassSurfaceRole::ContextMenu, info.dark);
            let res = h.smooth_popup.as_mut().unwrap().show_at_with_placement(
                hwnd,
                screen_pt,
                mw,
                mh,
                rad,
                ir,
                dpi,
                info.dark,
                PopupPlacement::DesktopClamp {
                    anchor_x: 0.5,
                    anchor_y: (sel_off / mh.max(1.0)).clamp(0.0, 1.0),
                },
                true,
            );
            if res.is_ok() {
                h.popup_key = Some(key);
                h.closing_popup = None;
                h.active_popup = Some(ActivePopupData::Picker {
                    node_id: info.node_id,
                    options: info.options,
                    selected: info.selected,
                    dark: info.dark,
                });
                h.last_popup_cursor = None;
                if let Some(c) = info.cursor_item {
                    h.last_popup_cursor = Some(c);
                    h.smooth_popup.as_mut().unwrap().set_hovered_idx(Some(c));
                }
            }
        } else if info.cursor_item != h.last_popup_cursor {
            h.last_popup_cursor = info.cursor_item;
            h.smooth_popup
                .as_mut()
                .unwrap()
                .set_hovered_idx(info.cursor_item);
        }
        return;
    }

    // 2) Anchored / right-click context menu (clamped strictly to monitor `rcWork`, never parent window).
    if let Some(info) = h.runtime.active_menu_popup_info() {
        let ar = rect_to_screen_rect(hwnd, scale, info.anchor_rect);
        let sig = menu_items_signature(&info.items);
        let key = PopupKey::Menu {
            anchor_id: info.anchor_id,
            overlay_idx: info.overlay_idx,
            anchor_px: (ar.left, ar.top, ar.right, ar.bottom),
            dark: info.dark,
            item_count: info.items.len(),
            item_sig: sig,
        };
        let mapped_cursor = info
            .cursor_item
            .and_then(|orig| info.item_map.iter().position(|&i| i == orig));
        if h.popup_key.as_ref() != Some(&key) {
            let center = POINT {
                x: (ar.left + ar.right) / 2,
                y: (ar.top + ar.bottom) / 2,
            };
            let work = SmoothGlassPopup::monitor_work_area(center);
            let mw_px = (info.panel_w * scale).round() as i32;
            let mh_px = (info.panel_h * scale).round() as i32;
            let gap_px = (4.0 * scale).round() as i32;
            let align_x = match info.align {
                Align::Start | Align::Stretch => 0.0,
                Align::Center => 0.5,
                Align::End => 1.0,
            };
            let (screen_pt, ax, ay) = SmoothGlassPopup::place_anchored_in_work(
                ar, mw_px, mh_px, gap_px, align_x, work,
            );
            let rad = theme
                .corner_radius_for(GlassSurfaceRole::ContextMenu)
                .max(0.0);
            configure_popup_material(h, GlassSurfaceRole::ContextMenu, info.dark);
            let res = h.smooth_popup.as_mut().unwrap().show_at_with_placement(
                hwnd,
                screen_pt,
                info.panel_w,
                info.panel_h,
                rad,
                info.selectable_rects,
                dpi,
                info.dark,
                PopupPlacement::DesktopClamp {
                    anchor_x: ax,
                    anchor_y: ay,
                },
                true,
            );
            if res.is_ok() {
                h.popup_key = Some(key);
                h.closing_popup = None;
                h.active_popup = Some(ActivePopupData::Menu {
                    items: info.items,
                    cols: info.cols,
                    item_map: info.item_map,
                    dark: info.dark,
                });
                h.last_popup_cursor = mapped_cursor;
                if let Some(c) = mapped_cursor {
                    h.smooth_popup.as_mut().unwrap().set_hovered_idx(Some(c));
                }
            }
        } else if mapped_cursor != h.last_popup_cursor {
            h.last_popup_cursor = mapped_cursor;
            h.smooth_popup
                .as_mut()
                .unwrap()
                .set_hovered_idx(mapped_cursor);
        }
        return;
    }

    // 3) Passive click-through hover tooltip.
    if let Some((anchor, text, dark)) = h.runtime.active_tooltip_popup_info() {
        let ar = rect_to_screen_rect(hwnd, scale, anchor);
        let key = PopupKey::Tooltip {
            anchor_px: (ar.left, ar.top, ar.right, ar.bottom),
            dark,
            text: text.clone(),
        };
        if h.popup_key.as_ref() != Some(&key) {
            let tw = measure_text_weighted(
                &h.engine,
                &text,
                1.0e6,
                glass_core::TypeScale::caption_dp(),
                FontWeight::SemiBold,
                false,
            )
            .width;
            let w_dp = tw + 16.0;
            let h_dp = 24.0;
            let center = POINT {
                x: (ar.left + ar.right) / 2,
                y: (ar.top + ar.bottom) / 2,
            };
            let work = SmoothGlassPopup::monitor_work_area(center);
            let (screen_pt, ax, ay) = SmoothGlassPopup::place_anchored_in_work(
                ar,
                (w_dp * scale).round() as i32,
                (h_dp * scale).round() as i32,
                (6.0 * scale).round() as i32,
                0.5,
                work,
            );
            configure_popup_material(h, GlassSurfaceRole::Popover, dark);
            let popup = h.smooth_popup.as_mut().unwrap();
            let res = popup.show_at_with_placement(
                hwnd,
                screen_pt,
                w_dp,
                h_dp,
                7.0,
                Vec::new(),
                dpi,
                dark,
                PopupPlacement::DesktopClamp {
                    anchor_x: ax,
                    anchor_y: ay,
                },
                false,
            );
            if res.is_ok() {
                popup.set_passive(true);
                h.popup_key = Some(key);
                h.closing_popup = None;
                h.active_popup = Some(ActivePopupData::Tooltip { text, dark });
                h.last_popup_cursor = None;
            }
        }
        return;
    }

    // 4) Nothing open in `Runtime`: close any active floating popup cleanly.
    if let Some(prev) = h.active_popup.take() {
        h.popup_key = None;
        h.last_popup_cursor = None;
        if let Some(p) = h.smooth_popup.as_mut() {
            match prev {
                ActivePopupData::Tooltip { .. } => {
                    p.hide_immediate();
                    h.closing_popup = None;
                }
                _ => {
                    h.closing_popup = Some(prev);
                    p.begin_close();
                }
            }
        }
    }
}

fn tick_floating_popup(h: &mut Host) {
    let is_open = h.smooth_popup.as_ref().map(|p| p.is_open()).unwrap_or(false);
    if !is_open {
        h.closing_popup = None;
        return;
    }
    let theme = *h.runtime.theme();
    let outcome = {
        let Some(data) = h.active_popup.as_ref().or(h.closing_popup.as_ref()) else {
            return;
        };
        let popup = h.smooth_popup.as_mut().unwrap();
        let mut draw_fn = |dc: &windows::Win32::Graphics::Direct2D::ID2D1DeviceContext,
                           factory: &windows::Win32::Graphics::Direct2D::ID2D1Factory1,
                           dwrite: &windows::Win32::Graphics::DirectWrite::IDWriteFactory,
                           rect_dp: Rect,
                           hovered: Option<usize>| match data {
            ActivePopupData::Menu {
                items,
                cols,
                item_map,
                dark,
            } => {
                let hovered_orig = hovered.and_then(|hi| item_map.get(hi).copied());
                render_menu_items_raw(
                    dc,
                    factory,
                    dwrite,
                    rect_dp,
                    items,
                    *cols,
                    hovered_orig,
                    &theme,
                    *dark,
                );
            }
            ActivePopupData::Picker {
                options,
                selected,
                dark,
                ..
            } => {
                let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
                GlassPicker::draw_items_raw(
                    dc,
                    factory,
                    dwrite,
                    rect_dp,
                    &refs,
                    *selected,
                    hovered,
                    &theme,
                    *dark,
                );
            }
            ActivePopupData::Tooltip { text, dark } => {
                render_tooltip_raw(dc, dwrite, rect_dp, text, &theme, *dark);
            }
        };
        popup.tick(&mut draw_fn)
    };

    match outcome {
        PopupOutcome::Clicked(hit_idx) => {
            let prev = h.active_popup.take();
            h.popup_key = None;
            h.last_popup_cursor = None;
            if let Some(data) = prev {
                match data {
                    ActivePopupData::Menu { ref item_map, .. } => {
                        if let Some(&orig_idx) = item_map.get(hit_idx) {
                            h.closing_popup = Some(data.clone());
                            h.runtime.activate_topmost_menu_item(orig_idx);
                        }
                    }
                    ActivePopupData::Picker { node_id, .. } => {
                        h.closing_popup = Some(data.clone());
                        h.runtime.select_picker_item(node_id, hit_idx);
                    }
                    ActivePopupData::Tooltip { .. } => {}
                }
            }
            for action in h.runtime.take_window_actions() {
                apply_window_action(h.hwnd, action);
            }
            render_now(h);
        }
        PopupOutcome::Dismissed => {
            let prev = h.active_popup.take();
            h.popup_key = None;
            h.last_popup_cursor = None;
            if let Some(data) = prev {
                match data {
                    ActivePopupData::Menu { .. } => {
                        h.closing_popup = Some(data);
                        h.runtime.dismiss_topmost_menu();
                    }
                    ActivePopupData::Picker { .. } => {
                        h.closing_popup = Some(data);
                        h.runtime.close_picker();
                    }
                    ActivePopupData::Tooltip { .. } => {}
                }
            }
            render_now(h);
        }
        PopupOutcome::Closed => {
            h.closing_popup = None;
        }
        PopupOutcome::Open | PopupOutcome::Drag(_, _) | PopupOutcome::Release => {}
    }
}

/// Keeps the live-liquid sidebar lens behind a `window_shell` in sync with the window
/// position / animated sidebar width. In `--shot` mode this is a no-op (the opaque sidebar
/// surface is used instead, so screenshots stay deterministic).
fn sync_sidebar_liquid(h: &mut Host) {
    if h.shot_mode {
        return;
    }
    let hwnd = h.hwnd;
    let dark = h.runtime.dark();
    let popup_hwnd = h.smooth_popup.as_ref().map(|p| p.hwnd().0 as isize);
    // Pause OS live-liquid desktop capture when an opaque full-screen cover hides the sidebar.
    if h.runtime.has_opaque_fullscreen_cover() {
        let Host {
            engine,
            sidebar_liquid,
            ..
        } = h;
        sidebar_liquid.sync_window(engine, hwnd, Rect::default(), false, dark, Vec::new());
        return;
    }
    let Some(rect) = h.runtime.sidebar_rect() else {
        let Host {
            engine,
            sidebar_liquid,
            ..
        } = h;
        sidebar_liquid.sync_window(engine, hwnd, Rect::default(), false, dark, Vec::new());
        return;
    };
    let visible = !h.runtime.sidebar_collapsed() && rect.w > 2.0 && rect.h > 2.0;
    let mut exclude = vec![hwnd.0 as isize];
    if let Some(ph) = popup_hwnd {
        exclude.push(ph);
    }
    let Host {
        engine,
        sidebar_liquid,
        ..
    } = h;
    sidebar_liquid.sync_window(engine, hwnd, rect, visible, dark, exclude);
}

/// Executes a window action requested by the shell chrome (traffic-light click).
fn apply_window_action(hwnd: HWND, action: WindowAction) {
    unsafe {
        match action {
            WindowAction::Close => {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            WindowAction::Minimize => {
                let _ = ShowWindow(hwnd, SW_MINIMIZE);
            }
            WindowAction::Maximize => {
                let cmd = if IsZoomed(hwnd).as_bool() { SW_RESTORE } else { SW_MAXIMIZE };
                let _ = ShowWindow(hwnd, cmd);
            }
        }
    }
}

/// Message loop driven by an 8 ms frame timer.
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

fn key_down(vk: u16) -> bool {
    unsafe { (GetKeyState(vk as i32) & -32768i16) != 0 }
}

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE => {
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
            if let Some(h) = host() {
                unsafe {
                    let mmi = &mut *(lparam.0 as *mut MINMAXINFO);
                    let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
                    let (min_w, min_h) = h.min_size;
                    mmi.ptMinTrackSize.x = (min_w * scale).round() as i32;
                    mmi.ptMinTrackSize.y = (min_h * scale).round() as i32;
                }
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
                if dy < CAPTION_DRAG_H && h.runtime.hit_test(dx, dy).is_none() {
                    return LRESULT(HTCAPTION as isize);
                }
            }
            LRESULT(HTCLIENT as isize)
        }
        WM_SIZE => {
            if let Some(h) = host() {
                if h.active_popup.is_some() {
                    dismiss_floating_popup(h, true);
                }
                sync_engine_size(h, hwnd, None);
                sync_sidebar_liquid(h);
            }
            LRESULT(0)
        }
        WM_MOVE => {
            if let Some(h) = host() {
                let mut origin = POINT::default();
                unsafe {
                    let _ = ClientToScreen(hwnd, &mut origin);
                }
                h.runtime
                    .set_window_origin_px(origin.x as f32, origin.y as f32);
                if h.active_popup.is_some() {
                    dismiss_floating_popup(h, true);
                }
                sync_sidebar_liquid(h);
            }
            LRESULT(0)
        }
        WM_SMOOTH_GLASS_FRAME => {
            // Live-liquid lens frames for the docked sidebar and floating `SmoothGlassPopup`.
            if let Some(h) = host() {
                let frame = h.sidebar_liquid.handle_frame(&mut h.engine);
                if frame.became_ready {
                    sync_sidebar_liquid(h);
                    render_now(h);
                }
                if !frame.other.is_empty() {
                    if let Some(p) = h.smooth_popup.as_mut() {
                        p.patch_pieces(&frame.other);
                    }
                }
                tick_floating_popup(h);
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            if let Some(h) = host() {
                let dpi = (wparam.0 & 0xFFFF) as f32;
                sync_engine_size(h, hwnd, Some(dpi));
                sync_sidebar_liquid(h);
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if let Some(h) = host() {
                let active = (wparam.0 & 0xFFFF) != 0;
                let other_hwnd = lparam.0;
                let is_own_popup = h
                    .smooth_popup
                    .as_ref()
                    .map(|p| other_hwnd != 0 && p.hwnd().0 as isize == other_hwnd)
                    .unwrap_or(false);
                // Ignore any spurious deactivation referencing our own WS_EX_NOACTIVATE popup;
                // only dismiss when the owner truly loses foreground to another application.
                if !active && !is_own_popup && h.active_popup.is_some() {
                    dismiss_floating_popup(h, true);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            if let Some(h) = host() {
                let (x, y) = client_dp(h, lparam);
                {
                    let Host { engine, runtime, .. } = h;
                    runtime.pointer_down_with_engine(engine, x, y);
                }
                sync_floating_popup(h);
                unsafe {
                    let _ = SetCapture(hwnd);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK => {
            // Second click of a double-click: word selection in text fields / editors and
            // `.on_double_click` callbacks.
            if let Some(h) = host() {
                let (x, y) = client_dp(h, lparam);
                h.runtime.use_engine_measure(&h.engine);
                h.runtime.double_click(x, y);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if let Some(h) = host() {
                let (x, y) = client_dp(h, lparam);
                let Host { engine, runtime, .. } = h;
                runtime.pointer_move_with_engine(engine, x, y);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            if let Some(h) = host() {
                if matches!(
                    h.active_popup,
                    Some(ActivePopupData::Menu { .. } | ActivePopupData::Picker { .. })
                ) {
                    dismiss_floating_popup(h, true);
                }
                let delta = ((wparam.0 >> 16) as i16) as f32 / 120.0;
                let mut pt = POINT {
                    x: loword(lparam.0) as i32,
                    y: hiword(lparam.0) as i32,
                };
                unsafe {
                    let _ = ScreenToClient(hwnd, &mut pt);
                }
                let s = h.engine.dpi_scale;
                let (x, y) = (pt.x as f32 / s, pt.y as f32 / s);
                // Shift + wheel scrolls a `scroll_view(..).horizontal(true)` horizontally.
                if key_down(VK_SHIFT.0) {
                    h.runtime.use_engine_measure(&h.engine);
                    h.runtime.wheel_xy(x, y, delta, 0.0);
                } else {
                    h.runtime.use_engine_measure(&h.engine);
                    h.runtime.wheel_xy(x, y, 0.0, delta);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if let Some(h) = host() {
                let (x, y) = client_dp(h, lparam);
                {
                    let Host {
                        engine, runtime, ..
                    } = h;
                    runtime.pointer_up_with_engine(engine, x, y);
                    // Shell chrome (traffic lights): run queued Close / Minimize / Maximize.
                    for action in runtime.take_window_actions() {
                        apply_window_action(hwnd, action);
                    }
                }
                sync_floating_popup(h);
            }
            unsafe {
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            if let Some(h) = host() {
                let (x, y) = client_dp(h, lparam);
                {
                    let Host {
                        engine, runtime, ..
                    } = h;
                    runtime.right_click_with_engine(engine, x, y);
                    for action in runtime.take_window_actions() {
                        apply_window_action(hwnd, action);
                    }
                }
                sync_floating_popup(h);
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if let Some(h) = host() {
                tick(h);
            }
            LRESULT(0)
        }
        WM_APP_WAKE => {
            if let Some(h) = host() {
                tick(h);
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if let Some(h) = host() {
                if let Some(ch) = char::from_u32(wparam.0 as u32) {
                    h.runtime.char(ch);
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if let Some(h) = host() {
                let key = wparam.0 as u16;
                let ctrl = key_down(VK_CONTROL.0);
                let shift = key_down(VK_SHIFT.0);
                h.runtime.use_engine_measure(&h.engine);
                h.runtime.key_down(key, ctrl, shift);
                sync_floating_popup(h);
            }
            LRESULT(0)
        }
        WM_IME_STARTCOMPOSITION => {
            if let Some(h) = host() {
                h.runtime.ime_start(hwnd);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_IME_COMPOSITION => {
            if let Some(h) = host() {
                h.runtime.ime_composition(hwnd, lparam.0 as u32);
            }
            LRESULT(0)
        }
        WM_IME_ENDCOMPOSITION => {
            if let Some(h) = host() {
                h.runtime.ime_end();
            }
            LRESULT(0)
        }
        WM_GETOBJECT => {
            // UI Automation root: hand out our raw element provider for UiaRootObjectId.
            if let Some(res) = crate::uia::handle_wm_getobject(hwnd, wparam, lparam) {
                return res;
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_CLOSE => {
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            crate::uia::uninstall(hwnd);
            unsafe {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
