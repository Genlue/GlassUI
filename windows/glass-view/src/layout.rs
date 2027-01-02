//! Pure-Rust declarative layout engine (no GPU / `GlassEngine` dependency).
//!
//! Layout runs on the flattened node arena (`tree::Node`): a measure pass computes
//! intrinsic sizes respecting explicit `width/height/min/max/flex`, then an arrange pass
//! assigns final `Rect`s and a clip chain. Text measurement is abstracted behind
//! [`TextMeasure`] so tests can use a deterministic fake and the host can plug
//! DirectWrite (`EngineTextMeasure`).

use std::collections::HashMap;

use glass_core::Rect;
use glass_ui::FontWeight;
use glass_win::GlassEngine;

use crate::element::{
    AlertButton, AlertOptions, Element, ElementKind, OverlayKind, PopoverPlacement, StackDir,
    TextSpec,
};
use crate::tree::{flatten_detached, Node, OverlayRoot};

/// Cross / main axis alignment for stacks and ZStack children.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    Stretch,
}

// ------------------------------------------------------------------ text measure

/// Text measurement request handed to a [`TextMeasure`].
#[derive(Debug, Clone, Copy)]
pub struct TextRequest<'a> {
    pub text: &'a str,
    pub size: f32,
    pub weight: FontWeight,
    pub wrap: bool,
    pub max_width: f32,
}

/// Measured text box in dp.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Measured {
    pub width: f32,
    pub height: f32,
}

/// Text metrics provider. Implemented by [`ApproxTextMeasure`] (default / tests),
/// [`FakeTextMeasure`] (unit tests) and [`EngineTextMeasure`] (DirectWrite, host only).
pub trait TextMeasure {
    fn measure(&self, req: &TextRequest<'_>) -> Measured;
}

/// Deterministic heuristic metrics used when no engine is attached (headless tests,
/// host construction). CJK glyphs are 1.0 em wide, others 0.55 em; line height 1.35 em.
#[derive(Debug, Clone, Copy)]
pub struct ApproxTextMeasure {
    pub line_height: f32,
}

impl Default for ApproxTextMeasure {
    fn default() -> Self {
        Self { line_height: 1.35 }
    }
}

impl TextMeasure for ApproxTextMeasure {
    fn measure(&self, req: &TextRequest<'_>) -> Measured {
        let mut total = 0.0f32;
        for ch in req.text.chars() {
            total += if (ch as u32) > 0x2E80 { 1.0 } else { 0.55 } * req.size;
        }
        let line_h = req.size * self.line_height;
        if !req.wrap {
            Measured {
                width: total,
                height: line_h,
            }
        } else {
            let max_w = req.max_width.max(req.size);
            let lines = (total / max_w).ceil().max(1.0);
            Measured {
                width: total.min(max_w),
                height: lines * line_h,
            }
        }
    }
}

/// Fixed-glyph fake: every character is exactly `char_width * size` wide and lines are
/// exactly `line_height * size` tall. Used by layout / runtime tests for exact numbers.
#[derive(Debug, Clone, Copy)]
pub struct FakeTextMeasure {
    pub char_width: f32,
    pub line_height: f32,
}

impl FakeTextMeasure {
    pub const fn new(char_width: f32, line_height: f32) -> Self {
        Self {
            char_width,
            line_height,
        }
    }
}

impl Default for FakeTextMeasure {
    fn default() -> Self {
        Self::new(0.5, 1.0)
    }
}

impl TextMeasure for FakeTextMeasure {
    fn measure(&self, req: &TextRequest<'_>) -> Measured {
        let count = req.text.chars().count() as f32;
        let width = count * self.char_width * req.size;
        let line_h = self.line_height * req.size;
        if !req.wrap {
            Measured {
                width,
                height: line_h,
            }
        } else {
            let max_w = req.max_width.max(1.0);
            let lines = (width / max_w).ceil().max(1.0);
            Measured {
                width: width.min(max_w),
                height: lines * line_h,
            }
        }
    }
}

/// DirectWrite-backed metrics (real window host). Uses `glass_ui::measure_text_weighted`.
pub struct EngineTextMeasure<'a> {
    engine: &'a GlassEngine,
}

impl<'a> EngineTextMeasure<'a> {
    pub fn new(engine: &'a GlassEngine) -> Self {
        Self { engine }
    }
}

impl TextMeasure for EngineTextMeasure<'_> {
    fn measure(&self, req: &TextRequest<'_>) -> Measured {
        if req.text.is_empty() {
            return Measured::default();
        }
        let m = glass_ui::measure_text_weighted(
            self.engine,
            req.text,
            req.max_width.max(1.0),
            req.size,
            req.weight,
            req.wrap,
        );
        Measured {
            width: m.width,
            height: m.height,
        }
    }
}

// ------------------------------------------------------------------ layout output

/// Layout result maps (indexed by flat node index).
#[derive(Debug, Clone, Default)]
pub(crate) struct LayoutOut {
    pub rects: Vec<Rect>,
    pub clips: Vec<Option<Rect>>,
    pub scroll_max: Vec<f32>,
    /// Maximum horizontal scroll offset per node (only `scroll_view(..).horizontal(true)`
    /// nodes with content wider than their viewport report a value > 0).
    pub hscroll_max: Vec<f32>,
    // Layout rect of each overlay entry, in `Runtime::overlays` order.
    pub overlay_rects: Vec<Rect>,
    /// Docked sidebar rect of a `window_shell` for the effective (animated) split width.
    pub sidebar_rect: Option<Rect>,
}

/// Result of pure layout over an element tree (indices follow pre-order flattening,
/// with `Group` nodes spliced away). Root is index 0.
#[derive(Debug, Clone, Default)]
pub struct ElementLayout {
    pub rects: Vec<Rect>,
}

impl ElementLayout {
    pub fn root(&self) -> Rect {
        self.rects.first().copied().unwrap_or_default()
    }
    pub fn rect(&self, index: usize) -> Rect {
        self.rects.get(index).copied().unwrap_or_default()
    }
}

/// Pure layout entry point for an element tree (used by tests and tooling).
pub fn layout_elements(
    root: &Element,
    viewport: (f32, f32),
    measure: &dyn TextMeasure,
) -> ElementLayout {
    let (nodes, overlays) = flatten_detached(root);
    let default_env = crate::environment::Environment::default();
    let out = compute(
        &nodes,
        nodes.len(),
        &overlays,
        viewport,
        measure,
        &HashMap::new(),
        &HashMap::new(),
        None,
        &default_env,
    );
    ElementLayout { rects: out.rects }
}

/// Intersects two optional clip rects. An **empty** intersection is kept as `Some(zero-area
/// rect)` so "clipped to nothing" never degrades into "unclipped" (`None`): hit-testing and
/// rendering must both keep treating fully scrolled-out / clipped-away nodes as clipped.
fn intersect(a: Option<Rect>, b: Option<Rect>) -> Option<Rect> {
    match (a, b) {
        (Some(x), Some(y)) => {
            let x0 = x.x.max(y.x);
            let y0 = x.y.max(y.y);
            let x1 = x.right().min(y.right());
            let y1 = x.bottom().min(y.bottom());
            Some(Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0)))
        }
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

const INF: f32 = 1.0e6;

/// Badge metrics shared by layout (intrinsic size) and render (capsule + overlay): white
/// 10dp SemiBold label, min 18×18 capsule, horizontal text padding inside the pill.
pub(crate) const BADGE_FONT_SIZE: f32 = 10.0;
pub(crate) const BADGE_PAD_X: f32 = 10.0;
pub(crate) const BADGE_MIN_SIDE: f32 = 18.0;
pub(crate) const BADGE_DOT: f32 = 8.0;

/// Multi-line editor (`text_editor`) metrics shared by layout (intrinsic height) and render.
pub(crate) const EDITOR_FONT_SIZE: f32 = 13.0;
pub(crate) const EDITOR_LINE_HEIGHT: f32 = 1.35;
pub(crate) const EDITOR_PAD_X: f32 = 10.0;
pub(crate) const EDITOR_PAD_Y: f32 = 8.0;
pub(crate) const EDITOR_MIN_H: f32 = 36.0;
pub(crate) const EDITOR_RADIUS: f32 = 10.0;

// ------------------------------------------------------------------ form / data widget metrics
// Shared by layout (intrinsic sizes), hit-testing and rendering (`glass-ui` leaf controls).

/// `picker(binding, options)` trigger height (matches `button` / `segmented`).
pub(crate) fn picker_h() -> f32 {
    glass_core::TypeScale::control_height_dp()
}
/// Minimum trigger width (SwiftUI menu pickers never collapse below a readable capsule).
pub(crate) const PICKER_MIN_W: f32 = 120.0;
/// Horizontal chrome around the selected label inside the trigger: 12dp left inset +
/// 26dp text-box tail (`GlassPicker::draw_trigger` draws the label in `w - 38` from x+12)
/// + 12dp for the chevron column + a little breathing room.
pub(crate) const PICKER_TEXT_CHROME: f32 = 52.0;

/// `checkbox` row height / box size / gap between box and label (`GlassCheckbox::draw`).
pub(crate) const CHECKBOX_H: f32 = 28.0;
pub(crate) const CHECKBOX_BOX: f32 = 16.0;
pub(crate) const CHECKBOX_GAP: f32 = 9.0;

/// `radio_group` row height, gap between vertical rows and label inset (`GlassRadioGroup`).
pub(crate) const RADIO_ROW_H: f32 = 28.0;
pub(crate) const RADIO_ROW_GAP: f32 = 8.0;
/// Horizontal offset where a radio option's label starts (radio disc at x+8, label at x+22).
pub(crate) const RADIO_LABEL_X: f32 = 22.0;
/// Trailing breathing room right of the widest radio label.
pub(crate) const RADIO_TAIL: f32 = 4.0;
/// Minimum horizontal slot width for one option.
pub(crate) const RADIO_MIN_SLOT: f32 = 44.0;

/// `stepper` intrinsic width / height and the fixed capsule width (`GlassStepper::draw`).
pub(crate) const STEPPER_W: f32 = 150.0;
pub(crate) fn stepper_h() -> f32 {
    glass_core::TypeScale::control_height_dp()
}
pub(crate) const STEPPER_CAP_W: f32 = 78.0;
pub(crate) const STEPPER_CAP_H: f32 = 34.0;

/// `progress` intrinsic width / height (unlabeled 14dp track row, labeled 32dp with title).
pub(crate) const PROGRESS_W: f32 = 200.0;
pub(crate) const PROGRESS_H: f32 = 14.0;
pub(crate) const PROGRESS_LABEL_H: f32 = 36.0;
/// Height of the title / percentage row drawn above a labeled progress bar.
pub(crate) const PROGRESS_LABEL_ROW: f32 = 20.0;

/// `gauge` intrinsic size.
pub(crate) const GAUGE_W: f32 = 120.0;
pub(crate) const GAUGE_H: f32 = 104.0;

/// Chart intrinsic sizes (`bar_chart` / `area_chart`, `donut_chart`, `sparkline`).
pub(crate) const BAR_CHART_W: f32 = 180.0;
pub(crate) const BAR_CHART_H: f32 = 110.0;
pub(crate) const AREA_CHART_W: f32 = 180.0;
pub(crate) const AREA_CHART_H: f32 = 110.0;
pub(crate) const DONUT_CHART_SIZE: f32 = 110.0;
pub(crate) const SPARKLINE_W: f32 = 90.0;
pub(crate) const SPARKLINE_H: f32 = 28.0;

