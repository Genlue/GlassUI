//! SwiftUI 27 interactive controls with authentic press-to-glassify thumbs:
//! - `GlassToggle`: solid crisp white thumb at rest -> expands into magnifying Liquid Glass lens on press!
//! - `GlassSlider`: solid crisp white pill thumb at rest -> expands into crystal-clear refracting glass lens with subtle dispersion while pressed/dragged!
//! - `GlassSegmentedPicker`: gliding clean pill thumb with whisper-light shadow.

use glass_core::{ColorF, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::primitives::{draw_text, fill_rrect, stroke_rrect, GlassContext};

pub struct GlassToggle;

impl GlassToggle {
    /// Renders a SwiftUI 27 toggle switch:
    /// - Resting (`press_t = 0`): solid crisp white pill thumb with subtle contact border.
    /// - Pressed (`press_t -> 1`): thumb expands smoothly (`1.0x -> 1.55x`) and morphs into a
    ///   crystal-clear magnifying Liquid Glass droplet refracting the track underneath!
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, x: f32, y: f32, progress: f32, press_t: f32) {
        let tw = 40.0;
        let th = 22.0;
        let p = progress.clamp(0.0, 1.0);
        let gt = press_t.clamp(0.0, 1.0);

        let track_col = if p > 0.5 {
            ctx.accent.with_alpha(0.55 + 0.45 * p)
        } else if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.16)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.13)
        };
        engine.begin_d2d(None, None);
        fill_rrect(engine, Rect::new(x, y, tw, th), 11.0, track_col);
        engine.end_d2d();

        // SwiftUI 27 toggle thumb: smooth gentle elongation while actively pressed (no jerky mid-travel triangle jump).
        let base_w = 16.0 + 4.5 * gt;
        let base_h = 16.0;
        let travel = tw - 6.0 - base_w;
        let cx = x + 3.0 + travel * progress.clamp(-0.02, 1.02) + base_w * 0.5;
        let cy = y + th * 0.5;

        // Expand smoothly on press into a crystal-clear Liquid Glass capsule lens!
        let kw = base_w + 8.0 * gt;
        let kh = base_h + 6.0 * gt;
        let knob = Rect::new(cx - kw * 0.5, cy - kh * 0.5, kw, kh);

        if gt < 0.02 {
            engine.begin_d2d(None, None);
            fill_rrect(engine, knob, kh * 0.5, ColorF::WHITE);
            stroke_rrect(engine, knob, kh * 0.5, ColorF::rgba(0.0, 0.0, 0.0, if ctx.is_dark { 0.20 } else { 0.08 }), 0.75);
            engine.end_d2d();
        } else {
            // Copy current backbuffer (including the toggle track!) into `pool.combined`
            // so the expanded glass thumb genuinely refracts & magnifies the track beneath,
            // then blur it with the live `ControlLens` role radius on full-res `role_tmp`.
            if let Some(bb) = engine.backbuffer_tex.as_ref() {
                unsafe { engine.d3d_ctx.CopyResource(&engine.pool.combined.texture, bb); }
            }
            let lens_res = ctx.theme.resolve_role(glass_core::GlassSurfaceRole::ControlLens, ctx.is_dark);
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
                .glass_for_role(glass_core::GlassSurfaceRole::ControlLens, ctx.is_dark)
                .with_lens(6.0 + 4.0 * gt, 2.0 + (lens_res.refraction_amount_dp - 2.0).max(0.0) * gt, true, 0.36 * gt)
                .with_tint(lens_res.tint_color.with_alpha(fill_alpha));
            engine.draw_glass_dp(
                &engine.pool.role_tmp,
                knob,
                (kh * 0.5).min(lens_res.corner_radius_dp.max(2.0)),
                &lens_glass,
                ctx.is_dark,
                ctx.appears_active,
                false,
                (0.0, 0.0),
                Some(lens_res.tint_color.with_alpha(fill_alpha)),
            );
        }
    }
}

pub struct GlassSlider;

