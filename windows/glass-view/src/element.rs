//! Declarative element tree: pure data produced by `App::body`, with chainable modifiers.

use std::ops::RangeInclusive;
use std::rc::Rc;

use glass_core::{ColorF, GlassSurfaceRole, SpringParams};
use glass_ui::{FontWeight, GlassButtonStyle, Icon};

use crate::layout::Align;
use crate::runtime::ActionCx;
use crate::state::Binding;

/// Animation curve for implicit `.animation(...)` / `.transition(...)` modifiers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringSpec {
    pub params: SpringParams,
}

impl SpringSpec {
    pub const fn new(params: SpringParams) -> Self {
        Self { params }
    }
    pub const fn smooth(seconds: f32) -> Self {
        Self::new(SpringParams::smooth(seconds))
    }
    pub const fn snappy(seconds: f32) -> Self {
        Self::new(SpringParams::snappy(seconds))
    }
    pub const fn bouncy(seconds: f32) -> Self {
        Self::new(SpringParams::bouncy(seconds))
    }
    pub const fn swiftui(duration: f32, bounce: f32) -> Self {
        Self::new(SpringParams::swiftui(duration, bounce))
    }
}

impl From<SpringParams> for SpringSpec {
    fn from(params: SpringParams) -> Self {
        Self { params }
    }
}

/// Horizontal text alignment inside a text node's final rect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Start,
    Center,
    End,
}

/// Keyboard key-down event handed to [`crate::App::on_key`] (virtual-key code + modifiers).
///
/// Unconsumed keys bubble to `App::on_key` after the focused widget had its chance to edit
/// text; returning `true` marks the key consumed and suppresses the runtime's default
/// handling (focus traversal, Esc blur, Space/Enter activation, overlay dismissal, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    /// Win32 virtual-key code (for example `0x1B` Esc, `0x0D` Enter, `0x09` Tab, `'A'..'Z'`).
    pub vk: u16,
    pub ctrl: bool,
    pub shift: bool,
}

impl KeyEvent {
    pub const VK_TAB: u16 = 0x09;
    pub const VK_ENTER: u16 = 0x0D;
    pub const VK_ESCAPE: u16 = 0x1B;
    pub const VK_SPACE: u16 = 0x20;
    pub const VK_BACKSPACE: u16 = 0x08;
    pub const VK_DELETE: u16 = 0x2E;

    pub const fn new(vk: u16, ctrl: bool, shift: bool) -> Self {
        Self { vk, ctrl, shift }
    }
    pub const fn is_escape(&self) -> bool {
        self.vk == Self::VK_ESCAPE
    }
    pub const fn is_enter(&self) -> bool {
        self.vk == Self::VK_ENTER
    }
    pub const fn is_tab(&self) -> bool {
        self.vk == Self::VK_TAB
    }
    pub const fn is_space(&self) -> bool {
        self.vk == Self::VK_SPACE
    }
    /// ASCII letter for `A..Z` virtual-key codes (lower-cased); `None` for other keys.
    pub fn letter(&self) -> Option<char> {
        if (0x41..=0x5A).contains(&self.vk) {
            Some((self.vk as u8 as char).to_ascii_lowercase())
        } else {
            None
        }
    }
}

/// Phase of a `.on_drag(|phase, dx, dy| ..)` pointer drag gesture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragPhase {
    /// Pointer pressed on the element (`dx = dy = 0`).
    Start,
    /// Pointer moved while pressed; `dx` / `dy` are dp deltas from the press point
    /// (delivered even after the pointer leaves the element).
    Move,
    /// Pointer released; `dx` / `dy` are the final deltas from the press point.
    End,
}

/// Visual style / semantics of an [`AlertButton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlertButtonStyle {
    /// Default (affirmative) action: accent-tinted prominent button; Enter triggers it.
    #[default]
    Default,
    /// Cancel action: neutral glass button placed left of the other buttons; Esc triggers it.
    Cancel,
    /// Destructive action: warning-red button (`GlassButtonStyle::Destructive`).
    Destructive,
}

/// One button of an `.alert(..)` dialog.
#[derive(Clone)]
pub struct AlertButton {
    pub label: String,
    pub style: AlertButtonStyle,
    pub(crate) on_action: Option<Action>,
}

impl AlertButton {
    /// Default-styled button (`label`, runs `f` on click / Enter).
    pub fn new(label: impl Into<String>, f: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            style: AlertButtonStyle::Default,
            on_action: Some(Rc::new(f)),
        }
    }
    /// Cancel-styled button (neutral, placed leftmost, triggered by Esc).
    pub fn cancel(label: impl Into<String>, f: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            style: AlertButtonStyle::Cancel,
            on_action: Some(Rc::new(f)),
        }
    }
    /// Destructive-styled button (warning red).
    pub fn destructive(label: impl Into<String>, f: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            style: AlertButtonStyle::Destructive,
            on_action: Some(Rc::new(f)),
        }
    }
    /// Overrides the style (`Default` / `Cancel` / `Destructive`).
    pub fn style(mut self, style: AlertButtonStyle) -> Self {
        self.style = style;
        self
    }
    /// Sets / clears the click callback.
    pub fn on_action(mut self, f: impl Fn() + 'static) -> Self {
        self.on_action = Some(Rc::new(f));
        self
    }
}

impl std::fmt::Debug for AlertButton {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AlertButton")
            .field("label", &self.label)
            .field("style", &self.style)
            .field("has_action", &self.on_action.is_some())
            .finish()
    }
}

/// Content of an `.alert(presented, options, on_dismiss)` dialog: title, optional message
/// and a row of buttons (macOS `NSAlert` layout: title on top, secondary message below,
/// Cancel button left, default / destructive buttons right).
#[derive(Debug, Clone, Default)]
pub struct AlertOptions {
    pub title: String,
    pub message: Option<String>,
    pub buttons: Vec<AlertButton>,
}

impl AlertOptions {
    /// Alert with `title` and no buttons yet (an empty button list shows one default "好"
    /// button that just dismisses).
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: None,
            buttons: Vec::new(),
        }
    }
    /// Secondary explanatory text under the title (wrapped, secondary colour).
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }
    /// Appends one button.
    pub fn button(mut self, button: AlertButton) -> Self {
        self.buttons.push(button);
        self
    }
    /// Replaces the whole button list.
    pub fn buttons(mut self, buttons: Vec<AlertButton>) -> Self {
        self.buttons = buttons;
        self
    }
}

/// Preferred placement for `.popover(..)` relative to its anchor node. The runtime flips to
/// the opposite side (and clamps into the viewport) when the preferred side lacks room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopoverPlacement {
    /// Below the anchor, leading edges aligned.
    Below,
    /// Below the anchor, trailing edges aligned.
    BelowEnd,
    /// Above the anchor, leading edges aligned.
    Above,
    /// To the right of the anchor, top edges aligned.
    Trailing,
    /// To the left of the anchor, top edges aligned.
    Leading,
}

/// One entry of a `.menu(..)` overlay.
#[derive(Clone)]
pub struct MenuItem {
    pub label: String,
    pub selected: bool,
    /// Optional leading glyph drawn in the icon column.
    pub icon: Option<Icon>,
    /// Optional right-aligned grey hint (shortcut label such as `Ctrl+Enter`).
    pub shortcut: Option<String>,
    /// Disabled rows render muted, are skipped by ↑ / ↓ and do not fire on select.
    pub disabled: bool,
    /// Separator row: a thin hairline instead of a selectable entry.
    pub separator: bool,
    pub(crate) on_select: Option<Action>,
    pub(crate) on_select_cx: Option<ActionCxAction>,
}