/// `disclosure` header row height (`DisclosureHeader`).
pub(crate) const DISCLOSURE_HEADER_H: f32 = 38.0;

/// Clamps a progress / gauge value into `0..=1` (NaN → 0).
pub(crate) fn unit_value(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Row (or column) hit rects of a `radio_group` inside `rect` — the exact geometry
/// `GlassRadioGroup::draw` paints (vertical: 24dp rows with a 6dp gap; horizontal: equal
/// `w / count` slots).
pub(crate) fn radio_cells(rect: Rect, count: usize, horizontal: bool) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    (0..count)
        .map(|i| {
            if horizontal {
                let slot_w = rect.w / count as f32;
                Rect::new(rect.x + i as f32 * slot_w, rect.y, slot_w, RADIO_ROW_H)
            } else {
                Rect::new(
                    rect.x,
                    rect.y + i as f32 * (RADIO_ROW_H + RADIO_ROW_GAP),
                    rect.w,
                    RADIO_ROW_H,
                )
            }
        })
        .collect()
}

/// Option index of a `radio_group` under the point `(x, y)` (if any).
pub(crate) fn radio_option_at(
    rect: Rect,
    count: usize,
    horizontal: bool,
    x: f32,
    y: f32,
) -> Option<usize> {
    radio_cells(rect, count, horizontal)
        .iter()
        .position(|r| r.w > 0.0 && r.h > 0.0 && x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h)
}

/// `(minus_rect, plus_rect)` of a `stepper` inside `rect` — mirrors `GlassStepper::draw`
/// (right-aligned capsule `min(78, w) × 30`, split into equal halves).
pub(crate) fn stepper_buttons(rect: Rect) -> (Rect, Rect) {
    let cap_w = STEPPER_CAP_W.min(rect.w);
    let cap = Rect::new(
        rect.right() - cap_w,
        rect.center_y() - STEPPER_CAP_H * 0.5,
        cap_w,
        STEPPER_CAP_H,
    );
    (
        Rect::new(cap.x, cap.y, cap.w * 0.5, cap.h),
        Rect::new(cap.x + cap.w * 0.5, cap.y, cap.w * 0.5, cap.h),
    )
}

/// Which stepper half (`0` = minus, `1` = plus) the pointer x falls on, or `None` when it
/// is left of the capsule.
pub(crate) fn stepper_side_at(rect: Rect, x: f32) -> Option<usize> {
    let (minus, plus) = stepper_buttons(rect);
    if minus.w <= 0.0 {
        return None;
    }
    if x >= minus.x && x <= minus.x + minus.w {
        Some(0)
    } else if x >= plus.x && x <= plus.x + plus.w {
        Some(1)
    } else {
        None
    }
}

/// Formats a stepper value with as many decimals as the step needs: integer steps show
/// integers, fractional steps show 1 decimal (step ≥ 0.1) or 2 decimals.
pub(crate) fn format_stepper_value(value: f32, step: f32) -> String {
    let v = if value.is_finite() { value } else { 0.0 };
    let s = if step.is_finite() { step.abs() } else { 1.0 };
    if s >= 1.0 && (s.fract()).abs() < 1e-3 {
        format!("{v:.0}")
    } else if s >= 0.1 - 1e-4 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

/// Text drawn in the left value area of a `stepper`: optional label prefix + formatted value.
pub(crate) fn stepper_text(value: f32, step: f32, label: Option<&str>) -> String {
    let v = format_stepper_value(value, step);
    match label.filter(|l| !l.is_empty()) {
        Some(l) => format!("{l}  {v}"),
        None => v,
    }
}

/// `(cx, cy, radius)` of a `gauge` inside `rect`: the 270° arc (starting at 135°, sweeping
/// to 45°) is sized and centred so it fits inside the rect with a 4dp vertical margin and a
/// 6dp horizontal margin for the stroke.
pub(crate) fn gauge_metrics(rect: Rect) -> (f32, f32, f32) {
    const DIAG: f32 = std::f32::consts::FRAC_1_SQRT_2; // horizontal half-extent in radii
    const RADIAL: f32 = 1.0 + DIAG; // vertical extent of a 135°..405° arc in radii
    let by_w = (rect.w * 0.5 - 6.0).max(0.0) / DIAG;
    let by_h = (rect.h - 8.0).max(0.0) / RADIAL;
    let radius = by_w.min(by_h).max(4.0);
    let cx = rect.center_x();
    let cy = rect.y + (rect.h - RADIAL * radius).max(0.0) * 0.5 + radius;
    (cx, cy, radius)
}

/// Menu geometry of a `picker` trigger `anchor`: delegates to `GlassPicker::menu_frame` so
/// hit-testing, the runtime query API and `GlassPicker::draw_menu_aligned` share one formula.
pub(crate) fn picker_menu_frame(
    anchor: Rect,
    options: &[String],
    selected: usize,
) -> glass_ui::PickerMenuFrame {
    let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
    glass_ui::GlassPicker::menu_frame(anchor, &refs, selected)
}

/// Menu overlay metrics shared by layout, hit-testing and rendering.
pub(crate) const MENU_PAD: f32 = 6.0;
pub(crate) const MENU_ROW_H: f32 = 32.0;
/// Height of a `MenuItem::separator()` hairline row.
pub(crate) const MENU_SEP_H: f32 = 9.0;
pub(crate) const MENU_GAP: f32 = 2.0;
pub(crate) const MENU_MIN_W: f32 = 160.0;
pub(crate) fn menu_font_size() -> f32 {
    glass_core::TypeScale::callout_dp()
}
/// Font size of the right-aligned grey shortcut / hint column.
pub(crate) fn menu_shortcut_size() -> f32 {
    glass_core::TypeScale::caption2_dp()
}
/// Left / right inner inset of a menu row.
pub(crate) const MENU_INSET: f32 = 10.0;
/// Checkmark gutter (reserved only when some row is `selected`).
pub(crate) const MENU_CHECK_W: f32 = 16.0;
/// Leading icon column (18dp glyph + 6dp gap), reserved only when some row has an icon.
pub(crate) const MENU_ICON_W: f32 = 24.0;
/// Gap between the label column and the shortcut / hint column.
pub(crate) const MENU_SHORTCUT_GAP: f32 = 14.0;
/// `x` centre of the leading icon glyph relative to the row's left edge.
pub(crate) fn menu_icon_size() -> f32 {
    glass_core::IconScale::inline_dp()
}

/// Row height of a menu item (separator rows are thin hairlines).
pub(crate) fn menu_item_height(item: &crate::element::MenuItem) -> f32 {
    if item.separator {
        MENU_SEP_H
    } else {
        MENU_ROW_H
    }
}

/// Panel height of a menu with `items` (separator rows are `MENU_SEP_H` tall).
pub(crate) fn menu_panel_height(items: &[crate::element::MenuItem]) -> f32 {
    if items.is_empty() {
        return MENU_PAD * 2.0;
    }
    let rows: f32 = items.iter().map(menu_item_height).sum();
    MENU_PAD * 2.0 + rows + (items.len() - 1) as f32 * MENU_GAP
}

/// Row rects of every menu item (same order / length as `items`), inside the panel rect.
/// Separator rows are `MENU_SEP_H` tall; all other rows are `MENU_ROW_H` tall.
pub(crate) fn menu_row_rects(panel: Rect, items: &[crate::element::MenuItem]) -> Vec<Rect> {
    let row_w = (panel.w - MENU_PAD * 2.0).max(0.0);
    let mut y = panel.y + MENU_PAD;
    let mut out = Vec::with_capacity(items.len());
    for it in items {
        let h = menu_item_height(it);
        out.push(Rect::new(panel.x + MENU_PAD, y, row_w, h));
        y += h + MENU_GAP;
    }
    out
}

/// Adaptive column metrics of a menu (`label_x` is relative to a row's left edge).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct MenuColumns {
    /// Checkmark gutter width (0 when no row is selected).
    pub check_w: f32,
    /// Leading icon column width (0 when no row has an icon).
    pub icon_w: f32,
    /// Width of the widest shortcut / hint label (0 when none).
    pub shortcut_w: f32,
    /// Gap between the label column and the shortcut column (0 when none).
    pub shortcut_gap: f32,
    /// Label column offset from the row's left edge.
    pub label_x: f32,
}

/// Computes the adaptive menu columns: checkmark gutter + icon column on the left, shortcut
/// column on the right (all zero when unused, so a plain text menu keeps the compact
/// `MENU_INSET + label + MENU_INSET` layout).
pub(crate) fn menu_columns(
    measure: &dyn TextMeasure,
    items: &[crate::element::MenuItem],
) -> MenuColumns {
    let mut has_selected = false;
    let mut has_icons = false;
    let mut shortcut_w = 0.0f32;
    for it in items {
        if it.separator {
            continue;
        }
        has_selected |= it.selected;
        has_icons |= it.icon.is_some();
        if let Some(s) = &it.shortcut {
            let m = measure.measure(&TextRequest {
                text: s,
                size: menu_shortcut_size(),
                weight: FontWeight::Regular,
                wrap: false,
                max_width: INF,
            });
            shortcut_w = shortcut_w.max(m.width);
        }
    }
    let check_w = if has_selected { MENU_CHECK_W } else { 0.0 };
    let icon_w = if has_icons { MENU_ICON_W } else { 0.0 };
    MenuColumns {
        check_w,
        icon_w,
        shortcut_w,
        shortcut_gap: if shortcut_w > 0.0 {
            MENU_SHORTCUT_GAP
        } else {
            0.0
        },
        label_x: MENU_INSET + check_w + icon_w,
    }
}

/// Panel width of a menu: `max(MENU_MIN_W, label_x + widest label + shortcut gap + shortcut
/// column + right inset)` — adapts to icon / shortcut / checkmark columns.
pub(crate) fn menu_panel_width(measure: &dyn TextMeasure, items: &[crate::element::MenuItem]) -> f32 {
    let cols = menu_columns(measure, items);
    let mut widest = 0.0f32;
    for it in items {
        if it.separator {
            continue;
        }
        let m = measure.measure(&TextRequest {
            text: &it.label,
            size: menu_font_size(),
            weight: FontWeight::Regular,
            wrap: false,
            max_width: INF,
        });
        widest = widest.max(m.width);
    }
    // Rows are inset by MENU_PAD on both sides while the label column starts at `label_x`
    // inside the row, so the panel must additionally carry one MENU_PAD on the left.
    (MENU_PAD + cols.label_x + widest + cols.shortcut_gap + cols.shortcut_w + MENU_INSET)
        .max(MENU_MIN_W)
}

/// Clamps a flex-grown size to an explicit `[min, max]` constraint.
///
/// If `max < min`, **min wins** (the effective max is raised to `min`): `clamp(v, min, min)`.
pub(crate) fn clamp_flex(min: Option<f32>, max: Option<f32>, v: f32) -> f32 {
    let min = min.unwrap_or(0.0).max(0.0);
    let max = max.unwrap_or(f32::INFINITY).max(min);
    v.max(min).min(max)
}

