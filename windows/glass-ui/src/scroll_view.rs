//! ScrollView container state (clamping, wheel, drag, inertia) + clipped content host.
//!
//! `ScrollViewState` owns the viewport/content metrics and physics; `GlassScrollView::draw`
//! clips a caller closure to the viewport and paints the overlay `GlassScrollbar` with the same
//! state. The closure receives the full (scrolled) content rect inside a library-opened
//! **backbuffer** Direct2D session, so raw primitives (`fill_rect`, `draw_text`, `draw_icon`,
//! ...) are safe and clipped to the viewport.
//!
//! Glass components inside the closure follow the engine's render-phase rules:
//! - A normal glass control that opens its own backbuffer D2D session is **not** rejected by
//!   the guard (backbuffer sessions nest by reference count), but its D3D glass compositing
//!   can break the active Direct2D clip/layer — content may escape the viewport or corrupt
//!   later text. Do not drop component trees into the closure without layering them yourself.
//! - A control that switches to an offscreen target, or calls `GlassContext::overlay` /
//!   `blur_pass`, panics with a render-phase violation while this session is open.
//!
//! For retained/component-tree content, render it in your own layered pipeline using
//! `state.content_rect(viewport)` and call `GlassScrollbar::draw` yourself.

use glass_core::Rect;
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED;

use crate::primitives::{d2d_rect, GlassContext};
use crate::scrollbar::{GlassScrollbar, ScrollbarState};

/// Inertia deceleration constant (1/s) for fling scrolling.
pub const SCROLL_DECELERATION: f32 = 5.5;
/// Maximum fling speed in dp/s.
pub const SCROLL_MAX_VELOCITY: f32 = 6000.0;

#[derive(Debug, Clone)]
pub struct ScrollViewState {
    content_height: f32,
    viewport_height: f32,
    offset: f32,
    velocity: f32,
    dragging: bool,
    drag_start_pointer: f32,
    drag_start_offset: f32,
    last_pointer_y: f32,
    /// Viewport captured by [`ScrollViewState::begin_scrollbar_drag`] so `drag_scrollbar(py)`
    /// can refresh the scrollbar geometry without asking the caller for it again.
    scrollbar_viewport: Rect,
    pub scrollbar: ScrollbarState,
}

impl Default for ScrollViewState {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollViewState {
    pub fn new() -> Self {
        Self {
            content_height: 0.0,
            viewport_height: 0.0,
            offset: 0.0,
            velocity: 0.0,
            dragging: false,
            drag_start_pointer: 0.0,
            drag_start_offset: 0.0,
            last_pointer_y: 0.0,
            scrollbar_viewport: Rect::default(),
            scrollbar: ScrollbarState::new(),
        }
    }

    pub fn set_content_height(&mut self, content_height: f32) {
        self.content_height = content_height.max(0.0);
        self.offset = self.offset.clamp(0.0, self.max_scroll());
        if self.max_scroll() <= 0.0 {
            self.velocity = 0.0;
        }
    }

    pub fn set_viewport_height(&mut self, viewport_height: f32) {
        self.viewport_height = viewport_height.max(0.0);
        self.offset = self.offset.clamp(0.0, self.max_scroll());
        if self.max_scroll() <= 0.0 {
            self.velocity = 0.0;
        }
    }

    /// Updates both viewport and content metrics without cancelling inertia unless the content
    /// no longer scrolls (`max_scroll() <= 0`). Safe to call every frame during layout; use
    /// [`Self::reset_metrics`] when you explicitly want to drop momentum.
    pub fn set_metrics(&mut self, viewport_height: f32, content_height: f32) {
        self.viewport_height = viewport_height.max(0.0);
        self.content_height = content_height.max(0.0);
        self.offset = self.offset.clamp(0.0, self.max_scroll());
        if self.max_scroll() <= 0.0 {
            self.velocity = 0.0;
        }
    }

    /// Updates both viewport and content metrics like [`Self::set_metrics`], and additionally
    /// clears any in-flight inertia velocity. Use this for an explicit layout reset (switching
    /// pages or replacing the data source) rather than a per-frame metrics refresh, which must
    /// preserve an active fling.
    pub fn reset_metrics(&mut self, viewport_height: f32, content_height: f32) {
        self.set_metrics(viewport_height, content_height);
        self.velocity = 0.0;
    }

    #[inline]
    pub fn content_height(&self) -> f32 {
        self.content_height
    }