impl MenuItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            selected: false,
            icon: None,
            shortcut: None,
            disabled: false,
            separator: false,
            on_select: None,
            on_select_cx: None,
        }
    }
    /// Hairline separator row (not selectable, skipped by keyboard navigation).
    pub fn separator() -> Self {
        Self {
            label: String::new(),
            selected: false,
            icon: None,
            shortcut: None,
            disabled: true,
            separator: true,
            on_select: None,
            on_select_cx: None,
        }
    }
    /// Shows a checkmark on this row (current choice).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// Leading icon glyph (reserves an icon column in every row of the menu).
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Right-aligned grey shortcut label (e.g. `Ctrl+Enter`, `⌘K`).
    pub fn shortcut(mut self, label: impl Into<String>) -> Self {
        self.shortcut = Some(label.into());
        self
    }
    /// Right-aligned grey hint text (alias of [`MenuItem::shortcut`]).
    pub fn hint(self, label: impl Into<String>) -> Self {
        self.shortcut(label)
    }
    /// Greyed-out, unselectable row (skipped by ↑ / ↓, clicks ignored, menu stays open).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Invoked when the row is clicked (or activated with Enter / keyboard cursor).
    pub fn on_select(mut self, f: impl Fn() + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
    /// Like [`MenuItem::on_select`], but the callback receives an [`ActionCx`] handle so it
    /// can call `toast` / `toast_with` / `set_dark` / `request_focus` directly.
    pub fn on_select_cx(mut self, f: impl Fn(&mut ActionCx) + 'static) -> Self {
        self.on_select_cx = Some(Rc::new(f));
        self
    }
}

impl std::fmt::Debug for MenuItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuItem")
            .field("label", &self.label)
            .field("selected", &self.selected)
            .field("icon", &self.icon)
            .field("shortcut", &self.shortcut)
            .field("disabled", &self.disabled)
            .field("separator", &self.separator)
            .field("has_action", &(self.on_select.is_some() || self.on_select_cx.is_some()))
            .finish()
    }
}

/// How an overlay attached to a node is presented (see `Element::overlay / popover / sheet / menu`).
#[derive(Clone)]
pub(crate) enum OverlayKind {
    /// `.overlay(align, ..)`: always-present decoration aligned inside the anchor's rect;
    /// never clipped by ancestor clips, transparent to hits outside its own content.
    Overlay { align: Align },
    /// `.popover(presented, placement, on_dismiss, ..)`: glass-less floating content layer
    /// anchored to the node; clicking outside dismisses it.
    Popover {
        placement: PopoverPlacement,
        on_dismiss: Option<Action>,
    },
    /// `.sheet(presented, on_dismiss, ..)`: modal scrim over the whole viewport + centered
    /// content; blocks every hit behind it; Esc dismisses.
    Sheet { on_dismiss: Option<Action> },
    /// `.menu(presented, items, on_dismiss)`: anchored context menu panel drawn by the runtime.
    Menu {
        items: Vec<MenuItem>,
        on_dismiss: Option<Action>,
    },
    /// `.alert(presented, options, on_dismiss)`: modal dialog (scrim + centered glass panel
    /// with title / message / buttons) drawn by the runtime; Esc = Cancel, Enter = default
    /// button, Tab cycles the buttons, focus is trapped and restored on close.
    Alert {
        options: AlertOptions,
        on_dismiss: Option<Action>,
    },
    /// `.action_sheet(presented, options, on_dismiss)`: modal action sheet drawn by the
    /// runtime: scrim + bottom-centered glass panel with title / message and vertically
    /// stacked full-width buttons (Cancel group separated at the bottom). Esc = Cancel,
    /// Enter = default button, Tab cycles the buttons, focus trapped and restored like
    /// `.alert`.
    ActionSheet {
        options: AlertOptions,
        on_dismiss: Option<Action>,
    },
}

/// Options of an `.action_sheet(..)`: same fields as [`AlertOptions`] (title, optional
/// message, button list). Alias kept for readability in action-sheet call sites.
pub type ActionSheetOptions = AlertOptions;

/// An overlay attached to a node by one of the overlay modifiers.
#[derive(Clone)]
pub(crate) struct Overlay {
    pub kind: OverlayKind,
    /// Content subtree for `Overlay` / `Popover` / `Sheet`; `None` for the runtime-drawn `Menu`.
    pub content: Option<Element>,
}