fn stretch_width(kind: &ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::Text(_)
            | ElementKind::Button(_)
            | ElementKind::Slider { .. }
            | ElementKind::Segmented { .. }
            | ElementKind::Picker { .. }
            | ElementKind::Checkbox { .. }
            | ElementKind::RadioGroup { .. }
            | ElementKind::Progress { .. }
            | ElementKind::DisclosureHeader { .. }
            | ElementKind::BarChart { .. }
            | ElementKind::AreaChart { .. }
            | ElementKind::TextInput { .. }
            | ElementKind::TextArea { .. }
            | ElementKind::Stack(_)
            | ElementKind::Grid { .. }
            | ElementKind::Wrap
            | ElementKind::CustomLayout(_)
            | ElementKind::ListRow { .. }
            | ElementKind::Panel(_)
            | ElementKind::Card { .. }
            | ElementKind::Scroll
            | ElementKind::WindowShell(_)
            | ElementKind::Spacer
            // Solid rectangles and dividers have no intrinsic width: a VStack's default
            // Stretch cross axis spans them across the content box unless `.width(..)` is set.
            | ElementKind::Shape(_)
            | ElementKind::Divider(_)
    )
}

fn stretch_height(kind: &ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::Stack(_)
            | ElementKind::Grid { .. }
            | ElementKind::Wrap
            | ElementKind::CustomLayout(_)
            | ElementKind::Panel(_)
            | ElementKind::Card { .. }
            | ElementKind::Scroll
            | ElementKind::WindowShell(_)
            | ElementKind::TextInput { .. }
            // In an HStack with `.align(Align::Stretch)` a height-less rectangle (for
            // example a 1dp vertical rule with `.width(1.0)`) fills the row height.
            | ElementKind::Shape(_)
    )
}

fn text_request_scaled<'a>(
    spec: &'a TextSpec,
    max_width: f32,
    type_scale: f32,
) -> TextRequest<'a> {
    let scale = if type_scale.is_finite() && type_scale > 0.1 {
        type_scale
    } else {
        1.0
    };
    TextRequest {
        text: &spec.content,
        size: spec.size * scale,
        weight: spec.weight,
        wrap: spec.wrap,
        max_width,
    }
}

struct Layout<'a> {
    nodes: &'a [Node],
    measure: &'a dyn TextMeasure,
    scrolls: &'a HashMap<u32, f32>,
    hscrolls: &'a HashMap<u32, f32>,
    /// Animated docked-sidebar width override for `window_shell` (dp). `None` uses the
    /// shell's declared `SidebarSpec::collapsed` state (pure layout / tests).
    shell_split: Option<f32>,
    /// Per-layout-pass memoization for `measure_node(idx, avail_w, avail_h)` keyed by
    /// `(node_idx, avail_w_bits, avail_h_bits, layout_direction, dynamic_type_scale_bits)`.
    measure_cache: std::cell::RefCell<HashMap<(usize, u32, u32, u8, u32), (f32, f32)>>,
    /// Inherited runtime environment stack for subtree-scoped `LayoutDirection` and
    /// `dynamic_type_scale` during both measure and arrange (Charter 6.5).
    env_stack: std::cell::RefCell<Vec<crate::environment::Environment>>,
    out: LayoutOut,
}

impl<'a> Layout<'a> {
    fn is_rtl(&self) -> bool {
        self.env_stack
            .borrow()
            .last()
            .is_some_and(|e| e.layout_direction == crate::environment::LayoutDirection::Rtl)
    }

    fn current_env(&self) -> crate::environment::Environment {
        self.env_stack.borrow().last().cloned().unwrap_or_default()
    }

    fn mirror_x(&self, content: Rect, x: f32, w: f32) -> f32 {
        if self.is_rtl() {
            content.right() - (x - content.x) - w
        } else {
            x
        }
    }
    /// Whether `idx` (or one of its descendants inside a non-fixed-width container) requests
    /// horizontal flex / full-width expansion (e.g. `.fill()`, `divider()`, `spacer()`,
    /// `flex > 0` inside an `HStack`, `grid`, `wrap`, or `list_row`).
    ///
    /// Used by `VStack` under `Align::Start` / `Center` / `End` so intrinsic compact controls
    /// (buttons, short labels, checkboxes, icons) keep their natural width while rows
    /// containing `spacer()` / `.flex(..)` / `.fill()` / `divider()` still span the available
    /// content width.
    fn has_horizontal_flex(&self, idx: usize) -> bool {
        let node = &self.nodes[idx];
        let el = &node.el;
        if el.props.width.is_some() {
            return false;
        }
        if el.props.fill {
            return true;
        }
        match &el.kind {
            ElementKind::Spacer
            | ElementKind::Divider(_)
            | ElementKind::Grid { .. }
            | ElementKind::Wrap
            | ElementKind::CustomLayout(_)
            | ElementKind::ListRow { .. } => true,
            ElementKind::Stack(StackDir::H) => node.children.iter().any(|&c| {
                let cel = &self.nodes[c].el;
                matches!(cel.kind, ElementKind::Spacer)
                    || cel.props.flex > 0.0
                    || cel.props.fill
                    || self.has_horizontal_flex(c)
            }),
            ElementKind::Stack(StackDir::V | StackDir::Z)
            | ElementKind::Panel(_)
            | ElementKind::Card { .. }
            | ElementKind::Group => node.children.iter().any(|&c| self.has_horizontal_flex(c)),
            _ => false,
        }
    }

    fn clamp_size(
        &self,
        idx: usize,
        natural_w: f32,
        natural_h: f32,
        avail_w: f32,
        avail_h: f32,
    ) -> (f32, f32) {
        let p = &self.nodes[idx].el.props;
        let min_w = p.min_width.unwrap_or(0.0).max(0.0);
        let max_w = p.max_width.unwrap_or(f32::INFINITY).max(min_w);
        let w = match p.width {
            Some(w) => w,
            None => natural_w.min(avail_w.max(0.0)),
        };
        let w = w.max(min_w).min(max_w);
        let min_h = p.min_height.unwrap_or(0.0).max(0.0);
        let max_h = p.max_height.unwrap_or(f32::INFINITY).max(min_h);
        let h = match p.height {
            Some(h) => h,
            None => natural_h.min(avail_h.max(0.0)),
        };
        let h = h.max(min_h).min(max_h);
        (w.max(0.0), h.max(0.0))
    }

    /// Measures a node given the space available to it under the active `Environment`;
    /// returns its outer size.
    fn measure_node(&self, idx: usize, avail_w: f32, avail_h: f32) -> (f32, f32) {
        let avail_w = avail_w.max(0.0);
        let avail_h = avail_h.max(0.0);
        let pushed_env = if let Some(ref modifier) = self.nodes[idx].el.props.environment {
            let mut next = self.current_env();
            modifier(&mut next);
            self.env_stack.borrow_mut().push(next);
            true
        } else {
            false
        };
        let env = self.current_env();
        let cache_key = (
            idx,
            if avail_w == 0.0 { 0 } else { avail_w.to_bits() },
            if avail_h == 0.0 { 0 } else { avail_h.to_bits() },
            env.layout_direction as u8,
            env.color.dynamic_type_scale.to_bits(),
        );
        let cached = self.measure_cache.borrow().get(&cache_key).copied();
        let result = if let Some(hit) = cached {
            hit
        } else {
            let measured = self.measure_node_uncached(idx, avail_w, avail_h, &env);
            self.measure_cache.borrow_mut().insert(cache_key, measured);
            measured
        };
        if pushed_env {
            self.env_stack.borrow_mut().pop();
        }
        result
    }

