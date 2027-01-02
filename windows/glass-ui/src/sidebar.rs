//! Reusable docked sidebar host with caller-provided content.
//!
//! `GlassSidebar` owns the visual shell (opaque background or liquid veil, separator,
//! scrolling brand/section/navigation rows, optional pinned footer copy, scroll clip) while
//! all copy and extra content come from the caller. `DockedSidebar` is only a compatibility alias.
//!
//! The footer is opt-in: `SidebarOptions::footer` defaults to `None`, in which case the
//! scrolling content uses the full panel height and nothing is reserved or painted at the
//! bottom. Declaring a footer only reserves `SIDEBAR_FOOTER_HEIGHT_DP` for pinned copy (hairline
//! + text on the existing sidebar surface); it never paints a separate opaque band.

use glass_core::{ColorF, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::chrome::SidebarNavItem;
use crate::primitives::{
    d2d_rect, draw_icon, draw_text, fill_rect, fill_rrect, GlassContext, Icon,
};

/// Height reserved for the pinned footer **only when `SidebarOptions::footer` is declared**.
/// An undeclared footer (the default, `None`) reserves no height at all.
pub const SIDEBAR_FOOTER_HEIGHT_DP: f32 = 68.0;
/// Base y of the first primary navigation row (brand and section label scroll above it).
pub const SIDEBAR_FIRST_ITEM_Y_DP: f32 = 108.0;
pub const SIDEBAR_ITEM_HEIGHT_DP: f32 = 36.0;
pub const SIDEBAR_ITEM_PITCH_DP: f32 = 40.0;

/// Below this row width the English tag column is hidden so the primary label keeps the
/// full remaining width instead of being squeezed by a fixed tag column.
const SIDEBAR_TAG_MIN_ROW_W: f32 = 170.0;
/// Horizontal offset of a navigation label from the row's left edge (icon column + gap).
const SIDEBAR_LABEL_OFFSET: f32 = 36.0;
/// Minimum gap between the primary label column and the English tag column.
const SIDEBAR_TAG_GAP: f32 = 8.0;

/// Splits a navigation row's width into `(main_label_w, Some(english_tag_w))`.
///
/// The English tag column is `(row_w * 0.30).clamp(44.0, 72.0)` and the primary label gets
/// `(row_w - 36.0 - en_w - 8.0).max(24.0)`. Rows narrower than `170.0` hide the English tag
/// (`None`) and give the primary label `(row_w - 36.0).max(24.0)` so it is not squeezed.
/// Pure geometry helper; exposed so hosts can mirror the sidebar tag layout when needed.
pub fn tag_columns(row_w: f32) -> (f32, Option<f32>) {
    let row_w = if row_w.is_finite() {
        row_w.max(0.0)
    } else {
        0.0
    };
    if row_w < SIDEBAR_TAG_MIN_ROW_W {
        return ((row_w - SIDEBAR_LABEL_OFFSET).max(24.0), None);
    }
    let en_w = (row_w * 0.30).clamp(44.0, 72.0);
    let main_w = (row_w - SIDEBAR_LABEL_OFFSET - en_w - SIDEBAR_TAG_GAP).max(24.0);
    (main_w, Some(en_w))
}

/// How the page layer paints the sidebar background.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SidebarSurface {
    /// Opaque macOS-style sidebar surface (solid `#ECEEF2` / `#15161A`).
    Solid,
    /// Leave the page layer transparent so an OS-level live-liquid lens behind it is visible.
    Transparent,
    /// Fill with an explicit veil colour (normally the resolved `Sidebar` role tint).
    Veil(ColorF),
}

/// Optional pinned footer copy supplied by the host. `None` by default; declare it only
/// when the sidebar really needs bottom-anchored copy (status line, shortcut hint, version).
#[derive(Debug, Clone, Copy)]
pub struct SidebarFooter<'a> {
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
}

