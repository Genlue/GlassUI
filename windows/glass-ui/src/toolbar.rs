//! SwiftUI 27 `.toolbar` grouped Liquid Glass capsule toolbar + responsive overflow:
//! - `GlassToolbar::draw`: standard grouped capsule toolbar (governed by `GlassSurfaceRole::Toolbar`)
//! - `GlassToolbar::draw_responsive`: SwiftUI 27 `visibilityPriority`, `topBarPinnedTrailing`,
//!   `ToolbarOverflowMenu`, and `toolbarMinimizeBehavior` scroll-collapse
//! - `GlassOverflowMenu`: glass dropdown menu presenting overflowed toolbar items

use glass_core::{ColorF, GlassSurfaceRole, Rect, ThemeConfig};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, ID2D1Factory1};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};

use crate::primitives::{
    concentric_radius, draw_icon, fill_rect, fill_rrect, press_intensity, press_veil, raw_brush,
    raw_draw_text, raw_fill_rrect, scale_about_center, GlassContext, Icon, SELECTION_BLOCK_ALPHA,
};

#[derive(Debug, Clone, Copy)]
pub struct ToolbarItem {
    pub icon: Icon,
    pub active: bool,
    pub press_scale: f32,
}

/// SwiftUI 27 responsive toolbar item descriptor (`visibilityPriority`, `topBarPinnedTrailing`).
#[derive(Debug, Clone, Copy)]
pub struct ResponsiveToolbarItem<'a> {
    pub icon: Icon,
    pub label: &'a str,
    pub active: bool,
    pub press_scale: f32,
    /// Higher numbers remain visible longer when available width shrinks.
    pub visibility_priority: i32,
    /// Always pinned to the trailing edge (never moved into overflow).
    pub pinned_trailing: bool,
}

/// Layout result from `GlassToolbar::draw_responsive` for hit-testing & overflow popup.
#[derive(Debug, Clone)]
pub struct ResponsiveToolbarFrame {
    pub visible_rects: Vec<(usize, Rect)>,
    pub overflow_trigger: Option<Rect>,
    pub overflow_indices: Vec<usize>,
}

/// Hit-testing result returned by [`GlassToolbar::draw_frame`].
///
/// `bar` is the caller's toolbar capsule rect and `items` contains one equal-width slot rect per
/// item in the same order (empty when there are no items). Both use the unscaled `rect` passed
/// to the draw call, so the transient press-squish animation never moves hit targets.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolbarFrame {
    pub bar: Rect,
    pub items: Vec<Rect>,
}

pub struct GlassToolbar;

