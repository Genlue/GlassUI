//! SwiftUI 27 docked right `.inspector(isPresented:content:)` Liquid Glass panel.
//! Governed by `GlassSurfaceRole::Inspector` (independently tunable in `参数调节`).

use glass_core::{GlassSurfaceRole, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING,
};

use crate::primitives::{draw_icon, draw_text, fill_rect, fill_rrect, GlassContext, Icon};

/// Geometry returned by `GlassInspector::draw` for close button & resize handle hit-testing.
#[derive(Debug, Clone, Copy, Default)]
pub struct InspectorFrame {
    pub body: Rect,
    pub close_btn: Rect,
    pub resize_handle: Rect,
}

pub struct GlassInspector;

impl GlassInspector {
    /// Renders a docked trailing Liquid Glass inspector panel with header, divider & resize handle.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        title: &str,
        subtitle: Option<&str>,
        hover_close: bool,
        resize_active: bool,
    ) -> InspectorFrame {
        if rect.w < 16.0 || rect.h < 16.0 {
            return InspectorFrame::default();
        }
        let ctx = &ctx.overlay(engine, GlassSurfaceRole::Inspector);
        let insp_glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::Inspector, ctx.is_dark, ctx.reduce_transparency);
        let insp_res = ctx
            .theme
            .resolve_role(GlassSurfaceRole::Inspector, ctx.is_dark);
        let rad = ctx.corner_radius(GlassSurfaceRole::Inspector, rect);
        engine.draw_glass_dp(
            ctx.overlay_backdrop,
            rect,
            rad,
            &insp_glass,
            ctx.is_dark,
            ctx.appears_active,
            false,
            (0.0, 0.0),
            Some(insp_res.tint_color),
        );

        let header_h = 48.0;
        let close_btn = Rect::new(rect.right() - 34.0, rect.y + 13.0, 22.0, 22.0);
        let resize_handle = Rect::new(rect.x - 3.0, rect.y, 6.0, rect.h);

        engine.begin_d2d(None, None);
        // Leading hairline divider (accented while dragging resize handle)
        fill_rect(
            engine,
            Rect::new(
                rect.x,
                rect.y,
                if resize_active { 2.0 } else { 1.0 },
                rect.h,
            ),
            if resize_active {
                ctx.accent
            } else {
                ctx.separator()
            },
        );
        draw_text(
            engine,
            title,
            Rect::new(
                rect.x + 16.0,
                rect.y + 10.0,
                (rect.w - 58.0).max(16.0),
                20.0,
            ),
            12.5,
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
                    rect.x + 16.0,
                    rect.y + 28.0,
                    (rect.w - 58.0).max(16.0),
                    14.0,
                ),
                9.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_secondary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        if hover_close {
            fill_rrect(engine, close_btn, 11.0, ctx.subtle_fill());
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
                close_btn.center_x(),
                close_btn.center_y(),
                10.0,
                1.7,
                &b,
            );
        }
        fill_rect(
            engine,
            Rect::new(
                rect.x + 12.0,
                rect.y + header_h,
                (rect.w - 24.0).max(0.0),
                1.0,
            ),
            ctx.separator(),
        );
        engine.end_d2d();

        InspectorFrame {
            body: Rect::new(
                rect.x,
                rect.y + header_h + 1.0,
                rect.w,
                (rect.h - header_h - 1.0).max(0.0),
            ),
            close_btn,
            resize_handle,
        }
    }
}
