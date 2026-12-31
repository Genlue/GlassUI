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
            w: if self.w > pad * 2.0 {
                self.w - pad * 2.0
            } else {
                0.0
            },
            h: if self.h > pad * 2.0 {
                self.h - pad * 2.0
            } else {
                0.0
            },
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

/// Alignment inside a SwiftUI-style stack or `ZStack`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackAlign {
    Start,
    Center,
    End,
    Stretch,
}

/// Lightweight SwiftUI-equivalent `HStack` / `VStack` layout builder producing exact `Rect`s.
#[derive(Debug, Clone, Copy)]
pub struct StackLayout;

impl StackLayout {
    /// Aligns a `(child_w, child_h)` box inside `container`.
    pub fn align(
        container: Rect,
        child_w: f32,
        child_h: f32,
        h_align: StackAlign,
        v_align: StackAlign,
    ) -> Rect {
        let x = match h_align {
            StackAlign::Start | StackAlign::Stretch => container.x,
            StackAlign::Center => container.center_x() - child_w * 0.5,
            StackAlign::End => container.right() - child_w,
        };
        let y = match v_align {
            StackAlign::Start | StackAlign::Stretch => container.y,
            StackAlign::Center => container.center_y() - child_h * 0.5,
            StackAlign::End => container.bottom() - child_h,
        };
        let w = if h_align == StackAlign::Stretch {
            container.w
        } else {
            child_w
        };
        let h = if v_align == StackAlign::Stretch {
            container.h
        } else {
            child_h
        };
        Rect::new(x, y, w.max(0.0), h.max(0.0))
    }

    /// Distributes items horizontally with fixed sizes (`Some(w)`) or flex shares (`None`).
    pub fn hstack(container: Rect, specs: &[Option<f32>], spacing: f32) -> Vec<Rect> {
        let n = specs.len();
        if n == 0 {
            return Vec::new();
        }
        let total_gap = spacing * n.saturating_sub(1) as f32;
        let fixed_sum: f32 = specs.iter().filter_map(|s| *s).sum();
        let flex_cnt = specs.iter().filter(|s| s.is_none()).count().max(1) as f32;
        let flex_w = ((container.w - total_gap - fixed_sum) / flex_cnt).max(0.0);

        let mut out = Vec::with_capacity(n);
        let mut cx = container.x;
        for spec in specs {
            let w = spec.unwrap_or(flex_w).max(0.0);
            out.push(Rect::new(cx, container.y, w, container.h));
            cx += w + spacing;
        }
        out
    }

    /// Distributes items vertically with fixed heights (`Some(h)`) or flex shares (`None`).
    pub fn vstack(container: Rect, specs: &[Option<f32>], spacing: f32) -> Vec<Rect> {
        let n = specs.len();
        if n == 0 {
            return Vec::new();
        }
        let total_gap = spacing * n.saturating_sub(1) as f32;
        let fixed_sum: f32 = specs.iter().filter_map(|s| *s).sum();
        let flex_cnt = specs.iter().filter(|s| s.is_none()).count().max(1) as f32;
        let flex_h = ((container.h - total_gap - fixed_sum) / flex_cnt).max(0.0);

        let mut out = Vec::with_capacity(n);
        let mut cy = container.y;
        for spec in specs {
            let h = spec.unwrap_or(flex_h).max(0.0);
            out.push(Rect::new(container.x, cy, container.w, h));
            cy += h + spacing;
        }
        out
    }
}

/// Intrinsic or proposed size in logical dp.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    pub const ZERO: Self = Self {
        width: 0.0,
        height: 0.0,
    };

    pub const fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    pub const fn uniform(value: f32) -> Self {
        Self {
            width: value,
            height: value,
        }
    }
}

/// A child of a `StackBuilder`: intrinsic/minimum size plus optional flex weight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StackChild {
    pub size: Size,
    /// `0.0` = fixed intrinsic size; `> 0.0` = shares leftover main-axis space by weight.
    pub grow: f32,
}

impl StackChild {
    pub const fn fixed(width: f32, height: f32) -> Self {
        Self {
            size: Size::new(width, height),
            grow: 0.0,
        }
    }

    /// A flexible child with a minimum intrinsic size and a flex weight (SwiftUI `frame(maxWidth:)` + `Spacer`-style).
    pub const fn flexible(min_width: f32, min_height: f32, grow: f32) -> Self {
        Self {
            size: Size::new(min_width, min_height),
            grow: if grow < 0.0 { 0.0 } else { grow },
        }
    }
}

