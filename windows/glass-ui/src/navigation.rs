//! Core SwiftUI 27 navigation & structured data components:
//! - `GlassTabView`: flagship floating Liquid Glass capsule tab bar with elastic pill & auto-contrast
//! - `GlassBreadcrumbBar`: `NavigationStack` capsule path trail
//! - `GlassListRow`: `List` / `Form` inset-grouped row with icon badge, trailing accessory & selection
//! - `GlassTable`: compact sortable multi-column desktop table header + rows

use glass_core::{ColorF, GlassSurfaceRole, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::primitives::{
    concentric_radius, draw_icon, draw_text, fill_rect, fill_rrect, GlassContext, Icon,
};

#[derive(Debug, Clone, Copy)]
pub struct GlassTabItem<'a> {
    pub icon: Icon,
    pub label: &'a str,
}

/// Extended SwiftUI 27 `Tab` descriptor supporting `Tab(role: .prominent)` & `.badge(_:)`.
#[derive(Debug, Clone, Copy)]
pub struct GlassTabItemExt<'a> {
    pub icon: Icon,
    pub label: &'a str,
    pub prominent: bool,
    pub badge_count: Option<u32>,
    pub badge_dot: bool,
}

pub struct GlassTabView;

impl GlassTabView {
    /// Renders a floating SwiftUI 27 Liquid Glass `TabView` capsule bar whose selected indicator
    /// and press lens are ONE object:
    /// - at rest (`lens_press = 0`) it is the tinted selection pill behind the crisp icons;
    /// - while pressed it swells by `lens_press_scale` into a Liquid Glass lens that refracts,
    ///   magnifies and chromatically disperses the icons beneath it, following `lens_pos`
    ///   (continuous slot-space position) freely across tabs;
    /// - on release it glides to the newly selected slot (`lens_pos` spring) while shrinking back
    ///   into the resting selection pill.
    /// `lens_stretch` (`-0.3..=0.3`) squashes / stretches the lens from its own velocity (jelly).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        items: &[GlassTabItem],
        selected_idx: usize,
        lens_pos: f32,
        lens_press: f32,
        lens_stretch: f32,
        out_rects: &mut [Rect],
    ) {
        let ext: Vec<GlassTabItemExt> = items
            .iter()
            .map(|it| GlassTabItemExt {
                icon: it.icon,
                label: it.label,
                prominent: false,
                badge_count: None,
                badge_dot: false,
            })
            .collect();
        Self::draw_ext(
            engine,
            ctx,
            rect,
            &ext,
            selected_idx,
            lens_pos,
            lens_press,
            lens_stretch,
            out_rects,
        );
    }

    /// SwiftUI 27 extended `TabView` supporting `Tab(role: .prominent)` and badge dots/counts.
    /// Layers prominent tabs & badges *underneath* the magnifying press lens so the lens always
    /// refracts and floats cleanly on top!
    #[allow(clippy::too_many_arguments)]
    pub fn draw_ext(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        items: &[GlassTabItemExt],
        selected_idx: usize,
        lens_pos: f32,
        lens_press: f32,
        lens_stretch: f32,
        out_rects: &mut [Rect],
    ) {
        if items.is_empty() {
            return;
        }
        let chrome_glass = ctx
            .theme
            .glass_for_role(GlassSurfaceRole::TabBar, ctx.is_dark);
        let rad = ctx.corner_radius(GlassSurfaceRole::TabBar, rect);
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            rad,
            &chrome_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );

        let pad = 4.0;
        let inner_w = (rect.w - pad * 2.0).max(16.0);
        let slot_w = inner_w / items.len() as f32;
        let max_pos = (items.len() as f32 - 1.0).max(0.0);

        // Unified lens geometry: resting pill (press = 0) -> swollen lens (press = 1, may overshoot).
        let lens_res = ctx
            .theme
            .resolve_role(GlassSurfaceRole::ControlLens, ctx.is_dark);
        let press_raw = lens_press.clamp(0.0, 1.25);
        let press = lens_press.clamp(0.0, 1.0);
        let scale = 1.0 + (ctx.theme.lens_press_scale.clamp(1.0, 2.5) - 1.0) * press_raw;
        let stretch = lens_stretch.clamp(-0.3, 0.3);
        let base_h = rect.h - pad * 2.0;
        let lw = slot_w * scale * (1.0 + stretch);
        let lh = base_h * scale * (1.0 - stretch * 0.55);
        let lens_cx = rect.x + pad + (lens_pos.clamp(0.0, max_pos) + 0.5) * slot_w;
        let cy = rect.y + rect.h * 0.5;
        let lens = Rect::new(lens_cx - lw * 0.5, cy - lh * 0.5, lw, lh);
        let rest_rad = concentric_radius(rad, pad, lens);
        let press_rad = (lh * 0.5).min(lens_res.corner_radius_dp.max(2.0));
        let lens_rad = rest_rad + (press_rad - rest_rad) * press;
        let lens_tint = lens_res.tint_color;

        // Resting selection pill behind crisp icons: slightly deepened neutral gray in light mode,
        // subtle recessed dark well in dark mode so accent blue icon/label stay crisp & high-contrast!
        if press < 0.999 {
            let resting_fill = if ctx.is_dark {
                ColorF::rgba(0.0, 0.0, 0.0, 0.24)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.088)
            };
            engine.begin_d2d(None, None);
            fill_rrect(
                engine,
                lens,
                rest_rad,
                resting_fill.with_alpha(resting_fill.a * (1.0 - press)),
            );
            engine.end_d2d();
        }

        for (i, item) in items.iter().enumerate() {
            let sr = Rect::new(
                rect.x + pad + i as f32 * slot_w,
                rect.y + pad,
                slot_w,
                rect.h - pad * 2.0,
            );
            if i < out_rects.len() {
                out_rects[i] = sr;
            }
            let sel = selected_idx == i;
            if item.prominent {
                engine.begin_d2d(None, None);
                let pr = Rect::new(
                    sr.x + 2.0,
                    sr.y + 2.0,
                    (sr.w - 4.0).max(8.0),
                    (sr.h - 4.0).max(8.0),
                );
                fill_rrect(
                    engine,
                    pr,
                    concentric_radius(rad, pad + 2.0, pr),
                    ctx.accent,
                );
                if let Ok(wb) = engine.brush(ColorF::WHITE) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        item.icon,
                        pr.center_x(),
                        pr.y + 13.0,
                        15.0,
                        1.9,
                        &wb,
                    );
                }
                draw_text(
                    engine,
                    item.label,
                    Rect::new(pr.x, pr.y + 22.0, pr.w, 18.0),
                    9.5,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    ColorF::WHITE,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
                engine.end_d2d();
            } else if sel {
                engine.begin_d2d(None, None);
                if let Ok(ab) = engine.brush(ctx.accent) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        item.icon,
                        sr.center_x(),
                        sr.y + 15.0,
                        15.5,
                        1.9,
                        &ab,
                    );
                }
                draw_text(
                    engine,
                    item.label,
                    Rect::new(sr.x, sr.y + 24.0, sr.w, 18.0),
                    9.5,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    ctx.accent,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
                engine.end_d2d();
            } else if ctx.theme.auto_contrast_foreground {
                engine.begin_d2d(Some(&engine.pool.mask), Some([0.0, 0.0, 0.0, 0.0]));
                if let Ok(wb) = engine.brush(ColorF::WHITE) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        item.icon,
                        sr.center_x(),
                        sr.y + 15.0,
                        15.0,
                        1.65,
                        &wb,
                    );
                }
                draw_text(
                    engine,
                    item.label,
                    Rect::new(sr.x, sr.y + 24.0, sr.w, 18.0),
                    9.5,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    ColorF::WHITE,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
                engine.end_d2d();
                engine.composite_auto_contrast_dp(
                    ctx.crisp_backdrop,
                    sr,
                    chrome_glass.resolve_tint(ctx.is_dark),
                    ctx.is_dark,
                    0.88,
                    false,
                );
            } else {
                engine.begin_d2d(None, None);
                let fg = ctx.txt_primary();
                if let Ok(pb) = engine.brush(fg) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        item.icon,
                        sr.center_x(),
                        sr.y + 15.0,
                        15.0,
                        1.65,
                        &pb,
                    );
                }
                draw_text(
                    engine,
                    item.label,
                    Rect::new(sr.x, sr.y + 24.0, sr.w, 18.0),
                    9.5,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    fg.with_alpha(0.75),
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
                engine.end_d2d();
            }

            if item.badge_count.filter(|&c| c > 0).is_some() || item.badge_dot {
                engine.begin_d2d(None, None);
                if let Some(cnt) = item.badge_count.filter(|&c| c > 0) {
                    let txt = if cnt > 99 {
                        "99+".to_string()
                    } else {
                        cnt.to_string()
                    };
                    let bw = (txt.len() as f32 * 6.0 + 7.0).max(14.0);
                    let br = Rect::new(sr.center_x() + 5.0, sr.y + 3.0, bw, 14.0);
                    fill_rrect(engine, br, 7.0, ColorF::from_hex(0xEF4444));
                    draw_text(
                        engine,
                        &txt,
                        br,
                        8.5,
                        DWRITE_FONT_WEIGHT_SEMI_BOLD,
                        ColorF::WHITE,
                        DWRITE_TEXT_ALIGNMENT_CENTER,
                        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                        false,
                    );
                } else {
                    fill_rrect(
                        engine,
                        Rect::new(sr.center_x() + 8.0, sr.y + 6.0, 7.0, 7.0),
                        3.5,
                        ColorF::from_hex(0xEF4444),
                    );
                }
                engine.end_d2d();
            }
        }

        // Pressed lens ALWAYS draws last on top so it genuinely refracts prominent tabs & badges too!
        if press > 0.001 {
            if let Some(bb) = engine.backbuffer_tex.as_ref() {
                unsafe {
                    engine
                        .d3d_ctx
                        .CopyResource(&engine.pool.combined.texture, bb);
                }
            }
            engine.blur_pass(
                &engine.pool.combined,
                &engine.pool.blur_a,
                &engine.pool.role_tmp,
                lens_res.blur_dp * engine.dpi_scale,
                lens_res.saturation.min(1.25),
            );
            let lens_glass = ctx
                .theme
                .glass_for_role(GlassSurfaceRole::ControlLens, ctx.is_dark)
                .with_lens(
                    ctx.theme.lens_refraction_height_dp * press,
                    ctx.theme.lens_refraction_amount_dp * press,
                    true,
                    ctx.theme.pill_chromatic_aberration * press,
                )
                .with_own_optics(true);
            engine.draw_glass_dp(
                &engine.pool.role_tmp,
                lens,
                lens_rad,
                &lens_glass,
                ctx.is_dark,
                ctx.appears_active,
                false,
                (0.0, 0.0),
                Some(lens_tint.with_alpha(lens_tint.a * press)),
            );
        }
    }
}