    fn measure_node_uncached(
        &self,
        idx: usize,
        avail_w: f32,
        avail_h: f32,
        env: &crate::environment::Environment,
    ) -> (f32, f32) {
        let node = &self.nodes[idx];
        let el = &node.el;
        let p = &el.props;

        let (natural_w, natural_h) = match &el.kind {
            ElementKind::Spacer => (0.0, 0.0),
            ElementKind::Text(t) => {
                let probe_w = match p.width {
                    Some(w) => w.max(1.0),
                    None => avail_w.max(1.0),
                };
                let m = self
                    .measure
                    .measure(&text_request_scaled(t, probe_w, env.color.dynamic_type_scale));
                if t.wrap {
                    let w = match p.width {
                        Some(w) => w,
                        None => m.width,
                    };
                    (w, m.height)
                } else {
                    (m.width, m.height)
                }
            }
            ElementKind::Icon(i) => (i.size, i.size),
            ElementKind::Button(b) => {
                // Intrinsic width mirrors `GlassButton::content_rects` (label drawn at 11.5dp
                // Medium): the label gets its own box *plus* the reserved leading / trailing
                // icon slots, so a trailing icon never overlaps the title and the button
                // shrinks to fit its content instead of needing a manual `.width(..)`.
                let label = self.measure.measure(&TextRequest {
                    text: &b.label,
                    size: glass_core::TypeScale::callout_dp(),
                    weight: FontWeight::SemiBold,
                    wrap: false,
                    max_width: INF,
                });
                let has_icon = b.icon.is_some();
                let has_trailing = b.trailing_icon.is_some();
                let (pad_l, pad_r) = if b.leading {
                    // Leading style: title starts at 26 (with icon) / 14 (without) and
                    // reserves 34 (trailing) / 12 on the right.
                    (
                        if has_icon { 26.0 } else { 14.0 },
                        if has_trailing { 34.0 } else { 12.0 },
                    )
                } else if has_trailing {
                    // Centered with trailing icon: `content_rects` uses
                    // `left = 26 (icon) / 34 (no icon)` and a 34dp right slot.
                    (if has_icon { 26.0 } else { 34.0 }, 34.0)
                } else if has_icon {
                    // Centered with leading icon only: text box = w - 34.
                    (34.0, 0.0)
                } else {
                    // Plain centered button: symmetric 17dp padding.
                    (17.0, 17.0)
                };
                ((label.width + pad_l + pad_r).max(60.0), glass_core::TypeScale::control_height_dp())
            }
            ElementKind::IconButton(_) => (
                glass_core::TypeScale::icon_button_side_dp(),
                glass_core::TypeScale::icon_button_side_dp(),
            ),
            ElementKind::Toggle { .. } => (40.0, 22.0),
            ElementKind::Slider { label, .. } => (180.0, if label.is_some() { 32.0 } else { 14.0 }),
            ElementKind::Segmented { labels, .. } => {
                let mut w = 6.0;
                for l in labels {
                    let m = self.measure.measure(&TextRequest {
                        text: l,
                        size: glass_core::TypeScale::callout_dp(),
                        weight: FontWeight::SemiBold,
                        wrap: false,
                        max_width: INF,
                    });
                    w += (m.width + 24.0).max(52.0);
                }
                (w, glass_core::TypeScale::control_height_dp())
            }
            ElementKind::Picker { options, .. } => {
                let mut widest = 0.0f32;
                for o in options {
                    let m = self.measure.measure(&TextRequest {
                        text: o,
                        size: glass_core::TypeScale::callout_dp(),
                        weight: FontWeight::SemiBold,
                        wrap: false,
                        max_width: INF,
                    });
                    widest = widest.max(m.width);
                }
                ((widest + PICKER_TEXT_CHROME).max(PICKER_MIN_W), picker_h())
            }
            ElementKind::Checkbox { label, .. } => {
                let m = self.measure.measure(&TextRequest {
                    text: label,
                    size: glass_core::TypeScale::callout_dp(),
                    weight: FontWeight::SemiBold,
                    wrap: false,
                    max_width: INF,
                });
                (CHECKBOX_BOX + CHECKBOX_GAP + m.width, CHECKBOX_H)
            }
            ElementKind::RadioGroup { options, .. } => {
                let n = options.len();
                if n == 0 {
                    (0.0, 0.0)
                } else if p.horizontal {
                    let mut w = 0.0f32;
                    for o in options {
                        let m = self.measure.measure(&TextRequest {
                            text: o,
                            size: glass_core::TypeScale::callout_dp(),
                            weight: FontWeight::SemiBold,
                            wrap: false,
                            max_width: INF,
                        });
                        w += (RADIO_LABEL_X + RADIO_TAIL + m.width).max(RADIO_MIN_SLOT);
                    }
                    (w, RADIO_ROW_H)
                } else {
                    let mut widest = 0.0f32;
                    for o in options {
                        let m = self.measure.measure(&TextRequest {
                            text: o,
                            size: glass_core::TypeScale::callout_dp(),
                            weight: FontWeight::SemiBold,
                            wrap: false,
                            max_width: INF,
                        });
                        widest = widest.max(m.width);
                    }
                    (
                        RADIO_LABEL_X + RADIO_TAIL + widest,
                        n as f32 * RADIO_ROW_H + (n - 1) as f32 * RADIO_ROW_GAP,
                    )
                }
            }
            ElementKind::Stepper { label, .. } => {
                let w = match label.as_deref().filter(|l| !l.is_empty()) {
                    Some(l) => {
                        let m = self.measure.measure(&TextRequest {
                            text: l,
                            size: glass_core::TypeScale::callout_dp(),
                            weight: FontWeight::SemiBold,
                            wrap: false,
                            max_width: INF,
                        });
                        (STEPPER_W).max(m.width + 26.0 + STEPPER_CAP_W + 12.0)
                    }
                    None => STEPPER_W,
                };
                (w, stepper_h())
            }
            ElementKind::Progress { label, .. } => (
                PROGRESS_W,
                if label.is_some() {
                    PROGRESS_LABEL_H
                } else {
                    PROGRESS_H
                },
            ),
            ElementKind::ProgressRing { size, .. } => (*size, *size),
            ElementKind::Gauge { .. } => (GAUGE_W, GAUGE_H),
            ElementKind::BarChart { options, .. } => {
                let extra_h = (if !options.x_labels.is_empty() { 18.0 } else { 0.0 })
                    + (if options.show_legend { 20.0 } else { 0.0 });
                (BAR_CHART_W, BAR_CHART_H + extra_h)
            }
            ElementKind::AreaChart { options, .. } => {
                let extra_h = (if !options.x_labels.is_empty() { 18.0 } else { 0.0 })
                    + (if options.show_legend { 20.0 } else { 0.0 });
                (AREA_CHART_W, AREA_CHART_H + extra_h)
            }
            ElementKind::DonutChart { options, .. } => {
                if options.show_legend {
                    (DONUT_CHART_SIZE + 110.0, DONUT_CHART_SIZE)
                } else {
                    (DONUT_CHART_SIZE, DONUT_CHART_SIZE)
                }
            }
            ElementKind::Sparkline { .. } => (SPARKLINE_W, SPARKLINE_H),
            ElementKind::DisclosureHeader { title, .. } => {
                let m = self.measure.measure(&TextRequest {
                    text: title,
                    size: glass_core::TypeScale::callout_dp(),
                    weight: FontWeight::SemiBold,
                    wrap: false,
                    max_width: INF,
                });
                (m.width + 48.0, DISCLOSURE_HEADER_H)
            }
            ElementKind::TextInput { search, .. } => (
                200.0,
                if *search {
                    glass_core::TypeScale::control_height_dp() + 6.0
                } else {
                    glass_core::TypeScale::control_height_dp()
                },
            ),
            ElementKind::TextArea { binding, .. } => {
                // Multi-line editor: width behaves like a text field (200dp natural, stretched
                // by Stretch stacks / `.fill()`); height follows the wrapped text so the
                // editor grows with its content until constrained by `.max_height/.height`.
                let text = binding.get();
                let probe_w = match p.width {
                    Some(w) => w.max(1.0),
                    None => avail_w.max(1.0),
                };
                let inner_w = (probe_w - EDITOR_PAD_X * 2.0).max(1.0);
                let text_h = if text.is_empty() {
                    EDITOR_FONT_SIZE * EDITOR_LINE_HEIGHT
                } else {
                    self.measure
                        .measure(&TextRequest {
                            text: &text,
                            size: EDITOR_FONT_SIZE,
                            weight: FontWeight::Regular,
                            wrap: true,
                            max_width: inner_w,
                        })
                        .height
                };
                (200.0, (text_h + EDITOR_PAD_Y * 2.0).max(EDITOR_MIN_H))
            }
            ElementKind::Stack(dir) => {
                let pad = p.padding;
                let cw = (avail_w - pad * 2.0).max(0.0);
                let ch = (avail_h - pad * 2.0).max(0.0);
                let spacing = p.spacing.unwrap_or(match dir {
                    StackDir::V | StackDir::H => 8.0,
                    StackDir::Z => 0.0,
                });
                let n = node.children.len();
                let gaps = spacing * n.saturating_sub(1) as f32;
                match dir {
                    StackDir::V => {
                        let mut max_w = 0.0f32;
                        let mut sum_h = 0.0f32;
                        for &c in &node.children {
                            let (w, h) = self.measure_node(c, cw, ch);
                            max_w = max_w.max(w);
                            sum_h += h;
                        }
                        (max_w + pad * 2.0, sum_h + gaps + pad * 2.0)
                    }
                    StackDir::H => {
                        let mut sizes: Vec<(f32, f32)> = Vec::with_capacity(n);
                        let mut flexes: Vec<f32> = Vec::with_capacity(n);
                        let mut sum_w = 0.0f32;
                        let mut max_h = 0.0f32;
                        for &c in &node.children {
                            let (w, h) = self.measure_node(c, cw, ch);
                            sum_w += w;
                            max_h = max_h.max(h);
                            sizes.push((w, h));
                            flexes.push(self.nodes[c].el.props.flex.max(0.0));
                        }
                        let total_flex: f32 = flexes.iter().sum();
                        if total_flex > 0.0 && cw < INF * 0.5 {
                            let remaining = cw - sum_w - gaps;
                            max_h = 0.0;
                            for i in 0..n {
                                let mut h = sizes[i].1;
                                if flexes[i] > 0.0 {
                                    let c = node.children[i];
                                    let cp = &self.nodes[c].el.props;
                                    let grown = (sizes[i].0 + remaining * flexes[i] / total_flex)
                                        .max(0.0);
                                    let final_w = clamp_flex(cp.min_width, cp.max_width, grown);
                                    if (final_w - sizes[i].0).abs() > 0.5 {
                                        let (_, re_h) = self.measure_node(c, final_w, ch);
                                        h = re_h;
                                    }
                                }
                                max_h = max_h.max(h);
                            }
                        }
                        (sum_w + gaps + pad * 2.0, max_h + pad * 2.0)
                    }
                    StackDir::Z => {
                        let mut max_w = 0.0f32;
                        let mut max_h = 0.0f32;
                        for &c in &node.children {
                            let (w, h) = self.measure_node(c, cw, ch);
                            max_w = max_w.max(w);
                            max_h = max_h.max(h);
                        }
                        (max_w + pad * 2.0, max_h + pad * 2.0)
                    }
                }
            }
            ElementKind::Grid { columns } => {
                let cols = (*columns).max(1);
                let pad = p.padding;
                let gap = p.spacing.unwrap_or(8.0);
                let cw = (avail_w - pad * 2.0).max(0.0);
                let ch = (avail_h - pad * 2.0).max(0.0);
                let n = node.children.len();
                if n == 0 {
                    (pad * 2.0, pad * 2.0)
                } else if cw < INF * 0.5 {
                    let cell_w = ((cw - gap * (cols - 1) as f32) / cols as f32).max(0.0);
                    let mut sum_h = 0.0f32;
                    let mut rows = 0usize;
                    for chunk in node.children.chunks(cols) {
                        let mut row_h = 0.0f32;
                        for &c in chunk {
                            let (_, h) = self.measure_node(c, cell_w, ch);
                            row_h = row_h.max(h);
                        }
                        sum_h += row_h;
                        rows += 1;
                    }
                    let row_gaps = gap * rows.saturating_sub(1) as f32;
                    (avail_w, sum_h + row_gaps + pad * 2.0)
                } else {
                    let mut max_cw = 0.0f32;
                    let mut sum_h = 0.0f32;
                    let mut rows = 0usize;
                    for chunk in node.children.chunks(cols) {
                        let mut row_h = 0.0f32;
                        for &c in chunk {
                            let (w, h) = self.measure_node(c, INF, ch);
                            max_cw = max_cw.max(w);
                            row_h = row_h.max(h);
                        }
                        sum_h += row_h;
                        rows += 1;
                    }
                    let col_gaps = gap * (cols - 1) as f32;
                    let row_gaps = gap * rows.saturating_sub(1) as f32;
                    (
                        max_cw * cols as f32 + col_gaps + pad * 2.0,
                        sum_h + row_gaps + pad * 2.0,
                    )
                }
            }
            ElementKind::Wrap => {
                let pad = p.padding;
                let gap = p.spacing.unwrap_or(8.0);
                let cw = (avail_w - pad * 2.0).max(0.0);
                let ch = (avail_h - pad * 2.0).max(0.0);
                let bounded = cw < INF * 0.5;
                let mut max_line_w = 0.0f32;
                let mut sum_h = 0.0f32;
                let mut line_w = 0.0f32;
                let mut line_h = 0.0f32;
                let mut lines = 0usize;
                let mut in_line = false;
                for &c in &node.children {
                    let (w, h) = self.measure_node(c, cw, ch);
                    if in_line && bounded && line_w + gap + w > cw + 0.01 {
                        max_line_w = max_line_w.max(line_w);
                        sum_h += line_h;
                        lines += 1;
                        line_w = w;
                        line_h = h;
                    } else {
                        if in_line {
                            line_w += gap;
                        }
                        line_w += w;
                        line_h = line_h.max(h);
                        in_line = true;
                    }
                }
                if in_line {
                    max_line_w = max_line_w.max(line_w);
                    sum_h += line_h;
                    lines += 1;
                }
                let row_gaps = gap * lines.saturating_sub(1) as f32;
                (max_line_w + pad * 2.0, sum_h + row_gaps + pad * 2.0)
            }
            ElementKind::CustomLayout(custom) => {
                let pad = p.padding;
                let cw = (avail_w - pad * 2.0).max(0.0);
                let ch = (avail_h - pad * 2.0).max(0.0);
                let proposal = crate::geometry::LayoutProposal::new(
                    if cw < INF * 0.5 { Some(cw) } else { None },
                    if ch < INF * 0.5 { Some(ch) } else { None },
                );
                let measurers: Vec<_> = node
                    .children
                    .iter()
                    .map(|&c| {
                        move |prop: crate::geometry::LayoutProposal| {
                            let pw = prop.width.unwrap_or(INF);
                            let ph = prop.height.unwrap_or(INF);
                            self.measure_node(c, pw, ph)
                        }
                    })
                    .collect();
                let subviews: Vec<crate::geometry::LayoutSubview<'_>> = measurers
                    .iter()
                    .map(|f| crate::geometry::LayoutSubview::new(f))
                    .collect();
                let (w, h) = custom.size_that_fits(proposal, &subviews);
                (w.max(0.0) + pad * 2.0, h.max(0.0) + pad * 2.0)
            }
            ElementKind::ListRow { .. } => {
                let pad = p.padding;
                let cw = (avail_w - pad * 2.0).max(0.0);
                let ch = (avail_h - pad * 2.0).max(0.0);
                if let Some(&c) = node.children.first() {
                    let (w, h) = self.measure_node(c, cw, ch);
                    (w + pad * 2.0, (h + pad * 2.0).max(36.0))
                } else {
                    (pad * 2.0, 36.0)
                }
            }
            ElementKind::Panel(_) | ElementKind::Card { .. } => {
                let pad = p.padding;
                let cw = (avail_w - pad * 2.0).max(0.0);
                let ch = (avail_h - pad * 2.0).max(0.0);
                let mut max_w = 0.0f32;
                let mut max_h = 0.0f32;
                let mut sum_h = 0.0f32;
                for &c in &node.children {
                    let (w, h) = self.measure_node(c, cw, ch);
                    max_w = max_w.max(w);
                    sum_h += h;
                    max_h = max_h.max(h);
                }
                if node.children.len() > 1 {
                    let spacing = p.spacing.unwrap_or(8.0);
                    sum_h += spacing * (node.children.len() - 1) as f32;
                    (max_w + pad * 2.0, sum_h + pad * 2.0)
                } else {
                    (max_w + pad * 2.0, max_h + pad * 2.0)
                }
            }
            ElementKind::Scroll => {
                // Bounded measurement: measure the child against the offered width (or INF for
                // horizontal scroll) and cap to the available viewport bounds so a scroll_view
                // adapts to its content and container instead of collapsing to a fixed 200x160.
                // When offered an unbounded axis (e.g. nested inside another scroll_view), fall
                // back to sensible caps so the scroll viewport stays finite.
                let pad = p.padding;
                let bounded_w = avail_w < INF * 0.5;
                let bounded_h = avail_h < INF * 0.5;
                if let Some(&c) = node.children.first() {
                    let cw = if p.horizontal || !bounded_w {
                        INF
                    } else {
                        (avail_w - pad * 2.0).max(0.0)
                    };
                    let (child_w, child_h) = self.measure_node(c, cw, INF);
                    let nat_w = child_w + pad * 2.0;
                    let nat_h = child_h + pad * 2.0;
                    let w = if bounded_w {
                        nat_w.min(avail_w)
                    } else {
                        nat_w.min(200.0)
                    };
                    let h = if bounded_h {
                        nat_h.min(avail_h)
                    } else {
                        nat_h.min(160.0)
                    };
                    (w, h)
                } else {
                    (
                        if bounded_w { 0.0 } else { 200.0 },
                        if bounded_h { 0.0 } else { 160.0 },
                    )
                }
            }
            // Standard window shell: fills whatever space it is offered (sidebar + detail).
            ElementKind::WindowShell(_) => (avail_w, avail_h),
            // Solid rectangle: no intrinsic size at all. Explicit `.width/.height` win via
            // `clamp_size`; `.fill()` fills ZStack / Panel / Card content boxes; `.flex(w)`
            // shares a stack's main axis; Stretch cross axes span it (see stretch_*).
            ElementKind::Shape(_) => (0.0, 0.0),
            // Hairline divider: `thickness` tall (default 1dp), no intrinsic width so a
            // VStack stretches it across the content width.
            ElementKind::Divider(d) => (0.0, d.thickness.max(0.0)),
            // Capsule badge: height 18dp, width `max(18, label_w + 10)` (10dp text).
            ElementKind::Badge(b) => {
                if b.dot {
                    (8.0, 8.0)
                } else {
                    let m = self.measure.measure(&TextRequest {
                        text: &b.text,
                        size: BADGE_FONT_SIZE,
                        weight: FontWeight::SemiBold,
                        wrap: false,
                        max_width: INF,
                    });
                    ((m.width + BADGE_PAD_X).max(BADGE_MIN_SIDE), BADGE_MIN_SIDE)
                }
            }
            ElementKind::Image(img) => (img.width as f32, img.height as f32),
            ElementKind::AmbientMesh(_) => (0.0, 0.0),
            ElementKind::Group => {
                let n = node.children.len();
                let spacing = p.spacing.unwrap_or(8.0);
                let mut max_w = 0.0f32;
                let mut sum_h = 0.0f32;
                for &c in &node.children {
                    let (w, h) = self.measure_node(c, avail_w, avail_h);
                    max_w = max_w.max(w);
                    sum_h += h;
                }
                (max_w, sum_h + spacing * n.saturating_sub(1) as f32)
            }
        };
        self.clamp_size(idx, natural_w, natural_h, avail_w, avail_h)
    }