    #[inline]
    pub fn viewport_height(&self) -> f32 {
        self.viewport_height
    }

    #[inline]
    pub fn offset(&self) -> f32 {
        self.offset
    }

    #[inline]
    pub fn velocity(&self) -> f32 {
        self.velocity
    }

    #[inline]
    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    #[inline]
    pub fn max_scroll(&self) -> f32 {
        (self.content_height - self.viewport_height).max(0.0)
    }

    /// Scrolls to an absolute offset (clamped), stopping any inertia.
    pub fn scroll_to(&mut self, offset: f32) {
        let next = offset.clamp(0.0, self.max_scroll());
        if (next - self.offset).abs() > f32::EPSILON {
            self.offset = next;
            self.scrollbar.notify_scroll();
        }
        self.velocity = 0.0;
    }

    /// Moves by `delta` dp; positive values reveal content further down.
    pub fn scroll_by(&mut self, delta_dp: f32) {
        self.velocity = 0.0;
        self.scroll_to(self.offset + delta_dp);
    }

    /// Maps a wheel notch (positive = scroll down) to dp using `step_dp`.
    pub fn handle_wheel(&mut self, wheel_delta: f32, step_dp: f32) {
        self.scroll_by(wheel_delta * step_dp);
    }

    /// Begins a direct-manipulation drag on the content area (not the scrollbar thumb).
    pub fn begin_drag(&mut self, pointer_y: f32) {
        // A new content drag takes pointer ownership: cancel any scrollbar drag in flight.
        self.end_scrollbar_drag();
        self.dragging = true;
        self.velocity = 0.0;
        self.drag_start_pointer = pointer_y;
        self.last_pointer_y = pointer_y;
        self.drag_start_offset = self.offset;
    }

    /// Updates a content drag; `dt` is the time since the previous pointer event.
    /// Tracks the pointer 1:1 and estimates fling velocity for `end_drag`.
    pub fn drag_to(&mut self, pointer_y: f32, dt: f32) {
        if !self.dragging {
            return;
        }
        let delta = pointer_y - self.last_pointer_y;
        if dt > 1.0e-4 {
            self.velocity = (-delta / dt).clamp(-SCROLL_MAX_VELOCITY, SCROLL_MAX_VELOCITY);
        }
        self.last_pointer_y = pointer_y;
        let next = (self.drag_start_offset - (pointer_y - self.drag_start_pointer))
            .clamp(0.0, self.max_scroll());
        if (next - self.offset).abs() > f32::EPSILON {
            self.offset = next;
            self.scrollbar.notify_scroll();
        }
    }

    /// Ends a content drag; releases a fling if velocity is non-zero and not at a boundary.
    pub fn end_drag(&mut self) {
        self.dragging = false;
        if self.offset <= 0.0 || self.offset >= self.max_scroll() {
            self.velocity = 0.0;
        }
    }

    /// Recomputes the overlay scrollbar `(track, thumb)` geometry for the current metrics and
    /// `viewport` without requiring a draw pass first.
    fn scrollbar_geometry_for(&mut self, viewport: Rect) -> Option<(Rect, Rect)> {
        let content_h = self.content_height.max(viewport.h);
        self.scrollbar
            .compute_geometry(viewport, self.offset, self.max_scroll(), content_h)
    }

    /// Returns `true` when `(px, py)` is on the overlay scrollbar's right-edge hit lane for
    /// `viewport`.
    ///
    /// The geometry is recomputed from the current offset/content/viewport metrics and cached
    /// in [`Self::scrollbar`], so this also works for pointer routing before the first frame.
    /// Returns `false` when the content fits (nothing to scroll), the viewport is too short
    /// for a scrollbar, or the point is outside the trailing `15 dp` lane.
    pub fn scrollbar_hit(&mut self, viewport: Rect, px: f32, py: f32) -> bool {
        match self.scrollbar_geometry_for(viewport) {
            Some((track, _thumb)) => track.contains(px, py),
            None => false,
        }
    }

