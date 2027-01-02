//! Data visualization, media, drag/reorder, swipe-action, accordion, pagination & badge views:
//! - `GlassBarChart`, `GlassAreaChart`, `GlassDonutChart` (Swift Charts parity)
//! - `GlassImageFrame` (`AsyncImage`-style placeholder/loading/loaded/error surface)
//! - `GlassDropZone` (dashed file drag-and-drop upload zone)
//! - `GlassSwipeRow` (`swipeActionsContainer` leading/trailing reveal actions)
//! - `GlassReorderList` (`LazyVStack` drag-to-reorder visual indicator & lifted card)
//! - `GlassAccordion` (multi-section mutually exclusive collapsible container)
//! - `GlassPagination` (page indicator `< 1 2 3 ... N >`)
//! - `GlassBadgeOverlay` (`.badge(_:)` dot / count pill overlay)
//! - `GlassVirtualGrid` (viewport-culled `LazyVGrid` helper using `GridLayout`)

use glass_core::{ColorF, GlassSurfaceRole, GridLayout, Rect};
use glass_win::GlassEngine;
use windows::core::Interface;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED,
    D2D1_FIGURE_END_OPEN, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL, D2D1_CAP_STYLE_ROUND,
    D2D1_DASH_STYLE_DASH, D2D1_STROKE_STYLE_PROPERTIES1, D2D1_SWEEP_DIRECTION_CLOCKWISE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows_numerics::Vector2;

use crate::primitives::{
    concentric_radius, draw_icon, draw_text, fill_rect, fill_rrect, stroke_rrect, GlassContext,
    Icon,
};

pub struct GlassBarChart;

/// Vertical domain for a signed column chart: every finite value plus the `0.0` baseline.
/// Returns `None` when there is no finite non-zero value (nothing to draw).
fn signed_bar_domain(values: &[f32]) -> Option<(f32, f32)> {
    let mut lo = 0.0_f32;
    let mut hi = 0.0_f32;
    let mut has_nonzero = false;
    for &v in values {
        if v.is_finite() {
            lo = lo.min(v);
            hi = hi.max(v);
            has_nonzero |= v != 0.0;
        }
    }
    has_nonzero.then_some((lo, hi))
}

/// Y coordinate of the zero baseline inside `rect` for a domain that spans `0.0`.
fn signed_zero_baseline_y(rect: Rect, lo: f32, hi: f32) -> f32 {
    let span = (hi - lo).max(0.001);
    rect.bottom() - ((0.0 - lo) / span) * rect.h
}

/// Vertical layout `(top_y, height, magnitude_fraction)` of one signed bar around the zero
/// baseline. Positive values grow upward from the baseline, negative values grow downward.
/// Non-zero magnitudes keep a minimum 3 dp height (clamped to the available half of the chart)
/// so tiny values stay visible; zero, non-finite, and zero-height-rect cases return `None`.
fn signed_bar_vertical(rect: Rect, lo: f32, hi: f32, value: f32) -> Option<(f32, f32, f32)> {
    if !value.is_finite() || !lo.is_finite() || !hi.is_finite() {
        return None;
    }
    let lo = lo.min(0.0).min(hi);
    let hi = hi.max(0.0).max(lo);
    let span = hi - lo;
    if span <= 0.0 || value == 0.0 {
        return None;
    }
    let base_y = signed_zero_baseline_y(rect, lo, hi);
    let y_of = |v: f32| rect.bottom() - ((v.clamp(lo, hi) - lo) / span) * rect.h;
    let (raw_h, available) = if value > 0.0 {
        ((base_y - y_of(value)).max(0.0), (base_y - rect.y).max(0.0))
    } else {
        (
            (y_of(value) - base_y).max(0.0),
            (rect.bottom() - base_y).max(0.0),
        )
    };
    let h = raw_h.max(3.0).min(available);
    if h <= 0.0 {
        return None;
    }
    let top_y = if value > 0.0 { base_y - h } else { base_y };
    let max_abs = lo.abs().max(hi.abs()).max(f32::MIN_POSITIVE);
    let fraction = (value.abs() / max_abs).clamp(0.0, 1.0);
    Some((top_y, h, fraction))
}

impl GlassBarChart {
    /// Crisp vertical bar chart with rounded caps and optional labels.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        values: &[f32],
        color: Option<ColorF>,
    ) {
        if values.is_empty() {
            return;
        }
        let col = color.unwrap_or(ctx.accent);
        let max_v = values.iter().copied().fold(0.001_f32, f32::max);
        let gap = 5.0;
        let bw =
            ((rect.w - gap * values.len().saturating_sub(1) as f32) / values.len() as f32).max(3.0);
        for (i, &v) in values.iter().enumerate() {
            let frac = (v / max_v).clamp(0.0, 1.0);
            let h = (rect.h * frac).max(3.0);
            let br = Rect::new(rect.x + i as f32 * (bw + gap), rect.bottom() - h, bw, h);
            let alpha = 0.45 + 0.55 * frac;
            fill_rrect(engine, br, (bw * 0.4).min(5.0), col.with_alpha(alpha));
        }
    }

    /// Signed column chart with a shared zero baseline: positive bars rise from zero, negative
    /// bars hang below it (never rendered as upward columns).
    ///
    /// The vertical domain always includes `0.0`, so all-positive data grows from the bottom
    /// edge, all-negative data hangs from the top edge, and mixed data shares one baseline
    /// (e.g. `[-10, 30]` puts zero at 75% of `rect.h`). Bars keep the rounded-cap style and
    /// magnitude-based alpha of [`Self::draw`]; finite zero values draw no bar and non-finite
    /// entries are skipped. Empty or all-zero input draws nothing.
    ///
    /// Like [`Self::draw`], this paints into the **current** Direct2D target: call it inside an
    /// active `begin_d2d`/`end_d2d` pair or wrap it in `d2d_session`.
    pub fn draw_signed(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        values: &[f32],
        color: Option<ColorF>,
    ) {
        let Some((lo, hi)) = signed_bar_domain(values) else {
            return;
        };
        let col = color.unwrap_or(ctx.accent);
        let gap = 5.0;
        let bw =
            ((rect.w - gap * values.len().saturating_sub(1) as f32) / values.len() as f32).max(3.0);
        for (i, &v) in values.iter().enumerate() {
            let Some((top_y, h, fraction)) = signed_bar_vertical(rect, lo, hi, v) else {
                continue;
            };
            let br = Rect::new(rect.x + i as f32 * (bw + gap), top_y, bw, h);
            let alpha = 0.45 + 0.55 * fraction;
            fill_rrect(engine, br, (bw * 0.4).min(5.0), col.with_alpha(alpha));
        }
    }
}