/// Overlay content enters with the same fade + rise as `.transition(...)` unless it already
/// declares its own transition (or animation, which implies a spring).
fn prepare_overlay(content: Element) -> Element {
    let spec = content
        .props
        .transition
        .or(content.props.animation)
        .unwrap_or_else(|| SpringSpec::snappy(0.18));
    if content.props.transition.is_none() {
        content.transition(spec)
    } else {
        content
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StackDir {
    V,
    H,
    Z,
}

#[derive(Debug, Clone)]
pub(crate) struct TextSpec {
    pub content: String,
    pub size: f32,
    pub weight: FontWeight,
    pub color: Option<ColorF>,
    pub align: TextAlign,
    pub wrap: bool,
    pub lines: Option<u32>,
    pub truncate: bool,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct IconSpec {
    pub icon: Icon,
    pub size: f32,
    pub color: Option<ColorF>,
    pub stroke: f32,
}

#[derive(Clone)]
pub(crate) struct ButtonSpec {
    pub label: String,
    pub icon: Option<Icon>,
    pub trailing_icon: Option<Icon>,
    pub style: GlassButtonStyle,
    pub leading: bool,
}

#[derive(Clone)]
pub(crate) struct IconButtonSpec {
    pub icon: Icon,
    pub prominent: bool,
    pub radius: Option<f32>,
    pub icon_size: Option<f32>,
    pub accent: Option<ColorF>,
    pub surface: bool,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PanelSpec {
    pub role: GlassSurfaceRole,
    pub radius: Option<f32>,
    pub shadow: bool,
    pub tint: Option<ColorF>,
}

/// Solid rectangle (`rectangle()`): flat fill, optional rounded corners, optional inner stroke.
/// Drawn with raw Direct2D only — no blur, no shadow, no glass pass.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ShapeSpec {
    /// Fill colour (set with `.fg(color)`); `None` = transparent.
    pub fill: Option<ColorF>,
    /// Corner radius in dp (clamped to `min(w, h) / 2` at draw time).
    pub radius: f32,
    /// Optional inner stroke: `(color, width_dp)` (set with `.border(color, width)`).
    pub stroke: Option<(ColorF, f32)>,
}

/// Hairline divider (`divider()`): 1dp tall by default, theme separator colour.
#[derive(Debug, Clone, Copy)]
pub(crate) struct DividerSpec {
    pub thickness: f32,
    pub color: Option<ColorF>,
}

/// Accent capsule badge label. Used both as a standalone `badge("3")` element and as the
/// `.badge("3")` / `.badge_dot()` overlay painted on a node's top-right corner.
#[derive(Debug, Clone)]
pub(crate) struct BadgeSpec {
    pub text: String,
    /// `true` = small accent dot instead of a text capsule (`.badge_dot()`).
    pub dot: bool,
    /// Capsule / dot fill; `None` = the theme accent colour (`ctx.accent`). Set with
    /// `.fg(color)` / `.tint(color)` on `badge(..)` or `.badge_tint(color)` on an overlay.
    pub color: Option<ColorF>,
}

/// Solid rounded background painted under a node's own rectangle by `.background(color, radius)`.
#[derive(Debug, Clone)]
pub(crate) struct BackgroundSpec {
    pub color: ColorF,
    pub radius: f32,
    pub stroke: Option<(ColorF, f32)>,
}

pub(crate) type Action = Rc<dyn Fn()>;
pub(crate) type FlagAction = Rc<dyn Fn(bool)>;
/// Callback that receives an [`ActionCx`] command handle (`on_click_cx`, `on_submit_cx`, ...).
pub(crate) type ActionCxAction = Rc<dyn Fn(&mut ActionCx)>;
pub(crate) type FlagActionCx = Rc<dyn Fn(&mut ActionCx, bool)>;
/// Pointer drag callback: `(phase, dx, dy)` with dp deltas from the press point.
pub(crate) type DragAction = Rc<dyn Fn(DragPhase, f32, f32)>;

/// Element payload. Containers carry their children in `Element::children`.
#[derive(Clone)]
pub(crate) enum ElementKind {
    Stack(StackDir),
    Spacer,
    Text(TextSpec),
    Icon(IconSpec),
    Button(ButtonSpec),
    IconButton(IconButtonSpec),
    Toggle {
        binding: Binding<bool>,
    },
    Slider {
        binding: Binding<f32>,
        min: f32,
        max: f32,
        label: Option<String>,
    },
    Segmented {
        binding: Binding<usize>,
        labels: Vec<String>,
    },
    /// Menu-style dropdown picker (`picker(binding, options)`): trigger capsule + runtime
    /// owned popup option list (open state lives on the runtime node state).
    Picker {
        binding: Binding<usize>,
        options: Vec<String>,
    },
    /// Checkbox row (`checkbox(binding, label)`): 16dp box + label; clicking the row toggles.
    Checkbox {
        binding: Binding<bool>,
        label: String,
    },
    /// Radio option group (`radio_group(binding, options)`): vertical by default,
    /// `.horizontal(true)` lays the options out in one row.
    RadioGroup {
        binding: Binding<usize>,
        options: Vec<String>,
    },
    /// Numeric stepper (`stepper(binding, range, step)`): `− | +` capsule + value text;
    /// optional `.label("…")` prefixes the value text.
    Stepper {
        binding: Binding<f32>,
        min: f32,
        max: f32,
        step: f32,
        label: Option<String>,
    },
    /// Linear progress bar (`progress(value)`): 0..1, optional `.label("…")` title row.
    Progress {
        value: f32,
        label: Option<String>,
    },
    /// Circular ring progress (`progress_ring(value, size)`): 0..1, intrinsic `size × size`.
    ProgressRing {
        value: f32,
        size: f32,
    },
    /// Semicircular gauge (`gauge(value)`): 0..1, centre percentage readout, optional
    /// `.label("…")` caption.
    Gauge {
        value: f32,
        label: Option<String>,
    },
    /// Vertical bar chart (`bar_chart(&[f32])`): signed columns around a shared zero baseline.
    BarChart {
        values: Vec<f32>,
        color: Option<ColorF>,
    },
    /// Filled line / area chart (`area_chart(&[f32])`).
    AreaChart {
        values: Vec<f32>,
        color: Option<ColorF>,
    },
    /// Donut chart (`donut_chart(&[f32])`): segments proportional to the values.
    DonutChart {
        values: Vec<f32>,
        color: Option<ColorF>,
    },
    /// Minimal sparkline curve (`sparkline(&[f32])`).
    Sparkline {
        values: Vec<f32>,
        color: Option<ColorF>,
    },
    /// Disclosure row header (`disclosure(..)`): chevron + title; click / Space toggles the
    /// `bool` binding that decides whether the content subtree is present.
    DisclosureHeader {
        title: String,
        binding: Binding<bool>,
    },
    TextInput {
        binding: Binding<String>,
        placeholder: String,
        secure: bool,
        search: bool,
    },
    /// Multi-line text editor (`text_editor(binding)`): Enter inserts newlines, text wraps
    /// and grows, and overflow scrolls inside the node when its height is constrained.
    TextArea {
        binding: Binding<String>,
        placeholder: String,
    },
    Panel(PanelSpec),
    Card {
        radius: f32,
    },
    /// Solid raw-Direct2D rectangle (`rectangle()`).
    Shape(ShapeSpec),
    /// Hairline divider (`divider()`).
    Divider(DividerSpec),
    /// Accent capsule badge (`badge("3")`).
    Badge(BadgeSpec),
    Scroll,
    /// Standard window shell (`window_shell(sidebar, detail)`): docked full-height glass
    /// sidebar + window chrome on the left, the single child (detail) filling the rest.
    WindowShell(crate::shell::SidebarSpec),
    /// Transparent grouping node (flattened into the parent by layout / reconcile).
    Group,
}

/// Layout + behavior modifiers shared by every element.
#[derive(Clone)]
pub(crate) struct Props {
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_height: Option<f32>,
    pub flex: f32,
    pub padding: f32,
    pub spacing: Option<f32>,
    pub align: Option<Align>,
    pub main_align: Option<Align>,
    pub fill: bool,
    pub opacity: Option<f32>,
    pub offset: Option<(f32, f32)>,
    pub scale: Option<f32>,
    pub animation: Option<SpringSpec>,
    pub transition: Option<SpringSpec>,
    pub enabled: bool,
    pub hit_test: bool,
    pub focusable: Option<bool>,
    pub clip: bool,
    pub on_click: Option<Action>,
    /// `.on_click_cx(|cx| ..)`: like `on_click` but receives an [`ActionCx`] handle whose
    /// `toast / toast_with / set_dark / request_focus` commands are applied right after the
    /// callback returns (no `State` queue needed).
    pub on_click_cx: Option<ActionCxAction>,
    pub on_hover: Option<FlagAction>,
    pub on_hover_cx: Option<FlagActionCx>,
    pub on_press: Option<FlagAction>,
    pub on_press_cx: Option<FlagActionCx>,
    /// `.on_drag(|phase, dx, dy| ..)`: pointer drag gesture (press → move → release, keeps
    /// firing after the pointer leaves the element; suppresses the click once dragged).
    pub on_drag: Option<DragAction>,
    /// `.on_double_click(|| ..)`: double-click on this element (also fires alongside word
    /// selection on text widgets).
    pub on_double_click: Option<Action>,
    /// `.horizontal(true)` on `scroll_view`: enables horizontal scrolling when the content's
    /// intrinsic width exceeds the viewport (bottom overlay scrollbar + wheel dx / Shift+wheel).
    pub horizontal: bool,
    /// `.background(color, radius)` / `.background_stroke(color, width)`: flat rounded fill
    /// painted under the node's own rectangle (does not affect layout or hit-testing).
    pub background: Option<BackgroundSpec>,
    /// `.badge(text)` / `.badge_dot()`: overlay painted on the node's top-right corner
    /// after its content (does not affect layout or hit-testing).
    pub badge: Option<BadgeSpec>,
    /// `.on_submit(f)`: Enter pressed in a `text_field` / `search_field` / `secure_field` /
    /// `text_editor` (consumes the Enter; without it single-line Enter bubbles to `App::on_key`).
    pub on_submit: Option<Action>,
    /// `.on_submit_cx(|cx| ..)`: submit callback with an [`ActionCx`] command handle.
    pub on_submit_cx: Option<ActionCxAction>,
    /// `.focused(bool)`: declarative focus request; a rising edge (`false` → `true`) focuses
    /// this node when it is focusable, a falling edge releases focus if this node holds it.
    pub focused: Option<bool>,
    /// `.dark(bool)`: flips the light/dark appearance of this subtree (text, fills and
    /// controls' light/dark branches); does not re-resolve glass material tints.
    pub dark: Option<bool>,
    /// `.tooltip(text)`: floating label shown after hovering this node for ~500 ms.
    pub tooltip: Option<String>,
}

impl Default for Props {
    fn default() -> Self {
        Self {
            width: None,
            height: None,
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            flex: 0.0,
            padding: 0.0,
            spacing: None,
            align: None,
            main_align: None,
            fill: false,
            opacity: None,
            offset: None,
            scale: None,
            animation: None,
            transition: None,
            enabled: true,
            hit_test: true,
            focusable: None,
            clip: false,
            on_click: None,
            on_click_cx: None,
            on_hover: None,
            on_hover_cx: None,
            on_press: None,
            on_press_cx: None,
            on_drag: None,
            on_double_click: None,
            horizontal: false,
            background: None,
            badge: None,
            on_submit: None,
            on_submit_cx: None,
            focused: None,
            dark: None,
            tooltip: None,
        }
    }
}

/// A declarative UI description node. Cheap to build; consumed by the runtime.
#[derive(Clone)]
pub struct Element {
    pub(crate) kind: ElementKind,
    pub(crate) props: Props,
    pub(crate) children: Vec<Element>,
    pub(crate) key: Option<String>,
    /// Overlays attached to this node (`.overlay / .popover / .sheet / .menu`). They are
    /// laid out and painted in a top-level overlay layer after the normal tree.
    pub(crate) overlays: Vec<Overlay>,
}

impl Element {
    pub(crate) fn new(kind: ElementKind) -> Self {
        Self {
            kind,
            props: Props::default(),
            children: Vec::new(),
            key: None,
            overlays: Vec::new(),
        }
    }

    fn stack(dir: StackDir, children: Vec<Element>) -> Self {
        let mut e = Self::new(ElementKind::Stack(dir));
        e.children = children;
        e
    }

    // ------------------------------------------------------------ modifiers

    /// Explicit key used by `ForEach` / list reconciliation (preserves per-row widget state).
    pub fn key(mut self, key: impl ToString) -> Self {
        self.key = Some(key.to_string());
        self
    }

    pub fn width(mut self, w: f32) -> Self {
        self.props.width = Some(w);
        self
    }

    pub fn height(mut self, h: f32) -> Self {
        self.props.height = Some(h);
        self
    }

    pub fn frame(mut self, w: f32, h: f32) -> Self {
        self.props.width = Some(w);
        self.props.height = Some(h);
        self
    }

    pub fn min_width(mut self, v: f32) -> Self {
        self.props.min_width = Some(v);
        self
    }

    pub fn max_width(mut self, v: f32) -> Self {
        self.props.max_width = Some(v);
        self
    }

    pub fn min_height(mut self, v: f32) -> Self {
        self.props.min_height = Some(v);
        self
    }

    pub fn max_height(mut self, v: f32) -> Self {
        self.props.max_height = Some(v);
        self
    }

    /// Flex-grow weight along the parent stack's main axis.
    pub fn flex(mut self, weight: f32) -> Self {
        self.props.flex = weight.max(0.0);
        self
    }

    /// Inner padding for containers (VStack / HStack / ZStack / Panel / Card / Scroll).
    pub fn padding(mut self, p: f32) -> Self {
        self.props.padding = p.max(0.0);
        self
    }

    /// Gap between children of a stack.
    pub fn spacing(mut self, s: f32) -> Self {
        self.props.spacing = Some(s.max(0.0));
        self
    }

    /// Cross-axis alignment for stacks, alignment for ZStack children.
    pub fn align(mut self, a: Align) -> Self {
        self.props.align = Some(a);
        self
    }

    /// Main-axis distribution for stacks (Start / Center / End).
    pub fn main_align(mut self, a: Align) -> Self {
        self.props.main_align = Some(a);
        self
    }

    /// Stretch this child across the full content box of a ZStack / Panel / Card.
    pub fn fill(mut self) -> Self {
        self.props.fill = true;
        self
    }

    /// Opacity target (animated when `.animation(...)` is set).
    pub fn opacity(mut self, o: f32) -> Self {
        self.props.opacity = Some(o);
        self
    }

    /// Offset target in dp (animated when `.animation(...)` is set).
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.props.offset = Some((x, y));
        self
    }

    /// Scale target around the element center (animated when `.animation(...)` is set).
    pub fn scale(mut self, s: f32) -> Self {
        self.props.scale = Some(s);
        self
    }

    pub fn animation(mut self, spec: impl Into<SpringSpec>) -> Self {
        self.props.animation = Some(spec.into());
        self
    }

    /// Entering transition for nodes created after the first build (fade + rise).
    pub fn transition(mut self, spec: impl Into<SpringSpec>) -> Self {
        self.props.transition = Some(spec.into());
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.props.enabled = enabled;
        self
    }

    pub fn hit_test(mut self, hit: bool) -> Self {
        self.props.hit_test = hit;
        self
    }

    /// Forces / suppresses keyboard focus participation (widgets default to focusable).
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.props.focusable = Some(focusable);
        self
    }

    /// Clips this node's children to its own rect (Panel / Card / Scroll clip by default).
    pub fn clip(mut self, clip: bool) -> Self {
        self.props.clip = clip;
        self
    }

    pub fn on_click(mut self, f: impl Fn() + 'static) -> Self {
        self.props.on_click = Some(Rc::new(f));
        self
    }

    /// Click callback that receives an [`ActionCx`] command handle: `cx.toast(..)`,
    /// `cx.toast_with(..)`, `cx.set_dark(..)` and `cx.request_focus(..)` take effect right
    /// after the callback returns (same semantics as `Cx::*`, no `State` queue required).
    pub fn on_click_cx(mut self, f: impl Fn(&mut ActionCx) + 'static) -> Self {
        self.props.on_click_cx = Some(Rc::new(f));
        self
    }

    pub fn on_hover(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.props.on_hover = Some(Rc::new(f));
        self
    }

    /// Hover callback with an [`ActionCx`] command handle (`f(cx, hovered)`).
    pub fn on_hover_cx(mut self, f: impl Fn(&mut ActionCx, bool) + 'static) -> Self {
        self.props.on_hover_cx = Some(Rc::new(f));
        self
    }

    pub fn on_press(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.props.on_press = Some(Rc::new(f));
        self
    }

    /// Press callback with an [`ActionCx`] command handle (`f(cx, down)`).
    pub fn on_press_cx(mut self, f: impl Fn(&mut ActionCx, bool) + 'static) -> Self {
        self.props.on_press_cx = Some(Rc::new(f));
        self
    }

    /// Generic pointer drag gesture on this element: `f(phase, dx, dy)` fires `Start` on
    /// press, `Move` on every pointer move while held (also outside the element's rect —
    /// the drag is captured) and `End` on release. `dx` / `dy` are dp deltas from the press
    /// point. Once the pointer moved more than 3dp the press-release no longer fires
    /// `.on_click` (no accidental clicks while dragging).
    pub fn on_drag(mut self, f: impl Fn(DragPhase, f32, f32) + 'static) -> Self {
        self.props.on_drag = Some(Rc::new(f));
        self
    }

    /// Double-click on this element: `f()` runs on `Runtime::double_click` / the host's
    /// `WM_LBUTTONDBLCLK`. On text widgets the word under the pointer is still selected.
    pub fn on_double_click(mut self, f: impl Fn() + 'static) -> Self {
        self.props.on_double_click = Some(Rc::new(f));
        self
    }

    /// Enables horizontal scrolling on a `scroll_view` (`scroll_view(child).horizontal(true)`):
    /// the child is laid out at its intrinsic width; when it is wider than the viewport a
    /// bottom overlay scrollbar appears and `wheel_xy(dx)` / Shift+wheel / thumb drag scroll
    /// horizontally. Without it a scroll view stays vertical-only.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.props.horizontal = horizontal;
        self
    }

    /// Modal alert dialog (`presented == false` attaches nothing): full-viewport dim scrim
    /// and a centered glass panel with `title`, optional secondary `message` and a row of
    /// [`AlertButton`]s (Cancel left, Destructive warning-red, Default accent).
    ///
    /// - Esc triggers the Cancel button (or `on_dismiss` when there is none) and dismisses.
    /// - Enter triggers the focused button — initially the default button.
    /// - Tab / Shift+Tab cycle the buttons without escaping to the background.
    /// - Focus enters the dialog on open and returns to the previously focused node on close.
    /// - The scrim blocks every hit behind the alert (background is not clickable); clicking
    ///   the scrim itself does nothing.
    pub fn alert(
        mut self,
        presented: bool,
        options: AlertOptions,
        on_dismiss: impl Fn() + 'static,
    ) -> Self {
        if !presented {
            return self;
        }
        self.overlays.push(Overlay {
            kind: OverlayKind::Alert {
                options,
                on_dismiss: Some(Rc::new(on_dismiss)),
            },
            content: None,
        });
        self
    }

    /// Bottom action sheet (`presented == false` attaches nothing): full-viewport dim scrim
    /// and a glass panel centered horizontally near the bottom of the window. `options` is
    /// an [`AlertOptions`] / [`ActionSheetOptions`]: title, optional message and buttons.
    ///
    /// - Buttons are full-width rows stacked vertically; non-Cancel buttons in declared
    ///   order first, then the Cancel group separated by a larger gap at the bottom.
    /// - Esc triggers the Cancel button (or `on_dismiss` when there is none); Enter triggers
    ///   the focused button (initially the first non-Cancel button); Tab / Shift+Tab cycle.
    /// - The scrim blocks every hit behind the sheet; focus is trapped and restored to the
    ///   previously focused node on close (same stack semantics as `.alert`).
    pub fn action_sheet(
        mut self,
        presented: bool,
        options: ActionSheetOptions,
        on_dismiss: impl Fn() + 'static,
    ) -> Self {
        if !presented {
            return self;
        }
        self.overlays.push(Overlay {
            kind: OverlayKind::ActionSheet {
                options,
                on_dismiss: Some(Rc::new(on_dismiss)),
            },
            content: None,
        });
        self
    }

    /// Enter pressed inside a focused text field / editor: `f()` runs after the edit buffer is
    /// committed to the binding, and the Enter is consumed (it no longer bubbles to
    /// `App::on_key` or activates a focused button).
    pub fn on_submit(mut self, f: impl Fn() + 'static) -> Self {
        self.props.on_submit = Some(Rc::new(f));
        self
    }

    /// Like [`Element::on_submit`], but the callback receives an [`ActionCx`] handle.
    pub fn on_submit_cx(mut self, f: impl Fn(&mut ActionCx) + 'static) -> Self {
        self.props.on_submit_cx = Some(Rc::new(f));
        self
    }

    /// Declarative focus request. A rising edge (`false` → `true`, or first build with
    /// `true`) focuses this node if it is focusable and enabled; a falling edge releases
    /// focus when this node currently holds it. Use `.key(..)` + `Cx::request_focus(key)` for
    /// imperative focusing from callbacks.
    pub fn focused(mut self, focused: bool) -> Self {
        self.props.focused = Some(focused);
        self
    }

    /// Node-level light/dark override for this subtree: flips `is_dark` used for text
    /// colours, raw fills, control surfaces and theme-driven defaults. Glass material tints
    /// stay those resolved from the global theme (use `Cx::set_dark` for a full switch).
    pub fn dark(mut self, dark: bool) -> Self {
        self.props.dark = Some(dark);
        self
    }

    /// Floating tooltip label shown ~500 ms after the pointer starts hovering this node
    /// (runtime-timed; drawn in the top-level overlay layer below the node, non-interactive).
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.props.tooltip = Some(text.into());
        self
    }

    /// Attaches a non-clipped overlay aligned inside this node's rect (`Start` = top-left,
    /// `Center` = centered, `End` = bottom-right, `Stretch` = centered). Overlay content is
    /// laid out at its intrinsic size and painted in the top-level overlay layer after the
    /// whole tree (so it can overflow the anchor, its parents and their clips). Hit-testing
    /// passes through the overlay to the normal tree wherever the overlay has no node.
    pub fn overlay(mut self, align: Align, build: impl FnOnce() -> Element) -> Self {
        let content = prepare_overlay(build());
        self.overlays.push(Overlay {
            kind: OverlayKind::Overlay { align },
            content: Some(content),
        });
        self
    }

    /// Anchored popover (`presented == false` attaches nothing). The content is laid out at
    /// its intrinsic size next to the anchor according to `placement` (flipping when it
    /// would leave the viewport), painted in the top-level overlay layer with a fade + rise
    /// enter transition, and never clipped by ancestor clips. Clicking outside the popover
    /// dismisses it (`on_dismiss`); Esc also dismisses it via `on_dismiss`.
    pub fn popover(
        mut self,
        presented: bool,
        placement: PopoverPlacement,
        on_dismiss: impl Fn() + 'static,
        build: impl FnOnce() -> Element,
    ) -> Self {
        if !presented {
            return self;
        }
        let content = prepare_overlay(build());
        self.overlays.push(Overlay {
            kind: OverlayKind::Popover {
                placement,
                on_dismiss: Some(Rc::new(on_dismiss)),
            },
            content: Some(content),
        });
        self
    }

    /// Modal sheet (`presented == false` attaches nothing): a full-viewport dim scrim plus the
    /// content centered in the viewport (content at its intrinsic size, capped to the viewport
    /// minus 24dp per side). Every hit behind the sheet (including on the scrim) is blocked;
    /// clicking the scrim does nothing; Esc dismisses via `on_dismiss`. Painted in the
    /// top-level overlay layer with a fade + rise enter transition.
    pub fn sheet(
        mut self,
        presented: bool,
        on_dismiss: impl Fn() + 'static,
        build: impl FnOnce() -> Element,
    ) -> Self {
        if !presented {
            return self;
        }
        let content = prepare_overlay(build());
        self.overlays.push(Overlay {
            kind: OverlayKind::Sheet {
                on_dismiss: Some(Rc::new(on_dismiss)),
            },
            content: Some(content),
        });
        self
    }

    /// Anchored menu (`presented == false` attaches nothing). Items are drawn by the runtime
    /// in a glass `ContextMenu` panel below the anchor's leading edge (flipped above when
    /// there is no room), with the `selected` row showing a checkmark. Clicking a row runs
    /// its `on_select` and dismisses; clicking outside or pressing Esc dismisses via
    /// `on_dismiss`; ↑ / ↓ move the keyboard cursor and Enter activates it.
    pub fn menu(
        mut self,
        presented: bool,
        items: &[MenuItem],
        on_dismiss: impl Fn() + 'static,
    ) -> Self {
        if !presented {
            return self;
        }
        self.overlays.push(Overlay {
            kind: OverlayKind::Menu {
                items: items.to_vec(),
                on_dismiss: Some(Rc::new(on_dismiss)),
            },
            content: None,
        });
        self
    }

    /// Fill colour for the `.badge(..)` / `.badge_dot()` overlay (default: theme accent).
    pub fn badge_tint(mut self, color: ColorF) -> Self {
        if let Some(b) = &mut self.props.badge {
            b.color = Some(color);
        }
        self
    }

    // ------------------------------------------------------ widget modifiers

    /// Foreground colour: text / icon colour; **fill colour for `rectangle()`**; line colour
    /// for `divider()`; capsule colour for the `badge(label)` element (white label text is
    /// unchanged; `.tint(color)` is an alias for badges). For the chart family
    /// (`bar_chart / area_chart / donut_chart / sparkline`) `.fg(color)` overrides the
    /// default accent data colour.
    pub fn fg(mut self, color: ColorF) -> Self {
        match &mut self.kind {
            ElementKind::Text(t) => t.color = Some(color),
            ElementKind::Icon(i) => i.color = Some(color),
            ElementKind::Shape(s) => s.fill = Some(color),
            ElementKind::Divider(d) => d.color = Some(color),
            ElementKind::Badge(b) => b.color = Some(color),
            ElementKind::BarChart { color: c, .. }
            | ElementKind::AreaChart { color: c, .. }
            | ElementKind::DonutChart { color: c, .. }
            | ElementKind::Sparkline { color: c, .. } => *c = Some(color),
            _ => {}
        }
        self
    }

    /// Inner stroke for `rectangle()`: `(color, width_dp)` drawn just inside the fill edge.
    /// (Named `border` because `.stroke(f32)` is the icon glyph stroke width.)
    pub fn border(mut self, color: ColorF, width: f32) -> Self {
        if let ElementKind::Shape(s) = &mut self.kind {
            s.stroke = Some((color, width.max(0.0)));
        }
        self
    }

    /// Line thickness (dp) for `divider()` (default 1.0).
    pub fn thickness(mut self, thickness: f32) -> Self {
        if let ElementKind::Divider(d) = &mut self.kind {
            d.thickness = thickness.max(0.0);
        }
        self
    }

    /// Paints a solid rounded background under this node's own rectangle (before its
    /// content, inside the same clip). Does not change layout, hit-testing or the node's
    /// glass rendering; pure raw Direct2D (no blur / shadow).
    pub fn background(mut self, color: ColorF, radius: f32) -> Self {
        let radius = radius.max(0.0);
        match &mut self.props.background {
            Some(bg) => {
                bg.color = color;
                bg.radius = radius;
            }
            None => {
                self.props.background = Some(BackgroundSpec {
                    color,
                    radius,
                    stroke: None,
                })
            }
        }
        self
    }

    /// Inner stroke for `.background(..)`: `(color, width_dp)`.
    pub fn background_stroke(mut self, color: ColorF, width: f32) -> Self {
        let width = width.max(0.0);
        match &mut self.props.background {
            Some(bg) => bg.stroke = Some((color, width)),
            None => {
                self.props.background = Some(BackgroundSpec {
                    color: ColorF::rgba(0.0, 0.0, 0.0, 0.0),
                    radius: 0.0,
                    stroke: Some((color, width)),
                })
            }
        }
        self
    }

    /// Capsule badge overlay pinned to this node's top-right corner (accent fill, white 10dp
    /// text, min 18×18, pill radius; values longer than 2 digits are shown as `99+`).
    /// Overlay only: never affects layout, and is painted after the node's content inside
    /// the same (ancestor) clip.
    pub fn badge(mut self, label: impl Into<String>) -> Self {
        self.props.badge = Some(BadgeSpec {
            text: normalize_badge_label(&label.into()),
            dot: false,
            color: None,
        });
        self
    }

    /// Small accent dot overlay (8dp) pinned to this node's top-right corner.
    pub fn badge_dot(mut self) -> Self {
        self.props.badge = Some(BadgeSpec {
            text: String::new(),
            dot: true,
            color: None,
        });
        self
    }

    /// Text font size (dp).
    pub fn font_size(mut self, size: f32) -> Self {
        if let ElementKind::Text(t) = &mut self.kind {
            t.size = size;
        }
        self
    }

    pub fn font_weight(mut self, weight: FontWeight) -> Self {
        if let ElementKind::Text(t) = &mut self.kind {
            t.weight = weight;
        }
        self
    }

    pub fn text_align(mut self, align: TextAlign) -> Self {
        if let ElementKind::Text(t) = &mut self.kind {
            t.align = align;
        }
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        if let ElementKind::Text(t) = &mut self.kind {
            t.wrap = wrap;
        }
        self
    }

    pub fn max_lines(mut self, lines: u32) -> Self {
        if let ElementKind::Text(t) = &mut self.kind {
            t.lines = Some(lines.max(1));
        }
        self
    }

    pub fn truncate(mut self, truncate: bool) -> Self {
        if let ElementKind::Text(t) = &mut self.kind {
            t.truncate = truncate;
        }
        self
    }

    /// Icon glyph size (dp).
    pub fn icon_size(mut self, size: f32) -> Self {
        match &mut self.kind {
            ElementKind::Icon(i) => i.size = size,
            ElementKind::IconButton(b) => b.icon_size = Some(size),
            _ => {}
        }
        self
    }

    pub fn stroke(mut self, stroke: f32) -> Self {
        if let ElementKind::Icon(i) = &mut self.kind {
            i.stroke = stroke;
        }
        self
    }

    /// Button style (`Glass` default, `Prominent`, `Bordered`, `Destructive`).
    pub fn style(mut self, style: GlassButtonStyle) -> Self {
        if let ElementKind::Button(b) = &mut self.kind {
            b.style = style;
        }
        self
    }

    /// Leading icon for a button.
    pub fn icon(mut self, icon: Icon) -> Self {
        if let ElementKind::Button(b) = &mut self.kind {
            b.icon = Some(icon);
        }
        self
    }

    pub fn trailing_icon(mut self, icon: Icon) -> Self {
        if let ElementKind::Button(b) = &mut self.kind {
            b.trailing_icon = Some(icon);
        }
        self
    }

    pub fn leading(mut self, leading: bool) -> Self {
        if let ElementKind::Button(b) = &mut self.kind {
            b.leading = leading;
        }
        self
    }

    pub fn prominent(mut self, prominent: bool) -> Self {
        if let ElementKind::IconButton(b) = &mut self.kind {
            b.prominent = prominent;
        }
        self
    }

    /// Panel / Card / IconButton corner radius, or `rectangle()` corner radius (clamped to
    /// `min(w, h) / 2` when drawn).
    pub fn radius(mut self, radius: f32) -> Self {
        match &mut self.kind {
            ElementKind::Panel(p) => p.radius = Some(radius),
            ElementKind::Card { radius: r } => *r = radius,
            ElementKind::IconButton(b) => b.radius = Some(radius),
            ElementKind::Shape(s) => s.radius = radius.max(0.0),
            _ => {}
        }
        self
    }

    /// `glass_panel(..)` material role (blur / tint / default radius): `Popover` default,
    /// `Modal`, `ContextMenu`, `Sidebar`, ... No effect on solid `card(..)` surfaces.
    pub fn role(mut self, role: GlassSurfaceRole) -> Self {
        if let ElementKind::Panel(p) = &mut self.kind {
            p.role = role;
        }
        self
    }

    /// Floating shadow for `glass_panel(..)` (`true` by default). No effect on `card(..)`.
    pub fn shadow(mut self, show: bool) -> Self {
        if let ElementKind::Panel(p) = &mut self.kind {
            p.shadow = show;
        }
        self
    }

    pub fn tint(mut self, tint: ColorF) -> Self {
        match &mut self.kind {
            ElementKind::Panel(p) => p.tint = Some(tint),
            ElementKind::IconButton(b) => b.accent = Some(tint),
            ElementKind::Badge(b) => b.color = Some(tint),
            _ => {}
        }
        self
    }

    /// Placeholder for text / search fields and `text_editor`.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        match &mut self.kind {
            ElementKind::TextInput { placeholder, .. } => *placeholder = text.into(),
            ElementKind::TextArea { placeholder, .. } => *placeholder = text.into(),
            _ => {}
        }
        self
    }

    /// Optional label: `slider` / `stepper` (title drawn left of the value / track),
    /// `progress` (title + percentage row above the bar) and `gauge` (small caption under
    /// the centre value).
    pub fn label(mut self, text: impl Into<String>) -> Self {
        match &mut self.kind {
            ElementKind::Slider { label, .. }
            | ElementKind::Stepper { label, .. }
            | ElementKind::Progress { label, .. }
            | ElementKind::Gauge { label, .. } => *label = Some(text.into()),
            _ => {}
        }
        self
    }
}

