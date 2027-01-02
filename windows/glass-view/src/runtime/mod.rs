//! Declarative runtime: owns the app, reconciles element trees into a retained flat
//! node arena, runs layout / hit-testing / focus / text input / animation, and drives
//! rendering. Application code never computes rects or hit regions.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use glass_core::{PressFeedback, Rect, SpringParams, SpringValue, ThemeConfig};
use glass_ui::{
    GlassSearchField, InputSession, SearchFieldFrame, SegmentedState, SliderState, TextInputState,
    ToggleState,
};
use glass_win::GlassEngine;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::DirectWrite::{DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_METRICS};

use crate::element::{
    Action, ActionCxAction, AlertButtonStyle, DragPhase, Element, ElementKind,
    FlagAction, FlagActionCx, KeyEvent, OverlayKind, SpringSpec, StackDir,
};
use crate::layout::{self, LayoutOut, Measured, TextMeasure, TextRequest};
use crate::render;
use crate::state::{observe_read_snapshots, track, AppCx, HookStore, SignalRead, State};
use crate::tree::{flatten_tree, Node, OverlayRoot};
use shell::ShellState;

/// Delay (seconds) before a hovered `.tooltip(..)` appears.
pub const TOOLTIP_DELAY: f32 = 0.5;
/// Default lifetime (seconds) of a `Cx::toast(..)` toast, including fade in / out.
pub const TOAST_DURATION: f32 = 2.4;
/// Fade-in (and fade-out) time of a toast in seconds.
pub const TOAST_FADE: f32 = 0.22;
/// Lower bound accepted by [`ToastOptions::duration`] (keeps fade-in + fade-out intact so a
/// `--shot` settle never lands on an invisible toast).
pub const TOAST_MIN_DURATION: f32 = 0.5;
/// Upper bound accepted by [`ToastOptions::duration`].
pub const TOAST_MAX_DURATION: f32 = 60.0;

/// Semantic flavour of a toast; selects the leading glyph and its theme-aware colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastKind {
    /// Neutral information (default; accent Info glyph).
    #[default]
    Info,
    /// Confirmation (green Check glyph).
    Success,
    /// Warning (amber Warning glyph).
    Warning,
}

/// Callback + label of a toast action button (`ToastOptions::action`).
pub(crate) type ToastAction = (String, Rc<dyn Fn()>);

/// Options for [`Cx::toast_with`] / [`ActionCx::toast_with`] / [`Runtime::toast_with`]:
/// `ToastOptions::new().kind(ToastKind::Success).duration(2.0).action("撤销", || ..)`.
///
/// Toasts are **non-modal**: they never take keyboard focus or block clicks (only their
/// action pill is clickable). At most `Runtime::toast_max_visible()` (default 3) toasts are
/// on screen at once; extra toasts wait in a FIFO queue and slide in as visible ones expire.
#[derive(Clone)]
pub struct ToastOptions {
    pub kind: ToastKind,
    pub duration: f32,
    pub action: Option<ToastAction>,
}

impl Default for ToastOptions {
    fn default() -> Self {
        Self {
            kind: ToastKind::Info,
            duration: TOAST_DURATION,
            action: None,
        }
    }
}

impl std::fmt::Debug for ToastOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToastOptions")
            .field("kind", &self.kind)
            .field("duration", &self.duration)
            .field("action", &self.action.as_ref().map(|(l, _)| l))
            .finish()
    }
}

impl ToastOptions {
    pub fn new() -> Self {
        Self::default()
    }
    /// Leading glyph flavour (Info / Success / Warning).
    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }
    /// Lifetime in seconds, clamped to `TOAST_MIN_DURATION..=TOAST_MAX_DURATION`.
    pub fn duration(mut self, secs: f32) -> Self {
        self.duration = if secs.is_finite() {
            secs.clamp(TOAST_MIN_DURATION, TOAST_MAX_DURATION)
        } else {
            TOAST_DURATION
        };
        self
    }
    /// Adds an action button (`label`) to the right of the message. Clicking it runs `f`
    /// and dismisses the toast.
    pub fn action(mut self, label: impl Into<String>, f: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }
}

/// Side effects requested from `Cx` inside `App::body` / `App::on_key`; drained by the runtime
/// right after the callback returns.
pub(crate) enum Command {
    SetDark(bool),
    FocusKey(String),
    Toast(ToastPayload),
    /// Toggles the docked sidebar of a `window_shell` (same as the toggle capsule / Ctrl+B).
    ToggleSidebar,
}

/// A queued toast request (message + resolved appearance / duration / action).
pub(crate) struct ToastPayload {
    pub message: String,
    pub kind: ToastKind,
    pub duration: f32,
    pub action: Option<ToastAction>,
}

impl ToastPayload {
    pub(crate) fn simple(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            kind: ToastKind::Info,
            duration: TOAST_DURATION,
            action: None,
        }
    }
    pub(crate) fn from_options(message: impl Into<String>, opts: ToastOptions) -> Self {
        Self {
            message: message.into(),
            kind: opts.kind,
            duration: if opts.duration.is_finite() {
                opts.duration.clamp(TOAST_MIN_DURATION, TOAST_MAX_DURATION)
            } else {
                TOAST_DURATION
            },
            action: opts.action,
        }
    }
}

/// Window slicing metadata registered by `virtual_scroll_list` / `virtual_scroll_grid` so the
/// layout pass only triggers a rebuild when the visible `[start, end)` row range actually changes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct VirtualScrollWindowMeta {
    pub row_count: usize,
    pub row_height: f32,
    pub spacing: f32,
    pub overscan: usize,
    pub last_range: (usize, usize),
}

/// State shared between the runtime and `Cx` while an app callback runs.
pub(crate) struct Shared {
    dark: Cell<bool>,
    commands: RefCell<Vec<Command>>,
    /// Last known collapsed state of the `window_shell` sidebar (read by `Cx::sidebar_collapsed`).
    sidebar_collapsed: Cell<bool>,
    /// Last laid-out `(scroll_offset_y, viewport_height)` per keyed `scroll_view`.
    pub(crate) scroll_metrics: RefCell<HashMap<String, (f32, f32)>>,
    /// Keys of `scroll_view`s read via `Cx::scroll_viewport` (virtualized lists/grids that need
    /// automatic body rebuild when their scroll offset changes).
    pub(crate) virtual_scroll_keys: RefCell<HashSet<String>>,
    /// Per-key overscan window metadata for debounced virtualized list/grid rebuilds.
    pub(crate) virtual_scroll_windows: RefCell<HashMap<String, VirtualScrollWindowMeta>>,
}

/// Command handle handed to event callbacks (`Element::on_click_cx`, `on_submit_cx`,
/// `on_hover_cx`, `on_press_cx`, `MenuItem::on_select_cx`).
///
/// Cheap `Clone` handle that pushes onto the same command queue as `Cx`: commands are
/// applied uniformly once the callback returns (rebuild / focus / toast / wake), so a click
/// callback can call `toast` / `set_dark` / `request_focus` without staging them through a
/// `State` queue.
#[derive(Clone)]
pub struct ActionCx {
    pub(crate) shared: Rc<Shared>,
}

impl ActionCx {
    /// Current appearance (true = dark). Reflects a `set_dark` queued on this handle.
    pub fn dark(&self) -> bool {
        self.shared.dark.get()
    }
    /// Switches light/dark appearance (same path as [`Cx::set_dark`]).
    pub fn set_dark(&mut self, dark: bool) {
        self.shared.dark.set(dark);
        self.shared
            .commands
            .borrow_mut()
            .push(Command::SetDark(dark));
    }
    /// Moves keyboard focus to the first focusable, enabled node carrying `key` (same rules
    /// as [`Cx::request_focus`]).
    pub fn request_focus(&mut self, key: impl Into<String>) {
        self.shared
            .commands
            .borrow_mut()
            .push(Command::FocusKey(key.into()));
    }
    /// Runtime-timed toast with default appearance (Info, `TOAST_DURATION`), same as
    /// [`Cx::toast`].
    pub fn toast(&mut self, message: impl Into<String>) {
        self.toast_with(message, ToastOptions::default());
    }
    /// Runtime-timed toast with explicit kind / duration / action
    /// ([`ToastOptions`]), same as [`Cx::toast_with`].
    pub fn toast_with(&mut self, message: impl Into<String>, options: ToastOptions) {
        self.shared
            .commands
            .borrow_mut()
            .push(Command::Toast(ToastPayload::from_options(
                message, options,
            )));
    }
    /// Collapses / expands the docked sidebar of a `window_shell` (width spring animation).
    pub fn toggle_sidebar(&mut self) {
        self.shared.commands.borrow_mut().push(Command::ToggleSidebar);
    }
    /// Whether the `window_shell` sidebar is currently collapsed (false without a shell).
    /// A toggle re-runs `App::body`, so the detail can react (for example shift its title
    /// clear of the traffic lights + toggle capsule when the sidebar is collapsed).
    pub fn sidebar_collapsed(&self) -> bool {
        self.shared.sidebar_collapsed.get()
    }
}

