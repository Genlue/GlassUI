//! Stage 3 Layout & Geometry primitives (Charter Chapter 7):
//! - Unified `LayoutProposal` & `CustomLayout` measurement/placement protocol
//! - `CoordinateSpace` & `GeometrySnapshot` (Local / Parent / Window / Screen + DPI scaling)
//! - `VirtualWindow` & `virtual_list` (true viewport-windowed virtualized collections)

use std::ops::Range;

use glass_core::Rect;

use crate::element::{grid, scroll_view, spacer, vstack, Element};
use crate::runtime::Cx;

/// Size proposal passed from a parent layout to a child during measurement (Charter 7.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutProposal {
    pub width: Option<f32>,
    pub height: Option<f32>,
}

impl LayoutProposal {
    pub const UNSPECIFIED: Self = Self {
        width: None,
        height: None,
    };

    pub const fn new(width: Option<f32>, height: Option<f32>) -> Self {
        Self { width, height }
    }

    pub const fn exact(width: f32, height: f32) -> Self {
        Self {
            width: Some(width),
            height: Some(height),
        }
    }

    pub fn width_or(&self, fallback: f32) -> f32 {
        self.width.unwrap_or(fallback).max(0.0)
    }

    pub fn height_or(&self, fallback: f32) -> f32 {
        self.height.unwrap_or(fallback).max(0.0)
    }
}

/// Handle to one child subview inside `CustomLayout::size_that_fits` / `place_subviews`.
pub struct LayoutSubview<'a> {
    measurer: &'a dyn Fn(LayoutProposal) -> (f32, f32),
}

impl<'a> LayoutSubview<'a> {
    pub(crate) fn new(measurer: &'a dyn Fn(LayoutProposal) -> (f32, f32)) -> Self {
        Self { measurer }
    }

    /// Measures this subview under `proposal` using the runtime's unified layout cache.
    pub fn size_that_fits(&self, proposal: LayoutProposal) -> (f32, f32) {
        (self.measurer)(proposal)
    }
}

/// Unified custom layout protocol (Charter 7.2).
///
/// Implementations participate in the exact same measurement, caching, placement,
/// hit-testing, and coordinate-space pipeline as built-in `VStack`/`HStack`/`Grid`/`Wrap`.
pub trait CustomLayout {
    /// Returns the container's preferred `(width, height)` for `proposal`.
    fn size_that_fits(&self, proposal: LayoutProposal, subviews: &[LayoutSubview<'_>]) -> (f32, f32);

    /// Returns one `Rect` (in window coordinates, inside `bounds`) for each subview in `subviews`.
    fn place_subviews(
        &self,
        bounds: Rect,
        proposal: LayoutProposal,
        subviews: &[LayoutSubview<'_>],
    ) -> Vec<Rect>;

    /// Environment-aware placement hook (Charter 6.5 & 7.2) so custom layouts can inspect
    /// `layout_direction` (`Ltr`/`Rtl`), `dynamic_type_scale`, etc. Defaults to [`Self::place_subviews`].
    fn place_subviews_in(
        &self,
        bounds: Rect,
        proposal: LayoutProposal,
        subviews: &[LayoutSubview<'_>],
        _env: &crate::environment::Environment,
    ) -> Vec<Rect> {
        self.place_subviews(bounds, proposal, subviews)
    }
}

/// Coordinate spaces for geometry queries (Charter 7.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CoordinateSpace {
    /// Origin `(0, 0)` at the element's own top-left corner (dp).
    Local,
    /// Relative to the element's immediate parent container (dp).
    Parent,
    /// Relative to the host window's client area top-left corner (dp).
    Window,
    /// Physical screen coordinates (px) scaled by DPI and offset by window origin.
    Screen,
}

/// Geometry snapshot for a laid-out node across coordinate spaces (Charter 7.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeometrySnapshot {
    pub window_rect: Rect,
    pub parent_rect: Rect,
    pub visible_clip: Option<Rect>,
    pub dpi_scale: f32,
    pub window_origin_px: (f32, f32),
}

impl GeometrySnapshot {
    pub fn frame_in(&self, space: CoordinateSpace) -> Rect {
        match space {
            CoordinateSpace::Local => Rect::new(0.0, 0.0, self.window_rect.w, self.window_rect.h),
            CoordinateSpace::Parent => Rect::new(
                self.window_rect.x - self.parent_rect.x,
                self.window_rect.y - self.parent_rect.y,
                self.window_rect.w,
                self.window_rect.h,
            ),
            CoordinateSpace::Window => self.window_rect,
            CoordinateSpace::Screen => {
                let s = self.dpi_scale.max(0.01);
                Rect::new(
                    self.window_origin_px.0 + self.window_rect.x * s,
                    self.window_origin_px.1 + self.window_rect.y * s,
                    self.window_rect.w * s,
                    self.window_rect.h * s,
                )
            }
        }
    }

    pub fn dp_to_px(&self, dp: f32) -> f32 {
        dp * self.dpi_scale.max(0.01)
    }

    pub fn px_to_dp(&self, px: f32) -> f32 {
        px / self.dpi_scale.max(0.01)
    }
}

/// Computed visible slice for a fixed-row-height virtualized list (Charter 7.4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VirtualWindow {
    pub start: usize,
    pub end: usize,
    pub top_spacer: f32,
    pub bottom_spacer: f32,
    pub total_height: f32,
}

impl VirtualWindow {
    pub fn range(&self) -> Range<usize> {
        self.start..self.end
    }

