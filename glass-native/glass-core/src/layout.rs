//! Minimal zero-dependency layout primitives for responsive SwiftUI 27-style frames.

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    #[inline]
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    #[inline]
    pub const fn right(self) -> f32 {
        self.x + self.w
    }

    #[inline]
    pub const fn bottom(self) -> f32 {
        self.y + self.h
    }

    #[inline]
    pub const fn center_x(self) -> f32 {
        self.x + self.w * 0.5
    }

    #[inline]
    pub const fn center_y(self) -> f32 {
        self.y + self.h * 0.5
    }

    #[inline]
    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }

    #[inline]
    pub const fn inset(self, pad: f32) -> Self {
        Self {
            x: self.x + pad,
            y: self.y + pad,
            w: if self.w > pad * 2.0 { self.w - pad * 2.0 } else { 0.0 },
            h: if self.h > pad * 2.0 { self.h - pad * 2.0 } else { 0.0 },
        }
    }

    #[inline]
    pub const fn scale(self, s: f32) -> Self {
        Self {
            x: self.x * s,
            y: self.y * s,
            w: self.w * s,
            h: self.h * s,
        }
    }

    #[inline]
    pub const fn to_array(self) -> [f32; 4] {
        [self.x, self.y, self.w, self.h]
    }
}

/// Adaptive 3-column layout matching SwiftUI 27 `NavigationSplitView` + `.inspector`.
#[derive(Debug, Clone, Copy)]
pub struct SplitViewLayout {
    pub sidebar: Rect,
    pub content: Rect,
    pub inspector: Rect,
    pub show_sidebar: bool,
    pub show_inspector: bool,
}

impl SplitViewLayout {
    /// Docked macOS 27 `NavigationSplitView` layout:
    /// - Left sidebar sits flush to top/left/bottom edges (behind-window Acrylic frosted glass).
    /// - Center content fills cleanly between sidebar and inspector (full-height scrollable).
    /// - Right inspector docks flush to top/right/bottom edges when open.
    pub fn compute(
        win_w: f32,
        win_h: f32,
        _margin: f32,
        _titlebar_h: f32,
        sidebar_frac: f32,
        inspector_frac: f32,
        sidebar_w: f32,
        inspector_w: f32,
    ) -> Self {
        let eff_sidebar_w = (sidebar_w * sidebar_frac).max(0.0);
        let eff_inspector_w = (inspector_w * inspector_frac).max(0.0);

        let sidebar = Rect::new(0.0, 0.0, eff_sidebar_w, win_h);
        let inspector = Rect::new(win_w - eff_inspector_w, 0.0, eff_inspector_w, win_h);
        let content_w = (win_w - eff_sidebar_w - eff_inspector_w).max(0.0);
        let content = Rect::new(eff_sidebar_w, 0.0, content_w, win_h);

        Self {
            sidebar,
            content,
            inspector,
            show_sidebar: sidebar_frac > 0.01,
            show_inspector: inspector_frac > 0.01,
        }
    }
}