/// One live toast (runtime-timed; shown at the bottom center of the viewport).
pub(crate) struct ToastState {
    /// Stable id (survives index shifts when older toasts expire).
    pub id: u64,
    pub text: String,
    pub kind: ToastKind,
    pub age: f32,
    pub duration: f32,
    /// `(label, callback)` of the action button, if any.
    pub action: Option<ToastAction>,
}

/// Build context passed to `App::body` on every rebuild (and to `App::on_key`).
pub struct Cx<'a> {
    pub(crate) hooks: &'a mut HookStore,
    pub(crate) index: usize,
    pub(crate) viewport: (f32, f32),
    pub(crate) shared: &'a Rc<Shared>,
}

impl Cx<'_> {
    /// Creates (or fetches, by call order) a persistent `State<T>` owned by the runtime.
    ///
    /// Only valid inside `App::body`: in `App::on_key` use the app's own `State` fields
    /// instead (hook call order there would collide with `body`).
    pub fn use_state<T: Clone + 'static>(&mut self, init: impl FnOnce() -> T) -> State<T> {
        let mut idx = self.index;
        let s = self.hooks.use_state(&mut idx, init);
        self.index = idx;
        s
    }

    /// Runs `f` inside a keyed child hook scope so reusable custom components can own
    /// isolated local `State<T>` even inside conditionals or dynamic lists (Charter 5.1 & 6.2).
    pub fn with_scope<R>(&mut self, key: impl AsRef<str>, f: impl FnOnce(&mut Cx) -> R) -> R {
        let mut child_cx = Cx {
            hooks: self.hooks.scope_mut(key.as_ref()),
            index: 0,
            viewport: self.viewport,
            shared: self.shared,
        };
        f(&mut child_cx)
    }

    /// Viewport size in dp `(width, height)`.
    pub fn viewport(&self) -> (f32, f32) {
        self.viewport
    }

    /// Current appearance (true = dark). Reflects `set_dark` immediately, even mid-`body`.
    pub fn dark(&self) -> bool {
        self.shared.dark.get()
    }

    /// Switches light/dark appearance from inside the app (`Runtime::set_dark` + rebuild +
    /// host wake). Takes effect for the rest of this `body` and triggers a fresh rebuild /
    /// redraw with the new appearance.
    pub fn set_dark(&mut self, dark: bool) {
        self.shared.dark.set(dark);
        self.shared.commands.borrow_mut().push(Command::SetDark(dark));
    }

    /// Moves keyboard focus to the first node carrying `key` (after the current `body` /
    /// `on_key` returns). Ignored when the key is unknown, the node is not focusable
    /// (TextInput / TextArea / Button / IconButton / Toggle / Slider / Segmented or
    /// `.focusable(true)`) or it is disabled.
    pub fn request_focus(&mut self, key: impl Into<String>) {
        self.shared
            .commands
            .borrow_mut()
            .push(Command::FocusKey(key.into()));
    }

    /// Shows a runtime-timed toast at the bottom of the viewport (fades in, stays
    /// `TOAST_DURATION` seconds total, then fades out and is dropped — no app timer needed).
    pub fn toast(&mut self, message: impl Into<String>) {
        self.shared
            .commands
            .borrow_mut()
            .push(Command::Toast(ToastPayload::simple(message)));
    }

    /// Shows a runtime-timed toast with explicit options ([`ToastOptions`]: kind glyph,
    /// lifetime, optional action button), e.g.
    /// `cx.toast_with("已保存", ToastOptions::new().kind(ToastKind::Success).action("撤销", || ..))`.
    pub fn toast_with(&mut self, message: impl Into<String>, options: ToastOptions) {
        self.shared
            .commands
            .borrow_mut()
            .push(Command::Toast(ToastPayload::from_options(
                message, options,
            )));
    }

    /// Collapses / expands the docked sidebar of a `window_shell` (after this `body` /
    /// `on_key` returns; same path as clicking the sidebar toggle capsule or Ctrl+B).
    pub fn toggle_sidebar(&mut self) {
        self.shared.commands.borrow_mut().push(Command::ToggleSidebar);
    }

    /// Whether the `window_shell` sidebar is collapsed (`false` when collapsed just changed
    /// mid-`body`). Useful for detail layouts that must clear the chrome when the sidebar
    /// is collapsed (for example a leading spacer before the detail title).
    pub fn sidebar_collapsed(&self) -> bool {
        self.shared.sidebar_collapsed.get()
    }

    /// Reads the live `(scroll_offset_y, viewport_height)` of a keyed `scroll_view` and subscribes
    /// this view to automatic rebuilds whenever that scroll container's vertical offset changes.
    /// Used by [`crate::geometry::virtual_scroll_list`] and [`crate::geometry::virtual_scroll_grid`].
    pub fn scroll_viewport(&self, key: &str) -> (f32, f32) {
        self.shared
            .virtual_scroll_keys
            .borrow_mut()
            .insert(key.to_string());
        self.shared
            .scroll_metrics
            .borrow()
            .get(key)
            .copied()
            .unwrap_or((0.0, self.viewport.1))
    }

    /// Registers virtualized row window metadata so the runtime only rebuilds when the visible
    /// `[start, end)` row range changes rather than on every sub-row scroll tick.
    pub(crate) fn register_virtual_window(
        &self,
        key: &str,
        row_count: usize,
        row_height: f32,
        spacing: f32,
        overscan: usize,
        last_range: (usize, usize),
    ) {
        self.shared.virtual_scroll_windows.borrow_mut().insert(
            key.to_string(),
            VirtualScrollWindowMeta {
                row_count,
                row_height,
                spacing,
                overscan,
                last_range,
            },
        );
    }
}

/// The declarative application trait: describe state -> UI in [`App::body`].
pub trait App: 'static {
    /// Called once. Create persistent state with [`AppCx::use_state`] and store it on `Self`.
    fn new(cx: &mut AppCx) -> Self
    where
        Self: Sized;

    /// Called whenever state changed (or the viewport resized). Must be a pure function of
    /// app state: return a fresh `Element` tree.
    fn body(&mut self, cx: &mut Cx) -> Element;

    /// Optional window background, painted into the **page layer** below every glass panel
    /// (and below the docked `window_shell` sidebar), so liquid-glass surfaces have
    /// something to refract.
    ///
    /// The default returns `None`: the window background is then the plain solid colour
    /// `theme.window_bg(dark)` (the same colour the backbuffer is cleared with). A window
    /// background is always an explicit choice of the app.
    ///
    /// - The returned tree is laid out at the full viewport ([`Cx::viewport`]) and painted
    ///   with raw primitives only: `zstack` / `vstack` / `hstack` / `scroll_view` (container
    ///   + `.clip(true)`), `rectangle` (`.fg` / `.radius` / `.border`), `divider`, `text`,
    ///   `icon`, `badge`, `spacer`, plus `.opacity` / `.offset` / `.scale` /
    ///   `.background(..)` and `.dark(bool)` on any of them. Glass controls (`panel`,
    ///   `card`, `button`, `text_field`, ...) and runtime widgets are **ignored**.
    /// - Evaluated during the rebuild (sync) phase, never during render, so reading a
    ///   `State` inside `backdrop()` subscribes exactly like `body()`: a later write marks
    ///   the runtime dirty and re-runs `body()` + `backdrop()`. `cx.use_state` inside
    ///   `backdrop()` uses its own hook namespace (independent of `body()` call order).
    /// - The backdrop is static per rebuild (no enter `.transition` / spring animation) and
    ///   never receives input: it is not hit-tested, focused or exposed to UIA. Overlays
    ///   attached to its nodes are dropped.
    fn backdrop(&mut self, cx: &mut Cx) -> Option<Element> {
        let _ = cx;
        None
    }

    /// Keyboard events that the focused widget did not consume.
    ///
    /// Receives: Esc, Ctrl/Cmd+Enter (and other unhandled modifier combos), every key while
    /// no text field is focused, Enter in a single-line field without `.on_submit`, Tab
    /// (before focus traversal), and every key not claimed by an open menu. Return `true`
    /// when the app consumed the key: the runtime then suppresses its default handling
    /// (Tab focus traversal, Esc blur, Space/Enter activation of the focused control, Esc
    /// dismissal of the topmost overlay). State writes inside `on_key` rebuild the UI.
    fn on_key(&mut self, cx: &mut Cx, key: KeyEvent) -> bool {
        let _ = (cx, key);
        false
    }
}

/// Runtime construction options.
#[derive(Clone)]
pub struct RuntimeOptions {
    pub viewport: (f32, f32),
    pub dark: bool,
    pub args: Vec<String>,
    pub theme: ThemeConfig,
    /// Maximum simultaneously visible toasts (default [`TOAST_MAX_VISIBLE`] = 3); extra
    /// toasts queue up and appear as visible ones expire.
    pub max_visible_toasts: usize,
}

impl Default for RuntimeOptions {
    fn default() -> Self {
        Self {
            viewport: (960.0, 640.0),
            dark: false,
            args: Vec::new(),
            theme: ThemeConfig::default(),
            max_visible_toasts: TOAST_MAX_VISIBLE,
        }
    }
}

/// Result of a hit test.
#[derive(Debug, Clone)]
pub struct HitInfo {
    pub id: u32,
    pub path: String,
}