    pub fn visible_count(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Computes the visible item index range `[start, end)` and top/bottom spacers
    /// for `item_count` rows of height `item_height` separated by `spacing`.
    pub fn compute(
        item_count: usize,
        item_height: f32,
        spacing: f32,
        scroll_offset: f32,
        viewport_height: f32,
        overscan: usize,
    ) -> Self {
        let h = item_height.max(1.0);
        let gap = spacing.max(0.0);
        if item_count == 0 {
            return Self {
                start: 0,
                end: 0,
                top_spacer: 0.0,
                bottom_spacer: 0.0,
                total_height: 0.0,
            };
        }
        let stride = h + gap;
        let total_height = (item_count as f32) * h + (item_count.saturating_sub(1) as f32) * gap;
        let scroll = scroll_offset.clamp(0.0, total_height);
        let vp = viewport_height.max(0.0);

        let first_visible = (scroll / stride).floor().max(0.0) as usize;
        let last_visible = (((scroll + vp) / stride).ceil().max(0.0) as usize).min(item_count);

        let start = first_visible.saturating_sub(overscan).min(item_count);
        let end = last_visible.saturating_add(overscan).min(item_count);

        let top_spacer = if start == 0 {
            0.0
        } else {
            (start as f32) * stride - gap
        };
        let remaining = item_count.saturating_sub(end);
        let bottom_spacer = if remaining == 0 {
            0.0
        } else {
            (remaining as f32) * stride - gap
        };

        Self {
            start,
            end,
            top_spacer: top_spacer.max(0.0),
            bottom_spacer: bottom_spacer.max(0.0),
            total_height,
        }
    }
}

/// Builds a viewport-windowed virtualized vertical list (Charter 7.4).
///
/// Only items within `[window.start, window.end)` are materialized into the `Element` tree;
/// top and bottom fixed spacers preserve the exact scrollable content height so 100k+ item
/// datasets stay O(visible) in node count, layout, and hit-testing.
///
/// Callers should attach a stable `.key(...)` to each item returned by `build_item`.
pub fn virtual_list<F>(
    item_count: usize,
    item_height: f32,
    spacing: f32,
    scroll_offset: f32,
    viewport_height: f32,
    overscan: usize,
    mut build_item: F,
) -> Element
where
    F: FnMut(usize) -> Element,
{
    let win = VirtualWindow::compute(
        item_count,
        item_height,
        spacing,
        scroll_offset,
        viewport_height,
        overscan,
    );
    let mut children = Vec::with_capacity(win.visible_count() + 2);
    if win.top_spacer > 0.0 {
        children.push(spacer().key("__vl_top").height(win.top_spacer));
    }
    for idx in win.range() {
        children.push(build_item(idx));
    }
    if win.bottom_spacer > 0.0 {
        children.push(spacer().key("__vl_bottom").height(win.bottom_spacer));
    }
    vstack(children).spacing(spacing)
}

/// Builds a viewport-windowed virtualized multi-column grid (Charter 7.4).
///
/// Computes visible *row* indices via [`VirtualWindow::compute`] and materializes only
/// the cells belonging to visible rows inside a `grid(columns, ...)`, bracketed by
/// top/bottom spacers so 100k+ grid datasets stay O(visible) in node count.
pub fn virtual_grid<F>(
    item_count: usize,
    columns: usize,
    row_height: f32,
    spacing: f32,
    scroll_offset: f32,
    viewport_height: f32,
    overscan_rows: usize,
    mut build_item: F,
) -> Element
where
    F: FnMut(usize) -> Element,
{
    let cols = columns.max(1);
    let row_count = item_count.div_ceil(cols);
    let win = VirtualWindow::compute(
        row_count,
        row_height,
        spacing,
        scroll_offset,
        viewport_height,
        overscan_rows,
    );
    let mut sections = Vec::with_capacity(3);
    if win.top_spacer > 0.0 {
        sections.push(spacer().key("__vg_top").height(win.top_spacer));
    }
    let start_item = win.start * cols;
    let end_item = (win.end * cols).min(item_count);
    if start_item < end_item {
        let mut cells = Vec::with_capacity(end_item - start_item);
        for idx in start_item..end_item {
            cells.push(build_item(idx));
        }
        sections.push(grid(cols, cells).spacing(spacing).key("__vg_cells"));
    }
    if win.bottom_spacer > 0.0 {
        sections.push(spacer().key("__vg_bottom").height(win.bottom_spacer));
    }
    vstack(sections).spacing(spacing)
}

/// Scroll-aware virtualized vertical list (Charter 7.4): wraps [`virtual_list`] inside a keyed
/// `scroll_view` and automatically reads live `(scroll_offset, viewport_height)` from `cx`.
pub fn virtual_scroll_list<F>(
    cx: &Cx<'_>,
    scroll_key: impl Into<String>,
    item_count: usize,
    item_height: f32,
    spacing: f32,
    overscan: usize,
    build_item: F,
) -> Element
where
    F: FnMut(usize) -> Element,
{
    let key = scroll_key.into();
    let (scroll_offset, viewport_height) = cx.scroll_viewport(&key);
    let win = VirtualWindow::compute(
        item_count,
        item_height,
        spacing,
        scroll_offset,
        viewport_height,
        overscan,
    );
    cx.register_virtual_window(
        &key,
        item_count,
        item_height,
        spacing,
        overscan,
        (win.start, win.end),
    );
    scroll_view(virtual_list(
        item_count,
        item_height,
        spacing,
        scroll_offset,
        viewport_height,
        overscan,
        build_item,
    ))
    .key(key)
}

/// Scroll-aware virtualized multi-column grid (Charter 7.4): wraps [`virtual_grid`] inside a
/// keyed `scroll_view` and automatically reads live `(scroll_offset, viewport_height)` from `cx`.
pub fn virtual_scroll_grid<F>(
    cx: &Cx<'_>,
    scroll_key: impl Into<String>,
    item_count: usize,
    columns: usize,
    row_height: f32,
    spacing: f32,
    overscan_rows: usize,
    build_item: F,
) -> Element
where
    F: FnMut(usize) -> Element,
{
    let key = scroll_key.into();
    let (scroll_offset, viewport_height) = cx.scroll_viewport(&key);
    let cols = columns.max(1);
    let row_count = item_count.div_ceil(cols);
    let win = VirtualWindow::compute(
        row_count,
        row_height,
        spacing,
        scroll_offset,
        viewport_height,
        overscan_rows,
    );
    cx.register_virtual_window(
        &key,
        row_count,
        row_height,
        spacing,
        overscan_rows,
        (win.start, win.end),
    );
    scroll_view(virtual_grid(
        item_count,
        columns,
        row_height,
        spacing,
        scroll_offset,
        viewport_height,
        overscan_rows,
        build_item,
    ))
    .key(key)
}