pub struct GlassAreaChart;

/// Shared vertical domain `(min, max)` for a multi-series area chart: every finite sample from
/// every series, optionally widened to include the `0.0` zero baseline. `None` when no finite
/// sample exists.
fn area_series_domain(series: &[(&[f32], ColorF)], zero_baseline: bool) -> Option<(f32, f32)> {
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for (values, _) in series {
        for &v in *values {
            if v.is_finite() {
                min_v = min_v.min(v);
                max_v = max_v.max(v);
            }
        }
    }
    if !min_v.is_finite() || !max_v.is_finite() {
        return None;
    }
    if zero_baseline {
        min_v = min_v.min(0.0);
        max_v = max_v.max(0.0);
    }
    Some((min_v, max_v))
}

/// Paints one filled area + crisp line series against a caller-supplied vertical domain.
/// `values` must contain at least two finite samples; the caller owns the D2D session.
fn draw_area_series(
    engine: &GlassEngine,
    ctx: &GlassContext,
    rect: Rect,
    values: &[f32],
    col: ColorF,
    min_v: f32,
    span: f32,
) {
    let step_x = rect.w / (values.len() - 1) as f32;
    // Shared plot mapping for the fill and the stroke (2 dp inset at top/bottom).
    let y_of = |v: f32| rect.bottom() - ((v - min_v) / span) * (rect.h - 4.0) - 2.0;

    if let Ok(geo) = unsafe { engine.d2d_factory.CreatePathGeometry() } {
        if let Ok(sink) = unsafe { geo.Open() } {
            unsafe {
                sink.BeginFigure(
                    Vector2 {
                        X: rect.x,
                        Y: rect.bottom(),
                    },
                    D2D1_FIGURE_BEGIN_FILLED,
                );
                for (i, &v) in values.iter().enumerate() {
                    sink.AddLine(Vector2 {
                        X: rect.x + i as f32 * step_x,
                        Y: y_of(v),
                    });
                }
                sink.AddLine(Vector2 {
                    X: rect.right(),
                    Y: rect.bottom(),
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
            }
        }
        if let Ok(fb) = engine.brush(col.with_alpha(if ctx.is_dark { 0.24 } else { 0.16 })) {
            unsafe { engine.d2d_dc.FillGeometry(&geo, &fb, None) };
        }
    }
    if let Ok(lb) = engine.brush(col) {
        for i in 0..values.len() - 1 {
            unsafe {
                engine.d2d_dc.DrawLine(
                    Vector2 {
                        X: rect.x + i as f32 * step_x,
                        Y: y_of(values[i]),
                    },
                    Vector2 {
                        X: rect.x + (i + 1) as f32 * step_x,
                        Y: y_of(values[i + 1]),
                    },
                    &lb,
                    1.8,
                    None,
                )
            };
        }
    }
}

impl GlassAreaChart {
    /// Smooth filled area + crisp line chart (Swift Charts `AreaMark` + `LineMark`).
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        values: &[f32],
        color: Option<ColorF>,
    ) {
        if values.len() < 2 {
            return;
        }
        let col = color.unwrap_or(ctx.accent);
        let min_v = values.iter().copied().fold(f32::INFINITY, f32::min);
        let max_v = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let span = (max_v - min_v).max(0.001);
        draw_area_series(engine, ctx, rect, values, col, min_v, span);
    }

    /// Multi-series area chart sharing one vertical domain across every series.
    ///
    /// The shared domain is computed from all finite samples of all series, so values from
    /// different series (for example income vs. expense, or this month vs. last month) are
    /// directly comparable. With `zero_baseline = true` the domain is widened to include
    /// `0.0`, making all-positive series grow from a true zero baseline and all-negative
    /// series hang from it. Each series is then painted in the same style as [`Self::draw`]
    /// (filled area + 1.8 dp line in its own color, with the same light/dark fill alpha).
    ///
    /// Empty input, empty series, series with fewer than two samples, and non-finite samples
    /// are skipped safely. Like [`Self::draw`], this paints into the **current** Direct2D
    /// target: call it inside an active `begin_d2d`/`end_d2d` pair or wrap it in
    /// `d2d_session`.
    pub fn draw_shared(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        series: &[(&[f32], ColorF)],
        zero_baseline: bool,
    ) {
        let Some((min_v, max_v)) = area_series_domain(series, zero_baseline) else {
            return;
        };
        let span = (max_v - min_v).max(0.001);
        for &(values, col) in series {
            if values.len() < 2 || values.iter().any(|v| !v.is_finite()) {
                continue;
            }
            draw_area_series(engine, ctx, rect, values, col, min_v, span);
        }
    }
}

pub struct GlassDonutChart;

impl GlassDonutChart {
    /// Vector donut chart (`SectorMark` parity).
    pub fn draw(
        engine: &GlassEngine,
        cx: f32,
        cy: f32,
        radius: f32,
        thickness: f32,
        segments: &[(f32, ColorF)],
    ) {
        let total: f32 = segments.iter().map(|(v, _)| v.max(0.0)).sum();
        if total <= 0.001 {
            return;
        }
        let mut angle = -90.0_f32;
        for &(val, col) in segments {
            let sweep = (val.max(0.0) / total) * 356.0;
            if sweep < 1.0 {
                continue;
            }
            let a0 = angle.to_radians();
            let a1 = (angle + sweep).to_radians();
            let p0 = Vector2 {
                X: cx + radius * a0.cos(),
                Y: cy + radius * a0.sin(),
            };
            let p1 = Vector2 {
                X: cx + radius * a1.cos(),
                Y: cy + radius * a1.sin(),
            };
            if let Ok(geo) = unsafe { engine.d2d_factory.CreatePathGeometry() } {
                if let Ok(sink) = unsafe { geo.Open() } {
                    unsafe {
                        sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddArc(&D2D1_ARC_SEGMENT {
                            point: p1,
                            size: D2D_SIZE_F {
                                width: radius,
                                height: radius,
                            },
                            rotationAngle: 0.0,
                            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                            arcSize: if sweep > 180.0 {
                                D2D1_ARC_SIZE_LARGE
                            } else {
                                D2D1_ARC_SIZE_SMALL
                            },
                        });
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                }
                if let Ok(b) = engine.brush(col) {
                    unsafe { engine.d2d_dc.DrawGeometry(&geo, &b, thickness, None) };
                }
            }
            angle += sweep + 1.5;
        }
    }
}

/// Visual state for `GlassImageFrame` (`AsyncImage` parity).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImageLoadState {
    Empty,
    Loading(f32),   // animation phase
    Loaded(ColorF), // representative tint / placeholder preview color
    Failed,
}

pub struct GlassImageFrame;

impl GlassImageFrame {
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        radius: f32,
        state: ImageLoadState,
        caption: Option<&str>,
    ) {
        engine.begin_d2d(None, None);
        match state {
            ImageLoadState::Empty => {
                fill_rrect(engine, rect, radius, ctx.subtle_fill());
                if let Ok(b) = engine.brush(ctx.txt_secondary().with_alpha(0.55)) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        Icon::Bookmark,
                        rect.center_x(),
                        rect.center_y(),
                        20.0,
                        1.5,
                        &b,
                    );
                }
            }
            ImageLoadState::Loading(phase) => {
                let pulse = 0.06 + 0.06 * (phase * 3.0).sin().abs();
                fill_rrect(
                    engine,
                    rect,
                    radius,
                    if ctx.is_dark {
                        ColorF::rgba(1.0, 1.0, 1.0, pulse)
                    } else {
                        ColorF::rgba(0.0, 0.0, 0.0, pulse)
                    },
                );
            }
            ImageLoadState::Loaded(col) => {
                fill_rrect(engine, rect, radius, col);
                if let Some(grad) = crate::primitives::make_linear_gradient(
                    engine,
                    (rect.x, rect.y),
                    (rect.right(), rect.bottom()),
                    &[
                        (0.0, ColorF::rgba(1.0, 1.0, 1.0, 0.22)),
                        (1.0, ColorF::rgba(0.0, 0.0, 0.0, 0.20)),
                    ],
                ) {
                    unsafe {
                        engine.d2d_dc.FillRoundedRectangle(
                            &crate::primitives::d2d_rrect(rect, radius),
                            &grad,
                        )
                    };
                }
            }
            ImageLoadState::Failed => {
                fill_rrect(
                    engine,
                    rect,
                    radius,
                    ColorF::from_hex(0xEF4444).with_alpha(0.10),
                );
                if let Ok(b) = engine.brush(ColorF::from_hex(0xEF4444)) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        Icon::Warning,
                        rect.center_x(),
                        rect.center_y(),
                        18.0,
                        1.6,
                        &b,
                    );
                }
            }
        }
        stroke_rrect(engine, rect, radius, ctx.card_border(), 1.0);
        engine.end_d2d();

        if let Some(cap) = caption {
            let strip = Rect::new(
                rect.x + 6.0,
                rect.bottom() - 26.0,
                (rect.w - 12.0).max(16.0),
                20.0,
            );
            let glass = ctx
                .theme
                .resolve_role_with_reduce(GlassSurfaceRole::Chrome, ctx.is_dark, ctx.reduce_transparency);
            engine.draw_glass_dp(
                ctx.backdrop,
                strip,
                concentric_radius(radius, 6.0, strip),
                &glass,
                ctx.is_dark,
                ctx.appears_active,
                false,
                (0.0, 0.0),
                None,
            );
            engine.begin_d2d(None, None);
            draw_text(
                engine,
                cap,
                strip,
                9.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            engine.end_d2d();
        }
    }
}

