//! UI Automation (UIA) provider for the declarative host window.
//!
//! Coverage:
//! - Root provider (`IRawElementProviderSimple + IRawElementProviderFragment +
//!   IRawElementProviderFragmentRoot`): window title, `ControlType` = `UIA_WindowControlTypeId`,
//!   bounding rect in screen pixels, `FrameworkId` (`"GlassUI"`), `ProcessId`, `ClassName`.
//! - Hierarchical child fragments projected from [`crate::semantics::SemanticTree`], supporting
//!   `Parent` / `FirstChild` / `LastChild` / `NextSibling` / `PreviousSibling` navigation,
//!   stable `node_id` runtime ids, `HelpText` / `Value` / `IsDialog`, and UIA patterns
//!   (`IInvokeProvider`, `IToggleProvider`, `IValueProvider`, `IRangeValueProvider`) dispatched
//!   back to the UI thread with `WM_APP_WAKE`.
//! - Structure-changed & focus-changed automation events via `UiaRaise*`.
//!
//! Not yet covered: `ISelectionItemProvider`, `IExpandCollapseProvider`, `ITextProvider`,
//! custom UIA actions, multi-window per-HWND provider instances, and real `IsOffscreen` culling.

use std::sync::{Arc, Mutex, OnceLock};

use windows::core::{implement, Interface, IUnknownImpl, Result, BOOL, BSTR, PCWSTR};
use windows::Win32::Foundation::{
    E_INVALIDARG, E_NOTIMPL, HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows::Win32::System::Com::SAFEARRAY;
use windows::Win32::System::Ole::{SafeArrayCreateVector, SafeArrayPutElement};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::System::Variant::{InitVariantFromDoubleArray, VARIANT, VT_I4};
use windows::Win32::UI::Accessibility::{
    IInvokeProvider, IInvokeProvider_Impl, IRangeValueProvider, IRangeValueProvider_Impl,
    IRawElementProviderFragment, IRawElementProviderFragmentRoot,
    IRawElementProviderFragmentRoot_Impl, IRawElementProviderFragment_Impl,
    IRawElementProviderSimple, IRawElementProviderSimple_Impl, IToggleProvider,
    IToggleProvider_Impl, IValueProvider, IValueProvider_Impl, NavigateDirection,
    NavigateDirection_FirstChild, NavigateDirection_LastChild, NavigateDirection_NextSibling,
    NavigateDirection_Parent, NavigateDirection_PreviousSibling, ProviderOptions,
    ProviderOptions_ServerSideProvider, ProviderOptions_UseComThreading,
    StructureChangeType_ChildrenInvalidated, ToggleState, ToggleState_Off, ToggleState_On,
    UiaAppendRuntimeId, UiaClientsAreListening, UiaRaiseAutomationEvent,
    UiaRaiseStructureChangedEvent, UiaRect, UiaReturnRawElementProvider, UiaRootObjectId,
    UIA_AutomationFocusChangedEventId, UIA_BoundingRectanglePropertyId, UIA_ButtonControlTypeId,
    UIA_CheckBoxControlTypeId, UIA_ClassNamePropertyId, UIA_ControlTypePropertyId,
    UIA_EditControlTypeId, UIA_FrameworkIdPropertyId, UIA_GroupControlTypeId,
    UIA_HasKeyboardFocusPropertyId, UIA_HelpTextPropertyId, UIA_ImageControlTypeId,
    UIA_InvokePatternId, UIA_IsContentElementPropertyId, UIA_IsControlElementPropertyId,
    UIA_IsDialogPropertyId, UIA_IsEnabledPropertyId, UIA_IsKeyboardFocusablePropertyId,
    UIA_IsOffscreenPropertyId, UIA_ListControlTypeId, UIA_ListItemControlTypeId,
    UIA_MenuControlTypeId, UIA_NamePropertyId, UIA_PATTERN_ID, UIA_ProcessIdPropertyId,
    UIA_ProgressBarControlTypeId, UIA_ProviderDescriptionPropertyId, UIA_PROPERTY_ID,
    UIA_RangeValuePatternId, UIA_SliderControlTypeId, UIA_TabItemControlTypeId,
    UIA_TextControlTypeId, UIA_TogglePatternId, UIA_ValuePatternId, UIA_ValueValuePropertyId,
    UIA_WindowControlTypeId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, PostMessageW,
    SetForegroundWindow,
};

/// Matches `WM_APP_WAKE` in `host.rs` so queued UIA actions execute promptly on the UI thread.
const WM_APP_WAKE: u32 = 0x8000 + 1;

/// Accessibility action queued by a UIA client (Invoke / Toggle / Value / RangeValue / Focus)
/// for the UI thread's `Runtime` to execute safely on the next tick.
#[derive(Debug, Clone, PartialEq)]
pub enum UiaAction {
    Focus(u32),
    Invoke(u32),
    Toggle(u32),
    SetValue(u32, String),
    SetRangeValue(u32, f64),
}

static PENDING_ACTIONS: OnceLock<Mutex<Vec<UiaAction>>> = OnceLock::new();

fn action_queue() -> &'static Mutex<Vec<UiaAction>> {
    PENDING_ACTIONS.get_or_init(|| Mutex::new(Vec::new()))
}

