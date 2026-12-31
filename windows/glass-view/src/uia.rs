//! Minimal UI Automation (UIA) provider for the declarative host window.
//!
//! Coverage:
//! - Root provider (`IRawElementProviderSimple + IRawElementProviderFragment +
//!   IRawElementProviderFragmentRoot`): `Name` = window title, `ControlType` =
//!   `UIA_WindowControlTypeId`, `BoundingRectangle` = window rect in screen pixels,
//!   `IsKeyboardFocusable`, `IsEnabled`, `IsControlElement` / `IsContentElement`,
//!   `ProcessId`, `FrameworkId` (`"GlassUI"`), `ClassName`.
//! - Child fragments: keyed (`.key(..)`) / focusable nodes exposed by the runtime through
//!   [`crate::runtime::Runtime::uia_nodes`] (name = tooltip / button label / text / input
//!   value / placeholder / key; control type Button / Edit / CheckBox / Slider / Text;
//!   bounding rect in screen pixels). `Navigate` supports
//!   Parent / FirstChild / LastChild / NextSibling / PreviousSibling.
//!
//! Not covered: UIA patterns (Invoke / Value / Toggle / RangeValue), text ranges,
//! selection, events, off-process marshalling of anything beyond the standard proxy.

use std::sync::{Arc, Mutex, OnceLock};

use windows::core::{implement, Result};
use windows::Win32::Foundation::{
    E_INVALIDARG, E_NOTIMPL, HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows::Win32::System::Com::SAFEARRAY;
use windows::Win32::System::Ole::{SafeArrayCreateVector, SafeArrayPutElement};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::System::Variant::{InitVariantFromDoubleArray, VARIANT, VT_I4};
use windows::Win32::UI::Accessibility::{
    IRawElementProviderFragment, IRawElementProviderFragmentRoot,
    IRawElementProviderFragmentRoot_Impl, IRawElementProviderFragment_Impl,
    IRawElementProviderSimple, IRawElementProviderSimple_Impl, NavigateDirection,
    NavigateDirection_FirstChild, NavigateDirection_LastChild, NavigateDirection_NextSibling,
    NavigateDirection_Parent, NavigateDirection_PreviousSibling, ProviderOptions,
    ProviderOptions_ServerSideProvider, ProviderOptions_UseComThreading, UiaAppendRuntimeId,
    UiaRect, UiaReturnRawElementProvider, UiaRootObjectId, UIA_BoundingRectanglePropertyId,
    UIA_ButtonControlTypeId, UIA_CheckBoxControlTypeId, UIA_ClassNamePropertyId,
    UIA_ControlTypePropertyId,     UIA_EditControlTypeId, UIA_FrameworkIdPropertyId,
    UIA_GroupControlTypeId, UIA_HasKeyboardFocusPropertyId, UIA_IsContentElementPropertyId,
    UIA_IsControlElementPropertyId, UIA_IsEnabledPropertyId,
    UIA_IsKeyboardFocusablePropertyId, UIA_IsOffscreenPropertyId, UIA_NamePropertyId,
    UIA_PATTERN_ID, UIA_ProcessIdPropertyId, UIA_ProviderDescriptionPropertyId,
    UIA_PROPERTY_ID, UIA_SliderControlTypeId, UIA_TextControlTypeId, UIA_WindowControlTypeId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, SetForegroundWindow,
};

/// One child fragment exposed to UIA (already in screen pixels).
#[derive(Debug, Clone)]
pub struct UiaChild {
    pub name: String,
    /// `UIA_*ControlTypeId.0` (e.g. `UIA_ButtonControlTypeId.0`).
    pub control_type: i32,
    /// Screen pixel rectangle `(left, top, width, height)`.
    pub rect: (f64, f64, f64, f64),
    pub focusable: bool,
    pub enabled: bool,
    pub focused: bool,
}

type Snapshot = Arc<Mutex<Vec<UiaChild>>>;

struct SendProvider(IRawElementProviderSimple);
// SAFETY: the provider is our own in-process COM object; it only reads an HWND and the
// snapshot mutex, and is invoked on the UI thread (or marshalled by UIA).
unsafe impl Send for SendProvider {}

struct Installed {
    hwnd: isize,
    provider: SendProvider,
    snapshot: Snapshot,
}

static INSTALLED: OnceLock<Mutex<Option<Installed>>> = OnceLock::new();

fn slot() -> &'static Mutex<Option<Installed>> {
    INSTALLED.get_or_init(|| Mutex::new(None))
}

fn win(hwnd: isize) -> HWND {
    HWND(hwnd as *mut core::ffi::c_void)
}

fn window_title(hwnd: isize) -> String {
    unsafe {
        let len = GetWindowTextLengthW(win(hwnd));
        let mut buf = vec![0u16; (len.max(1) + 1) as usize];
        let n = GetWindowTextW(win(hwnd), &mut buf);
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }
}

