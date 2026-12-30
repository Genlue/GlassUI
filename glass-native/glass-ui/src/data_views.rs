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
use windows::core::Interface;
use windows_numerics::Vector2;

use crate::primitives::{concentric_radius, draw_icon, draw_text, fill_rect, fill_rrect, stroke_rrect, GlassContext, Icon};

pub struct GlassBarChart;

impl GlassBarChart {
    /// Crisp vertical bar chart with rounded caps and optional labels.
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, values: &[f32], color: Option<ColorF>) {
        if values.is_empty() {
            return;
        }
        let col = color.unwrap_or(ctx.accent);
        let max_v = values.iter().copied().fold(0.001_f32, f32::max);
        let gap = 5.0;
        let bw = ((rect.w - gap * values.len().saturating_sub(1) as f32) / values.len() as f32).max(3.0);
        for (i, &v) in values.iter().enumerate() {
            let frac = (v / max_v).clamp(0.0, 1.0);
            let h = (rect.h * frac).max(3.0);
            let br = Rect::new(rect.x + i as f32 * (bw + gap), rect.bottom() - h, bw, h);
            let alpha = 0.45 + 0.55 * frac;
            fill_rrect(engine, br, (bw * 0.4).min(5.0), col.with_alpha(alpha));
        }
    }
}

pub struct GlassAreaChart;

impl GlassAreaChart {
    /// Smooth filled area + crisp line chart (Swift Charts `AreaMark` + `LineMark`).
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, values: &[f32], color: Option<ColorF>) {
        if values.len() < 2 {
            return;
        }
        let col = color.unwrap_or(ctx.accent);
        let min_v = values.iter().copied().fold(f32::INFINITY, f32::min);
        let max_v = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let span = (max_v - min_v).max(0.001);
        let step_x = rect.w / (values.len() - 1) as f32;

        if let Ok(geo) = unsafe { engine.d2d_factory.CreatePathGeometry() } {
            if let Ok(sink) = unsafe { geo.Open() } {
                unsafe {
                    sink.BeginFigure(Vector2 { X: rect.x, Y: rect.bottom() }, D2D1_FIGURE_BEGIN_FILLED);
                    for (i, &v) in values.iter().enumerate() {
                        let px = rect.x + i as f32 * step_x;
                        let py = rect.bottom() - ((v - min_v) / span) * (rect.h - 4.0) - 2.0;
                        sink.AddLine(Vector2 { X: px, Y: py });
                    }
                    sink.AddLine(Vector2 { X: rect.right(), Y: rect.bottom() });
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
                let x0 = rect.x + i as f32 * step_x;
                let y0 = rect.bottom() - ((values[i] - min_v) / span) * (rect.h - 4.0) - 2.0;
                let x1 = rect.x + (i + 1) as f32 * step_x;
                let y1 = rect.bottom() - ((values[i + 1] - min_v) / span) * (rect.h - 4.0) - 2.0;
                unsafe { engine.d2d_dc.DrawLine(Vector2 { X: x0, Y: y0 }, Vector2 { X: x1, Y: y1 }, &lb, 1.8, None) };
            }
        }
    }
}

pub struct GlassDonutChart;