fn enqueue_action(hwnd: isize, action: UiaAction) {
    if let Ok(mut q) = action_queue().lock() {
        q.push(action);
    }
    if hwnd != 0 {
        unsafe {
            let _ = PostMessageW(Some(win(hwnd)), WM_APP_WAKE, WPARAM(0), LPARAM(0));
        }
    }
}

/// Drains all UIA client actions queued since the last UI tick.
pub fn drain_actions() -> Vec<UiaAction> {
    action_queue()
        .lock()
        .map(|mut q| std::mem::take(&mut *q))
        .unwrap_or_default()
}

/// One fragment exposed to UIA (already in screen pixels), preserving semantic tree hierarchy.
#[derive(Debug, Clone)]
pub struct UiaChild {
    /// Stable retained runtime node id (0 for synthetic test fragments).
    pub node_id: u32,
    pub name: String,
    /// `UIA_*ControlTypeId.0` (e.g. `UIA_ButtonControlTypeId.0`).
    pub control_type: i32,
    /// Screen pixel rectangle `(left, top, width, height)`.
    pub rect: (f64, f64, f64, f64),
    pub focusable: bool,
    pub enabled: bool,
    pub focused: bool,
    /// Index of the parent fragment inside the snapshot, or `None` for root-level fragments.
    pub parent_idx: Option<usize>,
    /// Indices of child fragments inside the snapshot in semantic order.
    pub children: Vec<usize>,
    /// Accessible help/hint text (`UIA_HelpTextPropertyId`).
    pub help_text: Option<String>,
    /// Accessible value string (`UIA_ValueValuePropertyId` & `IValueProvider`).
    pub value: Option<String>,
    /// Whether this fragment belongs to a modal dialog/sheet presentation (`UIA_IsDialogPropertyId`).
    pub is_modal: bool,
    /// Whether this fragment supports `IInvokeProvider`.
    pub can_invoke: bool,
    /// Current toggle state for `IToggleProvider` (`Some(true/false)` when toggleable).
    pub toggle_state: Option<bool>,
    /// Numeric range `(current, min, max)` for `IRangeValueProvider` (`Slider`).
    pub range_value: Option<(f64, f64, f64)>,
}

