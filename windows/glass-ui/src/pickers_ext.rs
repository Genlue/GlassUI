//! Extended pickers & utility action buttons for SwiftUI 27 desktop parity:
//! - `GlassTimePicker`: compact `HH:MM` trigger + glass hour/minute stepper popover
//! - `GlassMultiDatePicker`: multi-date & range-highlight calendar using `CalendarMath`
//! - `GlassRating`: interactive 5-star rating selector
//! - `GlassActionButtons`: `copy` / `share` / `paste` / `help` semantic glass buttons

use glass_core::{CalendarMath, ColorF, GlassSurfaceRole, Rect, ThemeConfig};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, ID2D1Factory1};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING,
};

use crate::primitives::{
    concentric_radius, draw_icon, draw_text, fill_rrect, press_intensity, press_veil, raw_brush,
    raw_draw_text, raw_fill_rrect, scale_about_center, stroke_rrect, GlassContext, Icon,
};

/// Hit rects returned by `GlassTimePicker::draw_popover`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TimePickerFrame {
    pub panel: Rect,
    pub hour_up: Rect,
    pub hour_dn: Rect,
    pub min_up: Rect,
    pub min_dn: Rect,
}

pub struct GlassTimePicker;

impl GlassTimePicker {
    pub fn draw_compact(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        hour: u32,
        minute: u32,
        open: bool,
    ) {
        let glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::InputGlass, ctx.is_dark, ctx.reduce_transparency);
        let rad = ctx
            .corner_radius(GlassSurfaceRole::InputGlass, rect)
            .min(rect.h * 0.5);
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            rad,
            &glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        if open {
            stroke_rrect(engine, rect, rad, ctx.accent.with_alpha(0.75), 1.2);
        }
        draw_text(
            engine,
            &format!("{:02}:{:02}", hour % 24, minute % 60),
            rect,
            12.0,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
    }

    /// Returns `(w, h, [hour_up, hour_dn, min_up, min_dn])` in popup-local dp.
    pub fn measure_popover() -> (f32, f32, [Rect; 4]) {
        let w = 160.0;
        let h = 114.0;
        let rects = [
            Rect::new(18.0, 12.0, 44.0, 24.0),
            Rect::new(18.0, h - 36.0, 44.0, 24.0),
            Rect::new(w - 62.0, 12.0, 44.0, 24.0),
            Rect::new(w - 62.0, h - 36.0, 44.0, 24.0),
        ];
        (w, h, rects)
    }

    /// Shared Direct2D renderer used by both in-window popover and OS-level `SmoothGlassPopup`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_popover_raw(
        dc: &ID2D1DeviceContext,
        factory: &ID2D1Factory1,
        dwrite: &IDWriteFactory,
        panel: Rect,
        hour: u32,
        minute: u32,
        theme: &ThemeConfig,
        is_dark: bool,
    ) -> TimePickerFrame {
        let rad = theme
            .corner_radius_for(GlassSurfaceRole::Popover)
            .min(panel.w.min(panel.h) * 0.5)
            .max(0.0);
        let hour_up = Rect::new(panel.x + 18.0, panel.y + 12.0, 44.0, 24.0);
        let hour_dn = Rect::new(panel.x + 18.0, panel.bottom() - 36.0, 44.0, 24.0);
        let min_up = Rect::new(panel.right() - 62.0, panel.y + 12.0, 44.0, 24.0);
        let min_dn = Rect::new(panel.right() - 62.0, panel.bottom() - 36.0, 44.0, 24.0);
        let subtle = if is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.08)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.05)
        };
        let accent = theme.accent_color();
        let txt_pri = theme.text_primary(is_dark);
        let txt_sec = theme.text_secondary(is_dark);
        let btn_rad = concentric_radius(rad, 12.0, hour_up).max(5.0);
        for (btn, ic) in [
            (hour_up, Icon::ChevronUp),
            (hour_dn, Icon::ChevronDown),
            (min_up, Icon::ChevronUp),
            (min_dn, Icon::ChevronDown),
        ] {
            raw_fill_rrect(dc, btn, btn_rad, subtle);
            if let Some(b) = raw_brush(dc, txt_pri) {
                draw_icon(
                    dc,
                    factory,
                    ic,
                    btn.center_x(),
                    btn.center_y(),
                    10.0,
                    1.7,
                    &b,
                );
            }
        }
        raw_draw_text(
            dc,
            dwrite,
            &format!("{:02}", hour % 24),
            Rect::new(panel.x + 18.0, panel.y + 42.0, 44.0, 30.0),
            17.0,
            DWRITE_FONT_WEIGHT_BOLD,
            accent,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );
        raw_draw_text(
            dc,
            dwrite,
            ":",
            Rect::new(panel.center_x() - 10.0, panel.y + 40.0, 20.0, 32.0),
            17.0,
            DWRITE_FONT_WEIGHT_BOLD,
            txt_sec,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );
        raw_draw_text(
            dc,
            dwrite,
            &format!("{:02}", minute % 60),
            Rect::new(panel.right() - 62.0, panel.y + 42.0, 44.0, 30.0),
            17.0,
            DWRITE_FONT_WEIGHT_BOLD,
            accent,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );
        TimePickerFrame {
            panel,
            hour_up,
            hour_dn,
            min_up,
            min_dn,
        }
    }

    pub fn draw_popover(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        hour: u32,
        minute: u32,
        anim: f32,
    ) -> TimePickerFrame {
        let p = anim.clamp(0.0, 1.0);
        if p <= 0.004 {
            return TimePickerFrame::default();
        }
        let ctx = &ctx.overlay(engine, GlassSurfaceRole::Popover);
        let (w, h, _) = Self::measure_popover();
        let base = Rect::new(
            (anchor.center_x() - w * 0.5).max(8.0),
            anchor.bottom() + 6.0 + (1.0 - p) * -4.0,
            w,
            h,
        );
        let panel = scale_about_center(base, 0.95 + 0.05 * p);
        let pop_glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::Popover, ctx.is_dark, ctx.reduce_transparency);
        let rad = ctx.corner_radius(GlassSurfaceRole::Popover, panel);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            panel,
            rad,
            &pop_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        let frame = Self::draw_popover_raw(
            &engine.d2d_dc,
            &engine.d2d_factory,
            &engine.dwrite,
            panel,
            hour,
            minute,
            ctx.theme,
            ctx.is_dark,
        );
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        frame
    }
}

