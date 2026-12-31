//! Authentic macOS overlay scrollbar (`NSScroller.Style.overlay`).
//!
//! Replicates AppKit/SwiftUI metrics & interaction behavior:
//! - Right-edge overlay hit lane: `15 dp` wide, pinned flush to the viewport trailing edge
//! - Idle/scrolling knob width: `6 dp` pill (`radius = 3 dp`), `3 dp` from right edge
//! - Hover/drag expanded knob width: smoothly expands to `10 dp` pill inside a soft `14 dp` slot
//! - Minimum knob length: `28 dp` (matching AppKit ~25–30 pt minimum grab target)
//! - Auto-fade delay: fades in immediately on scroll/hover/drag, waits `1.5 s` after last input,
//!   then smoothly fades out
//! - Supports both direct thumb dragging and empty-track page jump (`±85%` viewport)
//! - Content scrollbars inset strictly beneath the `52 dp` top ScrollEdge blur bar!

use glass_core::{ColorF, Rect, SpringParams, SpringValue};
use glass_win::GlassEngine;

use crate::primitives::{fill_rect, fill_rrect, GlassContext};

pub const TRACK_HIT_WIDTH_DP: f32 = 15.0;
pub const THUMB_IDLE_WIDTH_DP: f32 = 6.0;
pub const THUMB_EXPANDED_WIDTH_DP: f32 = 10.0;
pub const THUMB_MIN_HEIGHT_DP: f32 = 28.0;
pub const IDLE_FADE_DELAY_SEC: f32 = 1.5;

#[derive(Debug, Clone)]
pub struct ScrollbarState {
    /// Countdown timer (seconds) keeping the scrollbar visible after scroll stops.
    pub visible_timer: f32,
    pub opacity: SpringValue,
    pub expand: SpringValue,
    pub hovered: bool,
    pub dragging: bool,
    pub drag_offset_y: f32,
    pub last_track_rect: Rect,
    pub last_thumb_rect: Rect,
}

impl Default for ScrollbarState {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollbarState {
    pub fn new() -> Self {
        Self {
            visible_timer: 0.0,
            opacity: SpringValue::new(0.0),
            expand: SpringValue::new(0.0),
            hovered: false,
            dragging: false,
            drag_offset_y: 0.0,
            last_track_rect: Rect::default(),
            last_thumb_rect: Rect::default(),
        }
    }

    /// Triggers immediate fade-in (call whenever wheel scroll or scroll position changes).
    pub fn notify_scroll(&mut self) {
        self.visible_timer = IDLE_FADE_DELAY_SEC;
        self.opacity.target = 1.0;
    }

    /// Forces the scrollbar visible immediately (e.g. screenshot preview flags).
    pub fn snap_visible(&mut self, expanded: bool) {
        self.visible_timer = IDLE_FADE_DELAY_SEC;
        self.opacity.snap(1.0);
        self.expand.snap(if expanded { 1.0 } else { 0.0 });
    }

    pub fn step(&mut self, dt: f32) -> bool {
        if self.hovered || self.dragging {
            self.visible_timer = IDLE_FADE_DELAY_SEC;
        } else if self.visible_timer > 0.0 {
            self.visible_timer = (self.visible_timer - dt).max(0.0);
        }
        let want_vis = self.hovered || self.dragging || self.visible_timer > 0.0;
        self.opacity.target = if want_vis { 1.0 } else { 0.0 };
        self.expand.target = if self.hovered || self.dragging {
            1.0
        } else {
            0.0
        };

        let op_p = if want_vis {
            SpringParams::new(0.95, 0.14) // snappy fade in
        } else {
            SpringParams::new(1.0, 0.42) // calm macOS fade out
        };
        let exp_p = SpringParams::new(0.82, 0.18);
        let mut anim = false;
        anim |= self.opacity.step(dt, op_p);
        anim |= self.expand.step(dt, exp_p);
        anim
    }

