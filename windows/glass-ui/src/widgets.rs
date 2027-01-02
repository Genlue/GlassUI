//! Signature SwiftUI 27 desktop & interactive components:
//! - `GlassDesktopWidget`: uses `GlassSurfaceRole::DesktopWidget` (`0.0 dp` blur at ultra-clear!)
//! - `GlassMenuButton`: `.menu` command button + popover using `GlassSurfaceRole::ContextMenu`
//! - `GlassFilterChips`: removable capsule filter chips / token tags
//! - `GlassDatePicker`: compact capsule trigger + month grid popover
//! - `GlassAvatar`: circular avatar with initials & semantic status dot
//! - `GlassEmptyState`: SwiftUI `ContentUnavailableView`

use glass_core::{CalendarMath, ColorF, GlassSurfaceRole, Rect, ThemeConfig};
use glass_win::{GlassEngine, GpuTarget};
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, ID2D1Factory1, D2D1_ELLIPSE};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows_numerics::Vector2;

use crate::button::{ButtonOptions, GlassButton, GlassButtonStyle};
use crate::primitives::{
    concentric_radius, draw_icon, draw_text, fill_rrect, raw_brush, raw_draw_text, raw_fill_rrect,
    stroke_rrect, GlassContext, Icon,
};

pub struct GlassDesktopWidget;

impl GlassDesktopWidget {
    /// Renders an ambient desktop/floating widget governed by `GlassSurfaceRole::DesktopWidget`.
    /// When the global `glass_clarity` slider is pushed to `0.0` (Ultra-Clear), callers pass the
    /// crisp unblurred backdrop so this widget becomes **100% clear (`0 dp` blur)** — while
    /// context menus still retain their readability blur!
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        role_backdrop: &GpuTarget,
        rect: Rect,
        title: &str,
        metric: &str,
        subtitle: &str,
        icon: Icon,
    ) {
        let resolved = ctx
            .theme
            .resolve_role(GlassSurfaceRole::DesktopWidget, ctx.is_dark);
        let glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::DesktopWidget, ctx.is_dark, ctx.reduce_transparency);
        let rad = resolved.corner_radius_dp.max(0.0);
        engine.draw_glass_dp(
            role_backdrop,
            rect,
            rad,
            &glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(resolved.tint_color),
        );
        engine.begin_d2d(None, None);
        if let Ok(ab) = engine.brush(ctx.accent) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                icon,
                rect.x + 20.0,
                rect.y + 23.0,
                13.5,
                1.85,
                &ab,
            );
        }
        draw_text(
            engine,
            title,
            Rect::new(
                rect.x + 32.0,
                rect.y + 14.0,
                (rect.w - 38.0).max(20.0),
                18.0,
            ),
            10.5,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        let metric_sz = (rect.w * 0.165).clamp(14.5, 22.0);
        draw_text(
            engine,
            metric,
            Rect::new(rect.x + 8.0, rect.y + 42.0, (rect.w - 16.0).max(20.0), 34.0),
            metric_sz,
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            subtitle,
            Rect::new(
                rect.x + 6.0,
                rect.bottom() - 32.0,
                (rect.w - 12.0).max(20.0),
                20.0,
            ),
            9.2,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
    }
}

pub struct GlassFilterChips;

impl GlassFilterChips {
    /// Renders removable glass/neutral capsule filter chips and returns their individual hit rects.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        y: f32,
        labels: &[&str],
        active_idx: usize,
        out_rects: &mut [Rect],
    ) {
        let h = 28.0;
        let mut cx = x;
        engine.begin_d2d(None, None);
        for (i, label) in labels.iter().enumerate() {
            let w = (label.chars().count() as f32 * 10.5 + 34.0).clamp(58.0, 148.0);
            let r = Rect::new(cx, y, w, h);
            if i < out_rects.len() {
                out_rects[i] = r;
            }
            let active = active_idx == i;
            if active {
                fill_rrect(engine, r, h * 0.5, ctx.accent);
                draw_text(
                    engine,
                    label,
                    Rect::new(r.x + 12.0, r.y, r.w - 28.0, r.h),
                    11.0,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    ColorF::WHITE,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
                if let Ok(wb) = engine.brush(ColorF::rgba(1.0, 1.0, 1.0, 0.85)) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        Icon::Close,
                        r.right() - 12.0,
                        r.center_y(),
                        7.5,
                        1.6,
                        &wb,
                    );
                }
            } else {
                fill_rrect(engine, r, h * 0.5, ctx.subtle_fill());
                stroke_rrect(engine, r, h * 0.5, ctx.card_border(), 0.9);
                draw_text(
                    engine,
                    label,
                    Rect::new(r.x + 12.0, r.y, r.w - 20.0, r.h),
                    11.0,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    ctx.txt_primary(),
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
            }
            cx += w + 8.0;
        }
        engine.end_d2d();
    }
}