pub(crate) enum WidgetState {
    None,
    Toggle(ToggleState),
    Slider(SliderState),
    Segmented(SegmentedState),
    Text(TextInputState),
    Button(PressFeedback),
    IconButton(PressFeedback),
    /// Checkbox check-mark spring (`0.0` unchecked .. `1.0` checked).
    Checkbox(SpringValue),
    /// Stepper `− | +` press feedback (the pressed half lives on `NodeState::stepper_press`).
    Stepper(PressFeedback),
    /// Progress bar / ring value spring; only animated when the element carries
    /// `.animation(..)` (`params = Some`), otherwise the value snaps each rebuild.
    Progress {
        spring: SpringValue,
        params: Option<SpringParams>,
    },
    /// Continuous 60fps GPU ambient mesh phase (advances inside `tick` with zero `App::body` rebuilds).
    AmbientMesh {
        phase: f32,
        speed: f32,
        flowing: bool,
    },
    /// Continuous 60fps image rotation state (e.g. spinning vinyl disc; preserves angle when paused).
    ImageSpin {
        angle_deg: f32,
        speed_deg: f32,
    },
}

impl WidgetState {
    fn step(&mut self, dt: f32, focused_text: bool) -> bool {
        match self {
            WidgetState::None => false,
            WidgetState::Toggle(t) => t.step(dt),
            WidgetState::Slider(s) => s.step(dt),
            WidgetState::Segmented(s) => s.step(dt),
            WidgetState::Text(t) => {
                if focused_text {
                    t.step_changed(dt)
                } else {
                    false
                }
            }
            WidgetState::Button(p) | WidgetState::IconButton(p) => p.step(dt),
            WidgetState::Checkbox(s) => s.step(dt, SpringParams::snappy(0.20)),
            WidgetState::Stepper(p) => p.step(dt),
            WidgetState::Progress { spring, params } => match params {
                Some(p) => spring.step(dt, *p),
                None => false,
            },
            WidgetState::AmbientMesh {
                phase,
                speed,
                flowing,
            } => {
                if *flowing && speed.abs() > 1e-4 {
                    // Slow, majestic cycle (~45s at speed=0.55) paired with integer-harmonic
                    // frequencies in `AMBIENT_MESH_PS` so wrapping at TAU is 100% seamless.
                    *phase = (*phase + dt * *speed * 0.25).rem_euclid(std::f32::consts::TAU);
                    true
                } else {
                    false
                }
            }
            WidgetState::ImageSpin {
                angle_deg,
                speed_deg,
            } => {
                if speed_deg.abs() > 1e-3 {
                    *angle_deg = (*angle_deg + dt * *speed_deg).rem_euclid(360.0);
                    true
                } else {
                    false
                }
            }
        }
    }
}

pub(crate) struct Anim {
    pub opacity: SpringValue,
    pub off_x: SpringValue,
    pub off_y: SpringValue,
    pub scale: SpringValue,
    pub spec: Option<SpringSpec>,
    pub enter: Option<SpringSpec>,
}

pub(crate) struct NodeState {
    pub widget: WidgetState,
    pub hovered: bool,
    pub rect: Rect,
    pub clip: Option<Rect>,
    pub visual: Rect,
    pub vclip: Option<Rect>,
    pub eff_opacity: f32,
    /// Product of the **target** opacities along the ancestor chain (ignores in-flight
    /// transition / animation mid-values). Hit-testing and focus traversal use this so an
    /// entering `.transition(..)` node is hittable on its very first frame.
    pub eff_target_opacity: f32,
    pub eff_enabled: bool,
    /// Inherited `Environment::reduce_motion` flag (global OR ancestor `.reduce_motion(true)`).
    pub eff_reduce_motion: bool,
    pub scroll: SpringValue,
    pub scroll_max: f32,
    /// Horizontal scroll offset / maximum of a `scroll_view(..).horizontal(true)` node.
    pub scroll_x: SpringValue,
    pub scroll_x_max: f32,
    /// `true` while the pointer drags this node's overlay scrollbar thumb (painted thicker).
    pub scroll_dragging: bool,
    /// Horizontal text offset (dp) of a single-line text field scrolled to keep the caret in
    /// view; `0.0` when the whole text fits.
    pub h_scroll: f32,
    /// Internal vertical scroll offset of a multi-line `text_editor` whose text overflows.
    pub editor_scroll: f32,
    /// Last `.focused(bool)` value applied for this node (rising / falling edge detection).
    pub focus_req: Option<bool>,
    /// Last `.scroll_to(y)` target applied for this `scroll_view` node.
    pub scroll_to_req: Option<f32>,
    /// Runtime state of a `window_shell` node (docked sidebar width spring, pill, hover).
    pub shell: Option<ShellState>,
    /// Pointer position while this node is the hovered leaf (per-option hover feedback for
    /// `radio_group`; `None` when not hovered).
    pub hover_pos: Option<(f32, f32)>,
    /// `picker`: the option popup owned by this trigger is open (at most one node at a time).
    pub picker_open: bool,
    /// `picker`: entrance spring progress of the open popup (`0.0` → `1.0`).
    pub picker_t: SpringValue,
    /// `stepper`: which half is held down (`Some(0)` minus, `Some(1)` plus).
    pub stepper_press: Option<usize>,
    pub anim: Anim,
}

impl NodeState {
    fn new(node: &Node, first_build: bool) -> Self {
        let p = &node.el.props;
        let target_op = p.opacity.unwrap_or(1.0).clamp(0.0, 1.0);
        let (tx, ty) = p.offset.unwrap_or((0.0, 0.0));
        let ts = p.scale.unwrap_or(1.0);
        let mut anim = Anim {
            opacity: SpringValue::new(target_op),
            off_x: SpringValue::new(tx),
            off_y: SpringValue::new(ty),
            scale: SpringValue::new(ts),
            spec: p.animation,
            enter: None,
        };
        if !first_build {
            if let Some(spec) = p.transition {
                anim.opacity.value = 0.0;
                anim.opacity.target = target_op;
                anim.off_y.value = ty + 10.0;
                anim.off_y.target = ty;
                anim.enter = Some(spec);
            }
        }
        let widget = match &node.el.kind {
            ElementKind::Toggle { .. } => WidgetState::Toggle(ToggleState::new(false)),
            ElementKind::Slider { min, max, .. } => {
                WidgetState::Slider(SliderState::with_range(*min, *min, *max))
            }
            ElementKind::Segmented { labels, .. } => {
                WidgetState::Segmented(SegmentedState::new(0, labels.len().max(1)))
            }
            ElementKind::TextInput { .. } | ElementKind::TextArea { .. } => {
                WidgetState::Text(TextInputState::new(""))
            }
            ElementKind::Button(_) => WidgetState::Button(PressFeedback::new()),
            ElementKind::IconButton(_) => WidgetState::IconButton(PressFeedback::new()),
            ElementKind::Checkbox { binding, .. } => {
                WidgetState::Checkbox(SpringValue::new(if binding.get() { 1.0 } else { 0.0 }))
            }
            ElementKind::Stepper { .. } => WidgetState::Stepper(PressFeedback::new()),
            ElementKind::Progress { value, .. } | ElementKind::ProgressRing { value, .. } => {
                let params = node.el.props.animation.map(|s| s.params);
                let mut spring = SpringValue::new(layout::unit_value(*value));
                spring.snap(layout::unit_value(*value));
                WidgetState::Progress { spring, params }
            }
            ElementKind::AmbientMesh(spec) => WidgetState::AmbientMesh {
                phase: 0.0,
                speed: spec.speed,
                flowing: spec.flowing,
            },
            ElementKind::Image(spec) => WidgetState::ImageSpin {
                angle_deg: 0.0,
                speed_deg: spec.spin_deg_per_sec,
            },
            _ => WidgetState::None,
        };
        let shell = match &node.el.kind {
            ElementKind::WindowShell(spec) => Some(ShellState::new(spec)),
            _ => None,
        };
        Self {
            widget,
            hovered: false,
            rect: Rect::default(),
            clip: None,
            visual: Rect::default(),
            vclip: None,
            eff_opacity: 1.0,
            eff_target_opacity: 1.0,
            eff_enabled: true,
            eff_reduce_motion: false,
            scroll: SpringValue::new(0.0),
            scroll_max: 0.0,
            scroll_x: SpringValue::new(0.0),
            scroll_x_max: 0.0,
            scroll_dragging: false,
            h_scroll: 0.0,
            editor_scroll: 0.0,
            // `None` so a first build with `.focused(true)` counts as a rising edge.
            focus_req: None,
            scroll_to_req: None,
            shell,
            hover_pos: None,
            picker_open: false,
            picker_t: SpringValue::new(0.0),
            stepper_press: None,
            anim,
        }
    }