    /// Begins an overlay scrollbar interaction at pointer `py` inside `viewport`.
    ///
    /// Call this after [`Self::scrollbar_hit`] accepted the pointer's `(px, py)`. The current
    /// geometry is recomputed from live metrics; returns `false` when there is no scrollable
    /// scrollbar or `py` is outside the track. On success:
    /// - pressing the **thumb** starts a 1:1 thumb drag (`drag_offset_y = py - thumb.y`);
    /// - pressing the **empty track** first pages by 85% of the viewport height (at least
    ///   120 dp, clamped to `0..=max_scroll`) in the direction of the click, then arms a thumb
    ///   drag anchored at the new position so continued pointer movement scrubs smoothly.
    ///
    /// Existing inertia is cancelled, any content drag is cleared, and `notify_scroll()` makes
    /// the scrollbar visible. Returns `true` when scrollbar dragging is active. Pair with
    /// [`Self::drag_scrollbar`] on pointer moves and [`Self::end_scrollbar_drag`] on release.
    pub fn begin_scrollbar_drag(&mut self, viewport: Rect, py: f32) -> bool {
        let Some((track, thumb)) = self.scrollbar_geometry_for(viewport) else {
            return false;
        };
        if py < track.y || py > track.bottom() {
            return false;
        }
        self.scrollbar_viewport = viewport;
        self.velocity = 0.0;
        self.dragging = false;

        if py < thumb.y || py > thumb.bottom() {
            // Empty-track click: page toward the click direction, then re-anchor the drag to
            // the paged thumb so small subsequent movements map 1:1 from the new offset.
            let dir = if py < thumb.y { -1.0 } else { 1.0 };
            let page = (viewport.h * 0.85).max(120.0);
            let target = (self.offset + dir * page).clamp(0.0, self.max_scroll());
            if (target - self.offset).abs() > f32::EPSILON {
                self.offset = target;
                self.scrollbar.notify_scroll();
            }
            let Some((_, paged_thumb)) = self.scrollbar_geometry_for(viewport) else {
                return false;
            };
            self.scrollbar.drag_offset_y = py - paged_thumb.y;
        } else {
            self.scrollbar.drag_offset_y = py - thumb.y;
        }
        self.scrollbar.dragging = true;
        self.scrollbar.notify_scroll();
        true
    }

    /// Updates an active scrollbar thumb drag to pointer `py` and scrolls accordingly.
    ///
    /// Uses the geometry from [`Self::begin_scrollbar_drag`] (refreshed for the captured
    /// viewport so resize/content changes during the drag stay consistent) together with
    /// [`ScrollbarState::scroll_from_drag`]. The new offset is clamped to `0..=max_scroll`,
    /// `notify_scroll()` keeps the bar visible, and no fling velocity is accumulated. Does
    /// nothing unless a scrollbar drag is active (`scrollbar.dragging`).
    pub fn drag_scrollbar(&mut self, py: f32) {
        if !self.scrollbar.dragging {
            return;
        }
        let viewport = self.scrollbar_viewport;
        if self.scrollbar_geometry_for(viewport).is_none() {
            return;
        }
        let next = self.scrollbar.scroll_from_drag(py, self.max_scroll());
        if (next - self.offset).abs() > f32::EPSILON {
            self.offset = next;
            self.velocity = 0.0;
            self.scrollbar.notify_scroll();
        }
    }

    /// Ends a scrollbar thumb drag started by [`Self::begin_scrollbar_drag`].
    ///
    /// Clears `scrollbar.dragging` / `drag_offset_y` and leaves the offset where it is. No
    /// inertia is started (scrollbar drags do not fling); subsequent calls to
    /// [`Self::drag_scrollbar`] are no-ops until a new drag begins. Safe to call when no drag is
    /// active.
    pub fn end_scrollbar_drag(&mut self) {
        self.scrollbar.dragging = false;
        self.scrollbar.drag_offset_y = 0.0;
    }

    /// Advances inertia and scrollbar fades. Returns true while another frame is needed.
    pub fn step(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.0, 0.05);
        let mut animating = false;
        if !self.dragging && self.velocity.abs() > 1.0 && dt > 0.0 {
            let max = self.max_scroll();
            let prev = self.offset;
            self.offset = (self.offset + self.velocity * dt).clamp(0.0, max);
            if (self.offset - prev).abs() > f32::EPSILON {
                self.scrollbar.notify_scroll();
                animating = true;
            }
            if self.offset <= 0.0 || self.offset >= max {
                self.velocity = 0.0;
            } else {
                self.velocity *= (-SCROLL_DECELERATION * dt).exp();
                if self.velocity.abs() <= 1.0 {
                    self.velocity = 0.0;
                }
            }
        }
        animating |= self.scrollbar.step(dt);
        animating
    }

    /// Full content rect shifted by the current scroll offset (origin y = viewport.y - offset).
    pub fn content_rect(&self, viewport: Rect) -> Rect {
        Rect::new(
            viewport.x,
            viewport.y - self.offset,
            viewport.w,
            self.content_height.max(viewport.h),
        )
    }

