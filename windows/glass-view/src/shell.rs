//! Standard window shell: docked, full-height high-concentration glass sidebar + macOS 27
//! window chrome (traffic lights, sidebar toggle capsule).
//!
//! `window_shell(sidebar, detail)` builds an element that fills the window:
//!
//! ```text
//! ┌───────────────┬─────────────────────────────────────────────┐
//! │ ● ● ●   [◧]   │                                             │
//! │ ✦ GlassUI     │   detail (any declarative Element tree)     │
//! │ 导航           │                                             │
//! │  ☑ 任务清单 3  │                                             │
//! │  ⚙ 偏好        │                                             │
//! │               │                                             │
//! │ 声明式 · …     │                                             │
//! └───────────────┴─────────────────────────────────────────────┘
//! ```
//!
//! The sidebar is **docked** to the window's left edge, spans the full window height and
//! uses the `GlassSurfaceRole::Sidebar` material (drawn with [`glass_ui::GlassSidebar`] on
//! the page layer: opaque macOS sidebar surface, or a high-concentration veil over the
//! live-liquid lens when the host drives [`glass_ui::SidebarLiquid`]). It has no corner
//! radius, no outer margin and no floating shadow — unlike `glass_panel(..).role(Sidebar)`, which
//! remains the right tool for floating cards / popovers.
//!
//! All geometry helpers in this module are pure functions (no GPU) so hosts, tests and the
//! runtime share one source of truth with `glass_core::ChromeMetrics` / `glass_ui::sidebar_layout`.

use std::rc::Rc;

use glass_core::{ChromeMetrics, Rect};
use glass_ui::{
    sidebar_layout, GlassSidebar, Icon, SidebarFooter, SidebarLayout, SidebarNavItem,
    SidebarOptions, SidebarSurface,
};

use crate::element::{Action, Element, ElementKind};

/// Default expanded sidebar width (dp), same as `LiquidGlassTokens::SIDEBAR_WIDTH_DP`.
pub const SIDEBAR_WIDTH_DP: f32 = glass_core::LiquidGlassTokens::SIDEBAR_WIDTH_DP;
/// Height (dp) of the header strip that hosts the traffic lights and toggle capsule.
pub const SHELL_HEADER_HEIGHT_DP: f32 = 52.0;

/// One navigation row of a [`SidebarSpec`]: leading icon, title, optional trailing tag
/// (secondary text column) or count badge, and an `on_select` callback.
#[derive(Clone)]
pub struct SidebarItem {
    pub icon: Icon,
    pub label: String,
    /// Optional trailing caption column (for example an English tag); hidden on narrow rows.
    pub tag: Option<String>,
    /// Optional trailing count badge capsule (for example unfinished task count).
    pub badge: Option<String>,
    /// Click callback (`on_select`); clone a `State` handle into it.
    pub on_select: Option<Action>,
}

impl SidebarItem {
    pub fn new(icon: Icon, label: impl Into<String>) -> Self {
        Self {
            icon,
            label: label.into(),
            tag: None,
            badge: None,
            on_select: None,
        }
    }
    /// Trailing secondary tag column (e.g. `"Tasks"`).
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }
    /// Trailing count badge capsule (e.g. `.badge(unfinished)`).
    pub fn badge(mut self, badge: impl ToString) -> Self {
        self.badge = Some(badge.to_string());
        self
    }
    /// Called when the row is clicked (press + release on the same row).
    pub fn on_select(mut self, f: impl Fn() + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl std::fmt::Debug for SidebarItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SidebarItem")
            .field("icon", &self.icon)
            .field("label", &self.label)
            .field("tag", &self.tag)
            .field("badge", &self.badge)
            .field("on_select", &self.on_select.is_some())
            .finish()
    }
}