    fn tick(&mut self, dt: f32, focused_text: bool) -> (bool, bool) {
        let mut active = self.widget.step(dt, focused_text);
        if self.picker_open {
            active |= self.picker_t.step(dt, SpringParams::snappy(0.16));
        }
        let before_scroll = self.scroll.value;
        let before_scroll_x = self.scroll_x.value;
        if !self.scroll.is_settled(0.01) {
            self.scroll.step(dt, SpringParams::smooth(0.22));
        }
        if !self.scroll_x.is_settled(0.01) {
            self.scroll_x.step(dt, SpringParams::smooth(0.22));
        }
        let scroll_moved = (self.scroll.value - before_scroll).abs() > 1e-4
            || (self.scroll_x.value - before_scroll_x).abs() > 1e-4;
        if let Some(spec) = self.anim.spec.or(self.anim.enter) {
            let params = spec.params;
            let before = (
                self.anim.opacity.value,
                self.anim.off_x.value,
                self.anim.off_y.value,
                self.anim.scale.value,
            );
            let mut moving = false;
            moving |= self.anim.opacity.step(dt, params);
            moving |= self.anim.off_x.step(dt, params);
            moving |= self.anim.off_y.step(dt, params);
            moving |= self.anim.scale.step(dt, params);
            if self.anim.spec.is_none() && !moving {
                self.anim.enter = None;
            }
            let after = (
                self.anim.opacity.value,
                self.anim.off_x.value,
                self.anim.off_y.value,
                self.anim.scale.value,
            );
            active |= moving || before != after;
        }
        (active, scroll_moved)
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct TextMeasureCacheKey {
    text: String,
    size_bits: u32,
    weight: glass_ui::FontWeight,
    wrap: bool,
    max_width_bits: u32,
}

/// Measurement adapter that reads through a raw engine pointer refreshed by the host,
/// with a bounded exact cache so scrolling / animation / hover frames skip redundant
/// DirectWrite `CreateTextLayout` + `GetMetrics` calls.
struct EnginePtrMeasure {
    engine: *const GlassEngine,
    cache: RefCell<HashMap<TextMeasureCacheKey, Measured>>,
}
impl TextMeasure for EnginePtrMeasure {
    fn measure(&self, req: &TextRequest<'_>) -> Measured {
        let fbits = |v: f32| if v == 0.0 { 0u32 } else { v.to_bits() };
        let key = TextMeasureCacheKey {
            text: req.text.to_owned(),
            size_bits: fbits(req.size),
            weight: req.weight,
            wrap: req.wrap,
            max_width_bits: fbits(req.max_width),
        };
        if let Some(&hit) = self.cache.borrow().get(&key) {
            return hit;
        }
        // SAFETY: host refreshes this pointer before every sync/render while the engine is alive.
        let engine = unsafe { &*self.engine };
        let measured = layout::EngineTextMeasure::new(engine).measure(req);
        let mut cache = self.cache.borrow_mut();
        if cache.len() >= 1024 {
            cache.clear();
        }
        cache.insert(key, measured);
        measured
    }
}

fn set_spring(v: &mut SpringValue, target: f32, spec: Option<SpringSpec>) {
    if spec.is_none() {
        if (v.target - target).abs() > 1e-6 || (v.value - target).abs() > 1e-4 {
            v.snap(target);
        }
    } else if (v.target - target).abs() > 1e-5 {
        v.target = target;
    }
}

/// Axis of an overlay-scrollbar thumb drag (`Runtime::drag_state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragAxis {
    Vertical,
    Horizontal,
}

/// Live drag reported by [`Runtime::drag_state`]: which node's overlay scrollbar thumb is
/// being dragged (`id` is the `scroll_view` node id) and along which axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragState {
    pub id: u32,
    pub axis: DragAxis,
}

/// An active overlay-scrollbar thumb drag: which scroll node, axis, and the press offset
/// (dp) between the pointer and the thumb's leading edge.
#[derive(Debug, Clone, Copy)]
struct ScrollDrag {
    id: u32,
    axis: DragAxis,
    grab: f32,
}

/// An active press-drag text selection: the text node and the char index where the press
/// started (the selection anchor).
#[derive(Debug, Clone, Copy)]
struct TextDrag {
    id: u32,
    anchor: usize,
}

/// An active `.on_drag(..)` gesture on a node.
#[derive(Debug, Clone, Copy)]
struct GestureDrag {
    id: u32,
    start: (f32, f32),
    moved: bool,
}

/// Exiting subtree kept alive for its `.transition(..)` exit animation: a self-contained
/// node arena (root at local index 0) + state snapshot. Ghosts are not part of `nodes`, so
/// they never hit-test, focus or receive events; they only paint (fading out, sliding +10dp)
/// until the exit spring settles.
pub(crate) struct Ghost {
    pub nodes: Vec<Node>,
    pub states: HashMap<u32, NodeState>,
    /// Element key of the removed root (a re-inserted node with the same key takes over the
    /// in-flight spring values instead of restarting from scratch).
    pub key: Option<String>,
    /// Arena path of the removed root (fallback takeover matching when unkeyed).
    pub path: String,
    pub spec: SpringSpec,
    /// Path of the removed root's parent in the element tree (stable across reconciles);
    /// used to re-derive the ghost's slot from the new layout every time layout runs.
    pub parent_path: Option<String>,
    /// Paths of the removed root's preceding siblings at removal time (nearest last). The
    /// ghost is re-slotted right after the last of them that still exists in the new tree,
    /// so it follows reflow without depending on raw child indices.
    pub prev_paths: Vec<String>,
}

/// Tag identifying runtime-drawn overlays that carry an automatic enter/exit spring.
pub(crate) fn runtime_overlay_tag(kind: &OverlayKind) -> Option<u8> {
    match kind {
        OverlayKind::Menu { .. } => Some(1),
        OverlayKind::Alert { .. } => Some(2),
        OverlayKind::ActionSheet { .. } => Some(3),
        OverlayKind::FullScreenCover { .. } => Some(4),
        OverlayKind::Sheet { .. } => Some(5),
        _ => None,
    }
}

/// Snapshot of a closing runtime-drawn overlay (`Menu` / `Alert` / `ActionSheet`) kept alive
/// briefly to play its fade + scale exit transition without blocking pointer or keyboard hits.
pub(crate) struct ExitingOverlay {
    pub key: (u32, u8),
    pub kind: OverlayKind,
    pub rect: Rect,
    pub dark: Option<bool>,
    pub progress: SpringValue,
}

/// Identity of a blocking overlay scope in a rebuild (used to save / restore focus around
/// overlay open / close; one stack entry per open blocking overlay).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OverlayScope {
    Alert(u32),
    Menu(u32),
    /// Sheet / popover content subtree identified by its root node id.
    Nodes(u32),
}

/// One entry of the overlay focus stack: the open overlay's scope and the node that held
/// focus right before that overlay opened (restored when it closes).
#[derive(Debug, Clone, Copy)]
struct OverlayFocusEntry {
    scope: OverlayScope,
    return_to: Option<u32>,
}

/// Host wake callback storage shared between `Runtime` and the closure installed by
/// `set_wake_host`.
type WakeHost = Rc<RefCell<Option<Box<dyn Fn()>>>>;

/// Keyed text-widget snapshot: `(key, value, selection range, focused)`.
pub type KeyTextState = (String, String, Option<(usize, usize)>, bool);

