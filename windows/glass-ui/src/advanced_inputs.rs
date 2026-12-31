//! Advanced SwiftUI 27 / macOS input controls:
//! - `GlassRangeSlider`: dual-thumb range selector (`lo..=hi`) with press-to-glassify thumbs
//! - `GlassTickSlider`: stepped slider with discrete tick marks
//! - `GlassComboBox`: editable text field with autocomplete glass suggestion dropdown
//! - `GlassTokenField`: tag/token input pill container with removable chips
//! - `GlassNumberPicker`: vertical wheel/drum numeric spinner picker

use glass_core::{ColorF, GlassSurfaceRole, Rect, ThemeConfig};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::primitives::{
    concentric_radius, draw_icon, draw_text, fill_rect, fill_rrect, raw_draw_text, raw_fill_rrect,
    scale_about_center, stroke_rrect, GlassContext, Icon, SELECTION_BLOCK_ALPHA,
};

pub struct GlassRangeSlider;

impl GlassRangeSlider {
    /// Dual-thumb range slider (`low`, `high` in `0.0..=1.0`). Returns `(low_thumb, high_thumb)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: Option<(&str, &str)>,
        low: f32,
        high: f32,
        grab_low: f32,
        grab_high: f32,
    ) -> (Rect, Rect) {
        let lo = low.clamp(0.0, 1.0);
        let hi = high.clamp(lo, 1.0);
        let track = Rect::new(rect.x, rect.center_y() - 2.0, rect.w, 4.0);
        let active = Rect::new(
            track.x + track.w * lo,
            track.y,
            (track.w * (hi - lo)).max(2.0),
            track.h,
        );

        engine.begin_d2d(None, None);
        if let Some((lbl, val)) = label {
            draw_text(
                engine,
                lbl,
                Rect::new(rect.x, rect.y - 16.0, rect.w * 0.65, 14.0),
                11.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            draw_text(
                engine,
                val,
                Rect::new(rect.x + rect.w * 0.6, rect.y - 16.0, rect.w * 0.4, 14.0),
                10.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.accent,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        fill_rrect(
            engine,
            track,
            2.0,
            if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.14)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.10)
            },
        );
        fill_rrect(engine, active, 2.0, ctx.accent);
        engine.end_d2d();

        let lo_r = draw_thumb(
            engine,
            ctx,
            track.x + track.w * lo,
            rect.center_y(),
            grab_low,
        );
        let hi_r = draw_thumb(
            engine,
            ctx,
            track.x + track.w * hi,
            rect.center_y(),
            grab_high,
        );
        (lo_r, hi_r)
    }
}

fn draw_thumb(engine: &GlassEngine, ctx: &GlassContext, cx: f32, cy: f32, grab_t: f32) -> Rect {
    let gt = grab_t.clamp(0.0, 1.0);
    let kw = 16.0 + 10.0 * gt;
    let kh = 16.0 + 6.0 * gt;
    let knob = Rect::new(cx - kw * 0.5, cy - kh * 0.5, kw, kh);
    if gt < 0.02 {
        engine.draw_shadow_dp(
            knob,
            kh * 0.5,
            4.0,
            1.0,
            if ctx.is_dark { 0.10 } else { 0.05 },
        );
        engine.begin_d2d(None, None);
        fill_rrect(engine, knob, kh * 0.5, ColorF::WHITE);
        stroke_rrect(
            engine,
            knob,
            kh * 0.5,
            ColorF::rgba(0.0, 0.0, 0.0, if ctx.is_dark { 0.22 } else { 0.10 }),
            0.75,
        );
        engine.end_d2d();
    } else {
        if let Some(bb) = engine.backbuffer_tex.as_ref() {
            unsafe {
                engine
                    .d3d_ctx
                    .CopyResource(&engine.pool.combined.texture, bb);
            }
        }
        let lens_res = ctx
            .theme
            .resolve_role(GlassSurfaceRole::ControlLens, ctx.is_dark);
        engine.blur_pass(
            &engine.pool.combined,
            &engine.pool.blur_a,
            &engine.pool.role_tmp,
            lens_res.blur_dp * engine.dpi_scale,
            lens_res.saturation.min(1.25),
        );
        let fill_alpha = 0.96 * (1.0 - gt) + lens_res.tint_alpha * gt;
        let lens_glass = ctx
            .theme
            .glass_for_role(GlassSurfaceRole::ControlLens, ctx.is_dark)
            .with_lens(
                6.0 + 4.0 * gt,
                2.0 + (lens_res.refraction_amount_dp - 2.0).max(0.0) * gt,
                true,
                0.42 * gt,
            )
            .with_tint(lens_res.tint_color.with_alpha(fill_alpha));
        engine.draw_glass_dp(
            &engine.pool.role_tmp,
            knob,
            kh * 0.5,
            &lens_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(lens_res.tint_color.with_alpha(fill_alpha)),
        );
    }
    knob
}