// ------------------------------------------------------------ constructors

/// Vertical stack. Default spacing 8, cross alignment Stretch.
pub fn vstack(children: Vec<Element>) -> Element {
    Element::stack(StackDir::V, children).spacing(8.0)
}

/// Horizontal stack. Default spacing 8, cross alignment Center.
pub fn hstack(children: Vec<Element>) -> Element {
    Element::stack(StackDir::H, children).spacing(8.0)
}

/// Overlay stack. Children share the same box, aligned by `.align(...)` (default Center).
pub fn zstack(children: Vec<Element>) -> Element {
    Element::stack(StackDir::Z, children).spacing(0.0)
}

/// Flexible empty space (grows along the parent stack's main axis).
pub fn spacer() -> Element {
    Element::new(ElementKind::Spacer).flex(1.0)
}

/// Caps badges longer than 2 digits as `99+` (numeric labels only; other text is kept).
pub(crate) fn normalize_badge_label(raw: &str) -> String {
    let trimmed = raw.trim();
    match trimmed.parse::<u64>() {
        Ok(n) if n > 99 => "99+".to_string(),
        _ => trimmed.to_string(),
    }
}

/// Solid-colour rectangle: pure raw Direct2D (no glass blur, no shadow, transparent unless
/// filled). Inherent size is **0×0**: give it an explicit `.width / .height / .frame`, a
/// `.flex(weight)` share of a stack's main axis, `.fill()` (ZStack / Panel / Card), or put
/// it in a Stretch stack so the cross axis stretches it.
///
/// - `.fg(color)` sets the fill colour (alias for a shape's fill; `.fill()` stays the
///   stretch-to-parent modifier).
/// - `.radius(r)` rounds the corners (clamped to `min(w, h) / 2`).
/// - `.border(color, width)` draws an inner stroke.
/// - Supports `.opacity / .offset / .scale / .animation / .transition`, `.clip`, and
///   `.on_click / .on_hover / .on_press` (a filled rectangle is hittable like any node).
pub fn rectangle() -> Element {
    Element::new(ElementKind::Shape(ShapeSpec {
        fill: None,
        radius: 0.0,
        stroke: None,
    }))
}