/// Declarative retained-view runtime.
pub struct Runtime {
    app: Box<dyn App>,
    theme: ThemeConfig,
    dark: bool,
    viewport: (f32, f32),
    pub(crate) nodes: Vec<Node>,
    pub(crate) states: HashMap<u32, NodeState>,
    path_ids: HashMap<String, u32>,
    node_discriminants: HashMap<u32, std::mem::Discriminant<ElementKind>>,
    last_read_signals: HashSet<u64>,
    last_read_versions: Vec<SignalRead>,
    force_rebuild: bool,
    tx_queue: Rc<crate::transaction::TransactionQueue>,
    presentation_stack: Vec<crate::presentation::PresentationEntry>,
    keys: HashMap<String, Vec<u32>>,
    next_id: u32,
    hooks: HookStore,
    dirty: Rc<Cell<bool>>,
    waker: Rc<dyn Fn()>,
    wake_host: WakeHost,
    needs_redraw: bool,
    layout_dirty: bool,
    layout: LayoutOut,
    pub(crate) measure: Box<dyn TextMeasure>,
    hovered: Option<u32>,
    /// Ancestor chain (leaf → root) of `hovered`; hover enters/leaves along the chain.
    hover_chain: Vec<u32>,
    pressed: Option<u32>,
    drag_slider: Option<u32>,
    pub(crate) focus: Option<u32>,
    input: InputSession,
    hwnd: Option<isize>,
    build_count: u32,
    cursor: (f32, f32),
    /// Shared with `Cx` (appearance + queued commands).
    shared: Rc<Shared>,
    /// Number of nodes in the main tree (arena prefix); nodes after it are overlay subtrees.
    main_len: usize,
    /// Overlay attachments flattened after the main tree (presentation order).
    pub(crate) overlays: Vec<OverlayRoot>,
    /// Layout rect of each overlay (aligned with `overlays`).
    pub(crate) overlay_rects: Vec<Rect>,
    /// Seconds the tooltip target has been hovered (tooltip delay).
    hover_time: f32,
    /// Topmost node with `.tooltip(..)` under the pointer (independent of interactivity).
    hover_tip: Option<u32>,
    tooltip_shown: bool,
    /// Runtime-managed toasts (bottom-center, timed by `tick`).
    pub(crate) toasts: Vec<ToastState>,
    /// Keyboard cursor inside the topmost menu overlay (overlay index, item index).
    pub(crate) menu_cursor: Option<(usize, usize)>,
    /// Hovered / pressed menu row (overlay index, item index).
    pub(crate) menu_hover: Option<(usize, usize)>,
    menu_pressed: Option<(usize, usize)>,
    /// Hovered / keyboard-cursor / pressed row of the open `picker` popup: `(picker node id, option index)`.
    pub(crate) picker_hover: Option<(u32, usize)>,
    pub(crate) picker_cursor: Option<(u32, usize)>,
    pub(crate) picker_pressed: Option<(u32, usize)>,
    /// Id of the toast whose action button is currently pressed.
    toast_pressed: Option<u64>,
    /// Monotonic id source for `ToastState`.
    next_toast_id: u64,
    /// Engine pointer captured by `use_engine_measure` (for DirectWrite caret probing);
    /// `None` when a standalone `TextMeasure` was installed with `set_measure`.
    engine: Option<*const GlassEngine>,
    // ------------------------------------------------ new (limits batch) state
    /// Overlay-scrollbar thumb drag in progress.
    scroll_drag: Option<ScrollDrag>,
    /// Press-drag text selection in progress.
    text_drag: Option<TextDrag>,
    /// `.on_drag` gesture in progress.
    gesture_drag: Option<GestureDrag>,
    /// Subtrees animating out after being removed from the tree.
    pub(crate) ghosts: Vec<Ghost>,
    /// Per-overlay enter/settle spring (`0.0 -> 1.0`) for runtime-drawn `Menu` / `Alert` / `ActionSheet`.
    pub(crate) overlay_anims: HashMap<(u32, u8), SpringValue>,
    /// Closing runtime-drawn overlays animating out (`1.0 -> 0.0`, non-hittable).
    pub(crate) exiting_overlays: Vec<ExitingOverlay>,
    /// Toasts waiting for a visible slot (FIFO).
    toast_queue: std::collections::VecDeque<ToastPayload>,
    /// Maximum simultaneously visible toasts (default 3, see `TOAST_MAX_VISIBLE`).
    toast_max_visible: usize,
    /// Focused button index (into `alert_display_buttons`) while an alert dialog is open.
    pub(crate) alert_focus: Option<usize>,
    /// Alert button currently held down (overlay index, display button index).
    alert_pressed: Option<(usize, usize)>,
    /// Monotonic animation clock (seconds) advanced at 60fps only when a continuous GPU shader
    /// (`ambient_mesh`) or spinning image (`.spin(..)`) is mounted on screen.
    pub(crate) anim_clock_s: f32,
    /// Blocking overlay scopes in presentation order (bottom → top); each entry remembers
    /// the focus node from just before that overlay opened, so closing overlays restores
    /// focus one layer at a time (a stacked sheet → alert → popover unwinds correctly).
    overlay_stack: Vec<OverlayFocusEntry>,
    /// Last completed click / multi-click run (position, target, count, time) used to detect
    /// double / triple clicks from repeated `--click` / pointer clicks as well as the host's
    /// `WM_LBUTTONDBLCLK`.
    last_click: Option<ClickRecord>,
    /// Ordered window actions requested by the chrome (traffic-light clicks); the host
    /// drains this with [`Runtime::take_window_actions`].
    window_action_log: Vec<WindowAction>,
    /// App-declared window background ([`App::backdrop`]) laid out at the viewport, or
    /// `None` for the plain solid `theme.window_bg(dark)` page layer.
    pub(crate) backdrop: Option<backdrop::BackdropArena>,
    /// Monotonic generation bumped when `App::backdrop` is rebuilt (or toggled on/off).
    pub(crate) backdrop_gen: u64,
    /// Monotonic generation bumped when `Runtime::set_theme` is called.
    pub(crate) theme_gen: u64,
    /// Cached key describing the contents currently drawn into `engine.pool.page`.
    pub(crate) page_cache: Option<PageCacheKey>,
    /// Hook slots for `App::backdrop` (its own call-order namespace, separate from `body`).
    backdrop_hooks: HookStore,
    /// Last observed `glass_core::ui_scale()`, so runtime calls to `set_ui_scale(...)`
    /// automatically mark the tree dirty + relayout + repaint on the next tick / sync.
    last_ui_scale: f32,
    /// When the live Win32 host presents menus / pickers / tooltips in an OS-level floating
    /// `SmoothGlassPopup`, these flags suppress the clipped in-window copy and prevent clicks
    /// on the main window from hitting phantom clamped in-window rects.
    pub(crate) external_menu: bool,
    pub(crate) external_picker: bool,
    pub(crate) external_tooltip: bool,
    /// Root inheritable environment (distinct from `ThemeConfig`, Charter 6.5 & 9.1).
    pub(crate) environment: crate::environment::Environment,
    /// Tracks active identity-bound `CancellationToken`s for `.task(..)` lifecycle hooks.
    pub(crate) lifecycle: crate::lifecycle::LifecycleRegistry,
    /// Completion callbacks from committed `Transaction`s, invoked when animations settle.
    pub(crate) pending_completions: Vec<Rc<dyn Fn()>>,
    /// Screen-space origin (px) of the host window's client area, synced from Win32 `ClientToScreen`.
    pub(crate) window_origin_px: (f32, f32),
}

/// Exact visual key of a single `SidebarItem` for cross-frame `pool.page` caching.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct CachedSidebarItem {
    pub icon: glass_ui::Icon,
    pub label: String,
    pub tag: Option<String>,
    pub badge: Option<String>,
}

/// Exact visual key of `ShellPaint` for cross-frame `pool.page` caching.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct CachedShellPaint {
    pub shell_rect_bits: [u32; 4],
    pub split_bits: u32,
    pub scroll_bits: u32,
    pub hovered_item: Option<usize>,
    pub pill_bits: [u32; 2],
    pub pill_ready: bool,
    pub width_bits: u32,
    pub brand: String,
    pub brand_image_key: Option<String>,
    pub section_title: Option<String>,
    pub active: usize,
    pub footer: Option<(String, Option<String>)>,
    pub items: Vec<CachedSidebarItem>,
}

/// Exact key of everything painted into `engine.pool.page` so unchanged frames skip both
/// page recording and downstream `blur_b` / `role_tmp` full-screen Gaussian blurs.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct PageCacheKey {
    pub engine_page_gen: u64,
    pub engine_size: (u32, u32),
    pub dpi_bits: u32,
    pub viewport_bits: (u32, u32),
    pub ui_scale_bits: u32,
    pub dark: bool,
    pub use_live: bool,
    pub appears_active: bool,
    pub bg_bits: [u32; 4],
    pub accent_bits: [u32; 4],
    pub sidebar_tint_bits: [u32; 4],
    pub backdrop_gen: u64,
    pub theme_gen: u64,
    pub shell: Option<CachedShellPaint>,
}

/// Multi-click tracking record (`Runtime::last_click`): consecutive clicks at (almost) the
/// same position on the same node within [`MULTI_CLICK_INTERVAL`] seconds increment `count`.
#[derive(Debug, Clone, Copy)]
struct ClickRecord {
    time: Instant,
    pos: (f32, f32),
    id: Option<u32>,
    count: u8,
}

/// Maximum delay (seconds) between consecutive clicks of a double / triple click.
pub const MULTI_CLICK_INTERVAL: f32 = 0.5;
/// Maximum pointer travel (dp) between consecutive clicks of a double / triple click.
pub const MULTI_CLICK_SLOP: f32 = 4.0;

/// Default number of simultaneously visible toasts (`Runtime::set_toast_max_visible`).
pub const TOAST_MAX_VISIBLE: usize = 3;

mod config;
mod pointer;
mod scroll;
mod menu;
mod toast;
mod tooltip;
mod keys;
mod text_input;
mod animation;
mod layout_pass;
mod picker;
mod shell;
mod uia;
mod backdrop;

pub use backdrop::BackdropPrimitive;
pub use shell::WindowAction;

impl Runtime {
    /// Mounts `A`, calling `App::new` with the provided options (args, viewport, dark).
    pub fn mount<A: App>(opts: RuntimeOptions) -> Self {
        let mut app_cx = AppCx::new(opts.args.clone(), opts.viewport, opts.dark);
        let app = A::new(&mut app_cx);
        Self::mount_instance(app, opts)
    }

