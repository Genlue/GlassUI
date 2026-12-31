//! Extended SwiftUI 27 overlay & disclosure components with true `0 -> 1` opacity transitions:
//! - `GlassPopover`: anchored glass bubble with crisp pointer arrow
//! - `GlassSheet`: modal liquid glass sheet with dimmer & header/action bar
//! - `GlassAlert`: centered glass alert dialog with primary / cancel / destructive buttons
//! - `GlassTooltip`: delayed hover pill tooltip (`.help(_:)`)
//! - `GlassDisclosureGroup`: expandable chevron card/row container

use glass_core::{ColorF, Rect, ThemeConfig};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED,
};
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows_numerics::Vector2;

use crate::button::{GlassButton, GlassButtonStyle};
use crate::primitives::{
    draw_icon, draw_text, fill_rect, fill_rrect, raw_draw_text, scale_about_center, stroke_rrect,
    GlassContext, Icon,
};
use crate::text::{FontWeight, Text};

/// Minimum clamped animation progress at which content-closure hosts invoke their content.
///
/// [`GlassPopover::draw_with_content`], [`GlassSheet::draw_with`] /
/// [`GlassSheet::draw_options`] and [`GlassDisclosureGroup::draw_with`] paint their whole
/// shell first, end their Direct2D session, and only then call the content closure (with no
/// active D2D session and no clip). To keep arbitrary glass children from being composed at
/// a partially scaled / translated / clipped reveal position, the closure is only invoked
/// once the reveal has effectively finished (`progress >= CONTENT_REVEAL_THRESHOLD`). The
/// container, its header and the returned frame geometry still animate before that point.
pub const CONTENT_REVEAL_THRESHOLD: f32 = 0.995;

/// Returns `true` once a reveal progress is close enough to fully open / expanded to compose
/// caller-drawn content. Values below the threshold skip the content closure entirely.
#[inline]
fn content_ready(progress: f32) -> bool {
    progress >= CONTENT_REVEAL_THRESHOLD
}

/// Invokes `content` only when the reveal is effectively complete and returns its value.
/// Kept free of engine access so the gating rule is unit-testable without a GPU.
#[inline]
fn with_revealed_content<T>(progress: f32, content: impl FnOnce() -> T) -> Option<T> {
    if content_ready(progress) {
        Some(content())
    } else {
        None
    }
}

/// Preferred placement of a popover panel relative to its anchor.
///
/// Used by [`GlassPopover::draw_with_content_placed`]. Legacy [`GlassPopover::draw`] /
/// [`GlassPopover::draw_with_content`] keep their original behavior, which corresponds to
/// [`PopoverPlacement::Above`] with their historic unclamped geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverPlacement {
    /// Place the panel above the anchor; the panel is clamped into `bounds` when there is
    /// not enough room.
    #[default]
    Above,
    /// Place the panel below the anchor; the panel is clamped into `bounds` when there is
    /// not enough room.
    Below,
    /// Place the panel above when it fits there; flip below only when it does not fit above
    /// and the space below the anchor is larger than the space above it. Never flips while
    /// above still fits.
    Auto,
}

/// Gap in dp between the anchor and the panel edge (the pointer arrow lives inside it).
const POPOVER_ANCHOR_GAP_DP: f32 = 12.0;
/// Vertical slide-in offset in dp applied while the reveal animates from 0 to 1.
const POPOVER_SLIDE_IN_DP: f32 = 6.0;
/// Progress at or below which a popover is treated as invisible.
const POPOVER_VISIBILITY_EPSILON: f32 = 0.004;
/// Half width of the pointer triangle's base in dp.
const POPOVER_ARROW_HALF_BASE_DP: f32 = 7.0;
/// Length of the pointer triangle in dp.
const POPOVER_ARROW_LENGTH_DP: f32 = 7.5;
/// Minimum distance in dp between the pointer arrow and the panel's left/right edge.
const POPOVER_ARROW_EDGE_INSET_DP: f32 = 18.0;

/// Geometry returned by [`GlassPopover::draw_with_content`] and
/// [`GlassPopover::draw_with_content_placed`].
///
/// All rects use the same window/surface coordinates as the `anchor` argument and describe
/// the currently drawn animation frame (the panel is scaled slightly while settling).
/// The pointer triangle hangs 7.5 dp below `panel` and is not included in that rect.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PopoverFrame {
    /// Drawn glass panel (excluding the pointer arrow). Unlike legacy `draw`, which
    /// returns the unscaled layout rect, this is the current animated rect and matches the
    /// frame's other rects.
    pub panel: Rect,
    /// Inner rect handed to the content closure. When the title is empty this is the whole
    /// panel body (same horizontal padding, 14 dp top/bottom).
    pub content: Rect,
    /// Title strip; `Rect::default()` when the title is empty or whitespace-only.
    pub title: Rect,
    /// `true` once this frame's clamped progress reached [`CONTENT_REVEAL_THRESHOLD`]
    /// (`0.995`), i.e. the same condition under which the content closure was invoked.
    /// Frames below the threshold still carry the current shell geometry with this `false`;
    /// the default (hidden) frame is `false` as well.
    pub content_ready: bool,
}

/// Builds the animated frame (scaled panel, title strip and content inset) from an unscaled
/// layout rect. Shared by the legacy and placed geometry paths so both derive identical
/// title/content insets from the actually drawn panel.
fn popover_frame_from_layout(layout: Rect, has_title: bool, p: f32) -> PopoverFrame {
    let panel = scale_about_center(layout, 0.96 + 0.04 * p);
    let (title, content) = if has_title {
        (
            Rect::new(panel.x + 16.0, panel.y + 12.0, panel.w - 32.0, 20.0),
            Rect::new(
                panel.x + 16.0,
                panel.y + 34.0,
                panel.w - 32.0,
                (panel.h - 46.0).max(16.0),
            ),
        )
    } else {
        (
            Rect::default(),
            Rect::new(
                panel.x + 16.0,
                panel.y + 14.0,
                panel.w - 32.0,
                (panel.h - 28.0).max(16.0),
            ),
        )
    };
    PopoverFrame {
        panel,
        content,
        title,
        content_ready: content_ready(p),
    }
}

/// Pure popover geometry: `(unscaled_layout_rect, drawn_frame)`.
fn popover_geometry(
    anchor: Rect,
    width: f32,
    height: f32,
    has_title: bool,
    p: f32,
) -> (Rect, PopoverFrame) {
    let base = Rect::new(
        (anchor.center_x() - width * 0.5).max(anchor.x - 4.0),
        anchor.y - height - 12.0 + (1.0 - p) * 6.0,
        width,
        height,
    );
    (base, popover_frame_from_layout(base, has_title, p))
}

/// Clamps one axis of a popover so a `size`-long span stays inside `min..=max`.
/// When the bounds are smaller than the span the panel is pinned to `min`.
fn clamp_popover_axis(pos: f32, size: f32, min: f32, max: f32) -> f32 {
    let hi = (max - size).max(min);
    if pos < min {
        min
    } else if pos > hi {
        hi
    } else {
        pos
    }
}

/// Pure placement geometry for [`GlassPopover::draw_with_content_placed`].
///
/// Chooses the resolved direction (`Above` or `Below`, never `Auto`) and the unscaled panel
/// layout rect for the given animation progress:
/// - `Above`: horizontally centred on the anchor at `anchor.y - height - 12` (plus the
///   slide-in offset while `p < 1`).
/// - `Below`: horizontally centred on the anchor at `anchor.bottom() + 12` (minus the
///   slide-in offset while `p < 1`).
/// - `Auto`: stays `Above` when `height + 12` fits above the anchor; otherwise flips
///   `Below` only when the space below the anchor is larger than the space above it.
/// - The result is then clamped into `bounds` on both axes. A panel larger than its bounds
///   on an axis is pinned to the bounds' left/top edge; its size is never changed.
///
/// Returns `(layout_rect, resolved_placement)`.
fn choose_popover_rect(
    anchor: Rect,
    width: f32,
    height: f32,
    bounds: Rect,
    placement: PopoverPlacement,
    anim_progress: f32,
) -> (Rect, PopoverPlacement) {
    let width = width.max(0.0);
    let height = height.max(0.0);
    let p = anim_progress.clamp(0.0, 1.0);
    let space_above = anchor.y - bounds.y;
    let space_below = bounds.bottom() - anchor.bottom();
    let needed_above = height + POPOVER_ANCHOR_GAP_DP;
    let resolved = match placement {
        PopoverPlacement::Above => PopoverPlacement::Above,
        PopoverPlacement::Below => PopoverPlacement::Below,
        PopoverPlacement::Auto => {
            if space_above < needed_above && space_below > space_above {
                PopoverPlacement::Below
            } else {
                PopoverPlacement::Above
            }
        }
    };
    let slide = (1.0 - p) * POPOVER_SLIDE_IN_DP;
    let desired_y = match resolved {
        PopoverPlacement::Below => anchor.bottom() + POPOVER_ANCHOR_GAP_DP - slide,
        _ => anchor.y - height - POPOVER_ANCHOR_GAP_DP + slide,
    };
    let x = clamp_popover_axis(
        anchor.center_x() - width * 0.5,
        width,
        bounds.x,
        bounds.right(),
    );
    let y = clamp_popover_axis(desired_y, height, bounds.y, bounds.bottom());
    (Rect::new(x, y, width, height), resolved)
}

/// Pure placed geometry: `(unscaled_layout_rect, resolved_placement, drawn_frame)`.
fn placed_popover_geometry(
    anchor: Rect,
    width: f32,
    height: f32,
    bounds: Rect,
    placement: PopoverPlacement,
    has_title: bool,
    anim_progress: f32,
) -> (Rect, PopoverPlacement, PopoverFrame) {
    let p = anim_progress.clamp(0.0, 1.0);
    let (layout, resolved) = choose_popover_rect(anchor, width, height, bounds, placement, p);
    let frame = popover_frame_from_layout(layout, has_title, p);
    (layout, resolved, frame)
}

/// Pointer triangle geometry in surface coordinates. `base_y` is the edge attached to the
/// panel and `tip_y` is the free apex pointing at the anchor.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PopoverArrow {
    x: f32,
    base_y: f32,
    tip_y: f32,
}

/// Computes the pointer triangle for `panel` in the given direction.
///
/// When the panel sits `Above` the anchor the arrow hangs from the panel's bottom edge and
/// points down (`tip_y > base_y`). When the panel sits `Below` the anchor the arrow sits on
/// the panel's top edge and points up (`tip_y < base_y`) toward the anchor above it.
/// Horizontally it follows the anchor centre but stays at least 18 dp inside the panel
/// edges; panels narrower than 36 dp centre the arrow instead of clamping to an invalid
/// range. `Auto` is treated like `Above` (callers pass the resolved direction).
fn popover_arrow(anchor: Rect, panel: Rect, placement: PopoverPlacement) -> PopoverArrow {
    let x = if panel.w >= POPOVER_ARROW_EDGE_INSET_DP * 2.0 {
        anchor.center_x().clamp(
            panel.x + POPOVER_ARROW_EDGE_INSET_DP,
            panel.right() - POPOVER_ARROW_EDGE_INSET_DP,
        )
    } else {
        panel.center_x()
    };
    let arrow_on_top = placement == PopoverPlacement::Below;
    let base_y = if arrow_on_top {
        panel.y + 0.5
    } else {
        panel.bottom() - 0.5
    };
    let tip_y = if arrow_on_top {
        base_y - POPOVER_ARROW_LENGTH_DP
    } else {
        base_y + POPOVER_ARROW_LENGTH_DP
    };
    PopoverArrow { x, base_y, tip_y }
}

/// Pure popover frame for an animation progress: empty at / below the visibility epsilon
/// (`0.004`), otherwise the geometry of the current animation frame. Whether the content
/// closure is invoked (full reveal) never changes the returned frame.
fn popover_frame_at(
    anchor: Rect,
    width: f32,
    height: f32,
    has_title: bool,
    anim_progress: f32,
) -> PopoverFrame {
    let p = anim_progress.clamp(0.0, 1.0);
    if p <= 0.004 {
        return PopoverFrame::default();
    }
    popover_geometry(anchor, width, height, has_title, p).1
}