/// Real intrinsic-size + flex layout container (`VStack` / `HStack`).
///
/// Existing `StackLayout::hstack/vstack` helpers only distribute declared sizes. This builder
/// additionally accounts for each child's intrinsic size, distributes leftover main-axis
/// space by flex weight, and aligns children on the cross axis.
#[derive(Debug, Clone)]
pub struct StackBuilder {
    horizontal: bool,
    spacing: f32,
    main_align: StackAlign,
    cross_align: StackAlign,
    children: Vec<StackChild>,
}

impl StackBuilder {
    pub fn hstack(spacing: f32) -> Self {
        Self {
            horizontal: true,
            spacing,
            main_align: StackAlign::Start,
            cross_align: StackAlign::Start,
            children: Vec::new(),
        }
    }

    pub fn vstack(spacing: f32) -> Self {
        Self {
            horizontal: false,
            spacing,
            main_align: StackAlign::Start,
            cross_align: StackAlign::Start,
            children: Vec::new(),
        }
    }

    pub fn child(mut self, width: f32, height: f32) -> Self {
        self.children.push(StackChild::fixed(width, height));
        self
    }

    /// Adds a child with intrinsic minimum size and a flex weight.
    pub fn flexible(mut self, min_width: f32, min_height: f32, grow: f32) -> Self {
        self.children
            .push(StackChild::flexible(min_width, min_height, grow));
        self
    }

    pub fn child_sized(mut self, child: StackChild) -> Self {
        self.children.push(child);
        self
    }

    pub const fn main_align(mut self, align: StackAlign) -> Self {
        self.main_align = align;
        self
    }

    pub const fn cross_align(mut self, align: StackAlign) -> Self {
        self.cross_align = align;
        self
    }

    /// Resolves child rects inside `container` using intrinsic sizes and flex weights.
    pub fn layout(&self, container: Rect) -> Vec<Rect> {
        let n = self.children.len();
        if n == 0 {
            return Vec::new();
        }
        let (main_total, cross_total) = if self.horizontal {
            (container.w, container.h)
        } else {
            (container.h, container.w)
        };
        let gap = self.spacing.max(0.0);
        let total_gap = gap * (n.saturating_sub(1)) as f32;
        let base_main = |c: &StackChild| {
            if self.horizontal {
                c.size.width
            } else {
                c.size.height
            }
        };
        let base_cross = |c: &StackChild| {
            if self.horizontal {
                c.size.height
            } else {
                c.size.width
            }
        };
        let base_sum: f32 = self.children.iter().map(|c| base_main(c).max(0.0)).sum();
        let leftover = (main_total - total_gap - base_sum).max(0.0);
        let grow_sum: f32 = self
            .children
            .iter()
            .filter(|c| c.grow > 0.0)
            .map(|c| c.grow)
            .sum();
        let mut main_sizes = Vec::with_capacity(n);
        for c in &self.children {
            let base = base_main(c).max(0.0);
            let extra = if grow_sum > 0.0 && c.grow > 0.0 {
                leftover * c.grow / grow_sum
            } else {
                0.0
            };
            main_sizes.push(base + extra);
        }
        let used: f32 = main_sizes.iter().sum::<f32>() + total_gap;
        let free_main = (main_total - used).max(0.0);
        let mut main_cursor = match self.main_align {
            StackAlign::Center => free_main * 0.5,
            StackAlign::End => free_main,
            StackAlign::Start | StackAlign::Stretch => 0.0,
        };
        let mut out = Vec::with_capacity(n);
        for (c, main_size) in self.children.iter().zip(main_sizes) {
            let child_cross = base_cross(c).max(0.0);
            let (cross_size, cross_offset) = match self.cross_align {
                StackAlign::Stretch => (cross_total.max(0.0), 0.0),
                StackAlign::Start => (child_cross, 0.0),
                StackAlign::Center => (child_cross, (cross_total - child_cross).max(0.0) * 0.5),
                StackAlign::End => (child_cross, (cross_total - child_cross).max(0.0)),
            };
            let rect = if self.horizontal {
                Rect::new(
                    container.x + main_cursor,
                    container.y + cross_offset,
                    main_size,
                    cross_size,
                )
            } else {
                Rect::new(
                    container.x + cross_offset,
                    container.y + main_cursor,
                    cross_size,
                    main_size,
                )
            };
            out.push(rect);
            main_cursor += main_size + gap;
        }
        out
    }
}

/// SwiftUI `LazyVGrid`-style multi-column responsive layout helper.
#[derive(Debug, Clone, Copy)]
pub struct GridLayout;

