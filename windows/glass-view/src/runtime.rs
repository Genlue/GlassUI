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
use crate::state::{track, AppCx, HookStore, State};
use crate::tree::{flatten_tree, Node, OverlayRoot};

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

/// State shared between the runtime and `Cx` while an app callback runs.
pub(crate) struct Shared {
    dark: Cell<bool>,
    commands: RefCell<Vec<Command>>,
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
                    t.step(dt);
                }
                false
            }
            WidgetState::Button(p) | WidgetState::IconButton(p) => p.step(dt),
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
            _ => WidgetState::None,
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
            scroll: SpringValue::new(0.0),
            scroll_max: 0.0,
            scroll_x: SpringValue::new(0.0),
            scroll_x_max: 0.0,
            scroll_dragging: false,
            h_scroll: 0.0,
            editor_scroll: 0.0,
            // `None` so a first build with `.focused(true)` counts as a rising edge.
            focus_req: None,
            anim,
        }
    }

    fn tick(&mut self, dt: f32, focused_text: bool) -> (bool, bool) {
        let mut active = self.widget.step(dt, focused_text);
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
            let mut moving = false;
            moving |= self.anim.opacity.step(dt, params);
            moving |= self.anim.off_x.step(dt, params);
            moving |= self.anim.off_y.step(dt, params);
            moving |= self.anim.scale.step(dt, params);
            if self.anim.spec.is_none() && !moving {
                self.anim.enter = None;
            }
            active |= moving;
        }
        (active, scroll_moved)
    }
}

/// Measurement adapter that reads through a raw engine pointer refreshed by the host.
struct EnginePtrMeasure(*const GlassEngine);
impl TextMeasure for EnginePtrMeasure {
    fn measure(&self, req: &TextRequest<'_>) -> Measured {
        // SAFETY: host refreshes this pointer before every sync/render while the engine is alive.
        let engine = unsafe { &*self.0 };
        layout::EngineTextMeasure::new(engine).measure(req)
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

/// Declarative retained-view runtime.
pub struct Runtime {
    app: Box<dyn App>,
    theme: ThemeConfig,
    dark: bool,
    viewport: (f32, f32),
    pub(crate) nodes: Vec<Node>,
    pub(crate) states: HashMap<u32, NodeState>,
    path_ids: HashMap<String, u32>,
    keys: HashMap<String, Vec<u32>>,
    next_id: u32,
    hooks: HookStore,
    dirty: Rc<Cell<bool>>,
    waker: Rc<dyn Fn()>,
    wake_host: Rc<RefCell<Option<Box<dyn Fn()>>>>,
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
    /// Toasts waiting for a visible slot (FIFO).
    toast_queue: std::collections::VecDeque<ToastPayload>,
    /// Maximum simultaneously visible toasts (default 3, see `TOAST_MAX_VISIBLE`).
    toast_max_visible: usize,
    /// Focused button index (into `alert_display_buttons`) while an alert dialog is open.
    pub(crate) alert_focus: Option<usize>,
    /// Alert button currently held down (overlay index, display button index).
    alert_pressed: Option<(usize, usize)>,
    /// Blocking overlay scopes in presentation order (bottom → top); each entry remembers
    /// the focus node from just before that overlay opened, so closing overlays restores
    /// focus one layer at a time (a stacked sheet → alert → popover unwinds correctly).
    overlay_stack: Vec<OverlayFocusEntry>,
    /// Last completed click / multi-click run (position, target, count, time) used to detect
    /// double / triple clicks from repeated `--click` / pointer clicks as well as the host's
    /// `WM_LBUTTONDBLCLK`.
    last_click: Option<ClickRecord>,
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

/// One child fragment exposed to UIA (`Runtime::uia_nodes`): name, coarse control type
/// (`uia::control_types::*`), logical rect and state.
#[derive(Debug, Clone)]
pub struct UiaNodeInfo {
    pub name: String,
    pub control_type: i32,
    pub rect: Rect,
    pub focusable: bool,
    pub enabled: bool,
    pub focused: bool,
}

impl Runtime {
    /// Mounts `A`, calling `App::new` with the provided options (args, viewport, dark).
    pub fn mount<A: App>(opts: RuntimeOptions) -> Self {
        let mut app_cx = AppCx::new(opts.args, opts.viewport, opts.dark);
        let app = A::new(&mut app_cx);
        let dirty = Rc::new(Cell::new(true));
        let wake_host: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));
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
            toast_pressed: None,
            next_toast_id: 1,
            engine: None,
            scroll_drag: None,
            text_drag: None,
            gesture_drag: None,
            ghosts: Vec::new(),
            toast_queue: std::collections::VecDeque::new(),
            toast_max_visible,
            alert_focus: None,
            alert_pressed: None,
            overlay_stack: Vec::new(),
            last_click: None,
        }
    }

    /// Convenience: mount with default options and a viewport.
    pub fn new<A: App>(viewport: (f32, f32)) -> Self {
        Self::mount::<A>(RuntimeOptions {
            viewport,
            ..RuntimeOptions::default()
        })
    }

    /// Installs the host wake callback invoked whenever a `State` changes.
    pub fn set_wake_host(&mut self, f: impl Fn() + 'static) {
        *self.wake_host.borrow_mut() = Some(Box::new(f));
    }

    /// Replaces the text metrics provider (tests use `FakeTextMeasure`). Disables the
    /// DirectWrite caret probe (pure `TextMeasure`-based geometry is used instead).
    pub fn set_measure(&mut self, measure: Box<dyn TextMeasure>) {
        self.measure = measure;
        self.engine = None;
        self.layout_dirty = true;
    }

    /// Points text measurement at the live engine (DirectWrite). Call before input/frames.
    pub fn use_engine_measure(&mut self, engine: &GlassEngine) {
        self.measure = Box::new(EnginePtrMeasure(engine as *const GlassEngine));
        self.engine = Some(engine as *const GlassEngine);
        self.input.dpi_scale = engine.dpi_scale.max(0.01);
        self.layout_dirty = true;
    }

    pub fn set_hwnd(&mut self, hwnd: HWND) {
        self.hwnd = Some(hwnd.0 as isize);
    }

    pub fn set_theme(&mut self, theme: ThemeConfig) {
        self.theme = theme;
        self.needs_redraw = true;
    }

    pub fn theme(&self) -> &ThemeConfig {
        &self.theme
    }

    pub fn dark(&self) -> bool {
        self.dark
    }

    /// Switches light/dark appearance (equivalent to theme `.dark(bool)`). Also reflected by
    /// `Cx::dark()` inside the app; `Cx::set_dark` calls this path from the app side.
    pub fn set_dark(&mut self, dark: bool) {
        self.dark = dark;
        self.shared.dark.set(dark);
        self.dirty.set(true);
        self.needs_redraw = true;
    }

    pub fn viewport(&self) -> (f32, f32) {
        self.viewport
    }

    /// Resizes the root viewport (dp) and marks layout dirty.
    pub fn set_viewport(&mut self, w: f32, h: f32) {
        let vp = (w.max(0.0), h.max(0.0));
        if (vp.0 - self.viewport.0).abs() > 1e-3 || (vp.1 - self.viewport.1).abs() > 1e-3 {
            self.viewport = vp;
            self.layout_dirty = true;
            self.needs_redraw = true;
        }
    }

    /// Forces the next frame to re-run `App::body`.
    pub fn mark_dirty(&mut self) {
        self.dirty.set(true);
    }

    /// Whether a body rebuild is pending.
    pub fn is_dirty(&self) -> bool {
        self.dirty.get()
    }

    // -------------------------------------------------------------- sync

    /// Rebuilds / lays out / recomputes visual transforms as needed. Cheap when clean.
    pub fn sync(&mut self) {
        self.sync_internal();
    }

    fn sync_internal(&mut self) {
        if self.dirty.get() || self.build_count == 0 {
            self.rebuild();
        }
        if self.layout_dirty {
            self.run_layout();
        }
        self.compute_visuals();
    }

    fn rebuild(&mut self) {
        self.dirty.set(false);
        let first_build = self.build_count == 0;
        self.build_count += 1;
        let waker = self.waker.clone();
        let mut hooks = std::mem::take(&mut self.hooks);
        let shared = self.shared.clone();
        let element = {
            let app = &mut self.app;
            let mut cx = Cx {
                hooks: &mut hooks,
                index: 0,
                viewport: self.viewport,
                shared: &shared,
            };
            track(waker, || app.body(&mut cx))
        };
        self.hooks = hooks;

        let old_paths = std::mem::take(&mut self.path_ids);
        let mut new_paths: HashMap<String, u32> = HashMap::new();
        let mut keys: HashMap<String, Vec<u32>> = HashMap::new();
        let next_id = &mut self.next_id;
        let (nodes, overlays) = flatten_tree(element, &mut |path, el| {
            let id = match old_paths.get(path) {
                Some(&id) => id,
                None => {
                    let id = *next_id;
                    *next_id += 1;
                    id
                }
            };
            new_paths.insert(path.to_string(), id);
            if let Some(k) = &el.key {
                keys.entry(k.clone()).or_default().push(id);
            }
            id
        });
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
        self.overlays = overlays;
        // Menu keyboard / hover state is keyed by overlay index: reset when the set changes.
        self.menu_hover = None;
        self.menu_pressed = None;

        for i in 0..nodes.len() {
            let id = nodes[i].id;
            if !self.states.contains_key(&id) {
                let st = NodeState::new(&nodes[i], first_build);
                self.states.insert(id, st);
            }
        }
        let used: HashSet<u32> = nodes.iter().map(|n| n.id).collect();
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
                for j in i..hi {
                    let mut nn = old_nodes[j].clone();
                    nn.parent = nn
                        .parent
                        .and_then(|p| if p >= i && p < hi { Some(p - i) } else { None });
                    nn.children = old_nodes[j].children.iter().map(|&c| c - i).collect();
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
    }

    /// Applies commands queued from `Cx` (appearance switch, focus request, toast).
    fn drain_commands(&mut self) {
        let cmds: Vec<Command> = self.shared.commands.borrow_mut().drain(..).collect();
        for cmd in cmds {
            match cmd {
                Command::SetDark(dark) => {
                    self.dark = dark;
                    self.shared.dark.set(dark);
                    self.layout_dirty = true;
                    self.needs_redraw = true;
                    (self.waker)();
                }
                Command::FocusKey(key) => {
                    self.focus_key_now(&key);
                }
                Command::Toast(payload) => {
                    self.push_toast(payload);
                }
            }
        }
    }

    /// Identity of every open blocking overlay scope, bottom → top (alert / menu / sheet /
    /// popover); `.overlay` decorations are transparent and ignored.
    fn current_overlay_scopes(&self) -> Vec<OverlayScope> {
        let mut out = Vec::new();
        for ov in self.overlays.iter() {
            let scope = match &ov.kind {
                OverlayKind::Overlay { .. } => continue,
                OverlayKind::Alert { .. } | OverlayKind::ActionSheet { .. } => {
                    match self.nodes.get(ov.anchor) {
                        Some(n) => OverlayScope::Alert(n.id),
                        None => continue,
                    }
                }
                OverlayKind::Menu { .. } => match self.nodes.get(ov.anchor) {
                    Some(n) => OverlayScope::Menu(n.id),
                    None => continue,
                },
                OverlayKind::Sheet { .. } | OverlayKind::Popover { .. } => {
                    let Some(id) = ov
                        .root
                        .and_then(|r| self.nodes.get(r))
                        .or_else(|| self.nodes.get(ov.anchor))
                        .map(|n| n.id)
                    else {
                        continue;
                    };
                    OverlayScope::Nodes(id)
                }
            };
            out.push(scope);
        }
        out
    }

    /// Whether `id` is present, focusable and enabled in the current tree.
    fn focusable_alive(&self, id: u32) -> bool {
        self.node_by_id(id)
            .map(|n| node_focusable(n) && n.el.props.enabled && node_focusable(n))
            .unwrap_or(false)
    }

    /// Moves focus into a newly opened blocking overlay scope.
    fn enter_overlay_scope(&mut self, scope: Option<OverlayScope>) {
        match scope {
            Some(OverlayScope::Alert(_)) => {
                self.set_focus(None);
                self.alert_focus = Some(self.alert_default_index());
            }
            Some(OverlayScope::Menu(_)) => {
                self.set_focus(None);
                self.menu_cursor = None;
            }
            Some(OverlayScope::Nodes(root_id)) => {
                let inside = self
                    .focus
                    .map(|f| self.in_subtree_of(root_id, f))
                    .unwrap_or(false);
                if !inside {
                    let first = self.first_focusable_within(root_id);
                    self.set_focus(first);
                }
            }
            None => {}
        }
    }

    /// Index of the topmost open alert overlay.
    pub(crate) fn topmost_alert_overlay(&self) -> Option<usize> {
        self.overlays
            .iter()
            .rposition(|o| matches!(o.kind, OverlayKind::Alert { .. } | OverlayKind::ActionSheet { .. }))
    }

    /// Display buttons of the open alert (index `oi`), or empty when there is none.
    pub(crate) fn alert_buttons(&self, oi: usize) -> Vec<crate::element::AlertButton> {
        match self.overlays.get(oi).map(|o| &o.kind) {
            Some(OverlayKind::Alert { options, .. })
            | Some(OverlayKind::ActionSheet { options, .. }) => {
                crate::layout::alert_display_buttons(options)
            }
            _ => Vec::new(),
        }
    }

    /// Default focused button index of the topmost alert: the first `Default`-styled button,
    /// otherwise the last non-Cancel button, otherwise the first button.
    fn alert_default_index(&self) -> usize {
        let Some(oi) = self.topmost_alert_overlay() else {
            return 0;
        };
        let buttons = self.alert_buttons(oi);
        if let Some(i) = buttons
            .iter()
            .position(|b| b.style == AlertButtonStyle::Default)
        {
            return i;
        }
        if let Some(i) = buttons
            .iter()
            .rposition(|b| b.style != AlertButtonStyle::Cancel)
        {
            return i;
        }
        0
    }

    fn index_of_id(&self, id: u32) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }

    fn in_subtree_of(&self, root_id: u32, id: u32) -> bool {
        let (Some(root), Some(target)) = (self.index_of_id(root_id), self.index_of_id(id)) else {
            return false;
        };
        let (lo, hi) = self.subtree_range(root);
        target >= lo && target < hi
    }