pub struct GlassBreadcrumbBar;

impl GlassBreadcrumbBar {
    /// Renders a compact capsule breadcrumb path trail separated by chevron icons.
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, segments: &[&str]) {
        let _ = Self::draw_interactive(engine, ctx, rect, segments, None);
    }

    /// Interactive breadcrumb returning each segment's clickable `Rect` with hover feedback.
    pub fn draw_interactive(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        segments: &[&str],
        hovered_idx: Option<usize>,
    ) -> Vec<Rect> {
        if segments.is_empty() {
            return Vec::new();
        }
        let chrome_glass = ctx
            .theme
            .glass_for_role(GlassSurfaceRole::Chrome, ctx.is_dark);
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            ctx.corner_radius(GlassSurfaceRole::Chrome, rect),
            &chrome_glass,
            ctx.is_dark,
            ctx.appears_active,
            false,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        let mut x = rect.x + 12.0;
        let mut out = Vec::with_capacity(segments.len());
        for (i, seg) in segments.iter().enumerate() {
            let last = i + 1 == segments.len();
            let est_w = (seg.chars().count() as f32 * 9.5 + 12.0).clamp(32.0, 130.0);
            let sr = Rect::new(x, rect.y + 3.0, est_w, (rect.h - 6.0).max(16.0));
            out.push(sr);
            if !last && hovered_idx == Some(i) {
                fill_rrect(engine, sr, sr.h * 0.5, ctx.subtle_fill());
            }
            draw_text(
                engine,
                seg,
                sr,
                11.0,
                if last {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_MEDIUM
                },
                if last {
                    ctx.txt_primary()
                } else if hovered_idx == Some(i) {
                    ctx.accent
                } else {
                    ctx.txt_secondary()
                },
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            x += est_w;
            if !last {
                if let Ok(b) = engine.brush(ctx.txt_secondary().with_alpha(0.55)) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        Icon::ChevronRight,
                        x + 4.0,
                        rect.center_y(),
                        9.0,
                        1.5,
                        &b,
                    );
                }
                x += 12.0;
            }
        }
        engine.end_d2d();
        out
    }
}