impl GridLayout {
    /// Fixed-column uniform grid cells for `count` items.
    pub fn fixed(
        origin_x: f32,
        origin_y: f32,
        total_w: f32,
        cols: usize,
        row_h: f32,
        gap_x: f32,
        gap_y: f32,
        count: usize,
    ) -> Vec<Rect> {
        let cols = cols.max(1);
        let cell_w = ((total_w - gap_x * (cols - 1) as f32) / cols as f32).max(0.0);
        (0..count)
            .map(|i| {
                let c = i % cols;
                let r = i / cols;
                Rect::new(
                    origin_x + c as f32 * (cell_w + gap_x),
                    origin_y + r as f32 * (row_h + gap_y),
                    cell_w,
                    row_h,
                )
            })
            .collect()
    }

    /// Adaptive column count choosing as many columns of at least `min_cell_w` as fit.
    pub fn adaptive(
        origin_x: f32,
        origin_y: f32,
        total_w: f32,
        min_cell_w: f32,
        row_h: f32,
        gap_x: f32,
        gap_y: f32,
        count: usize,
    ) -> Vec<Rect> {
        let cols = (((total_w + gap_x) / (min_cell_w.max(16.0) + gap_x)).floor() as usize).max(1);
        Self::fixed(
            origin_x, origin_y, total_w, cols, row_h, gap_x, gap_y, count,
        )
    }

    /// Computes total height required by `count` items in a `cols`-column grid.
    pub fn total_height(cols: usize, row_h: f32, gap_y: f32, count: usize) -> f32 {
        if count == 0 {
            return 0.0;
        }
        let rows = count.div_ceil(cols.max(1));
        rows as f32 * row_h + rows.saturating_sub(1) as f32 * gap_y
    }
}

/// Logical focus-navigation keys accepted by `FocusChain::handle_key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusKey {
    Tab,
    ShiftTab,
    Home,
    End,
}

/// Keyboard Tab / Shift+Tab focus chain coordinator.
#[derive(Debug, Clone, Default)]
pub struct FocusChain {
    pub ids: Vec<u32>,
    pub focused: Option<u32>,
}

impl FocusChain {
    pub fn new(ids: Vec<u32>) -> Self {
        Self { ids, focused: None }
    }

    pub fn focus(&mut self, id: Option<u32>) {
        self.focused = id;
    }

    pub fn is_focused(&self, id: u32) -> bool {
        self.focused == Some(id)
    }

    pub fn move_next(&mut self, reverse: bool) -> Option<u32> {
        if self.ids.is_empty() {
            return None;
        }
        let next = match (
            self.focused
                .and_then(|cur| self.ids.iter().position(|&x| x == cur)),
            reverse,
        ) {
            (Some(i), false) => (i + 1) % self.ids.len(),
            (Some(i), true) => (i + self.ids.len() - 1) % self.ids.len(),
            (None, false) => 0,
            (None, true) => self.ids.len() - 1,
        };
        let id = self.ids[next];
        self.focused = Some(id);
        Some(id)
    }

    /// Replaces the focus order while preserving the current focus if it still exists.
    pub fn set_ids(&mut self, ids: Vec<u32>) {
        self.ids = ids;
        if let Some(focused) = self.focused {
            if !self.ids.contains(&focused) {
                self.focused = None;
            }
        }
    }

    /// Routes Tab / Shift+Tab / Home / End through the chain. Returns the newly focused id,
    /// or `None` when the chain is empty. Hosts should call this from their key handler and
    /// mark the key handled so focus does not also move into a native child control.
    pub fn handle_key(&mut self, key: FocusKey) -> Option<u32> {
        match key {
            FocusKey::Tab => self.move_next(false),
            FocusKey::ShiftTab => self.move_next(true),
            FocusKey::Home => {
                let id = self.ids.first().copied();
                if id.is_some() {
                    self.focused = id;
                }
                id
            }
            FocusKey::End => {
                let id = self.ids.last().copied();
                if id.is_some() {
                    self.focused = id;
                }
                id
            }
        }
    }

    /// Returns whether `id` was focused (and records it), used by pointer clicks to sync
    /// mouse focus with the keyboard chain.
    pub fn focus_id(&mut self, id: u32) -> bool {
        if self.ids.contains(&id) {
            self.focused = Some(id);
            true
        } else {
            false
        }
    }
}

/// Real Gregorian calendar helpers powering `GlassDatePicker` / `GlassMultiDatePicker`.
pub struct CalendarMath;