pub struct GlassDropZone;

impl GlassDropZone {
    /// Dashed file drag-and-drop upload area (`onDrop` visual target).
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        title: &str,
        subtitle: &str,
        drag_hover: bool,
    ) {
        let props = D2D1_STROKE_STYLE_PROPERTIES1 {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            dashStyle: D2D1_DASH_STYLE_DASH,
            ..Default::default()
        };
        let stroke = unsafe {
            engine
                .d2d_factory
                .CreateStrokeStyle(&props, None)
                .ok()
                .and_then(|s| s.cast().ok())
        };
        engine.begin_d2d(None, None);
        fill_rrect(
            engine,
            rect,
            12.0,
            if drag_hover {
                ctx.accent.with_alpha(if ctx.is_dark { 0.16 } else { 0.08 })
            } else {
                ctx.subtle_fill().with_alpha(0.03)
            },
        );
        if let Ok(b) = engine.brush(if drag_hover {
            ctx.accent
        } else {
            ctx.txt_secondary().with_alpha(0.45)
        }) {
            unsafe {
                engine.d2d_dc.DrawRoundedRectangle(
                    &crate::primitives::d2d_rrect(rect, 12.0),
                    &b,
                    if drag_hover { 1.6 } else { 1.1 },
                    stroke.as_ref(),
                )
            };
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::Download,
                rect.center_x(),
                rect.center_y() - 12.0,
                18.0,
                1.7,
                &b,
            );
        }
        draw_text(
            engine,
            title,
            Rect::new(rect.x + 12.0, rect.center_y() + 2.0, rect.w - 24.0, 18.0),
            11.0,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            if drag_hover {
                ctx.accent
            } else {
                ctx.txt_primary()
            },
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            subtitle,
            Rect::new(rect.x + 12.0, rect.center_y() + 18.0, rect.w - 24.0, 14.0),
            9.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
    }
}