pub struct GlassTickSlider;

impl GlassTickSlider {
    /// Stepped slider showing discrete tick marks along the track.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: Option<(&str, &str)>,
        step_idx: usize,
        steps: usize,
        grab_t: f32,
    ) {
        let max_i = steps.saturating_sub(1).max(1);
        let t = (step_idx.min(max_i) as f32) / (max_i as f32);
        Self::draw_animated(engine, ctx, rect, label, t, step_idx, steps, grab_t);
    }

    /// Spring-animated tick slider where thumb glides smoothly to `pos_01`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_animated(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: Option<(&str, &str)>,
        pos_01: f32,
        step_idx: usize,
        steps: usize,
        grab_t: f32,
    ) {
        let max_i = steps.saturating_sub(1).max(1);
        let t = pos_01.clamp(0.0, 1.0);
        let track = Rect::new(rect.x, rect.center_y() - 2.0, rect.w, 4.0);
        engine.begin_d2d(None, None);
        if let Some((lbl, val)) = label {
            draw_text(
                engine,
                lbl,
                Rect::new(rect.x, rect.y - 16.0, rect.w * 0.65, 14.0),
                11.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            draw_text(
                engine,
                val,
                Rect::new(rect.x + rect.w * 0.6, rect.y - 16.0, rect.w * 0.4, 14.0),
                10.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.accent,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        fill_rrect(
            engine,
            track,
            2.0,
            if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.14)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.10)
            },
        );
        fill_rrect(
            engine,
            Rect::new(track.x, track.y, (track.w * t).max(2.0), track.h),
            2.0,
            ctx.accent,
        );
        for i in 0..=max_i {
            let tx = track.x + track.w * (i as f32 / max_i as f32);
            let tick_col = if i <= step_idx {
                ctx.accent
            } else {
                ctx.txt_secondary().with_alpha(0.35)
            };
            fill_rect(
                engine,
                Rect::new(tx - 0.75, track.bottom() + 4.0, 1.5, 5.0),
                tick_col,
            );
        }
        engine.end_d2d();
        let _ = draw_thumb(engine, ctx, track.x + track.w * t, rect.center_y(), grab_t);
    }
}

pub struct GlassComboBox;

