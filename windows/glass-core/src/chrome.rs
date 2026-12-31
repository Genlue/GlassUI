//! Shared window-chrome geometry tokens (macOS 27 measurements).
//!
//! These values used to live as private constants inside `glass-demo/src/app.rs`;
//! any host that missed one (for example making the sidebar toggle 32×26 instead of
//! 34×34) silently lost the circular Liquid Glass capsule. Keeping the geometry in
//! `glass-core` makes the standard header derivable without copying demo code.

use crate::layout::Rect;

/// Standard top chrome measurements in logical dp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChromeMetrics {
    /// Window/header origin. Defaults to `(0, 0)`. Most methods return absolute rects
    /// by adding this origin, so `ChromeMetrics::for_header(header, ...)` can be used
    /// on secondary windows and multi-window hosts.
    pub origin_x: f32,
    pub origin_y: f32,
    /// Vertical centreline of the header (traffic lights, capsules and toolbar).
    pub header_center_y: f32,
    /// Horizontal edge inset for capsules and toolbars.
    pub edge_margin: f32,
    /// Height of the header capsules. Width follows the component's intrinsic width.
    pub capsule_height: f32,
    /// Diameter of the traffic-light beads.
    pub traffic_diameter: f32,
    /// Horizontal pitch between traffic-light centres.
    pub traffic_pitch: f32,
    /// Left inset of the first traffic-light bead.
    pub traffic_start_x: f32,
    /// Extra hit-area padding around the traffic-light group.
    pub traffic_group_pad_x: f32,
    pub traffic_group_height: f32,
    /// Expanded docked sidebar width.
    pub sidebar_width: f32,
    /// Sidebar presentation fraction (`0.0` collapsed, `1.0` expanded).
    pub sidebar_fraction: f32,
    /// Intrinsic sidebar toggle capsule width (equal to height for a true circle).
    pub toggle_width: f32,
    /// Intrinsic back/forward capsule width.
    pub nav_width: f32,
    /// Gap between the toggle capsule and the history capsule when the sidebar is collapsed.
    pub nav_gap: f32,
    /// Whether the back/forward history capsule sits between the sidebar toggle and the title.
    /// Defaults to `true`; disable with [`Self::with_history_nav`] for apps without history
    /// navigation so the title and toolbar move left to follow the toggle capsule.
    pub show_history_nav: bool,
    /// Gap between the history capsule and the window/header title.
    pub title_gap: f32,
    /// Intrinsic width of the toolbar capsule.
    pub toolbar_width: f32,
    /// Gap between the theme button and the toolbar capsule.
    pub theme_gap: f32,
    /// Minimum gap reserved between the header title and the right-side toolbar.
    pub toolbar_title_gap: f32,
    /// Right edge of the content column (use `split.content.right()` when an inspector is open).
    pub content_right: f32,
}

impl Default for ChromeMetrics {
    fn default() -> Self {
        Self::STANDARD
    }
}

impl ChromeMetrics {
    pub const HEADER_CENTER_Y_DP: f32 = 26.0;
    pub const CAPSULE_HEIGHT_DP: f32 = 34.0;
    pub const EDGE_MARGIN_DP: f32 = 14.0;
    pub const TRAFFIC_DIAMETER_DP: f32 = 14.0;
    pub const TRAFFIC_PITCH_DP: f32 = 23.0;
    pub const TRAFFIC_START_X_DP: f32 = 16.0;
    pub const TRAFFIC_GROUP_PAD_X_DP: f32 = 6.0;
    pub const TRAFFIC_GROUP_HEIGHT_DP: f32 = 24.0;
    pub const TOGGLE_SIZE_DP: f32 = 34.0;
    pub const NAV_WIDTH_DP: f32 = 66.0;
    pub const NAV_GAP_DP: f32 = 10.0;
    pub const TITLE_GAP_DP: f32 = 14.0;
    pub const TOOLBAR_WIDTH_DP: f32 = 114.0;
    pub const THEME_GAP_DP: f32 = 10.0;
    pub const TOOLBAR_TITLE_GAP_DP: f32 = 84.0;

    pub const STANDARD: Self = Self {
        origin_x: 0.0,
        origin_y: 0.0,
        header_center_y: Self::HEADER_CENTER_Y_DP,
        edge_margin: Self::EDGE_MARGIN_DP,
        capsule_height: Self::CAPSULE_HEIGHT_DP,
        traffic_diameter: Self::TRAFFIC_DIAMETER_DP,
        traffic_pitch: Self::TRAFFIC_PITCH_DP,
        traffic_start_x: Self::TRAFFIC_START_X_DP,
        traffic_group_pad_x: Self::TRAFFIC_GROUP_PAD_X_DP,
        traffic_group_height: Self::TRAFFIC_GROUP_HEIGHT_DP,
        sidebar_width: crate::tokens::LiquidGlassTokens::SIDEBAR_WIDTH_DP,
        sidebar_fraction: 1.0,
        toggle_width: Self::TOGGLE_SIZE_DP,
        nav_width: Self::NAV_WIDTH_DP,
        nav_gap: Self::NAV_GAP_DP,
        show_history_nav: true,
        title_gap: Self::TITLE_GAP_DP,
        toolbar_width: Self::TOOLBAR_WIDTH_DP,
        theme_gap: Self::THEME_GAP_DP,
        toolbar_title_gap: Self::TOOLBAR_TITLE_GAP_DP,
        content_right: 1024.0,
    };