    /// Mounts an already-constructed `App` instance (useful for tests & embedded hosts).
    pub fn mount_instance<A: App>(app: A, opts: RuntimeOptions) -> Self {
        let dirty = Rc::new(Cell::new(true));
        let wake_host: WakeHost = Rc::new(RefCell::new(None));
        let waker: Rc<dyn Fn()> = {
            let d = dirty.clone();
            let w = wake_host.clone();
            Rc::new(move || {
                d.set(true);
                if let Some(f) = w.borrow().as_ref() {
                    f();
                }
            })
        };
        let shared = Rc::new(Shared {
            dark: Cell::new(opts.dark),
            commands: RefCell::new(Vec::new()),
            sidebar_collapsed: Cell::new(false),
            scroll_metrics: RefCell::new(HashMap::new()),
            virtual_scroll_keys: RefCell::new(HashSet::new()),
            virtual_scroll_windows: RefCell::new(HashMap::new()),
        });
        let toast_max_visible = opts.max_visible_toasts.max(1);
        Self {
            app: Box::new(app),
            theme: opts.theme,
            dark: opts.dark,
            viewport: opts.viewport,
            nodes: Vec::new(),
            states: HashMap::new(),
            path_ids: HashMap::new(),
            node_discriminants: HashMap::new(),
            last_read_signals: HashSet::new(),
            last_read_versions: Vec::new(),
            force_rebuild: true,
            tx_queue: Rc::new(crate::transaction::TransactionQueue::new()),
            presentation_stack: Vec::new(),
            keys: HashMap::new(),
            next_id: 1,
            hooks: HookStore::default(),
            dirty,
            waker,
            wake_host,
            needs_redraw: true,
            layout_dirty: true,
            layout: LayoutOut::default(),
            measure: Box::new(layout::ApproxTextMeasure::default()),
            hovered: None,
            hover_chain: Vec::new(),
            pressed: None,
            drag_slider: None,
            focus: None,
            input: InputSession::new(1.0),
            hwnd: None,
            build_count: 0,
            cursor: (0.0, 0.0),
            shared,
            main_len: 0,
            overlays: Vec::new(),
            overlay_rects: Vec::new(),
            hover_time: 0.0,
            hover_tip: None,
            tooltip_shown: false,
            toasts: Vec::new(),
            menu_cursor: None,
            menu_hover: None,
            menu_pressed: None,
            picker_hover: None,
            picker_cursor: None,
            picker_pressed: None,
            toast_pressed: None,
            next_toast_id: 1,
            engine: None,
            scroll_drag: None,
            text_drag: None,
            gesture_drag: None,
            ghosts: Vec::new(),
            overlay_anims: HashMap::new(),
            exiting_overlays: Vec::new(),
            toast_queue: std::collections::VecDeque::new(),
            toast_max_visible,
            alert_focus: None,
            alert_pressed: None,
            anim_clock_s: 0.0,
            overlay_stack: Vec::new(),
            last_click: None,
            window_action_log: Vec::new(),
            backdrop: None,
            backdrop_gen: 1,
            theme_gen: 1,
            page_cache: None,
            backdrop_hooks: HookStore::default(),
            last_ui_scale: glass_core::ui_scale(),
            external_menu: false,
            external_picker: false,
            external_tooltip: false,
            environment: crate::environment::Environment::from_theme(&opts.theme, opts.dark),
            lifecycle: crate::lifecycle::LifecycleRegistry::default(),
            pending_completions: Vec::new(),
            window_origin_px: (0.0, 0.0),
        }
    }

    /// Convenience: mount with default options and a viewport.
    pub fn new<A: App>(viewport: (f32, f32)) -> Self {
        Self::mount::<A>(RuntimeOptions {
            viewport,
            ..RuntimeOptions::default()
        })
    }

    /// Enables/disables OS-level external popup hosting (`SmoothGlassPopup`) for menus,
    /// pickers, and tooltips. Headless tests and `--shot` leave these `false`.
    pub fn set_external_popups(&mut self, menu: bool, picker: bool, tooltip: bool) {
        if self.external_menu != menu
            || self.external_picker != picker
            || self.external_tooltip != tooltip
        {
            self.external_menu = menu;
            self.external_picker = picker;
            self.external_tooltip = tooltip;
            self.needs_redraw = true;
        }
    }

    /// Rebuilds / lays out / recomputes visual transforms as needed. Cheap when clean.
    pub fn sync(&mut self) {
        self.sync_internal();
    }

    /// Lightweight structural fingerprint for UIA sync throttling `(build_count, focus, node_count)`.
    pub fn uia_fingerprint(&self) -> (u64, Option<u32>, usize) {
        (self.build_count as u64, self.focus, self.nodes.len())
    }

    /// Signal IDs read during the most recent `App::body` build (Charter 6.4 observation tracking).
    pub fn last_read_signals(&self) -> &HashSet<u64> {
        &self.last_read_signals
    }

    /// Returns the index of the topmost fully opaque `FullScreenCover` (settled at `t >= 0.999`
    /// and `eff_opacity >= 0.999`), if any. Used for occlusion culling of the base page, main tree,
    /// and live-liquid sidebar capture.
    pub(crate) fn opaque_fullscreen_cover_index(&self) -> Option<usize> {
        for (oi, ov) in self.overlays.iter().enumerate().rev() {
            if !matches!(ov.kind, OverlayKind::FullScreenCover { .. }) {
                continue;
            }
            let anim_t = runtime_overlay_tag(&ov.kind)
                .and_then(|tag| self.nodes.get(ov.anchor).map(|n| (n.id, tag)))
                .and_then(|k| self.overlay_anims.get(&k))
                .map(|s| s.value.clamp(0.0, 1.0))
                .unwrap_or(1.0);
            let root_op = ov
                .root
                .and_then(|r| self.states.get(&self.nodes[r].id))
                .map(|s| s.eff_opacity)
                .unwrap_or(1.0);
            if anim_t >= 0.999 && root_op >= 0.999 {
                return Some(oi);
            }
        }
        None
    }

    /// True when an opaque `FullScreenCover` currently covers the entire viewport.
    pub fn has_opaque_fullscreen_cover(&self) -> bool {
        self.opaque_fullscreen_cover_index().is_some()
    }

    pub(super) fn check_ui_scale_change(&mut self) -> bool {
        let cur = glass_core::ui_scale();
        if (cur - self.last_ui_scale).abs() > 1e-6 {
            self.last_ui_scale = cur;
            self.force_rebuild = true;
            self.dirty.set(true);
            self.layout_dirty = true;
            self.needs_redraw = true;
            true
        } else {
            false
        }
    }

    /// Pending transactions queued inside this specific `Runtime` instance (Charter 6.7).
    pub fn pending_transaction_count(&self) -> usize {
        self.tx_queue.pending_len()
    }

    /// Runs `f` with `tx` bound to this specific `Runtime`'s transaction queue (never leaking
    /// into other `Runtime` instances on the same thread).
    pub fn with_transaction<R>(
        &mut self,
        tx: crate::transaction::Transaction,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let queue = self.tx_queue.clone();
        crate::transaction::with_runtime_queue(&queue, || {
            crate::transaction::with_transaction(tx, || f(self))
        })
    }

    fn sync_internal(&mut self) {
        self.check_ui_scale_change();
        if self.dirty.get() || self.build_count == 0 {
            let can_skip = self.build_count > 0
                && !self.force_rebuild
                && !self.last_read_versions.is_empty()
                && self.last_read_versions.iter().all(|r| !r.has_changed());
            if can_skip {
                self.dirty.set(false);
            } else {
                self.rebuild();
            }
        }
        if self.layout_dirty {
            self.run_layout();
        }
        self.compute_visuals();
        self.sanitize_pickers();
        self.sync_presentations();
    }