/// Converts a [`crate::semantics::SemanticTree`] into a hierarchical UIA snapshot in screen pixels.
pub fn from_semantic_tree(
    tree: &crate::semantics::SemanticTree,
    origin_px: (f64, f64),
    dpi_scale: f64,
) -> Vec<UiaChild> {
    use std::collections::HashMap;
    let id_to_idx: HashMap<u32, usize> = tree
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id, i))
        .collect();
    tree.nodes
        .iter()
        .map(|n| UiaChild {
            node_id: n.id,
            name: if !n.label.is_empty() {
                n.label.clone()
            } else {
                n.key.clone().unwrap_or_default()
            },
            control_type: n.role.to_uia_control_type(),
            rect: (
                origin_px.0 + n.geometry.x as f64 * dpi_scale,
                origin_px.1 + n.geometry.y as f64 * dpi_scale,
                n.geometry.w as f64 * dpi_scale,
                n.geometry.h as f64 * dpi_scale,
            ),
            focusable: n.focusable,
            enabled: n.state.enabled,
            focused: n.state.focused,
            parent_idx: n.parent.and_then(|pid| id_to_idx.get(&pid).copied()),
            children: n
                .children
                .iter()
                .filter_map(|cid| id_to_idx.get(cid).copied())
                .collect(),
            help_text: n.hint.clone(),
            value: n.value.clone(),
            is_modal: n.state.modal,
            can_invoke: n.actions.contains(&crate::semantics::SemanticAction::Activate),
            toggle_state: n.state.checked,
            range_value: n.range_value,
        })
        .collect()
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
    } else if id == UIA_IsKeyboardFocusablePropertyId.0
        || id == UIA_IsEnabledPropertyId.0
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
        let children = self.snapshot_children();
        let top_indices: Vec<usize> = children
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.parent_idx.is_none().then_some(i))
            .collect();
        if direction == NavigateDirection_FirstChild {
            let Some(&first) = top_indices.first() else {
                return Err(E_INVALIDARG.into());
            };
            return self.child_at(first);
        }
        if direction == NavigateDirection_LastChild {
            let Some(&last) = top_indices.last() else {
                return Err(E_INVALIDARG.into());
            };
            return self.child_at(last);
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
        // Walk in reverse so topmost overlays and deepest child leaves win hit-testing.
        for (i, c) in children.iter().enumerate().rev() {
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

#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IInvokeProvider,
    IToggleProvider,
    IValueProvider,
    IRangeValueProvider
)]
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
    fn GetPatternProvider(&self, patternid: UIA_PATTERN_ID) -> Result<windows::core::IUnknown> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        if patternid == UIA_InvokePatternId && c.can_invoke {
            return self.as_interface::<IInvokeProvider>().cast();
        }
        if patternid == UIA_TogglePatternId && c.toggle_state.is_some() {
            return self.as_interface::<IToggleProvider>().cast();
        }
        if patternid == UIA_ValuePatternId && c.value.is_some() {
            return self.as_interface::<IValueProvider>().cast();
        }
        if patternid == UIA_RangeValuePatternId && c.range_value.is_some() {
            return self.as_interface::<IRangeValueProvider>().cast();
        }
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
        } else if id == UIA_HelpTextPropertyId.0 {
            VARIANT::from(c.help_text.as_deref().unwrap_or(""))
        } else if id == UIA_ValueValuePropertyId.0 {
            VARIANT::from(c.value.as_deref().unwrap_or(""))
        } else if id == UIA_IsDialogPropertyId.0 {
            VARIANT::from(c.is_modal)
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
        let snapshot = self.snapshot.lock().map(|v| v.clone()).unwrap_or_default();
        let Some(me) = snapshot.get(self.index) else {
            return Err(E_INVALIDARG.into());
        };
        if direction == NavigateDirection_Parent {
            if let Some(pidx) = me.parent_idx {
                return self.child_at(pidx);
            }
            let root = RootProvider {
                hwnd: self.hwnd,
                snapshot: self.snapshot.clone(),
            };
            return Ok(root.into());
        }
        if direction == NavigateDirection_FirstChild {
            let Some(&first) = me.children.first() else {
                return Err(E_INVALIDARG.into());
            };
            return self.child_at(first);
        }
        if direction == NavigateDirection_LastChild {
            let Some(&last) = me.children.last() else {
                return Err(E_INVALIDARG.into());
            };
            return self.child_at(last);
        }
        let siblings: Vec<usize> = match me.parent_idx {
            Some(pidx) => snapshot
                .get(pidx)
                .map(|p| p.children.clone())
                .unwrap_or_default(),
            None => snapshot
                .iter()
                .enumerate()
                .filter_map(|(i, c)| c.parent_idx.is_none().then_some(i))
                .collect(),
        };
        let pos = siblings.iter().position(|&idx| idx == self.index);
        if direction == NavigateDirection_NextSibling {
            if let Some(p) = pos {
                if let Some(&next) = siblings.get(p + 1) {
                    return self.child_at(next);
                }
            }
            return Err(E_INVALIDARG.into());
        }
        if direction == NavigateDirection_PreviousSibling {
            if let Some(p) = pos {
                if p > 0 {
                    return self.child_at(siblings[p - 1]);
                }
            }
            return Err(E_INVALIDARG.into());
        }
        Err(E_INVALIDARG.into())
    }
    fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
        let stable_id = self
            .me()
            .filter(|c| c.node_id != 0)
            .map(|c| c.node_id as i32)
            .unwrap_or(self.index as i32 + 1);
        runtime_id(ROOT_RUNTIME_TAG, Some(stable_id))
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
        if let Some(c) = self.me() {
            if c.node_id != 0 {
                enqueue_action(self.hwnd, UiaAction::Focus(c.node_id));
            }
        }
        Ok(())
    }
    fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
        Ok(self.root())
    }
}

