//! SwiftUI 27 selectors, steppers, color picker, progress indicators, and gauges:
//! - `GlassStepper`: glass capsule `− | +` numeric stepper with value label
//! - `GlassPicker`: `.menu` dropdown button + glass popover option list
//! - `GlassColorPicker`: 8-swatch preset bar aligned with `ACCENT_PRESETS` + Hex readout
//! - `GlassProgressView`: linear bar & spinning indeterminate ring
//! - `GlassGauge`: crisp semicircular/arc meter in monochrome + accent fill

use glass_core::{ColorF, Rect, ACCENT_PRESETS};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL, D2D1_CAP_STYLE_ROUND,
    D2D1_STROKE_STYLE_PROPERTIES1, D2D1_SWEEP_DIRECTION_CLOCKWISE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::core::Interface;
use windows_numerics::Vector2;

use crate::primitives::{
    draw_icon, draw_text, fill_rect, fill_rrect, scale_about_center, stroke_rrect, GlassContext, Icon,
};

pub struct GlassStepper;

impl GlassStepper {
    /// Renders a capsule glass `− | +` stepper; returns `(minus_rect, plus_rect)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        value_text: &str,
        minus_enabled: bool,
        plus_enabled: bool,
        pressed_side: Option<usize>, // Some(0) = minus, Some(1) = plus
        press_scale: f32,
    ) -> (Rect, Rect) {
        let cap_w = 78.0_f32.min(rect.w);
        let cap = Rect::new(rect.right() - cap_w, rect.center_y() - 15.0, cap_w, 30.0);
        let minus_r = Rect::new(cap.x, cap.y, cap.w * 0.5, cap.h);
        let plus_r = Rect::new(cap.x + cap.w * 0.5, cap.y, cap.w * 0.5, cap.h);

        let scale = match pressed_side {
            Some(_) => 0.96 + 0.04 * press_scale,
            None => 1.0,
        };
        let draw_cap = scale_about_center(cap, scale);

        engine.draw_glass_dp(
            ctx.backdrop,
            draw_cap,
            draw_cap.h * 0.5,
            &ctx.glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(ctx.tint),
        );
        engine.begin_d2d(None, None);
        if rect.w > cap_w + 16.0 {
            draw_text(
                engine,
                value_text,
                Rect::new(rect.x, rect.y, rect.w - cap_w - 10.0, rect.h),
                12.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        fill_rect(engine, Rect::new(draw_cap.center_x() - 0.5, draw_cap.y + 7.0, 1.0, draw_cap.h - 14.0), ctx.separator());

        let m_col = if minus_enabled { ctx.txt_primary() } else { ctx.txt_secondary().with_alpha(0.35) };
        let p_col = if plus_enabled { ctx.txt_primary() } else { ctx.txt_secondary().with_alpha(0.35) };
        if pressed_side == Some(0) {
            fill_rrect(engine, Rect::new(minus_r.x + 2.0, minus_r.y + 2.0, minus_r.w - 3.0, minus_r.h - 4.0), 12.0, ctx.subtle_fill());
        }
        if pressed_side == Some(1) {
            fill_rrect(engine, Rect::new(plus_r.x + 1.0, plus_r.y + 2.0, plus_r.w - 3.0, plus_r.h - 4.0), 12.0, ctx.subtle_fill());
        }
        if let Ok(mb) = engine.brush(m_col) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Minus, minus_r.center_x(), minus_r.center_y(), 12.0, 1.85, &mb);
        }
        if let Ok(pb) = engine.brush(p_col) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Plus, plus_r.center_x(), plus_r.center_y(), 12.0, 1.85, &pb);
        }
        engine.end_d2d();
        (minus_r, plus_r)
    }
}

pub struct GlassPicker;