pub struct GlassListRow;

impl GlassListRow {
    /// Renders one SwiftUI `List` / `Form` row inside a card container.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        icon: Icon,
        icon_tint: ColorF,
        title: &str,
        subtitle: &str,
        trailing: &str,
        selected: bool,
        hovered: bool,
        show_chevron: bool,
        divider_below: bool,
    ) {
        if selected {
            fill_rrect(
                engine,
                rect,
                9.0,
                ctx.accent.with_alpha(if ctx.is_dark { 0.22 } else { 0.11 }),
            );
        } else if hovered {
            fill_rrect(engine, rect, 9.0, ctx.subtle_fill());
        }

        let badge = Rect::new(rect.x + 10.0, rect.center_y() - 12.0, 24.0, 24.0);
        fill_rrect(
            engine,
            badge,
            6.5,
            icon_tint.with_alpha(if ctx.is_dark { 0.22 } else { 0.13 }),
        );
        if let Ok(b) = engine.brush(icon_tint) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                icon,
                badge.center_x(),
                badge.center_y(),
                13.0,
                1.7,
                &b,
            );
        }

        let tx = badge.right() + 10.0;
        let trail_pad = if show_chevron { 20.0 } else { 10.0 };
        let trail_w = if trailing.is_empty() {
            0.0
        } else {
            (trailing.chars().count() as f32 * 7.2 + 12.0).clamp(32.0, 72.0)
        };
        let mid_w = (rect.w - (tx - rect.x) - trail_w - trail_pad - 6.0).max(40.0);
        if subtitle.is_empty() {
            draw_text(
                engine,
                title,
                Rect::new(tx, rect.y, mid_w, rect.h),
                12.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        } else {
            draw_text(
                engine,
                title,
                Rect::new(tx, rect.y + 4.0, mid_w, 18.0),
                11.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            draw_text(
                engine,
                subtitle,
                Rect::new(tx, rect.y + 21.0, mid_w, 15.0),
                9.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                ctx.txt_secondary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }

        if !trailing.is_empty() {
            draw_text(
                engine,
                trailing,
                Rect::new(rect.right() - trail_w - trail_pad, rect.y, trail_w, rect.h),
                10.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                if selected {
                    ctx.accent
                } else {
                    ctx.txt_secondary()
                },
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        if show_chevron {
            if let Ok(cb) = engine.brush(ctx.txt_secondary().with_alpha(0.55)) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    Icon::ChevronRight,
                    rect.right() - 12.0,
                    rect.center_y(),
                    10.0,
                    1.6,
                    &cb,
                );
            }
        }
        if divider_below && !selected {
            fill_rect(
                engine,
                Rect::new(tx, rect.bottom() - 0.5, rect.right() - tx - 10.0, 1.0),
                ctx.separator(),
            );
        }
    }
}

pub struct GlassTable;

impl GlassTable {
    /// Renders a clean compact multi-column SwiftUI `Table` with header & alternating rows.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        headers: &[&str],
        col_weights: &[f32],
        rows: &[&[&str]],
        selected_row: Option<usize>,
    ) {
        if headers.is_empty() {
            return;
        }
        let weight_sum: f32 = col_weights.iter().copied().sum::<f32>().max(0.001);
        let hdr_h = 28.0;
        let row_h = 28.0;

        let hdr_r = Rect::new(rect.x, rect.y, rect.w, hdr_h);
        fill_rrect(engine, hdr_r, 8.0, ctx.subtle_fill());
        let mut cx = rect.x;
        for (i, h) in headers.iter().enumerate() {
            let cw = rect.w * (col_weights.get(i).copied().unwrap_or(1.0) / weight_sum);
            draw_text(
                engine,
                h,
                Rect::new(cx + 10.0, hdr_r.y, (cw - 14.0).max(0.0), hdr_h),
                10.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.txt_secondary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            cx += cw;
        }

        for (ri, row) in rows.iter().enumerate() {
            // 4 dp vertical gap between rows so the rounded selection / zebra blocks never touch.
            let rr = Rect::new(
                rect.x,
                rect.y + hdr_h + 4.0 + ri as f32 * row_h,
                rect.w,
                row_h - 4.0,
            );
            if selected_row == Some(ri) {
                fill_rrect(
                    engine,
                    rr,
                    7.0,
                    ctx.accent.with_alpha(if ctx.is_dark { 0.20 } else { 0.10 }),
                );
            } else if ri % 2 == 1 {
                fill_rrect(
                    engine,
                    rr,
                    7.0,
                    if ctx.is_dark {
                        ColorF::rgba(1.0, 1.0, 1.0, 0.025)
                    } else {
                        ColorF::rgba(0.0, 0.0, 0.0, 0.02)
                    },
                );
            }
            let mut rx = rect.x;
            for (ci, cell) in row.iter().enumerate() {
                let cw = rect.w * (col_weights.get(ci).copied().unwrap_or(1.0) / weight_sum);
                let col = if selected_row == Some(ri) && ci == 0 {
                    ctx.accent
                } else if ci == 0 {
                    ctx.txt_primary()
                } else {
                    ctx.txt_secondary()
                };
                draw_text(
                    engine,
                    cell,
                    Rect::new(rx + 10.0, rr.y, (cw - 14.0).max(0.0), rr.h),
                    10.5,
                    if ci == 0 {
                        DWRITE_FONT_WEIGHT_MEDIUM
                    } else {
                        DWRITE_FONT_WEIGHT_NORMAL
                    },
                    col,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
                rx += cw;
            }
        }
    }

    /// Sortable, multi-selectable table returning `(header_rects, divider_rects, row_rects)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_interactive(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        headers: &[&str],
        col_weights: &[f32],
        rows: &[&[&str]],
        selected_rows: &[usize],
        sort_state: Option<(usize, bool)>, // (col_idx, ascending)
        show_checkboxes: bool,
    ) -> (Vec<Rect>, Vec<Rect>, Vec<Rect>) {
        if headers.is_empty() {
            return (Vec::new(), Vec::new(), Vec::new());
        }
        let check_w = if show_checkboxes { 26.0 } else { 0.0 };
        let body_w = (rect.w - check_w).max(40.0);
        let weight_sum: f32 = col_weights.iter().copied().sum::<f32>().max(0.001);
        let hdr_h = 28.0;
        let row_h = 28.0;

        let hdr_r = Rect::new(rect.x, rect.y, rect.w, hdr_h);
        fill_rrect(engine, hdr_r, 8.0, ctx.subtle_fill());
        let mut header_rects = Vec::with_capacity(headers.len());
        let mut divider_rects = Vec::with_capacity(headers.len().saturating_sub(1));
        let mut cx = rect.x + check_w;
        for (i, h) in headers.iter().enumerate() {
            let cw = body_w * (col_weights.get(i).copied().unwrap_or(1.0) / weight_sum);
            let hr = Rect::new(cx, hdr_r.y, cw, hdr_h);
            header_rects.push(hr);
            let is_sorted = sort_state.map(|(c, _)| c == i).unwrap_or(false);
            draw_text(
                engine,
                h,
                Rect::new(cx + 10.0, hdr_r.y, (cw - 24.0).max(0.0), hdr_h),
                10.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                if is_sorted {
                    ctx.accent
                } else {
                    ctx.txt_secondary()
                },
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            if let Some((_, asc)) = sort_state.filter(|(c, _)| *c == i) {
                let ic = if asc {
                    Icon::ChevronUp
                } else {
                    Icon::ChevronDown
                };
                if let Ok(ab) = engine.brush(ctx.accent) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        ic,
                        cx + cw - 12.0,
                        hdr_r.center_y(),
                        8.5,
                        1.8,
                        &ab,
                    );
                }
            }
            if i + 1 < headers.len() {
                let div = Rect::new(cx + cw - 3.0, hdr_r.y + 6.0, 6.0, hdr_h - 12.0);
                fill_rect(
                    engine,
                    Rect::new(cx + cw - 0.5, hdr_r.y + 7.0, 1.0, hdr_h - 14.0),
                    ctx.separator(),
                );
                divider_rects.push(div);
            }
            cx += cw;
        }

        let mut row_rects = Vec::with_capacity(rows.len());
        for (ri, row) in rows.iter().enumerate() {
            let rr = Rect::new(
                rect.x,
                rect.y + hdr_h + 4.0 + ri as f32 * row_h,
                rect.w,
                row_h - 4.0,
            );
            row_rects.push(rr);
            let sel = selected_rows.contains(&ri);
            if sel {
                fill_rrect(
                    engine,
                    rr,
                    7.0,
                    ctx.accent.with_alpha(if ctx.is_dark { 0.22 } else { 0.11 }),
                );
            } else if ri % 2 == 1 {
                fill_rrect(
                    engine,
                    rr,
                    7.0,
                    if ctx.is_dark {
                        ColorF::rgba(1.0, 1.0, 1.0, 0.025)
                    } else {
                        ColorF::rgba(0.0, 0.0, 0.0, 0.02)
                    },
                );
            }
            if show_checkboxes {
                let bx = Rect::new(rr.x + 8.0, rr.center_y() - 6.0, 12.0, 12.0);
                fill_rrect(
                    engine,
                    bx,
                    3.5,
                    if sel { ctx.accent } else { ColorF::TRANSPARENT },
                );
                if sel {
                    if let Ok(wb) = engine.brush(ColorF::WHITE) {
                        draw_icon(
                            &engine.d2d_dc,
                            &engine.d2d_factory,
                            Icon::Check,
                            bx.center_x(),
                            bx.center_y(),
                            8.0,
                            1.8,
                            &wb,
                        );
                    }
                } else {
                    crate::primitives::stroke_rrect(
                        engine,
                        bx,
                        3.5,
                        ctx.txt_secondary().with_alpha(0.45),
                        1.0,
                    );
                }
            }
            let mut rx = rect.x + check_w;
            for (ci, cell) in row.iter().enumerate() {
                let cw = body_w * (col_weights.get(ci).copied().unwrap_or(1.0) / weight_sum);
                let col = if sel && ci == 0 {
                    ctx.accent
                } else if ci == 0 {
                    ctx.txt_primary()
                } else {
                    ctx.txt_secondary()
                };
                draw_text(
                    engine,
                    cell,
                    Rect::new(rx + 10.0, rr.y, (cw - 14.0).max(0.0), rr.h),
                    10.5,
                    if ci == 0 {
                        DWRITE_FONT_WEIGHT_MEDIUM
                    } else {
                        DWRITE_FONT_WEIGHT_NORMAL
                    },
                    col,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
                rx += cw;
            }
        }
        (header_rects, divider_rects, row_rects)
    }
}

/// Tree node descriptor for `GlassTreeView`.
#[derive(Debug, Clone, Copy)]
pub struct GlassTreeNode<'a> {
    pub depth: usize,
    pub has_children: bool,
    pub expanded: bool,
    pub icon: Icon,
    pub label: &'a str,
}

