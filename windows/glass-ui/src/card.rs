//! Solid high-readability content containers (`GlassCard`, `GlassSectionHeader`, `GlassBadge`).
//!
//! **Material rule (SwiftUI 27):** content embedded in the page flow is a *solid* surface —
//! `#FFFFFF` / `#1B1C20` fill + hairline border, no blur, no refraction, no specular glass
//! pass. Liquid Glass is reserved for floating chrome and overlays (bars, popovers, menus,
//! sheets, alerts, toasts, tooltips). `GlassCard` is the content-panel surface of `glass-ui`;
//! `GlassPanel` is its floating glass counterpart.

use glass_core::{ColorF, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};

use crate::primitives::{
    d2d_session, draw_text, fill_rect, fill_rrect, stroke_rrect, GlassContext,
};

pub struct GlassCard;

impl GlassCard {
    /// Default inner padding (dp) used by [`Self::draw_with`] and
    /// [`Self::draw_composable_default`].
    pub const DEFAULT_CONTENT_PADDING: f32 = 16.0;

    /// Renders a clean elevated content card with hairline border & subtle top specular rim.
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, radius: f32) {
        fill_rrect(engine, rect, radius, ctx.card_bg());
        stroke_rrect(engine, rect, radius, ctx.card_border(), 1.0);
        // Subtle top horizontal specular hairline (pure vertical lighting, zero left/right glow).
        fill_rect(
            engine,
            Rect::new(
                rect.x + radius,
                rect.y + 0.5,
                (rect.w - radius * 2.0).max(0.0),
                1.0,
            ),
            if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.12)
            } else {
                ColorF::rgba(1.0, 1.0, 1.0, 0.85)
            },
        );
    }

    /// Card container with a caller-provided content closure (SwiftUI-style `GroupBox` /
    /// `Card { content }`). The surface is painted first, then `content` receives the inner
    /// rect inset by 16 dp. Caller content must use the same active D2D recording as this call.
    pub fn draw_with<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        radius: f32,
        content: F,
    ) -> Rect
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        Self::draw(engine, ctx, rect, radius);
        let inner = rect.inset(16.0);
        content(engine, ctx, inner);
        inner
    }

    /// Card container with custom inner padding.
    pub fn draw_with_padding<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        radius: f32,
        padding: f32,
        content: F,
    ) -> Rect
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        Self::draw(engine, ctx, rect, radius);
        let inner = rect.inset(padding);
        content(engine, ctx, inner);
        inner
    }

    /// Inner content rect for a card: `rect.inset(padding)` (pure; no GPU needed).
    ///
    /// Shared by [`Self::draw_with`], [`Self::draw_with_padding`],
    /// [`Self::draw_composable`] and [`Self::draw_composable_default`].
    #[inline]
    pub fn content_rect(rect: Rect, padding: f32) -> Rect {
        rect.inset(padding)
    }

    /// **Composable** card container: paints the card surface, ends its own Direct2D session,
    /// then invokes `content` with **no active Direct2D session and no clip**.
    ///
    /// This mirrors [`crate::GlassPanel::draw`] / `GlassSheet::draw_with` content-closure
    /// semantics, so the closure may directly call standard glass controls (`GlassButton`,
    /// `GlassIconButton`, `ToggleState::draw`, `SegmentedState::draw`, `GlassPicker`, a nested
    /// `GlassPanel`, ...). Raw Direct2D work (`Text::draw`, `GlassBadge::draw`, `draw_text`,
    /// `fill_rect`, `fill_rrect`) must open its own `engine.begin_d2d(None, None)` /
    /// `engine.end_d2d()` pair inside the closure (for example with
    /// [`crate::d2d_session`]).
    ///
    /// Unlike the Sheet/Popover/Disclosure closures there is no reveal threshold: `content`
    /// runs on every call. The returned rect is the inner content rect
    /// (`Self::content_rect(rect, padding)`), also handed to the closure.
    ///
    /// The legacy [`Self::draw_with`] / [`Self::draw_with_padding`] are unchanged: they run
    /// inside the caller's active D2D recording and are only suitable for raw / `Text`
    /// content. Use this entry point (or [`Self::draw_composable_default`]) whenever the
    /// card should contain interactive glass controls.
    ///
    /// # Panics
    /// Panics when a Direct2D recording is still active at entry (finish it with
    /// `engine.end_d2d()` first).
    pub fn draw_composable<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        radius: f32,
        padding: f32,
        content: F,
    ) -> Rect
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        assert!(
            engine.active_d2d_layer().is_none(),
            "GlassCard::draw_composable must be called with no active Direct2D session: call engine.end_d2d() before drawing a composable card (its content closure also runs outside any Direct2D recording)"
        );
        // Surface only: open + close our own backbuffer session so the card shell can be
        // painted without the caller holding a D2D recording open.
        d2d_session(engine, |engine| Self::draw(engine, ctx, rect, radius));
        debug_assert!(
            engine.active_d2d_layer().is_none(),
            "GlassCard::draw_composable must finish painting its surface before invoking the content closure"
        );
        let inner = Self::content_rect(rect, padding);
        content(engine, ctx, inner);
        inner
    }

    /// [`Self::draw_composable`] with the default 16 dp inner padding.
    pub fn draw_composable_default<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        radius: f32,
        content: F,
    ) -> Rect
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        Self::draw_composable(
            engine,
            ctx,
            rect,
            radius,
            Self::DEFAULT_CONTENT_PADDING,
            content,
        )
    }
}