/// Draws the popover glass surface (blur + material + tint). Must be called with no active
/// Direct2D session; the caller resolves the `Popover` role context first.
fn draw_popover_surface(
    engine: &GlassEngine,
    ctx: &GlassContext<'_>,
    frame: &PopoverFrame,
    p: f32,
) {
    let pop_glass = ctx
        .theme
        .glass_for_role(glass_core::GlassSurfaceRole::Popover, ctx.is_dark);
    let pop_rad = ctx
        .theme
        .corner_radius_for(glass_core::GlassSurfaceRole::Popover)
        .max(0.0);
    engine.draw_glass_dp_alpha(
        ctx.overlay_backdrop,
        frame.panel,
        pop_rad,
        &pop_glass,
        ctx.is_dark,
        ctx.appears_active,
        true,
        (0.0, 0.0),
        None,
        p,
    );
}

/// Paints the pointer arrow and optional title strip into the caller's active Direct2D
/// session. The caller owns the opacity layer (and, for the legacy text path, the clip).
fn paint_popover_chrome(
    engine: &GlassEngine,
    ctx: &GlassContext<'_>,
    anchor: Rect,
    frame: &PopoverFrame,
    title: &str,
    has_title: bool,
    placement: PopoverPlacement,
) {
    let r = frame.panel;
    // Pointer triangle: hangs below the panel and points down when the panel is Above the
    // anchor; sits on top of the panel and points up when the panel was flipped Below.
    let arrow = popover_arrow(anchor, r, placement);
    if let Ok(geo) = unsafe { engine.d2d_factory.CreatePathGeometry() } {
        if let Ok(sink) = unsafe { geo.Open() } {
            unsafe {
                sink.BeginFigure(
                    Vector2 {
                        X: arrow.x - POPOVER_ARROW_HALF_BASE_DP,
                        Y: arrow.base_y,
                    },
                    D2D1_FIGURE_BEGIN_FILLED,
                );
                sink.AddLine(Vector2 {
                    X: arrow.x,
                    Y: arrow.tip_y,
                });
                sink.AddLine(Vector2 {
                    X: arrow.x + POPOVER_ARROW_HALF_BASE_DP,
                    Y: arrow.base_y,
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
            }
        }
        let arrow_col = ctx
            .theme
            .resolve_role(glass_core::GlassSurfaceRole::Popover, ctx.is_dark)
            .tint_color;
        if let Ok(ab) = engine.brush(arrow_col) {
            unsafe { engine.d2d_dc.FillGeometry(&geo, &ab, None) };
        }
        if let Ok(bb) = engine.brush(ctx.card_border()) {
            unsafe { engine.d2d_dc.DrawGeometry(&geo, &bb, 0.8, None) };
        }
    }

    if has_title {
        draw_text(
            engine,
            title,
            frame.title,
            12.5,
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
}

pub struct GlassPopover;

impl GlassPopover {
    /// Shared Direct2D content renderer for OS-level floating `SmoothGlassPopup`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_raw(
        dc: &ID2D1DeviceContext,
        dwrite: &IDWriteFactory,
        r: Rect,
        title: &str,
        body: &str,
        theme: &ThemeConfig,
        is_dark: bool,
    ) {
        raw_draw_text(
            dc,
            dwrite,
            title,
            Rect::new(r.x + 16.0, r.y + 12.0, r.w - 32.0, 20.0),
            12.5,
            DWRITE_FONT_WEIGHT_BOLD,
            theme.text_primary(is_dark),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );
        let body_fmt = unsafe {
            dwrite.CreateTextFormat(
                &windows::core::HSTRING::from("Microsoft YaHei UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STYLE_NORMAL,
                windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH_NORMAL,
                11.0,
                &windows::core::HSTRING::from("zh-CN"),
            )
        };
        if let (Ok(fmt), Some(b)) = (
            body_fmt,
            crate::primitives::raw_brush(dc, theme.text_secondary(is_dark)),
        ) {
            let ws = windows::core::HSTRING::from(body);
            unsafe {
                let _ = fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR);
                let _ = fmt.SetWordWrapping(
                    windows::Win32::Graphics::DirectWrite::DWRITE_WORD_WRAPPING_WRAP,
                );
                dc.DrawText(
                    &ws,
                    &fmt,
                    &crate::primitives::d2d_rect(Rect::new(
                        r.x + 16.0,
                        r.y + 34.0,
                        r.w - 32.0,
                        (r.h - 46.0).max(16.0),
                    )),
                    &b,
                    windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_CLIP
                        | windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                    windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
                );
            }
        }
    }

    /// Renders an anchored glass popover bubble above `anchor` with a subtle triangle pointer.
    /// Matches SwiftUI 27 `.popover`: smooth fade from `alpha = 0` with gentle `0.96 -> 1.0` settle.
    ///
    /// Legacy text-title/text-body entry point. Returns the unscaled layout rect for hit
    /// testing (unchanged behavior). The body text keeps its original rendering contract:
    /// `draw_text` runs in an active D2D session, inside the popover opacity layer and the
    /// panel clip, so it fades/scales with the shell. For caller-drawn content use
    /// [`GlassPopover::draw_with_content`].
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        width: f32,
        height: f32,
        title: &str,
        body: &str,
        anim_progress: f32,
    ) -> Rect {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return Rect::default();
        }
        let (layout, _frame) = Self::draw_shell_legacy(
            engine,
            ctx,
            anchor,
            width,
            height,
            title,
            p,
            |engine, ctx, area| {
                draw_text(
                    engine,
                    body,
                    area,
                    11.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    ctx.txt_secondary(),
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
                    true,
                );
            },
        );
        layout
    }

    /// Content-closure host for an anchored glass popover (SwiftUI `.popover { content }`).
    ///
    /// Resolves the `Popover` surface role (blur, material, tint) exactly like
    /// [`GlassPopover::draw`], paints the glass panel, pointer arrow and optional title in
    /// its own Direct2D session (with its own opacity layer), pops that layer and ends the
    /// session. Only then is `content` invoked — with **no active Direct2D session and no
    /// clip** — so it can call any standard `glass-ui` control directly (including
    /// `GlassPicker`, `SegmentedState::draw`, `GlassStepper`, or buttons that need the
    /// auto-contrast offscreen mask). Raw D2D work such as `Text::draw`, `GlassBadge::draw`,
    /// `draw_text` or `fill_rect` must open its own `engine.begin_d2d(None, None)` /
    /// `engine.end_d2d()` pair inside the closure; standard glass controls must stay
    /// outside that pair.
    ///
    /// Because the shell's opacity layer no longer fades or clips the closure's output,
    /// `content` is only called once the clamped progress reaches
    /// [`CONTENT_REVEAL_THRESHOLD`] (`0.995`). While the popover is still fading/scaling in
    /// or out, the shell animates alone and the content is not composed at a scaled or
    /// clipped position. Use [`GlassPopover::draw`] for plain text bodies, which keeps its
    /// legacy active-D2D, opacity-layered and clipped rendering.
    ///
    /// `title` is optional: an empty (or whitespace-only) title hides the title strip and
    /// lets the content rect use the full panel body. Returns the drawn geometry of the
    /// current animation frame so hosts can hit-test without recomputing layout: the
    /// default (zero-rect) frame at `anim_progress <= 0.004`, otherwise the frame's geometry
    /// even while the content closure is still being withheld.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_with_content<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        width: f32,
        height: f32,
        title: &str,
        anim_progress: f32,
        content: F,
    ) -> PopoverFrame
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return PopoverFrame::default();
        }
        let has_title = !title.trim().is_empty();
        let frame = popover_frame_at(anchor, width, height, has_title, p);
        // Resolve the Popover role (blur + material + backdrop) inside the component.
        let ctx = &ctx.overlay(engine, glass_core::GlassSurfaceRole::Popover);
        draw_popover_surface(engine, ctx, &frame, p);
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        paint_popover_chrome(
            engine,
            ctx,
            anchor,
            &frame,
            title,
            has_title,
            PopoverPlacement::Above,
        );
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        // The shell is complete and no D2D session is active: compose caller content now.
        with_revealed_content(p, || {
            debug_assert!(
                engine.active_d2d_layer().is_none(),
                "GlassPopover::draw_with_content must invoke its content closure without an active Direct2D session"
            );
            content(engine, ctx, frame.content);
        });
        frame
    }

    /// Content-closure host with explicit placement and bounds avoidance, for popovers that
    /// must stay inside a caller-supplied region (window work area, viewport, monitor,
    /// floating panel, ...). General purpose: it makes no window or layout assumptions.
    ///
    /// # Placement
    /// - [`PopoverPlacement::Above`] / [`PopoverPlacement::Below`]: fixed direction. The
    ///   panel is centred horizontally on the anchor and separated from it by 12 dp, then
    ///   clamped into `bounds` on both axes.
    /// - [`PopoverPlacement::Auto`]: stays above while `height + 12 dp` fits between the
    ///   anchor's top edge and `bounds.y`; otherwise it flips below only when the space
    ///   below the anchor (down to `bounds.bottom()`) is larger than the space above it.
    ///   A popover that fits above never flips merely because below has more room.
    /// - When `bounds` is smaller than the panel on an axis, the panel is pinned to the
    ///   bounds' left/top edge there; the requested panel size is never changed.
    ///
    /// # Pointer arrow
    /// The arrow follows the resolved direction. When the panel sits above the anchor, the
    /// pointer is a downward triangle attached to the panel's bottom edge; when the panel
    /// was flipped below the anchor, it is an upward triangle attached to the panel's top
    /// edge (tip toward the anchor). Its horizontal position follows the anchor centre,
    /// clamped to stay 18 dp inside the panel's left/right edges.
    ///
    /// # Content semantics
    /// Identical to [`GlassPopover::draw_with_content`]: the shell (material, pointer,
    /// title, opacity layer) is fully painted first and its Direct2D session ends before
    /// `content` runs. `content` is invoked with **no active Direct2D session and no
    /// clip**, and only once the clamped `anim_progress` reaches
    /// [`CONTENT_REVEAL_THRESHOLD`] (`0.995`). Standard `glass-ui` controls can be called
    /// directly inside the closure; raw Direct2D work (`draw_text`, `fill_rect`,
    /// `Text::draw`, ...) must open its own `engine.begin_d2d(None, None)` /
    /// `engine.end_d2d()` pair.
    ///
    /// Returns the [`PopoverFrame`] of the panel that was actually drawn (placed, animated
    /// and clamped): the default zero frame at `anim_progress <= 0.004`, otherwise the
    /// current frame geometry even while the content closure is still withheld. Hit-test
    /// against `frame.panel` / `frame.content`; the pointer arrow is not part of `panel`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_with_content_placed<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        width: f32,
        height: f32,
        title: &str,
        anim_progress: f32,
        bounds: Rect,
        placement: PopoverPlacement,
        content: F,
    ) -> PopoverFrame
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= POPOVER_VISIBILITY_EPSILON {
            return PopoverFrame::default();
        }
        let has_title = !title.trim().is_empty();
        let (_layout, resolved, frame) =
            placed_popover_geometry(anchor, width, height, bounds, placement, has_title, p);
        // Resolve the Popover role (blur + material + backdrop) inside the component.
        let ctx = &ctx.overlay(engine, glass_core::GlassSurfaceRole::Popover);
        draw_popover_surface(engine, ctx, &frame, p);
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        paint_popover_chrome(engine, ctx, anchor, &frame, title, has_title, resolved);
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        // The shell is complete and no D2D session is active: compose caller content now.
        with_revealed_content(p, || {
            debug_assert!(
                engine.active_d2d_layer().is_none(),
                "GlassPopover::draw_with_content_placed must invoke its content closure without an active Direct2D session"
            );
            content(engine, ctx, frame.content);
        });
        frame
    }

    /// Legacy shell renderer used only by the text-body [`GlassPopover::draw`] entry point.
    /// It deliberately keeps the old contract: `content` (plain `draw_text`) runs inside the
    /// active D2D session, the pushed opacity layer and the panel clip. New caller-drawn
    /// content must use the post-session path in [`GlassPopover::draw_with_content`].
    #[allow(clippy::too_many_arguments)]
    fn draw_shell_legacy<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        width: f32,
        height: f32,
        title: &str,
        p: f32,
        content: F,
    ) -> (Rect, PopoverFrame)
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        // The legacy text entry always reserves the title strip, even for an empty title.
        let has_title = true;
        let (base, frame) = popover_geometry(anchor, width, height, has_title, p);
        let r = frame.panel;
        // Resolve the Popover role (blur + material + backdrop) inside the component.
        let ctx = &ctx.overlay(engine, glass_core::GlassSurfaceRole::Popover);
        draw_popover_surface(engine, ctx, &frame, p);
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        paint_popover_chrome(
            engine,
            ctx,
            anchor,
            &frame,
            title,
            has_title,
            PopoverPlacement::Above,
        );
        let clip = crate::primitives::d2d_rect(r.inset(1.0));
        unsafe {
            engine.d2d_dc.PushAxisAlignedClip(
                &clip,
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED,
            );
        }
        content(engine, ctx, frame.content);
        unsafe {
            engine.d2d_dc.PopAxisAlignedClip();
        }
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        (base, frame)
    }
}

