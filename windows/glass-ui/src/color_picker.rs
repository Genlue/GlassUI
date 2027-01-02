//! `GlassColorPickerPanel`: floating Liquid Glass HSV color-picker popover.
//!
//! Built entirely from `glass-ui` components: the panel itself is a `GlassSurfaceRole::Popover`
//! glass surface, and its Hue / Saturation / Brightness controls are the library `GlassSlider`
//! (including its press-to-lens thumb). Used by the mask-color rows in `参数调节` so any role's
//! light/dark veil color can be picked freely instead of only from the preset swatches.

use glass_core::{ColorF, GlassSurfaceRole, Rect, ThemeConfig};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, ID2D1Factory1};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::controls::GlassSlider;
use crate::primitives::{
    draw_icon, draw_text, fill_rrect, raw_brush, raw_draw_text, raw_fill_rrect, stroke_rrect,
    GlassContext, Icon,
};

/// Sub-control geometry of a drawn picker panel, returned for hit-testing.
#[derive(Debug, Clone, Copy)]
pub struct ColorPickerFrame {
    pub sliders: [Rect; 3],
    pub alpha_slider: Option<Rect>,
    pub hex_rect: Rect,
    pub close: Rect,
    pub eyedropper: Rect,
}

pub struct GlassColorPickerPanel;

impl GlassColorPickerPanel {
    /// Panel size in dp (compact HSV mode).
    pub const WIDTH: f32 = 272.0;
    pub const HEIGHT: f32 = 270.0;
    /// Panel height when the optional Alpha opacity slider is shown.
    pub const HEIGHT_WITH_ALPHA: f32 = 310.0;

    /// Sub-control geometry in panel-local dp for OS-level `SmoothGlassPopup`.
    pub fn measure() -> ColorPickerFrame {
        let pad = 16.0;
        let w = Self::WIDTH - pad * 2.0;
        let close = Rect::new(Self::WIDTH - pad - 22.0, pad - 2.0, 22.0, 22.0);
        let swatch = Rect::new(pad, pad + 30.0, 42.0, 42.0);
        let hex_rect = Rect::new(
            swatch.right() + 12.0,
            swatch.y + 1.0,
            (w - 58.0).min(104.0),
            22.0,
        );
        let sliders_y = pad + 30.0 + 42.0 + 22.0;
        let slider_h = 22.0;
        let slider_gap = 40.0;
        let sliders = [
            Rect::new(pad, sliders_y, w, slider_h),
            Rect::new(pad, sliders_y + slider_gap, w, slider_h),
            Rect::new(pad, sliders_y + slider_gap * 2.0, w, slider_h),
        ];
        let button_y = sliders_y + 2.0 * slider_gap + slider_h + 14.0;
        let eyedropper = Rect::new(pad, button_y, 104.0, 30.0);
        ColorPickerFrame {
            sliders,
            alpha_slider: None,
            hex_rect,
            close,
            eyedropper,
        }
    }

