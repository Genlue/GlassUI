//! SwiftUI 27 interactive controls with authentic press-to-glassify thumbs:
//! - `GlassToggle`: solid crisp white thumb at rest -> expands into magnifying Liquid Glass lens on press!
//! - `GlassSlider`: solid crisp white pill thumb at rest -> expands into crystal-clear refracting glass lens with subtle dispersion while pressed/dragged!
//! - `GlassSegmentedPicker`: gliding clean pill thumb with whisper-light shadow.

use glass_core::{BorderRole, ColorEnvironment, ColorF, ContrastPreference, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::primitives::{draw_text, fill_rrect, stroke_rrect, GlassContext};
use crate::state::{DisclosureState, SegmentedState, SliderState, ToggleState};

pub struct GlassToggle;

impl GlassToggle {
    /// Renders a SwiftUI 27 toggle switch:
    /// - Resting (`press_t = 0`): solid crisp white pill thumb with subtle contact border.
    /// - Pressed (`press_t -> 1`): thumb expands smoothly (`1.0x -> 1.55x`) and morphs into a
    ///   crystal-clear magnifying Liquid Glass droplet refracting the track underneath!
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        y: f32,
        progress: f32,
        press_t: f32,
    ) {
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
        let track_rect = Rect::new(x, y, tw, th);
        fill_rrect(engine, track_rect, 11.0, track_col);
        if ctx.contrast == ContrastPreference::Increased {
            let mut env = ColorEnvironment::from_theme(ctx.theme, ctx.is_dark);
            env.contrast = ctx.contrast;
            stroke_rrect(engine, track_rect, 11.0, env.border(BorderRole::StrongBorder), 1.25);
        }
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
            stroke_rrect(
                engine,
                knob,
                kh * 0.5,
                ColorF::rgba(0.0, 0.0, 0.0, if ctx.is_dark { 0.20 } else { 0.08 }),
                0.75,
            );
            engine.end_d2d();
        } else {
            // Copy current backbuffer (including the toggle track!) into `pool.combined`
            // so the expanded glass thumb genuinely refracts & magnifies the track beneath,
            // then blur it with the live `ControlLens` role radius on full-res `role_tmp`.
            let lens_res = ctx
                .theme
                .resolve_role(glass_core::GlassSurfaceRole::ControlLens, ctx.is_dark);
            engine.blur_backbuffer_region_to_role(
                knob,
                24.0,
                lens_res.blur_dp * engine.dpi_scale,
                lens_res.saturation.min(1.25),
            );
            let fill_alpha = 0.96 * (1.0 - gt) + lens_res.tint_alpha * gt;
            let lens_glass = ctx
                .theme
                .resolve_role_with_reduce(glass_core::GlassSurfaceRole::ControlLens, ctx.is_dark, ctx.reduce_transparency)
                .with_lens(
                    6.0 + 4.0 * gt,
                    2.0 + (lens_res.refraction_amount_dp - 2.0).max(0.0) * gt,
                    true,
                    0.36 * gt,
                )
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
        let track = Rect::new(rect.x, rect.center_y() - 2.0, rect.w, 4.0);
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
        let fill = Rect::new(track.x, track.y, track.w * t, track.h);
        if fill.w > 2.0 {
            fill_rrect(engine, fill, 2.0, ctx.accent);
        }
        if ctx.contrast == ContrastPreference::Increased {
            let mut env = ColorEnvironment::from_theme(ctx.theme, ctx.is_dark);
            env.contrast = ctx.contrast;
            stroke_rrect(engine, track, 2.0, env.border(BorderRole::StrongBorder), 1.0);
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
                ColorF::rgba(0.0, 0.0, 0.0, if ctx.is_dark { 0.22 } else { 0.09 }),
                0.75,
            );
            engine.end_d2d();
        } else {
            // Copy current backbuffer (including the accent slider track & rail!) into `pool.combined`
            // so the expanded magnifying glass droplet truly refracts & magnifies the track,
            // then blur it with the live `ControlLens` role radius on full-res `role_tmp`.
            let lens_res = ctx
                .theme
                .resolve_role(glass_core::GlassSurfaceRole::ControlLens, ctx.is_dark);
            engine.blur_backbuffer_region_to_role(
                knob,
                24.0,
                lens_res.blur_dp * engine.dpi_scale,
                lens_res.saturation.min(1.25),
            );
            let fill_alpha = 0.96 * (1.0 - gt01) + lens_res.tint_alpha * gt01;
            let lens_glass = ctx
                .theme
                .resolve_role_with_reduce(glass_core::GlassSurfaceRole::ControlLens, ctx.is_dark, ctx.reduce_transparency)
                .with_lens(
                    7.0 + 5.0 * gt01,
                    3.0 + (lens_res.refraction_amount_dp - 3.0).max(0.0) * gt01,
                    true,
                    0.48 * gt01,
                )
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
    /// Pure hit/layout geometry: one rect per segment inside `track`.
    ///
    /// This is the single source of truth shared by [`Self::draw`] (which writes these rects
    /// into `out_rects` and paints the thumb/labels on the same grid) and hosts that need the
    /// segment hit rects during `layout()` before the frame is drawn. `count == 0` yields an
    /// empty vec; the cells are inset by 3 dp on every side of `track`, with equal widths
    /// `(track.w - 6.0) / count`.
    pub fn cell_rects(track: Rect, count: usize) -> Vec<Rect> {
        if count == 0 {
            return Vec::new();
        }
        let seg_w = (track.w - 6.0) / count as f32;
        (0..count)
            .map(|i| {
                Rect::new(
                    track.x + 3.0 + i as f32 * seg_w,
                    track.y + 3.0,
                    seg_w,
                    track.h - 6.0,
                )
            })
            .collect()
    }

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
        fill_rrect(
            engine,
            track,
            track.h * 0.5,
            if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.07)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.05)
            },
        );
        if ctx.contrast == ContrastPreference::Increased {
            let mut env = ColorEnvironment::from_theme(ctx.theme, ctx.is_dark);
            env.contrast = ctx.contrast;
            stroke_rrect(
                engine,
                track,
                track.h * 0.5,
                env.border(BorderRole::StrongBorder),
                1.25,
            );
        }
        engine.end_d2d();

        // Every rect below (thumb, labels, reported hit cells) comes from `cell_rects`.
        let cells = Self::cell_rects(track, labels.len());
        let first = cells[0];
        let seg_w = first.w;
        let max_pos = (labels.len() as f32 - 1.0).max(0.0);
        let thumb_x = first.x + thumb_pos.clamp(0.0, max_pos) * seg_w;
        let thumb = Rect::new(thumb_x, first.y, seg_w, first.h);

        let thumb_tint = if ctx.is_dark {
            ColorF::rgba(0.24, 0.25, 0.30, 0.88)
        } else {
            ColorF::rgba(1.0, 1.0, 1.0, 0.96)
        };
        engine.draw_shadow_dp(
            thumb,
            thumb.h * 0.5,
            4.5,
            1.0,
            if ctx.is_dark { 0.09 } else { 0.045 },
        );
        engine.begin_d2d(None, None);
        fill_rrect(engine, thumb, thumb.h * 0.5, thumb_tint);
        stroke_rrect(engine, thumb, thumb.h * 0.5, ctx.card_border(), 0.75);

        for (i, label) in labels.iter().enumerate() {
            let sr = cells[i];
            if i < out_rects.len() {
                out_rects[i] = sr;
            }
            let sel = selected == i;
            draw_text(
                engine,
                label,
                sr,
                glass_core::TypeScale::callout_dp(),
                if sel {
                    DWRITE_FONT_WEIGHT_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                },
                if sel {
                    ctx.txt_primary()
                } else {
                    ctx.txt_secondary()
                },
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        engine.end_d2d();
    }
}