    fn rebuild(&mut self) {
        self.dirty.set(false);
        self.force_rebuild = false;
        let first_build = self.build_count == 0;
        self.build_count += 1;
        let waker = self.waker.clone();
        let mut hooks = std::mem::take(&mut self.hooks);
        let shared = self.shared.clone();
        let tx_queue = self.tx_queue.clone();
        let (mut element, mut read_snaps) = {
            let app = &mut self.app;
            let mut cx = Cx {
                hooks: &mut hooks,
                index: 0,
                viewport: self.viewport,
                shared: &shared,
            };
            crate::transaction::with_runtime_queue(&tx_queue, || {
                observe_read_snapshots(|| track(waker.clone(), || app.body(&mut cx)))
            })
        };
        // Declarative three-state `.preferred_color_scheme(ColorMode)` synced from the root element.
        if let Some(mode) = element.props.preferred_color_mode {
            let want_dark = match mode {
                glass_core::ColorMode::Light => false,
                glass_core::ColorMode::Dark => true,
                glass_core::ColorMode::System => self.environment.color.system_dark,
            };
            self.environment.color.color_scheme = mode;
            if self.dark != want_dark {
                self.dark = want_dark;
                self.shared.dark.set(want_dark);
                self.needs_redraw = true;
                let app = &mut self.app;
                let mut cx = Cx {
                    hooks: &mut hooks,
                    index: 0,
                    viewport: self.viewport,
                    shared: &shared,
                };
                let (rebuilt, snaps) = crate::transaction::with_runtime_queue(&tx_queue, || {
                    observe_read_snapshots(|| track(waker, || app.body(&mut cx)))
                });
                element = rebuilt;
                read_snaps = snaps;
            }
        }
        self.last_read_signals = read_snaps.iter().map(|r| r.id).collect();
        self.last_read_versions = read_snaps;
        self.hooks = hooks;

        // App-declared window backdrop: evaluated here (rebuild phase, inside the state
        // tracker) so `State` reads subscribe like `body()` and render never touches the app.
        let backdrop_snaps = self.rebuild_backdrop();
        for snap in backdrop_snaps {
            if self.last_read_signals.insert(snap.id) {
                self.last_read_versions.push(snap);
            }
        }

        let old_paths = std::mem::take(&mut self.path_ids);
        let old_disc = std::mem::take(&mut self.node_discriminants);
        let mut new_paths: HashMap<String, u32> = HashMap::new();
        let mut new_disc: HashMap<u32, std::mem::Discriminant<ElementKind>> = HashMap::new();
        let mut keys: HashMap<String, Vec<u32>> = HashMap::new();
        let next_id = &mut self.next_id;
        let (nodes, overlays) = flatten_tree(element, &mut |path, el| {
            let disc = std::mem::discriminant(&el.kind);
            let id = match old_paths.get(path) {
                Some(&id) if old_disc.get(&id) == Some(&disc) => id,
                _ => {
                    let id = *next_id;
                    *next_id += 1;
                    id
                }
            };
            new_paths.insert(path.to_string(), id);
            new_disc.insert(id, disc);
            if let Some(k) = &el.key {
                keys.entry(k.clone()).or_default().push(id);
            }
            id
        });
        self.node_discriminants = new_disc;
        // Main-tree prefix: every node reachable from the root (overlay subtrees are
        // appended after it in presentation order).
        let mut main_len = if nodes.is_empty() { 0 } else { 1 };
        {
            let mut stack = vec![0usize];
            while let Some(i) = stack.pop() {
                for &c in &nodes[i].children {
                    main_len = main_len.max(c + 1);
                    stack.push(c);
                }
            }
        }
        self.main_len = main_len;
        // ---- runtime-drawn overlay enter/exit springs (Menu / Alert / ActionSheet) ----
        let old_overlays = std::mem::take(&mut self.overlays);
        let mut active_overlay_keys: HashSet<(u32, u8)> = HashSet::new();
        for ov in &overlays {
            if let (Some(tag), Some(anchor_id)) = (
                runtime_overlay_tag(&ov.kind),
                nodes.get(ov.anchor).map(|n| n.id),
            ) {
                active_overlay_keys.insert((anchor_id, tag));
            }
        }
        if !first_build {
            for (oi, ov) in old_overlays.into_iter().enumerate() {
                let Some(tag) = runtime_overlay_tag(&ov.kind) else {
                    continue;
                };
                let Some(anchor_id) = self.nodes.get(ov.anchor).map(|n| n.id) else {
                    continue;
                };
                let key = (anchor_id, tag);
                if active_overlay_keys.contains(&key) {
                    continue;
                }
                let rect = self.overlay_rects.get(oi).copied().unwrap_or_default();
                let mut progress = self
                    .overlay_anims
                    .remove(&key)
                    .unwrap_or_else(|| SpringValue::new(1.0));
                progress.target = 0.0;
                if rect.w > 0.0 && rect.h > 0.0 && progress.value > 0.02 {
                    self.exiting_overlays.push(ExitingOverlay {
                        key,
                        kind: ov.kind,
                        rect,
                        dark: ov.dark,
                        progress,
                    });
                }
            }
            while self.exiting_overlays.len() > 8 {
                self.exiting_overlays.remove(0);
            }
        }
        self.overlay_anims.retain(|k, _| active_overlay_keys.contains(k));
        for key in &active_overlay_keys {
            if let Some(sp) = self.overlay_anims.get_mut(key) {
                sp.target = 1.0;
            } else if let Some(ei) = self.exiting_overlays.iter().position(|e| e.key == *key) {
                let mut sp = self.exiting_overlays.remove(ei).progress;
                sp.target = 1.0;
                self.overlay_anims.insert(*key, sp);
            } else {
                let mut sp = SpringValue::new(if first_build { 1.0 } else { 0.0 });
                sp.target = 1.0;
                self.overlay_anims.insert(*key, sp);
            }
        }
        self.overlays = overlays;
        // Menu keyboard / hover state is keyed by overlay index: reset when the set changes.
        self.menu_hover = None;
        self.menu_pressed = None;

        let mut appeared: Vec<(
            u32,
            Option<crate::element::Action>,
            Option<crate::lifecycle::TaskAction>,
        )> = Vec::new();
        for node in &nodes {
            let id = node.id;
            if !self.states.contains_key(&id) {
                if node.el.props.on_appear.is_some() || node.el.props.task.is_some() {
                    appeared.push((
                        id,
                        node.el.props.on_appear.clone(),
                        node.el.props.task.clone(),
                    ));
                }
            }
            self.states
                .entry(id)
                .or_insert_with(|| NodeState::new(node, first_build));
        }
        let used: HashSet<u32> = nodes.iter().map(|n| n.id).collect();
        let mut disappeared: Vec<(u32, Option<crate::element::Action>)> = Vec::new();
        if !first_build && !self.nodes.is_empty() {
            for old in &self.nodes {
                if !used.contains(&old.id) {
                    disappeared.push((old.id, old.el.props.on_disappear.clone()));
                }
            }
        }
        // ---- exit transitions: removed `.transition(..)` subtrees become ghosts -------
        if !first_build && !self.nodes.is_empty() {
            let old_nodes = std::mem::take(&mut self.nodes);
            let removed: HashSet<u32> = old_nodes
                .iter()
                .map(|n| n.id)
                .filter(|id| !used.contains(id))
                .collect();
            for (i, n) in old_nodes.iter().enumerate() {
                if !removed.contains(&n.id) {
                    continue;
                }
                let parent_removed = n
                    .parent
                    .map(|p| removed.contains(&old_nodes[p].id))
                    .unwrap_or(false);
                if parent_removed {
                    continue;
                }
                let Some(spec) = n.el.props.transition else {
                    continue;
                };
                let (_, hi) = arena_subtree_range(&old_nodes, i);
                let mut g_nodes = Vec::with_capacity(hi - i);
                for old in &old_nodes[i..hi] {
                    let mut nn = old.clone();
                    nn.parent = nn
                        .parent
                        .and_then(|p| if p >= i && p < hi { Some(p - i) } else { None });
                    nn.children = old.children.iter().map(|&c| c - i).collect();
                    g_nodes.push(nn);
                }
                let mut g_states = HashMap::new();
                for gn in &g_nodes {
                    if let Some(mut st) = self.states.remove(&gn.id) {
                        st.scroll_dragging = false;
                        st.anim.opacity.target = 0.0;
                        st.anim.off_y.target = st.anim.off_y.value + 10.0;
                        st.anim.spec = Some(spec);
                        st.anim.enter = None;
                        g_states.insert(gn.id, st);
                    }
                }
                let parent_path = n
                    .parent
                    .and_then(|p| old_nodes.get(p))
                    .map(|pn| pn.path.clone());
                let prev_paths: Vec<String> = n
                    .parent
                    .and_then(|p| old_nodes.get(p))
                    .map(|pn| {
                        pn.children
                            .iter()
                            .take_while(|&&c| c != i)
                            .map(|&c| old_nodes[c].path.clone())
                            .collect()
                    })
                    .unwrap_or_default();
                self.ghosts.push(Ghost {
                    nodes: g_nodes,
                    states: g_states,
                    key: n.el.key.clone(),
                    path: n.path.clone(),
                    spec,
                    parent_path,
                    prev_paths,
                });
            }
            while self.ghosts.len() > 24 {
                self.ghosts.remove(0);
            }
        }
        self.states.retain(|id, _| used.contains(id));
        self.nodes = nodes;
        // Window shell: reconcile the runtime shell state (width / collapsed) with the spec.
        self.sync_shell_spec();
        // ---- takeover: a re-inserted node matching a ghost's key / path continues its
        // in-flight opacity / offset springs instead of snapping back to the enter start.
        if !self.ghosts.is_empty() {
            let mut taken = vec![false; self.ghosts.len()];
            for i in 0..self.nodes.len() {
                let id = self.nodes[i].id;
                let key = self.nodes[i].el.key.clone();
                let path = self.nodes[i].path.clone();
                let Some(gi) = self.ghosts.iter().enumerate().position(|(k, g)| {
                    !taken[k]
                        && match (&g.key, &key) {
                            (Some(a), Some(b)) => a == b,
                            (None, _) => g.path == path,
                            _ => false,
                        }
                }) else {
                    continue;
                };
                taken[gi] = true;
                let g = &self.ghosts[gi];
                let src = g.states.get(&g.nodes[0].id);
                if let (Some(src), Some(dst)) = (src, self.states.get_mut(&id)) {
                    dst.anim.opacity.value = src.anim.opacity.value.clamp(0.0, 1.0);
                    dst.anim.off_y.value = src.anim.off_y.value;
                    dst.anim.off_x.value = src.anim.off_x.value;
                    if dst.anim.spec.is_none() {
                        dst.anim.enter = Some(g.spec);
                    }
                }
            }
            let mut k = 0usize;
            self.ghosts.retain(|_| {
                let keep = !taken[k];
                k += 1;
                keep
            });
        }
        self.path_ids = new_paths;
        self.keys = keys;

        let sync_waker = self.waker.clone();
        track(sync_waker, || {
            for i in 0..self.nodes.len() {
                self.sync_widget(i);
                self.update_anim(i);
            }
        });
        if let Some(f) = self.focus {
            if !used.contains(&f) {
                self.focus = None;
                self.input.set_focus(None);
            }
        }
        if let Some(p) = self.pressed {
            if !used.contains(&p) {
                self.pressed = None;
            }
        }
        if let Some(s) = self.drag_slider {
            if !used.contains(&s) {
                self.drag_slider = None;
            }
        }
        if let Some(h) = self.hovered {
            if !used.contains(&h) {
                self.hovered = None;
                self.hover_chain.clear();
            }
        }
        if let Some(t) = self.hover_tip {
            if !used.contains(&t) {
                self.hover_tip = None;
                self.hover_time = 0.0;
                self.tooltip_shown = false;
            }
        }
        // `.focused(bool)`: a rising edge focuses the node (last one in pre-order wins); a
        // falling edge releases focus if this node holds it. Staying `.focused(true)` never
        // steals focus back after the user moved elsewhere.
        let mut want_focus: Option<u32> = None;
        let mut want_blur: Option<u32> = None;
        for i in 0..self.nodes.len() {
            let id = self.nodes[i].id;
            let req = self.nodes[i].el.props.focused;
            let Some(st) = self.states.get_mut(&id) else {
                continue;
            };
            let prev = st.focus_req;
            st.focus_req = req;
            match (prev, req) {
                (p, Some(true)) if p != Some(true) => want_focus = Some(id),
                (Some(true), Some(false)) | (Some(true), None) => want_blur = Some(id),
                _ => {}
            }
        }
        if let Some(id) = want_focus {
            let ok = self
                .node_by_id(id)
                .map(|n| node_focusable(n) && n.el.props.enabled)
                .unwrap_or(false);
            if ok && self.focus != Some(id) {
                self.set_focus(Some(id));
            }
        }
        if let Some(id) = want_blur {
            if self.focus == Some(id) {
                self.set_focus(None);
            }
        }
        // Overlay focus trap / restore: entering a blocking overlay (alert / sheet / popover /
        // menu) remembers the previously focused node, moves focus inside the overlay and
        // keeps Tab there; leaving the overlay restores the remembered node.
        self.sync_overlay_focus();
        self.layout_dirty = true;
        // Apply side effects requested from `Cx` during `body` (set_dark / request_focus /
        // toast) now that the new tree, keys and states are in place.
        self.drain_commands();

        // Lifecycle & identity-bound task reconciliation (Charter 6.6).
        for (id, on_disappear) in disappeared {
            self.lifecycle.cancel_for(id);
            if let Some(cb) = on_disappear {
                cb();
            }
        }
        for (id, on_appear, task) in appeared {
            if let Some(cb) = on_appear {
                cb();
            }
            if let Some(t) = task {
                self.lifecycle.spawn_for(id, &t);
            }
        }

        // Process pending update transactions owned by this Runtime instance (Charter 6.7).
        let txs = self.tx_queue.drain_pending();
        let disable_all = self.environment.reduce_motion
            || txs.iter().any(|t| t.disables_animations);
        let tx_anim = txs.iter().rev().find_map(|t| t.animation);
        if disable_all {
            for st in self.states.values_mut() {
                st.anim.opacity.snap(st.anim.opacity.target);
                st.anim.off_x.snap(st.anim.off_x.target);
                st.anim.off_y.snap(st.anim.off_y.target);
                st.anim.scale.snap(st.anim.scale.target);
            }
            for sp in self.overlay_anims.values_mut() {
                sp.snap(sp.target);
            }
        } else {
            for st in self.states.values_mut() {
                if st.eff_reduce_motion {
                    st.anim.opacity.snap(st.anim.opacity.target);
                    st.anim.off_x.snap(st.anim.off_x.target);
                    st.anim.off_y.snap(st.anim.off_y.target);
                    st.anim.scale.snap(st.anim.scale.target);
                } else if let Some(spec) = tx_anim {
                    let has_delta = (st.anim.opacity.value - st.anim.opacity.target).abs() > 1e-4
                        || (st.anim.off_x.value - st.anim.off_x.target).abs() > 1e-4
                        || (st.anim.off_y.value - st.anim.off_y.target).abs() > 1e-4
                        || (st.anim.scale.value - st.anim.scale.target).abs() > 1e-4;
                    if has_delta {
                        st.anim.spec = Some(spec);
                    }
                }
            }
        }
        for tx in txs {
            if let Some(cb) = tx.on_complete {
                if disable_all {
                    cb();
                } else {
                    self.pending_completions.push(cb);
                }
            }
        }
    }