impl GlassPicker {
    /// Draws the closed `.menu` picker trigger capsule.
    pub fn draw_trigger(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        selected_label: &str,
        open: bool,
        hovered: bool,
    ) {
        let glass = if open {
            ctx.glass.with_tint(ctx.tint.with_alpha((ctx.tint.a + 0.12).min(0.85)))
        } else {
            ctx.glass
        };
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            10.0,
            &glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        if open || hovered {
            stroke_rrect(engine, rect, 10.0, if open { ctx.accent.with_alpha(0.75) } else { ctx.card_border() }, 1.0);
        }
        draw_text(
            engine,
            selected_label,
            Rect::new(rect.x + 12.0, rect.y, (rect.w - 38.0).max(16.0), rect.h),
            12.0,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        let chev_col = if open { ctx.accent } else { ctx.txt_secondary() };
        if let Ok(b) = engine.brush(chev_col) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::ChevronDown, rect.right() - 16.0, rect.center_y(), 11.0, 1.75, &b);
        }
        engine.end_d2d();
    }

    /// Draws the open floating glass dropdown menu anchored beneath `anchor`.
    pub fn draw_menu(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        options: &[&str],
        selected_idx: usize,
        hovered_idx: Option<usize>,
        anim_progress: f32,
    ) -> Rect {
        if anim_progress <= 0.01 || options.is_empty() {
            return Rect::default();
        }
        let p = anim_progress.clamp(0.0, 1.08);
        let row_h = 32.0;
        let menu_h = options.len() as f32 * row_h + 12.0;
        let base = Rect::new(anchor.x, anchor.bottom() + 6.0, anchor.w.max(152.0), menu_h);
        let m = scale_about_center(base, 0.92 + 0.08 * p);

        engine.draw_glass_dp(
            ctx.overlay_backdrop,
            m,
            12.0,
            &ctx.overlay_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        for (i, label) in options.iter().enumerate() {
            let row = Rect::new(m.x + 6.0, m.y + 6.0 + i as f32 * row_h, m.w - 12.0, row_h);
            let sel = selected_idx == i;
            if hovered_idx == Some(i) {
                fill_rrect(engine, row, 7.0, ctx.accent.with_alpha(0.14));
            }
            if sel {
                if let Ok(ab) = engine.brush(ctx.accent) {
                    draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Check, row.x + 12.0, row.center_y(), 11.0, 2.0, &ab);
                }
            }
            draw_text(
                engine,
                label,
                Rect::new(row.x + 26.0, row.y, row.w - 32.0, row.h),
                12.0,
                if sel { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_MEDIUM },
                if sel { ctx.accent } else { ctx.txt_primary() },
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        engine.end_d2d();
        base
    }
}

pub struct GlassColorPicker;

impl GlassColorPicker {
    /// Inline 8-preset color swatch picker synchronized with `SWIFTUI27_MAPPING.md` Section 7.
    /// Returns the 8 swatch hit rects.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        selected_idx: usize,
        custom_hex_label: Option<&str>,
    ) -> [Rect; 8] {
        let mut out = [Rect::default(); 8];
        let hex = ACCENT_PRESETS[selected_idx.min(7)].hex;
        let hex_buf = format!("#{:06X}", hex);
        let hex_txt = custom_hex_label.unwrap_or(&hex_buf);

        let sw = 20.0;
        let gap = 7.0;
        let sy = rect.center_y() - sw * 0.5;
        engine.begin_d2d(None, None);
        for (i, preset) in ACCENT_PRESETS.iter().enumerate() {
            let sr = Rect::new(rect.x + i as f32 * (sw + gap), sy, sw, sw);
            out[i] = sr;
            fill_rrect(engine, sr, sw * 0.5, ColorF::from_hex(preset.hex));
            if i == selected_idx {
                stroke_rrect(engine, Rect::new(sr.x - 2.0, sr.y - 2.0, sr.w + 4.0, sr.h + 4.0), sw * 0.5 + 2.0, ctx.txt_primary(), 1.6);
                if let Ok(wb) = engine.brush(ColorF::WHITE) {
                    draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Check, sr.center_x(), sr.center_y(), 10.0, 2.0, &wb);
                }
            }
        }
        let chip_x = rect.x + 8.0 * (sw + gap) + 4.0;
        if rect.right() > chip_x + 56.0 {
            let chip = Rect::new(chip_x, rect.center_y() - 12.0, (rect.right() - chip_x).min(80.0), 24.0);
            fill_rrect(engine, chip, 8.0, ctx.subtle_fill());
            draw_text(engine, hex_txt, chip, 10.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        }
        engine.end_d2d();
        out
    }
}

fn round_cap_stroke(engine: &GlassEngine) -> Option<windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle> {
    let props = D2D1_STROKE_STYLE_PROPERTIES1 {
        startCap: D2D1_CAP_STYLE_ROUND,
        endCap: D2D1_CAP_STYLE_ROUND,
        dashCap: D2D1_CAP_STYLE_ROUND,
        ..Default::default()
    };
    unsafe { engine.d2d_factory.CreateStrokeStyle(&props, None).ok()?.cast().ok() }
}

