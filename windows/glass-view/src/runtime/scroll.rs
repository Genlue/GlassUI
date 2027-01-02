//! `Runtime` scroll methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

impl Runtime {
    /// Scroll state `(offset, max)` of the first node carrying `key` when it is a `scroll_view`.
    pub fn scroll_offset_of_key(&self, key: &str) -> Option<(f32, f32)> {
        let id = *self.keys.get(key)?.first()?;
        if !matches!(self.node_by_id(id)?.el.kind, ElementKind::Scroll) {
            return None;
        }
        self.states.get(&id).map(|s| (s.scroll.value, s.scroll_max))
    }

    /// Horizontal scroll state `(offset, max)` of the first node carrying `key` when it is a
    /// horizontal `scroll_view`.
    pub fn scroll_x_offset_of_key(&self, key: &str) -> Option<(f32, f32)> {
        let id = *self.keys.get(key)?.first()?;
        if !matches!(self.node_by_id(id)?.el.kind, ElementKind::Scroll) {
            return None;
        }
        self.states.get(&id).map(|s| (s.scroll_x.value, s.scroll_x_max))
    }

    /// Finds the topmost `Scroll` node inside a specific subtree `(lo..hi)` under `(x, y)`.
    fn scroll_in_range(&self, lo: usize, hi: usize, x: f32, y: f32) -> Option<u32> {
        let all = self.nodes.len();
        for i in (lo..hi.min(all)).rev() {
            let node = &self.nodes[i];
            if !matches!(node.el.kind, ElementKind::Scroll) {
                continue;
            }
            let Some(st) = self.states.get(&node.id) else {
                continue;
            };
            if !st.eff_enabled || st.eff_target_opacity < 0.02 {
                continue;
            }
            if let Some(clip) = st.vclip {
                if !rect_contains(clip, x, y) {
                    continue;
                }
            }
            if rect_contains(st.visual, x, y) {
                return Some(node.id);
            }
        }
        None
    }

    /// Finds the topmost draggable scrollbar thumb inside a specific subtree `(lo..hi)`.
    fn scrollbar_in_range(&self, lo: usize, hi: usize, x: f32, y: f32) -> Option<ScrollDrag> {
        let all = self.nodes.len();
        for i in (lo..hi.min(all)).rev() {
            let node = &self.nodes[i];
            if !matches!(node.el.kind, ElementKind::Scroll) {
                continue;
            }
            let Some(st) = self.states.get(&node.id) else {
                continue;
            };
            if !st.eff_enabled || st.eff_target_opacity < 0.02 {
                continue;
            }
            let v = st.visual;
            if !rect_contains(v, x, y) {
                continue;
            }
            if let Some(clip) = st.vclip {
                if !rect_contains(clip, x, y) {
                    continue;
                }
            }
            if st.scroll_max > 0.01 {
                if let Some(th) = crate::render::scrollbar_thumb(
                    v,
                    v.h + st.scroll_max,
                    st.scroll.value,
                    st.scroll_max,
                ) {
                    if rect_contains(crate::render::scrollbar_thumb_hit(th), x, y) {
                        return Some(ScrollDrag {
                            id: node.id,
                            axis: DragAxis::Vertical,
                            grab: y - th.y,
                        });
                    }
                }
            }
            if node.el.props.horizontal && st.scroll_x_max > 0.01 {
                if let Some(th) = crate::render::h_scrollbar_thumb(
                    v,
                    v.w + st.scroll_x_max,
                    st.scroll_x.value,
                    st.scroll_x_max,
                ) {
                    if rect_contains(crate::render::h_scrollbar_thumb_hit(th), x, y) {
                        return Some(ScrollDrag {
                            id: node.id,
                            axis: DragAxis::Horizontal,
                            grab: x - th.x,
                        });
                    }
                }
            }
        }
        None
    }

    /// True when any modal overlay (`Sheet`, `FullScreenCover`, `Alert`, `ActionSheet`, `Popover`,
    /// `Menu`) or an open `Picker` blocks wheel input from reaching the main tree / shell sidebar.
    pub(super) fn has_blocking_overlay(&self) -> bool {
        if self.open_picker_id().is_some() {
            return true;
        }
        self.overlays.iter().any(|ov| {
            !matches!(ov.kind, OverlayKind::Overlay { .. })
        })
    }

    /// Topmost scroll container under `(x, y)`, searching active overlays topmost → bottom before
    /// falling back to the main tree (blocking overlays swallow wheels meant for content behind them).
    pub(super) fn scroll_at(&self, x: f32, y: f32) -> Option<u32> {
        if self.open_picker_id().is_some() {
            return None;
        }
        for oi in (0..self.overlays.len()).rev() {
            let ov = &self.overlays[oi];
            let rect = self.overlay_rects.get(oi).copied().unwrap_or_default();
            match &ov.kind {
                OverlayKind::Menu { .. }
                | OverlayKind::Alert { .. }
                | OverlayKind::ActionSheet { .. } => return None,
                OverlayKind::Popover { .. }
                | OverlayKind::Sheet { .. }
                | OverlayKind::FullScreenCover { .. } => {
                    if rect_contains(rect, x, y) {
                        if let Some(root) = ov.root {
                            let (lo, hi) = self.subtree_range(root);
                            return self.scroll_in_range(lo, hi, x, y);
                        }
                    }
                    return None;
                }
                OverlayKind::Overlay { .. } => {
                    if let Some(root) = ov.root {
                        let (lo, hi) = self.subtree_range(root);
                        if let Some(id) = self.scroll_in_range(lo, hi, x, y) {
                            return Some(id);
                        }
                    }
                }
            }
        }
        self.scroll_in_range(0, self.main_len, x, y)
    }