fn window_rect(hwnd: isize) -> RECT {
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(win(hwnd), &mut r);
    }
    r
}

fn bounding_variant(l: f64, t: f64, w: f64, h: f64) -> Result<VARIANT> {
    unsafe { InitVariantFromDoubleArray(&[l, t, w, h]) }
}

fn rect_bounds(r: RECT) -> (f64, f64, f64, f64) {
    (
        r.left as f64,
        r.top as f64,
        (r.right - r.left).max(0) as f64,
        (r.bottom - r.top).max(0) as f64,
    )
}

/// Runtime ID array `[UiaAppendRuntimeId, tag]` or `[UiaAppendRuntimeId, tag, index]`.
fn runtime_id(tag: i32, index: Option<i32>) -> Result<*mut SAFEARRAY> {
    unsafe {
        let count = if index.is_some() { 3 } else { 2 };
        let psa = SafeArrayCreateVector(VT_I4, 0, count);
        if psa.is_null() {
            return Err(E_INVALIDARG.into());
        }
        let ids = [UiaAppendRuntimeId as i32, tag, index.unwrap_or(0)];
        for (i, v) in ids.iter().enumerate().take(count as usize) {
            let idx = i as i32;
            let _ = SafeArrayPutElement(psa, &idx as *const i32, v as *const i32 as *const _);
        }
        Ok(psa)
    }
}

const ROOT_RUNTIME_TAG: i32 = 0x4755; // "GU"

#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IRawElementProviderFragmentRoot
)]
struct RootProvider {
    hwnd: isize,
    snapshot: Snapshot,
}

impl RootProvider_Impl {
    fn snapshot_children(&self) -> Vec<UiaChild> {
        self.snapshot.lock().map(|v| v.clone()).unwrap_or_default()
    }
    fn child_at(&self, index: usize) -> Result<IRawElementProviderFragment> {
        let len = self.snapshot_children().len();
        if index >= len {
            return Err(E_INVALIDARG.into());
        }
        let child = ChildProvider {
            hwnd: self.hwnd,
            index,
            snapshot: self.snapshot.clone(),
        };
        Ok(child.into())
    }
    fn as_root(&self) -> IRawElementProviderFragmentRoot {
        let root = RootProvider {
            hwnd: self.hwnd,
            snapshot: self.snapshot.clone(),
        };
        root.into()
    }
}

fn root_property(hwnd: isize, propertyid: UIA_PROPERTY_ID) -> Result<VARIANT> {
    let id = propertyid.0;
    let v = if id == UIA_NamePropertyId.0 {
        VARIANT::from(window_title(hwnd).as_str())
    } else if id == UIA_ControlTypePropertyId.0 {
        VARIANT::from(UIA_WindowControlTypeId.0)
    } else if id == UIA_BoundingRectanglePropertyId.0 {
        let (l, t, w, h) = rect_bounds(window_rect(hwnd));
        bounding_variant(l, t, w, h)?
    } else if id == UIA_IsKeyboardFocusablePropertyId.0 {
        VARIANT::from(true)
    } else if id == UIA_IsEnabledPropertyId.0
        || id == UIA_IsControlElementPropertyId.0
        || id == UIA_IsContentElementPropertyId.0
    {
        VARIANT::from(true)
    } else if id == UIA_HasKeyboardFocusPropertyId.0 {
        VARIANT::from(unsafe { GetForegroundWindow() } == win(hwnd))
    } else if id == UIA_ProcessIdPropertyId.0 {
        VARIANT::from(unsafe { GetCurrentProcessId() } as i32)
    } else if id == UIA_FrameworkIdPropertyId.0 {
        VARIANT::from("GlassUI")
    } else if id == UIA_ClassNamePropertyId.0 {
        VARIANT::from("GlassUIViewHost")
    } else if id == UIA_ProviderDescriptionPropertyId.0 {
        VARIANT::from("GlassUI declarative root provider")
    } else {
        VARIANT::default()
    };
    Ok(v)
}

impl IRawElementProviderSimple_Impl for RootProvider_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(ProviderOptions_ServerSideProvider | ProviderOptions_UseComThreading)
    }
    fn GetPatternProvider(&self, _patternid: UIA_PATTERN_ID) -> Result<windows::core::IUnknown> {
        Err(E_INVALIDARG.into())
    }
    fn GetPropertyValue(&self, propertyid: UIA_PROPERTY_ID) -> Result<VARIANT> {
        root_property(self.hwnd, propertyid)
    }
    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        Err(E_NOTIMPL.into())
    }
}