    fn first_focusable_within(&self, root_id: u32) -> Option<u32> {
        let root = self.index_of_id(root_id)?;
        let (lo, hi) = self.subtree_range(root);
        for i in lo..hi.min(self.nodes.len()) {
            let n = &self.nodes[i];
            if !node_focusable(n) || !n.el.props.enabled {
                continue;
            }
            if let Some(st) = self.states.get(&n.id) {
                if st.eff_enabled && st.eff_target_opacity > 0.05 {
                    return Some(n.id);
                }
            }
        }
        None
    }

    /// Applies the overlay focus-trap / restore transitions after a rebuild.
    fn sync_overlay_focus(&mut self) {
        let new_stack = self.current_overlay_scopes();
        let old_len = self.overlay_stack.len();
        let mut k = 0usize;
        while k < old_len && k < new_stack.len() && self.overlay_stack[k].scope == new_stack[k] {
            k += 1;
        }
        if k == old_len && k == new_stack.len() {
            // Same stack: keep the focused alert button valid (the button list may shrink).
            if matches!(new_stack.last(), Some(OverlayScope::Alert(_))) {
                let oi = self.topmost_alert_overlay();
                let len = oi.map(|o| self.alert_buttons(o).len()).unwrap_or(0);
                if len == 0 {
                    self.alert_focus = None;
                } else if self.alert_focus.map(|i| i >= len).unwrap_or(true) {
                    self.alert_focus = Some(self.alert_default_index());
                }
            }
            return;
        }
        let grew = new_stack.len() > old_len && k == old_len;
        // Pop closed overlays (top first): `closed_returns[0]` is the focus saved when the
        // topmost closed overlay opened.
        let mut closed_returns: Vec<Option<u32>> = Vec::new();
        while self.overlay_stack.len() > k {
            if let Some(e) = self.overlay_stack.pop() {
                closed_returns.push(e.return_to);
            }
        }
        // Push newly opened overlays, each saving the focus that existed just before it.
        for scope in new_stack.iter().skip(k) {
            let ret = self.focus;
            self.overlay_stack.push(OverlayFocusEntry {
                scope: *scope,
                return_to: ret,
            });
        }
        if grew {
            self.enter_overlay_scope(new_stack.last().copied());
            return;
        }
        // Something closed: restore the saved focus one layer at a time.
        let ret = closed_returns.first().copied().flatten();
        match new_stack.last().copied() {
            None => {
                // All overlays closed: focus returns to the opener (outermost saved node).
                let base = closed_returns.last().copied().flatten();
                self.alert_focus = None;
                match base {
                    Some(id) if self.focusable_alive(id) => self.set_focus(Some(id)),
                    _ => self.set_focus(None),
                }
            }
            Some(OverlayScope::Alert(_)) => {
                self.set_focus(None);
                self.alert_focus = Some(self.alert_default_index());
            }
            Some(OverlayScope::Menu(_)) => {
                self.set_focus(None);
                self.menu_cursor = None;
                self.alert_focus = None;
            }
            Some(OverlayScope::Nodes(root_id)) => {
                self.alert_focus = None;
                // Only restore inside the overlay that is now on top; a node outside its
                // scope falls back to the first focusable node of that overlay.
                let allowed = ret
                    .filter(|&id| self.focusable_alive(id) && self.in_subtree_of(root_id, id));
                match allowed {
                    Some(id) => self.set_focus(Some(id)),
                    None => {
                        let inside = self
                            .focus
                            .map(|f| self.in_subtree_of(root_id, f) && self.focusable_alive(f))
                            .unwrap_or(false);
                        if !inside {
                            let first = self.first_focusable_within(root_id);
                            self.set_focus(first);
                        }
                    }
                }
            }
        }
    }

    /// Focuses the first node carrying `key` when it is focusable and enabled.
    fn focus_key_now(&mut self, key: &str) -> bool {
        let Some(&id) = self.keys.get(key).and_then(|v| v.first()) else {
            return false;
        };
        let Some(node) = self.node_by_id(id) else {
            return false;
        };
        if !node_focusable(node) || !node.el.props.enabled {
            return false;
        }
        if self.focus != Some(id) {
            self.set_focus(Some(id));
        }
        true
    }

    /// Moves keyboard focus to the first node carrying `key` (public; same rules as
    /// `Cx::request_focus`). Returns `true` when focus was given.
    pub fn request_focus(&mut self, key: &str) -> bool {
        self.sync_internal();
        self.focus_key_now(key)
    }