/// Hairline divider: natural size `0 × thickness` (default 1dp tall) so a VStack's default
/// Stretch makes it span the full content width. `.thickness(dp)` changes the line height
/// and `.fg(color)` overrides the default theme separator colour.
pub fn divider() -> Element {
    Element::new(ElementKind::Divider(DividerSpec {
        thickness: 1.0,
        color: None,
    }))
}

/// Accent capsule badge element: white 10dp SemiBold label, accent fill (override with
/// `.fg(color)` / `.tint(color)`), height 18dp, min width 18dp, pill radius, intrinsic
/// width `max(18, text_w + 10)`; numeric labels above 99 render as `99+`. A fixed 8×8 dot
/// is available via `rectangle().frame(8.0, 8.0).radius(4.0)`.
pub fn badge(label: impl Into<String>) -> Element {
    Element::new(ElementKind::Badge(BadgeSpec {
        text: normalize_badge_label(&label.into()),
        dot: false,
        color: None,
    }))
}

/// Multi-line text editor bound two-way to a `String` (`TextEditor`).
///
/// - Enter inserts a newline; Up/Down move between lines; Esc / Tab / Ctrl+Enter bubble to
///   `App::on_key`; IME, paste, selection and Ctrl+A/C/X/V work like `text_field`.
/// - `.placeholder("…")` shows placeholder text while empty; `.on_submit(f)` turns Enter
///   into a submit (single-line semantics requested by the app: Enter runs `f` instead of
///   inserting a newline and is consumed).
/// - Intrinsic height follows the wrapped text (`measured lines * line height + padding`,
///   min 36dp) and the width stretches in stacks; constrain with `.min_height / .max_height
///   / .height` or `.flex(1)` — when the text is taller than the node the editor scrolls
///   internally to keep the caret visible.
/// - Focusable by default (`.focusable(false)` opts out).
pub fn text_editor(binding: impl Into<Binding<String>>) -> Element {
    Element::new(ElementKind::TextArea {
        binding: binding.into(),
        placeholder: String::new(),
    })
}