    /// Full frame: page backdrop -> blit -> glass phase (panels, cards, controls) -> present.
    pub fn render(&mut self, engine: &mut GlassEngine, present: bool) {
        render::render_frame(self, engine, present);
    }

    /// Renders the frame but never calls `present` (screenshot mode).
    pub fn render_without_present(&mut self, engine: &mut GlassEngine) {
        render::render_frame(self, engine, false);
    }
}

/// What the pointer resolves to: a node, a menu row, a blocking overlay surface, or nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HitTarget {
    /// An interactive node (main tree or overlay content).
    Node(u32),
    /// A menu row inside overlay `overlay`.
    Menu { overlay: usize, item: usize },
    /// An option row of the open `picker` popup on node `node`.
    PickerItem { node: u32, item: usize },
    /// The open `picker` popup's padding (`dismiss = false`, swallowed) or the area outside
    /// the popup (`dismiss = true`: clicking closes the picker and is swallowed).
    PickerBlocked { dismiss: bool },
    /// An alert dialog button inside overlay `overlay` (`button` = display-list index).
    AlertButton { overlay: usize, button: usize },
    /// A traffic-light bead of the window shell (`0` red / `1` yellow / `2` green).
    WindowButton { button: usize },
    /// The sidebar toggle capsule of the window shell.
    SidebarToggle,
    /// A navigation row of the docked shell sidebar.
    SidebarItem { index: usize },
    /// Empty docked-sidebar surface (swallowed; never falls through to the detail tree).
    Sidebar,
    /// A blocking overlay area: `dismiss` = clicking it dismisses the overlay (popover /
    /// menu); otherwise it is swallowed (sheet / alert scrim, popover or menu padding).
    Blocked { overlay: usize, dismiss: bool },
    None,
}

fn rect_contains(r: Rect, x: f32, y: f32) -> bool {
    // Zero / negative area rects (empty clips, collapsed nodes) never contain a point.
    r.w > 0.0 && r.h > 0.0 && x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h
}

fn segmented_cell_at(track: Rect, count: usize, x: f32) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let cells = SegmentedState::cell_rects(track, count);
    cells.iter().position(|r| x >= r.x && x <= r.x + r.w)
}

pub(crate) fn node_interactive(node: &Node) -> bool {
    node.el.props.on_click.is_some()
        || node.el.props.on_click_cx.is_some()
        || node.el.props.on_right_click.is_some()
        || node.el.props.on_right_click_cx.is_some()
        || node.el.props.on_hover.is_some()
        || node.el.props.on_hover_cx.is_some()
        || node.el.props.on_press.is_some()
        || node.el.props.on_press_cx.is_some()
        || node.el.props.on_drag.is_some()
        || node.el.props.on_double_click.is_some()
        || matches!(
            node.el.kind,
            ElementKind::Button(_)
                | ElementKind::IconButton(_)
                | ElementKind::Toggle { .. }
                | ElementKind::Slider { .. }
                | ElementKind::Segmented { .. }
                | ElementKind::Picker { .. }
                | ElementKind::Checkbox { .. }
                | ElementKind::RadioGroup { .. }
                | ElementKind::Stepper { .. }
                | ElementKind::DisclosureHeader { .. }
                | ElementKind::TextInput { .. }
                | ElementKind::TextArea { .. }
                | ElementKind::BarChart { .. }
                | ElementKind::AreaChart { .. }
                | ElementKind::DonutChart { .. }
        )
}

pub(crate) fn node_focusable(node: &Node) -> bool {
    if let Some(f) = node.el.props.focusable {
        return f;
    }
    matches!(
        node.el.kind,
        ElementKind::TextInput { .. }
            | ElementKind::TextArea { .. }
            | ElementKind::Button(_)
            | ElementKind::IconButton(_)
            | ElementKind::Toggle { .. }
            | ElementKind::Slider { .. }
            | ElementKind::Segmented { .. }
            | ElementKind::Picker { .. }
            | ElementKind::Checkbox { .. }
            | ElementKind::DisclosureHeader { .. }
    )
}

/// Single-line text field or multi-line editor (both edit `WidgetState::Text`).
pub(crate) fn is_text_kind(kind: &ElementKind) -> bool {
    matches!(kind, ElementKind::TextInput { .. } | ElementKind::TextArea { .. })
}

/// Contiguous arena range `[root, hi)` covered by the subtree rooted at `root` in `nodes`.
fn arena_subtree_range(nodes: &[Node], root: usize) -> (usize, usize) {
    let mut hi = (root + 1).min(nodes.len());
    let mut stack = vec![root];
    while let Some(i) = stack.pop() {
        for &c in &nodes[i].children {
            hi = hi.max(c + 1);
            stack.push(c);
        }
    }
    (root, hi)
}