pub struct GlassAvatar;

impl GlassAvatar {
    /// Circular avatar badge with initials fallback and optional semantic status dot.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        cx: f32,
        cy: f32,
        diameter: f32,
        initials: &str,
        color: ColorF,
        status_color: Option<ColorF>,
    ) {
        let r = diameter * 0.5;
        let ell = D2D1_ELLIPSE {
            point: Vector2 { X: cx, Y: cy },
            radiusX: r,
            radiusY: r,
        };
        if let Ok(bg) = engine.brush(color.with_alpha(if ctx.is_dark { 0.82 } else { 0.90 })) {
            unsafe { engine.d2d_dc.FillEllipse(&ell, &bg) };
        }
        if let Ok(rb) = engine.brush(ctx.card_border()) {
            unsafe { engine.d2d_dc.DrawEllipse(&ell, &rb, 1.0, None) };
        }
        draw_text(
            engine,
            initials,
            Rect::new(cx - r, cy - r, diameter, diameter),
            diameter * 0.36,
            DWRITE_FONT_WEIGHT_BOLD,
            ColorF::WHITE,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        if let Some(sc) = status_color {
            let dot_r = (diameter * 0.14).max(3.5);
            let dx = cx + r * 0.68;
            let dy = cy + r * 0.68;
            if let Ok(ob) = engine.brush(ctx.card_bg()) {
                unsafe {
                    engine.d2d_dc.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: dx, Y: dy },
                            radiusX: dot_r + 1.6,
                            radiusY: dot_r + 1.6,
                        },
                        &ob,
                    );
                }
            }
            if let Ok(sb) = engine.brush(sc) {
                unsafe {
                    engine.d2d_dc.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: Vector2 { X: dx, Y: dy },
                            radiusX: dot_r,
                            radiusY: dot_r,
                        },
                        &sb,
                    );
                }
            }
        }
    }
}

pub struct GlassDatePicker;

impl GlassDatePicker {
    /// Renders a compact SwiftUI 27 `DatePicker` capsule trigger with formatted date readout.
    pub fn draw_compact(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        date_text: &str,
        hovered: bool,
    ) {
        let chrome_glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::Chrome, ctx.is_dark, ctx.reduce_transparency);
        let rad = ctx.corner_radius(GlassSurfaceRole::Chrome, rect);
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
        engine.begin_d2d(None, None);
        if hovered {
            stroke_rrect(engine, rect, rad, ctx.accent.with_alpha(0.55), 1.0);
        }
        draw_text(
            engine,
            date_text,
            Rect::new(rect.x + 12.0, rect.y, rect.w - 36.0, rect.h),
            11.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        if let Ok(ab) = engine.brush(ctx.accent) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::ChevronDown,
                rect.right() - 14.0,
                rect.center_y(),
                10.5,
                1.7,
                &ab,
            );
        }
        engine.end_d2d();
    }
}

pub struct GlassEmptyState;

impl GlassEmptyState {
    /// Renders SwiftUI's `ContentUnavailableView` (icon circle + title + message + optional button).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        icon: Icon,
        title: &str,
        description: &str,
        action_label: Option<&str>,
    ) -> Rect {
        let mut btn_rect = Rect::default();
        engine.begin_d2d(None, None);
        // SwiftUI 27 empty state: a large 56 dp glyph medallion with a 30 dp icon, a 22 dp
        // Bold title and 15 dp body copy.
        let medal = 56.0;
        let ic_r = Rect::new(rect.center_x() - medal * 0.5, rect.y + 16.0, medal, medal);
        fill_rrect(engine, ic_r, medal * 0.5, ctx.subtle_fill());
        if let Ok(b) = engine.brush(ctx.txt_secondary()) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                icon,
                ic_r.center_x(),
                ic_r.center_y(),
                glass_core::IconScale::large_dp(),
                1.75,
                &b,
            );
        }
        draw_text(
            engine,
            title,
            Rect::new(rect.x + 16.0, ic_r.bottom() + 12.0, rect.w - 32.0, 30.0),
            glass_core::TypeScale::title2_dp(),
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            description,
            Rect::new(rect.x + 28.0, ic_r.bottom() + 46.0, rect.w - 56.0, 40.0),
            glass_core::TypeScale::callout_dp(),
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
            true,
        );
        engine.end_d2d();
        if let Some(label) = action_label {
            btn_rect = Rect::new(
                rect.center_x() - 62.0,
                rect.bottom() - 46.0,
                124.0,
                glass_core::TypeScale::control_height_dp(),
            );
            let _ = GlassButton::draw_with(
                engine,
                ctx,
                btn_rect,
                ButtonOptions::new(label).style(GlassButtonStyle::Glass),
            );
        }
        btn_rect
    }
}

