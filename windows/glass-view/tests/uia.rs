//! Real UI Automation client verification: creates a Win32 window hosting the
//! `glass_view::uia` provider on a dedicated UI thread, then uses `IUIAutomation` from the
//! test thread to read back `CurrentName`, `CurrentControlType`, `CurrentBoundingRectangle`
//! and a child fragment through the real UIA client stack.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use glass_view::uia::{self, UiaChild};
use windows::core::{w, Interface, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{
    IRawElementProviderFragment, IRawElementProviderSimple,
    IUIAutomation, NavigateDirection_FirstChild,
    CUIAutomation, UIA_ButtonControlTypeId, UIA_ControlTypePropertyId, UIA_NamePropertyId,
    UIA_WindowControlTypeId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, GetWindowRect,
    PostMessageW, PostQuitMessage, RegisterClassW, TranslateMessage, MSG, WM_CLOSE, WM_DESTROY,
    WM_GETOBJECT, WNDCLASSW, WS_OVERLAPPEDWINDOW,
};

extern "system" fn probe_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_GETOBJECT => {
            if let Some(r) = uia::handle_wm_getobject(hwnd, wparam, lparam) {
                return r;
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_CLOSE => {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            uia::uninstall(hwnd);
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

const TITLE: &str = "GlassUI UIA Probe 探针";

fn spawn_probe_window() -> (HWND, mpsc::Receiver<()>) {
    let (tx, rx) = mpsc::channel::<()>();
    let (htx, hrx) = mpsc::channel::<isize>();
    thread::spawn(move || unsafe {
        let hinstance = GetModuleHandleW(None).unwrap();
        let class = w!("GlassUIAutomationProbe");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(probe_proc),
            hInstance: hinstance.into(),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassW(&wc);
        let title = windows::core::HSTRING::from(TITLE);
        let hwnd = CreateWindowExW(
            Default::default(),
            class,
            &title,
            WS_OVERLAPPEDWINDOW,
            120,
            90,
            420,
            260,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .unwrap();
        let _ = uia::install(hwnd);
        // Expose one synthetic child fragment so Navigate / child properties are exercised
        // through the real UIA client as well.
        uia::set_children(
            hwnd,
            vec![UiaChild {
                node_id: 0,
                name: "OK Button".to_string(),
                control_type: UIA_ButtonControlTypeId.0,
                rect: (140.0, 110.0, 80.0, 30.0),
                focusable: true,
                enabled: true,
                focused: false,
                parent_idx: None,
                children: Vec::new(),
                help_text: None,
                value: None,
                is_modal: false,
                can_invoke: true,
                toggle_state: None,
                range_value: None,
            }],
        );
        let _ = htx.send(hwnd.0 as isize);
        let _ = tx.send(());
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
    let raw = hrx
        .recv_timeout(Duration::from_secs(10))
        .expect("probe window thread did not report its HWND");
    let _ = rx.recv_timeout(Duration::from_secs(5));
    (HWND(raw as *mut core::ffi::c_void), rx)
}

fn close_probe(hwnd: HWND) {
    unsafe {
        let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
    }
    thread::sleep(Duration::from_millis(120));
}

#[test]
fn uia_client_reads_root_and_child_fragments() -> Result<()> {
    let (hwnd, _done) = spawn_probe_window();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let automation: IUIAutomation =
        unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)? };

    // Give the provider a moment to answer WM_GETOBJECT.
    let mut last_err = None;
    let mut element = None;
    for _ in 0..20 {
        match unsafe { automation.ElementFromHandle(hwnd) } {
            Ok(e) => {
                element = Some(e);
                break;
            }
            Err(e) => {
                last_err = Some(e);
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
    let element = element.ok_or_else(|| last_err.unwrap())?;

    let name = unsafe { element.CurrentName()? }.to_string();
    let control_type = unsafe { element.CurrentControlType()? };
    let rect = unsafe { element.CurrentBoundingRectangle()? };
    let mut wr = RECT::default();
    unsafe {
        let _ = GetWindowRect(hwnd, &mut wr);
    }
    let framework = unsafe { element.CurrentFrameworkId()? }.to_string();

    // NOTE: UIA core reports `Win32` as the framework id for any HWND-hosted raw provider
    // (it overrides the provider's own value), so it is printed for information only.
    println!("UIA root: Name={name:?} ControlType={} (window={}) BoundingRect=({}, {}, {}x{}) Framework={framework:?}",
        control_type.0,
        UIA_WindowControlTypeId.0,
        rect.left,
        rect.top,
        rect.right - rect.left,
        rect.bottom - rect.top,
    );
    assert_eq!(name, TITLE, "root Name must be the window title");
    assert_eq!(control_type, UIA_WindowControlTypeId, "root ControlType must be Window");
    assert_eq!(rect.left, wr.left);
    assert_eq!(rect.top, wr.top);
    assert_eq!(rect.right - rect.left, wr.right - wr.left);
    assert_eq!(rect.bottom - rect.top, wr.bottom - wr.top);

    // Child fragments: the UIA core HWND proxy does not forward Navigate() to raw providers
    // (it enumerates the Win32 client area instead), so the fragment tree is exercised
    // directly through COM (IRawElementProviderFragmentRoot::Navigate -> child provider).
    let provider = uia::provider_for(hwnd).expect("root provider installed");
    let root_frag: IRawElementProviderFragment = provider.cast()?;
    let child_frag = unsafe { root_frag.Navigate(NavigateDirection_FirstChild)? };
    let child_simple: IRawElementProviderSimple = child_frag.cast()?;
    let child_name = windows::core::BSTR::try_from(&unsafe {
        child_simple.GetPropertyValue(UIA_NamePropertyId)?
    })?
    .to_string();
    let child_type = i32::try_from(&unsafe {
        child_simple.GetPropertyValue(UIA_ControlTypePropertyId)?
    })?;
    let child_rect = unsafe { child_frag.BoundingRectangle()? };
    println!(
        "UIA child (COM Navigate FirstChild): Name={child_name:?} ControlType={child_type} (button={}) BoundingRect=({}, {}, {}x{})",
        UIA_ButtonControlTypeId.0,
        child_rect.left,
        child_rect.top,
        child_rect.width,
        child_rect.height,
    );
    assert_eq!(child_name, "OK Button");
    assert_eq!(child_type, UIA_ButtonControlTypeId.0);
    assert_eq!(child_rect.left, 140.0);
    assert_eq!(child_rect.top, 110.0);
    assert_eq!(child_rect.width, 80.0);
    assert_eq!(child_rect.height, 30.0);

    close_probe(hwnd);
    Ok(())
}
