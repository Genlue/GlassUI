//! Solid high-readability containers (`GlassCard`, `GlassSectionHeader`, `GlassBadge`).
//!
//! Follows the SwiftUI 27 & Android merged hierarchy:
//! Form/Card body stays solid and crisp; interactive controls and floating chrome use Liquid Glass.

use glass_core::{ColorF, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};

use crate::primitives::{draw_text, fill_rect, fill_rrect, stroke_rrect, GlassContext};

pub struct GlassCard;

impl GlassCard {
    /// Renders a clean elevated content card with hairline border & subtle top specular rim.
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, radius: f32) {
        fill_rrect(engine, rect, radius, ctx.card_bg());
        stroke_rrect(engine, rect, radius, ctx.card_border(), 1.0);
        // Subtle top horizontal specular hairline (pure vertical lighting, zero left/right glow).
        fill_rect(
            engine,
            Rect::new(rect.x + radius, rect.y + 0.5, (rect.w - radius * 2.0).max(0.0), 1.0),
            if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.12)
            } else {
                ColorF::rgba(1.0, 1.0, 1.0, 0.85)
            },
        );
    }
}

pub struct GlassSectionHeader;

impl GlassSectionHeader {
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, title: &str, subtitle: Option<&str>) {
        draw_text(
            engine,
            title,
            Rect::new(rect.x, rect.y, rect.w, 22.0),
            13.5,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        if let Some(sub) = subtitle {
            draw_text(
                engine,
                sub,
                Rect::new(rect.x, rect.y + 22.0, rect.w, 18.0),
                11.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_secondary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
    }
}

pub struct GlassBadge;

impl GlassBadge {
    /// Renders a subtle semantic or accent status pill badge.
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, label: &str, color: ColorF, dot: bool) {
        let bg_alpha = if ctx.is_dark { 0.18 } else { 0.11 };
        fill_rrect(engine, rect, rect.h * 0.5, color.with_alpha(bg_alpha));
        if dot {
            fill_rrect(engine, Rect::new(rect.x + 9.0, rect.center_y() - 3.0, 6.0, 6.0), 3.0, color);
            draw_text(
                engine,
                label,
                Rect::new(rect.x + 19.0, rect.y, rect.w - 25.0, rect.h),
                10.5,
                DWRITE_FONT_WEIGHT_BOLD,
                color,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        } else {
            draw_text(
                engine,
                label,
                rect,
                10.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                color,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
    }
}