pub struct GlassMenuButton;

impl GlassMenuButton {
    /// Renders a compact SwiftUI `Menu` trigger button styled with `GlassSurfaceRole::Chrome`.
    /// Its popup menu always uses `GlassSurfaceRole::ContextMenu` so it retains blur even at `clarity = 0.0`.
    pub fn draw_trigger(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: &str,
        open: bool,
        hovered: bool,
    ) {
        let chrome_glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::Chrome, ctx.is_dark, ctx.reduce_transparency);
        let chrome_tint = chrome_glass.resolve_tint(ctx.is_dark);
        let rad = ctx.corner_radius(GlassSurfaceRole::Chrome, rect);
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            rad,
            &chrome_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(if open {
                chrome_tint.with_alpha((chrome_tint.a + 0.14).min(1.0))
            } else {
                chrome_tint
            }),
        );
        engine.begin_d2d(None, None);
        if open || hovered {
            stroke_rrect(
                engine,
                rect,
                rad,
                if open {
                    ctx.accent.with_alpha(0.7)
                } else {
                    ctx.card_border()
                },
                1.0,
            );
        }
        draw_text(
            engine,
            label,
            Rect::new(rect.x + 12.0, rect.y, rect.w - 30.0, rect.h),
            11.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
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
                rect.right() - 13.0,
                rect.center_y(),
                10.0,
                1.7,
                &b,
            );
        }
        engine.end_d2d();
    }

    /// Closed-loop dropdown menu attached to `GlassMenuButton` (supports checkmarks & submenus).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_menu(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        width: f32,
        items: &[crate::overlays::RichMenuItem],
        hovered_idx: Option<usize>,
        anim_progress: f32,
    ) -> (Rect, Vec<Rect>) {
        crate::overlays::GlassSubmenu::draw(
            engine,
            ctx,
            (anchor.x, anchor.bottom() + 6.0),
            width,
            items,
            hovered_idx,
            anim_progress,
        )
    }
}