    fn arrange_node(&mut self, idx: usize, rect: Rect, clip: Option<Rect>) {
        self.out.rects[idx] = rect;
        self.out.clips[idx] = clip;
        let nodes: &'a [Node] = self.nodes;
        let node = &nodes[idx];
        let el = &node.el;
        let p = &el.props;
        let pad = p.padding;
        let content = Rect::new(
            rect.x + pad,
            rect.y + pad,
            (rect.w - pad * 2.0).max(0.0),
            (rect.h - pad * 2.0).max(0.0),
        );
        let own_clip = if p.clip
            || matches!(
                el.kind,
                ElementKind::Panel(_) | ElementKind::Card { .. } | ElementKind::Scroll
            ) {
            Some(rect)
        } else {
            None
        };
        let child_clip = intersect(clip, own_clip);
        let pushed_env = if let Some(ref modifier) = p.environment {
            let mut next = self.current_env();
            modifier(&mut next);
            self.env_stack.borrow_mut().push(next);
            true
        } else {
            false
        };

        match &el.kind {
            ElementKind::Stack(dir) => match dir {
                StackDir::V => self.arrange_stack_v(idx, content, child_clip),
                StackDir::H => self.arrange_stack_h(idx, content, child_clip),
                StackDir::Z => self.arrange_stack_z(idx, content, child_clip),
            },
            ElementKind::Grid { columns } => {
                self.arrange_grid(idx, *columns, content, child_clip)
            }
            ElementKind::Wrap => self.arrange_wrap(idx, content, child_clip),
            ElementKind::CustomLayout(custom) => {
                let custom = custom.clone();
                let proposal = crate::geometry::LayoutProposal::exact(content.w, content.h);
                let child_indices: Vec<usize> = self.nodes[idx].children.clone();
                let rects = {
                    let this: &Self = &*self;
                    let measurers: Vec<_> = child_indices
                        .iter()
                        .map(|&c| {
                            move |prop: crate::geometry::LayoutProposal| {
                                let pw = prop.width.unwrap_or(INF);
                                let ph = prop.height.unwrap_or(INF);
                                this.measure_node(c, pw, ph)
                            }
                        })
                        .collect();
                    let subviews: Vec<crate::geometry::LayoutSubview<'_>> = measurers
                        .iter()
                        .map(|f| crate::geometry::LayoutSubview::new(f))
                        .collect();
                    let cur_env = this.current_env();
                    custom.place_subviews_in(content, proposal, &subviews, &cur_env)
                };
                for (&c, r) in child_indices.iter().zip(rects.into_iter()) {
                    self.arrange_node(c, r, child_clip);
                }
            }
            ElementKind::ListRow { .. } => {
                if let Some(&c) = nodes[idx].children.first() {
                    let child = &nodes[c].el;
                    let (w, h) = self.measure_node(c, content.w, content.h);
                    let cw = if child.props.width.is_none()
                        && (stretch_width(&child.kind) || child.props.fill)
                    {
                        content.w
                    } else {
                        w.min(content.w)
                    };
                    let ch = h.min(content.h);
                    let cy = content.y + (content.h - ch) * 0.5;
                    self.arrange_node(c, Rect::new(content.x, cy, cw, ch), child_clip);
                }
            }
            // Window shell: docked sidebar on the left (full height, animated width) and the
            // single detail child filling the remaining width on the right.
            ElementKind::WindowShell(spec) => {
                let split = self
                    .shell_split
                    .unwrap_or(if spec.collapsed { 0.0 } else { spec.width })
                    .clamp(0.0, spec.width.max(0.0));
                let sidebar = crate::shell::shell_sidebar_rect(content, split);
                let detail = crate::shell::shell_detail_rect(content, split);
                self.out.sidebar_rect = Some(sidebar);
                if let Some(&c) = nodes[idx].children.first() {
                    self.arrange_node(c, detail, child_clip);
                }
            }
            ElementKind::Panel(_) | ElementKind::Card { .. } => {
                let kids = nodes[idx].children.clone();
                if kids.len() == 1 {
                    let c = kids[0];
                    let child = &nodes[c].el;
                    let (w, h) = self.measure_node(c, content.w, content.h);
                    match &child.kind {
                        ElementKind::Text(_) => {
                            let h = h.min(content.h);
                            self.arrange_node(
                                c,
                                Rect::new(content.x, content.y, content.w, h),
                                child_clip,
                            );
                        }
                        ElementKind::Stack(_)
                        | ElementKind::Grid { .. }
                        | ElementKind::Wrap
            | ElementKind::CustomLayout(_)
                        | ElementKind::ListRow { .. }
                        | ElementKind::Panel(_)
                        | ElementKind::Card { .. }
                        | ElementKind::Scroll
                        | ElementKind::Group => {
                            self.arrange_node(c, content, child_clip);
                        }
                        _ => {
                            if child.props.fill {
                                self.arrange_node(c, content, child_clip);
                            } else {
                                self.arrange_node(
                                    c,
                                    Rect::new(
                                        content.x,
                                        content.y,
                                        w.min(content.w),
                                        h.min(content.h),
                                    ),
                                    child_clip,
                                );
                            }
                        }
                    }
                } else if !kids.is_empty() {
                    let spacing = p.spacing.unwrap_or(8.0);
                    self.arrange_vertical(
                        &kids,
                        content,
                        child_clip,
                        spacing,
                        Align::Stretch,
                        Align::Start,
                    );
                }
            }
            ElementKind::Scroll => {
                let kids = nodes[idx].children.clone();
                if let Some(&c) = kids.first() {
                    if p.horizontal {
                        // Horizontal scrolling (opt-in): the child gets its intrinsic width
                        // (unbounded available width) and is shifted left by `scroll_x`;
                        // vertical scrolling still applies when the content is taller.
                        let (child_w, child_h) = self.measure_node(c, INF, INF);
                        let id = nodes[idx].id;
                        let vscroll = self.scrolls.get(&id).copied().unwrap_or(0.0);
                        let hscroll = self.hscrolls.get(&id).copied().unwrap_or(0.0);
                        let max_v = (child_h + pad * 2.0 - rect.h).max(0.0);
                        let max_h = (child_w + pad * 2.0 - rect.w).max(0.0);
                        let vscroll = vscroll.clamp(0.0, max_v);
                        let hscroll = hscroll.clamp(0.0, max_h);
                        self.out.scroll_max[idx] = max_v;
                        self.out.hscroll_max[idx] = max_h;
                        self.arrange_node(
                            c,
                            Rect::new(
                                content.x - hscroll,
                                content.y - vscroll,
                                child_w,
                                child_h,
                            ),
                            intersect(clip, Some(rect)),
                        );
                    } else {
                        let (_, child_h) = self.measure_node(c, content.w, INF);
                        let scroll = self.scrolls.get(&nodes[idx].id).copied().unwrap_or(0.0);
                        let max_scroll = (child_h + pad * 2.0 - rect.h).max(0.0);
                        let scroll = scroll.clamp(0.0, max_scroll);
                        self.out.scroll_max[idx] = max_scroll;
                        self.arrange_node(
                            c,
                            Rect::new(content.x, content.y - scroll, content.w, child_h),
                            intersect(clip, Some(rect)),
                        );
                    }
                }
            }
            ElementKind::Group => {
                let kids = nodes[idx].children.clone();
                let spacing = p.spacing.unwrap_or(8.0);
                self.arrange_vertical(
                    &kids,
                    content,
                    child_clip,
                    spacing,
                    Align::Stretch,
                    Align::Start,
                );
            }
            _ => {}
        }
        if pushed_env {
            self.env_stack.borrow_mut().pop();
        }
    }