// ---------------------------------------------------------------------------
// State-bound entry points. These own their springs; callers update state and
// step(dt), then draw with a plain Rect. No raw progress / press_t arguments.
// ---------------------------------------------------------------------------

impl ToggleState {
    /// Draws the intrinsic 40×22 dp switch at the rect origin. Knob travel and press
    /// feedback come from this state's springs.
    pub fn draw(&self, engine: &GlassEngine, ctx: &GlassContext, rect: Rect) {
        GlassToggle::draw(engine, ctx, rect.x, rect.y, self.progress(), self.press_t());
    }
}

impl SliderState {
    /// Draws the slider; when `label` is supplied the animated value is formatted
    /// automatically (percentage for a 0..1 range, one decimal for custom ranges).
    pub fn draw(&self, engine: &GlassEngine, ctx: &GlassContext, rect: Rect, label: Option<&str>) {
        self.draw_formatted(engine, ctx, rect, label, &|value| {
            crate::state::format_slider_value(value, self.range())
        });
    }

    /// Draws the slider exactly like [`SliderState::draw`], but formats the animated value
    /// with a caller-supplied formatter (for example `|v| format!("{v:.2} s")`).
    ///
    /// `format` receives the **animated** value ([`SliderState::animated_value`]) so the
    /// label stays in sync with the moving thumb. It is called once per draw, and only when
    /// `label` is `Some` (without a label no value text is drawn). The geometry, thumb
    /// springs, lens rendering and hit testing are identical to `draw`; only the value text
    /// changes. Passing the default formatter keeps the legacy output (`0%..100%` for the
    /// unit range, one decimal place otherwise).
    pub fn draw_formatted(
        &self,
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: Option<&str>,
        format: &dyn Fn(f32) -> String,
    ) {
        let value_text = label.map(|_| format(self.animated_value()));
        GlassSlider::draw(
            engine,
            ctx,
            rect,
            label.and_then(|title| value_text.as_deref().map(|value| (title, value))),
            self.value_01(),
            self.grab_t(),
        );
    }
}