impl GlassDatePicker {
    /// Renders an interactive SwiftUI 27 month calendar popover anchored beneath `anchor`.
    /// Uses `GlassSurfaceRole::Popover` so it retains blur even at global `0%`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_calendar_popover(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        month_title: &str,
        selected_day: u32,
        anim_progress: f32,
    ) -> Rect {
        Self::draw_calendar_interactive(
            engine,
            ctx,
            anchor,
            2026,
            12,
            selected_day,
            month_title,
            anim_progress,
        )
        .0
    }

    /// Returns `(w, h, prev_month_rect, next_month_rect, day_rects[(day, rect)])` in popup-local dp.
    pub fn measure_calendar(year: i32, month: u32) -> (f32, f32, Rect, Rect, Vec<(u32, Rect)>) {
        let w = 236.0;
        let h = 236.0;
        let prev_r = Rect::new(w - 56.0, 10.0, 22.0, 22.0);
        let next_r = Rect::new(w - 30.0, 10.0, 22.0, 22.0);
        let cw = (w - 20.0) / 7.0;
        let start_col = CalendarMath::weekday(year, month, 1);
        let days = CalendarMath::days_in_month(year, month);
        let mut day_rects = Vec::with_capacity(days as usize);
        for d in 1..=days {
            let slot = start_col + (d - 1) as usize;
            let col = slot % 7;
            let row = slot / 7;
            day_rects.push((
                d,
                Rect::new(10.0 + col as f32 * cw, 56.0 + row as f32 * 26.0, cw, 24.0),
            ));
        }
        (w, h, prev_r, next_r, day_rects)
    }

    /// Shared Direct2D calendar renderer used by both in-window popover and OS-level `SmoothGlassPopup`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_calendar_raw(
        dc: &ID2D1DeviceContext,
        factory: &ID2D1Factory1,
        dwrite: &IDWriteFactory,
        base: Rect,
        year: i32,
        month: u32,
        selected_day: u32,
        title_override: &str,
        theme: &ThemeConfig,
        is_dark: bool,
    ) -> (Rect, Rect, Vec<(u32, Rect)>) {
        let pop_rad = theme
            .corner_radius_for(GlassSurfaceRole::Popover)
            .min(base.w.min(base.h) * 0.5)
            .max(0.0);
        let prev_r = Rect::new(base.right() - 56.0, base.y + 10.0, 22.0, 22.0);
        let next_r = Rect::new(base.right() - 30.0, base.y + 10.0, 22.0, 22.0);
        let auto_title = format!("{}年 {}月", year, month);
        let title = if title_override.is_empty() {
            auto_title.as_str()
        } else {
            title_override
        };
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
            Rect::new(base.x + 14.0, base.y + 10.0, base.w - 76.0, 22.0),
            12.0,
            DWRITE_FONT_WEIGHT_BOLD,
            txt_pri,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );
        let btn_rad = concentric_radius(pop_rad, 10.0, next_r);
        raw_fill_rrect(dc, prev_r, btn_rad, subtle);
        raw_fill_rrect(dc, next_r, btn_rad, subtle);
        if let Some(b) = raw_brush(dc, txt_pri) {
            draw_icon(
                dc,
                factory,
                Icon::ChevronLeft,
                prev_r.center_x(),
                prev_r.center_y(),
                9.0,
                1.7,
                &b,
            );
            draw_icon(
                dc,
                factory,
                Icon::ChevronRight,
                next_r.center_x(),
                next_r.center_y(),
                9.0,
                1.7,
                &b,
            );
        }
        let weekdays = ["日", "一", "二", "三", "四", "五", "六"];
        let cw = (base.w - 20.0) / 7.0;
        for (i, wd) in weekdays.iter().enumerate() {
            raw_draw_text(
                dc,
                dwrite,
                wd,
                Rect::new(base.x + 10.0 + i as f32 * cw, base.y + 36.0, cw, 18.0),
                9.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                txt_sec,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            );
        }
        let start_col = CalendarMath::weekday(year, month, 1);
        let days = CalendarMath::days_in_month(year, month);
        let mut day_rects = Vec::with_capacity(days as usize);
        for d in 1..=days {
            let slot = start_col + (d - 1) as usize;
            let col = slot % 7;
            let row = slot / 7;
            let dr = Rect::new(
                base.x + 10.0 + col as f32 * cw,
                base.y + 56.0 + row as f32 * 26.0,
                cw,
                24.0,
            );
            day_rects.push((d, dr));
            let sel = d == selected_day;
            if sel {
                raw_fill_rrect(
                    dc,
                    Rect::new(dr.center_x() - 11.0, dr.center_y() - 11.0, 22.0, 22.0),
                    11.0,
                    accent,
                );
            }
            raw_draw_text(
                dc,
                dwrite,
                &d.to_string(),
                dr,
                10.5,
                if sel {
                    DWRITE_FONT_WEIGHT_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                },
                if sel { ColorF::WHITE } else { txt_pri },
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            );
        }
        (prev_r, next_r, day_rects)
    }

    /// Real calendar popover powered by `CalendarMath` with prev/next month buttons & day hit rects.
    /// Returns `(panel_rect, prev_month_rect, next_month_rect, day_rects[(day, rect)])`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_calendar_interactive(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        year: i32,
        month: u32,
        selected_day: u32,
        title_override: &str,
        anim_progress: f32,
    ) -> (Rect, Rect, Rect, Vec<(u32, Rect)>) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return (
                Rect::default(),
                Rect::default(),
                Rect::default(),
                Vec::new(),
            );
        }
        let ctx = &ctx.overlay(engine, GlassSurfaceRole::Popover);
        let w = 236.0;
        let h = 236.0;
        let base = Rect::new(
            (anchor.right() - w).max(8.0),
            anchor.bottom() + 6.0 + (1.0 - p) * -4.0,
            w,
            h,
        );
        let pop_glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::Popover, ctx.is_dark, ctx.reduce_transparency);
        let pop_rad = ctx
            .theme
            .corner_radius_for(GlassSurfaceRole::Popover)
            .max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            base,
            pop_rad,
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
        let (prev_r, next_r, day_rects) = Self::draw_calendar_raw(
            &engine.d2d_dc,
            &engine.d2d_factory,
            &engine.dwrite,
            base,
            year,
            month,
            selected_day,
            title_override,
            ctx.theme,
            ctx.is_dark,
        );
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        (base, prev_r, next_r, day_rects)
    }
}

pub struct GlassSparkline;

/// Radius of the sparkline's terminal dot (dp).
const SPARKLINE_END_DOT_RADIUS: f32 = 2.8;
/// Horizontal inset of the sparkline plot inside `rect` (dp).
/// Kept at least as large as the end-dot radius so the dot centred on the last sample fits
/// completely inside `rect` instead of being clipped in half by `rect.right()`.
const SPARKLINE_X_INSET: f32 = 3.0;