pub struct GlassSectionHeader;

impl GlassSectionHeader {
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        title: &str,
        subtitle: Option<&str>,
    ) {
        draw_text(
            engine,
            title,
            Rect::new(rect.x, rect.y, rect.w, glass_core::TypeScale::headline_dp() + 6.0),
            glass_core::TypeScale::headline_dp(),
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        if let Some(sub) = subtitle {
            draw_text(
                engine,
                sub,
                Rect::new(
                    rect.x,
                    rect.y + glass_core::TypeScale::headline_dp() + 6.0,
                    rect.w,
                    20.0,
                ),
                glass_core::TypeScale::caption_dp(),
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
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: &str,
        color: ColorF,
        dot: bool,
    ) {
        let bg_alpha = if ctx.is_dark { 0.18 } else { 0.11 };
        fill_rrect(engine, rect, rect.h * 0.5, color.with_alpha(bg_alpha));
        if dot {
            fill_rrect(
                engine,
                Rect::new(rect.x + 9.0, rect.center_y() - 3.0, 6.0, 6.0),
                3.0,
                color,
            );
            draw_text(
                engine,
                label,
                Rect::new(rect.x + 20.0, rect.y, rect.w - 26.0, rect.h),
                glass_core::TypeScale::caption2_dp(),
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
                glass_core::TypeScale::caption2_dp(),
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                color,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::button::{ButtonOptions, GlassButton, GlassIconButton, IconButtonOptions};
    use crate::primitives::Icon;

    /// Compile-time contract: a composable card closure runs with no active D2D, so standard
    /// glass controls can be called directly inside it, while raw `Text` opens its own
    /// `d2d_session`. Never executed (needs a live GPU).
    #[allow(dead_code)]
    fn composable_card_type_contract(engine: &GlassEngine, ctx: &GlassContext) {
        let _: Rect = GlassCard::draw_composable(
            engine,
            ctx,
            Rect::new(0.0, 0.0, 320.0, 240.0),
            16.0,
            16.0,
            |engine, inner_ctx, inner| {
                let _ = GlassButton::draw_with(
                    engine,
                    inner_ctx,
                    Rect::new(inner.x, inner.y, inner.w, 34.0),
                    ButtonOptions::new("查看指南").icon(Icon::Map),
                );
                let _ = GlassIconButton::draw_with(
                    engine,
                    inner_ctx,
                    Rect::new(inner.x, inner.y + 44.0, 36.0, 36.0),
                    IconButtonOptions::new(Icon::Plus)
                        .radius(10.0)
                        .icon_size(16.0),
                );
                d2d_session(engine, |engine| {
                    draw_text(
                        engine,
                        "raw text",
                        Rect::new(inner.x, inner.bottom() - 20.0, inner.w, 16.0),
                        11.0,
                        DWRITE_FONT_WEIGHT_MEDIUM,
                        inner_ctx.txt_primary(),
                        DWRITE_TEXT_ALIGNMENT_LEADING,
                        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                        false,
                    );
                });
            },
        );
        let _: Rect = GlassCard::draw_composable_default(
            engine,
            ctx,
            Rect::new(0.0, 0.0, 320.0, 240.0),
            16.0,
            |_engine, _ctx, inner| {
                let _ = inner;
            },
        );
        // Legacy raw-only entries keep their original signatures.
        let _: Rect = GlassCard::draw_with(engine, ctx, Rect::default(), 16.0, |_, _, _| {});
        let _: Rect =
            GlassCard::draw_with_padding(engine, ctx, Rect::default(), 16.0, 12.0, |_, _, _| {});
    }

    #[test]
    fn card_content_rect_matches_the_padding_contract() {
        let rect = Rect::new(20.0, 30.0, 260.0, 180.0);
        // Default 16 dp padding.
        assert_eq!(
            GlassCard::content_rect(rect, GlassCard::DEFAULT_CONTENT_PADDING),
            Rect::new(36.0, 46.0, 228.0, 148.0)
        );
        // Legacy `draw_with` uses the same 16 dp default.
        assert_eq!(GlassCard::DEFAULT_CONTENT_PADDING, 16.0);
        // Custom padding and zero padding.
        assert_eq!(
            GlassCard::content_rect(rect, 12.0),
            Rect::new(32.0, 42.0, 236.0, 156.0)
        );
        assert_eq!(GlassCard::content_rect(rect, 0.0), rect);
        // Oversized padding collapses to a zero-size rect at the centre (never negative).
        let collapsed = GlassCard::content_rect(rect, 500.0);
        assert_eq!(collapsed.w, 0.0);
        assert_eq!(collapsed.h, 0.0);
        // `draw_with`'s inline `rect.inset(16.0)` produces the identical rect.
        assert_eq!(
            GlassCard::content_rect(rect, GlassCard::DEFAULT_CONTENT_PADDING),
            rect.inset(16.0)
        );
    }
}