/// Single-line body text by default (`wrap` off, can be enabled with `.wrap(true)`).
///
/// Default size is `TypeScale::BODY_DP` (16 dp, SwiftUI 27 big-type ramp); override with
/// `.font_size(..)` using the `TypeScale` constants.
pub fn text(content: impl Into<String>) -> Element {
    Element::new(ElementKind::Text(TextSpec {
        content: content.into(),
        size: glass_core::TypeScale::BODY_DP,
        weight: FontWeight::Regular,
        color: None,
        align: TextAlign::Start,
        wrap: false,
        lines: None,
        truncate: true,
    }))
}

/// Vector icon glyph (SwiftUI 27 big-icon default: `IconScale::DEFAULT_DP`, 22 dp).
pub fn icon(icon: Icon) -> Element {
    Element::new(ElementKind::Icon(IconSpec {
        icon,
        size: glass_core::IconScale::DEFAULT_DP,
        color: None,
        stroke: glass_core::IconScale::DEFAULT_STROKE_DP,
    }))
}

/// Glass button with a title and optional leading / trailing icon.
pub fn button(label: impl Into<String>) -> Element {
    Element::new(ElementKind::Button(ButtonSpec {
        label: label.into(),
        icon: None,
        trailing_icon: None,
        style: GlassButtonStyle::Glass,
        leading: false,
    }))
}