impl SegmentedState {
    /// Pure layout geometry for `count` segments inside `track`.
    ///
    /// Delegates to [`GlassSegmentedPicker::cell_rects`], the same function `draw` uses, so
    /// hosts can compute hit rects in `layout()` without duplicating the inset/width formula:
    ///
    /// ```ignore
    /// let cells = SegmentedState::cell_rects(track, labels.len());
    /// if let Some(i) = cells.iter().position(|r| r.contains(px, py)) {
    ///     state.select(i);
    /// }
    /// ```
    pub fn cell_rects(track: Rect, count: usize) -> Vec<Rect> {
        GlassSegmentedPicker::cell_rects(track, count)
    }

    /// Draws the segmented picker using this state's selected index and gliding thumb.
    pub fn draw(
        &self,
        engine: &GlassEngine,
        ctx: &GlassContext,
        track: Rect,
        labels: &[&str],
        out_rects: &mut [Rect],
    ) {
        GlassSegmentedPicker::draw(
            engine,
            ctx,
            track,
            labels,
            self.selected(),
            self.thumb_pos(),
            out_rects,
        );
    }
}

impl DisclosureState {
    /// Expands/collapses content through a closure rather than a fixed text body.
    ///
    /// Follows [`crate::popovers::GlassDisclosureGroup::draw_with`]'s composable-content
    /// semantics: the container paints its own card and header first and ends its Direct2D
    /// session before calling `content`. The closure therefore runs with **no active
    /// Direct2D session and no reveal clip**, and only once this state's clamped expansion
    /// progress reaches [`crate::popovers::CONTENT_REVEAL_THRESHOLD`] (0.995) — i.e. when the
    /// group is effectively fully expanded. Standard glass controls (for example
    /// `GlassPicker`, `SegmentedState::draw`, `GlassStepper` or buttons that need the
    /// auto-contrast offscreen mask) can be called directly; raw D2D drawing such as
    /// `Text::draw`, `GlassBadge::draw`, `draw_text` or `fill_rect` must open its own
    /// `engine.begin_d2d(None, None)` / `engine.end_d2d()` pair inside the closure. While the
    /// spring is still opening or closing, `content` is skipped; the header rect and total
    /// height still follow the expansion spring and are returned every frame.
    ///
    /// The closure receives the full unscrolled content rect (its height is
    /// `content_height - 14 dp`). Returns `(header_rect, total_height)`.
    pub fn draw_with<F>(
        &self,
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        y: f32,
        w: f32,
        title: &str,
        summary: &str,
        content_height: f32,
        content: F,
    ) -> (Rect, f32)
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        crate::popovers::GlassDisclosureGroup::draw_with(
            engine,
            ctx,
            x,
            y,
            w,
            title,
            summary,
            content_height,
            self.progress(),
            content,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn segmented_cell_rects_match_the_legacy_draw_formula() {
        // Legacy draw geometry: 3 dp inset, equal widths (w - 6) / n, full height minus 6.
        let track = Rect::new(14.0, 30.0, 246.0, 32.0);
        let cells = SegmentedState::cell_rects(track, 3);
        assert_eq!(cells.len(), 3);
        let seg_w = (246.0 - 6.0) / 3.0;
        for (i, cell) in cells.iter().enumerate() {
            assert!(close(cell.x, 14.0 + 3.0 + i as f32 * seg_w));
            assert!(close(cell.y, 33.0));
            assert!(close(cell.w, seg_w));
            assert!(close(cell.h, 26.0));
        }
        // Cells tile the track with 3 dp padding on both sides.
        assert!(close(cells[0].x, track.x + 3.0));
        assert!(close(cells.last().unwrap().right(), track.right() - 3.0));
        // Both entry points are the same geometry.
        assert_eq!(cells, GlassSegmentedPicker::cell_rects(track, 3));
    }

    #[test]
    fn segmented_cell_rects_handle_zero_one_and_wide_counts() {
        let track = Rect::new(0.0, 0.0, 200.0, 28.0);
        assert!(GlassSegmentedPicker::cell_rects(track, 0).is_empty());
        assert!(SegmentedState::cell_rects(track, 0).is_empty());

        let one = SegmentedState::cell_rects(track, 1);
        assert_eq!(one, vec![Rect::new(3.0, 3.0, 194.0, 22.0)]);

        let many = SegmentedState::cell_rects(track, 8);
        assert_eq!(many.len(), 8);
        let seg_w = 194.0 / 8.0;
        for (i, cell) in many.iter().enumerate() {
            assert!(close(cell.w, seg_w));
            assert!(close(cell.x, 3.0 + i as f32 * seg_w));
        }
        assert!(close(many.last().unwrap().right(), 197.0));
    }

    #[test]
    fn segmented_draw_reports_the_same_cells_regardless_of_label_length() {
        // `draw` fills `out_rects[i]` from `cell_rects`, which depends only on the track and
        // label count — never on how long the labels are. Mirror that fill here without a GPU.
        let track = Rect::new(40.0, 80.0, 180.0, 32.0);
        for labels in [
            &["A", "B"][..],
            &["短", "较长的标签"][..],
            &["Very long segment label", "x"][..],
        ] {
            let mut out = [Rect::default(); 2];
            let cells = GlassSegmentedPicker::cell_rects(track, labels.len());
            for (i, cell) in cells.iter().enumerate() {
                if i < out.len() {
                    out[i] = *cell;
                }
            }
            assert_eq!(out[0], Rect::new(43.0, 83.0, 87.0, 26.0));
            assert_eq!(out[1], Rect::new(130.0, 83.0, 87.0, 26.0));
            assert_eq!(out.as_slice(), cells.as_slice());
        }
    }
}