pub struct GlassMultiDatePicker;

impl GlassMultiDatePicker {
    /// Inline Gregorian month grid supporting multiple selected dates or a contiguous range.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        year: i32,
        month: u32,
        selected_days: &[u32],
        range: Option<(u32, u32)>,
    ) -> Vec<(u32, Rect)> {
        engine.begin_d2d(None, None);
        fill_rrect(
            engine,
            rect,
            12.0,
            if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.04)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.025)
            },
        );
        stroke_rrect(engine, rect, 12.0, ctx.card_border(), 1.0);
        draw_text(
            engine,
            &format!("{}年 {}月", year, month),
            Rect::new(rect.x + 12.0, rect.y + 8.0, rect.w - 24.0, 18.0),
            11.0,
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );

        let cw = (rect.w - 16.0) / 7.0;
        let weekdays = ["日", "一", "二", "三", "四", "五", "六"];
        for (i, wd) in weekdays.iter().enumerate() {
            draw_text(
                engine,
                wd,
                Rect::new(rect.x + 8.0 + i as f32 * cw, rect.y + 28.0, cw, 16.0),
                9.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.txt_secondary(),
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        let start_col = CalendarMath::weekday(year, month, 1);
        let days = CalendarMath::days_in_month(year, month);
        let mut out = Vec::with_capacity(days as usize);
        for d in 1..=days {
            let slot = start_col + (d - 1) as usize;
            let col = slot % 7;
            let row = slot / 7;
            let dr = Rect::new(
                rect.x + 8.0 + col as f32 * cw,
                rect.y + 46.0 + row as f32 * 22.0,
                cw,
                20.0,
            );
            out.push((d, dr));
            let in_range = range
                .map(|(a, b)| d >= a.min(b) && d <= a.max(b))
                .unwrap_or(false);
            let is_end =
                range.map(|(a, b)| d == a || d == b).unwrap_or(false) || selected_days.contains(&d);
            if in_range && !is_end {
                fill_rrect(
                    engine,
                    Rect::new(dr.x, dr.center_y() - 9.0, dr.w, 18.0),
                    4.0,
                    ctx.accent.with_alpha(if ctx.is_dark { 0.24 } else { 0.14 }),
                );
            }
            if is_end {
                fill_rrect(
                    engine,
                    Rect::new(dr.center_x() - 9.5, dr.center_y() - 9.5, 19.0, 19.0),
                    9.5,
                    ctx.accent,
                );
            }
            draw_text(
                engine,
                &d.to_string(),
                dr,
                9.5,
                if is_end {
                    DWRITE_FONT_WEIGHT_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                },
                if is_end {
                    ColorF::WHITE
                } else {
                    ctx.txt_primary()
                },
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        engine.end_d2d();
        out
    }
}

pub struct GlassRating;

impl GlassRating {
    /// Interactive 5-star rating selector; returns individual star hit rects.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        cy: f32,
        value: u32,
        max_stars: u32,
    ) -> Vec<Rect> {
        let ones = vec![1.0; max_stars as usize];
        Self::draw_animated(engine, ctx, x, cy, value, max_stars, &ones, None)
    }

    /// Spring-animated 5-star rating selector with hover preview & per-star pop scale.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_animated(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        cy: f32,
        value: u32,
        max_stars: u32,
        scales: &[f32],
        hovered_star: Option<u32>,
    ) -> Vec<Rect> {
        let mut rects = Vec::with_capacity(max_stars as usize);
        let sz = 18.0;
        let gap = 6.0;
        let gold = ColorF::from_hex(0xF59E0B);
        let active_val = hovered_star.unwrap_or(value);
        engine.begin_d2d(None, None);
        for i in 1..=max_stars {
            let sr = Rect::new(x + (i - 1) as f32 * (sz + gap), cy - sz * 0.5, sz, sz);
            rects.push(sr);
            let s = scales.get((i - 1) as usize).copied().unwrap_or(1.0);
            let lit = i <= active_val;
            let col = if lit {
                if hovered_star.is_some() && i > value {
                    gold.with_alpha(0.65)
                } else {
                    gold
                }
            } else {
                ctx.txt_secondary().with_alpha(0.32)
            };
            if let Ok(b) = engine.brush(col) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    Icon::Star,
                    sr.center_x(),
                    sr.center_y(),
                    14.5 * s,
                    if lit { 2.0 } else { 1.4 },
                    &b,
                );
            }
        }
        engine.end_d2d();
        rects
    }
}