/// Circular glass icon button.
pub fn icon_button(icon: Icon) -> Element {
    Element::new(ElementKind::IconButton(IconButtonSpec {
        icon,
        prominent: false,
        radius: None,
        icon_size: None,
        accent: None,
        surface: true,
    }))
}

/// Toggle switch bound two-way to a `bool`.
pub fn toggle(binding: impl Into<Binding<bool>>) -> Element {
    Element::new(ElementKind::Toggle {
        binding: binding.into(),
    })
}

/// Slider in the 0..1 range bound two-way to an `f32`.
pub fn slider(binding: impl Into<Binding<f32>>) -> Element {
    Element::new(ElementKind::Slider {
        binding: binding.into(),
        min: 0.0,
        max: 1.0,
        label: None,
    })
}

/// Slider in an explicit numeric range (e.g. 0..100).
pub fn slider_range(binding: impl Into<Binding<f32>>, min: f32, max: f32) -> Element {
    Element::new(ElementKind::Slider {
        binding: binding.into(),
        min,
        max,
        label: None,
    })
}

/// Segmented picker bound to the selected index.
pub fn segmented(labels: &[&str], binding: impl Into<Binding<usize>>) -> Element {
    Element::new(ElementKind::Segmented {
        binding: binding.into(),
        labels: labels.iter().map(|s| s.to_string()).collect(),
    })
}

/// Menu-style dropdown picker (SwiftUI `Picker` with `.menu` style) bound two-way to the
/// selected option index.
///
/// - Trigger: `GlassPicker::draw_trigger` capsule showing the current option + chevron;
///   intrinsic size `(max(120, widest option + 52), 32)`; Stretch stacks span it across the
///   content width, `.width(..)` overrides.
/// - Clicking the trigger opens a runtime-drawn glass option menu
///   (`GlassPicker::draw_menu_aligned`): the selected row sits on the trigger's vertical
///   centre with a ✓; hovering / ↑ ↓ highlights rows; clicking a row (or Enter) writes
///   `binding` and closes; clicking outside / the trigger / Esc closes.
/// - `.enabled(false)` skips hit-testing and washes the trigger out.
pub fn picker(binding: impl Into<Binding<usize>>, options: &[&str]) -> Element {
    Element::new(ElementKind::Picker {
        binding: binding.into(),
        options: options.iter().map(|s| s.to_string()).collect(),
    })
}

/// Checkbox row (SwiftUI `Toggle(..).toggleStyle(.checkbox)`): 16dp box + label drawn by
/// `GlassCheckbox::draw`, height 24dp, intrinsic width `25 + label width` (Stretch stacks
/// span the full row so the whole row is clickable). Clicking anywhere on the row toggles
/// `binding`; the check mark springs in / out; focusable with Space / Enter toggling.
pub fn checkbox(binding: impl Into<Binding<bool>>, label: &str) -> Element {
    Element::new(ElementKind::Checkbox {
        binding: binding.into(),
        label: label.to_string(),
    })
}

/// Radio option group (SwiftUI `Picker` with `.radioGroup` style) bound two-way to the
/// selected option index. Reuses `GlassRadioGroup::draw`.
///
/// - Vertical by default: each row 24dp tall, 6dp gap, intrinsic width
///   `26 + widest option`, height `n * 24 + (n - 1) * 6`.
/// - `.horizontal(true)` lays the options out in one 24dp row (each slot `max(44, 26 +
///   label)` wide).
/// - Clicking an option selects it; the option under the pointer is hover-highlighted.
pub fn radio_group(binding: impl Into<Binding<usize>>, options: &[&str]) -> Element {
    Element::new(ElementKind::RadioGroup {
        binding: binding.into(),
        options: options.iter().map(|s| s.to_string()).collect(),
    })
}

/// Numeric stepper (SwiftUI `Stepper`) bound two-way to an `f32`: reuses `GlassStepper`
/// (`− | +` capsule right-aligned, value text on the left). Clicking `−` / `+` adds /
/// subtracts `step` and clamps into `range`; the button is passed `minus_enabled` /
/// `plus_enabled` (muted at the bounds). Optional `.label("…")` prefixes the value text
/// (`"数量  3"`). Intrinsic size `(150, 32)` (label widens it).
pub fn stepper(
    binding: impl Into<Binding<f32>>,
    range: RangeInclusive<f32>,
    step: f32,
) -> Element {
    let (a, b) = range.into_inner();
    Element::new(ElementKind::Stepper {
        binding: binding.into(),
        min: a.min(b),
        max: a.max(b),
        step,
        label: None,
    })
}

/// Determinate linear progress bar (`GlassProgressView::draw_linear`), `value` in `0..=1`
/// (clamped; NaN → 0). Intrinsic `(200, 14)`; Stretch stacks span it across the content
/// width. `.label("…")` adds a title + percentage row above the bar and raises the
/// intrinsic height to 32dp. With `.animation(spec)` the bar springs to a changed value.
pub fn progress(value: f32) -> Element {
    Element::new(ElementKind::Progress { value, label: None })
}

/// Determinate circular progress ring (`GlassProgressView::draw_ring`), `value` in `0..=1`
/// (clamped; NaN → 0). Intrinsic `size × size` (`size` clamped to `8..=512`, default 44 when
/// not finite). With `.animation(spec)` the arc springs to a changed value.
pub fn progress_ring(value: f32, size: f32) -> Element {
    let size = if size.is_finite() {
        size.clamp(8.0, 512.0)
    } else {
        44.0
    };
    Element::new(ElementKind::ProgressRing { value, size })
}