/// Opacity multiplier applied to a disabled sheet action (still drawn, but dimmed).
const SHEET_DISABLED_ACTION_ALPHA: f32 = 0.42;

/// Action-bar configuration and copy for [`GlassSheet::draw_options`].
///
/// `SheetOptions::new(title, subtitle, width, height)` starts from the same defaults as
/// legacy `GlassSheet::draw_with` ("取消" / "完成", both enabled, actions visible).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetOptions<'a> {
    pub title: &'a str,
    pub subtitle: &'a str,
    /// Sheet width in dp.
    pub width: f32,
    /// Sheet height in dp.
    pub height: f32,
    /// Label of the secondary (left, bordered) action.
    pub cancel_label: &'a str,
    /// Label of the primary (right, prominent, check icon) action.
    pub confirm_label: &'a str,
    pub cancel_enabled: bool,
    pub confirm_enabled: bool,
    /// When `false` the action bar is hidden, `cancel`/`confirm` are empty rects, and the
    /// content card expands into the reclaimed space.
    pub show_actions: bool,
}

impl<'a> SheetOptions<'a> {
    /// Creates sheet options with the legacy labels and both actions enabled.
    pub const fn new(title: &'a str, subtitle: &'a str, width: f32, height: f32) -> Self {
        Self {
            title,
            subtitle,
            width,
            height,
            cancel_label: "取消",
            confirm_label: "完成",
            cancel_enabled: true,
            confirm_enabled: true,
            show_actions: true,
        }
    }

    /// Secondary action label (default `"取消"`).
    pub const fn cancel_label(mut self, label: &'a str) -> Self {
        self.cancel_label = label;
        self
    }

    /// Primary action label (default `"完成"`).
    pub const fn confirm_label(mut self, label: &'a str) -> Self {
        self.confirm_label = label;
        self
    }

    /// Disables the secondary action: it renders dimmed and hosts must not click it.
    pub const fn cancel_enabled(mut self, enabled: bool) -> Self {
        self.cancel_enabled = enabled;
        self
    }

    /// Disables the primary action: it renders dimmed and hosts must not click it.
    pub const fn confirm_enabled(mut self, enabled: bool) -> Self {
        self.confirm_enabled = enabled;
        self
    }

    /// Shows or hides the whole action bar (the content card expands when hidden).
    pub const fn show_actions(mut self, show: bool) -> Self {
        self.show_actions = show;
        self
    }
}

impl<'a> Default for SheetOptions<'a> {
    fn default() -> Self {
        Self::new("", "", 440.0, 260.0)
    }
}

/// Geometry and action state returned by [`GlassSheet::draw_options`].
///
/// Rects are in window/surface coordinates for the currently drawn animation frame (the
/// sheet scales slightly while settling, matching the button rects returned by `draw_with`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SheetFrame {
    /// Secondary action rect. `Rect::default()` when the action bar is hidden or the sheet
    /// is fully dismissed.
    pub cancel: Rect,
    /// Primary action rect. `Rect::default()` when the action bar is hidden or the sheet
    /// is fully dismissed.
    pub confirm: Rect,
    /// Drawn glass sheet panel.
    pub sheet: Rect,
    /// Inner content rect handed to the content closure (already inset inside the card).
    pub content: Rect,
    /// `false` when the cancel action is hidden or disabled; hosts must ignore clicks then.
    pub cancel_enabled: bool,
    /// `false` when the confirm action is hidden or disabled; hosts must ignore clicks then.
    pub confirm_enabled: bool,
    /// `true` once this frame's clamped progress reached [`CONTENT_REVEAL_THRESHOLD`]
    /// (`0.995`), i.e. the same condition under which the content closure was invoked.
    /// Frames below the threshold still carry the current shell geometry with this `false`;
    /// the default (hidden) frame is `false` as well.
    pub content_ready: bool,
}

/// Pure sheet geometry for the current clamped animation progress.
fn sheet_geometry(win_w: f32, win_h: f32, options: &SheetOptions<'_>, p: f32) -> SheetFrame {
    if p <= 0.004 {
        return SheetFrame::default();
    }
    let base = Rect::new(
        (win_w - options.width) * 0.5,
        (win_h - options.height) * 0.5 + (1.0 - p) * 24.0,
        options.width,
        options.height,
    );
    let r = scale_about_center(base, 0.98 + 0.02 * p);
    // With the action bar visible the content card stops 68 dp above the sheet bottom;
    // without it the card keeps only the regular 22 dp bottom inset.
    let bottom_reserved = if options.show_actions { 68.0 } else { 22.0 };
    let inner = Rect::new(
        r.x + 22.0,
        r.y + 86.0,
        r.w - 44.0,
        (r.h - 86.0 - bottom_reserved).max(40.0),
    );
    let content = inner.inset(14.0);
    let (cancel, confirm) = if options.show_actions {
        (
            Rect::new(r.right() - 196.0, r.bottom() - 52.0, 82.0, 32.0),
            Rect::new(r.right() - 104.0, r.bottom() - 52.0, 82.0, 32.0),
        )
    } else {
        (Rect::default(), Rect::default())
    };
    SheetFrame {
        cancel,
        confirm,
        sheet: r,
        content,
        cancel_enabled: options.show_actions && options.cancel_enabled,
        confirm_enabled: options.show_actions && options.confirm_enabled,
        content_ready: content_ready(p),
    }
}

/// Paints the modal dimmer and the sheet glass surface. Opens and closes its own Direct2D
/// session for the dimmer; must be called with no other Direct2D session active.
fn draw_sheet_surface(
    engine: &GlassEngine,
    ctx: &GlassContext<'_>,
    win_w: f32,
    win_h: f32,
    frame: &SheetFrame,
    p: f32,
) {
    engine.begin_d2d(None, None);
    fill_rect(
        engine,
        Rect::new(0.0, 0.0, win_w, win_h),
        ColorF::rgba(0.0, 0.0, 0.0, (if ctx.is_dark { 0.42 } else { 0.18 }) * p),
    );
    engine.end_d2d();

    let modal_glass = ctx
        .theme
        .glass_for_role(glass_core::GlassSurfaceRole::Modal, ctx.is_dark);
    let modal_rad = ctx
        .theme
        .corner_radius_for(glass_core::GlassSurfaceRole::Modal)
        .max(0.0);
    engine.draw_glass_dp_alpha(
        ctx.overlay_backdrop,
        frame.sheet,
        modal_rad,
        &modal_glass,
        ctx.is_dark,
        ctx.appears_active,
        true,
        (0.0, 0.0),
        None,
        p,
    );
}

/// Paints the sheet title, subtitle, separator and readable inner card. The caller must have
/// an active Direct2D session with its opacity layer already pushed.
fn paint_sheet_chrome(
    engine: &GlassEngine,
    ctx: &GlassContext<'_>,
    options: &SheetOptions<'_>,
    frame: &SheetFrame,
) {
    let r = frame.sheet;
    let inner = frame.content.inset(-14.0);
    draw_text(
        engine,
        options.title,
        Rect::new(r.x + 24.0, r.y + 20.0, r.w - 84.0, 24.0),
        16.0,
        DWRITE_FONT_WEIGHT_BOLD,
        ctx.txt_primary(),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    draw_text(
        engine,
        options.subtitle,
        Rect::new(r.x + 24.0, r.y + 45.0, r.w - 84.0, 18.0),
        11.5,
        DWRITE_FONT_WEIGHT_NORMAL,
        ctx.txt_secondary(),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    fill_rect(
        engine,
        Rect::new(r.x + 20.0, r.y + 72.0, r.w - 40.0, 1.0),
        ctx.separator(),
    );

    fill_rrect(
        engine,
        inner,
        12.0,
        ctx.card_bg()
            .with_alpha(if ctx.is_dark { 0.78 } else { 0.88 }),
    );
    stroke_rrect(engine, inner, 12.0, ctx.card_border(), 1.0);
}

/// Draws the sheet action bar. Called only after the shell session has ended (and, for the
/// content host, after the content closure has returned); each button performs its own glass
/// composition / Direct2D work.
fn draw_sheet_actions(
    engine: &GlassEngine,
    ctx: &GlassContext<'_>,
    options: &SheetOptions<'_>,
    frame: &SheetFrame,
    p: f32,
) {
    if !options.show_actions {
        return;
    }
    let cancel_opacity = if options.cancel_enabled {
        p
    } else {
        p * SHEET_DISABLED_ACTION_ALPHA
    };
    let confirm_opacity = if options.confirm_enabled {
        p
    } else {
        p * SHEET_DISABLED_ACTION_ALPHA
    };
    GlassButton::draw_alpha(
        engine,
        ctx,
        frame.cancel,
        options.cancel_label,
        None,
        GlassButtonStyle::Bordered,
        1.0,
        false,
        cancel_opacity,
    );
    GlassButton::draw_alpha(
        engine,
        ctx,
        frame.confirm,
        options.confirm_label,
        Some(Icon::Check),
        GlassButtonStyle::Prominent,
        1.0,
        false,
        confirm_opacity,
    );
}

pub struct GlassSheet;

impl GlassSheet {
    /// Renders a centered SwiftUI 27 modal `.sheet` over a soft dimmed scrim.
    ///
    /// Legacy text-body overload. Keeps the original rendering contract: the body text is
    /// drawn with `draw_text` inside the sheet's active Direct2D session, opacity layer and
    /// content-card clip, then the default action buttons are drawn. Returns
    /// `(cancel_btn_rect, confirm_btn_rect)`. Use [`GlassSheet::draw_with`] or
    /// [`GlassSheet::draw_options`] for arbitrary controls / composable content.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        win_w: f32,
        win_h: f32,
        sheet_w: f32,
        sheet_h: f32,
        title: &str,
        subtitle: &str,
        body: &str,
        anim_progress: f32,
    ) -> (Rect, Rect) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return (Rect::default(), Rect::default());
        }
        let options = SheetOptions::new(title, subtitle, sheet_w, sheet_h);
        let frame = sheet_geometry(win_w, win_h, &options, p);
        let inner = frame.content.inset(-14.0);
        let ctx = &ctx.overlay(engine, glass_core::GlassSurfaceRole::Modal);
        draw_sheet_surface(engine, ctx, win_w, win_h, &frame, p);
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        paint_sheet_chrome(engine, ctx, &options, &frame);
        // Legacy path: raw body text stays inside the active D2D session and card clip.
        let clip = crate::primitives::d2d_rect(inner.inset(1.0));
        unsafe {
            engine.d2d_dc.PushAxisAlignedClip(
                &clip,
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED,
            );
        }
        draw_text(
            engine,
            body,
            frame.content,
            12.0,
            DWRITE_FONT_WEIGHT_NORMAL,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
            true,
        );
        unsafe {
            engine.d2d_dc.PopAxisAlignedClip();
        }
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        draw_sheet_actions(engine, ctx, &options, &frame, p);
        (frame.cancel, frame.confirm)
    }

    /// Sheet container with caller-provided content and the default action bar
    /// (SwiftUI `.sheet { content }`).
    ///
    /// The sheet's dimmer, glass surface, title/subtitle, separator and inner card are
    /// painted first in its own Direct2D session (with its own opacity layer), which is ended
    /// before the content closure runs. `content` receives the inner content rect with **no
    /// active Direct2D session and no clip**, so it may call any standard `glass-ui` control
    /// directly (including `GlassPicker`, `SegmentedState::draw`, `GlassStepper`, or buttons
    /// that need the auto-contrast offscreen mask), or open its own
    /// `engine.begin_d2d(None, None)` / `engine.end_d2d()` pair around raw D2D work such as
    /// `Text::draw`, `GlassBadge::draw`, `draw_text` or `fill_rect`. Standard glass controls
    /// must stay outside that pair.
    ///
    /// Because the shell's opacity layer and card clip no longer cover the closure's output,
    /// `content` is only called once the clamped progress reaches
    /// [`CONTENT_REVEAL_THRESHOLD`] (`0.995`). While the sheet is still fading/scaling in or
    /// out the shell and action buttons animate alone; the frame geometry is still returned,
    /// but content is never composed at a partially scaled position. Use [`GlassSheet::draw`]
    /// for a plain text body, which keeps the legacy active-D2D, opacity-layered and clipped
    /// text path.
    ///
    /// Returns `(cancel_btn_rect, confirm_btn_rect)`. Equivalent to
    /// `draw_options` with `SheetOptions::new(title, subtitle, sheet_w, sheet_h)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_with<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        win_w: f32,
        win_h: f32,
        sheet_w: f32,
        sheet_h: f32,
        title: &str,
        subtitle: &str,
        anim_progress: f32,
        content: F,
    ) -> (Rect, Rect)
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        let options = SheetOptions::new(title, subtitle, sheet_w, sheet_h);
        let frame = Self::draw_options(engine, ctx, win_w, win_h, options, anim_progress, content);
        (frame.cancel, frame.confirm)
    }

    /// Options-driven sheet host: custom action labels, disabled actions, a hidden action
    /// bar, and an explicit size. The title/subtitle, inner readable card, modal dimmer and
    /// `Modal` role overlay/blur behave exactly like [`GlassSheet::draw_with`].
    ///
    /// `content` runs after the dimmer, glass surface, title/subtitle, separator and inner
    /// card have been painted and that Direct2D session has ended — with **no active Direct2D
    /// session and no clip** — and only once the clamped progress reaches
    /// [`CONTENT_REVEAL_THRESHOLD`] (`0.995`). It receives the inner content rect: call
    /// standard glass controls directly, and wrap raw `Text::draw` / `draw_text` / `fill_rect`
    /// work in its own `engine.begin_d2d(None, None)` / `engine.end_d2d()` pair. The action
    /// bar is drawn after `content` returns. Disabled actions are still drawn (dimmed); the
    /// returned [`SheetFrame`] carries the rects plus `cancel_enabled` / `confirm_enabled` so
    /// hosts can ignore clicks on disabled or hidden actions. Hidden actions
    /// (`show_actions == false`) return empty rects and let the card grow into the freed
    /// space. At `anim_progress <= 0.004` nothing is drawn and a default frame is returned;
    /// above it the current frame geometry is returned even while content is withheld during
    /// the reveal.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_options<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        win_w: f32,
        win_h: f32,
        options: SheetOptions<'_>,
        anim_progress: f32,
        content: F,
    ) -> SheetFrame
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return SheetFrame::default();
        }
        let frame = sheet_geometry(win_w, win_h, &options, p);
        let ctx = &ctx.overlay(engine, glass_core::GlassSurfaceRole::Modal);
        draw_sheet_surface(engine, ctx, win_w, win_h, &frame, p);
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        paint_sheet_chrome(engine, ctx, &options, &frame);
        engine.pop_opacity_layer(layer);
        engine.end_d2d();

        // The shell is complete and no D2D session is active: compose caller content now.
        with_revealed_content(p, || {
            debug_assert!(
                engine.active_d2d_layer().is_none(),
                "GlassSheet::draw_options must invoke its content closure without an active Direct2D session"
            );
            content(engine, ctx, frame.content);
        });

        // Standard glass buttons compose after the content closure has returned.
        draw_sheet_actions(engine, ctx, &options, &frame, p);
        frame
    }
}