/// Declarative description of the docked sidebar of a [`window_shell`].
///
/// ```text
/// SidebarSpec::new("GlassUI")
///     .section_title("导航")
///     .item(SidebarItem::new(Icon::Check, "任务清单").badge(3).on_select(..))
///     .item(SidebarItem::new(Icon::Gear, "偏好").on_select(..))
///     .active(0)
/// ```
///
/// A footer is **opt-in** and `None` by default: standard shells end in the continuous sidebar
/// glass with no bottom band, nothing reserved and nothing drawn. Declare
/// `.footer("title", "subtitle")` or `.footer_title("title")` only when the sidebar really
/// needs pinned bottom copy (status line, shortcut hint, version); it then reserves
/// `SIDEBAR_FOOTER_HEIGHT_DP` for a hairline + text on the existing surface — still no
/// separate opaque background strip.
#[derive(Clone, Debug)]
pub struct SidebarSpec {
    /// Expanded width in dp (default [`SIDEBAR_WIDTH_DP`] = 232).
    pub width: f32,
    /// Brand title shown next to the logo mark in the sidebar header area.
    pub brand: String,
    /// Optional custom app icon `(key, width, height, premultiplied_bgra_pixels)` rendered
    /// inside the sidebar brand mark instead of the default `Icon::Sparkle` glyph.
    pub brand_image: Option<(String, u32, u32, std::sync::Arc<[u8]>)>,
    /// Optional small section label above the navigation rows.
    pub section_title: Option<String>,
    pub items: Vec<SidebarItem>,
    /// Index of the selected row (draws the spring-animated selection pill).
    pub active: usize,
    /// Optional pinned footer copy: `(title, optional subtitle)`. Default `None` — no height is
    /// reserved and no colour band is painted; declare it only when bottom copy is needed.
    pub footer: Option<(String, Option<String>)>,
    /// Initial / declared collapsed state. Changing it between builds toggles the sidebar;
    /// the runtime also collapses / expands it from the toggle capsule, `Ctrl+B`, and
    /// `Cx::toggle_sidebar` without the app having to store it.
    pub collapsed: bool,
}

impl SidebarSpec {
    pub fn new(brand: impl Into<String>) -> Self {
        Self {
            width: SIDEBAR_WIDTH_DP,
            brand: brand.into(),
            brand_image: None,
            section_title: None,
            items: Vec::new(),
            active: 0,
            footer: None,
            collapsed: false,
        }
    }
    /// Sets a custom premultiplied BGRA8 app icon shown to the left of the brand title.
    pub fn brand_image(
        mut self,
        key: impl Into<String>,
        width: u32,
        height: u32,
        pixels: std::sync::Arc<[u8]>,
    ) -> Self {
        self.brand_image = Some((key.into(), width, height, pixels));
        self
    }
    /// Expanded width in dp (clamped to `>= 0` at use).
    pub fn width(mut self, w: f32) -> Self {
        self.width = if w.is_finite() { w.max(0.0) } else { SIDEBAR_WIDTH_DP };
        self
    }
    pub fn section_title(mut self, title: impl Into<String>) -> Self {
        self.section_title = Some(title.into());
        self
    }
    pub fn item(mut self, item: SidebarItem) -> Self {
        self.items.push(item);
        self
    }
    /// Selects the highlighted row by index.
    pub fn active(mut self, index: usize) -> Self {
        self.active = index;
        self
    }
    /// Optional pinned footer with a title and a secondary line. Declare only when needed:
    /// without it the sidebar bottom stays continuous glass (no separator, no band, no text).
    pub fn footer(mut self, title: impl Into<String>, subtitle: impl Into<String>) -> Self {
        self.footer = Some((title.into(), Some(subtitle.into())));
        self
    }
    /// Optional title-only footer variant of [`SidebarSpec::footer`].
    pub fn footer_title(mut self, title: impl Into<String>) -> Self {
        self.footer = Some((title.into(), None));
        self
    }
    /// Starts collapsed (`true`) or expanded (`false`).
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }
}

/// Builds the standard window shell: a docked, full-height sidebar + window chrome on the
/// left and `detail` (any declarative tree) filling the remaining width on the right.
pub fn window_shell(sidebar: SidebarSpec, detail: Element) -> Element {
    let mut e = Element::new(ElementKind::WindowShell(sidebar));
    e.children = vec![detail];
    e
}

// ------------------------------------------------------------------ pure geometry

/// Chrome metrics for a shell occupying `shell` (window origin + size).
pub fn shell_chrome_metrics(shell: Rect, sidebar_width: f32, fraction: f32) -> ChromeMetrics {
    let header = Rect::new(
        shell.x,
        shell.y,
        shell.w.max(0.0),
        SHELL_HEADER_HEIGHT_DP,
    );
    ChromeMetrics::for_header(header, sidebar_width, fraction)
}