/// Optional premultiplied BGRA8 app icon rendered inside the sidebar brand mark instead of
/// the default `Icon::Sparkle` glyph.
#[derive(Debug, Clone, Copy)]
pub struct SidebarBrandImage<'a> {
    pub key: &'a str,
    pub width: u32,
    pub height: u32,
    pub pixels: &'a [u8],
}

/// Declarative options for the reusable sidebar shell.
#[derive(Debug, Clone, Copy)]
pub struct SidebarOptions<'a> {
    pub brand: &'a str,
    /// Optional custom app icon bitmap shown next to `brand` (replaces the default `Icon::Sparkle`).
    pub brand_image: Option<SidebarBrandImage<'a>>,
    /// Optional section label between the brand mark and the navigation rows.
    pub section_title: Option<&'a str>,
    pub items: &'a [SidebarNavItem<'a>],
    pub active_index: usize,
    pub hovered_index: Option<usize>,
    /// Scrolled selection-pill top/bottom in unscrolled sidebar coordinates.
    pub pill_top: f32,
    pub pill_bot: f32,
    pub scroll_y: f32,
    /// Optional pinned footer copy; `None` (default) reserves no height and paints nothing.
    pub footer: Option<SidebarFooter<'a>>,
    pub surface: SidebarSurface,
}

