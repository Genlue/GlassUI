//! SwiftUI 27 `.toolbar` grouped Liquid Glass capsule toolbar.
//!
//! 1:1 mapping:
//! - macOS SwiftUI 27: `.toolbar { ToolbarItemGroup { ... } }`
//! - Android miuix-glass: `GlassFloatingToolbar`

use glass_core::Rect;
use glass_win::GlassEngine;

use crate::primitives::{draw_icon, fill_rect, GlassContext, Icon};

#[derive(Debug, Clone, Copy)]
pub struct ToolbarItem {
    pub icon: Icon,
    pub active: bool,
    pub press_scale: f32,
}

pub struct GlassToolbar;

impl GlassToolbar {
    /// Draws a unified grouped glass capsule toolbar with optional dividers & per-element auto-contrast.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        items: &[ToolbarItem],
        show_dividers: bool,
    ) {
        if items.is_empty() {
            return;
        }
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            rect.h * 0.5,
            &ctx.glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(ctx.tint),
        );

        // Subtle macOS 27 outer gray hairline rim matching `SidebarToggleCapsule` & `HistoryNavCapsule`.
        engine.begin_d2d(None, None);
        let rim = if ctx.is_dark {
            glass_core::ColorF::rgba(1.0, 1.0, 1.0, 0.16)
        } else {
            glass_core::ColorF::rgba(0.0, 0.0, 0.0, 0.09)
        };
        crate::primitives::stroke_rrect(
            engine,
            Rect::new(rect.x + 0.5, rect.y + 0.5, rect.w - 1.0, rect.h - 1.0),
            (rect.h - 1.0) * 0.5,
            rim,
            0.85,
        );
        engine.end_d2d();

        let slot_w = rect.w / items.len() as f32;
        if show_dividers && items.len() > 1 {
            engine.begin_d2d(None, None);
            for i in 1..items.len() {
                let dx = rect.x + i as f32 * slot_w;
                fill_rect(engine, Rect::new(dx, rect.y + 8.0, 1.0, rect.h - 16.0), ctx.separator());
            }
            engine.end_d2d();
        }

        for (i, item) in items.iter().enumerate() {
            let ir = Rect::new(rect.x + i as f32 * slot_w, rect.y, slot_w, rect.h);
            let sz = 15.0 * item.press_scale;
            if item.active {
                // Selected / active toolbar item strictly preserves accent color (exempt from auto-contrast).
                engine.begin_d2d(None, None);
                if let Ok(ab) = engine.brush(ctx.accent) {
                    draw_icon(&engine.d2d_dc, &engine.d2d_factory, item.icon, ir.center_x(), ir.center_y(), sz, 1.85, &ab);
                }
                engine.end_d2d();
            } else if ctx.theme.auto_contrast_foreground {
                engine.begin_d2d(Some(&engine.pool.mask), Some([0.0, 0.0, 0.0, 0.0]));
                if let Ok(wb) = engine.brush(glass_core::ColorF::WHITE) {
                    draw_icon(&engine.d2d_dc, &engine.d2d_factory, item.icon, ir.center_x(), ir.center_y(), sz, 1.7, &wb);
                }
                engine.end_d2d();
                engine.composite_auto_contrast_dp(ctx.crisp_backdrop, ir, ctx.tint, ctx.is_dark, 0.92, false);
            } else {
                engine.begin_d2d(None, None);
                if let Ok(pb) = engine.brush(ctx.txt_primary()) {
                    draw_icon(&engine.d2d_dc, &engine.d2d_factory, item.icon, ir.center_x(), ir.center_y(), sz, 1.7, &pb);
                }
                engine.end_d2d();
            }
        }
    }
}