    /// Metrics for a standard top header of a window, with the sidebar presentation fraction.
    pub fn for_window(window_width: f32, sidebar_width: f32, sidebar_fraction: f32) -> Self {
        let mut metrics = Self {
            sidebar_width,
            sidebar_fraction: sidebar_fraction.clamp(0.0, 1.0),
            content_right: window_width,
            ..Self::STANDARD
        };
        metrics.origin_x = 0.0;
        metrics
    }

    /// Metrics whose origin is the top-left corner of `header`. The header's right edge
    /// is used as `content_right`; override it with [`Self::with_content_right`] when an
    /// inspector or custom split narrows the content column.
    pub fn for_header(header: Rect, sidebar_width: f32, sidebar_fraction: f32) -> Self {
        Self {
            origin_x: header.x,
            origin_y: header.y,
            sidebar_width,
            sidebar_fraction: sidebar_fraction.clamp(0.0, 1.0),
            content_right: header.right(),
            ..Self::STANDARD
        }
    }

    pub const fn with_content_right(mut self, right: f32) -> Self {
        self.content_right = right;
        self
    }

    pub const fn with_sidebar_fraction(mut self, fraction: f32) -> Self {
        self.sidebar_fraction = if fraction < 0.0 {
            0.0
        } else if fraction > 1.0 {
            1.0
        } else {
            fraction
        };
        self
    }

    /// Shows or hides the history navigation capsule in the derived layout. When hidden,
    /// [`Self::header_title_x`] starts after the sidebar toggle capsule plus `title_gap`, and
    /// [`Self::toolbar`] follows the shifted title while still honoring `toolbar_title_gap`.
    pub const fn with_history_nav(mut self, show: bool) -> Self {
        self.show_history_nav = show;
        self
    }