/// Traffic-light bead rects (red / yellow / green) for the shell.
pub fn traffic_light_rects(shell: Rect, sidebar_width: f32, fraction: f32) -> [Rect; 3] {
    shell_chrome_metrics(shell, sidebar_width, fraction).traffic_lights()
}

/// Sidebar toggle capsule rect: glides between the traffic lights (collapsed) and the
/// sidebar's top-right corner (expanded) as `fraction` goes `0.0 → 1.0`.
pub fn sidebar_toggle_rect(shell: Rect, sidebar_width: f32, fraction: f32) -> Rect {
    shell_chrome_metrics(shell, sidebar_width, fraction).sidebar_toggle()
}

/// Expanded hit target covering all three traffic-light beads.
pub fn traffic_group_rect(shell: Rect, sidebar_width: f32, fraction: f32) -> Rect {
    shell_chrome_metrics(shell, sidebar_width, fraction).traffic_group()
}

/// Which traffic light (0 red / 1 yellow / 2 green) is under `(x, y)`, if any. Beads are
/// hit in equal vertical columns (23dp pitch) clipped to the group box.
pub fn traffic_light_at(shell: Rect, sidebar_width: f32, fraction: f32, x: f32, y: f32) -> Option<usize> {
    let m = shell_chrome_metrics(shell, sidebar_width, fraction);
    let group = m.traffic_group();
    if !rect_has(group, x, y) {
        return None;
    }
    let lights = m.traffic_lights();
    let pitch = m.traffic_pitch.max(1.0);
    let mut best: Option<(usize, f32)> = None;
    for (i, r) in lights.iter().enumerate() {
        let d = (x - r.center_x()).abs();
        if d <= pitch * 0.5 && best.map(|(_, bd)| d < bd).unwrap_or(true) {
            best = Some((i, d));
        }
    }
    best.map(|(i, _)| i)
}

/// Docked sidebar rect for the current animated width `split` (left edge, full height).
pub fn shell_sidebar_rect(shell: Rect, split: f32) -> Rect {
    Rect::new(shell.x, shell.y, split.clamp(0.0, shell.w.max(0.0)), shell.h.max(0.0))
}

/// Detail rect: everything right of the docked sidebar.
pub fn shell_detail_rect(shell: Rect, split: f32) -> Rect {
    let sb = shell_sidebar_rect(shell, split);
    let x = sb.right().min(shell.x + shell.w.max(0.0));
    Rect::new(
        x,
        shell.y,
        (shell.x + shell.w.max(0.0) - x).max(0.0),
        shell.h.max(0.0),
    )
}

fn rect_has(r: Rect, x: f32, y: f32) -> bool {
    r.w > 0.0 && r.h > 0.0 && x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h
}

/// `GlassSidebar` navigation rows derived from `spec` (primary label + optional tag column).
pub fn shell_nav_items(spec: &SidebarSpec) -> Vec<SidebarNavItem<'_>> {
    spec.items
        .iter()
        .map(|it| SidebarNavItem {
            icon: it.icon,
            label: it.label.as_str(),
            label_en: it.tag.as_deref().unwrap_or(""),
        })
        .collect()
}

/// `SidebarOptions` for `spec` with the given surface / hover / selection pill / scroll.
pub fn shell_sidebar_options<'a>(
    spec: &'a SidebarSpec,
    nav: &'a [SidebarNavItem<'a>],
    surface: SidebarSurface,
    hovered: Option<usize>,
    pill: (f32, f32),
    scroll_y: f32,
) -> SidebarOptions<'a> {
    let mut o = SidebarOptions::new(spec.brand.as_str(), nav)
        .active(spec.active)
        .hovered(hovered)
        .selection_pill(pill.0, pill.1)
        .scroll(scroll_y)
        .surface(surface);
    if let Some((key, w, h, pixels)) = &spec.brand_image {
        o = o.brand_image(glass_ui::SidebarBrandImage {
            key: key.as_str(),
            width: *w,
            height: *h,
            pixels: pixels.as_ref(),
        });
    }
    if let Some(t) = spec.section_title.as_deref() {
        o = o.section_title(t);
    }
    if let Some((title, sub)) = &spec.footer {
        o = o.footer(SidebarFooter {
            title: title.as_str(),
            subtitle: sub.as_deref(),
        });
    }
    o
}