pub struct GlassSwipeRow;

impl GlassSwipeRow {
    /// SwiftUI 27 `swipeActionsContainer` row revealing trailing action pills when `swipe_offset < 0`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        title: &str,
        swipe_offset: f32, // negative = reveal trailing actions
        actions: &[(&str, ColorF)],
    ) -> Vec<Rect> {
        let mut act_rects = Vec::with_capacity(actions.len());
        engine.begin_d2d(None, None);
        let clip_rc = crate::primitives::d2d_rect(rect);
        unsafe {
            engine.d2d_dc.PushAxisAlignedClip(
                &clip_rc,
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED,
            );
        }
        let aw = 58.0;
        let reveal = (-swipe_offset).clamp(0.0, actions.len() as f32 * aw);
        for (i, (lbl, col)) in actions.iter().enumerate() {
            let ar = Rect::new(
                rect.right() - (i + 1) as f32 * aw,
                rect.y + 2.0,
                aw - 3.0,
                rect.h - 4.0,
            );
            act_rects.push(ar);
            if reveal > 4.0 {
                fill_rrect(engine, ar, concentric_radius(9.0, 2.0, ar), *col);
                draw_text(
                    engine,
                    lbl,
                    ar,
                    10.0,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    ColorF::WHITE,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
            }
        }
        let fg_r = Rect::new(rect.x, rect.y, (rect.w - reveal).max(0.0), rect.h);
        if fg_r.w > 8.0 {
            fill_rrect(engine, fg_r, 9.0, ctx.card_bg());
            stroke_rrect(engine, fg_r, 9.0, ctx.card_border(), 0.9);
            draw_text(
                engine,
                title,
                Rect::new(fg_r.x + 12.0, fg_r.y, (fg_r.w - 20.0).max(0.0), fg_r.h),
                11.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        unsafe {
            engine.d2d_dc.PopAxisAlignedClip();
        }
        engine.end_d2d();
        act_rects
    }
}

pub struct GlassReorderList;

impl GlassReorderList {
    /// Renders a drag-to-reorder row list with grip handles & live insertion indicator line.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        items: &[&str],
        dragging_idx: Option<usize>,
        insert_before: Option<usize>,
    ) -> Vec<Rect> {
        Self::draw_interactive(engine, ctx, rect, items, dragging_idx, insert_before, None)
    }

    pub fn draw_interactive(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        items: &[&str],
        dragging_idx: Option<usize>,
        insert_before: Option<usize>,
        hovered_idx: Option<usize>,
    ) -> Vec<Rect> {
        let row_h = 28.0;
        let gap = 4.0;
        let mut rects = Vec::with_capacity(items.len());
        engine.begin_d2d(None, None);
        for (i, label) in items.iter().enumerate() {
            let rr = Rect::new(rect.x, rect.y + i as f32 * (row_h + gap), rect.w, row_h);
            rects.push(rr);
            if insert_before == Some(i) {
                fill_rect(engine, Rect::new(rr.x, rr.y - 2.5, rr.w, 2.0), ctx.accent);
                fill_rrect(
                    engine,
                    Rect::new(rr.x - 2.0, rr.y - 4.5, 6.0, 6.0),
                    3.0,
                    ctx.accent,
                );
            }
            let lifted = dragging_idx == Some(i);
            let hov = !lifted && hovered_idx == Some(i);
            fill_rrect(
                engine,
                rr,
                8.0,
                if lifted {
                    ctx.accent.with_alpha(if ctx.is_dark { 0.24 } else { 0.12 })
                } else if hov {
                    if ctx.is_dark {
                        ColorF::rgba(1.0, 1.0, 1.0, 0.11)
                    } else {
                        ColorF::rgba(0.0, 0.0, 0.0, 0.075)
                    }
                } else {
                    ctx.subtle_fill()
                },
            );
            if lifted {
                stroke_rrect(engine, rr, 8.0, ctx.accent, 1.1);
            }
            // Minimalist 3-bar grip icon on trailing edge
            for g in 0..3 {
                fill_rect(
                    engine,
                    Rect::new(
                        rr.right() - 18.0,
                        rr.center_y() - 4.0 + g as f32 * 4.0,
                        10.0,
                        1.4,
                    ),
                    ctx.txt_secondary().with_alpha(0.55),
                );
            }
            draw_text(
                engine,
                label,
                Rect::new(rr.x + 12.0, rr.y, rr.w - 38.0, rr.h),
                11.0,
                if lifted {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_MEDIUM
                },
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        engine.end_d2d();
        rects
    }
}

pub struct GlassAccordion;

impl GlassAccordion {
    /// Mutually exclusive multi-section collapsible container returning header hit rects.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        sections: &[(&str, &str)],
        open_idx: Option<usize>,
    ) -> Vec<Rect> {
        let ts: Vec<f32> = (0..sections.len())
            .map(|i| if open_idx == Some(i) { 1.0 } else { 0.0 })
            .collect();
        Self::draw_animated(engine, ctx, rect, sections, &ts)
    }

    /// Spring-animated accordion accepting per-section `expand_ts` (`0.0` closed .. `1.0` open).
    pub fn draw_animated(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        sections: &[(&str, &str)],
        expand_ts: &[f32],
    ) -> Vec<Rect> {
        let mut y = rect.y;
        let mut headers = Vec::with_capacity(sections.len());
        engine.begin_d2d(None, None);
        for (i, (title, body)) in sections.iter().enumerate() {
            let t = expand_ts.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
            let h = 30.0 + 34.0 * t;
            let sr = Rect::new(rect.x, y, rect.w, h);
            let hr = Rect::new(rect.x, y, rect.w, 30.0);
            headers.push(hr);
            fill_rrect(
                engine,
                sr,
                9.0,
                if ctx.is_dark {
                    ColorF::rgba(1.0, 1.0, 1.0, 0.04)
                } else {
                    ColorF::rgba(0.0, 0.0, 0.0, 0.025)
                },
            );
            stroke_rrect(engine, sr, 9.0, ctx.card_border(), 0.9);
            if let Ok(b) = engine.brush(if t > 0.5 {
                ctx.accent
            } else {
                ctx.txt_secondary()
            }) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    if t > 0.5 {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    },
                    hr.x + 14.0,
                    hr.center_y(),
                    9.5,
                    1.7,
                    &b,
                );
            }
            draw_text(
                engine,
                title,
                Rect::new(hr.x + 28.0, hr.y, hr.w - 38.0, hr.h),
                11.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            if t > 0.05 {
                let clip_rc = crate::primitives::d2d_rect(Rect::new(
                    sr.x,
                    hr.bottom(),
                    sr.w,
                    (h - 30.0).max(0.0),
                ));
                unsafe {
                    engine.d2d_dc.PushAxisAlignedClip(
                        &clip_rc,
                        windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED,
                    );
                }
                fill_rect(
                    engine,
                    Rect::new(sr.x + 12.0, hr.bottom(), sr.w - 24.0, 1.0),
                    ctx.separator().with_alpha(t),
                );
                draw_text(
                    engine,
                    body,
                    Rect::new(sr.x + 12.0, hr.bottom() + 4.0, sr.w - 24.0, 26.0),
                    10.0,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    ctx.txt_secondary().with_alpha(t),
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    true,
                );
                unsafe {
                    engine.d2d_dc.PopAxisAlignedClip();
                }
            }
            y += h + 5.0;
        }
        engine.end_d2d();
        headers
    }
}

pub struct GlassPagination;

impl GlassPagination {
    /// Page indicator bar `< 1 2 3 ... N >`; returns `(prev, next, page_rects[(page, rect)])`.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        current: usize,
        total: usize,
    ) -> (Rect, Rect, Vec<(usize, Rect)>) {
        Self::draw_animated(engine, ctx, rect, current as f32, current, total)
    }

    /// Returns the real 0-based page numbers to show in a pagination bar.
    ///
    /// - `total_pages == 0` returns an empty vector.
    /// - `max_visible` is treated as at least `1`.
    /// - When `total_pages <= max_visible`, every page `0..total_pages` is returned.
    /// - Otherwise a contiguous window of exactly `max_visible` pages is returned. The window
    ///   is centred on `current` (`current - max_visible / 2`) as far as the page range allows,
    ///   so it always contains the clamped current page and never runs past either end.
    ///
    /// Examples: `(10, 0, 5) == [0, 1, 2, 3, 4]`, `(10, 5, 5) == [3, 4, 5, 6, 7]`,
    /// `(10, 9, 5) == [5, 6, 7, 8, 9]`.
    pub fn page_window(total_pages: usize, current: usize, max_visible: usize) -> Vec<usize> {
        if total_pages == 0 {
            return Vec::new();
        }
        let max_visible = max_visible.max(1);
        if total_pages <= max_visible {
            return (0..total_pages).collect();
        }
        let cur = current.min(total_pages - 1);
        let start = cur
            .saturating_sub(max_visible / 2)
            .min(total_pages - max_visible);
        (start..start + max_visible).collect()
    }

    /// Pagination bar with a sliding window of **real, 0-based page buttons**.
    ///
    /// The visible page buttons come from [`Self::page_window`], so the bar stays compact
    /// (`<= max_visible` page buttons) no matter how many pages exist. Returns
    /// `(prev_rect, next_rect, page_rects)` where every `(page, rect)` carries the real 0-based
    /// page index — use it directly for hit-testing, data loading, or scrolling. `current` is
    /// clamped into the page range and highlighted with the accent pill; `prev`/`next` are
    /// enabled only when a previous/next page exists. Like the existing pagination methods,
    /// `total == 0` clamps to a single page `0`.
    pub fn draw_windowed(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        current: usize,
        total: usize,
        max_visible: usize,
    ) -> (Rect, Rect, Vec<(usize, Rect)>) {
        let total = total.max(1);
        let cur = current.min(total - 1);
        let pages = Self::page_window(total, cur, max_visible);
        let btn = 24.0;
        let gap = 4.0;
        let prev = Rect::new(rect.x, rect.center_y() - btn * 0.5, btn, btn);
        let start_x = prev.right() + gap;
        let mut page_rects = Vec::with_capacity(pages.len());
        engine.begin_d2d(None, None);
        fill_rrect(engine, prev, 12.0, ctx.subtle_fill());
        if let Ok(b) = engine.brush(if cur > 0 {
            ctx.txt_primary()
        } else {
            ctx.txt_secondary().with_alpha(0.35)
        }) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::ChevronLeft,
                prev.center_x(),
                prev.center_y(),
                9.0,
                1.7,
                &b,
            );
        }
        for (slot, &page) in pages.iter().enumerate() {
            let pr = Rect::new(
                start_x + slot as f32 * (btn + gap),
                rect.center_y() - btn * 0.5,
                btn,
                btn,
            );
            page_rects.push((page, pr));
            let active = page == cur;
            if active {
                fill_rrect(engine, pr, 12.0, ctx.accent);
            }
            draw_text(
                engine,
                &(page + 1).to_string(),
                pr,
                10.5,
                if active {
                    DWRITE_FONT_WEIGHT_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_MEDIUM
                },
                if active {
                    ColorF::WHITE
                } else {
                    ctx.txt_primary()
                },
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        let next = Rect::new(
            start_x + pages.len() as f32 * (btn + gap),
            rect.center_y() - btn * 0.5,
            btn,
            btn,
        );
        fill_rrect(engine, next, 12.0, ctx.subtle_fill());
        if let Ok(b) = engine.brush(if cur + 1 < total {
            ctx.txt_primary()
        } else {
            ctx.txt_secondary().with_alpha(0.35)
        }) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::ChevronRight,
                next.center_x(),
                next.center_y(),
                9.0,
                1.7,
                &b,
            );
        }
        engine.end_d2d();
        (prev, next, page_rects)
    }

    /// Spring-animated pagination bar whose active circle pill glides smoothly along `pill_pos`.
    pub fn draw_animated(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        pill_pos: f32,
        current: usize,
        total: usize,
    ) -> (Rect, Rect, Vec<(usize, Rect)>) {
        let total = total.max(1);
        let cur = current.min(total - 1);
        let btn = 24.0;
        let gap = 4.0;
        let prev = Rect::new(rect.x, rect.center_y() - btn * 0.5, btn, btn);
        let start_x = prev.right() + gap;
        let max_show = total.min(5);
        let mut pages = Vec::with_capacity(max_show);
        engine.begin_d2d(None, None);
        fill_rrect(engine, prev, 12.0, ctx.subtle_fill());
        if let Ok(b) = engine.brush(if cur > 0 {
            ctx.txt_primary()
        } else {
            ctx.txt_secondary().with_alpha(0.35)
        }) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::ChevronLeft,
                prev.center_x(),
                prev.center_y(),
                9.0,
                1.7,
                &b,
            );
        }
        // Gliding accent pill
        let clamped_pos = pill_pos.clamp(0.0, max_show.saturating_sub(1) as f32);
        let pill_x = start_x + clamped_pos * (btn + gap);
        fill_rrect(
            engine,
            Rect::new(pill_x, rect.center_y() - btn * 0.5, btn, btn),
            12.0,
            ctx.accent,
        );

        for p in 0..max_show {
            let pr = Rect::new(
                start_x + p as f32 * (btn + gap),
                rect.center_y() - btn * 0.5,
                btn,
                btn,
            );
            pages.push((p, pr));
            let active = (p as f32 - clamped_pos).abs() < 0.45;
            draw_text(
                engine,
                &(p + 1).to_string(),
                pr,
                10.5,
                if active {
                    DWRITE_FONT_WEIGHT_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_MEDIUM
                },
                if active {
                    ColorF::WHITE
                } else {
                    ctx.txt_primary()
                },
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        let next = Rect::new(
            start_x + max_show as f32 * (btn + gap),
            rect.center_y() - btn * 0.5,
            btn,
            btn,
        );
        fill_rrect(engine, next, 12.0, ctx.subtle_fill());
        if let Ok(b) = engine.brush(if cur + 1 < total {
            ctx.txt_primary()
        } else {
            ctx.txt_secondary().with_alpha(0.35)
        }) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::ChevronRight,
                next.center_x(),
                next.center_y(),
                9.0,
                1.7,
                &b,
            );
        }
        engine.end_d2d();
        (prev, next, pages)
    }
}