/// Complete multi-row `OutlineGroup` / tree container returning clickable row rects.
pub struct GlassTreeView;

impl GlassTreeView {
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        nodes: &[GlassTreeNode],
        selected_idx: Option<usize>,
        hovered_idx: Option<usize>,
    ) -> Vec<Rect> {
        let row_h = 26.0;
        let mut out = Vec::with_capacity(nodes.len());
        let mut y = rect.y;
        for (i, n) in nodes.iter().enumerate() {
            if y + row_h > rect.bottom() + 0.5 {
                break;
            }
            let rr = Rect::new(rect.x, y, rect.w, row_h);
            out.push(rr);
            GlassTreeRow::draw(
                engine,
                ctx,
                rr,
                n.depth,
                n.has_children,
                n.expanded,
                n.icon,
                n.label,
                selected_idx == Some(i),
                hovered_idx == Some(i),
            );
            y += row_h + 2.0;
        }
        out
    }
}

pub struct GlassTreeRow;

impl GlassTreeRow {
    /// SwiftUI `OutlineGroup` / macOS Finder & IDE hierarchical expandable tree item.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        depth: usize,
        has_children: bool,
        expanded: bool,
        icon: Icon,
        label: &str,
        selected: bool,
        hovered: bool,
    ) {
        if selected {
            fill_rrect(
                engine,
                rect,
                7.0,
                ctx.accent.with_alpha(if ctx.is_dark { 0.22 } else { 0.11 }),
            );
        } else if hovered {
            fill_rrect(engine, rect, 7.0, ctx.subtle_fill());
        }
        let indent = rect.x + 8.0 + depth as f32 * 16.0;
        if has_children {
            let ic = if expanded {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            };
            if let Ok(b) = engine.brush(ctx.txt_secondary()) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    ic,
                    indent + 5.0,
                    rect.center_y(),
                    9.0,
                    1.6,
                    &b,
                );
            }
        }
        let fg = if selected {
            ctx.accent
        } else {
            ctx.txt_primary()
        };
        if let Ok(b) = engine.brush(if selected {
            ctx.accent
        } else {
            ctx.txt_secondary()
        }) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                icon,
                indent + 20.0,
                rect.center_y(),
                13.0,
                1.6,
                &b,
            );
        }
        draw_text(
            engine,
            label,
            Rect::new(
                indent + 32.0,
                rect.y,
                (rect.right() - indent - 38.0).max(20.0),
                rect.h,
            ),
            11.5,
            if selected {
                DWRITE_FONT_WEIGHT_SEMI_BOLD
            } else {
                DWRITE_FONT_WEIGHT_MEDIUM
            },
            fg,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
}

pub struct GlassSplitHandle;

impl GlassSplitHandle {
    /// SwiftUI `HSplitView` / `VSplitView` subtle divider handle that highlights on hover/drag.
    pub fn draw_vertical(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        y: f32,
        h: f32,
        active: bool,
    ) {
        fill_rect(
            engine,
            Rect::new(x, y, 1.0, h),
            if active { ctx.accent } else { ctx.separator() },
        );
        if active {
            fill_rrect(
                engine,
                Rect::new(x - 1.5, y + h * 0.5 - 18.0, 4.0, 36.0),
                2.0,
                ctx.accent,
            );
        }
    }
}