/// Semicircular gauge (`GlassGauge::draw`), `value` in `0..=1` (clamped): 270° accent arc
/// with a centre percentage readout; `.label("…")` adds a small caption under the value.
/// Intrinsic `(120, 104)`; `.width / .height` resize (the arc radius follows the rect).
pub fn gauge(value: f32) -> Element {
    Element::new(ElementKind::Gauge { value, label: None })
}

/// Vertical bar chart (`GlassBarChart::draw_signed`): signed columns share a zero baseline
/// (positive up, negative down). Intrinsic `(180, 110)`; Stretch stacks span the width.
/// Empty / all-zero data draws nothing; non-finite samples are treated as 0. `.fg(color)`
/// overrides the accent data colour.
pub fn bar_chart(values: &[f32]) -> Element {
    Element::new(ElementKind::BarChart {
        values: sanitize_series(values),
        color: None,
    })
}

/// Filled area + line chart (`GlassAreaChart::draw`). Intrinsic `(180, 110)`; Stretch
/// stacks span the width. A single sample is repeated so the line renders flat; empty data
/// draws nothing; non-finite samples are treated as 0. `.fg(color)` overrides the accent.
pub fn area_chart(values: &[f32]) -> Element {
    Element::new(ElementKind::AreaChart {
        values: sanitize_series(values),
        color: None,
    })
}

/// Donut chart (`GlassDonutChart::draw`): segments proportional to the positive values
/// (negative / non-finite samples treated as 0; all-zero draws nothing). Intrinsic
/// `(110, 110)`; `.width / .height` resize (radius follows the smaller side). `.fg(color)`
/// overrides the first palette colour (the rest stay on the accent-derived palette).
pub fn donut_chart(values: &[f32]) -> Element {
    Element::new(ElementKind::DonutChart {
        values: sanitize_series(values),
        color: None,
    })
}

/// Minimal sparkline curve (`GlassSparkline::draw`) with a highlighted terminal dot.
/// Intrinsic `(90, 28)`. A single sample is repeated so it renders as a flat line; empty
/// data draws nothing; non-finite samples are treated as 0. `.fg(color)` overrides accent.
pub fn sparkline(values: &[f32]) -> Element {
    Element::new(ElementKind::Sparkline {
        values: sanitize_series(values),
        color: None,
    })
}

/// Normalises chart input: non-finite samples become `0.0`.
fn sanitize_series(values: &[f32]) -> Vec<f32> {
    values
        .iter()
        .map(|&v| if v.is_finite() { v } else { 0.0 })
        .collect()
}

/// Collapsible disclosure section (SwiftUI `DisclosureGroup(title:isExpanded:) { content }`).
///
/// Returns a `VStack(spacing: 6)` of:
/// 1. a clickable / focusable header row (30dp tall, chevron + title, hover highlight)
///    bound to `binding` — click or Space / Enter toggles it;
/// 2. the `content` subtree, present only while `binding` reads `true`: it enters with a
///    fade + rise `.transition(..)` and, removed on collapse, fades out as a ghost.
///
/// The binding is read while building, so the app's `body` subscribes and re-runs on toggle.
pub fn disclosure(
    title: impl Into<String>,
    binding: impl Into<Binding<bool>>,
    content: impl FnOnce() -> Element,
) -> Element {
    let binding = binding.into();
    let open = binding.get();
    let header = Element::new(ElementKind::DisclosureHeader {
        title: title.into(),
        binding: binding.clone(),
    });
    let body = if_else(
        open,
        || content().transition(SpringSpec::snappy(0.24)),
        || Element::new(ElementKind::Group),
    );
    vstack(vec![header, body]).spacing(6.0)
}

/// Plain text field bound two-way to a `String`.
pub fn text_field(binding: impl Into<Binding<String>>) -> Element {
    Element::new(ElementKind::TextInput {
        binding: binding.into(),
        placeholder: String::new(),
        secure: false,
        search: false,
    })
}

/// Password field.
pub fn secure_field(binding: impl Into<Binding<String>>) -> Element {
    Element::new(ElementKind::TextInput {
        binding: binding.into(),
        placeholder: String::new(),
        secure: true,
        search: false,
    })
}

/// Capsule search field.
pub fn search_field(binding: impl Into<Binding<String>>) -> Element {
    Element::new(ElementKind::TextInput {
        binding: binding.into(),
        placeholder: String::new(),
        secure: false,
        search: true,
    })
}

/// **Floating** Liquid Glass panel (blur + tint + specular rim + shadow) wrapping one child.
/// Default role `Popover`.
///
/// Material rule: glass is a *floating flourish* only — use `glass_panel(..)` for things that
/// hover above the page (popovers, sheets, floating toolbars / HUDs, role showcases). Content
/// embedded in the page flow uses the solid [`card`] instead.
pub fn glass_panel(child: Element) -> Element {
    let mut e = Element::new(ElementKind::Panel(PanelSpec {
        role: GlassSurfaceRole::Popover,
        radius: None,
        shadow: true,
        tint: None,
    }));
    e.children.push(child);
    e
}

/// **Solid** content card (`GlassCard`) wrapping one child: `#FFFFFF` / `#1B1C20` fill +
/// hairline border, no blur / refraction / specular pass. Default padding 16, radius 14.
///
/// This is the default surface for anything embedded in a page flow (stat cards, form
/// sections, list groups, grouped settings). Liquid Glass is reserved for floating chrome.
pub fn card(child: Element) -> Element {
    let mut e = Element::new(ElementKind::Card { radius: 14.0 });
    e.props.padding = 16.0;
    e.children.push(child);
    e
}

/// SwiftUI 27 top bar: a `TypeScale::TOP_BAR_HEIGHT_DP` (56 dp) chrome row whose **title is
/// horizontally centred** in bold `TypeScale::TOP_BAR_TITLE_DP` (20 dp) type, with symmetric
/// leading / trailing slots for navigation and status controls.
///
/// The title is centred on the bar itself (not between the slots), so it stays put as the
/// side slots fill or empty. Compose it at the top of a page:
///
/// ```ignore
/// vstack(vec![
///     top_bar("概览", vec![icon_button(Icon::ChevronLeft)], vec![icon_button(Icon::Ellipsis)]),
///     scroll_view(content).flex(1.0),
/// ])
/// ```
pub fn top_bar(
    title: impl Into<String>,
    leading: Vec<Element>,
    trailing: Vec<Element>,
) -> Element {
    let title_el = text(title)
        .font_size(glass_core::TypeScale::TOP_BAR_TITLE_DP)
        .font_weight(FontWeight::Bold)
        .text_align(TextAlign::Center)
        .fill();
    let mut row: Vec<Element> = Vec::new();
    row.extend(leading);
    if !trailing.is_empty() {
        row.push(spacer());
        row.extend(trailing);
    }
    let side = hstack(row)
        .spacing(8.0)
        .align(Align::Center)
        .fill()
        .hit_test(false);
    zstack(vec![title_el, side])
        .align(Align::Center)
        .height(glass_core::TypeScale::TOP_BAR_HEIGHT_DP)
        // 56dp bar, 38dp controls → symmetric 9dp vertical / horizontal insets so slot
        // controls keep their full `CONTROL_HEIGHT_DP` height.
        .padding(9.0)
}

/// Clipped, scrollable container (mouse wheel + drag).
pub fn scroll_view(child: Element) -> Element {
    let mut e = Element::new(ElementKind::Scroll);
    e.children.push(child);
    e
}

fn group(children: Vec<Element>) -> Element {
    let mut e = Element::new(ElementKind::Group);
    e.children = children;
    e
}

/// Conditional view: `if_else(cond, || then, || else)`. Returns a flattened group.
pub fn if_else(
    cond: bool,
    then: impl FnOnce() -> Element,
    other: impl FnOnce() -> Element,
) -> Element {
    group(vec![if cond { then() } else { other() }])
}

/// Optional view: `optional(cond.then(|| ...))`.
pub fn optional(el: Option<Element>) -> Element {
    group(el.into_iter().collect())
}

/// Keyed list builder. Items are flattened into the parent stack; per-item elements get
/// `.key(key(item))` automatically so widget state follows the key across insert/remove.
pub fn for_each<T>(
    items: &[T],
    key: impl Fn(&T) -> String,
    build: impl Fn(&T) -> Element,
) -> Element {
    group(items.iter().map(|it| build(it).key(key(it))).collect())
}