impl GlassComboBox {
    /// Editable glass input + autocomplete dropdown chevron governed by `GlassSurfaceRole::InputGlass`.
    pub fn draw_trigger(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        text: &str,
        placeholder: &str,
        open: bool,
        focused: bool,
    ) -> Rect {
        let input_glass = ctx
            .theme
            .glass_for_role(GlassSurfaceRole::InputGlass, ctx.is_dark);
        let rad = ctx
            .corner_radius(GlassSurfaceRole::InputGlass, rect)
            .min(rect.h * 0.5);
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            rad,
            &input_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        let arrow_r = Rect::new(rect.right() - 28.0, rect.y + 2.0, 26.0, rect.h - 4.0);
        engine.begin_d2d(None, None);
        if focused || open {
            stroke_rrect(engine, rect, rad, ctx.accent.with_alpha(0.80), 1.25);
        }
        let empty = text.is_empty();
        draw_text(
            engine,
            if empty { placeholder } else { text },
            Rect::new(rect.x + 12.0, rect.y, (rect.w - 42.0).max(16.0), rect.h),
            11.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            if empty {
                ctx.txt_secondary()
            } else {
                ctx.txt_primary()
            },
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        fill_rect(
            engine,
            Rect::new(arrow_r.x, rect.y + 7.0, 1.0, (rect.h - 14.0).max(4.0)),
            ctx.separator(),
        );
        if let Ok(b) = engine.brush(if open {
            ctx.accent
        } else {
            ctx.txt_secondary()
        }) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::ChevronDown,
                arrow_r.center_x(),
                arrow_r.center_y(),
                10.0,
                1.7,
                &b,
            );
        }
        engine.end_d2d();
        arrow_r
    }

    pub fn measure(width: f32, suggestions: &[&str]) -> (f32, Vec<Rect>) {
        let row_h = 28.0;
        let pad = 5.0;
        let rects: Vec<Rect> = (0..suggestions.len())
            .map(|i| {
                Rect::new(
                    pad,
                    pad + i as f32 * row_h,
                    (width - pad * 2.0).max(20.0),
                    row_h,
                )
            })
            .collect();
        (suggestions.len() as f32 * row_h + pad * 2.0, rects)
    }

    /// Shared Direct2D renderer used by both in-window dropdown and OS-level `SmoothGlassPopup`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_items_raw(
        dc: &ID2D1DeviceContext,
        dwrite: &IDWriteFactory,
        m: Rect,
        suggestions: &[&str],
        selected_idx: Option<usize>,
        theme: &ThemeConfig,
        is_dark: bool,
    ) -> Vec<Rect> {
        let (_, local_rects) = Self::measure(m.w, suggestions);
        let menu_rad = theme
            .corner_radius_for(GlassSurfaceRole::ContextMenu)
            .min(m.w.min(m.h) * 0.5)
            .max(0.0);
        let accent = theme.accent_color();
        let txt_primary = theme.text_primary(is_dark);
        let mut rects = Vec::with_capacity(suggestions.len());
        for (i, s) in suggestions.iter().enumerate() {
            let lr = local_rects[i];
            let rr = Rect::new(m.x + lr.x, m.y + lr.y, lr.w, lr.h);
            rects.push(rr);
            let sel = selected_idx == Some(i);
            if sel {
                let srad = concentric_radius(menu_rad, 5.0, rr);
                raw_fill_rrect(dc, rr, srad, accent.with_alpha(SELECTION_BLOCK_ALPHA));
            }
            raw_draw_text(
                dc,
                dwrite,
                s,
                Rect::new(rr.x + 10.0, rr.y, rr.w - 16.0, rr.h),
                11.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                if sel { ColorF::WHITE } else { txt_primary },
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            );
        }
        rects
    }

    pub fn draw_suggestions(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        suggestions: &[&str],
        selected_idx: Option<usize>,
        anim_progress: f32,
    ) -> (Rect, Vec<Rect>) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 || suggestions.is_empty() {
            return (Rect::default(), Vec::new());
        }
        let ctx = &ctx.overlay(engine, GlassSurfaceRole::ContextMenu);
        let (h, _) = Self::measure(anchor.w, suggestions);
        let base = Rect::new(
            anchor.x,
            anchor.bottom() + 4.0 + (1.0 - p) * -4.0,
            anchor.w,
            h,
        );
        let r = scale_about_center(base, 0.97 + 0.03 * p);
        let menu_glass = ctx
            .theme
            .glass_for_role(GlassSurfaceRole::ContextMenu, ctx.is_dark);
        let rad = ctx.corner_radius(GlassSurfaceRole::ContextMenu, r);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            r,
            rad,
            &menu_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        let rects = Self::draw_items_raw(
            &engine.d2d_dc,
            &engine.dwrite,
            r,
            suggestions,
            selected_idx,
            ctx.theme,
            ctx.is_dark,
        );
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        (base, rects)
    }
}

pub struct GlassTokenField;

impl GlassTokenField {
    /// Tag/token pill input container governed by `GlassSurfaceRole::InputGlass`.
    /// Returns remove-button rects for each rendered token pill.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        tokens: &[&str],
        placeholder: &str,
    ) -> Vec<Rect> {
        let input_glass = ctx
            .theme
            .glass_for_role(GlassSurfaceRole::InputGlass, ctx.is_dark);
        let rad = ctx.corner_radius(GlassSurfaceRole::InputGlass, rect);
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            rad,
            &input_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        let pad = 4.0_f32;
        let mut cx = rect.x + pad;
        let cy = rect.center_y();
        let pill_h = (rect.h - pad * 2.0).max(16.0);
        let mut remove_rects = Vec::with_capacity(tokens.len());
        for tok in tokens {
            let tw = (tok.chars().count() as f32 * 8.5 + 30.0).clamp(46.0, 128.0);
            if cx + tw > rect.right() - pad {
                break;
            }
            let pr = Rect::new(cx, cy - pill_h * 0.5, tw, pill_h);
            let pill_rad = concentric_radius(rad, pad, pr);
            let pill_bg = if ctx.is_dark {
                ctx.accent.with_alpha(0.78)
            } else {
                ctx.accent.with_alpha(0.14)
            };
            let pill_fg = if ctx.is_dark {
                ColorF::WHITE
            } else {
                ctx.accent
            };
            fill_rrect(engine, pr, pill_rad, pill_bg);
            draw_text(
                engine,
                tok,
                Rect::new(pr.x + 10.0, pr.y, pr.w - 27.0, pr.h),
                10.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                pill_fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            let xr = Rect::new(pr.right() - 18.0, pr.center_y() - 7.0, 14.0, 14.0);
            remove_rects.push(xr);
            if let Ok(b) = engine.brush(pill_fg.with_alpha(0.88)) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    Icon::Close,
                    xr.center_x(),
                    xr.center_y(),
                    6.8,
                    1.5,
                    &b,
                );
            }
            cx += tw + 5.0;
        }
        if rect.right() - cx > 78.0 {
            draw_text(
                engine,
                placeholder,
                Rect::new(cx + 4.0, rect.y, rect.right() - cx - pad - 4.0, rect.h),
                10.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_secondary().with_alpha(0.65),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        engine.end_d2d();
        remove_rects
    }
}

