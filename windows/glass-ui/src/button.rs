//! SwiftUI 27 `.buttonStyle(.glass)` / `.glassProminent` / `GlassIconButton`.
//!
//! 1:1 mapping:
//! - macOS SwiftUI 27: `Button(...).buttonStyle(.glass)` / `.buttonStyle(.glassProminent)`
//! - Android miuix-glass: `GlassIconButton` / `GlassFloatingActionButton`

use glass_core::{ColorF, GlassSurfaceRole, LiquidGlass, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER,
};

use crate::primitives::{
    draw_icon, draw_text, fill_rrect, press_intensity, press_veil, scale_about_center,
    stroke_rrect, GlassContext, Icon,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlassButtonStyle {
    /// SwiftUI `.buttonStyle(.glass)` — clear liquid glass pill with pure top/bottom highlight.
    Glass,
    /// SwiftUI `.buttonStyle(.glassProminent)` — accent-tinted liquid glass (exempt from auto-contrast!).
    Prominent,
    /// Clean bordered neutral button inside solid forms.
    Bordered,
    /// Destructive semantic button (exempt from auto-contrast).
    Destructive,
}

pub struct GlassButton;

impl GlassButton {
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: &str,
        icon: Option<Icon>,
        style: GlassButtonStyle,
        press_scale: f32,
        hovered: bool,
    ) {
        Self::draw_alpha(engine, ctx, rect, label, icon, style, press_scale, hovered, 1.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_alpha(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: &str,
        icon: Option<Icon>,
        style: GlassButtonStyle,
        press_scale: f32,
        hovered: bool,
        opacity: f32,
    ) {
        let op = opacity.clamp(0.0, 1.0);
        if op <= 0.004 {
            return;
        }
        let press_t = press_intensity(press_scale);
        let r = scale_about_center(rect, press_scale);
        let rad = ctx.corner_radius(GlassSurfaceRole::Chrome, r);

        match style {
            GlassButtonStyle::Glass => {
                let tint = if hovered || press_t > 0.01 {
                    ctx.tint.with_alpha((ctx.tint.a + (if hovered { 0.08 } else { 0.0 }) + 0.14 * press_t).min(1.0))
                } else {
                    ctx.tint
                };
                engine.draw_glass_dp_alpha(
                    ctx.backdrop,
                    r,
                    rad,
                    &ctx.glass,
                    ctx.is_dark,
                    ctx.appears_active,
                    true,
                    (0.0, 0.0),
                    Some(tint),
                    op,
                );
                if press_t > 0.01 {
                    engine.begin_d2d(None, None);
                    let veil = press_veil(ctx.is_dark, press_t);
                    fill_rrect(engine, r, rad, veil.with_alpha(veil.a * op));
                    engine.end_d2d();
                }
                let fg = ctx.txt_primary().with_alpha(ctx.txt_primary().a * op);
                draw_button_content(engine, r, label, icon, fg, false);
            }
            GlassButtonStyle::Prominent => {
                let prom = LiquidGlass::prominent(ctx.accent);
                let eff_alpha = if ctx.appears_active {
                    ((if hovered { 0.94 } else { 0.86 }) + 0.10 * press_t).min(1.0)
                } else {
                    0.72
                };
                engine.draw_glass_dp_alpha(
                    ctx.backdrop,
                    r,
                    rad,
                    &prom,
                    ctx.is_dark,
                    ctx.appears_active,
                    true,
                    (0.0, 0.0),
                    Some(ctx.accent.with_alpha(eff_alpha)),
                    op,
                );
                if press_t > 0.01 {
                    engine.begin_d2d(None, None);
                    fill_rrect(engine, r, rad, ColorF::rgba(0.0, 0.0, 0.0, 0.14 * press_t * op));
                    engine.end_d2d();
                }
                draw_button_content(engine, r, label, icon, ColorF::WHITE.with_alpha(op), true);
            }
            GlassButtonStyle::Bordered => {
                engine.begin_d2d(None, None);
                let base_bg = if hovered {
                    if ctx.is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.12) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.08) }
                } else {
                    ctx.subtle_fill()
                };
                let bg = base_bg.with_alpha((base_bg.a + 0.10 * press_t).min(1.0));
                fill_rrect(engine, r, rad, bg.with_alpha(bg.a * op));
                let bd = ctx.card_border();
                stroke_rrect(engine, r, rad, bd.with_alpha(bd.a * op), 1.0);
                engine.end_d2d();
                let fg = ctx.txt_primary();
                draw_button_content(engine, r, label, icon, fg.with_alpha(fg.a * op), false);
            }
            GlassButtonStyle::Destructive => {
                let red = ColorF::from_hex(0xEF4444);
                let alpha = ((if hovered { 0.24 } else { 0.16 }) + 0.16 * press_t).min(1.0);
                let d_glass = LiquidGlass::regular().with_tint(red.with_alpha(alpha));
                engine.draw_glass_dp_alpha(
                    ctx.backdrop,
                    r,
                    rad,
                    &d_glass,
                    ctx.is_dark,
                    ctx.appears_active,
                    true,
                    (0.0, 0.0),
                    Some(red.with_alpha(alpha)),
                    op,
                );
                if press_t > 0.01 {
                    engine.begin_d2d(None, None);
                    fill_rrect(engine, r, rad, red.with_alpha(0.10 * press_t * op));
                    engine.end_d2d();
                }
                draw_button_content(engine, r, label, icon, red.with_alpha(op), true);
            }
        }
    }
}