    fn arrange_stack_z(&mut self, idx: usize, content: Rect, clip: Option<Rect>) {
        let align = self.nodes[idx].el.props.align.unwrap_or(Align::Center);
        let kids = self.nodes[idx].children.clone();
        for c in kids {
            let (w, h) = self.measure_node(c, content.w, content.h);
            let fill = self.nodes[c].el.props.fill;
            let (w, h) = if fill {
                (content.w, content.h)
            } else {
                (w.min(content.w), h.min(content.h))
            };
            let x = match align {
                Align::Start | Align::Stretch => content.x,
                Align::Center => content.x + (content.w - w) * 0.5,
                Align::End => content.right() - w,
            };
            let x = self.mirror_x(content, x, w);
            let y = match align {
                Align::Start | Align::Stretch => content.y,
                Align::Center => content.y + (content.h - h) * 0.5,
                Align::End => content.bottom() - h,
            };
            self.arrange_node(c, Rect::new(x, y, w, h), clip);
        }
    }

    fn arrange_stack_v(&mut self, idx: usize, content: Rect, clip: Option<Rect>) {
        let p = &self.nodes[idx].el.props;
        let spacing = p.spacing.unwrap_or(8.0);
        let cross = p.align.unwrap_or(Align::Stretch);
        let main = p.main_align.unwrap_or(Align::Start);
        let kids = self.nodes[idx].children.clone();
        self.arrange_vertical(&kids, content, clip, spacing, cross, main);
    }

    fn arrange_stack_h(&mut self, idx: usize, content: Rect, clip: Option<Rect>) {
        let p = &self.nodes[idx].el.props;
        let spacing = p.spacing.unwrap_or(8.0);
        let cross = p.align.unwrap_or(Align::Center);
        let main = p.main_align.unwrap_or(Align::Start);
        let kids = self.nodes[idx].children.clone();
        if kids.is_empty() {
            return;
        }
        let n = kids.len();
        let mut sizes: Vec<(f32, f32)> = Vec::with_capacity(n);
        let mut flexes: Vec<f32> = Vec::with_capacity(n);
        let mut fixed_w = 0.0f32;
        for &c in &kids {
            let cp = &self.nodes[c].el.props;
            let (w, mut h) = self.measure_node(c, content.w, content.h);
            if cross == Align::Stretch
                && cp.height.is_none()
                && stretch_height(&self.nodes[c].el.kind)
            {
                h = content.h;
            }
            let flex = cp.flex.max(0.0);
            fixed_w += w;
            sizes.push((w, h));
            flexes.push(flex);
        }
        let gaps = spacing * (n - 1) as f32;
        let remaining = content.w - fixed_w - gaps;
        let total_flex: f32 = flexes.iter().sum();
        if total_flex > 0.0 {
            for i in 0..n {
                if flexes[i] > 0.0 {
                    // The flex share is clamped to the node's own [min_width, max_width] so a
                    // `.max_width(..)` also bounds the final size after flex distribution.
                    let c = kids[i];
                    let orig_w = sizes[i].0;
                    let cp = &self.nodes[c].el.props;
                    let grown = (orig_w + remaining * flexes[i] / total_flex).max(0.0);
                    let final_w = clamp_flex(cp.min_width, cp.max_width, grown);
                    sizes[i].0 = final_w;
                    // Phase-2 re-measure: once flex assigns / shrinks the final width, re-measure
                    // wrapped height at `final_w` so multi-line text / nested stacks match their
                    // real height and never collide with siblings.
                    if (final_w - orig_w).abs() > 0.5 {
                        let (_, mut re_h) = self.measure_node(c, final_w, content.h);
                        if cross == Align::Stretch
                            && cp.height.is_none()
                            && stretch_height(&self.nodes[c].el.kind)
                        {
                            re_h = content.h;
                        }
                        sizes[i].1 = re_h;
                    }
                }
            }
        }
        let used: f32 = sizes.iter().map(|s| s.0).sum::<f32>() + gaps;
        let mut x = match main {
            Align::Start | Align::Stretch => content.x,
            Align::Center => content.x + (content.w - used) * 0.5,
            Align::End => content.x + (content.w - used),
        };
        for i in 0..n {
            let (w, h) = sizes[i];
            let y = match cross {
                Align::Start | Align::Stretch => content.y,
                Align::Center => content.y + (content.h - h) * 0.5,
                Align::End => content.bottom() - h,
            };
            let placed_x = self.mirror_x(content, x, w);
            self.arrange_node(kids[i], Rect::new(placed_x, y, w, h), clip);
            x += w + spacing;
        }
    }

    fn arrange_grid(&mut self, idx: usize, columns: usize, content: Rect, clip: Option<Rect>) {
        let cols = columns.max(1);
        let p = &self.nodes[idx].el.props;
        let gap = p.spacing.unwrap_or(8.0);
        let cross = p.align.unwrap_or(Align::Stretch);
        let kids = self.nodes[idx].children.clone();
        if kids.is_empty() {
            return;
        }
        let cell_w = ((content.w - gap * (cols - 1) as f32) / cols as f32).max(0.0);
        let mut y = content.y;
        for chunk in kids.chunks(cols) {
            let mut measured: Vec<(f32, f32)> = Vec::with_capacity(chunk.len());
            let mut row_h = 0.0f32;
            for &c in chunk {
                let (w, h) = self.measure_node(c, cell_w, content.h);
                row_h = row_h.max(h);
                measured.push((w, h));
            }
            for (col, &c) in chunk.iter().enumerate() {
                let x = content.x + col as f32 * (cell_w + gap);
                let placed_x = self.mirror_x(content, x, cell_w);
                let cp = &self.nodes[c].el.props;
                let h = if cross == Align::Stretch
                    && cp.height.is_none()
                    && (stretch_height(&self.nodes[c].el.kind) || cp.fill)
                {
                    row_h
                } else {
                    measured[col].1.min(row_h)
                };
                let cy = match cross {
                    Align::Start | Align::Stretch => y,
                    Align::Center => y + (row_h - h) * 0.5,
                    Align::End => y + (row_h - h),
                };
                self.arrange_node(c, Rect::new(placed_x, cy, cell_w, h), clip);
            }
            y += row_h + gap;
        }
    }

    fn arrange_wrap(&mut self, idx: usize, content: Rect, clip: Option<Rect>) {
        let p = &self.nodes[idx].el.props;
        let gap = p.spacing.unwrap_or(8.0);
        let cross = p.align.unwrap_or(Align::Center);
        let main = p.main_align.unwrap_or(Align::Start);
        let kids = self.nodes[idx].children.clone();
        if kids.is_empty() {
            return;
        }
        let mut lines: Vec<(Vec<(usize, f32, f32)>, f32, f32)> = Vec::new();
        let mut cur: Vec<(usize, f32, f32)> = Vec::new();
        let mut line_w = 0.0f32;
        let mut line_h = 0.0f32;
        for c in kids {
            let (w, h) = self.measure_node(c, content.w, content.h);
            let w = w.min(content.w);
            if !cur.is_empty() && line_w + gap + w > content.w + 0.01 {
                lines.push((std::mem::take(&mut cur), line_w, line_h));
                line_w = w;
                line_h = h;
                cur.push((c, w, h));
            } else {
                if !cur.is_empty() {
                    line_w += gap;
                }
                line_w += w;
                line_h = line_h.max(h);
                cur.push((c, w, h));
            }
        }
        if !cur.is_empty() {
            lines.push((cur, line_w, line_h));
        }
        let mut y = content.y;
        for (items, lw, lh) in lines {
            let mut x = match main {
                Align::Start | Align::Stretch => content.x,
                Align::Center => content.x + (content.w - lw) * 0.5,
                Align::End => content.x + (content.w - lw),
            };
            for (c, w, h) in items {
                let cy = match cross {
                    Align::Start | Align::Stretch => y,
                    Align::Center => y + (lh - h) * 0.5,
                    Align::End => y + (lh - h),
                };
                let placed_x = self.mirror_x(content, x, w);
                self.arrange_node(c, Rect::new(placed_x, cy, w, h), clip);
                x += w + gap;
            }
            y += lh + gap;
        }
    }

    fn arrange_vertical(
        &mut self,
        kids: &[usize],
        content: Rect,
        clip: Option<Rect>,
        spacing: f32,
        cross: Align,
        main: Align,
    ) {
        let n = kids.len();
        if n == 0 {
            return;
        }
        let mut sizes: Vec<(f32, f32)> = Vec::with_capacity(n);
        let mut flexes: Vec<f32> = Vec::with_capacity(n);
        let mut sum_h = 0.0f32;
        for &c in kids {
            let el = &self.nodes[c].el;
            let cp = &el.props;
            let (mut w, h) = self.measure_node(c, content.w, content.h);
            let should_expand = cp.width.is_none()
                && match cross {
                    Align::Stretch => stretch_width(&el.kind) || cp.fill,
                    Align::Start | Align::Center | Align::End => {
                        cp.fill
                            || matches!(
                                el.kind,
                                ElementKind::Divider(_)
                                    | ElementKind::Grid { .. }
                                    | ElementKind::Wrap
            | ElementKind::CustomLayout(_)
                                    | ElementKind::ListRow { .. }
                            )
                            || self.has_horizontal_flex(c)
                    }
                };
            if should_expand {
                w = clamp_flex(cp.min_width, cp.max_width, content.w);
            }
            let flex = cp.flex.max(0.0);
            sum_h += h;
            sizes.push((w, h));
            flexes.push(flex);
        }
        let gaps = spacing * (n - 1) as f32;
        let remaining = content.h - sum_h - gaps;
        let total_flex: f32 = flexes.iter().sum();
        if total_flex > 0.0 {
            for i in 0..n {
                if flexes[i] > 0.0 {
                    // Flex share clamped to [min_height, max_height] (see clamp_flex).
                    let cp = &self.nodes[kids[i]].el.props;
                    let grown = (sizes[i].1 + remaining * flexes[i] / total_flex).max(0.0);
                    sizes[i].1 = clamp_flex(cp.min_height, cp.max_height, grown);
                }
            }
        }
        let used: f32 = sizes.iter().map(|s| s.1).sum::<f32>() + gaps;
        let mut y = match main {
            Align::Start | Align::Stretch => content.y,
            Align::Center => content.y + (content.h - used) * 0.5,
            Align::End => content.y + (content.h - used),
        };
        for i in 0..n {
            let (w, h) = sizes[i];
            let x = match cross {
                Align::Start | Align::Stretch => content.x,
                Align::Center => content.x + (content.w - w) * 0.5,
                Align::End => content.x + (content.w - w),
            };
            let placed_x = self.mirror_x(content, x, w);
            self.arrange_node(kids[i], Rect::new(placed_x, y, w, h), clip);
            y += h + spacing;
        }
    }
}