impl IInvokeProvider_Impl for ChildProvider_Impl {
    fn Invoke(&self) -> Result<()> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        if !c.enabled {
            return Err(E_INVALIDARG.into());
        }
        if c.node_id != 0 {
            enqueue_action(self.hwnd, UiaAction::Invoke(c.node_id));
        }
        Ok(())
    }
}

impl IToggleProvider_Impl for ChildProvider_Impl {
    fn Toggle(&self) -> Result<()> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        if !c.enabled {
            return Err(E_INVALIDARG.into());
        }
        if c.node_id != 0 {
            enqueue_action(self.hwnd, UiaAction::Toggle(c.node_id));
        }
        Ok(())
    }

    fn ToggleState(&self) -> Result<ToggleState> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        Ok(if c.toggle_state.unwrap_or(false) {
            ToggleState_On
        } else {
            ToggleState_Off
        })
    }
}

impl IValueProvider_Impl for ChildProvider_Impl {
    fn SetValue(&self, val: &PCWSTR) -> Result<()> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        if !c.enabled {
            return Err(E_INVALIDARG.into());
        }
        if c.node_id != 0 {
            let text = unsafe { val.to_string().unwrap_or_default() };
            enqueue_action(self.hwnd, UiaAction::SetValue(c.node_id, text));
        }
        Ok(())
    }

    fn Value(&self) -> Result<BSTR> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        Ok(BSTR::from(c.value.as_deref().unwrap_or("")))
    }

    fn IsReadOnly(&self) -> Result<BOOL> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        Ok(BOOL::from(!c.enabled))
    }
}