fn draw_button_content(
    engine: &GlassEngine,
    r: Rect,
    label: &str,
    icon: Option<Icon>,
    color: ColorF,
    bold: bool,
) {
    engine.begin_d2d(None, None);
    let wt = if bold { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_MEDIUM };
    if let Some(ic) = icon {
        let icon_x = r.x + 16.0;
        if let Ok(b) = engine.brush(color) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, ic, icon_x, r.center_y(), 13.5, 1.75, &b);
        }
        draw_text(
            engine,
            label,
            Rect::new(r.x + 26.0, r.y, (r.w - 34.0).max(0.0), r.h),
            11.5,
            wt,
            color,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    } else {
        draw_text(
            engine,
            label,
            r,
            11.5,
            wt,
            color,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
    engine.end_d2d();
}

pub struct GlassIconButton;

impl GlassIconButton {
    /// Circular liquid glass icon button (`Button { Image(...) }.buttonStyle(.glass)`).
    /// Supports per-element GPU auto-contrast when `accent_override` is `None`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        icon: Icon,
        accent_override: Option<ColorF>,
        prominent: bool,
        press_scale: f32,
        hovered: bool,
        draw_surface: bool,
    ) {
        let press_t = press_intensity(press_scale);
        let r = scale_about_center(rect, press_scale);
        let rad = ctx.corner_radius(GlassSurfaceRole::Chrome, r);

        if draw_surface {
            if prominent {
                let c = accent_override.unwrap_or(ctx.accent);
                let prom = LiquidGlass::prominent(c);
                engine.draw_glass_dp(
                    ctx.backdrop,
                    r,
                    rad,
                    &prom,
                    ctx.is_dark,
                    ctx.appears_active,
                    true,
                    (0.0, 0.0),
                    Some(c.with_alpha(if ctx.appears_active { (0.88 + 0.10 * press_t).min(1.0) } else { 0.72 })),
                );
                if press_t > 0.01 {
                    engine.begin_d2d(None, None);
                    fill_rrect(engine, r, rad, ColorF::rgba(0.0, 0.0, 0.0, 0.14 * press_t));
                    engine.end_d2d();
                }
            } else {
                let tint = if hovered || press_t > 0.01 {
                    ctx.tint.with_alpha((ctx.tint.a + (if hovered { 0.08 } else { 0.0 }) + 0.14 * press_t).min(1.0))
                } else {
                    ctx.tint
                };
                engine.draw_glass_dp(
                    ctx.backdrop,
                    r,
                    rad,
                    &ctx.glass,
                    ctx.is_dark,
                    ctx.appears_active,
                    true,
                    (0.0, 0.0),
                    Some(tint),
                );
                if press_t > 0.01 {
                    engine.begin_d2d(None, None);
                    fill_rrect(engine, r, rad, press_veil(ctx.is_dark, press_t));
                    engine.end_d2d();
                }
            }
        }

        if prominent {
            engine.begin_d2d(None, None);
            if let Ok(wb) = engine.brush(ColorF::WHITE) {
                draw_icon(&engine.d2d_dc, &engine.d2d_factory, icon, r.center_x(), r.center_y(), 15.0, 1.9, &wb);
            }
            engine.end_d2d();
        } else if let Some(c) = accent_override {
            engine.begin_d2d(None, None);
            if let Ok(cb) = engine.brush(c) {
                draw_icon(&engine.d2d_dc, &engine.d2d_factory, icon, r.center_x(), r.center_y(), 15.0, 1.85, &cb);
            }
            engine.end_d2d();
        } else if ctx.theme.auto_contrast_foreground {
            engine.begin_d2d(Some(&engine.pool.mask), Some([0.0, 0.0, 0.0, 0.0]));
            if let Ok(wb) = engine.brush(ColorF::WHITE) {
                draw_icon(&engine.d2d_dc, &engine.d2d_factory, icon, r.center_x(), r.center_y(), 15.0, 1.7, &wb);
            }
            engine.end_d2d();
            engine.composite_auto_contrast_dp(ctx.crisp_backdrop, r, ctx.tint, ctx.is_dark, 0.92, false);
        } else {
            engine.begin_d2d(None, None);
            if let Ok(pb) = engine.brush(ctx.txt_primary()) {
                draw_icon(&engine.d2d_dc, &engine.d2d_factory, icon, r.center_x(), r.center_y(), 15.0, 1.7, &pb);
            }
            engine.end_d2d();
        }
    }
}