pub struct GlassBadgeOverlay;

impl GlassBadgeOverlay {
    /// SwiftUI `.badge(_:)` overlay dot or pill anchored to the top-right corner of `target`.
    pub fn draw_dot(engine: &GlassEngine, target: Rect, color: ColorF) {
        let r = Rect::new(target.right() - 5.0, target.y - 2.0, 8.0, 8.0);
        fill_rrect(engine, r, 4.0, color);
    }

    pub fn draw_count(engine: &GlassEngine, target: Rect, count: u32, color: ColorF) {
        if count == 0 {
            return;
        }
        let txt = if count > 99 {
            "99+".to_string()
        } else {
            count.to_string()
        };
        let w = (txt.len() as f32 * 6.0 + 7.0).max(15.0);
        let r = Rect::new(target.right() - w * 0.65, target.y - 5.0, w, 15.0);
        fill_rrect(engine, r, 7.5, color);
        draw_text(
            engine,
            &txt,
            r,
            8.5,
            DWRITE_FONT_WEIGHT_BOLD,
            ColorF::WHITE,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
}

pub struct GlassVirtualGrid;

impl GlassVirtualGrid {
    /// Computes the visible row range for uniform rows (inclusive start, exclusive end)
    /// including one row of overscan. Use with `GlassScrollView::visible_range`.
    pub fn visible_row_range(
        scroll_y: f32,
        viewport_h: f32,
        row_h: f32,
        gap_y: f32,
        row_count: usize,
    ) -> std::ops::Range<usize> {
        if row_count == 0 || row_h <= 0.0 {
            return 0..0;
        }
        let pitch = row_h + gap_y.max(0.0);
        let first = ((scroll_y.max(0.0) / pitch).floor() as usize).min(row_count);
        let last = (((scroll_y.max(0.0) + viewport_h.max(0.0)) / pitch).ceil() as usize + 1)
            .min(row_count);
        first..last.max(first)
    }

    /// Returns only the `(item_idx, cell_rect)` pairs intersecting `viewport` (`LazyVGrid` culling).
    #[allow(clippy::too_many_arguments)]
    pub fn visible_cells(
        origin_x: f32,
        origin_y: f32,
        total_w: f32,
        cols: usize,
        row_h: f32,
        gap_x: f32,
        gap_y: f32,
        count: usize,
        viewport: Rect,
    ) -> Vec<(usize, Rect)> {
        GridLayout::fixed(
            origin_x, origin_y, total_w, cols, row_h, gap_x, gap_y, count,
        )
        .into_iter()
        .enumerate()
        .filter(|(_, r)| r.bottom() >= viewport.y && r.y <= viewport.bottom())
        .collect()
    }
}

#[cfg(test)]
mod virtual_grid_tests {
    use super::GlassVirtualGrid;

    #[test]
    fn visible_row_range_includes_overscan_and_clamps() {
        let range = GlassVirtualGrid::visible_row_range(90.0, 100.0, 30.0, 10.0, 40);
        // row pitch 40, scroll 90 → first row floor(2.25)=2, last includes one overscan row.
        assert_eq!(range.start, 2);
        assert!(range.end >= 6);
        assert!(range.end <= 40);
        assert_eq!(
            GlassVirtualGrid::visible_row_range(0.0, 0.0, 30.0, 10.0, 0),
            0..0
        );
    }
}

#[cfg(test)]
mod chart_pagination_tests {
    use super::{
        area_series_domain, signed_bar_domain, signed_bar_vertical, signed_zero_baseline_y,
        GlassPagination,
    };
    use glass_core::{ColorF, Rect};

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1.0e-4
    }

    #[test]
    fn area_shared_domain_spans_all_series_and_optionally_zero() {
        let a = [1.0_f32, 5.0, 3.0];
        let b = [-3.0_f32, 2.0, 0.5];
        let series = [(&a[..], ColorF::WHITE), (&b[..], ColorF::BLACK)];
        assert_eq!(area_series_domain(&series, false), Some((-3.0, 5.0)));
        assert_eq!(area_series_domain(&series, true), Some((-3.0, 5.0)));

        // All-positive series: zero baseline pushes the minimum down to 0.0.
        let pos = [(&a[..], ColorF::WHITE)];
        assert_eq!(area_series_domain(&pos, false), Some((1.0, 5.0)));
        assert_eq!(area_series_domain(&pos, true), Some((0.0, 5.0)));

        // All-negative series: zero baseline pushes the maximum up to 0.0.
        let neg = [(&b[..], ColorF::BLACK)];
        assert_eq!(area_series_domain(&neg, false), Some((-3.0, 2.0)));
        let all_neg = [-1.0_f32, -4.0_f32];
        let all_neg_slices = [(&all_neg[..], ColorF::WHITE)];
        assert_eq!(area_series_domain(&all_neg_slices, true), Some((-4.0, 0.0)));
    }

    #[test]
    fn area_shared_domain_is_safe_for_empty_and_non_finite_input() {
        assert_eq!(area_series_domain(&[], true), None);
        let empty: [f32; 0] = [];
        let empty_only = [(&empty[..], ColorF::WHITE)];
        assert_eq!(area_series_domain(&empty_only, true), None);
        let nans = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
        let bad = [(&nans[..], ColorF::WHITE)];
        assert_eq!(area_series_domain(&bad, true), None);
        // A single finite sample still contributes to the shared domain.
        let single = [2.5_f32];
        let one = [(&single[..], ColorF::WHITE)];
        assert_eq!(area_series_domain(&one, false), Some((2.5, 2.5)));
        assert_eq!(area_series_domain(&one, true), Some((0.0, 2.5)));
    }

    #[test]
    fn signed_bar_domain_always_includes_zero_and_skips_bad_input() {
        assert_eq!(signed_bar_domain(&[2.0, 8.0]), Some((0.0, 8.0)));
        assert_eq!(signed_bar_domain(&[-4.0, -1.0]), Some((-4.0, 0.0)));
        assert_eq!(signed_bar_domain(&[-10.0, 30.0]), Some((-10.0, 30.0)));
        assert_eq!(
            signed_bar_domain(&[-10.0, f32::NAN, 30.0]),
            Some((-10.0, 30.0))
        );
        assert_eq!(signed_bar_domain(&[]), None);
        assert_eq!(signed_bar_domain(&[0.0, 0.0]), None);
        assert_eq!(signed_bar_domain(&[f32::NAN, f32::INFINITY]), None);
    }

    #[test]
    fn signed_bars_use_one_zero_baseline_with_positive_up_and_negative_down() {
        let rect = Rect::new(0.0, 0.0, 100.0, 100.0);
        let (lo, hi) = (-10.0, 30.0);
        assert!(close(signed_zero_baseline_y(rect, lo, hi), 75.0));

        let (top, height, fraction) = signed_bar_vertical(rect, lo, hi, 30.0).unwrap();
        assert!(close(top, 0.0));
        assert!(close(height, 75.0));
        assert!(close(fraction, 1.0));

        // Negative values hang below the same baseline (top == baseline) instead of being
        // clamped to a minimum positive column at the bottom of the chart.
        let (top, height, fraction) = signed_bar_vertical(rect, lo, hi, -10.0).unwrap();
        assert!(close(top, 75.0));
        assert!(close(height, 25.0));
        assert!(close(fraction, 1.0 / 3.0));

        // A negative value that is smaller in magnitude than the tallest bar stays short.
        let (top, height, _) = signed_bar_vertical(rect, lo, hi, -5.0).unwrap();
        assert!(close(top, 75.0));
        assert!(close(height, 12.5));
    }

    #[test]
    fn signed_bars_anchor_at_edges_for_one_sided_data() {
        let rect = Rect::new(10.0, 20.0, 100.0, 100.0);
        // All positive: zero baseline is rect.bottom(), bars rise from it.
        let (lo, hi) = signed_bar_domain(&[2.0, 8.0]).unwrap();
        assert!(close(signed_zero_baseline_y(rect, lo, hi), 120.0));
        let (top, height, _) = signed_bar_vertical(rect, lo, hi, 8.0).unwrap();
        assert!(close(top, 20.0));
        assert!(close(height, 100.0));
        let (top, height, _) = signed_bar_vertical(rect, lo, hi, 2.0).unwrap();
        assert!(close(top, 95.0));
        assert!(close(height, 25.0));

        // All negative: zero baseline is rect.top(), bars hang from it.
        let (lo, hi) = signed_bar_domain(&[-4.0, -2.0]).unwrap();
        assert!(close(signed_zero_baseline_y(rect, lo, hi), 20.0));
        let (top, height, _) = signed_bar_vertical(rect, lo, hi, -4.0).unwrap();
        assert!(close(top, 20.0));
        assert!(close(height, 100.0));
        let (top, height, _) = signed_bar_vertical(rect, lo, hi, -2.0).unwrap();
        assert!(close(top, 20.0));
        assert!(close(height, 50.0));
    }

    #[test]
    fn signed_bar_vertical_handles_zero_tiny_and_bad_values() {
        let rect = Rect::new(0.0, 0.0, 100.0, 100.0);
        let (lo, hi) = (-10.0, 30.0);
        assert!(signed_bar_vertical(rect, lo, hi, 0.0).is_none());
        assert!(signed_bar_vertical(rect, lo, hi, f32::NAN).is_none());
        assert!(signed_bar_vertical(rect, lo, hi, f32::INFINITY).is_none());

        // Tiny magnitudes remain visible (minimum 3 dp) yet never cross the baseline.
        let (lo, hi) = signed_bar_domain(&[100.0, 0.0001, -100.0]).unwrap();
        let (top, height, _) = signed_bar_vertical(rect, lo, hi, 0.0001).unwrap();
        assert!(close(height, 3.0));
        assert!(top < 50.0 && close(top + height, 50.0));
        let (top, height, _) = signed_bar_vertical(rect, lo, hi, -0.0001).unwrap();
        assert!(close(height, 3.0));
        assert!(close(top, 50.0));

        // Degenerate height cannot produce NaN rectangles.
        assert!(signed_bar_vertical(Rect::new(0.0, 0.0, 100.0, 0.0), lo, hi, 1.0).is_none());
    }

    #[test]
    fn page_window_empty_and_small_ranges() {
        assert!(GlassPagination::page_window(0, 0, 5).is_empty());
        assert!(GlassPagination::page_window(0, 99, 1).is_empty());
        assert_eq!(GlassPagination::page_window(1, 0, 5), vec![0]);
        assert_eq!(GlassPagination::page_window(3, 1, 5), vec![0, 1, 2]);
        assert_eq!(GlassPagination::page_window(5, 4, 5), vec![0, 1, 2, 3, 4]);
        assert_eq!(GlassPagination::page_window(3, 99, 5), vec![0, 1, 2]);
    }

    #[test]
    fn page_window_slides_real_page_numbers_at_both_edges() {
        assert_eq!(GlassPagination::page_window(10, 0, 5), vec![0, 1, 2, 3, 4]);
        assert_eq!(GlassPagination::page_window(10, 1, 5), vec![0, 1, 2, 3, 4]);
        assert_eq!(GlassPagination::page_window(10, 2, 5), vec![0, 1, 2, 3, 4]);
        assert_eq!(GlassPagination::page_window(10, 3, 5), vec![1, 2, 3, 4, 5]);
        assert_eq!(GlassPagination::page_window(10, 5, 5), vec![3, 4, 5, 6, 7]);
        assert_eq!(GlassPagination::page_window(10, 8, 5), vec![5, 6, 7, 8, 9]);
        assert_eq!(GlassPagination::page_window(10, 9, 5), vec![5, 6, 7, 8, 9]);
        assert_eq!(GlassPagination::page_window(10, 99, 5), vec![5, 6, 7, 8, 9]);
    }

    #[test]
    fn page_window_clamps_max_visible_to_at_least_one() {
        assert_eq!(GlassPagination::page_window(5, 2, 0), vec![2]);
        assert_eq!(GlassPagination::page_window(5, 2, 1), vec![2]);
        assert_eq!(GlassPagination::page_window(5, 4, 1), vec![4]);
        assert_eq!(GlassPagination::page_window(1, 0, 0), vec![0]);
    }

    #[test]
    fn page_window_is_contiguous_bounded_and_always_contains_current() {
        for total in 0..40_usize {
            for max_visible in 0..12_usize {
                for current in 0..total.max(1) + 2 {
                    let window = GlassPagination::page_window(total, current, max_visible);
                    if total == 0 {
                        assert!(window.is_empty());
                        continue;
                    }
                    let limit = max_visible.max(1);
                    assert!(!window.is_empty());
                    assert!(window.len() <= limit.min(total));
                    if total <= limit {
                        assert_eq!(window, (0..total).collect::<Vec<_>>());
                        continue;
                    }
                    assert_eq!(window.len(), limit);
                    let cur = current.min(total - 1);
                    assert!(
                        window.contains(&cur),
                        "total={total} current={current} max={max_visible} window={window:?}"
                    );
                    assert!(window.iter().all(|&p| p < total));
                    assert!(window.windows(2).all(|w| w[1] == w[0] + 1));
                }
            }
        }
    }
}