impl IRangeValueProvider_Impl for ChildProvider_Impl {
    fn SetValue(&self, val: f64) -> Result<()> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        if !c.enabled || c.range_value.is_none() {
            return Err(E_INVALIDARG.into());
        }
        if c.node_id != 0 && val.is_finite() {
            enqueue_action(self.hwnd, UiaAction::SetRangeValue(c.node_id, val));
        }
        Ok(())
    }

    fn Value(&self) -> Result<f64> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        Ok(c.range_value.map(|(v, _, _)| v).unwrap_or(0.0))
    }

    fn IsReadOnly(&self) -> Result<BOOL> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        Ok(BOOL::from(!c.enabled))
    }

    fn Maximum(&self) -> Result<f64> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        Ok(c.range_value.map(|(_, _, max)| max).unwrap_or(1.0))
    }

    fn Minimum(&self) -> Result<f64> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        Ok(c.range_value.map(|(_, min, _)| min).unwrap_or(0.0))
    }

    fn LargeChange(&self) -> Result<f64> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        let span = c.range_value.map(|(_, min, max)| (max - min).abs()).unwrap_or(1.0);
        Ok((span * 0.1).max(0.01))
    }

    fn SmallChange(&self) -> Result<f64> {
        let Some(c) = self.me() else {
            return Err(E_INVALIDARG.into());
        };
        let span = c.range_value.map(|(_, min, max)| (max - min).abs()).unwrap_or(1.0);
        Ok((span * 0.02).max(0.001))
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

/// Replaces the child fragment snapshot for `hwnd` (no-op when not installed) and
/// notifies listening UIA clients of focus / structure changes.
pub fn set_children(hwnd: HWND, children: Vec<UiaChild>) {
    let raw = hwnd.0 as isize;
    let (provider_opt, snapshot_opt, focus_idx, structure_changed) = {
        let guard = slot().lock().unwrap();
        let Some(inst) = guard.as_ref().filter(|i| i.hwnd == raw) else {
            return;
        };
        let mut focus_idx = None;
        let mut structure_changed = false;
        if let Ok(mut v) = inst.snapshot.lock() {
            let old_focus = v.iter().find(|c| c.focused).map(|c| c.node_id);
            let new_focus_pos = children.iter().position(|c| c.focused);
            let new_focus = new_focus_pos.and_then(|i| children.get(i)).map(|c| c.node_id);
            if new_focus != old_focus {
                focus_idx = new_focus_pos;
            }
            structure_changed = v.len() != children.len()
                || v.iter()
                    .zip(children.iter())
                    .any(|(a, b)| a.node_id != b.node_id || a.control_type != b.control_type);
            *v = children;
        }
        (
            Some(inst.provider.0.clone()),
            Some(inst.snapshot.clone()),
            focus_idx,
            structure_changed,
        )
    };
    if unsafe { UiaClientsAreListening().as_bool() } {
        if let (Some(root_prov), Some(snapshot)) = (provider_opt, snapshot_opt) {
            if structure_changed {
                let _ = unsafe {
                    UiaRaiseStructureChangedEvent(
                        &root_prov,
                        StructureChangeType_ChildrenInvalidated,
                        std::ptr::null_mut(),
                        0,
                    )
                };
            }
            if let Some(idx) = focus_idx {
                let child_prov: IRawElementProviderSimple = ChildProvider {
                    hwnd: raw,
                    index: idx,
                    snapshot,
                }
                .into();
                let _ = unsafe {
                    UiaRaiseAutomationEvent(&child_prov, UIA_AutomationFocusChangedEventId)
                };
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

/// Control-type ids used by the semantic-tree UIA bridge (`from_semantic_tree`).
pub mod control_types {
    use super::{
        UIA_ButtonControlTypeId, UIA_CheckBoxControlTypeId, UIA_EditControlTypeId,
        UIA_GroupControlTypeId, UIA_ImageControlTypeId, UIA_ListControlTypeId,
        UIA_ListItemControlTypeId, UIA_MenuControlTypeId, UIA_ProgressBarControlTypeId,
        UIA_SliderControlTypeId, UIA_TabItemControlTypeId, UIA_TextControlTypeId,
        UIA_WindowControlTypeId,
    };
    pub const WINDOW: i32 = UIA_WindowControlTypeId.0;
    pub const GROUP: i32 = UIA_GroupControlTypeId.0;
    pub const BUTTON: i32 = UIA_ButtonControlTypeId.0;
    pub const TAB_ITEM: i32 = UIA_TabItemControlTypeId.0;
    pub const EDIT: i32 = UIA_EditControlTypeId.0;
    pub const CHECKBOX: i32 = UIA_CheckBoxControlTypeId.0;
    pub const SLIDER: i32 = UIA_SliderControlTypeId.0;
    pub const TEXT: i32 = UIA_TextControlTypeId.0;
    pub const LIST: i32 = UIA_ListControlTypeId.0;
    pub const LIST_ITEM: i32 = UIA_ListItemControlTypeId.0;
    pub const MENU: i32 = UIA_MenuControlTypeId.0;
    pub const IMAGE: i32 = UIA_ImageControlTypeId.0;
    pub const PROGRESS: i32 = UIA_ProgressBarControlTypeId.0;
}