impl CalendarMath {
    #[inline]
    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    #[inline]
    pub const fn days_in_month(year: i32, month: u32) -> u32 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if Self::is_leap_year(year) {
                    29
                } else {
                    28
                }
            }
            _ => 30,
        }
    }

    /// Day of week for `(year, month, day)`: `0 = Sunday .. 6 = Saturday` (Sakamoto's algorithm).
    pub const fn weekday(year: i32, month: u32, day: u32) -> usize {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let m = if month < 1 {
            1
        } else if month > 12 {
            12
        } else {
            month
        };
        let y = if m < 3 { year - 1 } else { year };
        let dow = (y + y / 4 - y / 100 + y / 400 + T[(m - 1) as usize] + day as i32).rem_euclid(7);
        dow as usize
    }

    pub const fn prev_month(year: i32, month: u32) -> (i32, u32) {
        if month <= 1 {
            (year - 1, 12)
        } else {
            (year, month - 1)
        }
    }

    pub const fn next_month(year: i32, month: u32) -> (i32, u32) {
        if month >= 12 {
            (year + 1, 1)
        } else {
            (year, month + 1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_math_matches_known_dates() {
        assert_eq!(CalendarMath::days_in_month(2024, 2), 29);
        assert_eq!(CalendarMath::days_in_month(2026, 2), 28);
        assert_eq!(CalendarMath::days_in_month(2026, 12), 31);
        // 2026-12-01 is Tuesday (2), 2026-12-30 is Wednesday (3).
        assert_eq!(CalendarMath::weekday(2026, 12, 1), 2);
        assert_eq!(CalendarMath::weekday(2026, 12, 30), 3);
        assert_eq!(CalendarMath::prev_month(2026, 1), (2025, 12));
        assert_eq!(CalendarMath::next_month(2026, 12), (2027, 1));
    }

    #[test]
    fn layout_helpers_and_focus_chain() {
        let row = Rect::new(10.0, 20.0, 220.0, 40.0);
        let cols = StackLayout::hstack(row, &[Some(60.0), None, Some(40.0)], 10.0);
        assert_eq!(cols.len(), 3);
        assert!((cols[1].w - 100.0).abs() < 0.01);
        assert!((cols[2].right() - row.right()).abs() < 0.01);

        let grid = GridLayout::adaptive(0.0, 0.0, 320.0, 100.0, 40.0, 10.0, 8.0, 6);
        assert_eq!(grid.len(), 6);
        assert!((GridLayout::total_height(3, 40.0, 8.0, 6) - 88.0).abs() < 0.01);

        let mut fc = FocusChain::new(vec![10, 20, 30]);
        assert_eq!(fc.move_next(false), Some(10));
        assert_eq!(fc.move_next(false), Some(20));
        assert_eq!(fc.move_next(true), Some(10));
        assert_eq!(fc.move_next(true), Some(30));
    }

    #[test]
    fn focus_chain_routes_tab_home_end_and_pointer_focus() {
        let mut fc = FocusChain::new(vec![10, 20, 30]);
        assert_eq!(fc.handle_key(FocusKey::Tab), Some(10));
        assert_eq!(fc.handle_key(FocusKey::Tab), Some(20));
        assert_eq!(fc.handle_key(FocusKey::ShiftTab), Some(10));
        assert_eq!(fc.handle_key(FocusKey::End), Some(30));
        assert_eq!(fc.handle_key(FocusKey::Home), Some(10));
        assert!(fc.focus_id(20));
        assert_eq!(fc.focused, Some(20));
        assert!(!fc.focus_id(99));
        fc.set_ids(vec![30, 40]);
        assert_eq!(fc.focused, None);
        assert_eq!(fc.handle_key(FocusKey::Tab), Some(30));
    }

    #[test]
    fn flex_stack_uses_intrinsic_sizes_and_grows_children() {
        let container = Rect::new(0.0, 0.0, 300.0, 100.0);
        let rects = StackBuilder::hstack(10.0)
            .child(40.0, 20.0)
            .flexible(60.0, 20.0, 1.0)
            .flexible(60.0, 20.0, 2.0)
            .cross_align(StackAlign::Stretch)
            .layout(container);
        assert_eq!(rects.len(), 3);
        assert_eq!(rects[0].w, 40.0);
        // 300 - 20 gaps - (40+60+60) base = 120 leftover, split 1:2.
        assert!((rects[1].w - 100.0).abs() < 0.01);
        assert!((rects[2].w - 140.0).abs() < 0.01);
        assert_eq!(rects[1].h, 100.0);
        assert!((rects[2].right() - 300.0).abs() < 0.01);

        let centered = StackBuilder::vstack(10.0)
            .child(80.0, 20.0)
            .child(80.0, 30.0)
            .main_align(StackAlign::Center)
            .cross_align(StackAlign::Center)
            .layout(container);
        let top_free = 100.0 - 20.0 - 30.0 - 10.0;
        assert!((centered[0].y - top_free * 0.5).abs() < 0.01);
        assert!((centered[0].x - 110.0).abs() < 0.01);
        assert_eq!(centered[1].y, centered[0].bottom() + 10.0);
    }
}
