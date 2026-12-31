//! Uniform interaction result for builder/options APIs.

use glass_core::Rect;

/// Geometry + interaction flags returned by stateful/options draw calls.
/// `clicked` and `changed` are normally filled by the host's input handler (drawing is
/// stateless), while `hovered`/`pressed` mirror the supplied interaction state.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Response {
    /// Final laid-out bounds (useful for hit registers and animation anchors).
    pub rect: Rect,
    pub hovered: bool,
    pub pressed: bool,
    pub clicked: bool,
    pub changed: bool,
}

impl Response {
    pub const fn new(rect: Rect) -> Self {
        Self {
            rect,
            hovered: false,
            pressed: false,
            clicked: false,
            changed: false,
        }
    }

    pub const fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    pub const fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub const fn clicked(mut self, clicked: bool) -> Self {
        self.clicked = clicked;
        self
    }

    pub const fn changed(mut self, changed: bool) -> Self {
        self.changed = changed;
        self
    }

    #[inline]
    pub fn hit(&self, x: f32, y: f32) -> bool {
        self.rect.contains(x, y)
    }
}