    /// First and exclusive-last visible row indices for uniform rows (`row_h`, `gap_y`).
    pub fn visible_rows(
        &self,
        viewport_y: f32,
        row_h: f32,
        gap_y: f32,
        row_count: usize,
    ) -> std::ops::Range<usize> {
        if row_count == 0 || row_h <= 0.0 {
            return 0..0;
        }
        let pitch = row_h + gap_y.max(0.0);
        let top = (self.offset - viewport_y).max(0.0);
        let bottom = self.offset + self.viewport_height.max(0.0);
        let first = ((top / pitch).floor() as usize).min(row_count);
        let last = ((bottom / pitch).ceil() as usize + 1).min(row_count);
        first..last.max(first)
    }

    /// Convenience: `visible_range` over scrollable row indices (no viewport y offset).
    pub fn visible_range(
        &self,
        row_h: f32,
        gap_y: f32,
        row_count: usize,
    ) -> std::ops::Range<usize> {
        self.visible_rows(0.0, row_h, gap_y, row_count)
    }
}

pub struct GlassScrollView;

impl GlassScrollView {
    /// Draws scrollable content clipped to `viewport`, followed by its overlay scrollbar.
    ///
    /// `content` receives the full content rect (already translated by `state.offset`) while a
    /// library-opened **backbuffer** Direct2D session and an axis-aligned clip are active, so
    /// raw primitives (`fill_rect`, `draw_text`, `draw_icon`, ...) are safe and clipped.
    ///
    /// The engine's render-phase guard allows nested backbuffer sessions, so ordinary glass
    /// controls that open their own backbuffer D2D session are **not** rejected here. Their GPU
    /// glass compositing can nevertheless break the active Direct2D clip/layer: content may
    /// escape the viewport and text drawn afterwards may be corrupted. Controls that switch to
    /// an offscreen target (including `GlassContext::overlay` / `blur_pass`) panic while this
    /// session is open. For retained/component-tree content, layer the rows yourself using
    /// `state.content_rect(viewport)` and call `GlassScrollbar::draw` separately.
    pub fn draw<F>(
        &mut self,
        engine: &GlassEngine,
        ctx: &GlassContext,
        viewport: Rect,
        state: &mut ScrollViewState,
        content: F,
    ) where
        F: FnOnce(&GlassEngine, Rect),
    {
        state.set_viewport_height(viewport.h);
        let full = state.content_rect(viewport);
        engine.begin_d2d(None, None);
        let clip = d2d_rect(viewport);
        unsafe {
            engine
                .d2d_dc
                .PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_ALIASED);
        }
        content(engine, full);
        unsafe {
            engine.d2d_dc.PopAxisAlignedClip();
        }
        engine.end_d2d();
        let offset = state.offset;
        let max_scroll = state.max_scroll();
        let content_height = state.content_height.max(viewport.h);
        GlassScrollbar::draw(
            engine,
            ctx,
            &mut state.scrollbar,
            viewport,
            offset,
            max_scroll,
            content_height,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_clamp_offset_and_scroll_by_respects_bounds() {
        let mut s = ScrollViewState::new();
        s.set_metrics(200.0, 600.0);
        assert_eq!(s.max_scroll(), 400.0);
        s.scroll_by(150.0);
        assert_eq!(s.offset(), 150.0);
        s.scroll_by(900.0);
        assert_eq!(s.offset(), 400.0);
        s.scroll_by(-1000.0);
        assert_eq!(s.offset(), 0.0);
        s.set_content_height(100.0);
        assert_eq!(s.max_scroll(), 0.0);
    }

    #[test]
    fn wheel_drag_and_fling_own_their_physics() {
        let mut s = ScrollViewState::new();
        s.set_metrics(200.0, 1000.0);
        s.handle_wheel(2.0, 40.0);
        assert_eq!(s.offset(), 80.0);

        s.begin_drag(300.0);
        assert!(s.is_dragging());
        s.drag_to(280.0, 1.0 / 120.0);
        assert_eq!(s.offset(), 100.0);
        s.drag_to(180.0, 1.0 / 120.0);
        assert_eq!(s.offset(), 200.0);
        s.end_drag();
        assert!(!s.is_dragging());
        assert!(s.velocity() > 1000.0);
        let before = s.offset();
        s.step(1.0 / 120.0);
        assert!(s.offset() > before);
        for _ in 0..600 {
            s.step(1.0 / 120.0);
        }
        assert!(s.velocity().abs() < 2.0);
        assert!(s.offset() <= s.max_scroll());
    }

    #[test]
    fn visible_rows_cover_viewport_with_overscan() {
        let mut s = ScrollViewState::new();
        s.set_metrics(100.0, 500.0);
        s.scroll_to(100.0);
        let range = s.visible_range(20.0, 0.0, 25);
        assert!(range.start <= 5);
        assert!(range.end >= 10);
        assert!(range.start > 0);
    }

    #[test]
    fn set_metrics_preserves_inertia_and_reset_metrics_clears_it() {
        let mut s = ScrollViewState::new();
        s.set_metrics(200.0, 1000.0);
        s.begin_drag(500.0);
        s.drag_to(450.0, 1.0 / 120.0);
        s.end_drag();
        let v = s.velocity();
        assert!(v > 100.0);

        // A per-frame metrics refresh must not cancel an in-flight fling.
        s.set_metrics(200.0, 1200.0);
        assert_eq!(s.velocity(), v);
        assert_eq!(s.max_scroll(), 1000.0);

        // The split setters keep their existing semantics.
        s.set_viewport_height(300.0);
        assert_eq!(s.velocity(), v);
        s.set_content_height(1000.0);
        assert_eq!(s.velocity(), v);
        assert_eq!(s.max_scroll(), 700.0);

        // Explicit layout reset is the path that clears velocity.
        s.reset_metrics(200.0, 1000.0);
        assert_eq!(s.velocity(), 0.0);
        assert_eq!(s.max_scroll(), 800.0);
    }

    #[test]
    fn metrics_that_remove_all_scroll_range_still_clear_velocity() {
        let mut s = ScrollViewState::new();
        s.set_metrics(200.0, 1000.0);
        s.scroll_to(300.0);
        s.begin_drag(500.0);
        s.drag_to(400.0, 1.0 / 120.0);
        s.end_drag();
        assert!(s.velocity() > 0.0);

        s.set_metrics(200.0, 100.0);
        assert_eq!(s.velocity(), 0.0);
        assert_eq!(s.offset(), 0.0);
        assert_eq!(s.max_scroll(), 0.0);
    }

    fn scrollbar_test_state() -> (ScrollViewState, Rect) {
        let mut s = ScrollViewState::new();
        s.set_metrics(200.0, 600.0);
        // max_scroll = 400, thumb = y 24..88 at offset 0, drag track inner height = 128.
        (s, Rect::new(0.0, 20.0, 200.0, 200.0))
    }

    #[test]
    fn scrollbar_hit_only_accepts_the_trailing_lane_when_scrollable() {
        let (mut s, viewport) = scrollbar_test_state();
        // Right-edge 15 dp lane: x in [185, 200], y in [20, 220].
        assert!(s.scrollbar_hit(viewport, 185.0, 100.0));
        assert!(s.scrollbar_hit(viewport, 190.0, 20.0));
        assert!(s.scrollbar_hit(viewport, 200.0, 220.0));
        assert!(!s.scrollbar_hit(viewport, 184.9, 100.0));
        assert!(!s.scrollbar_hit(viewport, 100.0, 100.0));
        assert!(!s.scrollbar_hit(viewport, 190.0, 19.9));
        assert!(!s.scrollbar_hit(viewport, 190.0, 220.1));

        // Nothing to scroll -> no hit lane even at the right edge.
        s.set_metrics(200.0, 150.0);
        assert!(!s.scrollbar_hit(viewport, 190.0, 100.0));

        // A viewport of 40 dp or less never shows an overlay scrollbar.
        s.set_metrics(200.0, 600.0);
        assert!(!s.scrollbar_hit(Rect::new(0.0, 0.0, 200.0, 40.0), 190.0, 20.0));
    }

    #[test]
    fn scrollbar_thumb_drag_maps_pointer_to_offset_without_inertia() {
        let (mut s, viewport) = scrollbar_test_state();
        // Thumb spans y 24..88; press at y=40 and drag down by 64 dp (= half the 128 dp travel).
        assert!(s.begin_scrollbar_drag(viewport, 40.0));
        assert!(s.scrollbar.dragging);
        assert!(!s.is_dragging());
        assert_eq!(s.scrollbar.drag_offset_y, 16.0);
        assert_eq!(s.offset(), 0.0);
        assert!((s.scrollbar.visible_timer - 1.5).abs() < 1.0e-6);
        assert_eq!(s.scrollbar.opacity.target, 1.0);

        s.drag_scrollbar(104.0);
        assert!((s.offset() - 200.0).abs() < 1.0e-3);
        assert_eq!(s.velocity(), 0.0);
        assert!((s.scrollbar.visible_timer - 1.5).abs() < 1.0e-6);

        // Pointer travel beyond the track clamps to the scroll range.
        s.drag_scrollbar(1000.0);
        assert_eq!(s.offset(), 400.0);
        s.drag_scrollbar(-1000.0);
        assert_eq!(s.offset(), 0.0);

        // Ending the drag leaves the offset in place; no fling is started.
        s.drag_scrollbar(104.0);
        let settled = s.offset();
        s.end_scrollbar_drag();
        assert!(!s.scrollbar.dragging);
        assert_eq!(s.scrollbar.drag_offset_y, 0.0);
        s.step(1.0 / 60.0);
        assert_eq!(s.offset(), settled);
        // A move after release is a no-op.
        s.drag_scrollbar(180.0);
        assert_eq!(s.offset(), settled);
    }

    #[test]
    fn scrollbar_track_click_pages_then_continues_as_a_drag() {
        let (mut s, viewport) = scrollbar_test_state();
        // Click well below the thumb (y 24..88) inside the track (y 20..220): page down by
        // max(200 * 0.85, 120) = 170 dp, then keep dragging from that new position.
        assert!(s.begin_scrollbar_drag(viewport, 200.0));
        assert!((s.offset() - 170.0).abs() < 1.0e-3);
        assert!(s.scrollbar.dragging);
        assert_eq!(s.velocity(), 0.0);

        // The drag is anchored to the paged thumb (new thumb y = 78.4, offset_y = 121.6), so a
        // stationary pointer keeps 170 and moving up 25.6 dp subtracts 80 dp of scroll.
        s.drag_scrollbar(200.0);
        assert!((s.offset() - 170.0).abs() < 1.0e-3);
        s.drag_scrollbar(174.4);
        assert!((s.offset() - 90.0).abs() < 1.0e-3);

        // Clicking above the thumb pages back up and clamps at the top.
        let thumb_y_above = s.scrollbar.last_thumb_rect.y;
        assert!(thumb_y_above > 30.0);
        assert!(s.begin_scrollbar_drag(viewport, 30.0));
        assert_eq!(s.offset(), 0.0);
        assert!(s.scrollbar.dragging);

        // Once at the top, pressing the thumb again stays clamped and dragging still tracks.
        assert!(s.begin_scrollbar_drag(viewport, 30.0));
        assert_eq!(s.offset(), 0.0);
        s.drag_scrollbar(30.0);
        assert_eq!(s.offset(), 0.0);
        s.end_scrollbar_drag();
    }

    #[test]
    fn scrollbar_drag_rejects_off_track_points_and_unscrollable_content() {
        let (mut s, viewport) = scrollbar_test_state();
        assert!(!s.begin_scrollbar_drag(viewport, 19.0));
        assert!(!s.begin_scrollbar_drag(viewport, 221.0));
        assert!(!s.scrollbar.dragging);
        assert_eq!(s.offset(), 0.0);

        s.set_metrics(200.0, 150.0);
        assert!(!s.begin_scrollbar_drag(viewport, 40.0));
        assert!(!s.scrollbar.dragging);
        // Dragging without an active scrollbar drag is inert.
        s.drag_scrollbar(150.0);
        assert_eq!(s.offset(), 0.0);
    }

    #[test]
    fn content_and_scrollbar_drags_take_pointer_ownership_from_each_other() {
        let (mut s, viewport) = scrollbar_test_state();
        s.begin_drag(100.0);
        s.drag_to(90.0, 1.0 / 120.0);
        assert!(s.is_dragging());
        assert!((s.offset() - 10.0).abs() < 1.0e-3);

        // Starting a scrollbar drag clears the content drag (thumb now spans y 27.2..91.2).
        assert!(s.begin_scrollbar_drag(viewport, 40.0));
        assert!(!s.is_dragging());
        assert!(s.scrollbar.dragging);
        s.end_scrollbar_drag();

        // Starting a content drag clears any scrollbar drag state.
        assert!(s.begin_scrollbar_drag(viewport, 40.0));
        s.begin_drag(100.0);
        assert!(s.is_dragging());
        assert!(!s.scrollbar.dragging);
        assert_eq!(s.scrollbar.drag_offset_y, 0.0);
    }
}