impl<'a> SidebarOptions<'a> {
    pub const fn new(brand: &'a str, items: &'a [SidebarNavItem<'a>]) -> Self {
        Self {
            brand,
            brand_image: None,
            section_title: None,
            items,
            active_index: 0,
            hovered_index: None,
            pill_top: 0.0,
            pill_bot: 0.0,
            scroll_y: 0.0,
            footer: None,
            surface: SidebarSurface::Solid,
        }
    }

    pub const fn brand_image(mut self, image: SidebarBrandImage<'a>) -> Self {
        self.brand_image = Some(image);
        self
    }

    pub const fn section_title(mut self, title: &'a str) -> Self {
        self.section_title = Some(title);
        self
    }

    pub const fn active(mut self, index: usize) -> Self {
        self.active_index = index;
        self
    }

    pub const fn hovered(mut self, index: Option<usize>) -> Self {
        self.hovered_index = index;
        self
    }

    pub const fn selection_pill(mut self, top: f32, bottom: f32) -> Self {
        self.pill_top = top;
        self.pill_bot = bottom;
        self
    }

    pub const fn scroll(mut self, scroll_y: f32) -> Self {
        self.scroll_y = scroll_y;
        self
    }

    /// Opts into a pinned footer (hairline + copy on the sidebar surface, `SIDEBAR_FOOTER_HEIGHT_DP`
    /// reserved at the bottom). Never paints a background band; leave undeclared unless needed.
    pub const fn footer(mut self, footer: SidebarFooter<'a>) -> Self {
        self.footer = Some(footer);
        self
    }

    pub const fn surface(mut self, surface: SidebarSurface) -> Self {
        self.surface = surface;
        self
    }
}

/// Content coordinates handed to the caller's extra-content closure.
#[derive(Debug, Clone, Copy)]
pub struct SidebarContentArea {
    /// Scrollable viewport in screen coordinates; D2D clipping is already active when the
    /// closure runs, and the semantic clip excludes the pinned footer.
    pub viewport: Rect,
    /// Top-left y where extra content should begin (already scrolled).
    pub content_y: f32,
    pub scroll_y: f32,
}

/// Geometry returned by [`GlassSidebar::draw`]. Primary item rects are unscrolled so hosts
/// can hit-test with `rect.y - scroll_y`.
#[derive(Debug, Clone)]
pub struct SidebarLayout {
    pub panel: Rect,
    pub brand_rect: Rect,
    pub section_title_rect: Option<Rect>,
    pub item_rects: Vec<Rect>,
    /// Viewport above the footer in embedded (unscrolled) coordinates.
    pub content_viewport: Rect,
    /// `Some` only when a footer was declared; `None` means the content viewport is full height.
    pub footer_rect: Option<Rect>,
    pub total_content_height: f32,
    pub max_scroll: f32,
}

/// Computes the unscrolled layout without drawing (useful for hit-testing before first paint).
pub fn sidebar_layout(panel: Rect, options: &SidebarOptions<'_>) -> SidebarLayout {
    let footer_h = if options.footer.is_some() {
        SIDEBAR_FOOTER_HEIGHT_DP.min(panel.h * 0.35)
    } else {
        0.0
    };
    let viewport = Rect::new(
        panel.x,
        panel.y,
        (panel.w - 1.0).max(0.0),
        (panel.h - footer_h).max(0.0),
    );
    let extra_top = sidebar_extra_content_top(options.items.len());
    let total_content_height = (extra_top + 12.0).max(viewport.h);
    let footer_rect = if footer_h > 0.0 {
        Some(Rect::new(
            panel.x,
            panel.y + panel.h - footer_h,
            (panel.w - 1.0).max(0.0),
            footer_h,
        ))
    } else {
        None
    };
    let item_rects = (0..options.items.len())
        .map(|i| {
            Rect::new(
                panel.x + 12.0,
                panel.y + SIDEBAR_FIRST_ITEM_Y_DP + i as f32 * SIDEBAR_ITEM_PITCH_DP,
                (panel.w - 24.0).max(0.0),
                SIDEBAR_ITEM_HEIGHT_DP,
            )
        })
        .collect();
    SidebarLayout {
        panel,
        brand_rect: Rect::new(panel.x + 16.0, panel.y + 56.0, 24.0, 24.0),
        section_title_rect: options.section_title.map(|_| {
            Rect::new(
                panel.x + 18.0,
                panel.y + 88.0,
                (panel.w - 36.0).max(0.0),
                16.0,
            )
        }),
        item_rects,
        content_viewport: viewport,
        footer_rect,
        total_content_height,
        max_scroll: (total_content_height - viewport.h).max(0.0),
    }
}

/// Unscrolled y at which caller-provided extra content begins for the given primary items.
pub fn sidebar_extra_content_top(item_count: usize) -> f32 {
    if item_count == 0 {
        SIDEBAR_FIRST_ITEM_Y_DP + 20.0
    } else {
        SIDEBAR_FIRST_ITEM_Y_DP
            + SIDEBAR_ITEM_HEIGHT_DP
            + (item_count - 1) as f32 * SIDEBAR_ITEM_PITCH_DP
            + 20.0
    }
}

pub struct GlassSidebar;

impl GlassSidebar {
    /// Draws the reusable sidebar into the **currently recording page layer**.
    ///
    /// The host must call this between `engine.begin_d2d(Some(&engine.pool.page), ...)` and
    /// `engine.end_d2d()` (the engine's phase guard catches violations). `extra_content` is
    /// invoked inside the library-owned scroll clip with an already-scrolled content origin;
    /// its return value is the extra unscrolled height in dp, which extends `max_scroll`.
    ///
    /// # Panics
    /// Panics if no offscreen page layer is being recorded.
    pub fn draw<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        panel: Rect,
        options: SidebarOptions<'_>,
        extra_content: F,
    ) -> SidebarLayout
    where
        F: FnOnce(&GlassEngine, &GlassContext, SidebarContentArea) -> f32,
    {
        assert!(
            engine.is_offscreen_recording(),
            "GlassSidebar::draw must run inside an offscreen page recording (engine.begin_d2d(Some(&engine.pool.page), ...)); glass controls must not be drawn here"
        );
        let mut layout = sidebar_layout(panel, &options);
        if panel.w < 20.0 {
            return layout;
        }
        let scroll_y = options.scroll_y;
        let footer_y = layout.footer_rect.map(|r| r.y - panel.y).unwrap_or(panel.h);
        let viewport_h = (panel.h - footer_y).max(0.0);

        match options.surface {
            SidebarSurface::Solid => fill_rect(engine, panel, ctx.theme.sidebar_bg(ctx.is_dark)),
            SidebarSurface::Transparent => {}
            SidebarSurface::Veil(color) => fill_rect(engine, panel, color),
        }
        fill_rect(
            engine,
            Rect::new(panel.x + panel.w - 1.0, panel.y, 1.0, panel.h),
            ctx.separator(),
        );

        // ------------------------------------------------------------------ scroll content
        let clip = d2d_rect(layout.content_viewport);
        unsafe {
            engine
                .d2d_dc
                .PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_ALIASED);
        }