    /// Scrollbar thumb under `(x, y)` (topmost overlay first, then main tree), as a drag to start.
    pub(super) fn scrollbar_at(&self, x: f32, y: f32) -> Option<ScrollDrag> {
        if self.open_picker_id().is_some() {
            return None;
        }
        for oi in (0..self.overlays.len()).rev() {
            let ov = &self.overlays[oi];
            let rect = self.overlay_rects.get(oi).copied().unwrap_or_default();
            match &ov.kind {
                OverlayKind::Menu { .. }
                | OverlayKind::Alert { .. }
                | OverlayKind::ActionSheet { .. } => return None,
                OverlayKind::Popover { .. }
                | OverlayKind::Sheet { .. }
                | OverlayKind::FullScreenCover { .. } => {
                    if rect_contains(rect, x, y) {
                        if let Some(root) = ov.root {
                            let (lo, hi) = self.subtree_range(root);
                            return self.scrollbar_in_range(lo, hi, x, y);
                        }
                    }
                    return None;
                }
                OverlayKind::Overlay { .. } => {
                    if let Some(root) = ov.root {
                        let (lo, hi) = self.subtree_range(root);
                        if let Some(drag) = self.scrollbar_in_range(lo, hi, x, y) {
                            return Some(drag);
                        }
                    }
                }
            }
        }
        self.scrollbar_in_range(0, self.main_len, x, y)
    }

    /// Updates the dragged scroll node's offset from the pointer position (thumb follows the
    /// pointer proportionally; content offset is set directly, no spring lag).
    pub(super) fn apply_scroll_drag(&mut self, drag: ScrollDrag, x: f32, y: f32) {
        let Some(st) = self.states.get(&drag.id) else {
            self.scroll_drag = None;
            return;
        };
        let v = st.visual;
        let (max_v, max_h, sv, sh) = (
            st.scroll_max,
            st.scroll_x_max,
            st.scroll.value,
            st.scroll_x.value,
        );
        match drag.axis {
            DragAxis::Vertical => {
                let Some(th) = crate::render::scrollbar_thumb(v, v.h + max_v, sv, max_v) else {
                    return;
                };
                let off = crate::render::scrollbar_drag_vertical(v, th.h, drag.grab, y, max_v);
                if let Some(st) = self.states.get_mut(&drag.id) {
                    st.scroll.value = off;
                    st.scroll.target = off;
                    st.scroll.velocity = 0.0;
                }
            }
            DragAxis::Horizontal => {
                let Some(th) = crate::render::h_scrollbar_thumb(v, v.w + max_h, sh, max_h) else {
                    return;
                };
                let off = crate::render::scrollbar_drag_horizontal(v, th.w, drag.grab, x, max_h);
                if let Some(st) = self.states.get_mut(&drag.id) {
                    st.scroll_x.value = off;
                    st.scroll_x.target = off;
                    st.scroll_x.velocity = 0.0;
                }
            }
        }
        self.layout_dirty = true;
        self.needs_redraw = true;
    }

    /// Mouse wheel at `(x, y)`: `delta` in wheel notches (positive = scroll up / left).
    /// Vertical scrolling of the topmost scroll container under the pointer; horizontal
    /// components need [`Runtime::wheel_xy`] (the host maps Shift+wheel to `dx`).
    pub fn wheel(&mut self, x: f32, y: f32, delta: f32) {
        self.wheel_xy(x, y, 0.0, delta);
    }

    /// Two-axis wheel / trackpad scroll at `(x, y)`: `dx` scrolls a
    /// `scroll_view(..).horizontal(true)` container horizontally, `dy` scrolls vertically
    /// (56dp per unit). Non-scrollable axes are ignored; content blocked by a modal overlay
    /// never scrolls.
    pub fn wheel_xy(&mut self, x: f32, y: f32, dx: f32, dy: f32) {
        self.sync_internal();
        // Docked shell sidebar: only scroll its navigation list when no blocking overlay sits on top.
        if !self.has_blocking_overlay() && self.shell_index().is_some() && self.shell_wheel(x, y, dy) {
            return;
        }
        let Some(id) = self.scroll_at(x, y) else {
            return;
        };
        let horiz = self
            .node_by_id(id)
            .map(|n| n.el.props.horizontal)
            .unwrap_or(false);
        let mut changed = false;
        if let Some(st) = self.states.get_mut(&id) {
            if dy.abs() > 0.0001 {
                let target = (st.scroll.target - dy * 56.0).clamp(0.0, st.scroll_max.max(0.0));
                if (target - st.scroll.target).abs() > 0.01 {
                    st.scroll.target = target;
                    changed = true;
                }
            }
            if horiz && dx.abs() > 0.0001 {
                let target =
                    (st.scroll_x.target - dx * 56.0).clamp(0.0, st.scroll_x_max.max(0.0));
                if (target - st.scroll_x.target).abs() > 0.01 {
                    st.scroll_x.target = target;
                    changed = true;
                }
            }
        }
        if changed {
            self.needs_redraw = true;
        }
    }
}