/// Semantic SwiftUI helper action buttons (`Copy`, `Share`, `Paste`, `HelpLink`).
pub struct GlassActionButtons;

impl GlassActionButtons {
    #[allow(clippy::too_many_arguments)]
    pub fn draw_action(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        icon: Icon,
        label: &str,
        confirmed: bool,
        hovered: bool,
    ) {
        Self::draw_action_animated(engine, ctx, rect, icon, label, confirmed, 1.0, hovered);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_action_animated(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        icon: Icon,
        label: &str,
        confirmed: bool,
        press_scale: f32,
        hovered: bool,
    ) {
        let press_t = press_intensity(press_scale);
        let r = scale_about_center(rect, press_scale);
        let glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::Chrome, ctx.is_dark, ctx.reduce_transparency);
        let base_tint = glass.resolve_tint(ctx.is_dark);
        let tint = base_tint.with_alpha(
            (base_tint.a + (if hovered { 0.08 } else { 0.0 }) + 0.14 * press_t).min(1.0),
        );
        let rad = ctx
            .corner_radius(GlassSurfaceRole::Chrome, r)
            .min(r.h * 0.5);
        engine.draw_glass_dp(
            ctx.backdrop,
            r,
            rad,
            &glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(tint),
        );
        let fg = if confirmed {
            ColorF::from_hex(0x22C55E)
        } else if hovered {
            ctx.accent
        } else {
            ctx.txt_primary()
        };
        engine.begin_d2d(None, None);
        if press_t > 0.01 {
            fill_rrect(engine, r, rad, press_veil(ctx.is_dark, press_t));
        }
        if let Ok(b) = engine.brush(fg) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                if confirmed { Icon::Check } else { icon },
                r.x + 14.0,
                r.center_y(),
                12.5,
                1.75,
                &b,
            );
        }
        draw_text(
            engine,
            label,
            Rect::new(r.x + 24.0, r.y, (r.w - 30.0).max(8.0), r.h),
            10.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            fg,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
    }

    pub fn draw_help(
        engine: &GlassEngine,
        ctx: &GlassContext,
        cx: f32,
        cy: f32,
        hovered: bool,
    ) -> Rect {
        let r = Rect::new(cx - 10.0, cy - 10.0, 20.0, 20.0);
        engine.begin_d2d(None, None);
        fill_rrect(
            engine,
            r,
            10.0,
            if hovered {
                ctx.accent.with_alpha(0.16)
            } else {
                ctx.subtle_fill()
            },
        );
        stroke_rrect(
            engine,
            r,
            10.0,
            if hovered {
                ctx.accent
            } else {
                ctx.card_border()
            },
            0.9,
        );
        draw_text(
            engine,
            "?",
            r,
            11.0,
            DWRITE_FONT_WEIGHT_BOLD,
            if hovered {
                ctx.accent
            } else {
                ctx.txt_secondary()
            },
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
        r
    }
}