    /// Computes `(track_hit_rect, thumb_rect)` inside `viewport` using authentic macOS proportions.
    pub fn compute_geometry(
        &mut self,
        viewport: Rect,
        scroll_y: f32,
        max_scroll: f32,
        content_height: f32,
    ) -> Option<(Rect, Rect)> {
        if max_scroll <= 1.0 || viewport.h <= 40.0 {
            self.last_track_rect = Rect::default();
            self.last_thumb_rect = Rect::default();
            return None;
        }
        let track_rect = Rect::new(
            viewport.right() - TRACK_HIT_WIDTH_DP,
            viewport.y,
            TRACK_HIT_WIDTH_DP,
            viewport.h,
        );
        let pad_v = 4.0_f32;
        let inner_h = (viewport.h - pad_v * 2.0).max(16.0);
        let ratio = (viewport.h / content_height.max(viewport.h + 1.0)).clamp(0.0, 1.0);
        let thumb_h = (inner_h * ratio).max(THUMB_MIN_HEIGHT_DP).min(inner_h);
        let frac = (scroll_y / max_scroll).clamp(0.0, 1.0);
        let thumb_y = viewport.y + pad_v + (inner_h - thumb_h) * frac;

        let e = self.expand.value.clamp(0.0, 1.0);
        let tw = THUMB_IDLE_WIDTH_DP + (THUMB_EXPANDED_WIDTH_DP - THUMB_IDLE_WIDTH_DP) * e;
        let right_inset = 3.0;
        let thumb_rect = Rect::new(viewport.right() - right_inset - tw, thumb_y, tw, thumb_h);

        self.last_track_rect = track_rect;
        self.last_thumb_rect = thumb_rect;
        Some((track_rect, thumb_rect))
    }

    /// Converts a drag pointer `py` into the corresponding `scroll_y` (`0..=max_scroll`).
    pub fn scroll_from_drag(&self, py: f32, max_scroll: f32) -> f32 {
        let pad_v = 4.0_f32;
        let inner_h = (self.last_track_rect.h - pad_v * 2.0 - self.last_thumb_rect.h).max(1.0);
        let top = self.last_track_rect.y + pad_v;
        let frac = ((py - self.drag_offset_y - top) / inner_h).clamp(0.0, 1.0);
        frac * max_scroll
    }
}

pub struct GlassScrollbar;

impl GlassScrollbar {
    /// Renders an authentic macOS overlay scrollbar inside `viewport`.
    /// Call **after** the scrollable content & top ScrollEdge blur bar so the scroller sits on top
    /// cleanly inset beneath the toolbar.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        state: &mut ScrollbarState,
        viewport: Rect,
        scroll_y: f32,
        max_scroll: f32,
        content_height: f32,
    ) {
        let Some((track, thumb)) =
            state.compute_geometry(viewport, scroll_y, max_scroll, content_height)
        else {
            return;
        };
        let op = state.opacity.value.clamp(0.0, 1.0);
        if op <= 0.01 {
            return;
        }
        let e = state.expand.value.clamp(0.0, 1.0);

        engine.begin_d2d(None, None);
        // Subtle expanded frosted track slot when hovered/dragging (exact macOS overlay behavior).
        if e > 0.02 {
            let slot_a = op * e;
            let slot_bg = if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.045 * slot_a)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.032 * slot_a)
            };
            let slot_line = if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.075 * slot_a)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.065 * slot_a)
            };
            let slot = Rect::new(track.x + 1.0, track.y, track.w - 1.0, track.h);
            fill_rect(engine, slot, slot_bg);
            fill_rect(engine, Rect::new(slot.x, slot.y, 1.0, slot.h), slot_line);
        }

        // Authentic NSScroller capsule knob with subtle high-contrast outline so it reads on any surface.
        let base_a = 0.36 + 0.16 * e;
        let thumb_col = if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, base_a * op)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, (base_a + 0.02) * op)
        };
        fill_rrect(engine, thumb, thumb.w * 0.5, thumb_col);
        engine.end_d2d();
    }
}