    /// Shared Direct2D renderer for OS-level floating `SmoothGlassPopup` HSV picker.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_raw(
        dc: &ID2D1DeviceContext,
        factory: &ID2D1Factory1,
        dwrite: &IDWriteFactory,
        panel: Rect,
        title: &str,
        hsv: (f32, f32, f32),
        eyedropper_active: bool,
        hover_close: bool,
        hover_eyedropper: bool,
        theme: &ThemeConfig,
        is_dark: bool,
    ) -> ColorPickerFrame {
        let m = Self::measure();
        let shift = |r: Rect| Rect::new(panel.x + r.x, panel.y + r.y, r.w, r.h);
        let close = shift(m.close);
        let hex_rect = shift(m.hex_rect);
        let eyedropper = shift(m.eyedropper);
        let sliders = [
            shift(m.sliders[0]),
            shift(m.sliders[1]),
            shift(m.sliders[2]),
        ];
        let pad = 16.0;
        let x = panel.x + pad;
        let w = panel.w - pad * 2.0;
        let swatch = Rect::new(x, panel.y + pad + 30.0, 42.0, 42.0);
        let color = ColorF::from_hsv(hsv.0, hsv.1, hsv.2);
        let hex = color.to_hex();
        let hex_txt = format!("#{:06X}", hex);
        let rgb_txt = format!(
            "RGB({}, {}, {})",
            (hex >> 16) & 0xFF,
            (hex >> 8) & 0xFF,
            hex & 0xFF
        );
        let txt_pri = theme.text_primary(is_dark);
        let txt_sec = theme.text_secondary(is_dark);
        let accent = theme.accent_color();
        let subtle = if is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.08)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.05)
        };

        raw_draw_text(
            dc,
            dwrite,
            title,
            Rect::new(x, panel.y + pad, w - 30.0, 20.0),
            11.5,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            txt_pri,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );
        if hover_close {
            raw_fill_rrect(dc, close, close.h * 0.5, subtle);
        }
        if let Some(b) = raw_brush(dc, if hover_close { txt_pri } else { txt_sec }) {
            draw_icon(
                dc,
                factory,
                Icon::Close,
                close.center_x(),
                close.center_y(),
                10.0,
                1.7,
                &b,
            );
        }
        raw_fill_rrect(dc, swatch, 12.0, color);
        raw_fill_rrect(dc, hex_rect, 6.0, subtle);
        raw_draw_text(
            dc,
            dwrite,
            &hex_txt,
            Rect::new(hex_rect.x + 6.0, hex_rect.y, hex_rect.w - 12.0, hex_rect.h),
            12.5,
            DWRITE_FONT_WEIGHT_BOLD,
            txt_pri,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );
        raw_draw_text(
            dc,
            dwrite,
            &rgb_txt,
            Rect::new(swatch.right() + 12.0, swatch.y + 24.0, w - 58.0, 18.0),
            10.0,
            DWRITE_FONT_WEIGHT_MEDIUM,
            txt_sec,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );

        let labels = [
            ("色相 Hue (0–360°)", format!("{:.0}°", hsv.0)),
            ("饱和度 Saturation", format!("{:.0}%", hsv.1 * 100.0)),
            ("明度 Brightness", format!("{:.0}%", hsv.2 * 100.0)),
        ];
        let vals = [hsv.0 / 360.0, hsv.1, hsv.2];
        let track_bg = if is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.14)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.10)
        };
        for i in 0..3 {
            let sr = sliders[i];
            let t = vals[i].clamp(0.0, 1.0);
            raw_draw_text(
                dc,
                dwrite,
                labels[i].0,
                Rect::new(sr.x, sr.y - 16.0, sr.w * 0.65, 14.0),
                11.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                txt_pri,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            );
            raw_draw_text(
                dc,
                dwrite,
                labels[i].1.as_str(),
                Rect::new(sr.x + sr.w * 0.6, sr.y - 16.0, sr.w * 0.4, 14.0),
                10.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                accent,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            );
            let track = Rect::new(sr.x, sr.center_y() - 2.0, sr.w, 4.0);
            raw_fill_rrect(dc, track, 2.0, track_bg);
            raw_fill_rrect(
                dc,
                Rect::new(track.x, track.y, (track.w * t).max(2.0), track.h),
                2.0,
                accent,
            );
            let knob = Rect::new(
                track.x + track.w * t - 11.0,
                sr.center_y() - 7.0,
                22.0,
                14.0,
            );
            raw_fill_rrect(dc, knob, 7.0, ColorF::WHITE);
        }

        let btn_fill = if eyedropper_active {
            accent
        } else if hover_eyedropper {
            accent.with_alpha(0.16)
        } else {
            subtle
        };
        let btn_fg = if eyedropper_active {
            ColorF::WHITE
        } else if hover_eyedropper {
            accent
        } else {
            txt_pri
        };
        raw_fill_rrect(dc, eyedropper, eyedropper.h * 0.5, btn_fill);
        if let Some(b) = raw_brush(dc, btn_fg) {
            draw_icon(
                dc,
                factory,
                Icon::Eyedropper,
                eyedropper.x + 20.0,
                eyedropper.center_y(),
                13.0,
                1.7,
                &b,
            );
        }
        raw_draw_text(
            dc,
            dwrite,
            if eyedropper_active {
                "取色中…"
            } else {
                "吸管取色"
            },
            Rect::new(
                eyedropper.x + 34.0,
                eyedropper.y,
                eyedropper.w - 40.0,
                eyedropper.h,
            ),
            11.0,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            btn_fg,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );
        raw_draw_text(
            dc,
            dwrite,
            if eyedropper_active {
                "点击屏幕任意位置取色"
            } else {
                "也可拖动滑块自由调色"
            },
            Rect::new(
                eyedropper.right() + 10.0,
                eyedropper.y,
                (panel.right() - pad - eyedropper.right() - 10.0).max(20.0),
                eyedropper.h,
            ),
            9.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            txt_sec,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );

        ColorPickerFrame {
            sliders,
            alpha_slider: None,
            hex_rect,
            close,
            eyedropper,
        }
    }

    /// Draws the floating HSV picker at `panel`; `hsv = (hue 0..360, saturation 0..1, value 0..1)`.
    /// `grab` holds each slider's press progress (drives the glass lens thumb).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        panel: Rect,
        title: &str,
        hsv: (f32, f32, f32),
        grab: [f32; 3],
        eyedropper_active: bool,
        hover_close: bool,
        hover_eyedropper: bool,
    ) -> ColorPickerFrame {
        Self::draw_rgba(
            engine,
            ctx,
            panel,
            title,
            hsv,
            None,
            grab,
            0.0,
            eyedropper_active,
            hover_close,
            hover_eyedropper,
        )
    }

    /// Draws the floating HSV(A) picker with an optional Alpha opacity slider and clickable Hex readout box.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_rgba(
        engine: &GlassEngine,
        ctx: &GlassContext,
        panel: Rect,
        title: &str,
        hsv: (f32, f32, f32),
        alpha: Option<f32>,
        grab: [f32; 3],
        alpha_grab: f32,
        eyedropper_active: bool,
        hover_close: bool,
        hover_eyedropper: bool,
    ) -> ColorPickerFrame {
        let ctx = &ctx.overlay(engine, GlassSurfaceRole::Popover);
        let is_dark = ctx.is_dark;
        let pop_res = ctx.theme.resolve_role(GlassSurfaceRole::Popover, is_dark);
        let pop_glass = ctx.theme.resolve_role_with_reduce(GlassSurfaceRole::Popover, is_dark, ctx.reduce_transparency);
        let rad = ctx.corner_radius(GlassSurfaceRole::Popover, panel);
        engine.draw_glass_dp(
            ctx.overlay_backdrop,
            panel,
            rad,
            &pop_glass,
            is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(pop_res.tint_color),
        );

        let pad = 16.0;
        let x = panel.x + pad;
        let w = panel.w - pad * 2.0;
        let close = Rect::new(panel.right() - pad - 22.0, panel.y + pad - 2.0, 22.0, 22.0);
        let header = Rect::new(x, panel.y + pad, w - 30.0, 20.0);

        let swatch = Rect::new(x, panel.y + pad + 30.0, 42.0, 42.0);
        let eff_a = alpha.unwrap_or(1.0).clamp(0.0, 1.0);
        let color = ColorF::from_hsv(hsv.0, hsv.1, hsv.2).with_alpha(eff_a);
        let hex = color.to_hex();
        let hex_txt = format!("#{:06X}", hex);
        let hex_rect = Rect::new(
            swatch.right() + 12.0,
            swatch.y + 1.0,
            (w - 58.0).min(104.0),
            22.0,
        );
        let rgb_txt = if alpha.is_some() {
            format!(
                "RGBA({}, {}, {}, {:.0}%)",
                (hex >> 16) & 0xFF,
                (hex >> 8) & 0xFF,
                hex & 0xFF,
                eff_a * 100.0
            )
        } else {
            format!(
                "RGB({}, {}, {})",
                (hex >> 16) & 0xFF,
                (hex >> 8) & 0xFF,
                hex & 0xFF
            )
        };

        let sliders_y = panel.y + pad + 30.0 + 42.0 + 22.0;
        let slider_h = 22.0;
        let slider_gap = 40.0;
        let mut sliders = [Rect::default(); 3];
        for (i, sr) in sliders.iter_mut().enumerate() {
            *sr = Rect::new(x, sliders_y + i as f32 * slider_gap, w, slider_h);
        }
        let alpha_slider = alpha.map(|_| Rect::new(x, sliders_y + 3.0 * slider_gap, w, slider_h));
        let last_row = if alpha.is_some() { 3.0 } else { 2.0 };
        let button_y = sliders_y + last_row * slider_gap + slider_h + 14.0;
        let eyedropper = Rect::new(x, button_y, 104.0, 30.0);
        let hint = Rect::new(
            eyedropper.right() + 10.0,
            button_y,
            (panel.right() - pad - eyedropper.right() - 10.0).max(20.0),
            30.0,
        );

        engine.begin_d2d(None, None);
        draw_text(
            engine,
            title,
            header,
            11.5,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        if hover_close {
            fill_rrect(engine, close, close.h * 0.5, ctx.subtle_fill());
        }
        if let Ok(b) = engine.brush(if hover_close {
            ctx.txt_primary()
        } else {
            ctx.txt_secondary()
        }) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::Close,
                close.center_x(),
                close.center_y(),
                10.0,
                1.7,
                &b,
            );
        }

        fill_rrect(engine, swatch, 12.0, ctx.subtle_fill());
        fill_rrect(engine, swatch, 12.0, color);
        stroke_rrect(engine, swatch, 12.0, ctx.card_border(), 1.0);
        fill_rrect(engine, hex_rect, 6.0, ctx.subtle_fill());
        stroke_rrect(engine, hex_rect, 6.0, ctx.card_border(), 0.8);
        draw_text(
            engine,
            &hex_txt,
            Rect::new(hex_rect.x + 6.0, hex_rect.y, hex_rect.w - 12.0, hex_rect.h),
            12.5,
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            &rgb_txt,
            Rect::new(swatch.right() + 12.0, swatch.y + 24.0, w - 58.0, 18.0),
            10.0,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();

        let labels = [
            ("色相 Hue (0–360°)", format!("{:.0}°", hsv.0)),
            ("饱和度 Saturation", format!("{:.0}%", hsv.1 * 100.0)),
            ("明度 Brightness", format!("{:.0}%", hsv.2 * 100.0)),
        ];
        let values = [hsv.0 / 360.0, hsv.1, hsv.2];
        for i in 0..3 {
            GlassSlider::draw(
                engine,
                ctx,
                sliders[i],
                Some((labels[i].0, labels[i].1.as_str())),
                values[i].clamp(0.0, 1.0),
                grab[i],
            );
        }
        if let (Some(a_rect), Some(a_val)) = (alpha_slider, alpha) {
            let a_lbl = format!("{:.0}%", a_val.clamp(0.0, 1.0) * 100.0);
            GlassSlider::draw(
                engine,
                ctx,
                a_rect,
                Some(("透明度 Opacity", a_lbl.as_str())),
                a_val.clamp(0.0, 1.0),
                alpha_grab,
            );
        }

        let btn_fill = if eyedropper_active {
            ctx.accent
        } else if hover_eyedropper {
            ctx.accent.with_alpha(0.16)
        } else {
            ctx.subtle_fill()
        };
        let btn_fg = if eyedropper_active {
            ColorF::WHITE
        } else if hover_eyedropper {
            ctx.accent
        } else {
            ctx.txt_primary()
        };
        engine.begin_d2d(None, None);
        fill_rrect(engine, eyedropper, eyedropper.h * 0.5, btn_fill);
        if let Ok(b) = engine.brush(btn_fg) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::Eyedropper,
                eyedropper.x + 20.0,
                eyedropper.center_y(),
                13.0,
                1.7,
                &b,
            );
        }
        draw_text(
            engine,
            if eyedropper_active {
                "取色中…"
            } else {
                "吸管取色"
            },
            Rect::new(
                eyedropper.x + 34.0,
                eyedropper.y,
                eyedropper.w - 40.0,
                eyedropper.h,
            ),
            11.0,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            btn_fg,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            if eyedropper_active {
                "点击屏幕任意位置取色"
            } else {
                "也可拖动滑块自由调色"
            },
            hint,
            9.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();

        ColorPickerFrame {
            sliders,
            alpha_slider,
            hex_rect,
            close,
            eyedropper,
        }
    }
}