impl GlassToolbar {
    /// Draws a unified grouped glass capsule toolbar with optional dividers & per-element auto-contrast.
    /// Honors the caller's `ctx.glass` / `ctx.tint` (normally `GlassSurfaceRole::Chrome`) so all
    /// top-header capsules share identical mask color, opacity, blur & radius.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        items: &[ToolbarItem],
        show_dividers: bool,
    ) {
        let _ = Self::draw_inner(engine, ctx, rect, items, show_dividers, None);
    }

    /// Draws exactly like [`Self::draw`] and also returns the hit-testing frame (`bar` plus one
    /// equal-width rect per item) so hosts no longer recompute toolbar slots by hand.
    pub fn draw_frame(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        items: &[ToolbarItem],
        show_dividers: bool,
    ) -> ToolbarFrame {
        Self::draw_inner(engine, ctx, rect, items, show_dividers, None)
    }

    /// Returns the equal-width slot rects for `count` items laid out across `bar`, matching the
    /// slots used by [`Self::draw`] / [`Self::draw_frame`]. Returns an empty vec for `count == 0`.
    pub fn measure_items(bar: Rect, count: usize) -> Vec<Rect> {
        if count == 0 {
            return Vec::new();
        }
        let slot_w = bar.w / count as f32;
        (0..count)
            .map(|i| Rect::new(bar.x + i as f32 * slot_w, bar.y, slot_w, bar.h))
            .collect()
    }

    /// Draws a grouped glass capsule toolbar explicitly resolved from `role` (or honoring `ctx` if `None`).
    pub fn draw_with_surface(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        items: &[ToolbarItem],
        show_dividers: bool,
        role_override: Option<GlassSurfaceRole>,
    ) {
        let _ = Self::draw_inner(engine, ctx, rect, items, show_dividers, role_override);
    }

    /// Shared toolbar renderer behind `draw`, `draw_frame` and `draw_with_surface`.
    fn draw_inner(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        items: &[ToolbarItem],
        show_dividers: bool,
        role_override: Option<GlassSurfaceRole>,
    ) -> ToolbarFrame {
        if items.is_empty() {
            return ToolbarFrame {
                bar: rect,
                items: Vec::new(),
            };
        }
        // Find the most-pressed toolbar item so the whole capsule subtly swells and recovers
        // together with the pressed icon (press_scale > 1.0 → cap grows by 48% of the swell).
        let mut strongest_scale = 1.0_f32;
        let mut max_dev = 0.0_f32;
        for item in items {
            let dev = (item.press_scale - 1.0).abs();
            if dev > max_dev {
                max_dev = dev;
                strongest_scale = item.press_scale;
            }
        }
        let cap_scale = 1.0 + (strongest_scale - 1.0) * 0.48;
        let draw_rect = scale_about_center(rect, cap_scale);
        let (tb_glass, base_tint, rad) = match role_override {
            Some(role) => {
                let g = ctx.theme.resolve_role_with_reduce(role, ctx.is_dark, ctx.reduce_transparency);
                (
                    g,
                    g.resolve_tint(ctx.is_dark),
                    ctx.corner_radius(role, draw_rect),
                )
            }
            None => (
                ctx.glass,
                ctx.tint,
                ctx.corner_radius(GlassSurfaceRole::Chrome, draw_rect),
            ),
        };
        let cap_press_t = press_intensity(strongest_scale);
        let cap_tint = base_tint.with_alpha((base_tint.a + 0.08 * cap_press_t).min(1.0));

        engine.draw_glass_dp(
            ctx.backdrop,
            draw_rect,
            rad,
            &tb_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(cap_tint),
        );

        // Crisp thin outer contour only when AppleGlass-17 verbatim shader edge is disabled.
        if !engine.apple_edge.enabled {
            engine.begin_d2d(None, None);
            let rim = if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.20)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.115)
            };
            crate::primitives::stroke_rrect(
                engine,
                Rect::new(
                    draw_rect.x + 0.15,
                    draw_rect.y + 0.15,
                    draw_rect.w - 0.3,
                    draw_rect.h - 0.3,
                ),
                (draw_rect.h - 0.3) * 0.5,
                rim,
                0.55,
            );
            engine.end_d2d();
        }

        let slot_w = draw_rect.w / items.len() as f32;
        if show_dividers && items.len() > 1 {
            engine.begin_d2d(None, None);
            for i in 1..items.len() {
                let dx = draw_rect.x + i as f32 * slot_w;
                fill_rect(
                    engine,
                    Rect::new(dx, draw_rect.y + 8.0, 1.0, draw_rect.h - 16.0),
                    ctx.separator(),
                );
            }
            engine.end_d2d();
        }

        for (i, item) in items.iter().enumerate() {
            let ir = Rect::new(
                draw_rect.x + i as f32 * slot_w,
                draw_rect.y,
                slot_w,
                draw_rect.h,
            );
            let item_press_t = press_intensity(item.press_scale);
            if item_press_t > 0.01 {
                let slot_pill = Rect::new(
                    ir.x + 3.0,
                    ir.y + 3.0,
                    (ir.w - 6.0).max(4.0),
                    (ir.h - 6.0).max(4.0),
                );
                let slot_rad = concentric_radius(rad, 3.0, slot_pill);
                engine.begin_d2d(None, None);
                fill_rrect(
                    engine,
                    slot_pill,
                    slot_rad,
                    press_veil(ctx.is_dark, item_press_t),
                );
                engine.end_d2d();
            }
            let sz = 15.0 * (1.0 + (item.press_scale - 1.0) * 1.15);
            if item.active {
                // Selected / active toolbar item strictly preserves accent color (exempt from auto-contrast).
                engine.begin_d2d(None, None);
                if let Ok(ab) = engine.brush(ctx.accent) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        item.icon,
                        ir.center_x(),
                        ir.center_y(),
                        sz,
                        1.85,
                        &ab,
                    );
                }
                engine.end_d2d();
            } else if ctx.theme.auto_contrast_foreground {
                engine.begin_d2d(Some(&engine.pool.mask), Some([0.0, 0.0, 0.0, 0.0]));
                if let Ok(wb) = engine.brush(ColorF::WHITE) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        item.icon,
                        ir.center_x(),
                        ir.center_y(),
                        sz,
                        1.7,
                        &wb,
                    );
                }
                engine.end_d2d();
                engine.composite_auto_contrast_dp(
                    ctx.crisp_backdrop,
                    ir,
                    cap_tint,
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
                        item.icon,
                        ir.center_x(),
                        ir.center_y(),
                        sz,
                        1.7,
                        &pb,
                    );
                }
                engine.end_d2d();
            }
        }

        ToolbarFrame {
            bar: rect,
            items: Self::measure_items(rect, items.len()),
        }
    }

    /// SwiftUI 27 responsive toolbar with `visibilityPriority`, `topBarPinnedTrailing`,
    /// `ToolbarOverflowMenu`, and `minimize_t` (`0.0` normal .. `1.0` compact minimized on scroll).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_responsive(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        items: &[ResponsiveToolbarItem],
        minimize_t: f32,
        overflow_open: bool,
    ) -> ResponsiveToolbarFrame {
        let min_t = minimize_t.clamp(0.0, 1.0);
        let eff_h = rect.h * (1.0 - 0.22 * min_t);
        let eff_rect = Rect::new(rect.x, rect.center_y() - eff_h * 0.5, rect.w, eff_h);
        let slot_w = (36.0 - 6.0 * min_t).max(26.0);
        let max_slots = ((eff_rect.w / slot_w).floor() as usize).max(1);

        let mut pinned: Vec<usize> = Vec::new();
        let mut normal: Vec<usize> = Vec::new();
        for (i, it) in items.iter().enumerate() {
            if it.pinned_trailing {
                pinned.push(i);
            } else {
                normal.push(i);
            }
        }

        let need_overflow = pinned.len() + normal.len() > max_slots;
        let overflow_slot = if need_overflow { 1 } else { 0 };
        let keep_normal = max_slots.saturating_sub(pinned.len() + overflow_slot);

        // Keep highest-priority normal items; preserve original order among kept items.
        let mut ranked = normal.clone();
        ranked.sort_by(|&a, &b| {
            items[b]
                .visibility_priority
                .cmp(&items[a].visibility_priority)
                .then_with(|| a.cmp(&b))
        });
        let kept_set: Vec<usize> = ranked.iter().copied().take(keep_normal).collect();
        let overflow_indices: Vec<usize> = normal
            .iter()
            .copied()
            .filter(|idx| !kept_set.contains(idx))
            .collect();

        let mut visible_indices: Vec<usize> = normal
            .into_iter()
            .filter(|idx| kept_set.contains(idx))
            .collect();
        visible_indices.extend(pinned.iter().copied());

        let mut draw_items: Vec<ToolbarItem> = visible_indices
            .iter()
            .map(|&idx| {
                let it = items[idx];
                ToolbarItem {
                    icon: it.icon,
                    active: it.active,
                    press_scale: it.press_scale,
                }
            })
            .collect();
        let has_more = !overflow_indices.is_empty();
        if has_more {
            draw_items.push(ToolbarItem {
                icon: Icon::More,
                active: overflow_open,
                press_scale: 1.0,
            });
        }

        let capsule_w = (draw_items.len() as f32 * slot_w).min(eff_rect.w);
        let capsule_r = Rect::new(eff_rect.right() - capsule_w, eff_rect.y, capsule_w, eff_h);
        let _ = Self::draw_inner(
            engine,
            ctx,
            capsule_r,
            &draw_items,
            false,
            Some(GlassSurfaceRole::Toolbar),
        );

        let slots = Self::measure_items(capsule_r, draw_items.len());
        let mut visible_rects = Vec::with_capacity(visible_indices.len());
        for (slot, &orig_idx) in visible_indices.iter().enumerate() {
            visible_rects.push((orig_idx, slots[slot]));
        }
        let overflow_trigger = if has_more {
            slots.last().copied()
        } else {
            None
        };

        ResponsiveToolbarFrame {
            visible_rects,
            overflow_trigger,
            overflow_indices,
        }
    }
}