impl GlassSparkline {
    /// Minimalist SwiftUI `Chart` sparkline curve for dashboards & desktop widgets.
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
        // Geometry: inset the horizontal plot range by one radius (3 dp, the end-dot radius is
        // 2.8 dp) on both sides. Sample x positions stay linearly mapped, now from
        // `plot_x` to `plot_x + plot_w = rect.right() - inset`, so the terminal dot at the last
        // sample is centred 3 dp inside `rect.right()` and is never clipped in half. The
        // vertical mapping is unchanged; very narrow rects collapse gracefully to the centre.
        let inset = SPARKLINE_X_INSET.min(rect.w.max(0.0) * 0.5).max(0.0);
        let plot_x = rect.x + inset;
        let plot_w = (rect.w - inset * 2.0).max(0.0);
        let step_x = plot_w / (values.len() - 1) as f32;
        if let Ok(b) = engine.brush(col) {
            for i in 0..values.len() - 1 {
                let x0 = plot_x + i as f32 * step_x;
                let y0 = rect.bottom() - ((values[i] - min_v) / span) * (rect.h - 4.0) - 2.0;
                let x1 = plot_x + (i + 1) as f32 * step_x;
                let y1 = rect.bottom() - ((values[i + 1] - min_v) / span) * (rect.h - 4.0) - 2.0;
                unsafe {
                    engine.d2d_dc.DrawLine(
                        Vector2 { X: x0, Y: y0 },
                        Vector2 { X: x1, Y: y1 },
                        &b,
                        1.8,
                        None,
                    );
                }
            }
            // Crisp end dot
            let last_x = plot_x + plot_w;
            let last_y =
                rect.bottom() - ((values[values.len() - 1] - min_v) / span) * (rect.h - 4.0) - 2.0;
            unsafe {
                engine.d2d_dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: Vector2 {
                            X: last_x,
                            Y: last_y,
                        },
                        radiusX: SPARKLINE_END_DOT_RADIUS,
                        radiusY: SPARKLINE_END_DOT_RADIUS,
                    },
                    &b,
                );
            }
        }
    }
}

pub struct GlassStatusBanner;

impl GlassStatusBanner {
    /// Inline SwiftUI callout/status banner (info, success, warning, error).
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        icon: Icon,
        text: &str,
        color: ColorF,
    ) {
        fill_rrect(
            engine,
            rect,
            10.0,
            color.with_alpha(if ctx.is_dark { 0.16 } else { 0.10 }),
        );
        stroke_rrect(
            engine,
            rect,
            10.0,
            color.with_alpha(if ctx.is_dark { 0.30 } else { 0.22 }),
            1.0,
        );
        if let Ok(b) = engine.brush(color) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                icon,
                rect.x + 18.0,
                rect.center_y(),
                13.5,
                1.8,
                &b,
            );
        }
        draw_text(
            engine,
            text,
            Rect::new(rect.x + 34.0, rect.y, (rect.w - 44.0).max(20.0), rect.h),
            11.0,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
}

pub struct GlassSkeleton;

impl GlassSkeleton {
    /// SwiftUI `.redacted(reason: .placeholder)` animated shimmer bar placeholder.
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, phase: f32) {
        let pulse = 0.5 + 0.5 * (phase * 2.8).sin();
        let a = if ctx.is_dark {
            0.07 + 0.05 * pulse
        } else {
            0.06 + 0.045 * pulse
        };
        let col = if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, a)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, a)
        };
        fill_rrect(engine, rect, (rect.h * 0.5).min(6.0), col);
    }
}

#[cfg(test)]
mod sparkline_tests {
    use super::{SPARKLINE_END_DOT_RADIUS, SPARKLINE_X_INSET};

    #[test]
    fn sparkline_x_inset_keeps_terminal_dot_inside_the_rect() {
        // The plot is inset by 3 dp on both sides and the terminal dot radius is 2.8 dp, so the
        // last dot spans [right - 5.8 dp, right - 0.2 dp]: fully inside the rect.
        assert!(SPARKLINE_X_INSET >= SPARKLINE_END_DOT_RADIUS);
        let rect_right = 120.0_f32;
        let last_dot_center_x = rect_right - SPARKLINE_X_INSET;
        assert!(last_dot_center_x + SPARKLINE_END_DOT_RADIUS <= rect_right);
        assert!(last_dot_center_x - SPARKLINE_END_DOT_RADIUS >= 0.0);
    }
}