fn draw_arc(
    engine: &GlassEngine,
    cx: f32,
    cy: f32,
    radius: f32,
    start_deg: f32,
    sweep_deg: f32,
    stroke_w: f32,
    color: ColorF,
) {
    if sweep_deg.abs() < 0.5 {
        return;
    }
    let clamped = sweep_deg.clamp(-359.5, 359.5);
    let a0 = start_deg.to_radians();
    let a1 = (start_deg + clamped).to_radians();
    let p0 = Vector2 { X: cx + radius * a0.cos(), Y: cy + radius * a0.sin() };
    let p1 = Vector2 { X: cx + radius * a1.cos(), Y: cy + radius * a1.sin() };
    let Ok(geo) = (unsafe { engine.d2d_factory.CreatePathGeometry() }) else { return };
    let Ok(sink) = (unsafe { geo.Open() }) else { return };
    unsafe {
        sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: p1,
            size: D2D_SIZE_F { width: radius, height: radius },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: if clamped.abs() > 180.0 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
        });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        let _ = sink.Close();
    }
    if let Ok(b) = engine.brush(color) {
        let st = round_cap_stroke(engine);
        unsafe { engine.d2d_dc.DrawGeometry(&geo, &b, stroke_w, st.as_ref()) };
    }
}

pub struct GlassProgressView;

impl GlassProgressView {
    /// Linear progress bar (determinate if `value` is `Some`, animated shimmer if `None`).
    pub fn draw_linear(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        value: Option<f32>,
        phase: f32,
        label: Option<(&str, &str)>,
    ) {
        let track_h = 5.0;
        let track = Rect::new(rect.x, rect.center_y() - track_h * 0.5, rect.w, track_h);
        let track_col = if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.14)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.09)
        };
        engine.begin_d2d(None, None);
        if let Some((l, r)) = label {
            draw_text(engine, l, Rect::new(rect.x, rect.y - 14.0, rect.w * 0.65, 14.0), 11.0, DWRITE_FONT_WEIGHT_MEDIUM, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
            draw_text(engine, r, Rect::new(rect.x + rect.w * 0.6, rect.y - 14.0, rect.w * 0.4, 14.0), 10.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, ctx.accent, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        }
        fill_rrect(engine, track, track_h * 0.5, track_col);
        match value {
            Some(v) => {
                let w = track.w * v.clamp(0.0, 1.0);
                if w > 2.0 {
                    fill_rrect(engine, Rect::new(track.x, track.y, w, track.h), track_h * 0.5, ctx.accent);
                }
            }
            None => {
                let seg_w = track.w * 0.30;
                let t = (phase * 0.75).fract();
                let sx = track.x + (track.w + seg_w) * t - seg_w;
                let x0 = sx.max(track.x);
                let x1 = (sx + seg_w).min(track.right());
                if x1 > x0 + 2.0 {
                    fill_rrect(engine, Rect::new(x0, track.y, x1 - x0, track.h), track_h * 0.5, ctx.accent);
                }
            }
        }
        engine.end_d2d();
    }

    /// Circular ring progress indicator (indeterminate spinning arc).
    pub fn draw_ring(
        engine: &GlassEngine,
        ctx: &GlassContext,
        cx: f32,
        cy: f32,
        radius: f32,
        stroke_w: f32,
        progress: Option<f32>,
        phase: f32,
    ) {
        let track_col = if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.14)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.09)
        };
        engine.begin_d2d(None, None);
        draw_arc(engine, cx, cy, radius, -90.0, 359.0, stroke_w, track_col);
        match progress {
            Some(v) => {
                draw_arc(engine, cx, cy, radius, -90.0, 359.0 * v.clamp(0.0, 1.0), stroke_w, ctx.accent);
            }
            None => {
                let start = (phase * 280.0) % 360.0;
                draw_arc(engine, cx, cy, radius, start, 108.0, stroke_w, ctx.accent);
            }
        }
        engine.end_d2d();
    }
}

pub struct GlassGauge;

impl GlassGauge {
    /// SwiftUI 27 open-bottom circular gauge with clean center readout.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        cx: f32,
        cy: f32,
        radius: f32,
        value_01: f32,
        value_label: &str,
        caption: &str,
    ) {
        let v = value_01.clamp(0.0, 1.0);
        let start_deg = 135.0;
        let total_sweep = 270.0;
        let track_col = if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.12)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.08)
        };
        engine.begin_d2d(None, None);
        draw_arc(engine, cx, cy, radius, start_deg, total_sweep, 5.5, track_col);
        draw_arc(engine, cx, cy, radius, start_deg, total_sweep * v, 5.5, ctx.accent);
        draw_text(
            engine,
            value_label,
            Rect::new(cx - radius, cy - 12.0, radius * 2.0, 22.0),
            14.5,
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            caption,
            Rect::new(cx - radius, cy + 12.0, radius * 2.0, 16.0),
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