/// Sidebar geometry (rows, footer, scroll range) for `panel` — pure, no drawing.
pub fn shell_sidebar_layout(spec: &SidebarSpec, panel: Rect) -> SidebarLayout {
    let nav = shell_nav_items(spec);
    let options = shell_sidebar_options(spec, &nav, SidebarSurface::Solid, None, (0.0, 0.0), 0.0);
    sidebar_layout(panel, &options)
}

/// Badge capsule rect for a navigation row (`item_rect` is the unscrolled row rect).
pub fn sidebar_badge_rect(item_rect: Rect, scroll_y: f32, badge_w: f32) -> Rect {
    let w = badge_w.max(18.0);
    Rect::new(
        item_rect.right() - 8.0 - w,
        item_rect.center_y() - scroll_y - 9.0,
        w,
        18.0,
    )
}

/// Draws the docked sidebar into the **currently recording page layer** (glass-ui
/// `GlassSidebar`) and overlays the count badges. `panel` is the current (animated) sidebar
/// rect; `pill` / `scroll_y` are the animated selection pill and scroll offset.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_shell_sidebar_page(
    engine: &glass_win::GlassEngine,
    theme: &glass_core::ThemeConfig,
    is_dark: bool,
    accent: glass_core::ColorF,
    spec: &SidebarSpec,
    panel: Rect,
    hovered: Option<usize>,
    pill: (f32, f32),
    scroll_y: f32,
    surface: SidebarSurface,
    measure: &dyn crate::layout::TextMeasure,
) -> SidebarLayout {
    use glass_core::GlassSurfaceRole;
    use glass_ui::{draw_text, fill_rrect, GlassContext};
    use windows::Win32::Graphics::DirectWrite::{
        DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_CENTER,
    };

    let res = theme.resolve_role(GlassSurfaceRole::Chrome, is_dark);
    let overlay_res = theme.resolve_role(GlassSurfaceRole::Popover, is_dark);
    let ctx = GlassContext {
        theme,
        is_dark,
        accent,
        appears_active: theme.appears_active,
        reduce_transparency: theme.reduce_transparency,
        contrast: glass_core::ContrastPreference::Standard,
        glass: res,
        overlay_glass: overlay_res,
        tint: res.tint_color,
        backdrop: &engine.pool.blur_b,
        crisp_backdrop: &engine.pool.page,
        overlay_backdrop: &engine.pool.pyr_8,
    };
    let nav = shell_nav_items(spec);
    let options = shell_sidebar_options(spec, &nav, surface, hovered, pill, scroll_y);
    let layout = GlassSidebar::draw(engine, &ctx, panel, options, |_, _, _| 0.0);

    // Count badges: accent capsule + white 10dp SemiBold label, trailing the row label.
    for (i, item) in spec.items.iter().enumerate() {
        let (Some(badge), Some(row)) = (item.badge.as_deref(), layout.item_rects.get(i)) else {
            continue;
        };
        if row.y - scroll_y + row.h < panel.y || row.y - scroll_y > layout.content_viewport.bottom() {
            continue;
        }
        let m = measure.measure(&crate::layout::TextRequest {
            text: badge,
            size: 10.0,
            weight: glass_ui::FontWeight::SemiBold,
            wrap: false,
            max_width: 1.0e6,
        });
        let br = sidebar_badge_rect(*row, scroll_y, m.width + 10.0);
        if br.x < panel.x || br.right() > panel.x + panel.w {
            continue;
        }
        fill_rrect(engine, br, 9.0, accent);
        draw_text(
            engine,
            badge,
            br,
            10.0,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            glass_core::ColorF::WHITE,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
    layout
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> SidebarSpec {
        SidebarSpec::new("GlassUI")
            .section_title("导航")
            .item(SidebarItem::new(Icon::Check, "任务清单").badge(3))
            .item(SidebarItem::new(Icon::Gear, "偏好"))
    }

    #[test]
    fn sidebar_and_detail_rects_split_the_shell() {
        let shell = Rect::new(0.0, 0.0, 1000.0, 700.0);
        let sb = shell_sidebar_rect(shell, 232.0);
        assert_eq!(sb, Rect::new(0.0, 0.0, 232.0, 700.0));
        let detail = shell_detail_rect(shell, 232.0);
        assert_eq!(detail, Rect::new(232.0, 0.0, 768.0, 700.0));
        // Collapsed: sidebar width 0, detail fills the window from x = 0.
        assert_eq!(shell_sidebar_rect(shell, 0.0), Rect::new(0.0, 0.0, 0.0, 700.0));
        assert_eq!(shell_detail_rect(shell, 0.0), Rect::new(0.0, 0.0, 1000.0, 700.0));
    }

    #[test]
    fn chrome_geometry_matches_glass_core_chrome_metrics() {
        let shell = Rect::new(0.0, 0.0, 1000.0, 700.0);
        let lights = traffic_light_rects(shell, 232.0, 1.0);
        assert_eq!(lights[0], Rect::new(16.0, 19.0, 14.0, 14.0));
        assert_eq!(lights[2].right(), 76.0);
        assert_eq!(sidebar_toggle_rect(shell, 232.0, 1.0), Rect::new(184.0, 9.0, 34.0, 34.0));
        assert_eq!(sidebar_toggle_rect(shell, 232.0, 0.0), Rect::new(90.0, 9.0, 34.0, 34.0));
        // Half-way fraction glides linearly.
        let half = sidebar_toggle_rect(shell, 232.0, 0.5);
        assert!((half.x - 137.0).abs() < 0.01);
    }

    #[test]
    fn traffic_hit_columns_cover_all_three_beads() {
        let shell = Rect::new(0.0, 0.0, 1000.0, 700.0);
        assert_eq!(traffic_light_at(shell, 232.0, 1.0, 23.0, 26.0), Some(0));
        assert_eq!(traffic_light_at(shell, 232.0, 1.0, 46.0, 26.0), Some(1));
        assert_eq!(traffic_light_at(shell, 232.0, 1.0, 69.0, 26.0), Some(2));
        assert_eq!(traffic_light_at(shell, 232.0, 1.0, 100.0, 26.0), None);
        assert_eq!(traffic_light_at(shell, 232.0, 1.0, 23.0, 60.0), None);
    }

    #[test]
    fn sidebar_layout_rows_and_footer_follow_spec() {
        let s = spec();
        let panel = Rect::new(0.0, 0.0, 232.0, 700.0);
        let l = shell_sidebar_layout(&s, panel);
        assert_eq!(l.item_rects.len(), 2);
        assert_eq!(l.item_rects[0], Rect::new(12.0, 108.0, 208.0, 36.0));
        assert_eq!(l.item_rects[1].y, 148.0);
        // Footer is opt-in: the default spec declares none → no footer rect, full-height viewport.
        assert_eq!(s.footer, None);
        assert!(l.footer_rect.is_none());
        assert_eq!(l.content_viewport.h, 700.0);
        // Declaring one still reserves the pinned footer height (hairline + copy, no colour band).
        let with_footer = spec().footer("版本 1.0", "Ctrl+B 折叠侧栏");
        let l = shell_sidebar_layout(&with_footer, panel);
        let footer = l.footer_rect.unwrap();
        assert_eq!(footer.y, 700.0 - glass_ui::sidebar::SIDEBAR_FOOTER_HEIGHT_DP);
        assert_eq!(l.content_viewport.h, 700.0 - glass_ui::sidebar::SIDEBAR_FOOTER_HEIGHT_DP);
    }

    #[test]
    fn badge_rect_trails_the_row_and_follows_scroll() {
        let row = Rect::new(12.0, 108.0, 208.0, 36.0);
        let b = sidebar_badge_rect(row, 0.0, 26.0);
        assert_eq!(b, Rect::new(12.0 + 208.0 - 8.0 - 26.0, 108.0 + 18.0 - 9.0, 26.0, 18.0));
        let scrolled = sidebar_badge_rect(row, 40.0, 26.0);
        assert_eq!(scrolled.y, b.y - 40.0);
    }
}