impl GlassSlider {
    /// Renders a SwiftUI 27 slider whose thumb is clean solid white at rest, and smoothly
    /// **expands & glassifies into a refracting magnifying lens droplet** when pressed/dragged!
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: Option<(&str, &str)>,
        value_01: f32,
        grab_t: f32, // 0.0 = resting solid white thumb, 1.0 = pressed expanded liquid glass lens!
    ) {
        let t = value_01.clamp(0.0, 1.0);
        let gt01 = grab_t.clamp(0.0, 1.0);

        engine.begin_d2d(None, None);
        if let Some((lbl, val)) = label {
            draw_text(engine, lbl, Rect::new(rect.x, rect.y - 16.0, rect.w * 0.65, 14.0), 11.0, DWRITE_FONT_WEIGHT_MEDIUM, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
            draw_text(engine, val, Rect::new(rect.x + rect.w * 0.6, rect.y - 16.0, rect.w * 0.4, 14.0), 10.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, ctx.accent, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        }
        let track = Rect::new(rect.x, rect.center_y() - 2.0, rect.w, 4.0);
        fill_rrect(engine, track, 2.0, if ctx.is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.14) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.10) });
        let fill = Rect::new(track.x, track.y, track.w * t, track.h);
        if fill.w > 2.0 {
            fill_rrect(engine, fill, 2.0, ctx.accent);
        }
        engine.end_d2d();

        // Resting: compact 22 x 14 dp clean solid white capsule.
        // Pressed/Dragged: expands smoothly to 32 x 20 dp crystal-clear magnifying Liquid Glass lens!
        let kx = track.x + track.w * t;
        let kw = 22.0 + 10.0 * gt01;
        let kh = 14.0 + 6.0 * gt01;
        let knob = Rect::new(kx - kw * 0.5, rect.center_y() - kh * 0.5, kw, kh);

        if gt01 < 0.02 {
            // Subtle crisp resting thumb (no muddy shadow!)
            engine.draw_shadow_dp(knob, kh * 0.5, 4.0, 1.0, if ctx.is_dark { 0.10 } else { 0.05 });
            engine.begin_d2d(None, None);
            fill_rrect(engine, knob, kh * 0.5, ColorF::WHITE);
            stroke_rrect(engine, knob, kh * 0.5, ColorF::rgba(0.0, 0.0, 0.0, if ctx.is_dark { 0.22 } else { 0.09 }), 0.75);
            engine.end_d2d();
        } else {
            // Copy current backbuffer (including the accent slider track & rail!) into `pool.combined`
            // so the expanded magnifying glass droplet truly refracts & magnifies the track,
            // then blur it with the live `ControlLens` role radius on full-res `role_tmp`.
            if let Some(bb) = engine.backbuffer_tex.as_ref() {
                unsafe { engine.d3d_ctx.CopyResource(&engine.pool.combined.texture, bb); }
            }
            let lens_res = ctx.theme.resolve_role(glass_core::GlassSurfaceRole::ControlLens, ctx.is_dark);
            engine.blur_pass(
                &engine.pool.combined,
                &engine.pool.blur_a,
                &engine.pool.role_tmp,
                lens_res.blur_dp * engine.dpi_scale,
                lens_res.saturation.min(1.25),
            );
            let fill_alpha = 0.96 * (1.0 - gt01) + lens_res.tint_alpha * gt01;
            let lens_glass = ctx
                .theme
                .glass_for_role(glass_core::GlassSurfaceRole::ControlLens, ctx.is_dark)
                .with_lens(7.0 + 5.0 * gt01, 3.0 + (lens_res.refraction_amount_dp - 3.0).max(0.0) * gt01, true, 0.48 * gt01)
                .with_tint(lens_res.tint_color.with_alpha(fill_alpha));
            engine.draw_glass_dp(
                &engine.pool.role_tmp,
                knob,
                (kh * 0.5).min(lens_res.corner_radius_dp.max(2.0)),
                &lens_glass,
                ctx.is_dark,
                ctx.appears_active,
                true,
                (0.0, 0.0),
                Some(lens_res.tint_color.with_alpha(fill_alpha)),
            );
        }
    }
}

pub struct GlassSegmentedPicker;

impl GlassSegmentedPicker {
    /// Renders a SwiftUI 27 `Picker(.segmented)` with a clean gliding pill thumb and airy shadow.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        track: Rect,
        labels: &[&str],
        selected: usize,
        thumb_pos: f32,
        out_rects: &mut [Rect],
    ) {
        if labels.is_empty() {
            return;
        }
        engine.begin_d2d(None, None);
        fill_rrect(engine, track, track.h * 0.5, if ctx.is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.07) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.05) });
        engine.end_d2d();

        let seg_w = (track.w - 6.0) / labels.len() as f32;
        let max_pos = (labels.len() as f32 - 1.0).max(0.0);
        let thumb_x = track.x + 3.0 + thumb_pos.clamp(0.0, max_pos) * seg_w;
        let thumb = Rect::new(thumb_x, track.y + 3.0, seg_w, track.h - 6.0);

        let thumb_tint = if ctx.is_dark {
            ColorF::rgba(0.24, 0.25, 0.30, 0.88)
        } else {
            ColorF::rgba(1.0, 1.0, 1.0, 0.96)
        };
        engine.draw_shadow_dp(thumb, thumb.h * 0.5, 4.5, 1.0, if ctx.is_dark { 0.09 } else { 0.045 });
        engine.begin_d2d(None, None);
        fill_rrect(engine, thumb, thumb.h * 0.5, thumb_tint);
        stroke_rrect(engine, thumb, thumb.h * 0.5, ctx.card_border(), 0.75);

        for (i, label) in labels.iter().enumerate() {
            let sr = Rect::new(track.x + 3.0 + i as f32 * seg_w, track.y + 3.0, seg_w, track.h - 6.0);
            if i < out_rects.len() {
                out_rects[i] = sr;
            }
            let sel = selected == i;
            draw_text(
                engine,
                label,
                sr,
                11.5,
                if sel { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_MEDIUM },
                if sel { ctx.txt_primary() } else { ctx.txt_secondary() },
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        engine.end_d2d();
    }
}