pub struct GlassNumberPicker;

impl GlassNumberPicker {
    /// Vertical wheel/drum numeric picker (`NumberPicker`). Returns `(prev_rect, next_rect)`.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        value: i32,
        min_v: i32,
        max_v: i32,
        suffix: &str,
    ) -> (Rect, Rect) {
        Self::draw_animated(engine, ctx, rect, value, min_v, max_v, suffix, 0.0, None)
    }

    /// Animated wheel/drum numeric picker with vertical scroll offset (`-1..1`) & press highlight.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_animated(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        value: i32,
        min_v: i32,
        max_v: i32,
        suffix: &str,
        scroll_offset_rows: f32,
        pressed_side: Option<usize>, // 0 = prev/up, 1 = next/down
    ) -> (Rect, Rect) {
        let input_glass = ctx
            .theme
            .glass_for_role(GlassSurfaceRole::InputGlass, ctx.is_dark);
        let rad = ctx
            .corner_radius(GlassSurfaceRole::InputGlass, rect)
            .min(14.0);
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            rad,
            &input_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        let row_h = rect.h / 3.0;
        let top_r = Rect::new(rect.x, rect.y, rect.w, row_h);
        let mid_r = Rect::new(rect.x, rect.y + row_h, rect.w, row_h);
        let bot_r = Rect::new(rect.x, rect.y + row_h * 2.0, rect.w, row_h);
        let dy = scroll_offset_rows.clamp(-1.0, 1.0) * row_h;
        engine.begin_d2d(None, None);
        let clip_rc = crate::primitives::d2d_rect(rect);
        unsafe {
            engine.d2d_dc.PushAxisAlignedClip(
                &clip_rc,
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED,
            );
        }
        let mid_fill = if ctx.is_dark {
            ColorF::rgba(0.0, 0.0, 0.0, 0.24)
        } else {
            ctx.subtle_fill()
        };
        let mid_fg = if ctx.is_dark {
            ColorF::WHITE
        } else {
            ctx.accent
        };
        let pad = 4.0_f32;
        let mid_hl = Rect::new(
            mid_r.x + pad,
            mid_r.y + 1.0,
            (mid_r.w - pad * 2.0).max(8.0),
            (mid_r.h - 2.0).max(8.0),
        );
        let top_hl = Rect::new(
            top_r.x + pad,
            top_r.y + pad,
            (top_r.w - pad * 2.0).max(8.0),
            (top_r.h - pad - 1.0).max(6.0),
        );
        let bot_hl = Rect::new(
            bot_r.x + pad,
            bot_r.y + 1.0,
            (bot_r.w - pad * 2.0).max(8.0),
            (bot_r.h - pad - 1.0).max(6.0),
        );
        let inner_rad = concentric_radius(rad, pad, top_hl);
        fill_rrect(engine, mid_hl, inner_rad, mid_fill);
        if pressed_side == Some(0) {
            fill_rrect(
                engine,
                top_hl,
                inner_rad,
                crate::primitives::press_veil(ctx.is_dark, 0.85),
            );
        }
        if pressed_side == Some(1) {
            fill_rrect(
                engine,
                bot_hl,
                inner_rad,
                crate::primitives::press_veil(ctx.is_dark, 0.85),
            );
        }
        if value > min_v {
            draw_text(
                engine,
                &format!("{}{}", value - 1, suffix),
                Rect::new(top_r.x, top_r.y + dy, top_r.w, top_r.h),
                10.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_secondary().with_alpha(0.68),
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        draw_text(
            engine,
            &format!("{}{}", value, suffix),
            Rect::new(mid_r.x, mid_r.y + dy, mid_r.w, mid_r.h),
            13.5,
            DWRITE_FONT_WEIGHT_BOLD,
            mid_fg,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        if value < max_v {
            draw_text(
                engine,
                &format!("{}{}", value + 1, suffix),
                Rect::new(bot_r.x, bot_r.y + dy, bot_r.w, bot_r.h),
                10.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_secondary().with_alpha(0.68),
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        unsafe {
            engine.d2d_dc.PopAxisAlignedClip();
        }
        engine.end_d2d();
        (top_r, bot_r)
    }
}