pub struct GlassAlert;

impl GlassAlert {
    /// Renders a centered SwiftUI 27 `.alert` dialog.
    /// Fades cleanly from `alpha = 0` with gentle `0.96 -> 1.0` settle and zero overshoot.
    /// Returns `(cancel_rect, destructive_or_ok_rect)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        win_w: f32,
        win_h: f32,
        title: &str,
        message: &str,
        cancel_label: &str,
        action_label: &str,
        destructive: bool,
        anim_progress: f32,
    ) -> (Rect, Rect) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return (Rect::default(), Rect::default());
        }
        let ctx = &ctx.overlay(engine, glass_core::GlassSurfaceRole::Modal);
        engine.begin_d2d(None, None);
        fill_rect(
            engine,
            Rect::new(0.0, 0.0, win_w, win_h),
            ColorF::rgba(0.0, 0.0, 0.0, (if ctx.is_dark { 0.44 } else { 0.18 }) * p),
        );
        engine.end_d2d();

        let aw = 324.0;
        let ah = 186.0;
        let base = Rect::new((win_w - aw) * 0.5, (win_h - ah) * 0.5, aw, ah);
        let r = scale_about_center(base, 0.96 + 0.04 * p);

        let modal_glass = ctx
            .theme
            .glass_for_role(glass_core::GlassSurfaceRole::Modal, ctx.is_dark);
        let modal_rad = ctx
            .theme
            .corner_radius_for(glass_core::GlassSurfaceRole::Modal)
            .max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            r,
            modal_rad,
            &modal_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        let icon_col = if destructive {
            ColorF::from_hex(0xEF4444)
        } else {
            ctx.accent
        };
        let badge = Rect::new(r.center_x() - 18.0, r.y + 18.0, 36.0, 36.0);
        fill_rrect(engine, badge, 18.0, icon_col.with_alpha(0.14));
        if let Ok(ib) = engine.brush(icon_col) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                if destructive {
                    Icon::Warning
                } else {
                    Icon::Info
                },
                badge.center_x(),
                badge.center_y(),
                18.0,
                1.8,
                &ib,
            );
        }
        draw_text(
            engine,
            title,
            Rect::new(r.x + 20.0, r.y + 62.0, r.w - 40.0, 22.0),
            14.5,
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            message,
            Rect::new(r.x + 24.0, r.y + 88.0, r.w - 48.0, 38.0),
            11.5,
            DWRITE_FONT_WEIGHT_NORMAL,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
            true,
        );
        engine.pop_opacity_layer(layer);
        engine.end_d2d();

        let bw = (r.w - 44.0 - 10.0) * 0.5;
        let by = r.bottom() - 48.0;
        let cancel_r = Rect::new(r.x + 22.0, by, bw, 32.0);
        let act_r = Rect::new(cancel_r.right() + 10.0, by, bw, 32.0);
        GlassButton::draw_alpha(
            engine,
            ctx,
            cancel_r,
            cancel_label,
            None,
            GlassButtonStyle::Bordered,
            1.0,
            false,
            p,
        );
        GlassButton::draw_alpha(
            engine,
            ctx,
            act_r,
            action_label,
            None,
            if destructive {
                GlassButtonStyle::Destructive
            } else {
                GlassButtonStyle::Prominent
            },
            1.0,
            false,
            p,
        );
        (cancel_r, act_r)
    }
}

/// Tooltip pill height in dp (unchanged from the legacy estimate).
const TOOLTIP_HEIGHT_DP: f32 = 28.0;
/// Horizontal text padding (12 dp each side) added to the measured text width.
const TOOLTIP_HORIZONTAL_PADDING_DP: f32 = 24.0;
/// Inclusive tooltip width clamp in dp; the legacy \`measure\` stays at 64..260.
const TOOLTIP_MIN_WIDTH_DP: f32 = 64.0;
const TOOLTIP_MAX_WIDTH_DP: f32 = 320.0;
/// Gap between the hover point and the pill edge in dp.
const TOOLTIP_ANCHOR_GAP_DP: f32 = 10.0;
/// Vertical slide-in offset in dp applied while the tooltip fades in.
const TOOLTIP_SLIDE_IN_DP: f32 = 3.0;

/// Pure tooltip placement for a hover point `(anchor_x, anchor_y)` and a pill of
/// `width` x `height` anchored above or below that point.
///
/// - `Above` / `Below` keep the requested side; `Auto` stays above when
///   `height + 10 dp` fits between `bounds.y` and the anchor, otherwise flips below only
///   when the space below the anchor is larger than the space above it.
/// - The pill is horizontally centred on `anchor_x` and clamped into `bounds` on both axes.
///   When `bounds` is smaller than the pill the pill is pinned to the bounds' left/top edge.
/// - `opacity` drives the legacy 3 dp downward slide-in as it fades from 0 to 1.
///
/// Returns `(rect, resolved_placement)` where the resolved placement is never `Auto`.
fn place_tooltip(
    anchor_x: f32,
    anchor_y: f32,
    width: f32,
    height: f32,
    bounds: Rect,
    placement: PopoverPlacement,
    opacity: f32,
) -> (Rect, PopoverPlacement) {
    let width = width.max(0.0);
    let height = height.max(0.0);
    let op = opacity.clamp(0.0, 1.0);
    let space_above = anchor_y - bounds.y;
    let space_below = bounds.bottom() - anchor_y;
    let needed_above = height + TOOLTIP_ANCHOR_GAP_DP;
    let resolved = match placement {
        PopoverPlacement::Above => PopoverPlacement::Above,
        PopoverPlacement::Below => PopoverPlacement::Below,
        PopoverPlacement::Auto => {
            if space_above < needed_above && space_below > space_above {
                PopoverPlacement::Below
            } else {
                PopoverPlacement::Above
            }
        }
    };
    let slide = (1.0 - op) * TOOLTIP_SLIDE_IN_DP;
    let desired_y = match resolved {
        PopoverPlacement::Below => anchor_y + TOOLTIP_ANCHOR_GAP_DP - slide,
        _ => anchor_y - height - TOOLTIP_ANCHOR_GAP_DP + slide,
    };
    let x = clamp_popover_axis(anchor_x - width * 0.5, width, bounds.x, bounds.right());
    let y = clamp_popover_axis(desired_y, height, bounds.y, bounds.bottom());
    (Rect::new(x, y, width, height), resolved)
}

pub struct GlassTooltip;

impl GlassTooltip {
    /// Measures `(width_dp, height_dp)` for a compact tooltip pill.
    ///
    /// Legacy character-count estimate, kept unchanged for existing callers. New layout code
    /// should prefer [`Self::measure_text`], which measures the real DirectWrite advance.
    pub fn measure(text: &str) -> (f32, f32) {
        (
            (text.chars().count() as f32 * 9.5 + 24.0).clamp(64.0, 260.0),
            28.0,
        )
    }

    /// Measures `(width_dp, height_dp)` for a tooltip pill using the real DirectWrite
    /// advance width of `text` at 10.5 dp / Medium, plus 24 dp horizontal padding.
    ///
    /// The resulting width is clamped to `64..=320` dp; the height stays the 28 dp tooltip
    /// pill height. Not cached: call it once per layout, not per frame inside a draw loop.
    pub fn measure_text(engine: &GlassEngine, text: &str) -> (f32, f32) {
        let metrics = Text::new(text)
            .size(10.5)
            .weight(FontWeight::Medium)
            .measure(engine, 100000.0);
        (
            (metrics.width + TOOLTIP_HORIZONTAL_PADDING_DP)
                .clamp(TOOLTIP_MIN_WIDTH_DP, TOOLTIP_MAX_WIDTH_DP),
            TOOLTIP_HEIGHT_DP,
        )
    }

    /// Shared Direct2D renderer for OS-level floating `SmoothGlassPopup` tooltips.
    pub fn draw_raw(
        dc: &ID2D1DeviceContext,
        dwrite: &IDWriteFactory,
        r: Rect,
        text: &str,
        theme: &ThemeConfig,
        is_dark: bool,
    ) {
        raw_draw_text(
            dc,
            dwrite,
            text,
            r,
            10.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            theme.text_primary(is_dark),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );
    }

    /// Paints the tooltip pill and centred label for an already-resolved rect.
    fn paint_pill(engine: &GlassEngine, ctx: &GlassContext, r: Rect, text: &str, op: f32) {
        let ctx = &ctx.overlay(engine, glass_core::GlassSurfaceRole::Popover);
        let pop_glass = ctx
            .theme
            .glass_for_role(glass_core::GlassSurfaceRole::Popover, ctx.is_dark);
        let pop_rad = ctx
            .theme
            .corner_radius_for(glass_core::GlassSurfaceRole::Popover)
            .min(r.h * 0.5)
            .max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            r,
            pop_rad,
            &pop_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            op,
        );
        engine.begin_d2d(None, None);
        draw_text(
            engine,
            text,
            r,
            10.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_primary().with_alpha(op),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
    }