        let txt_pri = ctx.txt_primary();
        let txt_sec = ctx.txt_secondary();

        // Brand mark scrolls beneath the top blur pyramid; loses accent when inactive.
        let logo = Rect::new(
            layout.brand_rect.x,
            layout.brand_rect.y - scroll_y,
            layout.brand_rect.w,
            layout.brand_rect.h,
        );
        if let Some(img) = options.brand_image {
            draw_sidebar_brand_image(engine, logo, img, if ctx.appears_active { 1.0 } else { 0.72 });
        } else {
            fill_rrect(engine, logo, 7.0, ctx.subtle_fill());
            let brand_col = if ctx.appears_active {
                ctx.accent
            } else {
                txt_sec
            };
            if let Ok(brush) = engine.brush(brand_col) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    Icon::Sparkle,
                    logo.center_x(),
                    logo.center_y(),
                    glass_core::IconScale::row_dp(),
                    1.85,
                    &brush,
                );
            }
        }
        draw_text(
            engine,
            options.brand,
            Rect::new(logo.right() + 9.0, logo.y, (panel.w - 66.0).max(0.0), 24.0),
            glass_core::TypeScale::subheadline_dp(),
            DWRITE_FONT_WEIGHT_BOLD,
            txt_pri,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );

        if let (Some(title), Some(base)) = (options.section_title, layout.section_title_rect) {
            draw_text(
                engine,
                title,
                Rect::new(base.x, base.y - scroll_y, base.w, base.h),
                glass_core::TypeScale::caption2_dp(),
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                txt_sec,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }

        let active_item = layout.item_rects.get(options.active_index).copied();
        let (pill_top, pill_bot) = if options.pill_bot > options.pill_top {
            (options.pill_top, options.pill_bot)
        } else if let Some(active) = active_item {
            (active.y, active.bottom())
        } else {
            (0.0, 0.0)
        };
        if options.pill_bot > options.pill_top || active_item.is_some() {
            let pill = Rect::new(
                panel.x + 12.0,
                pill_top - scroll_y,
                (panel.w - 24.0).max(0.0),
                (pill_bot - pill_top).max(28.0),
            );
            fill_rrect(
                engine,
                pill,
                9.0,
                if ctx.is_dark {
                    ColorF::rgba(1.0, 1.0, 1.0, 0.11)
                } else {
                    ColorF::rgba(0.0, 0.0, 0.0, 0.068)
                },
            );
        }

        for (i, item) in options.items.iter().enumerate() {
            let base = layout.item_rects[i];
            let row = Rect::new(base.x, base.y - scroll_y, base.w, base.h);
            let active = options.active_index == i;
            if !active && options.hovered_index == Some(i) {
                fill_rrect(
                    engine,
                    row,
                    9.0,
                    if ctx.is_dark {
                        ColorF::rgba(1.0, 1.0, 1.0, 0.05)
                    } else {
                        ColorF::rgba(0.0, 0.0, 0.0, 0.032)
                    },
                );
            }
            let fg = if active {
                if ctx.appears_active {
                    ctx.accent
                } else {
                    txt_pri.with_alpha(0.58)
                }
            } else {
                txt_pri
            };
            if let Ok(brush) = engine.brush(fg) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    item.icon,
                    row.x + 18.0,
                    row.center_y(),
                    glass_core::IconScale::row_dp(),
                    if active { 1.95 } else { 1.8 },
                    &brush,
                );
            }
            // Adaptive tag columns: the primary label width follows the row width and the
            // English tag is dropped on narrow rows instead of squeezing the primary label.
            let (main_w, en_w) = tag_columns(row.w);
            draw_text(
                engine,
                item.label,
                Rect::new(row.x + SIDEBAR_LABEL_OFFSET, row.y, main_w, row.h),
                glass_core::TypeScale::callout_dp(),
                if active {
                    DWRITE_FONT_WEIGHT_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                },
                if active {
                    txt_pri
                } else {
                    txt_pri.with_alpha(0.84)
                },
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            if let Some(en_w) = en_w {
                if !item.label_en.is_empty() {
                    draw_text(
                        engine,
                        item.label_en,
                        Rect::new(row.right() - en_w, row.y, en_w, row.h),
                        11.0,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        txt_sec,
                        DWRITE_TEXT_ALIGNMENT_TRAILING,
                        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                        false,
                    );
                }
            }
        }

        // Caller-provided extra content receives a scrolled origin while the clip is active.
        let extra_top_local = sidebar_extra_content_top(options.items.len());
        let area = SidebarContentArea {
            viewport: layout.content_viewport,
            content_y: panel.y + extra_top_local - scroll_y,
            scroll_y,
        };
        let extra_h = extra_content(engine, ctx, area).max(0.0);
        let total_content_h = extra_top_local + extra_h + 12.0;
        unsafe {
            engine.d2d_dc.PopAxisAlignedClip();
        }

        // -------------------------------------------------- pinned footer (opt-in text only)
        // The footer is *not* a standard opaque band: it is declared only when the host needs
        // pinned bottom copy. When declared it reserves `SIDEBAR_FOOTER_HEIGHT_DP` of height
        // (so the scrolling content stops above it) and paints a hairline + copy directly on
        // the sidebar surface — never a separate filled background strip. When undeclared the
        // footer rect is `None`, the content viewport uses the full height and nothing is drawn.
        if let Some(footer_rect) = layout.footer_rect {
            let footer_y_abs = footer_rect.y;
            fill_rect(
                engine,
                Rect::new(panel.x + 16.0, footer_y_abs, (panel.w - 32.0).max(0.0), 1.0),
                ctx.separator(),
            );
            if let Some(footer) = options.footer {
                draw_text(
                    engine,
                    footer.title,
                    Rect::new(
                        panel.x + 18.0,
                        footer_y_abs + 14.0,
                        (panel.w - 36.0).max(0.0),
                        18.0,
                    ),
                    11.0,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    txt_pri.with_alpha(0.82),
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
                if let Some(subtitle) = footer.subtitle {
                    draw_text(
                        engine,
                        subtitle,
                        Rect::new(
                            panel.x + 18.0,
                            footer_y_abs + 34.0,
                            (panel.w - 36.0).max(0.0),
                            18.0,
                        ),
                        10.5,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        txt_sec,
                        DWRITE_TEXT_ALIGNMENT_LEADING,
                        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                        false,
                    );
                }
            }
        }

        layout.total_content_height = total_content_h.max(viewport_h);
        layout.max_scroll = (total_content_h - viewport_h).max(0.0);
        layout
    }
}