/// Floating `ToolbarOverflowMenu` dropdown showing items folded out of a narrow `GlassToolbar`.
pub struct GlassOverflowMenu;

impl GlassOverflowMenu {
    pub fn measure(overflow_count: usize) -> (f32, f32, Vec<Rect>) {
        let w = 176.0;
        let row_h = 32.0;
        let pad = 6.0;
        let h = overflow_count as f32 * row_h + pad * 2.0;
        let rects = (0..overflow_count)
            .map(|pos| Rect::new(pad, pad + pos as f32 * row_h, w - pad * 2.0, row_h))
            .collect();
        (w, h, rects)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_items_raw(
        dc: &ID2D1DeviceContext,
        factory: &ID2D1Factory1,
        dwrite: &IDWriteFactory,
        r: Rect,
        items: &[ResponsiveToolbarItem],
        overflow_indices: &[usize],
        hovered_pos: Option<usize>,
        theme: &ThemeConfig,
        is_dark: bool,
    ) -> Vec<(usize, Rect)> {
        let pad = 6.0;
        let row_h = 32.0;
        let menu_rad = theme
            .corner_radius_for(GlassSurfaceRole::ContextMenu)
            .min(r.w.min(r.h) * 0.5)
            .max(0.0);
        let accent = theme.accent_color();
        let txt_primary = theme.text_primary(is_dark);
        let mut out = Vec::with_capacity(overflow_indices.len());
        for (pos, &orig_idx) in overflow_indices.iter().enumerate() {
            let it = items[orig_idx];
            let row = Rect::new(
                r.x + pad,
                r.y + pad + pos as f32 * row_h,
                r.w - pad * 2.0,
                row_h,
            );
            out.push((orig_idx, row));
            let hov = hovered_pos == Some(pos);
            if hov {
                let rad = concentric_radius(menu_rad, pad, row);
                raw_fill_rrect(dc, row, rad, accent.with_alpha(SELECTION_BLOCK_ALPHA));
            }
            let fg = if hov {
                ColorF::WHITE
            } else if it.active {
                accent
            } else {
                txt_primary
            };
            if let Some(b) = raw_brush(dc, fg) {
                draw_icon(
                    dc,
                    factory,
                    it.icon,
                    row.x + 15.0,
                    row.center_y(),
                    13.5,
                    1.7,
                    &b,
                );
            }
            raw_draw_text(
                dc,
                dwrite,
                it.label,
                Rect::new(row.x + 32.0, row.y, row.w - 40.0, row.h),
                11.5,
                if it.active {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_MEDIUM
                },
                fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            );
        }
        out
    }

    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        items: &[ResponsiveToolbarItem],
        overflow_indices: &[usize],
        hovered_pos: Option<usize>,
        anim_progress: f32,
    ) -> (Rect, Vec<(usize, Rect)>) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 || overflow_indices.is_empty() {
            return (Rect::default(), Vec::new());
        }
        let ctx = &ctx.overlay(engine, GlassSurfaceRole::ContextMenu);
        let (w, h, _) = Self::measure(overflow_indices.len());
        let base = Rect::new(
            (anchor.right() - w).max(8.0),
            anchor.bottom() + 6.0 + (1.0 - p) * -4.0,
            w,
            h,
        );
        let r = scale_about_center(base, 0.96 + 0.04 * p);
        let menu_glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::ContextMenu, ctx.is_dark, ctx.reduce_transparency);
        let menu_rad = ctx.corner_radius(GlassSurfaceRole::ContextMenu, r);

        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            r,
            menu_rad,
            &menu_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        let out = Self::draw_items_raw(
            &engine.d2d_dc,
            &engine.d2d_factory,
            &engine.dwrite,
            r,
            items,
            overflow_indices,
            hovered_pos,
            ctx.theme,
            ctx.is_dark,
        );
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        (base, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolbar_slots_cover_the_bar_without_gaps_or_overlaps() {
        let bar = Rect::new(100.0, 9.0, 114.0, 34.0);
        let slots = GlassToolbar::measure_items(bar, 3);
        assert_eq!(slots.len(), 3);
        assert_eq!(slots[0], Rect::new(100.0, 9.0, 38.0, 34.0));
        assert_eq!(slots[1], Rect::new(138.0, 9.0, 38.0, 34.0));
        assert_eq!(slots[2], Rect::new(176.0, 9.0, 38.0, 34.0));
        assert_eq!(slots[0].x, bar.x);
        assert_eq!(slots[2].right(), bar.right());
        for pair in slots.windows(2) {
            assert_eq!(pair[0].right(), pair[1].x);
        }
        assert!(GlassToolbar::measure_items(bar, 0).is_empty());

        // A frame with no items is still well-formed and reports the caller's bar.
        let frame = ToolbarFrame {
            bar,
            items: Vec::new(),
        };
        assert_eq!(frame.bar, bar);
        assert!(frame.items.is_empty());
    }
}