    /// Renders a compact capsule hover tooltip (`.help(_:)`) above `(anchor_x, anchor_y)`.
    ///
    /// Legacy entry point: keeps its original character-count width estimate (64..260 dp),
    /// 10 dp anchor gap and 8 dp top/left window margin, unchanged.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor_x: f32,
        anchor_y: f32,
        text: &str,
        opacity: f32,
    ) {
        let op = opacity.clamp(0.0, 1.0);
        if op <= 0.01 || text.is_empty() {
            return;
        }
        let est_w = (text.chars().count() as f32 * 9.5 + 24.0).clamp(64.0, 260.0);
        let h = 28.0;
        let r = Rect::new(
            (anchor_x - est_w * 0.5).max(8.0),
            (anchor_y - h - 10.0 + (1.0 - op) * 3.0).max(8.0),
            est_w,
            h,
        );
        Self::paint_pill(engine, ctx, r, text, op);
    }

    /// Renders a tooltip pill for the hover point `(anchor_x, anchor_y)`, constrained to
    /// `bounds` and placed according to `placement`:
    ///
    /// - `Above` / `Below`: fixed side (10 dp gap from the hover point), clamped into
    ///   `bounds` on both axes.
    /// - `Auto`: above when `height + 10 dp` fits above the point; otherwise flips below
    ///   only when the space below the point (down to `bounds.bottom()`) is larger than the
    ///   space above it. A pill that fits above never flips merely because below has more room.
    /// - Horizontally centred on `anchor_x` and clamped into `bounds`; when the pill is wider
    ///   than `bounds`, it is pinned to `bounds.x` without shrinking.
    ///
    /// The pill width comes from [`Self::measure_text`] (real text measurement + padding,
    /// clamped to 64..320 dp); the height is 28 dp. Visibility, the 0..1 opacity clamp, the
    /// 3 dp slide-in and the glass/text painting match [`Self::draw`]; the legacy `draw`
    /// itself is untouched.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_placed(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor_x: f32,
        anchor_y: f32,
        text: &str,
        opacity: f32,
        bounds: Rect,
        placement: PopoverPlacement,
    ) {
        let op = opacity.clamp(0.0, 1.0);
        if op <= 0.01 || text.is_empty() {
            return;
        }
        let (w, h) = Self::measure_text(engine, text);
        let (r, _resolved) = place_tooltip(anchor_x, anchor_y, w, h, bounds, placement, op);
        Self::paint_pill(engine, ctx, r, text, op);
    }
}

/// Fixed header height of a [`GlassDisclosureGroup`] in dp.
const DISCLOSURE_HEADER_HEIGHT: f32 = 40.0;

/// Paints the disclosure card background, border, chevron, title, summary and (once the
/// reveal has visibly begun) separator. The caller must have an active Direct2D session.
/// Shared by the legacy clipped text path and the content host's shell-only session.
fn paint_disclosure_card(
    engine: &GlassEngine,
    ctx: &GlassContext<'_>,
    r: Rect,
    hdr: Rect,
    t: f32,
    title: &str,
    summary: &str,
) {
    fill_rrect(
        engine,
        r,
        12.0,
        if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.04)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.026)
        },
    );
    stroke_rrect(engine, r, 12.0, ctx.card_border(), 1.0);
    let icon = if t > 0.5 {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    if let Ok(b) = engine.brush(if t > 0.5 {
        ctx.accent
    } else {
        ctx.txt_secondary()
    }) {
        draw_icon(
            &engine.d2d_dc,
            &engine.d2d_factory,
            icon,
            hdr.x + 18.0,
            hdr.center_y(),
            11.5,
            1.8,
            &b,
        );
    }
    draw_text(
        engine,
        title,
        Rect::new(hdr.x + 34.0, hdr.y, hdr.w * 0.55, hdr.h),
        12.0,
        DWRITE_FONT_WEIGHT_SEMI_BOLD,
        ctx.txt_primary(),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    draw_text(
        engine,
        summary,
        Rect::new(hdr.x + hdr.w * 0.5, hdr.y, hdr.w * 0.5 - 16.0, hdr.h),
        10.5,
        DWRITE_FONT_WEIGHT_NORMAL,
        ctx.txt_secondary(),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );

    if t > 0.04 {
        fill_rect(
            engine,
            Rect::new(r.x + 14.0, hdr.bottom(), r.w - 28.0, 1.0),
            ctx.separator().with_alpha(t),
        );
    }
}

/// Rect handed to the disclosure content closure: the full unscrolled content area (its
/// height is `content_height - 14 dp` and does not depend on the expansion progress).
fn disclosure_content_rect(x: f32, hdr: Rect, w: f32, content_height: f32) -> Rect {
    Rect::new(
        x + 16.0,
        hdr.bottom() + 8.0,
        (w - 32.0).max(0.0),
        (content_height - 14.0).max(0.0),
    )
}

pub struct GlassDisclosureGroup;

impl GlassDisclosureGroup {
    /// Legacy fixed-height text-body overload (54 dp body).
    ///
    /// Keeps the original text rendering contract: the body text is drawn with `draw_text`
    /// inside the active Direct2D session and the reveal clip while `expand_t > 0.04`, with
    /// the clipped height following the expansion spring. Use
    /// [`GlassDisclosureGroup::draw_with`] for arbitrary child controls / composable content.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        y: f32,
        w: f32,
        title: &str,
        summary: &str,
        body: &str,
        expand_t: f32,
    ) -> (Rect, f32) {
        let t = expand_t.clamp(0.0, 1.0);
        let header_h = DISCLOSURE_HEADER_HEIGHT;
        let content_height = 54.0_f32;
        let body_h = content_height * t;
        let total_h = header_h + body_h;
        let r = Rect::new(x, y, w, total_h);
        let hdr = Rect::new(x, y, w, header_h);

        engine.begin_d2d(None, None);
        paint_disclosure_card(engine, ctx, r, hdr, t, title, summary);
        if t > 0.04 {
            // Legacy path: raw body text stays inside the active D2D session and reveal clip.
            let clip = crate::primitives::d2d_rect(Rect::new(
                x,
                hdr.bottom() + 1.0,
                w,
                (body_h - 1.0).max(0.0),
            ));
            unsafe {
                engine.d2d_dc.PushAxisAlignedClip(
                    &clip,
                    windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED,
                );
            }
            draw_text(
                engine,
                body,
                disclosure_content_rect(x, hdr, w, content_height),
                11.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                ctx.txt_secondary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
                true,
            );
            unsafe {
                engine.d2d_dc.PopAxisAlignedClip();
            }
        }
        engine.end_d2d();
        (hdr, total_h)
    }

    /// Collapsible disclosure section with a caller-provided content closure
    /// (SwiftUI `DisclosureGroup { content } label: { ... }`).
    ///
    /// The container first paints its card background, border, chevron, title, summary and
    /// separator in its own Direct2D session and ends that session. Only when the clamped
    /// expansion progress reaches [`CONTENT_REVEAL_THRESHOLD`] (`0.995`) is `content`
    /// invoked — with **no active Direct2D session and no reveal clip** — so children can be
    /// any standard `glass-ui` control (picker, segmented control, stepper, auto-contrast
    /// button, ...) or raw D2D drawing wrapped in its own `engine.begin_d2d(None, None)` /
    /// `engine.end_d2d()` pair. Standard glass controls must stay outside that pair. While
    /// the section is still expanding or collapsing the closure is skipped, so children are
    /// never composed in a scaled / clipped reveal state; header and height geometry are
    /// still returned every frame.
    ///
    /// The closure receives the full unscrolled content rect (height `content_height - 14`
    /// dp, independent of `expand_t`; it fits because the closure only runs at full
    /// expansion). Returns `(header_rect, revealed_height)`, where `revealed_height` follows
    /// `expand_t`. Use [`GlassDisclosureGroup::draw`] for a plain text body, which keeps the
    /// legacy clipped text path.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_with<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        y: f32,
        w: f32,
        title: &str,
        summary: &str,
        content_height: f32,
        expand_t: f32,
        content: F,
    ) -> (Rect, f32)
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        let t = expand_t.clamp(0.0, 1.0);
        let header_h = DISCLOSURE_HEADER_HEIGHT;
        let content_height = content_height.max(0.0);
        let body_h = content_height * t;
        let total_h = header_h + body_h;
        let r = Rect::new(x, y, w, total_h);
        let hdr = Rect::new(x, y, w, header_h);

        engine.begin_d2d(None, None);
        paint_disclosure_card(engine, ctx, r, hdr, t, title, summary);
        engine.end_d2d();

        // The shell is complete and no D2D session is active: compose caller content now.
        with_revealed_content(t, || {
            debug_assert!(
                engine.active_d2d_layer().is_none(),
                "GlassDisclosureGroup::draw_with must invoke its content closure without an active Direct2D session"
            );
            content(
                engine,
                ctx,
                disclosure_content_rect(x, hdr, w, content_height),
            );
        });
        (hdr, total_h)
    }
}

pub struct GlassConfirmationDialog;

