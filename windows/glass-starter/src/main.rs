//! GlassUI Starter — 可运行的最小声明式桌面宿主模板。
//!
//! 运行：`cargo run -p glass-starter`
//! 截图：`cargo run -p glass-starter -- --shot ..\starter-smoke.png`
//! 选项：`--shot <png>`、`--dark`、`--page 0|1`、`--blank`、`--sheet`、`--details`、`--confirm`。

mod app;
mod blank;
mod host;

use std::time::Instant;

use app::AppState;
use glass_ui::smooth_liquid::{self, glass_worker};
use glass_ui::{shutdown_glass_runtime, SidebarLiquid};
use glass_win::GlassEngine;
use host::Host;
use windows::core::Result;
use windows::Win32::Foundation::RECT;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, ShowWindow, SW_SHOW};

#[derive(Default)]
struct Cli {
    shot: Option<String>,
    dark: bool,
    page: Option<usize>,
    blank: bool,
    sheet: bool,
    details: bool,
    confirm: bool,
}

fn parse_cli() -> Cli {
    let args: Vec<String> = std::env::args().collect();
    let mut cli = Cli::default();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--shot" if i + 1 < args.len() => { cli.shot = Some(args[i + 1].clone()); i += 1; }
            "--dark" => cli.dark = true,
            "--page" if i + 1 < args.len() => { cli.page = args[i + 1].parse().ok(); i += 1; }
            "--blank" => cli.blank = true,
            "--sheet" => cli.sheet = true,
            "--details" => cli.details = true,
            "--confirm" => cli.confirm = true,
            other => eprintln!("未知参数：{other}（--shot <png> --dark --page <0|1> --blank --sheet --details --confirm）"),
        }
        i += 1;
    }
    cli
}

fn main() -> Result<()> {
    // live-liquid 运行时会用 `--glass-worker` 重新拉起本 exe（无窗口的捕获子进程）。
    if std::env::args().nth(1).as_deref() == Some("--glass-worker") {
        let _ = glass_worker();
        return Ok(());
    }
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let cli = parse_cli();
    let hinstance = unsafe { GetModuleHandleW(None)? };
    let hwnd = host::create_window(hinstance, cli.dark)?;

    let dpi = unsafe { GetDpiForWindow(hwnd) as f32 }.max(96.0);
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    let (w, hh) = (
        (rc.right - rc.left).max(1) as u32,
        (rc.bottom - rc.top).max(1) as u32,
    );
    let engine = GlassEngine::new(hwnd, w, hh, dpi)?;
    let mut app = AppState::new(
        w as f32 / engine.dpi_scale,
        hh as f32 / engine.dpi_scale,
        cli.dark,
        cli.shot.is_some(),
    );
    if let Some(page) = cli.page {
        app.set_page(page);
    }
    if cli.blank {
        app.set_blank();
    }
    if cli.sheet {
        app.open_sheet();
    }
    if cli.details {
        app.expand_details();
    }
    if cli.confirm {
        app.open_confirm();
    }

    let mut host_box = Box::new(Host {
        engine,
        app,
        sidebar_liquid: SidebarLiquid::new(),
        shot: cli.shot.clone(),
        last_frame: Instant::now(),
    });
    host::install_host(&mut host_box);

    // 截图模式：不显示窗口，先渲染并提交一帧暖帧，再渲染稳态帧但不 present；
    // capture_after_present 会先把当前 backbuffer 拷到 staging，再 present 并写 PNG，
    // 因此截到的正是最后一帧（不像 capture_png 在 present 后会读到翻转回收的旧缓冲）。
    if let Some(path) = cli.shot {
        host::render_now(&mut host_box, hwnd);
        host::render_without_present(&mut host_box, hwnd);
        let capture = host_box.engine.capture_after_present(&path, false);
        if capture.is_ok() {
            println!("Saved screenshot to {path}");
        }
        host::uninstall_host();
        let Host {
            ref mut engine,
            ref mut sidebar_liquid,
            ..
        } = *host_box;
        shutdown_glass_runtime(engine, sidebar_liquid, None);
        drop(host_box);
        capture?;
        return Ok(());
    }

    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
    }
    smooth_liquid::glass_soon();
    host::sync_sidebar_liquid(&mut host_box, hwnd);
    host::render_now(&mut host_box, hwnd);

    host::run_message_loop(hwnd);
    host::uninstall_host();
    let Host {
        ref mut engine,
        ref mut sidebar_liquid,
        ..
    } = *host_box;
    shutdown_glass_runtime(engine, sidebar_liquid, None);
    drop(host_box);
    Ok(())
}