impl IRawElementProviderFragment_Impl for RootProvider_Impl {
    fn Navigate(&self, direction: NavigateDirection) -> Result<IRawElementProviderFragment> {
        if direction == NavigateDirection_FirstChild {
            return self.child_at(0);
        }
        if direction == NavigateDirection_LastChild {
            let len = self.snapshot_children().len();
            if len == 0 {
                return Err(E_INVALIDARG.into());
            }
            return self.child_at(len - 1);
        }
        Err(E_INVALIDARG.into())
    }
    fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
        runtime_id(ROOT_RUNTIME_TAG, None)
    }
    fn BoundingRectangle(&self) -> Result<UiaRect> {
        let (left, top, width, height) = rect_bounds(window_rect(self.hwnd));
        Ok(UiaRect {
            left,
            top,
            width,
            height,
        })
    }
    fn GetEmbeddedFragmentRoots(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }
    fn SetFocus(&self) -> Result<()> {
        unsafe {
            let _ = SetForegroundWindow(win(self.hwnd));
        }
        Ok(())
    }
    fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
        Ok(self.as_root())
    }
}

impl IRawElementProviderFragmentRoot_Impl for RootProvider_Impl {
    fn ElementProviderFromPoint(&self, x: f64, y: f64) -> Result<IRawElementProviderFragment> {
        let children = self.snapshot_children();
        for (i, c) in children.iter().enumerate() {
            let (l, t, w, h) = c.rect;
            if x >= l && x < l + w && y >= t && y < t + h {
                return self.child_at(i);
            }
        }
        let root = RootProvider {
            hwnd: self.hwnd,
            snapshot: self.snapshot.clone(),
        };
        Ok(root.into())
    }
    fn GetFocus(&self) -> Result<IRawElementProviderFragment> {
        let children = self.snapshot_children();
        if let Some(i) = children.iter().position(|c| c.focused) {
            return self.child_at(i);
        }
        let root = RootProvider {
            hwnd: self.hwnd,
            snapshot: self.snapshot.clone(),
        };
        Ok(root.into())
    }
}

#[implement(IRawElementProviderSimple, IRawElementProviderFragment)]
struct ChildProvider {
    hwnd: isize,
    index: usize,
    snapshot: Snapshot,
}

impl ChildProvider_Impl {
    fn me(&self) -> Option<UiaChild> {
        self.snapshot.lock().ok().and_then(|v| v.get(self.index).cloned())
    }
    fn len(&self) -> usize {
        self.snapshot.lock().map(|v| v.len()).unwrap_or(0)
    }
    fn root(&self) -> IRawElementProviderFragmentRoot {
        let root = RootProvider {
            hwnd: self.hwnd,
            snapshot: self.snapshot.clone(),
        };
        root.into()
    }
    fn child_at(&self, index: usize) -> Result<IRawElementProviderFragment> {
        if index >= self.len() {
            return Err(E_INVALIDARG.into());
        }
        let child = ChildProvider {
            hwnd: self.hwnd,
            index,
            snapshot: self.snapshot.clone(),
        };
        Ok(child.into())
    }
}

impl IRawElementProviderSimple_Impl for ChildProvider_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(ProviderOptions_ServerSideProvider | ProviderOptions_UseComThreading)
    }
    fn GetPatternProvider(&self, _patternid: UIA_PATTERN_ID) -> Result<windows::core::IUnknown> {
        Err(E_INVALIDARG.into())
    }
    fn GetPropertyValue(&self, propertyid: UIA_PROPERTY_ID) -> Result<VARIANT> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        let id = propertyid.0;
        let v = if id == UIA_NamePropertyId.0 {
            VARIANT::from(c.name.as_str())
        } else if id == UIA_ControlTypePropertyId.0 {
            VARIANT::from(c.control_type)
        } else if id == UIA_BoundingRectanglePropertyId.0 {
            let (l, t, w, h) = c.rect;
            bounding_variant(l, t, w, h)?
        } else if id == UIA_IsKeyboardFocusablePropertyId.0 {
            VARIANT::from(c.focusable)
        } else if id == UIA_IsEnabledPropertyId.0 {
            VARIANT::from(c.enabled)
        } else if id == UIA_HasKeyboardFocusPropertyId.0 {
            VARIANT::from(c.focused)
        } else if id == UIA_IsControlElementPropertyId.0
            || id == UIA_IsContentElementPropertyId.0
        {
            VARIANT::from(true)
        } else if id == UIA_IsOffscreenPropertyId.0 {
            VARIANT::from(false)
        } else if id == UIA_FrameworkIdPropertyId.0 {
            VARIANT::from("GlassUI")
        } else {
            VARIANT::default()
        };
        Ok(v)
    }
    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        Err(E_NOTIMPL.into())
    }
}

