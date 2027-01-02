//! `Runtime` toast methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

impl Runtime {
    pub(super) fn spawn_toast(&mut self, payload: ToastPayload) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ToastState {
            id,
            text: payload.message,
            kind: payload.kind,
            age: 0.0,
            duration: payload.duration,
            action: payload.action,
        });
    }

    /// Moves queued toasts into visible slots up to `toast_max_visible`.
    pub(super) fn fill_toast_slots(&mut self) {
        while self.toasts.len() < self.toast_max_visible {
            let Some(payload) = self.toast_queue.pop_front() else {
                break;
            };
            self.spawn_toast(payload);
        }
    }

    pub(super) fn push_toast(&mut self, payload: ToastPayload) {
        // Non-modal, bounded: at most `toast_max_visible` (default 3) live toasts; further
        // toasts queue up FIFO and appear as visible ones expire.
        if self.toasts.len() < self.toast_max_visible {
            self.spawn_toast(payload);
        } else {
            self.toast_queue.push_back(payload);
        }
        self.sync_presentations();
        self.needs_redraw = true;
        (self.waker)();
    }

    /// Maximum number of simultaneously visible toasts (default [`TOAST_MAX_VISIBLE`] = 3).
    pub fn toast_max_visible(&self) -> usize {
        self.toast_max_visible
    }

    /// Sets the maximum number of simultaneously visible toasts (>= 1). Extra toasts wait in
    /// a FIFO queue; raising the limit fills free slots immediately.
    pub fn set_toast_max_visible(&mut self, max: usize) {
        self.toast_max_visible = max.max(1);
        self.fill_toast_slots();
        self.needs_redraw = true;
    }

    /// Number of toasts waiting for a visible slot.
    pub fn toast_queued_count(&self) -> usize {
        self.toast_queue.len()
    }

    /// Shows a runtime-timed toast (public; same as `Cx::toast`).
    pub fn toast(&mut self, message: impl Into<String>) {
        self.push_toast(ToastPayload::simple(message));
    }

    /// Shows a runtime-timed toast with options (public; same as `Cx::toast_with`).
    pub fn toast_with(&mut self, message: impl Into<String>, options: ToastOptions) {
        self.push_toast(ToastPayload::from_options(message, options));
    }

    /// Number of live runtime-timed toasts (see [`Cx::toast`] / [`Runtime::toast`]).
    pub fn toast_count(&self) -> usize {
        self.toasts.len()
    }

    /// Live toasts `(message, kind)` newest last — for tests / host inspection.
    pub fn toast_messages(&self) -> Vec<(String, ToastKind)> {
        self.toasts
            .iter()
            .map(|t| (t.text.clone(), t.kind))
            .collect()
    }

    /// Age in seconds of the toast at `index` (oldest first), if any.
    pub fn toast_age(&self, index: usize) -> Option<f32> {
        self.toasts.get(index).map(|t| t.age)
    }

    /// Clickable action-button rect (in dp, already expanded by the hit padding) of the
    /// newest toast that carries an action. `None` when no live toast has an action.
    pub fn toast_action_rect(&self) -> Option<Rect> {
        let idx = self.toasts.iter().rposition(|t| t.action.is_some())?;
        let viewport = self.viewport;
        let from_bottom = self.toasts.len() - 1 - idx;
        let t = &self.toasts[idx];
        let (text_w, action_w) = self.toast_metrics(t);
        let content_w = crate::render::toast_content_width(text_w, Some(action_w));
        let base = crate::render::toast_base_rect(viewport, from_bottom, content_w);
        Some(crate::render::toast_action_hit_rect(base, action_w))
    }

    /// Measured `(message width, action label width)` of a toast with the runtime's text
    /// measure (identical inputs to the renderer's DirectWrite measurements).
    pub(super) fn toast_metrics(&self, t: &ToastState) -> (f32, f32) {
        let tw = self
            .measure
            .measure(&TextRequest {
                text: &t.text,
                size: crate::render::toast_font_size(),
                weight: glass_ui::FontWeight::Medium,
                wrap: false,
                max_width: 1.0e6,
            })
            .width;
        let aw = match &t.action {
            Some((label, _)) => self
                .measure
                .measure(&TextRequest {
                    text: label,
                    size: crate::render::toast_action_font_size(),
                    weight: glass_ui::FontWeight::SemiBold,
                    wrap: false,
                    max_width: 1.0e6,
                })
                .width,
            None => 0.0,
        };
        (tw, aw)
    }

    /// Toast id whose action button contains `(x, y)` (topmost / newest first).
    pub(super) fn toast_action_at(&self, x: f32, y: f32) -> Option<u64> {
        let viewport = self.viewport;
        for (from_bottom, t) in self.toasts.iter().rev().enumerate() {
            let (text_w, action_w) = self.toast_metrics(t);
            if t.action.is_some() {
                let content_w = crate::render::toast_content_width(text_w, Some(action_w));
                let base = crate::render::toast_base_rect(viewport, from_bottom, content_w);
                let hit = crate::render::toast_action_hit_rect(base, action_w);
                if rect_contains(hit, x, y) {
                    return Some(t.id);
                }
            }
        }
        None
    }

    pub(super) fn dismiss_toast(&mut self, id: u64) -> Option<ToastAction> {
        let idx = self.toasts.iter().position(|t| t.id == id)?;
        let t = self.toasts.remove(idx);
        self.needs_redraw = true;
        t.action
    }
}
