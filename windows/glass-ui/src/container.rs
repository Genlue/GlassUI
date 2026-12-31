//! SwiftUI 27 `GlassEffectContainer(spacing:)` — real GPU HLSL `smin` metaball liquid fusion!
//!
//! 1:1 mapping:
//! - macOS SwiftUI 27: `GlassEffectContainer(spacing:) { ... }`
//! - Android miuix-glass: `GlassEffectContainer(spacing, backdrop) { ... }`

use glass_core::Rect;
use glass_win::GlassEngine;

use crate::primitives::{draw_icon, fill_rrect, press_intensity, press_veil, GlassContext, Icon};

pub struct GlassEffectContainer;

impl GlassEffectContainer {
    /// Draws 1 to 4 sibling rounded/capsule glass elements fused continuously via
    /// polynomial smooth-minimum (`smin`) SDF in a single optical refraction + highlight pass.
    ///
    /// When `smooth_k_dp` is increased (or shapes move closer together), molten glass necks
    /// seamlessly bridge between adjacent buttons with unified pure vertical top/bottom highlights!
    pub fn draw_fused_icons(
        engine: &GlassEngine,
        ctx: &GlassContext,
        shapes: &[(Rect, f32)],
        icons: &[Icon],
        active_index: Option<usize>,
        smooth_k_dp: f32,
        show_shadow: bool,
    ) {
        Self::draw_fused_icons_with_press(
            engine,
            ctx,
            shapes,
            icons,
            active_index,
            None,
            1.0,
            smooth_k_dp,
            show_shadow,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_fused_icons_with_press(
        engine: &GlassEngine,
        ctx: &GlassContext,
        shapes: &[(Rect, f32)],
        icons: &[Icon],
        active_index: Option<usize>,
        pressed_index: Option<usize>,
        press_scale: f32,
        smooth_k_dp: f32,
        show_shadow: bool,
    ) {
        engine.draw_glass_union_dp(
            ctx.backdrop,
            shapes,
            smooth_k_dp,
            &ctx.glass,
            ctx.is_dark,
            ctx.appears_active,
            show_shadow,
            Some(ctx.tint),
        );

        for (i, ((rect, rad), icon)) in shapes.iter().zip(icons.iter()).enumerate() {
            let p_scale = if pressed_index == Some(i) {
                press_scale
            } else {
                1.0
            };
            let press_t = press_intensity(p_scale);
            let ic_sz = 15.5 * (1.0 + (p_scale - 1.0) * 1.15);
            if press_t > 0.01 {
                engine.begin_d2d(None, None);
                fill_rrect(engine, *rect, *rad, press_veil(ctx.is_dark, press_t));
                engine.end_d2d();
            }
            if active_index == Some(i) {
                engine.begin_d2d(None, None);
                if let Ok(ab) = engine.brush(ctx.accent) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        *icon,
                        rect.center_x(),
                        rect.center_y(),
                        ic_sz,
                        1.9,
                        &ab,
                    );
                }
                engine.end_d2d();
            } else if ctx.theme.auto_contrast_foreground {
                engine.begin_d2d(Some(&engine.pool.mask), Some([0.0, 0.0, 0.0, 0.0]));
                if let Ok(wb) = engine.brush(glass_core::ColorF::WHITE) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        *icon,
                        rect.center_x(),
                        rect.center_y(),
                        ic_sz,
                        1.7,
                        &wb,
                    );
                }
                engine.end_d2d();
                engine.composite_auto_contrast_dp(
                    ctx.crisp_backdrop,
                    *rect,
                    ctx.tint,
                    ctx.is_dark,
                    0.92,
                    false,
                );
            } else {
                engine.begin_d2d(None, None);
                if let Ok(pb) = engine.brush(ctx.txt_primary()) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        *icon,
                        rect.center_x(),
                        rect.center_y(),
                        ic_sz,
                        1.7,
                        &pb,
                    );
                }
                engine.end_d2d();
            }
        }
    }
}