impl GlassConfirmationDialog {
    /// SwiftUI `.confirmationDialog` action sheet with stacked glass action buttons + cancel.
    /// Returns `(action_rects, cancel_rect)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        win_w: f32,
        win_h: f32,
        title: &str,
        message: &str,
        actions: &[(&str, bool)], // (label, destructive)
        cancel_label: &str,
        anim_progress: f32,
    ) -> (Vec<Rect>, Rect) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return (Vec::new(), Rect::default());
        }
        let ctx = &ctx.overlay(engine, glass_core::GlassSurfaceRole::Modal);
        engine.begin_d2d(None, None);
        fill_rect(
            engine,
            Rect::new(0.0, 0.0, win_w, win_h),
            ColorF::rgba(0.0, 0.0, 0.0, (if ctx.is_dark { 0.40 } else { 0.16 }) * p),
        );
        engine.end_d2d();

        let w = 312.0;
        let btn_h = 36.0;
        let gap = 8.0;
        let h = 84.0 + actions.len() as f32 * (btn_h + gap) + btn_h + 24.0;
        let base = Rect::new((win_w - w) * 0.5, win_h - h - 28.0 + (1.0 - p) * 20.0, w, h);
        let modal_glass = ctx
            .theme
            .glass_for_role(glass_core::GlassSurfaceRole::Modal, ctx.is_dark);
        let modal_rad = ctx
            .theme
            .corner_radius_for(glass_core::GlassSurfaceRole::Modal)
            .max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            base,
            modal_rad,
            &modal_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        draw_text(
            engine,
            title,
            Rect::new(base.x + 18.0, base.y + 18.0, base.w - 36.0, 22.0),
            13.5,
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            message,
            Rect::new(base.x + 20.0, base.y + 42.0, base.w - 40.0, 30.0),
            11.0,
            DWRITE_FONT_WEIGHT_NORMAL,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
            true,
        );
        engine.pop_opacity_layer(layer);
        engine.end_d2d();

        let mut act_rects = Vec::with_capacity(actions.len());
        let mut y = base.y + 82.0;
        for (lbl, destructive) in actions {
            let r = Rect::new(base.x + 18.0, y, base.w - 36.0, btn_h);
            GlassButton::draw_alpha(
                engine,
                ctx,
                r,
                lbl,
                None,
                if *destructive {
                    GlassButtonStyle::Destructive
                } else {
                    GlassButtonStyle::Glass
                },
                1.0,
                false,
                p,
            );
            act_rects.push(r);
            y += btn_h + gap;
        }
        let cancel_r = Rect::new(base.x + 18.0, y + 4.0, base.w - 36.0, btn_h);
        GlassButton::draw_alpha(
            engine,
            ctx,
            cancel_r,
            cancel_label,
            None,
            GlassButtonStyle::Bordered,
            1.0,
            false,
            p,
        );
        (act_rects, cancel_r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_rect_close(actual: Rect, expected: Rect) {
        let close = (actual.x - expected.x).abs() < 0.01
            && (actual.y - expected.y).abs() < 0.01
            && (actual.w - expected.w).abs() < 0.01
            && (actual.h - expected.h).abs() < 0.01;
        assert!(close, "rect {actual:?} != expected {expected:?}");
    }

    #[test]
    fn sheet_options_defaults_match_legacy_draw_with() {
        let o = SheetOptions::default();
        assert_eq!(o.title, "");
        assert_eq!(o.subtitle, "");
        assert_eq!(o.width, 440.0);
        assert_eq!(o.height, 260.0);
        assert_eq!(o.cancel_label, "取消");
        assert_eq!(o.confirm_label, "完成");
        assert!(o.cancel_enabled);
        assert!(o.confirm_enabled);
        assert!(o.show_actions);

        let built = SheetOptions::new("T", "S", 440.0, 260.0);
        assert_eq!(built.cancel_label, o.cancel_label);
        assert_eq!(built.confirm_label, o.confirm_label);
        assert_eq!(built.cancel_enabled, o.cancel_enabled);
        assert_eq!(built.confirm_enabled, o.confirm_enabled);
        assert_eq!(built.show_actions, o.show_actions);
    }

    #[test]
    fn sheet_options_builder_overrides_copy_and_state() {
        let o = SheetOptions::new("新建任务", "填写后提交", 520.0, 320.0)
            .cancel_label("稍后")
            .confirm_label("创建")
            .cancel_enabled(false)
            .confirm_enabled(false)
            .show_actions(false);
        assert_eq!(o.title, "新建任务");
        assert_eq!(o.subtitle, "填写后提交");
        assert_eq!(o.width, 520.0);
        assert_eq!(o.height, 320.0);
        assert_eq!(o.cancel_label, "稍后");
        assert_eq!(o.confirm_label, "创建");
        assert!(!o.cancel_enabled);
        assert!(!o.confirm_enabled);
        assert!(!o.show_actions);
        // Copy + const builder usable in a const context.
        const CONST_OPTIONS: SheetOptions<'static> = SheetOptions::new("a", "b", 1.0, 2.0);
        let copied = o;
        assert_eq!(copied, o);
        assert_eq!(CONST_OPTIONS.confirm_label, "完成");
    }

    #[test]
    fn sheet_frame_is_empty_at_zero_progress_and_disables_actions() {
        let frame = sheet_geometry(1280.0, 800.0, &SheetOptions::default(), 0.0);
        assert_eq!(frame, SheetFrame::default());
        assert_eq!(frame.sheet, Rect::default());
        assert_eq!(frame.content, Rect::default());
        assert_eq!(frame.cancel, Rect::default());
        assert_eq!(frame.confirm, Rect::default());
        assert!(!frame.cancel_enabled);
        assert!(!frame.confirm_enabled);
    }

    #[test]
    fn sheet_geometry_matches_legacy_action_rects_and_respects_enabled() {
        let options = SheetOptions::new("t", "s", 440.0, 260.0).confirm_enabled(false);
        let frame = sheet_geometry(1280.0, 800.0, &options, 1.0);
        assert_rect_close(frame.sheet, Rect::new(420.0, 270.0, 440.0, 260.0));
        assert_rect_close(frame.cancel, Rect::new(664.0, 478.0, 82.0, 32.0));
        assert_rect_close(frame.confirm, Rect::new(756.0, 478.0, 82.0, 32.0));
        assert_rect_close(frame.content, Rect::new(456.0, 370.0, 368.0, 78.0));
        assert!(frame.cancel_enabled);
        assert!(!frame.confirm_enabled);

        let cancel_off = SheetOptions::new("t", "s", 440.0, 260.0).cancel_enabled(false);
        let frame = sheet_geometry(1280.0, 800.0, &cancel_off, 1.0);
        assert!(!frame.cancel_enabled);
        assert!(frame.confirm_enabled);
        // Disabled actions still expose rects so hosts can lay out and intentionally ignore them.
        assert!(frame.cancel.w > 0.0 && frame.confirm.w > 0.0);
    }

    #[test]
    fn sheet_without_actions_returns_empty_action_rects_and_expands_content() {
        let with_actions = sheet_geometry(1280.0, 800.0, &SheetOptions::default(), 1.0);
        let options = SheetOptions::new("t", "s", 440.0, 260.0).show_actions(false);
        let frame = sheet_geometry(1280.0, 800.0, &options, 1.0);
        assert_eq!(frame.cancel, Rect::default());
        assert_eq!(frame.confirm, Rect::default());
        assert!(!frame.cancel_enabled);
        assert!(!frame.confirm_enabled);
        assert_rect_close(frame.sheet, with_actions.sheet);
        assert!(frame.content.h > with_actions.content.h);
        assert!((frame.content.h - with_actions.content.h - 46.0).abs() < 0.01);
        assert_rect_close(
            Rect::new(frame.content.x, frame.content.y, frame.content.w, 0.0),
            Rect::new(
                with_actions.content.x,
                with_actions.content.y,
                with_actions.content.w,
                0.0,
            ),
        );
    }

    #[test]
    fn sheet_animation_scales_about_center() {
        let full = sheet_geometry(1280.0, 800.0, &SheetOptions::default(), 1.0);
        let start = sheet_geometry(1280.0, 800.0, &SheetOptions::default(), 0.5);
        assert!(start.sheet.y > full.sheet.y);
        assert!(start.sheet.w < full.sheet.w);
        assert!((start.sheet.center_x() - full.sheet.center_x()).abs() < 0.001);
        assert!(start.cancel.w > 0.0 && start.confirm.w > 0.0);
    }

    #[test]
    fn popover_geometry_reserves_title_strip_only_when_titled() {
        let anchor = Rect::new(300.0, 400.0, 100.0, 32.0);
        let (layout, titled) = popover_geometry(anchor, 248.0, 96.0, true, 1.0);
        // x is clamped to anchor.x - 4 at p = 1, so the panel hangs over the anchor's left edge.
        assert_rect_close(layout, Rect::new(296.0, 292.0, 248.0, 96.0));
        assert_rect_close(titled.panel, layout);
        assert_rect_close(titled.title, Rect::new(312.0, 304.0, 216.0, 20.0));
        assert_rect_close(titled.content, Rect::new(312.0, 326.0, 216.0, 50.0));

        let (_, untitled) = popover_geometry(anchor, 248.0, 96.0, false, 1.0);
        assert_eq!(untitled.title, Rect::default());
        assert_rect_close(untitled.panel, titled.panel);
        assert_rect_close(untitled.content, Rect::new(312.0, 306.0, 216.0, 68.0));
        assert!(untitled.content.h > titled.content.h);
    }

    #[test]
    fn popover_title_whitespace_is_optional() {
        assert!("   ".trim().is_empty());
        let anchor = Rect::new(100.0, 300.0, 80.0, 30.0);
        let (_, frame) = popover_geometry(anchor, 200.0, 80.0, !"   ".trim().is_empty(), 1.0);
        assert_eq!(frame.title, Rect::default());
        assert!((frame.content.h - (80.0 - 28.0)).abs() < 0.01);
    }

    #[test]
    fn popover_animation_slides_and_scales_while_layout_stays_fixed() {
        let anchor = Rect::new(300.0, 400.0, 100.0, 32.0);
        let (layout0, frame0) = popover_geometry(anchor, 248.0, 96.0, true, 0.0);
        let (layout1, frame1) = popover_geometry(anchor, 248.0, 96.0, true, 1.0);
        // Slide-in shifts y by 6 dp while the layout x/width/height stay fixed.
        assert!((layout0.x - layout1.x).abs() < 0.001);
        assert!((layout0.w - layout1.w).abs() < 0.001);
        assert!((layout0.h - layout1.h).abs() < 0.001);
        assert!((layout0.y - layout1.y - 6.0).abs() < 0.001);
        assert!(layout0.y > layout1.y);
        assert!(frame0.panel.w < frame1.panel.w);
        assert!((frame0.panel.center_x() - frame1.panel.center_x()).abs() < 0.001);
        // Vertical center also carries the 6 dp slide-in offset.
        assert!(frame0.panel.center_y() > frame1.panel.center_y());
        assert_eq!(PopoverFrame::default().panel, Rect::default());
        assert_eq!(PopoverFrame::default().content, Rect::default());
        assert_eq!(PopoverFrame::default().title, Rect::default());
    }

    #[test]
    fn content_reveal_threshold_requires_full_reveal() {
        assert_eq!(CONTENT_REVEAL_THRESHOLD, 0.995);
        assert!(!content_ready(0.0));
        assert!(!content_ready(0.5));
        assert!(!content_ready(0.994));
        assert!(!content_ready(-0.1));
        assert!(!content_ready(f32::NAN));
        assert!(content_ready(0.995));
        assert!(content_ready(0.999));
        assert!(content_ready(1.0));
        assert!(content_ready(1.2));
    }

    #[test]
    fn revealed_content_is_skipped_below_threshold_and_runs_at_threshold() {
        use std::cell::Cell;
        let calls = Cell::new(0);
        let below = with_revealed_content(0.994, || calls.set(calls.get() + 1));
        assert!(below.is_none());
        assert_eq!(calls.get(), 0);

        let at = with_revealed_content(0.995, || {
            calls.set(calls.get() + 1);
            7
        });
        assert_eq!(at, Some(7));
        assert_eq!(calls.get(), 1);

        let above = with_revealed_content(1.0, || calls.set(calls.get() + 1));
        assert_eq!(above, Some(()));
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn sheet_frame_geometry_is_returned_before_content_reveal() {
        let options = SheetOptions::new("t", "s", 440.0, 260.0);
        let progress = 0.994;
        assert!(!content_ready(progress));

        let frame = sheet_geometry(1280.0, 800.0, &options, progress);
        let base = Rect::new(420.0, 270.0 + (1.0 - progress) * 24.0, 440.0, 260.0);
        let r = scale_about_center(base, 0.98 + 0.02 * progress);
        let inner = Rect::new(r.x + 22.0, r.y + 86.0, r.w - 44.0, r.h - 86.0 - 68.0);
        assert_rect_close(frame.sheet, r);
        assert_rect_close(frame.content, inner.inset(14.0));
        assert_rect_close(
            frame.cancel,
            Rect::new(r.right() - 196.0, r.bottom() - 52.0, 82.0, 32.0),
        );
        assert_rect_close(
            frame.confirm,
            Rect::new(r.right() - 104.0, r.bottom() - 52.0, 82.0, 32.0),
        );
        assert_ne!(frame, SheetFrame::default());
        assert!(frame.sheet.w > 0.0 && frame.content.h > 0.0);
        assert!(frame.cancel_enabled && frame.confirm_enabled);

        // At / below the visibility epsilon the frame stays default; just above it the
        // geometry is returned even though content is not revealed yet.
        assert_eq!(
            sheet_geometry(1280.0, 800.0, &options, 0.004),
            SheetFrame::default()
        );
        let early = sheet_geometry(1280.0, 800.0, &options, 0.005);
        assert_ne!(early, SheetFrame::default());
        assert!(early.sheet.w > 0.0 && early.content.h > 0.0);
    }

    #[test]
    fn popover_frame_geometry_is_returned_before_content_reveal() {
        let anchor = Rect::new(300.0, 400.0, 100.0, 32.0);
        let progress = 0.994;
        assert!(!content_ready(progress));

        let frame = popover_frame_at(anchor, 248.0, 96.0, true, progress);
        let (layout, expected) = popover_geometry(anchor, 248.0, 96.0, true, progress);
        assert_eq!(frame, expected);
        assert_rect_close(
            layout,
            Rect::new(296.0, 292.0 + (1.0 - progress) * 6.0, 248.0, 96.0),
        );
        assert_rect_close(
            frame.panel,
            scale_about_center(layout, 0.96 + 0.04 * progress),
        );
        assert_rect_close(
            frame.title,
            Rect::new(
                frame.panel.x + 16.0,
                frame.panel.y + 12.0,
                frame.panel.w - 32.0,
                20.0,
            ),
        );
        assert_rect_close(
            frame.content,
            Rect::new(
                frame.panel.x + 16.0,
                frame.panel.y + 34.0,
                frame.panel.w - 32.0,
                (frame.panel.h - 46.0).max(16.0),
            ),
        );
        assert_ne!(frame, PopoverFrame::default());
        assert!(frame.panel.w > 0.0 && frame.content.h > 0.0);

        // The default frame is only used at / below the visibility epsilon. Crossing the
        // reveal threshold changes whether content is composed, not the frame geometry.
        for hidden in [0.0, 0.004] {
            assert_eq!(
                popover_frame_at(anchor, 248.0, 96.0, true, hidden),
                PopoverFrame::default()
            );
        }
        let early = popover_frame_at(anchor, 248.0, 96.0, true, 0.005);
        assert_ne!(early, PopoverFrame::default());
        assert!(early.panel.w > 0.0 && early.content.h > 0.0);

        let ready = popover_frame_at(anchor, 248.0, 96.0, true, CONTENT_REVEAL_THRESHOLD);
        let full = popover_frame_at(anchor, 248.0, 96.0, true, 1.0);
        assert!(content_ready(CONTENT_REVEAL_THRESHOLD));
        assert_eq!(full, popover_geometry(anchor, 248.0, 96.0, true, 1.0).1);
        // Geometry still tracks the animated frame once the content closure is active.
        assert!(frame.panel.w < ready.panel.w);
        assert!(ready.panel.w < full.panel.w);
    }

    fn assert_f32_close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.01,
            "value {actual} != expected {expected}"
        );
    }

    fn assert_rect_inside(inner: Rect, bounds: Rect) {
        assert!(
            inner.x >= bounds.x - 0.01
                && inner.y >= bounds.y - 0.01
                && inner.right() <= bounds.right() + 0.01
                && inner.bottom() <= bounds.bottom() + 0.01,
            "rect {inner:?} escapes bounds {bounds:?}"
        );
    }

    #[test]
    fn popover_placement_defaults_to_above_and_compares_by_direction() {
        assert_eq!(PopoverPlacement::default(), PopoverPlacement::Above);
        assert_ne!(PopoverPlacement::Above, PopoverPlacement::Below);
        assert_ne!(PopoverPlacement::Above, PopoverPlacement::Auto);
        assert_ne!(PopoverPlacement::Below, PopoverPlacement::Auto);
        assert_eq!(PopoverPlacement::Auto, PopoverPlacement::Auto);
    }

    #[test]
    fn choose_popover_rect_places_above_and_below_with_gap_and_slide() {
        let anchor = Rect::new(300.0, 400.0, 100.0, 32.0);
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);

        let (above, resolved) =
            choose_popover_rect(anchor, 248.0, 96.0, bounds, PopoverPlacement::Above, 1.0);
        assert_eq!(resolved, PopoverPlacement::Above);
        // 400 - 96 - 12 = 292, horizontally centred on the anchor centre (350).
        assert_rect_close(above, Rect::new(226.0, 292.0, 248.0, 96.0));
        let (above_start, _) =
            choose_popover_rect(anchor, 248.0, 96.0, bounds, PopoverPlacement::Above, 0.0);
        // Slides 6 dp down while appearing, exactly like the legacy animation direction.
        assert_rect_close(above_start, Rect::new(226.0, 298.0, 248.0, 96.0));

        let (below, resolved) =
            choose_popover_rect(anchor, 248.0, 96.0, bounds, PopoverPlacement::Below, 1.0);
        assert_eq!(resolved, PopoverPlacement::Below);
        // 400 + 32 + 12 = 444.
        assert_rect_close(below, Rect::new(226.0, 444.0, 248.0, 96.0));
        let (below_start, _) =
            choose_popover_rect(anchor, 248.0, 96.0, bounds, PopoverPlacement::Below, 0.0);
        // Mirrored slide-in: starts 6 dp closer to the anchor and settles downward.
        assert_rect_close(below_start, Rect::new(226.0, 438.0, 248.0, 96.0));
        for rect in [above, above_start, below, below_start] {
            assert_rect_inside(rect, bounds);
        }
    }

    #[test]
    fn auto_stays_above_when_it_fits_even_if_below_has_more_space() {
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        // 250 dp above (fits 96 + 12) and 330 dp below: above already fits, so stay above.
        let anchor = Rect::new(300.0, 250.0, 100.0, 20.0);
        let (auto, resolved) =
            choose_popover_rect(anchor, 248.0, 96.0, bounds, PopoverPlacement::Auto, 1.0);
        assert_eq!(resolved, PopoverPlacement::Above);
        let (above, _) =
            choose_popover_rect(anchor, 248.0, 96.0, bounds, PopoverPlacement::Above, 1.0);
        assert_rect_close(auto, above);
        assert_rect_inside(auto, bounds);

        // Exactly enough room above (108 dp = height + gap) also stays above.
        let exact = Rect::new(300.0, 108.0, 100.0, 20.0);
        let (_, resolved) =
            choose_popover_rect(exact, 248.0, 96.0, bounds, PopoverPlacement::Auto, 1.0);
        assert_eq!(resolved, PopoverPlacement::Above);
    }

    #[test]
    fn auto_flips_below_when_above_does_not_fit_and_below_space_is_larger() {
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        // Anchor near the top: 20 dp above, 548 dp below.
        let anchor = Rect::new(300.0, 20.0, 100.0, 32.0);
        let (auto, resolved) =
            choose_popover_rect(anchor, 248.0, 96.0, bounds, PopoverPlacement::Auto, 1.0);
        assert_eq!(resolved, PopoverPlacement::Below);
        // 20 + 32 + 12 = 64.
        assert_rect_close(auto, Rect::new(226.0, 64.0, 248.0, 96.0));
        let (below, _) =
            choose_popover_rect(anchor, 248.0, 96.0, bounds, PopoverPlacement::Below, 1.0);
        assert_rect_close(auto, below);
        assert_rect_inside(auto, bounds);
        // The resolved direction is stable across the reveal animation.
        let (early, resolved_early) =
            choose_popover_rect(anchor, 248.0, 96.0, bounds, PopoverPlacement::Auto, 0.5);
        assert_eq!(resolved_early, PopoverPlacement::Below);
        assert_rect_close(early, Rect::new(226.0, 61.0, 248.0, 96.0));
        assert_rect_inside(early, bounds);
    }

    #[test]
    fn auto_falls_back_to_above_when_both_sides_are_insufficient_and_above_is_not_smaller() {
        let bounds = Rect::new(0.0, 0.0, 400.0, 160.0);
        // Space above = 60 dp, below = 68 dp: neither fits 120 + 12 but below is larger.
        let mostly_below = Rect::new(150.0, 60.0, 100.0, 32.0);
        let (rect, resolved) = choose_popover_rect(
            mostly_below,
            240.0,
            120.0,
            bounds,
            PopoverPlacement::Auto,
            1.0,
        );
        assert_eq!(resolved, PopoverPlacement::Below);
        // Raw below y = 104 is clamped up to 160 - 120 = 40.
        assert_rect_close(rect, Rect::new(80.0, 40.0, 240.0, 120.0));
        assert_rect_inside(rect, bounds);

        // Space above = 68 dp, below = 60 dp: below is not larger, so it stays above.
        let mostly_above = Rect::new(150.0, 68.0, 100.0, 32.0);
        let (rect, resolved) = choose_popover_rect(
            mostly_above,
            240.0,
            120.0,
            bounds,
            PopoverPlacement::Auto,
            1.0,
        );
        assert_eq!(resolved, PopoverPlacement::Above);
        // Raw above y = 68 - 120 - 12 = -64 is clamped down to the bounds top.
        assert_rect_close(rect, Rect::new(80.0, 0.0, 240.0, 120.0));
        assert_rect_inside(rect, bounds);
    }

    #[test]
    fn choose_popover_rect_clamps_into_bounds_on_both_axes() {
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        // Centred x would be -94: clamped to the left bound.
        let left = Rect::new(10.0, 400.0, 40.0, 20.0);
        let (rect, _) =
            choose_popover_rect(left, 248.0, 96.0, bounds, PopoverPlacement::Above, 1.0);
        assert_rect_close(rect, Rect::new(0.0, 292.0, 248.0, 96.0));
        // Centred x would be 656: clamped to bounds.right() - width = 552.
        let right = Rect::new(760.0, 400.0, 40.0, 20.0);
        let (rect, _) =
            choose_popover_rect(right, 248.0, 96.0, bounds, PopoverPlacement::Above, 1.0);
        assert_rect_close(rect, Rect::new(552.0, 292.0, 248.0, 96.0));

        // Fixed Above near the top: raw y = 10 - 96 - 12 = -98 -> clamped, no flip.
        let top = Rect::new(300.0, 10.0, 100.0, 20.0);
        let (rect, resolved) =
            choose_popover_rect(top, 248.0, 96.0, bounds, PopoverPlacement::Above, 1.0);
        assert_eq!(resolved, PopoverPlacement::Above);
        assert_rect_close(rect, Rect::new(226.0, 0.0, 248.0, 96.0));
        // Fixed Below near the bottom: raw y = 612 -> clamped to 600 - 96 = 504, no flip.
        let bottom = Rect::new(300.0, 580.0, 100.0, 20.0);
        let (rect, resolved) =
            choose_popover_rect(bottom, 248.0, 96.0, bounds, PopoverPlacement::Below, 1.0);
        assert_eq!(resolved, PopoverPlacement::Below);
        assert_rect_close(rect, Rect::new(226.0, 504.0, 248.0, 96.0));

        // Oversized panels keep their requested size and pin to the top/left bound.
        let tiny = Rect::new(0.0, 0.0, 100.0, 60.0);
        let (rect, _) = choose_popover_rect(
            Rect::new(20.0, 20.0, 30.0, 10.0),
            248.0,
            96.0,
            tiny,
            PopoverPlacement::Auto,
            1.0,
        );
        assert_rect_close(rect, Rect::new(0.0, 0.0, 248.0, 96.0));
        // Zero / negative sizes clamp to zero instead of producing inverted rects.
        let (rect, _) = choose_popover_rect(
            Rect::new(100.0, 100.0, 10.0, 10.0),
            -5.0,
            -2.0,
            bounds,
            PopoverPlacement::Above,
            1.0,
        );
        assert_rect_close(rect, Rect::new(105.0, 88.0, 0.0, 0.0));
    }

    #[test]
    fn placed_popover_frames_stay_inside_bounds_for_a_grid_of_anchors() {
        let bounds = Rect::new(0.0, 0.0, 1000.0, 700.0);
        let mut checked = 0;
        for anchor_y in [0.0, 30.0, 120.0, 340.0, 560.0, 680.0] {
            for anchor_x in [0.0, 8.0, 200.0, 500.0, 960.0, 980.0] {
                let anchor = Rect::new(anchor_x, anchor_y, 20.0, 20.0);
                for placement in [
                    PopoverPlacement::Above,
                    PopoverPlacement::Below,
                    PopoverPlacement::Auto,
                ] {
                    for p in [0.005, 0.5, 1.0] {
                        let (layout, resolved, frame) = placed_popover_geometry(
                            anchor, 240.0, 140.0, bounds, placement, true, p,
                        );
                        assert!(
                            resolved == PopoverPlacement::Above
                                || resolved == PopoverPlacement::Below
                        );
                        assert_rect_inside(layout, bounds);
                        assert_rect_inside(frame.panel, bounds);
                        assert_rect_inside(frame.content, bounds);
                        assert!(frame.panel.w > 0.0 && frame.content.w > 0.0);
                        assert!(frame.title.w > 0.0);
                        checked += 1;
                    }
                }
            }
        }
        assert_eq!(checked, 6 * 6 * 3 * 3);
    }

    #[test]
    fn placed_popover_frame_matches_drawn_panel_and_title_insets() {
        let anchor = Rect::new(300.0, 400.0, 100.0, 32.0);
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        let (layout, resolved, frame) = placed_popover_geometry(
            anchor,
            248.0,
            96.0,
            bounds,
            PopoverPlacement::Above,
            true,
            1.0,
        );
        assert_eq!(resolved, PopoverPlacement::Above);
        // The placed entry centers on the anchor (226), unlike legacy geometry (296).
        assert_rect_close(layout, Rect::new(226.0, 292.0, 248.0, 96.0));
        assert_rect_close(frame.panel, layout);
        assert_rect_close(frame.title, Rect::new(242.0, 304.0, 216.0, 20.0));
        assert_rect_close(frame.content, Rect::new(242.0, 326.0, 216.0, 50.0));

        let (_, _, untitled) = placed_popover_geometry(
            anchor,
            248.0,
            96.0,
            bounds,
            PopoverPlacement::Above,
            false,
            1.0,
        );
        assert_eq!(untitled.title, Rect::default());
        assert_rect_close(untitled.content, Rect::new(242.0, 306.0, 216.0, 68.0));

        // Legacy geometry keeps its historic anchor.x - 4 clamp and its own drawn frame.
        let (legacy_layout, legacy_frame) = popover_geometry(anchor, 248.0, 96.0, true, 1.0);
        assert_rect_close(legacy_layout, Rect::new(296.0, 292.0, 248.0, 96.0));
        assert_ne!(legacy_frame.panel, frame.panel);
        // Title/content insets derive from the drawn panel on both paths.
        assert_f32_close(
            frame.title.x - frame.panel.x,
            legacy_frame.title.x - legacy_frame.panel.x,
        );
        assert_f32_close(
            frame.content.y - frame.panel.y,
            legacy_frame.content.y - legacy_frame.panel.y,
        );
        assert_f32_close(frame.content.w, legacy_frame.content.w);
        assert_f32_close(frame.content.h, legacy_frame.content.h);
    }

    #[test]
    fn popover_arrow_points_down_above_and_up_below() {
        let anchor = Rect::new(300.0, 400.0, 100.0, 32.0);
        let above = Rect::new(226.0, 292.0, 248.0, 96.0);
        let arrow = popover_arrow(anchor, above, PopoverPlacement::Above);
        assert_f32_close(arrow.x, 350.0);
        assert_f32_close(arrow.base_y, 292.0 + 96.0 - 0.5);
        assert_f32_close(arrow.tip_y, arrow.base_y + 7.5);
        assert!(
            arrow.tip_y > arrow.base_y,
            "an above-anchored pointer must point down"
        );
        assert!(
            arrow.tip_y > above.bottom(),
            "the pointer apex hangs below the panel"
        );
        assert!(arrow.x > above.x && arrow.x < above.right());

        let below = Rect::new(226.0, 444.0, 248.0, 96.0);
        let arrow = popover_arrow(anchor, below, PopoverPlacement::Below);
        assert_f32_close(arrow.x, 350.0);
        assert_f32_close(arrow.base_y, 444.0 + 0.5);
        assert_f32_close(arrow.tip_y, arrow.base_y - 7.5);
        assert!(
            arrow.tip_y < arrow.base_y,
            "a below-anchored pointer must point up"
        );
        assert!(
            arrow.tip_y < below.y,
            "the pointer apex sticks out above the flipped panel top"
        );
        assert!(
            arrow.tip_y > anchor.bottom(),
            "the apex still sits in the gap below the anchor"
        );
    }

    #[test]
    fn popover_arrow_clamps_to_panel_edges_and_centres_on_narrow_panels() {
        let anchor_far_left = Rect::new(-200.0, 0.0, 20.0, 20.0);
        let panel = Rect::new(0.0, 100.0, 200.0, 80.0);
        let arrow = popover_arrow(anchor_far_left, panel, PopoverPlacement::Above);
        assert_f32_close(arrow.x, 18.0);
        let anchor_far_right = Rect::new(1000.0, 0.0, 20.0, 20.0);
        let arrow = popover_arrow(anchor_far_right, panel, PopoverPlacement::Above);
        assert_f32_close(arrow.x, 182.0);

        // Panels narrower than 36 dp would give an invalid clamp range: centre the arrow.
        let narrow = Rect::new(10.0, 100.0, 20.0, 60.0);
        let arrow = popover_arrow(anchor_far_right, narrow, PopoverPlacement::Below);
        assert_f32_close(arrow.x, 20.0);
        assert_f32_close(arrow.base_y, 100.5);
        assert_f32_close(arrow.tip_y, 93.0);

        // The arrow follows a horizontally clamped placed panel instead of leaving it.
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        let anchor = Rect::new(0.0, 400.0, 40.0, 20.0);
        let (panel, _) =
            choose_popover_rect(anchor, 248.0, 96.0, bounds, PopoverPlacement::Above, 1.0);
        let arrow = popover_arrow(anchor, panel, PopoverPlacement::Above);
        assert!(arrow.x >= panel.x + 18.0 && arrow.x <= panel.right() - 18.0);
        // The clamped panel starts at bounds.x = 0 but the anchor centre (20) is still inside
        // its left inset, so the arrow points at it rather than sitting on the panel edge.
        assert_f32_close(arrow.x, anchor.center_x());
        // An anchor pushed even further left makes the arrow clamp to the panel's inset.
        let far_left = Rect::new(-60.0, 400.0, 20.0, 20.0);
        let (panel, _) =
            choose_popover_rect(far_left, 248.0, 96.0, bounds, PopoverPlacement::Above, 1.0);
        let arrow = popover_arrow(far_left, panel, PopoverPlacement::Above);
        assert_f32_close(panel.x, 0.0);
        assert_f32_close(arrow.x, panel.x + 18.0);
    }

    #[test]
    fn sheet_frame_content_ready_tracks_reveal_threshold() {
        let options = SheetOptions::new("t", "s", 440.0, 260.0);
        assert!(!SheetFrame::default().content_ready);
        for (p, expected) in [
            (0.0, false),
            (0.004, false),
            (0.005, false),
            (0.5, false),
            (0.994, false),
            (0.995, true),
            (1.0, true),
            (1.2, true),
        ] {
            let frame = sheet_geometry(1280.0, 800.0, &options, p);
            assert_eq!(frame.content_ready, expected, "sheet progress {p}");
            if p > 0.004 {
                // Geometry is still returned before the reveal is complete.
                assert!(frame.sheet.w > 0.0 && frame.content.h > 0.0);
                assert!(frame.cancel.w > 0.0 && frame.confirm.w > 0.0);
            }
            if p == 0.0 || p == 0.004 {
                assert_eq!(frame, SheetFrame::default());
            }
        }
        // Just below and exactly at the threshold keep identical geometry; only the flag flips.
        let below = sheet_geometry(1280.0, 800.0, &options, 0.994);
        let at = sheet_geometry(1280.0, 800.0, &options, 0.995);
        assert!(!below.content_ready && at.content_ready);
        assert!(below.sheet.x != 0.0 || below.sheet.y != 0.0);
        assert_ne!(at.sheet, below.sheet);
    }

    #[test]
    fn popover_frame_content_ready_tracks_reveal_threshold() {
        let anchor = Rect::new(300.0, 400.0, 100.0, 32.0);
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        assert!(!PopoverFrame::default().content_ready);
        for (p, expected) in [
            (0.0, false),
            (0.004, false),
            (0.005, false),
            (0.5, false),
            (0.994, false),
            (0.995, true),
            (1.0, true),
            (1.2, true),
        ] {
            let frame = popover_frame_at(anchor, 248.0, 96.0, true, p);
            assert_eq!(frame.content_ready, expected, "popover progress {p}");
            if p > 0.004 {
                assert!(frame.panel.w > 0.0 && frame.content.h > 0.0);
            }
            if p == 0.0 || p == 0.004 {
                assert_eq!(frame, PopoverFrame::default());
            }
            let (_, _, placed) = placed_popover_geometry(
                anchor,
                248.0,
                96.0,
                bounds,
                PopoverPlacement::Auto,
                true,
                p,
            );
            assert_eq!(
                placed.content_ready, expected,
                "placed popover progress {p}"
            );
            if p > 0.004 {
                assert!(placed.panel.w > 0.0 && placed.content.h > 0.0);
            }
        }
        // The 0.995 frame still carries the full content geometry and title strip.
        let ready = popover_frame_at(anchor, 248.0, 96.0, true, CONTENT_REVEAL_THRESHOLD);
        assert!(ready.content_ready);
        assert!(ready.panel.w > 0.0 && ready.content.w > 0.0 && ready.title.w > 0.0);
    }

    #[test]
    fn place_tooltip_flips_below_when_above_space_is_insufficient() {
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        // 20 dp above, 580 dp below: 28 + 10 does not fit above -> flips below.
        let (rect, resolved) = place_tooltip(
            400.0,
            20.0,
            120.0,
            28.0,
            bounds,
            PopoverPlacement::Auto,
            1.0,
        );
        assert_eq!(resolved, PopoverPlacement::Below);
        assert_rect_close(rect, Rect::new(340.0, 30.0, 120.0, 28.0));
        assert_rect_inside(rect, bounds);

        // Room above (48 >= 38) wins even though the space below is larger.
        let (above, resolved) = place_tooltip(
            400.0,
            48.0,
            120.0,
            28.0,
            bounds,
            PopoverPlacement::Auto,
            1.0,
        );
        assert_eq!(resolved, PopoverPlacement::Above);
        assert_rect_close(above, Rect::new(340.0, 10.0, 120.0, 28.0));

        // Fixed Above near the top clamps to bounds.y without flipping.
        let (clamped, resolved) = place_tooltip(
            400.0,
            12.0,
            120.0,
            28.0,
            bounds,
            PopoverPlacement::Above,
            1.0,
        );
        assert_eq!(resolved, PopoverPlacement::Above);
        assert_rect_close(clamped, Rect::new(340.0, 0.0, 120.0, 28.0));
        // Fixed Below near the bottom clamps to bounds.bottom() - height.
        let (clamped, resolved) = place_tooltip(
            400.0,
            590.0,
            120.0,
            28.0,
            bounds,
            PopoverPlacement::Below,
            1.0,
        );
        assert_eq!(resolved, PopoverPlacement::Below);
        assert_rect_close(clamped, Rect::new(340.0, 572.0, 120.0, 28.0));
    }

    #[test]
    fn place_tooltip_centres_and_clamps_x_and_clamps_into_any_bounds() {
        let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
        // Centred at x = 400 -> 400 - 60 = 340; raw above y = 300 - 28 - 10 = 262.
        let (centred, resolved) = place_tooltip(
            400.0,
            300.0,
            120.0,
            28.0,
            bounds,
            PopoverPlacement::Auto,
            1.0,
        );
        assert_eq!(resolved, PopoverPlacement::Above);
        assert_rect_close(centred, Rect::new(340.0, 262.0, 120.0, 28.0));
        // Near the left edge: 5 - 60 = -55 -> clamped to bounds.x = 0.
        let (left, _) = place_tooltip(5.0, 300.0, 120.0, 28.0, bounds, PopoverPlacement::Auto, 1.0);
        assert_rect_close(left, Rect::new(0.0, 262.0, 120.0, 28.0));
        // Near the right edge: 795 - 60 = 735 -> clamped to 800 - 120 = 680.
        let (right, _) = place_tooltip(
            795.0,
            300.0,
            120.0,
            28.0,
            bounds,
            PopoverPlacement::Auto,
            1.0,
        );
        assert_rect_close(right, Rect::new(680.0, 262.0, 120.0, 28.0));

        // Non-zero-origin bounds: every placed pill stays inside them.
        let offset_bounds = Rect::new(50.0, 40.0, 300.0, 200.0);
        for x in [50.0, 60.0, 200.0, 340.0, 350.0] {
            for y in [40.0, 50.0, 140.0, 230.0, 240.0] {
                for placement in [
                    PopoverPlacement::Above,
                    PopoverPlacement::Below,
                    PopoverPlacement::Auto,
                ] {
                    let (rect, resolved) =
                        place_tooltip(x, y, 120.0, 28.0, offset_bounds, placement, 1.0);
                    assert!(
                        resolved == PopoverPlacement::Above || resolved == PopoverPlacement::Below
                    );
                    assert_rect_inside(rect, offset_bounds);
                }
            }
        }

        // Mid-fade starts 3 dp closer to the anchor and settles at the final position.
        let (fading, _) = place_tooltip(
            400.0,
            300.0,
            120.0,
            28.0,
            bounds,
            PopoverPlacement::Above,
            0.0,
        );
        assert_rect_close(fading, Rect::new(340.0, 265.0, 120.0, 28.0));
        let (settled, _) = place_tooltip(
            400.0,
            300.0,
            120.0,
            28.0,
            bounds,
            PopoverPlacement::Above,
            1.0,
        );
        assert_rect_close(settled, Rect::new(340.0, 262.0, 120.0, 28.0));

        // A pill wider than bounds keeps its measured width and pins to bounds.x.
        let narrow = Rect::new(20.0, 0.0, 80.0, 600.0);
        let (pinned, _) = place_tooltip(
            40.0,
            300.0,
            320.0,
            28.0,
            narrow,
            PopoverPlacement::Auto,
            1.0,
        );
        assert_rect_close(pinned, Rect::new(20.0, 262.0, 320.0, 28.0));
    }
}