    #[inline]
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(self.origin_x + x, self.origin_y + y, w, h)
    }

    /// Three pixel-accurate traffic-light beads (14 dp diameter, 23 dp pitch, 16 dp left inset).
    pub fn traffic_lights(&self) -> [Rect; 3] {
        let d = self.traffic_diameter;
        let y = self.header_center_y - d * 0.5;
        let first_cx = self.traffic_start_x + d * 0.5;
        std::array::from_fn(|i| {
            let cx = first_cx + i as f32 * self.traffic_pitch;
            self.rect(cx - d * 0.5, y, d, d)
        })
    }

    /// Expanded hit target around all three beads.
    pub fn traffic_group(&self) -> Rect {
        let lights = self.traffic_lights();
        let x = lights[0].x - self.traffic_group_pad_x;
        let w = lights[2].right() - lights[0].x + self.traffic_group_pad_x * 2.0;
        let h = self.traffic_group_height;
        Rect::new(x, self.origin_y + self.header_center_y - h * 0.5, w, h)
    }

    /// Circle toggle capsule gliding linearly from the traffic lights to the sidebar's top-right.
    pub fn sidebar_toggle(&self) -> Rect {
        let lights_right = self.traffic_lights()[2].right();
        let collapsed_x = lights_right + self.edge_margin - self.origin_x;
        let expanded_x = self.sidebar_width - self.edge_margin - self.toggle_width;
        let local_x = collapsed_x + (expanded_x - collapsed_x) * self.sidebar_fraction;
        self.rect(
            local_x,
            self.header_center_y - self.capsule_height * 0.5,
            self.toggle_width,
            self.capsule_height,
        )
    }

    /// Back/forward capsule gliding linearly between the collapsed and expanded sidebar anchors.
    pub fn history_nav(&self) -> Rect {
        let lights_right = self.traffic_lights()[2].right();
        let toggle_collapsed_x = lights_right + self.edge_margin - self.origin_x;
        let collapsed_x = toggle_collapsed_x + self.toggle_width + self.nav_gap;
        let expanded_x = self.sidebar_width + self.edge_margin;
        let local_x = collapsed_x + (expanded_x - collapsed_x) * self.sidebar_fraction;
        self.rect(
            local_x,
            self.header_center_y - self.capsule_height * 0.5,
            self.nav_width,
            self.capsule_height,
        )
    }

    /// Left edge of the title text after the history capsule, or after the sidebar toggle
    /// capsule plus `title_gap` when `show_history_nav` is `false`.
    pub fn header_title_x(&self) -> f32 {
        if self.show_history_nav {
            self.history_nav().right() + self.title_gap
        } else {
            self.sidebar_toggle().right() + self.title_gap
        }
    }

    /// Trailing toolbar capsule, right-aligned to `content_right` while respecting the title.
    pub fn toolbar(&self) -> Rect {
        let local_right = self.content_right - self.origin_x;
        let min_x = (self.header_title_x() - self.origin_x) + self.toolbar_title_gap;
        let x = (local_right - self.toolbar_width - self.edge_margin).max(min_x);
        self.rect(
            x,
            self.header_center_y - self.capsule_height * 0.5,
            self.toolbar_width,
            self.capsule_height,
        )
    }

    /// Theme toggle button immediately left of the toolbar capsule.
    pub fn theme_toggle(&self) -> Rect {
        let toolbar = self.toolbar();
        Rect::new(
            toolbar.x - self.theme_gap - self.capsule_height,
            toolbar.y,
            self.capsule_height,
            self.capsule_height,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_chrome_matches_macos_27_measurements() {
        let m = ChromeMetrics::for_window(1440.0, 232.0, 1.0);
        let lights = m.traffic_lights();
        assert_eq!(lights[0], Rect::new(16.0, 19.0, 14.0, 14.0));
        assert_eq!(lights[1].center_x(), 46.0);
        assert_eq!(lights[2].center_x(), 69.0);
        assert_eq!(lights[2].right(), 76.0);
        // 34×34 and 14 dp from the sidebar edge → visually a circle.
        let toggle = m.sidebar_toggle();
        assert_eq!(toggle, Rect::new(184.0, 9.0, 34.0, 34.0));
        assert_eq!(toggle.w, toggle.h);
        assert_eq!(m.history_nav(), Rect::new(246.0, 9.0, 66.0, 34.0));
        assert_eq!(m.header_title_x(), 326.0);
    }

    #[test]
    fn collapsed_chrome_glides_to_traffic_lights() {
        let m = ChromeMetrics::for_window(1440.0, 232.0, 0.0);
        assert_eq!(m.sidebar_toggle(), Rect::new(90.0, 9.0, 34.0, 34.0));
        assert_eq!(m.history_nav(), Rect::new(134.0, 9.0, 66.0, 34.0));
    }

    #[test]
    fn header_origin_and_inspector_content_right_are_respected() {
        let header = Rect::new(100.0, 20.0, 800.0, 52.0);
        let m = ChromeMetrics::for_header(header, 232.0, 1.0).with_content_right(680.0);
        let lights = m.traffic_lights();
        assert_eq!(lights[0].x, 116.0);
        assert_eq!(lights[0].y, 39.0);
        let toolbar = m.toolbar();
        assert_eq!(toolbar.right(), 680.0 - 14.0);
        assert_eq!(m.theme_toggle().right() + 10.0, toolbar.x);
    }

    #[test]
    fn history_nav_can_be_hidden_without_changing_default_layout() {
        let base = ChromeMetrics::for_window(1440.0, 232.0, 1.0);
        assert!(base.show_history_nav);
        assert_eq!(base.with_history_nav(true), base);
        assert_eq!(ChromeMetrics::STANDARD.header_title_x(), 326.0);

        let expanded = base.with_history_nav(false);
        assert!(!expanded.show_history_nav);
        assert_eq!(expanded.sidebar_toggle(), Rect::new(184.0, 9.0, 34.0, 34.0));
        assert_eq!(expanded.header_title_x(), 184.0 + 34.0 + 14.0);
        // The history capsule geometry stays available for hosts that still draw it manually.
        assert_eq!(expanded.history_nav(), Rect::new(246.0, 9.0, 66.0, 34.0));

        let collapsed = ChromeMetrics::for_window(1440.0, 232.0, 0.0).with_history_nav(false);
        let toggle = collapsed.sidebar_toggle();
        assert_eq!(
            collapsed.header_title_x(),
            toggle.right() + collapsed.title_gap
        );
        assert_eq!(collapsed.header_title_x(), 138.0);
        assert_eq!(collapsed.toolbar().right(), 1440.0 - 14.0);
    }

    #[test]
    fn toolbar_respects_title_gap_without_history_nav() {
        let m = ChromeMetrics::for_window(300.0, 232.0, 0.0).with_history_nav(false);
        let title_x = m.header_title_x();
        let toolbar = m.toolbar();
        assert_eq!(toolbar.x, title_x + m.toolbar_title_gap);
        assert_eq!(m.theme_toggle().right() + m.theme_gap, toolbar.x);
    }
}