    fn spawn_toast(&mut self, payload: ToastPayload) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ToastState {
            id,
            text: payload.message,
            kind: payload.kind,
            age: 0.0,
            duration: payload.duration,
            action: payload.action,
        });
    }

    /// Moves queued toasts into visible slots up to `toast_max_visible`.
    fn fill_toast_slots(&mut self) {
        while self.toasts.len() < self.toast_max_visible {
            let Some(payload) = self.toast_queue.pop_front() else {
                break;
            };
            self.spawn_toast(payload);
        }
    }

    fn push_toast(&mut self, payload: ToastPayload) {
        // Non-modal, bounded: at most `toast_max_visible` (default 3) live toasts; further
        // toasts queue up FIFO and appear as visible ones expire.
        if self.toasts.len() < self.toast_max_visible {
            self.spawn_toast(payload);
        } else {
            self.toast_queue.push_back(payload);
        }
        self.needs_redraw = true;
        (self.waker)();
    }

    /// Maximum number of simultaneously visible toasts (default [`TOAST_MAX_VISIBLE`] = 3).
    pub fn toast_max_visible(&self) -> usize {
        self.toast_max_visible
    }

    /// Sets the maximum number of simultaneously visible toasts (>= 1). Extra toasts wait in
    /// a FIFO queue; raising the limit fills free slots immediately.
    pub fn set_toast_max_visible(&mut self, max: usize) {
        self.toast_max_visible = max.max(1);
        self.fill_toast_slots();
        self.needs_redraw = true;
    }

    /// Number of toasts waiting for a visible slot.
    pub fn toast_queued_count(&self) -> usize {
        self.toast_queue.len()
    }

    /// Shows a runtime-timed toast (public; same as `Cx::toast`).
    pub fn toast(&mut self, message: impl Into<String>) {
        self.push_toast(ToastPayload::simple(message));
    }

    /// Shows a runtime-timed toast with options (public; same as `Cx::toast_with`).
    pub fn toast_with(&mut self, message: impl Into<String>, options: ToastOptions) {
        self.push_toast(ToastPayload::from_options(message, options));
    }

    /// Runs a plain + `ActionCx` callback pair, then applies the queued commands.
    fn run_callbacks(&mut self, plain: Option<Action>, with_cx: Option<ActionCxAction>) {
        if let Some(f) = plain {
            f();
        }
        if let Some(f) = with_cx {
            let mut acx = ActionCx {
                shared: self.shared.clone(),
            };
            f(&mut acx);
        }
        self.drain_commands();
    }

    /// Runs a `bool`-flag callback pair (`on_hover` / `on_press`), then drains commands.
    fn run_flag_callbacks(
        &mut self,
        plain: Option<FlagAction>,
        with_cx: Option<FlagActionCx>,
        flag: bool,
    ) {
        if let Some(f) = plain {
            f(flag);
        }
        if let Some(f) = with_cx {
            let mut acx = ActionCx {
                shared: self.shared.clone(),
            };
            f(&mut acx, flag);
        }
        self.drain_commands();
    }

    fn sync_widget(&mut self, i: usize) {
        let id = self.nodes[i].id;
        let kind = self.nodes[i].el.kind.clone();
        match kind {
            ElementKind::Toggle { binding } => {
                let on = binding.get();
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::Toggle(t) => {
                        if t.is_on() != on {
                            t.set(on);
                        }
                    }
                    _ => st.widget = WidgetState::Toggle(ToggleState::new(on)),
                }
            }
            ElementKind::Slider {
                binding, min, max, ..
            } => {
                let v = binding.get();
                let v = if max > min { v.clamp(min, max) } else { v };
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::Slider(s) if s.range() == (min, max) => {
                        if (s.value() - v).abs() > 1e-4 {
                            s.set_value(v);
                        }
                    }
                    _ => st.widget = WidgetState::Slider(SliderState::with_range(v, min, max)),
                }
            }
            ElementKind::Segmented { binding, labels } => {
                let sel = binding.get().min(labels.len().saturating_sub(1));
                let len = labels.len().max(1);
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::Segmented(s) if s.len() == len => {
                        if s.selected() != sel {
                            s.select(sel);
                        }
                    }
                    _ => st.widget = WidgetState::Segmented(SegmentedState::new(sel, len)),
                }
            }
            ElementKind::TextInput {
                binding, secure, ..
            } => {
                let v = binding.get();
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                let is_secure = secure;
                match &mut st.widget {
                    WidgetState::Text(t) => {
                        if t.value != v {
                            let mut n = TextInputState::new(v);
                            n.secure = is_secure;
                            *t = n;
                            st.h_scroll = 0.0;
                        } else {
                            t.secure = is_secure;
                        }
                    }
                    _ => {
                        st.widget = WidgetState::Text(TextInputState::new(v));
                        st.h_scroll = 0.0;
                    }
                }
            }
            ElementKind::TextArea { binding, .. } => {
                let v = binding.get();
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::Text(t) => {
                        if t.value != v {
                            *t = TextInputState::new(v);
                        }
                    }
                    _ => st.widget = WidgetState::Text(TextInputState::new(v)),
                }
            }
            ElementKind::Button(_) => {
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                if !matches!(st.widget, WidgetState::Button(_)) {
                    st.widget = WidgetState::Button(PressFeedback::new());
                }
            }
            ElementKind::IconButton(_) => {
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                if !matches!(st.widget, WidgetState::IconButton(_)) {
                    st.widget = WidgetState::IconButton(PressFeedback::new());
                }
            }
            _ => {
                if let Some(st) = self.states.get_mut(&id) {
                    if !matches!(st.widget, WidgetState::None) {
                        st.widget = WidgetState::None;
                    }
                }
            }
        }
    }

    fn update_anim(&mut self, i: usize) {
        let id = self.nodes[i].id;
        let p = &self.nodes[i].el.props;
        let target_op = p.opacity.unwrap_or(1.0).clamp(0.0, 1.0);
        let (tx, ty) = p.offset.unwrap_or((0.0, 0.0));
        let ts = p.scale.unwrap_or(1.0);
        let spec = p.animation;
        let Some(st) = self.states.get_mut(&id) else {
            return;
        };
        st.anim.spec = spec;
        if st.anim.enter.is_none() {
            set_spring(&mut st.anim.opacity, target_op, spec);
            set_spring(&mut st.anim.off_y, ty, spec);
        }
        set_spring(&mut st.anim.off_x, tx, spec);
        set_spring(&mut st.anim.scale, ts, spec);
    }

    fn run_layout(&mut self) {
        let mut scrolls: HashMap<u32, f32> = HashMap::new();
        let mut hscrolls: HashMap<u32, f32> = HashMap::new();
        for node in &self.nodes {
            if let Some(st) = self.states.get(&node.id) {
                scrolls.insert(node.id, st.scroll.value);
                hscrolls.insert(node.id, st.scroll_x.value);
            }
        }
        let out = crate::layout::compute(
            &self.nodes,
            self.main_len,
            &self.overlays,
            self.viewport,
            &*self.measure,
            &scrolls,
            &hscrolls,
        );
        self.overlay_rects = out.overlay_rects.clone();
        for i in 0..self.nodes.len() {
            let rect = out.rects[i];
            let clip = out.clips[i];
            let scroll_max = out.scroll_max[i];
            let hscroll_max = out.hscroll_max[i];
            if let Some(st) = self.states.get_mut(&self.nodes[i].id) {
                st.rect = rect;
                st.clip = clip;
                st.scroll_max = scroll_max;
                st.scroll.target = st.scroll.target.clamp(0.0, scroll_max);
                if st.scroll.value > scroll_max {
                    st.scroll.value = scroll_max;
                }
                st.scroll_x_max = hscroll_max;
                st.scroll_x.target = st.scroll_x.target.clamp(0.0, hscroll_max);
                if st.scroll_x.value > hscroll_max {
                    st.scroll_x.value = hscroll_max;
                }
            }
        }
        self.layout = out;
        self.layout_dirty = false;
        self.relayout_ghosts();
    }

    /// Re-derives each exiting ghost's slot from the fresh layout so it follows reflow (e.g.
    /// rows inserted / removed above it, the viewport resized). The ghost root is placed
    /// where it would sit among its (new) parent's children at its old child index: after
    /// the previous sibling + spacing for `VStack` / `Scroll` (below it) and `HStack` (right
    /// of it). The whole ghost arena is translated by the delta; inner arrangement and size
    /// stay as removed. Ghosts never participate in hit-testing / focus / events.
    fn relayout_ghosts(&mut self) {
        if self.ghosts.is_empty() {
            return;
        }
        for g in &mut self.ghosts {
            let Some(root_id) = g.nodes.first().map(|n| n.id) else {
                continue;
            };
            let Some(root_cur) = g.states.get(&root_id).map(|s| s.rect) else {
                continue;
            };
            let Some(parent_path) = g.parent_path.as_ref() else {
                continue;
            };
            let Some(&pid) = self.path_ids.get(parent_path) else {
                continue;
            };
            let Some(pidx) = self.nodes.iter().position(|n| n.id == pid) else {
                continue;
            };
            let parent = &self.nodes[pidx];
            let Some(p_rect) = self.states.get(&pid).map(|s| s.rect) else {
                continue;
            };
            let padding = parent.el.props.padding;
            let spacing = parent
                .el
                .props
                .spacing
                .unwrap_or(match parent.el.kind {
                    ElementKind::Stack(StackDir::V)
                    | ElementKind::Stack(StackDir::H)
                    | ElementKind::Scroll => 8.0,
                    _ => 0.0,
                });
            let content_x = p_rect.x + padding;
            let content_y = p_rect.y + padding;
            // Slot anchor: the nearest preceding old sibling that still exists in the new
            // tree; without any, the ghost starts at the parent's content origin.
            let prev = g.prev_paths.iter().rev().find_map(|path| {
                let &id = self.path_ids.get(path)?;
                self.states.get(&id).map(|s| s.rect)
            });
            let (nx, ny) = match parent.el.kind {
                ElementKind::Stack(StackDir::V) | ElementKind::Scroll => (
                    content_x,
                    match prev {
                        Some(r) => r.bottom() + spacing,
                        None => content_y,
                    },
                ),
                ElementKind::Stack(StackDir::H) => (
                    match prev {
                        Some(r) => r.right() + spacing,
                        None => content_x,
                    },
                    content_y,
                ),
                _ => continue,
            };
            let (dx, dy) = (nx - root_cur.x, ny - root_cur.y);
            if dx.abs() > 1e-4 || dy.abs() > 1e-4 {
                for st in g.states.values_mut() {
                    st.rect.x += dx;
                    st.rect.y += dy;
                    if let Some(c) = st.clip.as_mut() {
                        c.x += dx;
                        c.y += dy;
                    }
                }
            }
        }
    }

    fn compute_visuals(&mut self) {
        if self.nodes.is_empty() {
            return;
        }
        // One pass per arena segment: the main tree (root 0) and every overlay subtree. An
        // overlay root starts with fresh offset / opacity / enabled state, so overlay
        // content is never shifted or faded by its anchor's ancestors.
        compute_arena_visuals(&self.nodes, &mut self.states, Some(0));
        for ov in &self.overlays {
            if let Some(root) = ov.root {
                compute_arena_visuals(&self.nodes, &mut self.states, Some(root));
            }
        }
        // Exiting ghosts animate their own snapshot arena.
        for g in &mut self.ghosts {
            compute_arena_visuals(&g.nodes, &mut g.states, Some(0));
        }
    }

    // -------------------------------------------------------------- queries

    pub(crate) fn node_by_id(&self, id: u32) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    fn node_index_by_id(&self, id: u32) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }

    /// Result of resolving the pointer against the overlay layer and the main tree.
    pub(crate) fn resolve_hit(&self, x: f32, y: f32) -> HitTarget {
        // Overlays are checked topmost → bottom. Popovers / sheets / menus block the tree
        // behind them; `.overlay` decorations are transparent outside their own nodes.
        for oi in (0..self.overlays.len()).rev() {
            let ov = &self.overlays[oi];
            let rect = self.overlay_rects.get(oi).copied().unwrap_or_default();
            match &ov.kind {
                OverlayKind::Menu { items, .. } => {
                    if rect_contains(rect, x, y) {
                        let rows = layout::menu_row_rects(rect, items);
                        let idx = (0..items.len()).find(|&i| {
                            rows.get(i).map(|r| rect_contains(*r, x, y)).unwrap_or(false)
                        });
                        return match idx {
                            // Separator / disabled rows swallow the hit: no hover, no
                            // activation, and the menu stays open (not an outside click).
                            Some(item)
                                if !items[item].separator && !items[item].disabled =>
                            {
                                HitTarget::Menu { overlay: oi, item }
                            }
                            _ => HitTarget::Blocked { overlay: oi, dismiss: false },
                        };
                    }
                    return HitTarget::Blocked { overlay: oi, dismiss: true };
                }
                OverlayKind::Popover { .. } => {
                    if rect_contains(rect, x, y) {
                        if let Some(id) = self.hit_node_in(ov.root, x, y) {
                            return HitTarget::Node(id);
                        }
                        return HitTarget::Blocked { overlay: oi, dismiss: false };
                    }
                    // Clicking anywhere else (including the anchor) dismisses the popover
                    // and is swallowed so the click does not leak to the tree underneath.
                    return HitTarget::Blocked { overlay: oi, dismiss: true };
                }
                OverlayKind::Sheet { .. } => {
                    if rect_contains(rect, x, y) {
                        if let Some(id) = self.hit_node_in(ov.root, x, y) {
                            return HitTarget::Node(id);
                        }
                    }
                    // Modal: everything outside the sheet's interactive nodes is blocked
                    // (scrim clicks do nothing, nothing underneath can be clicked).
                    return HitTarget::Blocked { overlay: oi, dismiss: false };
                }
                OverlayKind::Alert { options, .. } => {
                    if rect_contains(rect, x, y) {
                        let buttons = crate::layout::alert_display_buttons(options);
                        for (bi, br) in
                            crate::layout::alert_button_layout(rect, &buttons, &*self.measure)
                        {
                            if rect_contains(br, x, y) {
                                return HitTarget::AlertButton {
                                    overlay: oi,
                                    button: bi,
                                };
                            }
                        }
                    }
                    // Modal: the scrim and the panel's empty areas swallow every hit; the
                    // tree (and any overlay below) is not reachable.
                    return HitTarget::Blocked {
                        overlay: oi,
                        dismiss: false,
                    };
                }
                OverlayKind::ActionSheet { options, .. } => {
                    if rect_contains(rect, x, y) {
                        for (bi, br) in crate::layout::action_sheet_button_layout(
                            rect,
                            options,
                            &*self.measure,
                        ) {
                            if rect_contains(br, x, y) {
                                return HitTarget::AlertButton {
                                    overlay: oi,
                                    button: bi,
                                };
                            }
                        }
                    }
                    // Modal: scrim and panel padding swallow every hit.
                    return HitTarget::Blocked {
                        overlay: oi,
                        dismiss: false,
                    };
                }
                OverlayKind::Overlay { .. } => {
                    if let Some(id) = self.hit_node_in(ov.root, x, y) {
                        return HitTarget::Node(id);
                    }
                }
            }
        }
        if let Some(id) = self.hit_node_in(Some(0), x, y) {
            return HitTarget::Node(id);
        }
        HitTarget::None
    }

    /// Topmost interactive node of the subtree rooted at `root` (or of the whole arena when
    /// `root` is `None`) under `(x, y)`, honoring z-order, clips, `.enabled`, `.hit_test`
    /// and animated offset / scale. Visibility uses the **target** opacity so entering
    /// `.transition(..)` nodes are hittable from their first frame.
    fn hit_node_in(&self, root: Option<usize>, x: f32, y: f32) -> Option<u32> {
        let all = self.nodes.len();
        let (lo, hi) = match root {
            Some(root) => self.subtree_range(root),
            None => (0, all),
        };
        for i in (lo..hi.min(all)).rev() {
            let node = &self.nodes[i];
            if !node_interactive(node) {
                continue;
            }
            let Some(st) = self.states.get(&node.id) else {
                continue;
            };
            if !st.eff_enabled || !node.el.props.hit_test || st.eff_target_opacity < 0.02 {
                continue;
            }
            if let Some(clip) = st.vclip {
                if !rect_contains(clip, x, y) {
                    continue;
                }
            }
            if rect_contains(st.visual, x, y) {
                return Some(node.id);
            }
        }
        None
    }

    /// Contiguous arena range `[root, hi)` covered by the subtree rooted at `root`.
    fn subtree_range(&self, root: usize) -> (usize, usize) {
        let mut hi = (root + 1).min(self.nodes.len());
        let mut stack = vec![root];
        while let Some(i) = stack.pop() {
            for &c in &self.nodes[i].children {
                hi = hi.max(c + 1);
                stack.push(c);
            }
        }
        (root, hi)
    }

    /// Topmost interactive node under `(x, y)`, honoring z-order, clips, `.enabled`,
    /// `.hit_test`, animated offset / scale, and the overlay layer (popovers / sheets /
    /// menus block hits behind them; `.overlay` decorations only claim their own nodes).
    pub fn hit_test(&self, x: f32, y: f32) -> Option<HitInfo> {
        match self.resolve_hit(x, y) {
            HitTarget::Node(id) => self.node_by_id(id).map(|n| HitInfo {
                id,
                path: n.path.clone(),
            }),
            _ => None,
        }
    }

    /// Topmost scroll container under `(x, y)`, skipping scroll areas blocked by an overlay.
    fn scroll_at(&self, x: f32, y: f32) -> Option<u32> {
        // A blocking overlay (popover / menu / sheet / alert) swallows the wheel.
        match self.resolve_hit(x, y) {
            HitTarget::Blocked { .. }
            | HitTarget::Menu { .. }
            | HitTarget::AlertButton { .. } => return None,
            _ => {}
        }
        for i in (0..self.main_len).rev() {
            let node = &self.nodes[i];
            if !matches!(node.el.kind, ElementKind::Scroll) {
                continue;
            }
            let Some(st) = self.states.get(&node.id) else {
                continue;
            };
            if let Some(clip) = st.vclip {
                if !rect_contains(clip, x, y) {
                    continue;
                }
            }
            if rect_contains(st.visual, x, y) {
                return Some(node.id);
            }
        }
        None
    }

    /// Layout (visual, animated) rect of the first node carrying `key`.
    pub fn rect_of_key(&self, key: &str) -> Option<Rect> {
        let id = *self.keys.get(key)?.first()?;
        self.states.get(&id).map(|s| s.visual)
    }

    /// Effective local appearance (true = dark) of the first node carrying `key`: the nearest
    /// `.dark(bool)` on the node or its ancestors, otherwise the runtime's global dark flag.
    pub fn effective_dark_of_key(&self, key: &str) -> Option<bool> {
        let id = *self.keys.get(key)?.first()?;
        let mut cur = self.node_index_by_id(id);
        while let Some(i) = cur {
            if let Some(d) = self.nodes[i].el.props.dark {
                return Some(d);
            }
            cur = self.nodes[i].parent;
        }
        Some(self.dark)
    }

    /// Effective appearance of the overlay attached to the first node carrying `anchor_key`:
    /// the overlay inherits the nearest `.dark(bool)` of its anchor's ancestor chain, else the
    /// runtime's global dark flag. `None` when the key is unknown or has no overlay.
    pub fn overlay_dark_for_key(&self, anchor_key: &str) -> Option<bool> {
        let id = *self.keys.get(anchor_key)?.first()?;
        let anchor = self.node_index_by_id(id)?;
        let ov = self.overlays.iter().rev().find(|o| o.anchor == anchor)?;
        Some(ov.dark.unwrap_or(self.dark))
    }

    /// Effective painted opacity of the first node carrying `key` (includes in-flight
    /// transitions / animations). `None` when the key is unknown.
    pub fn opacity_of_key(&self, key: &str) -> Option<f32> {
        let id = *self.keys.get(key)?.first()?;
        self.states.get(&id).map(|s| s.eff_opacity)
    }

    /// Id of the first node carrying `key`.
    pub fn id_of_key(&self, key: &str) -> Option<u32> {
        self.keys.get(key)?.first().copied()
    }

    /// Clip rectangle (animated visual coordinates, dp) that applies when painting the first
    /// node carrying `key`: the intersection of every clipping ancestor's visual rect
    /// (`Scroll` viewport, `Panel` / `Card` bounds, `.clip(true)` nodes). Returns `None` when
    /// the node is unclipped (or the key is unknown). Computed with the exact same rule the
    /// renderer uses for its clip stack, so it can be asserted without a GPU.
    pub fn paint_clip_of_key(&self, key: &str) -> Option<Rect> {
        let id = *self.keys.get(key)?.first()?;
        render::clip_for_node(&self.nodes, &self.states, id)
    }

    /// Visual rect of every keyed node (debugging / self-check helper).
    pub fn key_rects(&self) -> Vec<(String, Rect)> {
        let mut out: Vec<(String, Rect)> = self
            .keys
            .iter()
            .filter_map(|(k, ids)| {
                let id = *ids.first()?;
                Some((k.clone(), self.states.get(&id)?.visual))
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Child fragment candidates for the UI Automation provider (logical dp window
    /// coordinates): every keyed (`.key(..)`) or focusable node in the main tree that is
    /// visible and enabled, with a coarse UIA control type and a display name (tooltip /
    /// button label / text / input value / placeholder / key).
    pub fn uia_nodes(&self) -> Vec<UiaNodeInfo> {
        let mut out = Vec::new();
        for n in self.nodes.iter().take(self.main_len) {
            if n.el.key.is_none() && !node_focusable(n) {
                continue;
            }
            let Some(st) = self.states.get(&n.id) else {
                continue;
            };
            if !st.eff_enabled || st.eff_target_opacity <= 0.05 {
                continue;
            }
            let Some(control_type) = uia_control_type(&n.el.kind, n.el.key.is_some()) else {
                continue;
            };
            let Some(name) = uia_node_name(n, st) else {
                continue;
            };
            out.push(UiaNodeInfo {
                name,
                control_type,
                rect: st.visual,
                focusable: node_focusable(n) && n.el.props.enabled,
                enabled: n.el.props.enabled,
                focused: self.focus == Some(n.id),
            });
        }
        out
    }

    /// Whether a text field / multi-line editor currently owns keyboard focus.
    pub fn has_text_focus(&self) -> bool {
        self.focus
            .and_then(|id| self.node_by_id(id))
            .map(|n| is_text_kind(&n.el.kind))
            .unwrap_or(false)
    }

    /// Text value of the focused (or given) text field, for tests / host inspection.
    pub fn text_state(&self, id: u32) -> Option<&TextInputState> {
        match self.states.get(&id)?.widget {
            WidgetState::Text(ref t) => Some(t),
            _ => None,
        }
    }

    /// Snapshot of every keyed text widget `(key, value, selection range, focused)` — for
    /// `GLASS_VIEW_DUMP=1` host diagnostics and tests.
    pub fn key_text_states(&self) -> Vec<(String, String, Option<(usize, usize)>, bool)> {
        let mut out: Vec<(String, String, Option<(usize, usize)>, bool)> = self
            .keys
            .iter()
            .filter_map(|(k, ids)| {
                let id = *ids.first()?;
                let t = self.text_state(id)?;
                Some((
                    k.clone(),
                    t.value.clone(),
                    t.selection_range(),
                    self.focus == Some(id),
                ))
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Currently focused node id.
    pub fn focused(&self) -> Option<u32> {
        self.focus
    }

    /// Number of live nodes in the retained tree.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Whether the focused text state changed blink phase this tick (host redraw hint).
    pub fn focused_text_value(&self) -> Option<String> {
        let id = self.focus?;
        self.text_state(id).map(|t| t.value.clone())
    }

    // -------------------------------------------------------------- animation

    /// Steps widget springs and per-node animation springs by `dt`. Returns true when the
    /// host should render a new frame (dirty, animating, text focus blink, hover change).
    pub fn tick(&mut self, dt: f32) -> bool {
        let had_dirty = self.dirty.get();
        if had_dirty {
            self.sync_internal();
        }
        let focus_text = self.focus.filter(|id| {
            self.node_by_id(*id)
                .map(|n| is_text_kind(&n.el.kind))
                .unwrap_or(false)
        });
        let mut active = false;
        let mut scroll_moved = false;
        // Step widgets (and blink the focused text caret).
        for (id, st) in self.states.iter_mut() {
            let is_focused = focus_text == Some(*id);
            let (widget_active, scrolled) = st.tick(dt, is_focused);
            active |= widget_active;
            scroll_moved |= scrolled;
        }
        if scroll_moved {
            self.layout_dirty = true;
            active = true;
        }
        // Hover tooltip: appears after TOOLTIP_DELAY seconds of continuous hover.
        let hover_has_tip = self
            .hover_tip
            .and_then(|id| self.node_by_id(id))
            .map(|n| n.el.props.tooltip.is_some())
            .unwrap_or(false);
        if hover_has_tip {
            self.hover_time += dt;
            if !self.tooltip_shown && self.hover_time >= TOOLTIP_DELAY {
                self.tooltip_shown = true;
                self.needs_redraw = true;
                active = true;
            }
        } else if self.tooltip_shown {
            self.tooltip_shown = false;
            self.needs_redraw = true;
            active = true;
        }
        // Exiting ghosts: step their fade / slide springs; drop converged ones.
        if !self.ghosts.is_empty() {
            for g in &mut self.ghosts {
                let params = g.spec.params;
                for st in g.states.values_mut() {
                    st.anim.opacity.step(dt, params);
                    st.anim.off_y.step(dt, params);
                    st.anim.off_x.step(dt, params);
                    st.anim.scale.step(dt, params);
                }
            }
            self.ghosts.retain(|g| {
                let root = g.nodes.first().map(|n| n.id);
                let Some(st) = root.and_then(|id| g.states.get(&id)) else {
                    return false;
                };
                let eps = g.spec.params.threshold.max(0.005);
                !(st.anim.opacity.is_settled(eps) && st.anim.off_y.is_settled(eps))
            });
            active = true;
        }
        // Runtime-timed toasts: age every visible toast, fill freed slots from the FIFO
        // queue (at most `toast_max_visible` on screen), keep frames coming while queued.
        if !self.toasts.is_empty() || !self.toast_queue.is_empty() {
            for t in &mut self.toasts {
                t.age += dt;
            }
            self.toasts.retain(|t| t.age < t.duration);
            self.fill_toast_slots();
            active = true;
        }
        if self.layout_dirty {
            self.sync_internal();
        } else {
            self.compute_visuals();
        }
        let redraw = had_dirty || active || self.needs_redraw || focus_text.is_some();
        self.needs_redraw = false;
        redraw
    }

    /// Snaps every animation / widget spring to its target (deterministic screenshots).
    pub fn settle_animations(&mut self) {
        // Materialize any pending rebuild first: nodes created by it may start mid-way
        // through an enter transition (opacity 0, +10dp rise) and must be snapped too.
        self.sync_internal();
        self.sync_internal();
        for st in self.states.values_mut() {
            st.anim.opacity.snap(st.anim.opacity.target);
            st.anim.off_x.snap(st.anim.off_x.target);
            st.anim.off_y.snap(st.anim.off_y.target);
            st.anim.scale.snap(st.anim.scale.target);
            st.scroll.snap(st.scroll.target);
            st.scroll_x.snap(st.scroll_x.target);
            match &mut st.widget {
                WidgetState::Toggle(t) => {
                    let on = t.is_on();
                    t.snap(on);
                }
                WidgetState::Slider(s) => s.snap(),
                WidgetState::Segmented(s) => s.snap(),
                WidgetState::Button(p) | WidgetState::IconButton(p) => p.snap_rest(),
                _ => {}
            }
        }
        // Deterministic screenshots: show an already-past-delay tooltip at full opacity and
        // park live toasts just after their fade-in.
        if self
            .hover_tip
            .and_then(|id| self.node_by_id(id))
            .map(|n| n.el.props.tooltip.is_some())
            .unwrap_or(false)
        {
            self.hover_time = self.hover_time.max(TOOLTIP_DELAY);
            self.tooltip_shown = true;
        }
        for t in &mut self.toasts {
            t.age = t.age.max(TOAST_FADE + 0.001);
        }
        // Deterministic screenshots: exit transitions are settled to their final state
        // (opacity 0) and the converged ghosts are released immediately.
        for g in &mut self.ghosts {
            for st in g.states.values_mut() {
                st.anim.opacity.snap(st.anim.opacity.target);
                st.anim.off_x.snap(st.anim.off_x.target);
                st.anim.off_y.snap(st.anim.off_y.target);
                st.anim.scale.snap(st.anim.scale.target);
            }
        }
        self.ghosts.retain(|g| {
            g.nodes
                .first()
                .and_then(|n| g.states.get(&n.id))
                .map(|st| st.anim.opacity.value > 0.004 && st.anim.opacity.target > 0.004)
                .unwrap_or(false)
        });
        self.layout_dirty = true;
        self.sync_internal();
    }

    /// Scroll state `(offset, max)` of the first node carrying `key` when it is a `scroll_view`.
    pub fn scroll_offset_of_key(&self, key: &str) -> Option<(f32, f32)> {
        let id = *self.keys.get(key)?.first()?;
        if !matches!(self.node_by_id(id)?.el.kind, ElementKind::Scroll) {
            return None;
        }
        self.states.get(&id).map(|s| (s.scroll.value, s.scroll_max))
    }

    /// Horizontal scroll state `(offset, max)` of the first node carrying `key` when it is a
    /// horizontal `scroll_view`.
    pub fn scroll_x_offset_of_key(&self, key: &str) -> Option<(f32, f32)> {
        let id = *self.keys.get(key)?.first()?;
        if !matches!(self.node_by_id(id)?.el.kind, ElementKind::Scroll) {
            return None;
        }
        self.states.get(&id).map(|s| (s.scroll_x.value, s.scroll_x_max))
    }

    /// Node id whose overlay scrollbar thumb is currently being dragged, if any.
    pub fn drag_state(&self) -> Option<DragState> {
        self.scroll_drag.map(|d| DragState {
            id: d.id,
            axis: d.axis,
        })
    }

    /// Whether a `.on_drag` gesture is currently in progress (for tests).
    pub fn gesture_dragging(&self) -> bool {
        self.gesture_drag.is_some()
    }

    /// Number of exiting `.transition(..)` ghost subtrees still animating (for tests).
    pub fn ghost_count(&self) -> usize {
        self.ghosts.len()
    }

    /// Painted opacity of the oldest exiting ghost's root (for tests); `None` when no ghost
    /// is animating.
    pub fn ghost_opacity(&self) -> Option<f32> {
        let g = self.ghosts.first()?;
        let root = g.nodes.first()?;
        g.states.get(&root.id).map(|s| s.eff_opacity)
    }

    /// Painted (visual) root rects of every exiting ghost, oldest first — after the latest
    /// layout, so callers can observe ghosts following reflow (tests / diagnostics).
    pub fn ghost_rects(&self) -> Vec<Rect> {
        self.ghosts
            .iter()
            .filter_map(|g| {
                let root = g.nodes.first()?;
                g.states.get(&root.id).map(|s| s.visual)
            })
            .collect()
    }

    /// Focused button index of the open alert dialog (index into the alert's display button
    /// list, which equals `AlertOptions::buttons` unless that list is empty).
    pub fn alert_focus_index(&self) -> Option<usize> {
        self.alert_focus
    }

    /// Panel + button geometry of the topmost open alert: `(panel rect, [(button index, rect)])`.
    pub fn alert_geometry(&self) -> Option<(Rect, Vec<(usize, Rect)>)> {
        let oi = self.topmost_alert_overlay()?;
        let panel = *self.overlay_rects.get(oi)?;
        let rects = match &self.overlays[oi].kind {
            OverlayKind::ActionSheet { options, .. } => {
                crate::layout::action_sheet_button_layout(panel, options, &*self.measure)
            }
            _ => {
                let buttons = self.alert_buttons(oi);
                crate::layout::alert_button_layout(panel, &buttons, &*self.measure)
            }
        };
        Some((panel, rects))
    }

    /// Panel rect + stacked `(display button index, rect)` of the topmost action sheet
    /// (same shape as [`Runtime::alert_geometry`]); `None` when no action sheet is open.
    pub fn action_sheet_geometry(&self) -> Option<(Rect, Vec<(usize, Rect)>)> {
        let oi = self.topmost_alert_overlay()?;
        if !matches!(self.overlays.get(oi).map(|o| &o.kind), Some(OverlayKind::ActionSheet { .. }))
        {
            return None;
        }
        self.alert_geometry()
    }

    /// Clickable button rects of the topmost alert, in display-button order.
    pub fn alert_button_rects(&self) -> Vec<Rect> {
        let Some((_, layout)) = self.alert_geometry() else {
            return Vec::new();
        };
        let mut out = vec![Rect::default(); layout.len()];
        for (i, r) in layout {
            if i < out.len() {
                out[i] = r;
            }
        }
        out
    }

    /// Tooltip ready to paint: `(anchor visual rect, text)` while a hovered node's tooltip
    /// delay has elapsed.
    pub(crate) fn tooltip_state(&self) -> Option<(Rect, &str)> {
        if !self.tooltip_shown {
            return None;
        }
        let id = self.hover_tip?;
        let text = self.node_by_id(id)?.el.props.tooltip.as_deref()?;
        let visual = self.states.get(&id)?.visual;
        Some((visual, text))
    }

    /// Text of the tooltip currently on screen (hovered node's `.tooltip(..)` shown after
    /// [`TOOLTIP_DELAY`] seconds), if any.
    pub fn tooltip_visible(&self) -> Option<String> {
        self.tooltip_state().map(|(_, t)| t.to_string())
    }

    /// Number of live runtime-timed toasts (see [`Cx::toast`] / [`Runtime::toast`]).
    pub fn toast_count(&self) -> usize {
        self.toasts.len()
    }

    /// Live toasts `(message, kind)` newest last — for tests / host inspection.
    pub fn toast_messages(&self) -> Vec<(String, ToastKind)> {
        self.toasts
            .iter()
            .map(|t| (t.text.clone(), t.kind))
            .collect()
    }

    /// Age in seconds of the toast at `index` (oldest first), if any.
    pub fn toast_age(&self, index: usize) -> Option<f32> {
        self.toasts.get(index).map(|t| t.age)
    }

    /// Clickable action-button rect (in dp, already expanded by the hit padding) of the
    /// newest toast that carries an action. `None` when no live toast has an action.
    pub fn toast_action_rect(&self) -> Option<Rect> {
        let idx = self.toasts.iter().rposition(|t| t.action.is_some())?;
        let viewport = self.viewport;
        let from_bottom = self.toasts.len() - 1 - idx;
        let t = &self.toasts[idx];
        let (text_w, action_w) = self.toast_metrics(t);
        let content_w = crate::render::toast_content_width(text_w, Some(action_w));
        let base = crate::render::toast_base_rect(viewport, from_bottom, content_w);
        Some(crate::render::toast_action_hit_rect(base, action_w))
    }

    /// Measured `(message width, action label width)` of a toast with the runtime's text
    /// measure (identical inputs to the renderer's DirectWrite measurements).
    fn toast_metrics(&self, t: &ToastState) -> (f32, f32) {
        let tw = self
            .measure
            .measure(&TextRequest {
                text: &t.text,
                size: crate::render::TOAST_FONT_SIZE,
                weight: glass_ui::FontWeight::Medium,
                wrap: false,
                max_width: 1.0e6,
            })
            .width;
        let aw = match &t.action {
            Some((label, _)) => self
                .measure
                .measure(&TextRequest {
                    text: label,
                    size: crate::render::TOAST_ACTION_FONT_SIZE,
                    weight: glass_ui::FontWeight::SemiBold,
                    wrap: false,
                    max_width: 1.0e6,
                })
                .width,
            None => 0.0,
        };
        (tw, aw)
    }

    /// Toast id whose action button contains `(x, y)` (topmost / newest first).
    fn toast_action_at(&self, x: f32, y: f32) -> Option<u64> {
        let viewport = self.viewport;
        let mut from_bottom = 0usize;
        for t in self.toasts.iter().rev() {
            let (text_w, action_w) = self.toast_metrics(t);
            if t.action.is_some() {
                let content_w = crate::render::toast_content_width(text_w, Some(action_w));
                let base = crate::render::toast_base_rect(viewport, from_bottom, content_w);
                let hit = crate::render::toast_action_hit_rect(base, action_w);
                if rect_contains(hit, x, y) {
                    return Some(t.id);
                }
            }
            from_bottom += 1;
        }
        None
    }

    fn dismiss_toast(&mut self, id: u64) -> Option<ToastAction> {
        let idx = self.toasts.iter().position(|t| t.id == id)?;
        let t = self.toasts.remove(idx);
        self.needs_redraw = true;
        t.action
    }

    // -------------------------------------------------------------- text hit-testing

    /// Text-interior rect of a single-line input, mirroring the renderer's geometry:
    /// `GlassTextField` / `GlassSecureField` text box and `SearchFieldFrame::text_rect`.
    fn single_line_text_rect(&self, visual: Rect, t: &TextInputState, search: bool, secure: bool) -> Rect {
        if search {
            let frame = GlassSearchField::frame_for(visual, t);
            SearchFieldFrame::text_rect(visual, frame.clear_enabled, !t.ime_composition.is_empty())
        } else if secure {
            Rect::new(visual.x + 12.0, visual.y, (visual.w - 48.0).max(16.0), visual.h)
        } else {
            Rect::new(visual.x + 12.0, visual.y, (visual.w - 24.0).max(16.0), visual.h)
        }
    }

    /// Width (dp) of `prefix` at the single-line input font (12dp Regular): DirectWrite
    /// layout metrics when an engine is attached, otherwise the installed `TextMeasure`.
    fn input_prefix_x(&self, prefix: &str, line_h: f32) -> f32 {
        if prefix.is_empty() {
            return 0.0;
        }
        if let Some(ptr) = self.engine {
            // SAFETY: the host refreshes the engine pointer before input while it is alive.
            let engine = unsafe { &*ptr };
            if let Ok(layout) = engine.text_layout(
                prefix,
                12.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                4096.0,
                line_h.max(16.0),
            ) {
                let mut m = DWRITE_TEXT_METRICS::default();
                if unsafe { layout.GetMetrics(&mut m) }.is_ok() {
                    return m.widthIncludingTrailingWhitespace;
                }
            }
        }
        self.measure
            .measure(&TextRequest {
                text: prefix,
                size: 12.0,
                weight: glass_ui::FontWeight::Regular,
                wrap: false,
                max_width: 1.0e6,
            })
            .width
    }

    /// Char index of the caret nearest to `x` inside a single-line field showing `display`.
    /// `h_scroll` is the horizontal scroll offset (dp) already applied to the text.
    fn single_line_char_at(&self, display: &str, text_rect: Rect, x: f32, h_scroll: f32) -> usize {
        let chars: Vec<char> = display.chars().collect();
        let n = chars.len();
        if n == 0 {
            return 0;
        }
        let px = x - text_rect.x + h_scroll;
        let mut best = 0usize;
        let mut best_dx = f32::INFINITY;
        for i in 0..=n {
            let prefix: String = chars[..i].iter().collect();
            let cx = self.input_prefix_x(&prefix, text_rect.h);
            let dx = (cx - px).abs();
            if dx < best_dx - 1e-4 {
                best_dx = dx;
                best = i;
            }
        }
        best
    }

    /// Char index nearest to `(x, y)` inside a multi-line `text_editor` (wrapped paragraphs
    /// + internal vertical scroll offset). DirectWrite probe when the engine is attached,
    /// measured approximation otherwise.
    fn editor_char_at(&self, value: &str, visual: Rect, scroll: f32, x: f32, y: f32) -> usize {
        let inner = crate::editor::editor_inner_rect(visual);
        let line_h = crate::editor::editor_line_height(&*self.measure);
        let px = x - inner.x;
        let py = y - (inner.y - scroll);
        if let Some(ptr) = self.engine {
            // SAFETY: the host refreshes the engine pointer before input while it is alive.
            let engine = unsafe { &*ptr };
            let probe = crate::editor::DwriteProbe::new(engine, line_h);
            crate::editor::char_index_at_point(value, inner.w, line_h, px, py, &probe)
        } else {
            let measure = &*self.measure;
            let f = |t: &str, wrap: bool, mw: f32| {
                let m = measure.measure(&TextRequest {
                    text: t,
                    size: crate::layout::EDITOR_FONT_SIZE,
                    weight: glass_ui::FontWeight::Regular,
                    wrap,
                    max_width: mw.max(1.0),
                });
                (m.width, m.height)
            };
            let probe = crate::editor::MeasureProbe {
                measure: &f,
                line_h,
            };
            crate::editor::char_index_at_point(value, inner.w, line_h, px, py, &probe)
        }
    }

    /// Char index under `(x, y)` for a text widget node (`text_field`, `secure_field`,
    /// `search_field`, `text_editor`). `None` for other kinds.
    fn text_char_at(&self, id: u32, x: f32, y: f32) -> Option<usize> {
        let idx = self.node_index_by_id(id)?;
        let node = &self.nodes[idx];
        let st = self.states.get(&id)?;
        let WidgetState::Text(t) = &st.widget else {
            return None;
        };
        let visual = st.visual;
        match &node.el.kind {
            ElementKind::TextInput { search, secure, .. } => {
                let display = if *secure && !t.revealed {
                    "•".repeat(t.value.chars().count())
                } else {
                    t.value.clone()
                };
                let rect = self.single_line_text_rect(visual, t, *search, *secure);
                Some(self.single_line_char_at(&display, rect, x, st.h_scroll))
            }
            ElementKind::TextArea { .. } => {
                Some(self.editor_char_at(&t.value, visual, st.editor_scroll, x, y))
            }
            _ => None,
        }
    }

    /// Recomputes the single-line horizontal scroll offset so the caret stays inside the
    /// text box (0 when the whole text fits). Called after edits and caret moves.
    fn clamp_input_hscroll(&mut self, id: u32) {
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
        let kind = self.nodes[idx].el.kind.clone();
        let ElementKind::TextInput { search, secure, .. } = kind else {
            return;
        };
        let Some(st) = self.states.get(&id) else {
            return;
        };
        let WidgetState::Text(t) = &st.widget else {
            return;
        };
        let display = if secure && !t.revealed {
            "•".repeat(t.value.chars().count())
        } else {
            t.value.clone()
        };
        let rect = self.single_line_text_rect(visual, t, search, secure);
        let caret: String = display.chars().take(t.cursor).collect();
        let caret_x = self.input_prefix_x(&caret, rect.h);
        let total = self.input_prefix_x(&display, rect.h);
        let off = glass_ui::h_scroll_to_keep_caret(st.h_scroll, caret_x, total, rect.w);
        if let Some(st) = self.states.get_mut(&id) {
            st.h_scroll = off;
            // The widget's own painted text (incl. `GlassSearchField`, which draws its text
            // through glass-ui) shifts by the same offset so hit-testing and painting agree.
            if let WidgetState::Text(t) = &mut st.widget {
                t.h_scroll = off;
            }
        }
    }

    // -------------------------------------------------------------- overlay scrollbars

    /// Scrollbar thumb under `(x, y)` (topmost scroll node first), as a drag to start.
    fn scrollbar_at(&self, x: f32, y: f32) -> Option<ScrollDrag> {
        for i in (0..self.main_len).rev() {
            let node = &self.nodes[i];
            if !matches!(node.el.kind, ElementKind::Scroll) {
                continue;
            }
            let Some(st) = self.states.get(&node.id) else {
                continue;
            };
            if !st.eff_enabled || st.eff_target_opacity < 0.02 {
                continue;
            }
            let v = st.visual;
            if !rect_contains(v, x, y) {
                continue;
            }
            if let Some(clip) = st.vclip {
                if !rect_contains(clip, x, y) {
                    continue;
                }
            }
            if st.scroll_max > 0.01 {
                if let Some(th) = crate::render::scrollbar_thumb(
                    v,
                    v.h + st.scroll_max,
                    st.scroll.value,
                    st.scroll_max,
                ) {
                    if rect_contains(crate::render::scrollbar_thumb_hit(th), x, y) {
                        return Some(ScrollDrag {
                            id: node.id,
                            axis: DragAxis::Vertical,
                            grab: y - th.y,
                        });
                    }
                }
            }
            if node.el.props.horizontal && st.scroll_x_max > 0.01 {
                if let Some(th) = crate::render::h_scrollbar_thumb(
                    v,
                    v.w + st.scroll_x_max,
                    st.scroll_x.value,
                    st.scroll_x_max,
                ) {
                    if rect_contains(crate::render::h_scrollbar_thumb_hit(th), x, y) {
                        return Some(ScrollDrag {
                            id: node.id,
                            axis: DragAxis::Horizontal,
                            grab: x - th.x,
                        });
                    }
                }
            }
        }
        None
    }

    /// Updates the dragged scroll node's offset from the pointer position (thumb follows the
    /// pointer proportionally; content offset is set directly, no spring lag).
    fn apply_scroll_drag(&mut self, drag: ScrollDrag, x: f32, y: f32) {
        let Some(st) = self.states.get(&drag.id) else {
            self.scroll_drag = None;
            return;
        };
        let v = st.visual;
        let (max_v, max_h, sv, sh) = (
            st.scroll_max,
            st.scroll_x_max,
            st.scroll.value,
            st.scroll_x.value,
        );
        match drag.axis {
            DragAxis::Vertical => {
                let Some(th) = crate::render::scrollbar_thumb(v, v.h + max_v, sv, max_v) else {
                    return;
                };
                let off = crate::render::scrollbar_drag_vertical(v, th.h, drag.grab, y, max_v);
                if let Some(st) = self.states.get_mut(&drag.id) {
                    st.scroll.value = off;
                    st.scroll.target = off;
                    st.scroll.velocity = 0.0;
                }
            }
            DragAxis::Horizontal => {
                let Some(th) = crate::render::h_scrollbar_thumb(v, v.w + max_h, sh, max_h) else {
                    return;
                };
                let off = crate::render::scrollbar_drag_horizontal(v, th.w, drag.grab, x, max_h);
                if let Some(st) = self.states.get_mut(&drag.id) {
                    st.scroll_x.value = off;
                    st.scroll_x.target = off;
                    st.scroll_x.velocity = 0.0;
                }
            }
        }
        self.layout_dirty = true;
        self.needs_redraw = true;
    }

    // -------------------------------------------------------------- alert helpers

    /// Runs alert button `button` (index into the display list): its `on_action`, then the
    /// overlay's `on_dismiss` (buttons always close the dialog).
    fn activate_alert_button(&mut self, oi: usize, button: usize) {
        let Some(
            OverlayKind::Alert { options, on_dismiss } | OverlayKind::ActionSheet { options, on_dismiss },
        ) = self.overlays.get(oi).map(|o| &o.kind)
        else {
            return;
        };
        let buttons = crate::layout::alert_display_buttons(options);
        let action = buttons.get(button).and_then(|b| b.on_action.clone());
        let dismiss = on_dismiss.clone();
        if let Some(f) = action {
            f();
        }
        if let Some(f) = dismiss {
            f();
        }
        self.needs_redraw = true;
        // Apply any state side effects queued through ActionCx / toast commands.
        self.drain_commands();
    }

    /// Index of the Cancel-styled button of alert `oi` (display list), if any.
    fn alert_cancel_index(&self, oi: usize) -> Option<usize> {
        let buttons = self.alert_buttons(oi);
        buttons
            .iter()
            .position(|b| b.style == AlertButtonStyle::Cancel)
    }

    /// Esc on an open alert: runs the Cancel button (if any), then `on_dismiss`.
    fn escape_alert(&mut self, oi: usize) {
        let cancel = self.alert_cancel_index(oi);
        let dismiss = match self.overlays.get(oi).map(|o| &o.kind) {
            Some(OverlayKind::Alert { on_dismiss, .. })
            | Some(OverlayKind::ActionSheet { on_dismiss, .. }) => on_dismiss.clone(),
            _ => None,
        };
        if let Some(bi) = cancel {
            if let Some(OverlayKind::Alert { options, .. })
            | Some(OverlayKind::ActionSheet { options, .. }) =
                self.overlays.get(oi).map(|o| &o.kind)
            {
                let buttons = crate::layout::alert_display_buttons(options);
                if let Some(f) = buttons.get(bi).and_then(|b| b.on_action.clone()) {
                    f();
                }
            }
        }
        if let Some(f) = dismiss {
            f();
        }
        self.needs_redraw = true;
        self.drain_commands();
    }

    /// Cycles the alert's focused button (Tab / Shift+Tab wrap around, never escaping).
    fn cycle_alert_focus(&mut self, reverse: bool) {
        let Some(oi) = self.topmost_alert_overlay() else {
            return;
        };
        let n = self.alert_buttons(oi).len();
        if n == 0 {
            self.alert_focus = None;
            return;
        }
        let cur = self.alert_focus.unwrap_or(0).min(n - 1);
        let next = if reverse { (cur + n - 1) % n } else { (cur + 1) % n };
        self.alert_focus = Some(next);
        self.needs_redraw = true;
    }

    // -------------------------------------------------------------- pointer events

    /// Result of the hit test against the overlay layer + main tree.
    fn hover_target(&mut self, x: f32, y: f32) {
        let tip = self.tooltip_node_at(x, y);
        self.update_hover_tip(tip);
        match self.resolve_hit(x, y) {
            HitTarget::Node(id) => {
                self.menu_hover = None;
                self.update_hover(Some(id));
            }
            HitTarget::Menu { overlay, item } => {
                if self.menu_hover != Some((overlay, item)) {
                    self.menu_hover = Some((overlay, item));
                    self.needs_redraw = true;
                }
                self.update_hover(None);
            }
            _ => {
                self.menu_hover = None;
                self.update_hover(None);
            }
        }
    }

    /// Topmost node carrying `.tooltip(..)` under `(x, y)` (need not be interactive: a
    /// tooltip on a plain text or icon still shows on hover).
    fn tooltip_node_at(&self, x: f32, y: f32) -> Option<u32> {
        for i in (0..self.nodes.len()).rev() {
            let node = &self.nodes[i];
            if node.el.props.tooltip.is_none() {
                continue;
            }
            let Some(st) = self.states.get(&node.id) else {
                continue;
            };
            if !st.eff_enabled || st.eff_target_opacity < 0.02 {
                continue;
            }
            if let Some(clip) = st.vclip {
                if !rect_contains(clip, x, y) {
                    continue;
                }
            }
            if rect_contains(st.visual, x, y) {
                return Some(node.id);
            }
        }
        None
    }

    /// Switches the tooltip target; the hover delay restarts and a visible tooltip hides.
    fn update_hover_tip(&mut self, new: Option<u32>) {
        if self.hover_tip == new {
            return;
        }
        self.hover_tip = new;
        self.hover_time = 0.0;
        if self.tooltip_shown {
            self.tooltip_shown = false;
            self.needs_redraw = true;
        }
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) {
        self.sync_internal();
        self.cursor = (x, y);
        // Scrollbar thumb drag owns the pointer while active (content never receives clicks).
        if let Some(drag) = self.scroll_drag {
            self.apply_scroll_drag(drag, x, y);
            return;
        }
        self.hover_target(x, y);
        if let Some(id) = self.drag_slider {
            self.apply_slider(id, x);
        }
        // Press-drag text selection: anchor stays at the press point, the caret follows the
        // pointer (clamped to the text; keeps working outside the field).
        if let Some(td) = self.text_drag {
            if self.node_index_by_id(td.id).is_some() {
                if let Some(ci) = self.text_char_at(td.id, x, y) {
                    let mut changed = false;
                    if let Some(st) = self.states.get_mut(&td.id) {
                        if let WidgetState::Text(t) = &mut st.widget {
                            if t.cursor != ci {
                                t.cursor = ci;
                                t.selection_anchor = Some(td.anchor);
                                t.blink_time = 0.0;
                                changed = true;
                            }
                        }
                    }
                    if changed {
                        self.needs_redraw = true;
                    }
                }
            } else {
                self.text_drag = None;
            }
        }
        // `.on_drag` gesture: keeps firing even when the pointer leaves the element.
        if let Some(gd) = self.gesture_drag {
            let dx = x - gd.start.0;
            let dy = y - gd.start.1;
            if dx.abs() > 3.0 || dy.abs() > 3.0 {
                if let Some(g) = self.gesture_drag.as_mut() {
                    g.moved = true;
                }
            }
            let cb = self.node_by_id(gd.id).and_then(|n| n.el.props.on_drag.clone());
            if let Some(f) = cb {
                f(DragPhase::Move, dx, dy);
                self.drain_commands();
                self.needs_redraw = true;
            }
        }
    }

    /// Pointer press with the live engine: installs DirectWrite measurement (caret hit
    /// testing / scrollbar text metrics) and forwards to [`Runtime::pointer_down`].
    pub fn pointer_down_with_engine(&mut self, engine: &GlassEngine, x: f32, y: f32) {
        self.use_engine_measure(engine);
        self.pointer_down(x, y);
    }

    /// Pointer move with the live engine (see [`Runtime::pointer_down_with_engine`]).
    pub fn pointer_move_with_engine(&mut self, engine: &GlassEngine, x: f32, y: f32) {
        self.use_engine_measure(engine);
        self.pointer_move(x, y);
    }

    /// Pointer release with the live engine (see [`Runtime::pointer_down_with_engine`]).
    pub fn pointer_up_with_engine(&mut self, engine: &GlassEngine, x: f32, y: f32) {
        self.use_engine_measure(engine);
        self.pointer_up(x, y);
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) {
        self.sync_internal();
        self.cursor = (x, y);
        self.gesture_drag = None;
        self.text_drag = None;
        // Toasts are painted above everything else: a toast action button swallows the
        // press (activation happens on pointer-up inside the same button).
        if let Some(id) = self.toast_action_at(x, y) {
            self.toast_pressed = Some(id);
            self.pressed = None;
            self.menu_hover = None;
            self.needs_redraw = true;
            return;
        }
        self.toast_pressed = None;
        let hit = self.resolve_hit(x, y);
        // Overlay scrollbar thumb: starts a thumb drag (takes precedence over content clicks
        // inside the same scroll viewport, but never over a blocking overlay).
        let main_hit = match hit {
            HitTarget::Node(id) => self
                .node_index_by_id(id)
                .map(|i| i < self.main_len)
                .unwrap_or(false),
            HitTarget::None => true,
            _ => false,
        };
        if main_hit {
            if let Some(drag) = self.scrollbar_at(x, y) {
                if let Some(st) = self.states.get_mut(&drag.id) {
                    st.scroll_dragging = true;
                }
                self.scroll_drag = Some(drag);
                self.pressed = None;
                self.menu_hover = None;
                self.needs_redraw = true;
                return;
            }
        }
        let hit = match hit {
            HitTarget::Node(id) => Some(id),
            HitTarget::Menu { overlay, item } => {
                self.menu_pressed = Some((overlay, item));
                self.menu_cursor = Some((overlay, item));
                self.menu_hover = Some((overlay, item));
                self.pressed = None;
                self.needs_redraw = true;
                return;
            }
            HitTarget::AlertButton { overlay, button } => {
                self.alert_pressed = Some((overlay, button));
                self.alert_focus = Some(button);
                self.pressed = None;
                self.menu_hover = None;
                self.needs_redraw = true;
                return;
            }
            HitTarget::Blocked { overlay, dismiss } => {
                self.pressed = None;
                self.menu_hover = None;
                self.update_hover(None);
                if dismiss {
                    self.dismiss_overlay(overlay);
                }
                // Alert / sheet scrims keep focus trapped inside the dialog.
                if self.topmost_alert_overlay().is_none() {
                    self.set_focus(None);
                }
                return;
            }
            HitTarget::None => {
                self.pressed = None;
                self.menu_hover = None;
                self.update_hover(None);
                self.set_focus(None);
                return;
            }
        };
        self.update_hover(hit);
        self.pressed = hit;
        let Some(id) = hit else {
            self.set_focus(None);
            return;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let kind = self.nodes[idx].el.kind.clone();
        let on_press = self.nodes[idx].el.props.on_press.clone();
        let on_press_cx = self.nodes[idx].el.props.on_press_cx.clone();
        let on_drag_cb = self.nodes[idx].el.props.on_drag.clone();
        let focusable = node_focusable(&self.nodes[idx]);
        if focusable {
            self.set_focus(Some(id));
        } else {
            self.set_focus(None);
        }
        self.run_flag_callbacks(on_press, on_press_cx, true);
        // `.on_drag` gesture start.
        if let Some(f) = on_drag_cb {
            self.gesture_drag = Some(GestureDrag {
                id,
                start: (x, y),
                moved: false,
            });
            f(DragPhase::Start, 0.0, 0.0);
            self.drain_commands();
        }
        // Text widgets: caret lands on the clicked character gap; the press becomes the
        // selection anchor for a possible drag (unless the search clear button was hit).
        if is_text_kind(&kind) {
            let mut start_caret = true;
            if let ElementKind::TextInput { search: true, .. } = kind {
                let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
                let clear = SearchFieldFrame::clear_rect(visual);
                if rect_contains(clear, x, y) {
                    start_caret = false;
                }
            }
            if start_caret {
                if let Some(ci) = self.text_char_at(id, x, y) {
                    if let Some(st) = self.states.get_mut(&id) {
                        if let WidgetState::Text(t) = &mut st.widget {
                            t.cursor = ci;
                            t.selection_anchor = None;
                            t.blink_time = 0.0;
                            t.clear_ime();
                        }
                    }
                    self.text_drag = Some(TextDrag { id, anchor: ci });
                    self.clamp_input_hscroll(id);
                    self.needs_redraw = true;
                }
            }
        }
        match kind {
            ElementKind::Button(_) | ElementKind::IconButton(_) => {
                if let Some(st) = self.states.get_mut(&id) {
                    match &mut st.widget {
                        WidgetState::Button(p) | WidgetState::IconButton(p) => p.press(),
                        _ => {}
                    }
                }
            }
            ElementKind::Toggle { .. } => {
                if let Some(st) = self.states.get_mut(&id) {
                    if let WidgetState::Toggle(t) = &mut st.widget {
                        t.press();
                    }
                }
            }
            ElementKind::Slider { .. } => {
                self.drag_slider = Some(id);
                if let Some(st) = self.states.get_mut(&id) {
                    if let WidgetState::Slider(s) = &mut st.widget {
                        s.begin_drag();
                    }
                }
                self.apply_slider(id, x);
            }
            ElementKind::TextInput { search: true, .. } => {
                // Trailing clear button hit test (uses the shared pure geometry helper).
                let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
                let clear = SearchFieldFrame::clear_rect(visual);
                if rect_contains(clear, x, y) {
                    let cleared = {
                        let Some(st) = self.states.get_mut(&id) else {
                            return;
                        };
                        if let WidgetState::Text(t) = &mut st.widget {
                            let frame = GlassSearchField::frame_for(visual, t);
                            frame.handle_clear_click(t, x, y)
                        } else {
                            false
                        }
                    };
                    if cleared {
                        self.commit_text(id);
                    }
                }
            }
            _ => {}
        }
        self.needs_redraw = true;
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) {
        self.sync_internal();
        self.cursor = (x, y);
        // Scrollbar thumb drag: release ends it (no click, no content activation).
        if let Some(drag) = self.scroll_drag.take() {
            if let Some(st) = self.states.get_mut(&drag.id) {
                st.scroll_dragging = false;
            }
            self.needs_redraw = true;
            return;
        }
        // Press-drag text selection: releasing keeps the selection.
        self.text_drag = None;
        // Toast action button: release inside the same button invokes it and closes the toast.
        if let Some(id) = self.toast_pressed.take() {
            if self.toast_action_at(x, y) == Some(id) {
                if let Some((_, cb)) = self.dismiss_toast(id) {
                    cb();
                }
                self.drain_commands();
            }
            self.needs_redraw = true;
            return;
        }
        // Menu rows: pressing and releasing on the same row activates it.
        if let Some((oi, item)) = self.menu_pressed.take() {
            if let HitTarget::Menu { overlay, item: it } = self.resolve_hit(x, y) {
                if overlay == oi && it == item {
                    self.activate_menu_item(oi, item);
                }
            }
            self.needs_redraw = true;
            return;
        }
        // Alert buttons: pressing and releasing on the same button activates it.
        if let Some((oi, button)) = self.alert_pressed.take() {
            if let HitTarget::AlertButton {
                overlay,
                button: bi,
            } = self.resolve_hit(x, y)
            {
                if overlay == oi && bi == button {
                    self.activate_alert_button(oi, button);
                }
            }
            self.needs_redraw = true;
            return;
        }
        let hit_now = match self.resolve_hit(x, y) {
            HitTarget::Node(id) => Some(id),
            _ => None,
        };
        let pressed = self.pressed.take();
        let mut pressed_was_clicked = false;
        // `.on_drag` gesture end; a dragged press never turns into a click.
        let mut dragged = false;
        if let Some(gd) = self.gesture_drag.take() {
            let dx = x - gd.start.0;
            let dy = y - gd.start.1;
            dragged = gd.moved;
            let cb = self.node_by_id(gd.id).and_then(|n| n.el.props.on_drag.clone());
            if let Some(f) = cb {
                f(DragPhase::End, dx, dy);
                self.drain_commands();
            }
        }
        if let Some(id) = pressed {
            if let Some(idx) = self.node_index_by_id(id) {
                let on_press = self.nodes[idx].el.props.on_press.clone();
                let on_press_cx = self.nodes[idx].el.props.on_press_cx.clone();
                self.run_flag_callbacks(on_press, on_press_cx, false);
            }
            if let Some(st) = self.states.get_mut(&id) {
                match &mut st.widget {
                    WidgetState::Button(p) | WidgetState::IconButton(p) => p.release(),
                    WidgetState::Toggle(t) => t.release(),
                    _ => {}
                }
            }
            if hit_now == Some(id) && !dragged {
                self.click_node(id, x, y);
                pressed_was_clicked = true;
            }
        }
        // Multi-click detection (single click → double = select word → triple = select
        // logical line / all). Works for `--click` repeats and for real pointer clicks;
        // the host's `WM_LBUTTONDBLCLK` / `--dblclick` promotes via `double_click` instead.
        let clicked = if hit_now.is_some() && pressed_was_clicked {
            hit_now
        } else {
            None
        };
        if let Some(id) = clicked {
            match self.register_click(x, y, Some(id)) {
                2 => self.perform_double_click(x, y),
                3 => self.perform_triple_click(x, y),
                _ => {}
            }
        }
        if let Some(id) = self.drag_slider.take() {
            if let Some(st) = self.states.get_mut(&id) {
                if let WidgetState::Slider(s) = &mut st.widget {
                    s.end_drag();
                }
            }
        }
        self.needs_redraw = true;
    }

    /// Synthetic click (move + down + up) for tests and host `--click` presets.
    pub fn click(&mut self, x: f32, y: f32) {
        self.pointer_move(x, y);
        self.pointer_down(x, y);
        self.pointer_up(x, y);
    }

    /// Double-click at `(x, y)` (host `WM_LBUTTONDBLCLK` / tests):
    ///
    /// - Text widgets (`text_field`, `secure_field`, `search_field`, `text_editor`): focuses
    ///   the widget and selects the word at the clicked character (via
    ///   [`glass_ui::word_range_at`]: CJK one char per word, Latin / digit runs with inner
    ///   apostrophes / hyphens). Typing or Backspace then replaces the whole word.
    /// - Any node with `.on_double_click(f)`: runs `f` (on text widgets too, after selection).
    /// - Other widget kinds without a callback are ignored (the preceding single click
    ///   already focused / activated them).
    pub fn double_click(&mut self, x: f32, y: f32) {
        self.sync_internal();
        self.cursor = (x, y);
        let id = match self.resolve_hit(x, y) {
            HitTarget::Node(id) => Some(id),
            _ => None,
        };
        // Promote the preceding single click (or start a fresh double-click) so the next
        // click at the same spot within `MULTI_CLICK_INTERVAL` becomes a triple click.
        let count = self.last_click.filter(|c| {
            c.id == id
                && (x - c.pos.0).abs() <= MULTI_CLICK_SLOP
                && (y - c.pos.1).abs() <= MULTI_CLICK_SLOP
                && c.time.elapsed().as_secs_f32() <= MULTI_CLICK_INTERVAL
        });
        let count = match count {
            Some(c) if c.count < 3 => c.count + 1,
            _ => 2,
        };
        self.last_click = Some(ClickRecord {
            time: Instant::now(),
            pos: (x, y),
            id,
            count,
        });
        self.perform_double_click(x, y);
    }

    /// Registers a completed click at `(x, y)` on `id` and returns the run length
    /// (1 = single, 2 = double, 3 = triple; a 4th click starts over at 1).
    fn register_click(&mut self, x: f32, y: f32, id: Option<u32>) -> u8 {
        let now = Instant::now();
        let mut count = 1u8;
        if let Some(c) = self.last_click {
            if c.id == id
                && (x - c.pos.0).abs() <= MULTI_CLICK_SLOP
                && (y - c.pos.1).abs() <= MULTI_CLICK_SLOP
                && now.duration_since(c.time).as_secs_f32() <= MULTI_CLICK_INTERVAL
            {
                count = if c.count >= 3 { 1 } else { c.count + 1 };
            }
        }
        self.last_click = Some(ClickRecord {
            time: now,
            pos: (x, y),
            id,
            count,
        });
        count
    }

    /// Word selection + `.on_double_click` (shared by `double_click` and the 2nd click of a
    /// `--click` run).
    fn perform_double_click(&mut self, x: f32, y: f32) {
        let HitTarget::Node(id) = self.resolve_hit(x, y) else {
            return;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let kind = self.nodes[idx].el.kind.clone();
        let on_dbl = self.nodes[idx].el.props.on_double_click.clone();
        if is_text_kind(&kind) {
            self.set_focus(Some(id));
            if let Some(char_idx) = self.text_char_at(id, x, y) {
                if let Some(st) = self.states.get_mut(&id) {
                    if let WidgetState::Text(t) = &mut st.widget {
                        t.select_word_at(char_idx);
                    }
                }
            }
            self.needs_redraw = true;
        }
        if let Some(f) = on_dbl {
            f();
            self.drain_commands();
            self.needs_redraw = true;
        }
    }

    /// Triple click: a multi-line `text_editor` selects the logical line under the pointer
    /// (text up to but excluding the newline); a single-line field selects all of its text.
    fn perform_triple_click(&mut self, x: f32, y: f32) {
        let HitTarget::Node(id) = self.resolve_hit(x, y) else {
            return;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let kind = self.nodes[idx].el.kind.clone();
        if !is_text_kind(&kind) {
            return;
        }
        let Some(char_idx) = self.text_char_at(id, x, y) else {
            return;
        };
        self.set_focus(Some(id));
        if let Some(st) = self.states.get_mut(&id) {
            if let WidgetState::Text(t) = &mut st.widget {
                if matches!(kind, ElementKind::TextArea { .. }) {
                    let (a, b) = crate::editor::logical_line_range(&t.value, char_idx);
                    t.selection_anchor = if b > a { Some(a) } else { None };
                    t.cursor = b;
                } else {
                    let n = t.char_len();
                    t.selection_anchor = if n > 0 { Some(0) } else { None };
                    t.cursor = n;
                }
                t.blink_time = 0.0;
            }
        }
        self.needs_redraw = true;
    }

    /// Panel rect of the topmost open `.menu(..)` overlay (anchored menu), if any.
    pub fn menu_panel_rect(&self) -> Option<Rect> {
        let (oi, _) = self
            .overlays
            .iter()
            .enumerate()
            .rev()
            .find(|(_, o)| matches!(o.kind, OverlayKind::Menu { .. }))?;
        self.overlay_rects.get(oi).copied()
    }

    /// Row rects (one per item, including separators) of the topmost open `.menu(..)`
    /// overlay. Empty when no menu is open.
    pub fn menu_row_rects(&self) -> Vec<Rect> {
        let Some(oi) = self
            .overlays
            .iter()
            .rposition(|o| matches!(o.kind, OverlayKind::Menu { .. }))
        else {
            return Vec::new();
        };
        let Some(rect) = self.overlay_rects.get(oi).copied() else {
            return Vec::new();
        };
        match &self.overlays[oi].kind {
            OverlayKind::Menu { items, .. } => layout::menu_row_rects(rect, items),
            _ => Vec::new(),
        }
    }

    fn click_node(&mut self, id: u32, x: f32, _y: f32) {
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let kind = self.nodes[idx].el.kind.clone();
        let on_click = self.nodes[idx].el.props.on_click.clone();
        let on_click_cx = self.nodes[idx].el.props.on_click_cx.clone();
        let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
        match kind {
            ElementKind::Toggle { binding } => {
                binding.set(!binding.get());
            }
            ElementKind::Slider { .. } => {}
            ElementKind::Segmented { binding, labels } => {
                if let Some(i) = segmented_cell_at(visual, labels.len(), x) {
                    binding.set(i);
                }
            }
            _ => {}
        }
        self.run_callbacks(on_click, on_click_cx);
    }

    fn apply_slider(&mut self, id: u32, x: f32) {
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let ElementKind::Slider {
            binding, min, max, ..
        } = self.nodes[idx].el.kind.clone()
        else {
            return;
        };
        let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
        let t = if visual.w > 0.0 {
            ((x - visual.x) / visual.w).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let value = min + t * (max - min);
        binding.set(value);
        if let Some(st) = self.states.get_mut(&id) {
            if let WidgetState::Slider(s) = &mut st.widget {
                s.drag_to(t);
            }
        }
    }

    /// Mouse wheel at `(x, y)`: `delta` in wheel notches (positive = scroll up / left).
    /// Vertical scrolling of the topmost scroll container under the pointer; horizontal
    /// components need [`Runtime::wheel_xy`] (the host maps Shift+wheel to `dx`).
    pub fn wheel(&mut self, x: f32, y: f32, delta: f32) {
        self.wheel_xy(x, y, 0.0, delta);
    }

    /// Two-axis wheel / trackpad scroll at `(x, y)`: `dx` scrolls a
    /// `scroll_view(..).horizontal(true)` container horizontally, `dy` scrolls vertically
    /// (56dp per unit). Non-scrollable axes are ignored; content blocked by a modal overlay
    /// never scrolls.
    pub fn wheel_xy(&mut self, x: f32, y: f32, dx: f32, dy: f32) {
        self.sync_internal();
        let Some(id) = self.scroll_at(x, y) else {
            return;
        };
        let horiz = self
            .node_by_id(id)
            .map(|n| n.el.props.horizontal)
            .unwrap_or(false);
        let mut changed = false;
        if let Some(st) = self.states.get_mut(&id) {
            if dy.abs() > 0.0001 {
                let target = (st.scroll.target - dy * 56.0).clamp(0.0, st.scroll_max.max(0.0));
                if (target - st.scroll.target).abs() > 0.01 {
                    st.scroll.target = target;
                    changed = true;
                }
            }
            if horiz && dx.abs() > 0.0001 {
                let target =
                    (st.scroll_x.target - dx * 56.0).clamp(0.0, st.scroll_x_max.max(0.0));
                if (target - st.scroll_x.target).abs() > 0.01 {
                    st.scroll_x.target = target;
                    changed = true;
                }
            }
        }
        if changed {
            self.needs_redraw = true;
        }
    }

    /// Ancestor chain (leaf → root) of `id` inside its arena segment (overlay roots stop at
    /// themselves, so hovering overlay content never marks the anchor hovered).
    fn hover_chain_of(&self, id: u32) -> Vec<u32> {
        let mut chain = Vec::new();
        let mut cur = self.node_index_by_id(id);
        while let Some(idx) = cur {
            let node = &self.nodes[idx];
            chain.push(node.id);
            cur = node.parent;
        }
        chain
    }

    /// Hover with bubbling: the topmost hit node receives `hovered = true` and its own
    /// `on_hover(true)`, and so does every ancestor along its chain (`on_hover` fires only
    /// when a node enters / leaves the chain, so moving between children of a row keeps the
    /// row hovered). Leaving the subtree fires `on_hover(false)` leaf → root.
    fn update_hover(&mut self, new: Option<u32>) {
        if self.hovered == new {
            return;
        }
        self.hovered = new;
        let new_chain = new.map(|id| self.hover_chain_of(id)).unwrap_or_default();
        let old_chain = std::mem::take(&mut self.hover_chain);
        // Leave: nodes of the old chain that are not part of the new chain (leaf → root).
        for &id in &old_chain {
            if !new_chain.contains(&id) {
                if let Some(st) = self.states.get_mut(&id) {
                    st.hovered = false;
                }
                let plain = self.node_by_id(id).and_then(|n| n.el.props.on_hover.clone());
                let with_cx = self
                    .node_by_id(id)
                    .and_then(|n| n.el.props.on_hover_cx.clone());
                self.run_flag_callbacks(plain, with_cx, false);
            }
        }
        // Enter: nodes of the new chain that were not hovered before (root → leaf).
        for &id in new_chain.iter().rev() {
            if !old_chain.contains(&id) {
                if let Some(st) = self.states.get_mut(&id) {
                    st.hovered = true;
                }
                let plain = self.node_by_id(id).and_then(|n| n.el.props.on_hover.clone());
                let with_cx = self
                    .node_by_id(id)
                    .and_then(|n| n.el.props.on_hover_cx.clone());
                self.run_flag_callbacks(plain, with_cx, true);
            }
        }
        self.hover_chain = new_chain;
        self.needs_redraw = true;
    }

    /// Dismisses one overlay by invoking its `on_dismiss` (popover / sheet / menu).
    fn dismiss_overlay(&mut self, oi: usize) {
        let Some(ov) = self.overlays.get(oi) else {
            return;
        };
        let cb = match &ov.kind {
            OverlayKind::Popover { on_dismiss, .. }
            | OverlayKind::Sheet { on_dismiss }
            | OverlayKind::Menu { on_dismiss, .. }
            | OverlayKind::Alert { on_dismiss, .. }
            | OverlayKind::ActionSheet { on_dismiss, .. } => on_dismiss.clone(),
            OverlayKind::Overlay { .. } => None,
        };
        self.menu_cursor = None;
        self.menu_hover = None;
        self.menu_pressed = None;
        self.alert_pressed = None;
        if let Some(f) = cb {
            f();
        }
        self.needs_redraw = true;
    }

    /// Topmost overlay that can be dismissed with Esc (popover / sheet / menu); `.overlay`
    /// decorations are skipped.
    fn topmost_dismissible_overlay(&self) -> Option<usize> {
        self.overlays
            .iter()
            .rposition(|o| !matches!(o.kind, OverlayKind::Overlay { .. }))
    }

    /// Runs the selected menu row's `on_select` (or `on_select_cx`) and dismisses the menu
    /// (`on_dismiss`). Disabled / separator rows are ignored.
    fn activate_menu_item(&mut self, oi: usize, item: usize) {
        let (action, action_cx, dismiss) = match self.overlays.get(oi).map(|o| &o.kind) {
            Some(OverlayKind::Menu { items, on_dismiss }) => match items.get(item) {
                Some(it) if !it.separator && !it.disabled => {
                    (it.on_select.clone(), it.on_select_cx.clone(), on_dismiss.clone())
                }
                _ => return,
            },
            _ => return,
        };
        self.menu_cursor = None;
        self.menu_hover = None;
        self.menu_pressed = None;
        self.needs_redraw = true;
        self.run_callbacks(action, action_cx);
        if let Some(f) = dismiss {
            f();
        }
        self.drain_commands();
    }

    // -------------------------------------------------------------- focus / keyboard

    fn set_focus(&mut self, id: Option<u32>) {
        if self.focus == id {
            return;
        }
        self.focus = id;
        let text_id = id.filter(|i| {
            self.node_by_id(*i)
                .map(|n| is_text_kind(&n.el.kind))
                .unwrap_or(false)
        });
        self.input.set_focus(text_id);
        if let Some(i) = text_id {
            if let Some(st) = self.states.get_mut(&i) {
                if let WidgetState::Text(t) = &mut st.widget {
                    t.blink_time = 0.0;
                }
            }
        }
        self.needs_redraw = true;
    }

    fn focusable_ids(&self) -> Vec<u32> {
        // Tab / Shift+Tab never escape the topmost blocking overlay:
        // - alert / menu are runtime-drawn (no focusable nodes): the traversal list is empty
        //   and `key_down` cycles the alert's buttons / keeps the menu cursor inside;
        // - sheet / popover: only nodes of the overlay content subtree are reachable.
        let modal_range: Option<(usize, usize)> = match self.overlay_stack.last().map(|e| e.scope) {
            Some(OverlayScope::Alert(_)) | Some(OverlayScope::Menu(_)) => return Vec::new(),
            Some(OverlayScope::Nodes(root_id)) => match self.index_of_id(root_id) {
                Some(r) => Some(self.subtree_range(r)),
                None => return Vec::new(),
            },
            None => None,
        };
        let mut out = Vec::new();
        for (i, n) in self.nodes.iter().enumerate() {
            if !node_focusable(n) {
                continue;
            }
            if let Some((lo, hi)) = modal_range {
                if i < lo || i >= hi {
                    continue;
                }
            }
            if let Some(st) = self.states.get(&n.id) {
                // Target visibility: entering nodes are reachable immediately.
                if st.eff_enabled && st.eff_target_opacity > 0.05 {
                    out.push(n.id);
                }
            }
        }
        out
    }

    /// Node ids reachable by Tab right now (empty while an alert / menu traps focus).
    /// Exposed for tests / host inspection.
    pub fn tab_order(&self) -> Vec<u32> {
        self.focusable_ids()
    }

    /// Moves focus to the next (or previous) focusable node (Tab / Shift+Tab).
    pub fn focus_next(&mut self, reverse: bool) {
        self.sync_internal();
        let ids = self.focusable_ids();
        if ids.is_empty() {
            self.set_focus(None);
            return;
        }
        let idx = self.focus.and_then(|f| ids.iter().position(|&i| i == f));
        let next = match (idx, reverse) {
            (None, false) => ids[0],
            (None, true) => *ids.last().unwrap(),
            (Some(i), false) => ids[(i + 1) % ids.len()],
            (Some(i), true) => ids[(i + ids.len() - 1) % ids.len()],
        };
        if let Some(st) = self.states.get(&next) {
            if st.eff_target_opacity <= 0.05 {
                return;
            }
        }
        self.set_focus(Some(next));
    }

    /// Keyboard key-down (virtual-key code). Routing order:
    ///
    /// 1. An open topmost menu owns ↑ / ↓ / Enter / Esc.
    /// 2. The focused text field / editor owns its editing keys (characters, Backspace,
    ///    Delete, arrows, Home/End, Ctrl+A/C/X/V, multi-line Enter, Enter → `.on_submit`).
    /// 3. Everything else bubbles to [`App::on_key`] (Esc, Ctrl+Enter and other chords,
    ///    every key without text focus, single-line Enter without `.on_submit`, Tab, ...).
    ///    Returning `true` marks the key consumed and skips step 4.
    /// 4. Runtime defaults: Esc dismisses the topmost overlay or blurs; Tab / Shift+Tab moves
    ///    focus; Space / Enter activates the focused button / toggle.
    pub fn key_down(&mut self, vk: u16, ctrl: bool, shift: bool) {
        self.sync_internal();
        let key = KeyEvent::new(vk, ctrl, shift);
        // An open alert dialog is modal: it owns Esc (Cancel), Enter / Space (focused
        // button, initially the default one) and Tab / Shift+Tab (cycle buttons, trapped).
        if let Some(oi) = self.topmost_alert_overlay() {
            if key.is_escape() {
                self.escape_alert(oi);
                return;
            }
            if key.is_tab() {
                self.cycle_alert_focus(shift);
                return;
            }
            if key.is_enter() || (key.is_space() && self.alert_focus.is_some()) {
                let idx = self
                    .alert_focus
                    .unwrap_or_else(|| self.alert_default_index());
                self.activate_alert_button(oi, idx);
                return;
            }
        }
        if self.route_menu_key(key) {
            return;
        }
        if self.route_text_key(key) {
            return;
        }
        if self.app_on_key(key) {
            return;
        }
        if key.is_escape() {
            if let Some(oi) = self.topmost_dismissible_overlay() {
                self.dismiss_overlay(oi);
                return;
            }
        }
        if key.is_tab() {
            self.focus_next(shift);
            return;
        }
        let Some(id) = self.focus else {
            return;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        if is_text_kind(&self.nodes[idx].el.kind) {
            // Single-line Enter without `.on_submit` (or an app that did not consume it) and
            // Esc after a declined App::on_key fall through to plain blur / nothing.
            if key.is_escape() {
                self.set_focus(None);
            }
            return;
        }
        if key.is_escape() {
            self.set_focus(None);
            return;
        }
        if key.is_space() || key.is_enter() {
            let kind = self.nodes[idx].el.kind.clone();
            let on_click = self.nodes[idx].el.props.on_click.clone();
            let on_click_cx = self.nodes[idx].el.props.on_click_cx.clone();
            let on_submit = self.nodes[idx].el.props.on_submit.clone();
            let on_submit_cx = self.nodes[idx].el.props.on_submit_cx.clone();
            if let ElementKind::Toggle { binding } = kind {
                binding.set(!binding.get());
            }
            self.run_callbacks(on_click, on_click_cx);
            self.run_callbacks(on_submit, on_submit_cx);
        }
    }

    /// Menu keyboard navigation: the topmost overlay, when it is a menu, owns ↑ / ↓ / Enter /
    /// Esc (the cursor row is highlighted like hover and Enter activates it).
    fn route_menu_key(&mut self, key: KeyEvent) -> bool {
        const VK_UP: u16 = 0x26;
        const VK_DOWN: u16 = 0x28;
        let Some(oi) = self.topmost_dismissible_overlay() else {
            return false;
        };
        let selectable: Vec<bool> = match &self.overlays[oi].kind {
            OverlayKind::Menu { items, .. } => items
                .iter()
                .map(|i| !i.separator && !i.disabled)
                .collect(),
            _ => return false,
        };
        let count = selectable.len();
        if count == 0 {
            return false;
        }
        if key.vk == VK_UP || key.vk == VK_DOWN {
            let up = key.vk == VK_UP;
            let cur = match self.menu_cursor {
                Some((o, i)) if o == oi && i < count => Some(i),
                _ => None,
            };
            // First press from "no cursor" lands on the first (↓) / last (↑) selectable row.
            let mut idx = cur.unwrap_or(if up { count } else { count - 1 });
            let mut next = None;
            for _ in 0..count {
                idx = if up {
                    (idx + count - 1) % count
                } else {
                    (idx + 1) % count
                };
                if selectable[idx] {
                    next = Some(idx);
                    break;
                }
            }
            if let Some(n) = next {
                self.menu_cursor = Some((oi, n));
            }
            self.needs_redraw = true;
            return true;
        }
        if key.is_enter() {
            if let Some((o, i)) = self.menu_cursor {
                if o == oi && i < count && selectable[i] {
                    self.activate_menu_item(oi, i);
                    return true;
                }
            }
            return false;
        }
        if key.is_escape() {
            self.dismiss_overlay(oi);
            return true;
        }
        // Tab never escapes an open menu: it is swallowed (the menu keeps the keyboard).
        if key.is_tab() {
            return true;
        }
        false
    }

    /// Keys owned by the focused text field / editor. Returns `true` when the key was
    /// consumed by the widget; `false` lets it bubble to `App::on_key` (Esc, Tab, chords
    /// other than Ctrl+A/C/X/V, single-line Enter without `.on_submit`, unmapped keys).
    fn route_text_key(&mut self, key: KeyEvent) -> bool {
        let Some(id) = self.focus else {
            return false;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return false;
        };
        let kind = self.nodes[idx].el.kind.clone();
        let multiline = match kind {
            ElementKind::TextInput { .. } => false,
            ElementKind::TextArea { .. } => true,
            _ => return false,
        };
        let on_submit = self.nodes[idx].el.props.on_submit.clone();
        let on_submit_cx = self.nodes[idx].el.props.on_submit_cx.clone();
        let has_submit = on_submit.is_some() || on_submit_cx.is_some();
        let hwnd = HWND(self.hwnd.unwrap_or(0) as *mut core::ffi::c_void);

        // Ctrl+letter chords: only A / C / X / V belong to the field; everything else
        // (Ctrl+Enter, Ctrl+B, ...) bubbles to the app. Exception: a multi-line editor with
        // `.on_submit` treats Ctrl+Enter as submit and consumes it.
        if key.ctrl {
            if multiline && key.is_enter() {
                if has_submit {
                    self.commit_text(id);
                    self.run_callbacks(on_submit.clone(), on_submit_cx.clone());
                    self.needs_redraw = true;
                    return true;
                }
            }
            let Some(ch) = key.letter() else {
                return false;
            };
            if !matches!(ch, 'a' | 'c' | 'x' | 'v') {
                return false;
            }
            let input = &mut self.input;
            let mut changed = false;
            if let Some(WidgetState::Text(t)) = self.states.get_mut(&id).map(|s| &mut s.widget) {
                changed = input.handle_ctrl_key(t, hwnd, ch);
            }
            if changed {
                self.commit_text(id);
            }
            if !multiline {
                self.clamp_input_hscroll(id);
            }
            self.needs_redraw = true;
            return true;
        }

        if key.is_escape() || key.is_tab() {
            return false;
        }

        if key.is_enter() {
            if !multiline {
                if has_submit {
                    // `.on_submit`: commit the edit buffer, run the callback, consume Enter.
                    self.commit_text(id);
                    self.run_callbacks(on_submit, on_submit_cx);
                    self.needs_redraw = true;
                    return true;
                }
                // Single-line Enter without `.on_submit` bubbles to `App::on_key`.
                return false;
            }
            // Multi-line editor: plain Enter inserts a newline (Ctrl+Enter is the submit
            // shortcut, handled in the ctrl branch above).
            let input = &mut self.input;
            let changed = match self.states.get_mut(&id).map(|s| &mut s.widget) {
                Some(WidgetState::Text(t)) => input.handle_char(t, '\n', true),
                _ => false,
            };
            if changed {
                self.commit_text(id);
            }
            self.needs_redraw = true;
            return true;
        }

        let input = &mut self.input;
        let mut handled = false;
        let mut changed = false;
        if let Some(WidgetState::Text(t)) = self.states.get_mut(&id).map(|s| &mut s.widget) {
            let before = t.value.clone();
            handled = input.handle_vk(t, hwnd, key.vk, key.ctrl, key.shift, multiline);
            changed = handled && t.value != before;
        }
        if changed {
            self.commit_text(id);
        }
        if handled && !multiline {
            self.clamp_input_hscroll(id);
        }
        if handled {
            self.needs_redraw = true;
        }
        handled
    }

    /// Bubbles a key to `App::on_key`; returns `true` when the app consumed it.
    fn app_on_key(&mut self, key: KeyEvent) -> bool {
        let mut hooks = std::mem::take(&mut self.hooks);
        let shared = self.shared.clone();
        let consumed = {
            let app = &mut self.app;
            let mut cx = Cx {
                hooks: &mut hooks,
                index: 0,
                viewport: self.viewport,
                shared: &shared,
            };
            app.on_key(&mut cx, key)
        };
        // `on_key` must not consume body hook slots: `hooks` is restored untouched unless the
        // app called `Cx::use_state` (which is documented as body-only).
        self.hooks = hooks;
        self.drain_commands();
        if consumed {
            self.needs_redraw = true;
        }
        consumed
    }

    /// Character input (`WM_CHAR`) routed to the focused text field / editor.
    pub fn char(&mut self, ch: char) {
        self.sync_internal();
        let Some(id) = self.focus else {
            return;
        };
        let multiline = match self.node_by_id(id).map(|n| &n.el.kind) {
            Some(ElementKind::TextInput { .. }) => false,
            Some(ElementKind::TextArea { .. }) => true,
            _ => return,
        };
        let input = &mut self.input;
        let changed = match self.states.get_mut(&id).map(|s| &mut s.widget) {
            Some(WidgetState::Text(t)) => input.handle_char(t, ch, multiline),
            _ => false,
        };
        if changed {
            self.commit_text(id);
        }
        if !multiline {
            self.clamp_input_hscroll(id);
        }
        self.needs_redraw = true;
    }

    fn commit_text(&mut self, id: u32) {
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let binding = match self.nodes[idx].el.kind.clone() {
            ElementKind::TextInput { binding, .. } | ElementKind::TextArea { binding, .. } => {
                binding
            }
            _ => return,
        };
        let value = match self.states.get(&id).map(|s| &s.widget) {
            Some(WidgetState::Text(t)) => t.value.clone(),
            _ => return,
        };
        if value != binding.get() {
            binding.set(value);
        }
    }

    // -------------------------------------------------------------- IME

    pub fn ime_start(&mut self, hwnd: HWND) {
        self.sync_internal();
        let Some(id) = self.text_focus_id() else {
            return;
        };
        let input = &mut self.input;
        if let Some(WidgetState::Text(t)) = self.states.get_mut(&id).map(|s| &mut s.widget) {
            input.handle_ime_start(t, hwnd);
        }
        self.needs_redraw = true;
    }

    pub fn ime_composition(&mut self, hwnd: HWND, flags: u32) {
        self.sync_internal();
        let Some(id) = self.text_focus_id() else {
            return;
        };
        let input = &mut self.input;
        let changed = match self.states.get_mut(&id).map(|s| &mut s.widget) {
            Some(WidgetState::Text(t)) => input.handle_ime_composition(hwnd, t, flags),
            _ => false,
        };
        if changed {
            self.commit_text(id);
        }
        self.needs_redraw = true;
    }

    pub fn ime_end(&mut self) {
        self.sync_internal();
        let Some(id) = self.text_focus_id() else {
            return;
        };
        let input = &mut self.input;
        let _ = match self.states.get_mut(&id).map(|s| &mut s.widget) {
            Some(WidgetState::Text(t)) => input.handle_ime_end(t),
            _ => false,
        };
        self.needs_redraw = true;
    }

    /// Repositions the native IME candidate window at the focused text caret.
    /// Degrades gracefully (returns false) when no HWND is attached yet.
    pub fn sync_ime_candidate(&mut self, hwnd: HWND) -> bool {
        let Some(id) = self.text_focus_id() else {
            return false;
        };
        let input = &mut self.input;
        match self.states.get(&id).map(|s| &s.widget) {
            Some(WidgetState::Text(t)) => input.sync_candidate(hwnd, t),
            _ => false,
        }
    }

    fn text_focus_id(&self) -> Option<u32> {
        self.focus.filter(|id| {
            self.node_by_id(*id)
                .map(|n| is_text_kind(&n.el.kind))
                .unwrap_or(false)
        })
    }

    // -------------------------------------------------------------- rendering

    /// Full frame: page backdrop -> blit -> glass phase (panels, cards, controls) -> present.
    pub fn render(&mut self, engine: &mut GlassEngine, present: bool) {
        render::render_frame(self, engine, present);
    }

    /// Renders the frame but never calls `present` (screenshot mode).
    pub fn render_without_present(&mut self, engine: &mut GlassEngine) {
        render::render_frame(self, engine, false);
    }
}

/// Computes `visual` rects, effective opacity / enabled flags and animated clips for the
/// subtree rooted at `root` inside one arena (`nodes` + `states`). Shared by the live arena
/// (main tree and overlay subtrees) and by exiting ghosts (their own snapshot arena).
fn compute_arena_visuals(nodes: &[Node], states: &mut HashMap<u32, NodeState>, root: Option<usize>) {
    let Some(root) = root else {
        return;
    };
    if root >= nodes.len() {
        return;
    }
    let mut stack: Vec<(usize, f32, f32, f32, bool, f32)> = vec![(root, 0.0, 0.0, 1.0, true, 1.0)];
    while let Some((idx, pdx, pdy, pop, pen, ptop)) = stack.pop() {
        let node = &nodes[idx];
        let enabled = node.el.props.enabled;
        let id = node.id;
        let children = node.children.clone();
        let Some(st) = states.get_mut(&id) else {
            continue;
        };
        let dx = pdx + st.anim.off_x.value;
        let dy = pdy + st.anim.off_y.value;
        let sc = st.anim.scale.value.max(0.001);
        let r = st.rect;
        let cx = r.x + r.w * 0.5;
        let cy = r.y + r.h * 0.5;
        let vw = r.w * sc;
        let vh = r.h * sc;
        let visual = Rect::new(cx - vw * 0.5 + dx, cy - vh * 0.5 + dy, vw, vh);
        let op = (pop * st.anim.opacity.value.clamp(0.0, 1.0)).clamp(0.0, 1.0);
        // Target visibility ignores in-flight transition / animation values.
        let top = (ptop * st.anim.opacity.target.clamp(0.0, 1.0)).clamp(0.0, 1.0);
        let en = pen && enabled;
        st.visual = visual;
        st.eff_opacity = op;
        st.eff_target_opacity = top;
        st.eff_enabled = en;
        st.vclip = st.clip.map(|c| Rect::new(c.x + dx, c.y + dy, c.w, c.h));
        for &c in children.iter().rev() {
            stack.push((c, dx, dy, op, en, top));
        }
    }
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

/// What the pointer resolves to: a node, a menu row, a blocking overlay surface, or nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HitTarget {
    /// An interactive node (main tree or overlay content).
    Node(u32),
    /// A menu row inside overlay `overlay`.
    Menu { overlay: usize, item: usize },
    /// An alert dialog button inside overlay `overlay` (`button` = display-list index).
    AlertButton { overlay: usize, button: usize },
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
                | ElementKind::TextInput { .. }
                | ElementKind::TextArea { .. }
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
    )
}

/// Single-line text field or multi-line editor (both edit `WidgetState::Text`).
pub(crate) fn is_text_kind(kind: &ElementKind) -> bool {
    matches!(kind, ElementKind::TextInput { .. } | ElementKind::TextArea { .. })
}

/// Coarse UIA control type for a node (`uia::control_types::*`); `None` skips the node
/// (plain containers / icons / unkeyed decorations are not exposed).
fn uia_control_type(kind: &ElementKind, keyed: bool) -> Option<i32> {
    use crate::uia::control_types as ct;
    let t = match kind {
        ElementKind::Button(_) | ElementKind::IconButton(_) | ElementKind::Segmented { .. } => {
            ct::BUTTON
        }
        ElementKind::Toggle { .. } => ct::CHECKBOX,
        ElementKind::Slider { .. } => ct::SLIDER,
        ElementKind::TextInput { .. } | ElementKind::TextArea { .. } => ct::EDIT,
        ElementKind::Text(t) if !t.content.trim().is_empty() => ct::TEXT,
        _ => {
            if keyed {
                ct::GROUP
            } else {
                return None;
            }
        }
    };
    Some(t)
}

/// Display name for a UIA child fragment: tooltip > button label / text / input value >
/// placeholder / slider label / badge text > explicit `.key(..)`.
fn uia_node_name(node: &Node, st: &NodeState) -> Option<String> {
    if let Some(t) = node.el.props.tooltip.as_ref().filter(|s| !s.is_empty()) {
        return Some(t.clone());
    }
    match &node.el.kind {
        ElementKind::Text(t) if !t.content.trim().is_empty() => Some(t.content.clone()),
        ElementKind::Button(b) if !b.label.is_empty() => Some(b.label.clone()),
        ElementKind::TextInput { placeholder, .. } | ElementKind::TextArea { placeholder, .. } => {
            if let WidgetState::Text(t) = &st.widget {
                if !t.value.is_empty() {
                    return Some(t.value.clone());
                }
            }
            if !placeholder.is_empty() {
                Some(placeholder.clone())
            } else {
                node.el.key.clone()
            }
        }
        ElementKind::Slider { label, .. } => {
            label.clone().filter(|s| !s.is_empty()).or_else(|| node.el.key.clone())
        }
        ElementKind::Badge(b) if !b.text.is_empty() => Some(b.text.clone()),
        _ => node.el.key.clone(),
    }
}