/// Places an overlay of `kind` sized `(w, h)` relative to its anchor rect (main-tree layout
/// coordinates) inside the viewport, flipping / clamping so it stays on screen where possible.
fn overlay_place(kind: &OverlayKind, anchor: Rect, size: (f32, f32), viewport: (f32, f32)) -> Rect {
    let (vw, vh) = (viewport.0.max(0.0), viewport.1.max(0.0));
    let (w, h) = (size.0.max(0.0), size.1.max(0.0));
    const MARGIN: f32 = 8.0;
    let clamp_x = |x: f32| x.max(MARGIN).min((vw - w - MARGIN).max(MARGIN));
    let clamp_y = |y: f32| y.max(MARGIN).min((vh - h - MARGIN).max(MARGIN));
    match kind {
        // Full-screen cover occupies the entire viewport above all chrome.
        OverlayKind::FullScreenCover { .. } => Rect::new(0.0, 0.0, vw, vh),
        // Sheets and alerts are centered in the viewport (the scrim covers the whole viewport).
        OverlayKind::Sheet { .. } | OverlayKind::Alert { .. } => Rect::new(
            ((vw - w) * 0.5).max(0.0),
            ((vh - h) * 0.5).max(0.0),
            w,
            h,
        ),
        // Action sheets sit centered horizontally near the bottom edge of the window.
        OverlayKind::ActionSheet { .. } => Rect::new(
            ((vw - w) * 0.5).max(0.0),
            (vh - h - ACTION_SHEET_BOTTOM_MARGIN).max(0.0),
            w,
            h,
        ),
        // Decorations align inside the anchor rect.
        OverlayKind::Overlay { align } => {
            let x = match align {
                Align::Start => anchor.x,
                Align::End => anchor.right() - w,
                _ => anchor.x + (anchor.w - w) * 0.5,
            };
            let y = match align {
                Align::Start => anchor.y,
                Align::End => anchor.bottom() - h,
                _ => anchor.y + (anchor.h - h) * 0.5,
            };
            Rect::new(x, y, w, h)
        }
        OverlayKind::Popover { placement, .. } => {
            const GAP: f32 = 6.0;
            let (mut x, mut y) = match placement {
                PopoverPlacement::Below | PopoverPlacement::BelowEnd => {
                    let x = if matches!(placement, PopoverPlacement::BelowEnd) {
                        anchor.right() - w
                    } else {
                        anchor.x
                    };
                    let mut y = anchor.bottom() + GAP;
                    // Flip above when it would leave the bottom edge (and above has room).
                    if y + h > vh - MARGIN && anchor.y - GAP - h >= MARGIN {
                        y = anchor.y - GAP - h;
                    }
                    (x, y)
                }
                PopoverPlacement::Above => {
                    let mut y = anchor.y - GAP - h;
                    if y < MARGIN && anchor.bottom() + GAP + h <= vh - MARGIN {
                        y = anchor.bottom() + GAP;
                    }
                    (anchor.x, y)
                }
                PopoverPlacement::Trailing => {
                    let mut x = anchor.right() + GAP;
                    if x + w > vw - MARGIN && anchor.x - GAP - w >= MARGIN {
                        x = anchor.x - GAP - w;
                    }
                    (x, anchor.y)
                }
                PopoverPlacement::Leading => {
                    let mut x = anchor.x - GAP - w;
                    if x < MARGIN && anchor.right() + GAP + w <= vw - MARGIN {
                        x = anchor.right() + GAP;
                    }
                    (x, anchor.y)
                }
            };
            x = clamp_x(x);
            y = clamp_y(y);
            Rect::new(x, y, w, h)
        }
        OverlayKind::Menu { align, .. } => {
            const GAP: f32 = 4.0;
            let raw_x = match align {
                Align::Start | Align::Stretch => anchor.x,
                Align::Center => anchor.x + (anchor.w - w) * 0.5,
                Align::End => anchor.right() - w,
            };
            let mut y = anchor.bottom() + GAP;
            if y + h > vh - MARGIN && anchor.y - GAP - h >= MARGIN {
                y = anchor.y - GAP - h;
            }
            Rect::new(clamp_x(raw_x), clamp_y(y), w, h)
        }
    }
}

// ------------------------------------------------------------------ alert dialog geometry

/// Alert panel width (dp); clamped to the viewport minus 24dp per side by the overlay pass.
pub(crate) const ALERT_WIDTH: f32 = 340.0;
/// Inner padding of the alert panel.
pub(crate) const ALERT_PAD: f32 = 20.0;
/// Title font size (dp, SemiBold).
pub(crate) fn alert_title_size() -> f32 {
    glass_core::TypeScale::title2_dp()
}
/// Message font size (dp, Regular).
pub(crate) fn alert_message_size() -> f32 {
    glass_core::TypeScale::callout_dp()
}
/// Button row height.
pub(crate) const ALERT_BUTTON_H: f32 = 32.0;
/// Horizontal gap between buttons.
pub(crate) const ALERT_BUTTON_GAP: f32 = 8.0;
/// Minimum button width.
pub(crate) const ALERT_BUTTON_MIN_W: f32 = 72.0;
/// Horizontal text padding inside a button.
pub(crate) const ALERT_BUTTON_PAD_X: f32 = 14.0;
/// Label of the synthetic default button shown when `AlertOptions::buttons` is empty.
pub(crate) const ALERT_DEFAULT_LABEL: &str = "好";
/// Vertical gap between title and message.
pub(crate) const ALERT_TITLE_GAP: f32 = 8.0;
/// Vertical gap between the message and the button row.
pub(crate) const ALERT_BUTTON_GAP_Y: f32 = 16.0;

/// Buttons actually drawn by an alert: the configured list, or one synthetic default
/// (`好`) button when the list is empty.
pub(crate) fn alert_display_buttons(options: &AlertOptions) -> Vec<AlertButton> {
    if options.buttons.is_empty() {
        vec![AlertButton::new(ALERT_DEFAULT_LABEL, || {})]
    } else {
        options.buttons.clone()
    }
}

/// Left-to-right draw order of `buttons` (indices into the display list): Cancel-style
/// buttons come first (leftmost, macOS convention), the rest keep their declared order.
pub(crate) fn alert_ordered_indices(buttons: &[AlertButton]) -> Vec<usize> {
    let mut out: Vec<usize> = (0..buttons.len())
        .filter(|&i| buttons[i].style == crate::element::AlertButtonStyle::Cancel)
        .collect();
    out.extend(
        (0..buttons.len()).filter(|&i| buttons[i].style != crate::element::AlertButtonStyle::Cancel),
    );
    out
}

/// Pure alert panel size `(w, h)` for `options`.
pub(crate) fn alert_panel_size(measure: &dyn TextMeasure, options: &AlertOptions) -> (f32, f32) {
    let inner_w = (ALERT_WIDTH - ALERT_PAD * 2.0).max(1.0);
    let title = measure.measure(&TextRequest {
        text: &options.title,
        size: alert_title_size(),
        weight: FontWeight::SemiBold,
        wrap: true,
        max_width: inner_w,
    });
    let mut h = ALERT_PAD + title.height.max(20.0);
    if let Some(msg) = options.message.as_deref().filter(|m| !m.is_empty()) {
        let m = measure.measure(&TextRequest {
            text: msg,
            size: alert_message_size(),
            weight: FontWeight::Regular,
            wrap: true,
            max_width: inner_w,
        });
        h += ALERT_TITLE_GAP + m.height.max(16.0);
    }
    h += ALERT_BUTTON_GAP_Y + ALERT_BUTTON_H + ALERT_PAD;
    (ALERT_WIDTH, h)
}

/// `(display button index, rect)` of every alert button, ordered left → right, aligned to
/// the panel's bottom-right inside the padding. Cancel buttons sit leftmost.
pub(crate) fn alert_button_layout(
    panel: Rect,
    buttons: &[AlertButton],
    measure: &dyn TextMeasure,
) -> Vec<(usize, Rect)> {
    if buttons.is_empty() {
        return Vec::new();
    }
    let order = alert_ordered_indices(buttons);
    let mut widths: Vec<(usize, f32)> = Vec::with_capacity(order.len());
    for &i in &order {
        let m = measure.measure(&TextRequest {
            text: &buttons[i].label,
            size: 11.5,
            weight: FontWeight::Medium,
            wrap: false,
            max_width: INF,
        });
        widths.push((i, (m.width + ALERT_BUTTON_PAD_X * 2.0).max(ALERT_BUTTON_MIN_W)));
    }
    let total: f32 = widths.iter().map(|(_, w)| *w).sum::<f32>()
        + ALERT_BUTTON_GAP * (widths.len().saturating_sub(1)) as f32;
    let mut x = (panel.right() - ALERT_PAD - total).max(panel.x + ALERT_PAD);
    let y = panel.bottom() - ALERT_PAD - ALERT_BUTTON_H;
    let mut out = Vec::with_capacity(widths.len());
    for (i, w) in widths {
        out.push((i, Rect::new(x, y, w, ALERT_BUTTON_H)));
        x += w + ALERT_BUTTON_GAP;
    }
    out
}

// ------------------------------------------------------------------ action sheet geometry

/// Preferred action-sheet panel width (clamped to the viewport minus 24dp per side).
pub(crate) const ACTION_SHEET_WIDTH: f32 = 360.0;
/// Inner padding of the action-sheet panel.
pub(crate) const ACTION_SHEET_PAD: f32 = 18.0;
/// Height of each stacked full-width button row.
pub(crate) const ACTION_SHEET_BUTTON_H: f32 = 40.0;
/// Gap between consecutive stacked buttons.
pub(crate) const ACTION_SHEET_BUTTON_GAP: f32 = 8.0;
/// Extra gap separating the Cancel group from the regular buttons above it.
pub(crate) const ACTION_SHEET_CANCEL_GAP: f32 = 14.0;
/// Gap between the header (title / message) and the first button.
pub(crate) const ACTION_SHEET_HEADER_GAP: f32 = 14.0;
/// Gap between the title and the secondary message.
pub(crate) const ACTION_SHEET_TITLE_GAP: f32 = 6.0;
/// Distance between the panel's bottom edge and the window bottom.
pub(crate) const ACTION_SHEET_BOTTOM_MARGIN: f32 = 20.0;

/// Draw order of action-sheet buttons (indices into the display list): non-Cancel buttons
/// in declared order first (top), then Cancel-style buttons (the separate bottom group).
pub(crate) fn action_sheet_order(buttons: &[AlertButton]) -> Vec<usize> {
    let mut out: Vec<usize> = (0..buttons.len())
        .filter(|&i| buttons[i].style != crate::element::AlertButtonStyle::Cancel)
        .collect();
    out.extend(
        (0..buttons.len())
            .filter(|&i| buttons[i].style == crate::element::AlertButtonStyle::Cancel),
    );
    out
}

/// Inner text width of an action-sheet panel `panel_w` wide.
fn action_sheet_inner_w(panel_w: f32) -> f32 {
    (panel_w - ACTION_SHEET_PAD * 2.0).max(1.0)
}

/// Height of the header block (title, optional gap + wrapped message) at the preferred
/// panel width.
pub(crate) fn action_sheet_header_height(
    measure: &dyn TextMeasure,
    options: &AlertOptions,
) -> f32 {
    let inner_w = action_sheet_inner_w(ACTION_SHEET_WIDTH);
    let title = measure.measure(&TextRequest {
        text: &options.title,
        size: alert_title_size(),
        weight: FontWeight::SemiBold,
        wrap: true,
        max_width: inner_w,
    });
    let mut h = title.height.max(20.0);
    if let Some(msg) = options.message.as_deref().filter(|m| !m.is_empty()) {
        let m = measure.measure(&TextRequest {
            text: msg,
            size: alert_message_size(),
            weight: FontWeight::Regular,
            wrap: true,
            max_width: inner_w,
        });
        h += ACTION_SHEET_TITLE_GAP + m.height.max(16.0);
    }
    h
}