impl GlassDonutChart {
    /// Vector donut chart (`SectorMark` parity).
    pub fn draw(engine: &GlassEngine, cx: f32, cy: f32, radius: f32, thickness: f32, segments: &[(f32, ColorF)]) {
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
            let p0 = Vector2 { X: cx + radius * a0.cos(), Y: cy + radius * a0.sin() };
            let p1 = Vector2 { X: cx + radius * a1.cos(), Y: cy + radius * a1.sin() };
            if let Ok(geo) = unsafe { engine.d2d_factory.CreatePathGeometry() } {
                if let Ok(sink) = unsafe { geo.Open() } {
                    unsafe {
                        sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddArc(&D2D1_ARC_SEGMENT {
                            point: p1,
                            size: D2D_SIZE_F { width: radius, height: radius },
                            rotationAngle: 0.0,
                            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                            arcSize: if sweep > 180.0 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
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
    Loading(f32), // animation phase
    Loaded(ColorF), // representative tint / placeholder preview color
    Failed,
}

pub struct GlassImageFrame;

impl GlassImageFrame {
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, radius: f32, state: ImageLoadState, caption: Option<&str>) {
        engine.begin_d2d(None, None);
        match state {
            ImageLoadState::Empty => {
                fill_rrect(engine, rect, radius, ctx.subtle_fill());
                if let Ok(b) = engine.brush(ctx.txt_secondary().with_alpha(0.55)) {
                    draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Bookmark, rect.center_x(), rect.center_y(), 20.0, 1.5, &b);
                }
            }
            ImageLoadState::Loading(phase) => {
                let pulse = 0.06 + 0.06 * (phase * 3.0).sin().abs();
                fill_rrect(engine, rect, radius, if ctx.is_dark { ColorF::rgba(1.0, 1.0, 1.0, pulse) } else { ColorF::rgba(0.0, 0.0, 0.0, pulse) });
            }
            ImageLoadState::Loaded(col) => {
                fill_rrect(engine, rect, radius, col);
                if let Some(grad) = crate::primitives::make_linear_gradient(
                    engine,
                    (rect.x, rect.y),
                    (rect.right(), rect.bottom()),
                    &[(0.0, ColorF::rgba(1.0, 1.0, 1.0, 0.22)), (1.0, ColorF::rgba(0.0, 0.0, 0.0, 0.20))],
                ) {
                    unsafe { engine.d2d_dc.FillRoundedRectangle(&crate::primitives::d2d_rrect(rect, radius), &grad) };
                }
            }
            ImageLoadState::Failed => {
                fill_rrect(engine, rect, radius, ColorF::from_hex(0xEF4444).with_alpha(0.10));
                if let Ok(b) = engine.brush(ColorF::from_hex(0xEF4444)) {
                    draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Warning, rect.center_x(), rect.center_y(), 18.0, 1.6, &b);
                }
            }
        }
        stroke_rrect(engine, rect, radius, ctx.card_border(), 1.0);
        engine.end_d2d();

        if let Some(cap) = caption {
            let strip = Rect::new(rect.x + 6.0, rect.bottom() - 26.0, (rect.w - 12.0).max(16.0), 20.0);
            let glass = ctx.theme.glass_for_role(GlassSurfaceRole::Chrome, ctx.is_dark);
            engine.draw_glass_dp(ctx.backdrop, strip, concentric_radius(radius, 6.0, strip), &glass, ctx.is_dark, ctx.appears_active, false, (0.0, 0.0), None);
            engine.begin_d2d(None, None);
            draw_text(engine, cap, strip, 9.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
            engine.end_d2d();
        }
    }
}

pub struct GlassDropZone;

impl GlassDropZone {
    /// Dashed file drag-and-drop upload area (`onDrop` visual target).
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, title: &str, subtitle: &str, drag_hover: bool) {
        let props = D2D1_STROKE_STYLE_PROPERTIES1 {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            dashStyle: D2D1_DASH_STYLE_DASH,
            ..Default::default()
        };
        let stroke = unsafe { engine.d2d_factory.CreateStrokeStyle(&props, None).ok().and_then(|s| s.cast().ok()) };
        engine.begin_d2d(None, None);
        fill_rrect(engine, rect, 12.0, if drag_hover { ctx.accent.with_alpha(if ctx.is_dark { 0.16 } else { 0.08 }) } else { ctx.subtle_fill().with_alpha(0.03) });
        if let Ok(b) = engine.brush(if drag_hover { ctx.accent } else { ctx.txt_secondary().with_alpha(0.45) }) {
            unsafe { engine.d2d_dc.DrawRoundedRectangle(&crate::primitives::d2d_rrect(rect, 12.0), &b, if drag_hover { 1.6 } else { 1.1 }, stroke.as_ref()) };
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Download, rect.center_x(), rect.center_y() - 12.0, 18.0, 1.7, &b);
        }
        draw_text(engine, title, Rect::new(rect.x + 12.0, rect.center_y() + 2.0, rect.w - 24.0, 18.0), 11.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, if drag_hover { ctx.accent } else { ctx.txt_primary() }, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, subtitle, Rect::new(rect.x + 12.0, rect.center_y() + 18.0, rect.w - 24.0, 14.0), 9.5, DWRITE_FONT_WEIGHT_MEDIUM, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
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
            let ar = Rect::new(rect.right() - (i + 1) as f32 * aw, rect.y + 2.0, aw - 3.0, rect.h - 4.0);
            act_rects.push(ar);
            if reveal > 4.0 {
                fill_rrect(engine, ar, concentric_radius(9.0, 2.0, ar), *col);
                draw_text(engine, lbl, ar, 10.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, ColorF::WHITE, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
            }
        }
        let fg_r = Rect::new(rect.x, rect.y, (rect.w - reveal).max(0.0), rect.h);
        if fg_r.w > 8.0 {
            fill_rrect(engine, fg_r, 9.0, ctx.card_bg());
            stroke_rrect(engine, fg_r, 9.0, ctx.card_border(), 0.9);
            draw_text(engine, title, Rect::new(fg_r.x + 12.0, fg_r.y, (fg_r.w - 20.0).max(0.0), fg_r.h), 11.5, DWRITE_FONT_WEIGHT_MEDIUM, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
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
                fill_rrect(engine, Rect::new(rr.x - 2.0, rr.y - 4.5, 6.0, 6.0), 3.0, ctx.accent);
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
                    if ctx.is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.11) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.075) }
                } else {
                    ctx.subtle_fill()
                },
            );
            if lifted {
                stroke_rrect(engine, rr, 8.0, ctx.accent, 1.1);
            }
            // Minimalist 3-bar grip icon on trailing edge
            for g in 0..3 {
                fill_rect(engine, Rect::new(rr.right() - 18.0, rr.center_y() - 4.0 + g as f32 * 4.0, 10.0, 1.4), ctx.txt_secondary().with_alpha(0.55));
            }
            draw_text(engine, label, Rect::new(rr.x + 12.0, rr.y, rr.w - 38.0, rr.h), 11.0, if lifted { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_MEDIUM }, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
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
        let ts: Vec<f32> = (0..sections.len()).map(|i| if open_idx == Some(i) { 1.0 } else { 0.0 }).collect();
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
            fill_rrect(engine, sr, 9.0, if ctx.is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.04) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.025) });
            stroke_rrect(engine, sr, 9.0, ctx.card_border(), 0.9);
            if let Ok(b) = engine.brush(if t > 0.5 { ctx.accent } else { ctx.txt_secondary() }) {
                draw_icon(&engine.d2d_dc, &engine.d2d_factory, if t > 0.5 { Icon::ChevronDown } else { Icon::ChevronRight }, hr.x + 14.0, hr.center_y(), 9.5, 1.7, &b);
            }
            draw_text(engine, title, Rect::new(hr.x + 28.0, hr.y, hr.w - 38.0, hr.h), 11.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
            if t > 0.05 {
                let clip_rc = crate::primitives::d2d_rect(Rect::new(sr.x, hr.bottom(), sr.w, (h - 30.0).max(0.0)));
                unsafe { engine.d2d_dc.PushAxisAlignedClip(&clip_rc, windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED); }
                fill_rect(engine, Rect::new(sr.x + 12.0, hr.bottom(), sr.w - 24.0, 1.0), ctx.separator().with_alpha(t));
                draw_text(engine, body, Rect::new(sr.x + 12.0, hr.bottom() + 4.0, sr.w - 24.0, 26.0), 10.0, DWRITE_FONT_WEIGHT_MEDIUM, ctx.txt_secondary().with_alpha(t), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, true);
                unsafe { engine.d2d_dc.PopAxisAlignedClip(); }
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
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, current: usize, total: usize) -> (Rect, Rect, Vec<(usize, Rect)>) {
        Self::draw_animated(engine, ctx, rect, current as f32, current, total)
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
        if let Ok(b) = engine.brush(if cur > 0 { ctx.txt_primary() } else { ctx.txt_secondary().with_alpha(0.35) }) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::ChevronLeft, prev.center_x(), prev.center_y(), 9.0, 1.7, &b);
        }
        // Gliding accent pill
        let clamped_pos = pill_pos.clamp(0.0, max_show.saturating_sub(1) as f32);
        let pill_x = start_x + clamped_pos * (btn + gap);
        fill_rrect(engine, Rect::new(pill_x, rect.center_y() - btn * 0.5, btn, btn), 12.0, ctx.accent);

        for p in 0..max_show {
            let pr = Rect::new(start_x + p as f32 * (btn + gap), rect.center_y() - btn * 0.5, btn, btn);
            pages.push((p, pr));
            let active = (p as f32 - clamped_pos).abs() < 0.45;
            draw_text(engine, &(p + 1).to_string(), pr, 10.5, if active { DWRITE_FONT_WEIGHT_BOLD } else { DWRITE_FONT_WEIGHT_MEDIUM }, if active { ColorF::WHITE } else { ctx.txt_primary() }, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        }
        let next = Rect::new(start_x + max_show as f32 * (btn + gap), rect.center_y() - btn * 0.5, btn, btn);
        fill_rrect(engine, next, 12.0, ctx.subtle_fill());
        if let Ok(b) = engine.brush(if cur + 1 < total { ctx.txt_primary() } else { ctx.txt_secondary().with_alpha(0.35) }) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::ChevronRight, next.center_x(), next.center_y(), 9.0, 1.7, &b);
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
        let txt = if count > 99 { "99+".to_string() } else { count.to_string() };
        let w = (txt.len() as f32 * 6.0 + 7.0).max(15.0);
        let r = Rect::new(target.right() - w * 0.65, target.y - 5.0, w, 15.0);
        fill_rrect(engine, r, 7.5, color);
        draw_text(engine, &txt, r, 8.5, DWRITE_FONT_WEIGHT_BOLD, ColorF::WHITE, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    }
}

pub struct GlassVirtualGrid;

impl GlassVirtualGrid {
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
        GridLayout::fixed(origin_x, origin_y, total_w, cols, row_h, gap_x, gap_y, count)
            .into_iter()
            .enumerate()
            .filter(|(_, r)| r.bottom() >= viewport.y && r.y <= viewport.bottom())
            .collect()
    }
}