/// Renders a cached premultiplied BGRA8 app icon inside `rect` with exact 6dp rounded-square
/// corners (preserves squircle/rounded-square app icons without forcing them into circles).
fn draw_sidebar_brand_image(
    engine: &GlassEngine,
    rect: Rect,
    img: SidebarBrandImage<'_>,
    alpha: f32,
) {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use windows::core::Interface;
    use windows::Win32::Graphics::Direct2D::Common::{
        D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U,
    };
    use windows::Win32::Graphics::Direct2D::{
        ID2D1Bitmap1, D2D1_BITMAP_BRUSH_PROPERTIES1, D2D1_BITMAP_OPTIONS_NONE,
        D2D1_BITMAP_PROPERTIES1, D2D1_BRUSH_PROPERTIES, D2D1_EXTEND_MODE_CLAMP,
        D2D1_INTERPOLATION_MODE_LINEAR, D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

    if img.width == 0 || img.height == 0 || rect.w <= 0.5 || rect.h <= 0.5 {
        return;
    }
    let expected = (img.width as usize)
        .saturating_mul(img.height as usize)
        .saturating_mul(4);
    if img.pixels.len() < expected || alpha <= 0.005 {
        return;
    }

    thread_local! {
        static BRAND_BMP_CACHE: RefCell<HashMap<(usize, String), ID2D1Bitmap1>> =
            RefCell::new(HashMap::new());
    }

    let dc = &engine.d2d_dc;
    let cache_key = (dc.as_raw() as usize, img.key.to_string());
    let bmp = BRAND_BMP_CACHE.with(|cache| {
        let mut map = cache.borrow_mut();
        if let Some(existing) = map.get(&cache_key) {
            return Some(existing.clone());
        }
        if map.len() > 32 {
            map.clear();
        }
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        let size = D2D_SIZE_U {
            width: img.width,
            height: img.height,
        };
        let pitch = img.width * 4;
        let created = unsafe {
            dc.CreateBitmap(size, Some(img.pixels.as_ptr() as *const _), pitch, &props)
        }
        .ok()?;
        map.insert(cache_key, created.clone());
        Some(created)
    });

    let Some(bmp) = bmp else { return };

    let sw = img.width as f32;
    let sh = img.height as f32;
    let scale = (rect.w / sw).max(rect.h / sh);
    let tx = rect.x + (rect.w - sw * scale) * 0.5;
    let ty = rect.y + (rect.h - sh * scale) * 0.5;

    let bmp_props = D2D1_BITMAP_BRUSH_PROPERTIES1 {
        extendModeX: D2D1_EXTEND_MODE_CLAMP,
        extendModeY: D2D1_EXTEND_MODE_CLAMP,
        interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
    };
    let mut brush_props = D2D1_BRUSH_PROPERTIES::default();
    brush_props.opacity = alpha.clamp(0.0, 1.0);
    brush_props.transform.M11 = scale;
    brush_props.transform.M12 = 0.0;
    brush_props.transform.M21 = 0.0;
    brush_props.transform.M22 = scale;
    brush_props.transform.M31 = tx;
    brush_props.transform.M32 = ty;

    let Ok(brush) = (unsafe { dc.CreateBitmapBrush(&bmp, Some(&bmp_props), Some(&brush_props)) })
    else {
        return;
    };
    let rad = (rect.w.min(rect.h) * 0.25).min(6.0);
    let rr = D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F {
            left: rect.x,
            top: rect.y,
            right: rect.x + rect.w,
            bottom: rect.y + rect.h,
        },
        radiusX: rad,
        radiusY: rad,
    };
    unsafe { dc.FillRoundedRectangle(&rr, &brush) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chrome::SidebarNavItem;

    const ITEMS: [SidebarNavItem<'static>; 2] = [
        SidebarNavItem {
            icon: Icon::Home,
            label: "概览",
            label_en: "Overview",
        },
        SidebarNavItem {
            icon: Icon::Lock,
            label: "设置",
            label_en: "Settings",
        },
    ];

    #[test]
    fn sidebar_layout_is_derived_from_options_not_hardcoded_copy() {
        let panel = Rect::new(0.0, 0.0, 232.0, 600.0);
        let options = SidebarOptions::new("MyApp", &ITEMS).section_title("Workspace");
        let layout = sidebar_layout(panel, &options);
        assert_eq!(layout.item_rects.len(), 2);
        assert_eq!(layout.item_rects[0], Rect::new(12.0, 108.0, 208.0, 36.0));
        assert_eq!(layout.item_rects[1].y, 148.0);
        assert!(layout.section_title_rect.is_some());
        // Footer is opt-in: undeclared (default `None`) reserves no height at all.
        assert!(layout.footer_rect.is_none());
        assert_eq!(layout.content_viewport.h, 600.0);
        let with_footer = SidebarOptions {
            footer: Some(SidebarFooter {
                title: "v1",
                subtitle: None,
            }),
            ..options
        };
        let layout = sidebar_layout(panel, &with_footer);
        let footer = layout.footer_rect.unwrap();
        assert_eq!(footer.y, 600.0 - SIDEBAR_FOOTER_HEIGHT_DP);
        assert_eq!(layout.content_viewport.h, 600.0 - SIDEBAR_FOOTER_HEIGHT_DP);
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn tag_columns_follow_row_width_on_regular_sidebars() {
        // 232 dp sidebar -> 208 dp row: English tag is 30% of the row, primary label fills the rest.
        let (main_w, en_w) = tag_columns(208.0);
        let en_w = en_w.expect("regular width keeps the English tag");
        assert!(close(en_w, 208.0 * 0.30));
        assert!(close(main_w, 208.0 - 36.0 - en_w - 8.0));
        // The two columns plus the label offset and gap exactly fill the row.
        assert!(close(36.0 + main_w + 8.0 + en_w, 208.0));
        assert!(
            main_w > 92.0_f32.min(208.0 - 44.0),
            "primary label must not be capped at the old fixed 92 dp"
        );

        // Wider rows: the English column caps at 72 dp and the primary label takes the surplus.
        let (main_w, en_w) = tag_columns(400.0);
        assert!(close(en_w.unwrap(), 72.0));
        assert!(close(main_w, 400.0 - 36.0 - 72.0 - 8.0));
    }

    #[test]
    fn tag_columns_clamp_english_width_between_44_and_72() {
        // At the hide threshold the 30% width (51 dp) is already above the 44 dp floor.
        let (main_w, en_w) = tag_columns(170.0);
        let en_w = en_w.unwrap();
        assert!(close(en_w, 51.0));
        assert!(close(main_w, 170.0 - 36.0 - 51.0 - 8.0));
        assert!(en_w >= 44.0 && en_w <= 72.0);

        // 220 dp row: 30% would be 66 dp, still below the 72 dp cap.
        let (_, en_w) = tag_columns(220.0);
        assert!(close(en_w.unwrap(), 66.0));
        // 260 dp row: 30% would be 78 dp and is capped to 72 dp.
        let (_, en_w) = tag_columns(260.0);
        assert!(close(en_w.unwrap(), 72.0));
        // The 44 dp lower clamp only applies where 30% is smaller, i.e. rows below ~146.7 dp,
        // which are all hidden by the < 170 dp rule; the clamp itself still holds.
        for row_w in [170.0, 180.0, 208.0, 240.0, 260.0, 320.0] {
            let (main_w, en_w) = tag_columns(row_w);
            let en_w = en_w.unwrap();
            assert!(
                (44.0..=72.0).contains(&en_w),
                "en_w {en_w} out of range at {row_w}"
            );
            assert!(main_w >= 24.0);
            assert!(36.0 + main_w + 8.0 + en_w <= row_w + 0.001);
        }
    }

    #[test]
    fn tag_columns_hide_english_below_170_and_free_the_primary_label() {
        // Just below the threshold the English tag disappears and the primary label expands
        // to the full remaining row width instead of being squeezed.
        let (main_w, en_w) = tag_columns(169.9);
        assert_eq!(en_w, None);
        assert!(close(main_w, 169.9 - 36.0));
        assert!(main_w > tag_columns(170.0).0);

        let (main_w, en_w) = tag_columns(120.0);
        assert_eq!(en_w, None);
        assert!(close(main_w, 84.0));

        // Even tiny / zero / invalid rows keep the documented 24 dp minimum and never panic.
        for row_w in [60.0, 36.0, 10.0, 0.0, -5.0, f32::NAN, f32::INFINITY] {
            let (main_w, en_w) = tag_columns(row_w);
            assert_eq!(en_w, None, "row_w {row_w}");
            assert!(main_w >= 24.0, "row_w {row_w} -> main_w {main_w}");
            assert!(main_w.is_finite());
        }
    }
}