/// Pure action-sheet panel size `(w, h)` for `options` (vertical stacked button list).
pub(crate) fn action_sheet_panel_size(measure: &dyn TextMeasure, options: &AlertOptions) -> (f32, f32) {
    let buttons = alert_display_buttons(options);
    let order = action_sheet_order(&buttons);
    let header = action_sheet_header_height(measure, options);
    let mut h = ACTION_SHEET_PAD + header;
    if !order.is_empty() {
        let has_cancel = buttons
            .iter()
            .any(|b| b.style == crate::element::AlertButtonStyle::Cancel);
        let has_regular = buttons
            .iter()
            .any(|b| b.style != crate::element::AlertButtonStyle::Cancel);
        let mut bh = order.len() as f32 * ACTION_SHEET_BUTTON_H
            + (order.len() - 1) as f32 * ACTION_SHEET_BUTTON_GAP;
        if has_cancel && has_regular {
            bh += ACTION_SHEET_CANCEL_GAP - ACTION_SHEET_BUTTON_GAP;
        }
        h += ACTION_SHEET_HEADER_GAP + bh;
    }
    h += ACTION_SHEET_PAD;
    (ACTION_SHEET_WIDTH, h)
}

/// `(title_rect, message_rect)` of an action sheet inside `panel` (wrapped text boxes;
/// message height is measured, `None` when no message).
pub(crate) fn action_sheet_header_rects(
    panel: Rect,
    options: &AlertOptions,
    measure: &dyn TextMeasure,
) -> (Rect, Option<Rect>) {
    let inner_x = panel.x + ACTION_SHEET_PAD;
    let inner_w = action_sheet_inner_w(panel.w);
    let title_h = measure
        .measure(&TextRequest {
            text: &options.title,
            size: alert_title_size(),
            weight: FontWeight::SemiBold,
            wrap: true,
            max_width: inner_w,
        })
        .height
        .max(20.0);
    let title = Rect::new(inner_x, panel.y + ACTION_SHEET_PAD, inner_w, title_h);
    let msg = options
        .message
        .as_deref()
        .filter(|m| !m.is_empty())
        .map(|msg| {
            let mh = measure
                .measure(&TextRequest {
                    text: msg,
                    size: alert_message_size(),
                    weight: FontWeight::Regular,
                    wrap: true,
                    max_width: inner_w,
                })
                .height
                .max(16.0);
            Rect::new(
                inner_x,
                title.bottom() + ACTION_SHEET_TITLE_GAP,
                inner_w,
                mh,
            )
        });
    (title, msg)
}

/// `(display button index, rect)` of every action-sheet button: full-width rows stacked
/// top → bottom inside the padding, non-Cancel first, Cancel group separated at the bottom.
pub(crate) fn action_sheet_button_layout(
    panel: Rect,
    options: &AlertOptions,
    measure: &dyn TextMeasure,
) -> Vec<(usize, Rect)> {
    let buttons = alert_display_buttons(options);
    let order = action_sheet_order(&buttons);
    if order.is_empty() {
        return Vec::new();
    }
    let header = action_sheet_header_height(measure, options);
    let inner_x = panel.x + ACTION_SHEET_PAD;
    let inner_w = action_sheet_inner_w(panel.w);
    let mut y = panel.y + ACTION_SHEET_PAD + header + ACTION_SHEET_HEADER_GAP;
    let mut out = Vec::with_capacity(order.len());
    let mut prev_cancel = false;
    for (k, &i) in order.iter().enumerate() {
        let is_cancel = buttons[i].style == crate::element::AlertButtonStyle::Cancel;
        if k > 0 {
            y += if is_cancel && !prev_cancel {
                ACTION_SHEET_CANCEL_GAP
            } else {
                ACTION_SHEET_BUTTON_GAP
            };
        }
        out.push((
            i,
            Rect::new(inner_x, y, inner_w, ACTION_SHEET_BUTTON_H),
        ));
        y += ACTION_SHEET_BUTTON_H;
        prev_cancel = is_cancel;
    }
    out
}

/// Runs measure + arrange over a flat node arena.
///
/// `main_len` is the number of nodes in the main tree (root + descendants); nodes beyond it
/// belong to overlay subtrees listed in `overlays`. Overlays are laid out in a second pass
/// with **no ancestor clip** (they only respect the viewport), in presentation order.
pub(crate) fn compute(
    nodes: &[Node],
    main_len: usize,
    overlays: &[OverlayRoot],
    viewport: (f32, f32),
    measure: &dyn TextMeasure,
    scrolls: &HashMap<u32, f32>,
    hscrolls: &HashMap<u32, f32>,
    shell_split: Option<f32>,
    root_env: &crate::environment::Environment,
) -> LayoutOut {
    let mut layout = Layout {
        nodes,
        measure,
        scrolls,
        hscrolls,
        shell_split,
        measure_cache: std::cell::RefCell::new(HashMap::with_capacity(nodes.len() * 2)),
        env_stack: std::cell::RefCell::new(vec![root_env.clone()]),
        out: LayoutOut {
            rects: vec![Rect::default(); nodes.len()],
            clips: vec![None; nodes.len()],
            scroll_max: vec![0.0; nodes.len()],
            hscroll_max: vec![0.0; nodes.len()],
            overlay_rects: vec![Rect::default(); overlays.len()],
            sidebar_rect: None,
        },
    };
    if nodes.is_empty() || main_len == 0 {
        return layout.out;
    }
    let (w, h) = (viewport.0.max(0.0), viewport.1.max(0.0));
    let (root_w, root_h) = layout.measure_node(0, w, h);
    let root = &nodes[0];
    let root_is_box = matches!(
        root.el.kind,
        ElementKind::Stack(_)
            | ElementKind::Grid { .. }
            | ElementKind::Wrap
            | ElementKind::CustomLayout(_)
            | ElementKind::Panel(_)
            | ElementKind::Card { .. }
            | ElementKind::Scroll
            | ElementKind::WindowShell(_)
    );
    let rw = if root_is_box && root.el.props.width.is_none() {
        w
    } else {
        root_w.min(w)
    };
    let rh = if root_is_box && root.el.props.height.is_none() {
        h
    } else {
        root_h.min(h)
    };
    let root_rect = Rect::new(0.0, 0.0, rw, rh);
    layout.arrange_node(0, root_rect, None);

    // ---- overlay pass -------------------------------------------------------------
    // Overlay content is laid out at its intrinsic size, positioned relative to the anchor
    // (or centered for sheets), and arranged with no ancestor clip. It never participates
    // in the anchor's layout, so it can overflow the anchor, its parents and their clips.
    let mut overlay_rects = Vec::with_capacity(overlays.len());
    for ov in overlays {
        let is_sheet = matches!(
            ov.kind,
            OverlayKind::Sheet { .. } | OverlayKind::Alert { .. } | OverlayKind::ActionSheet { .. }
        );
        let inset = if is_sheet { 24.0 } else { 8.0 };
        let max_w = (w - inset * 2.0).max(0.0);
        let max_h = (h - inset * 2.0).max(0.0);
        let size = match &ov.kind {
            OverlayKind::FullScreenCover { .. } => (w, h),
            OverlayKind::Menu { items, .. } => (
                menu_panel_width(measure, items).min(max_w),
                menu_panel_height(items).min(max_h),
            ),
            OverlayKind::Alert { options, .. } => {
                let (aw, ah) = alert_panel_size(measure, options);
                (aw.min(max_w), ah.min(max_h))
            }
            OverlayKind::ActionSheet { options, .. } => {
                let (aw, ah) = action_sheet_panel_size(measure, options);
                (aw.min(max_w), ah.min(max_h))
            }
            _ => match ov.root {
                Some(root) => {
                    let (nw, nh) = layout.measure_node(root, max_w, max_h);
                    (nw.min(max_w), nh.min(max_h))
                }
                None => (0.0, 0.0),
            },
        };
        let anchor = layout.out.rects.get(ov.anchor).copied().unwrap_or_default();
        let rect = overlay_place(&ov.kind, anchor, size, viewport);
        overlay_rects.push(rect);
        if let Some(root) = ov.root {
            layout.arrange_node(root, rect, None);
        }
    }
    layout.out.overlay_rects = overlay_rects;
    layout.out
}

#[cfg(test)]
mod menu_tests {
    use super::*;
    use crate::element::MenuItem;
    use glass_ui::Icon;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn plain_menu_keeps_compact_columns_and_min_width() {
        let m = FakeTextMeasure::new(0.5, 1.0);
        let items = vec![
            MenuItem::new("A to Z").selected(true),
            MenuItem::new("Z to A"),
        ];
        let cols = menu_columns(&m, &items);
        // A selected row reserves only the checkmark gutter; no icon / shortcut columns.
        assert!(approx(cols.check_w, MENU_CHECK_W));
        assert!(approx(cols.icon_w, 0.0));
        assert!(approx(cols.shortcut_w, 0.0));
        assert!(approx(cols.label_x, MENU_INSET + MENU_CHECK_W));
        assert!(approx(menu_panel_width(&m, &items), MENU_MIN_W));
        assert!(approx(menu_panel_height(&items), 12.0 + 2.0 * 32.0 + 2.0));
    }

    #[test]
    fn rich_menu_reserves_icon_and_shortcut_columns_and_separator_rows() {
        let m = FakeTextMeasure::new(0.5, 1.0);
        let items = vec![
            MenuItem::new("New").icon(Icon::Plus).selected(true).shortcut("Ctrl+N"),
            MenuItem::new("Open").icon(Icon::Folder),
            MenuItem::separator(),
            MenuItem::new("Delete").disabled(true).shortcut("Del"),
            MenuItem::new("Settings").shortcut("Ctrl+,"),
        ];
        let cols = menu_columns(&m, &items);
        assert!(approx(cols.check_w, 16.0));
        assert!(approx(cols.icon_w, 24.0));
        // "Ctrl+N" = 6 chars * 0.5 * 10.8 = 32.4
        assert!(approx(cols.shortcut_w, 32.4));
        assert!(approx(cols.shortcut_gap, 14.0));
        assert!(approx(cols.label_x, 10.0 + 16.0 + 24.0));
        // widest label "Settings" = 8 * 6.75 = 54 → pad 6 + label_x 50 + 54 + 14 + 32.4 + 10 = 166.4
        assert!(approx(menu_panel_width(&m, &items), 166.4));
        // 4 normal rows + 1 separator (9dp) + 4 gaps (2dp) + 2*6 padding = 157
        assert!(approx(menu_panel_height(&items), 157.0));
        let panel = Rect::new(20.0, 40.0, 166.4, 157.0);
        let rows = menu_row_rects(panel, &items);
        assert_eq!(rows.len(), 5);
        assert!(approx(rows[0].h, 32.0));
        assert!(approx(rows[1].y, 40.0 + 6.0 + 34.0));
        assert!(approx(rows[2].h, MENU_SEP_H));
        assert!(approx(rows[2].y, 40.0 + 6.0 + 68.0));
        assert!(approx(rows[3].y, 40.0 + 6.0 + 68.0 + 9.0 + 2.0));
        assert!(approx(rows[4].y, 40.0 + 6.0 + 68.0 + 9.0 + 2.0 + 34.0));
        assert!(approx(rows[4].bottom(), 40.0 + 157.0 - 6.0));
        assert!(approx(rows[0].w, 166.4 - 12.0));
    }
}