impl IRawElementProviderFragment_Impl for ChildProvider_Impl {
    fn Navigate(&self, direction: NavigateDirection) -> Result<IRawElementProviderFragment> {
        if direction == NavigateDirection_Parent {
            let root = RootProvider {
                hwnd: self.hwnd,
                snapshot: self.snapshot.clone(),
            };
            return Ok(root.into());
        }
        if direction == NavigateDirection_NextSibling {
            return self.child_at(self.index + 1);
        }
        if direction == NavigateDirection_PreviousSibling {
            if self.index == 0 {
                return Err(E_INVALIDARG.into());
            }
            return self.child_at(self.index - 1);
        }
        Err(E_INVALIDARG.into())
    }
    fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
        runtime_id(ROOT_RUNTIME_TAG, Some(self.index as i32 + 1))
    }
    fn BoundingRectangle(&self) -> Result<UiaRect> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        let (left, top, width, height) = c.rect;
        Ok(UiaRect {
            left,
            top,
            width,
            height,
        })
    }
    fn GetEmbeddedFragmentRoots(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }
    fn SetFocus(&self) -> Result<()> {
        Ok(())
    }
    fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
        Ok(self.root())
    }
}

/// Installs (or refreshes) the root provider for `hwnd` and returns the shared child
/// snapshot for the host to update every frame.
pub fn install(hwnd: HWND) -> Arc<Mutex<Vec<UiaChild>>> {
    let raw = hwnd.0 as isize;
    let mut guard = slot().lock().unwrap();
    if let Some(inst) = guard.as_ref() {
        if inst.hwnd == raw {
            return inst.snapshot.clone();
        }
    }
    let snapshot: Snapshot = Arc::new(Mutex::new(Vec::new()));
    let provider: IRawElementProviderSimple = RootProvider {
        hwnd: raw,
        snapshot: snapshot.clone(),
    }
    .into();
    *guard = Some(Installed {
        hwnd: raw,
        provider: SendProvider(provider),
        snapshot: snapshot.clone(),
    });
    snapshot
}

/// Raw root provider for `hwnd` when installed (COM-level inspection / tests).
pub fn provider_for(hwnd: HWND) -> Option<IRawElementProviderSimple> {
    let raw = hwnd.0 as isize;
    let guard = slot().lock().unwrap();
    guard
        .as_ref()
        .filter(|i| i.hwnd == raw)
        .map(|i| i.provider.0.clone())
}

/// Replaces the child fragment snapshot for `hwnd` (no-op when not installed).
pub fn set_children(hwnd: HWND, children: Vec<UiaChild>) {
    let raw = hwnd.0 as isize;
    let guard = slot().lock().unwrap();
    if let Some(inst) = guard.as_ref() {
        if inst.hwnd == raw {
            if let Ok(mut v) = inst.snapshot.lock() {
                *v = children;
            }
        }
    }
}

/// Releases the provider for `hwnd` (called on `WM_DESTROY`).
pub fn uninstall(hwnd: HWND) {
    let raw = hwnd.0 as isize;
    let mut guard = slot().lock().unwrap();
    if guard.as_ref().map(|i| i.hwnd == raw).unwrap_or(false) {
        *guard = None;
    }
}

/// Handles `WM_GETOBJECT` when the client asks for the root UIA object (`lparam ==
/// UiaRootObjectId`): installs the provider lazily and returns `UiaReturnRawElementProvider`.
/// Returns `None` for any other object id so the caller can fall through to `DefWindowProcW`.
pub fn handle_wm_getobject(hwnd: HWND, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    if lparam.0 as i32 != UiaRootObjectId {
        return None;
    }
    let _ = install(hwnd);
    let guard = slot().lock().unwrap();
    let inst = guard.as_ref()?;
    if inst.hwnd != hwnd.0 as isize {
        return None;
    }
    let provider = inst.provider.0.clone();
    drop(guard);
    Some(unsafe { UiaReturnRawElementProvider(hwnd, wparam, lparam, &provider) })
}

/// Control-type ids used by the runtime mapping (`Runtime::uia_nodes`).
pub mod control_types {
    use super::{
        UIA_ButtonControlTypeId, UIA_CheckBoxControlTypeId, UIA_EditControlTypeId,
        UIA_GroupControlTypeId, UIA_SliderControlTypeId, UIA_TextControlTypeId,
    };
    pub const GROUP: i32 = UIA_GroupControlTypeId.0;
    pub const BUTTON: i32 = UIA_ButtonControlTypeId.0;
    pub const EDIT: i32 = UIA_EditControlTypeId.0;
    pub const CHECKBOX: i32 = UIA_CheckBoxControlTypeId.0;
    pub const SLIDER: i32 = UIA_SliderControlTypeId.0;
    pub const TEXT: i32 = UIA_TextControlTypeId.0;
}
