//! Overlay Liquid Glass components (`GlassToast`, `GlassContextMenu`, `GlassCommandPalette`).

use glass_core::{ColorF, GlassSurfaceRole, Rect, ThemeConfig};
use glass_win::GlassEngine;
use windows::core::HSTRING;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
    D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_WORD_WRAPPING_NO_WRAP,
};

use crate::primitives::{
    concentric_radius, draw_icon, draw_text, fill_rect, fill_rrect, raw_brush, raw_draw_text,
    raw_fill_rect, raw_fill_rrect, scale_about_center, GlassContext, Icon, SELECTION_BLOCK_ALPHA,
};

pub struct GlassToast;

impl GlassToast {
    /// Default toast: accent Sparkle glyph, message in `x + 36 .. w - 82`, optional action
    /// pill at `action_rect` (pass an empty label / zero rect for no action).
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        base_rect: Rect,
        action_rect: Rect,
        message: &str,
        action_label: &str,
        anim_progress: f32,
    ) {
        let message_rect = Rect::new(
            base_rect.x + 36.0,
            base_rect.y,
            (base_rect.w - 118.0).max(0.0),
            base_rect.h,
        );
        Self::draw_with(
            engine,
            ctx,
            base_rect,
            message_rect,
            action_rect,
            message,
            action_label,
            anim_progress,
            Some((Icon::Sparkle, ctx.accent)),
        );
    }

    /// Custom-layout toast: caller-chosen leading glyph (or none) and explicit message /
    /// action rects. Same glass surface, slide-in + opacity animation and action pill as
    /// [`GlassToast::draw`].
    #[allow(clippy::too_many_arguments)]
    pub fn draw_with(
        engine: &GlassEngine,
        ctx: &GlassContext,
        base_rect: Rect,
        message_rect: Rect,
        action_rect: Rect,
        message: &str,
        action_label: &str,
        anim_progress: f32,
        leading_icon: Option<(Icon, ColorF)>,
    ) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return;
        }
        let ctx = &ctx.overlay(engine, GlassSurfaceRole::Toast);
        let y_off = (1.0 - p) * 14.0;
        let r = Rect::new(base_rect.x, base_rect.y + y_off, base_rect.w, base_rect.h);
        let msg_r = Rect::new(
            message_rect.x,
            message_rect.y + y_off,
            message_rect.w,
            message_rect.h,
        );
        let act_r = Rect::new(
            action_rect.x,
            action_rect.y + y_off,
            action_rect.w,
            action_rect.h,
        );

        let toast_glass = ctx
            .theme
            .resolve_role_with_reduce(glass_core::GlassSurfaceRole::Toast, ctx.is_dark, ctx.reduce_transparency);
        let toast_rad = ctx
            .theme
            .corner_radius_for(glass_core::GlassSurfaceRole::Toast)
            .min(r.h * 0.5)
            .max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            r,
            toast_rad,
            &toast_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        if let Some((icon, color)) = leading_icon {
            if let Ok(ib) = engine.brush(color) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    icon,
                    r.x + 20.0,
                    r.center_y(),
                    14.0,
                    1.8,
                    &ib,
                );
            }
        }
        draw_text(
            engine,
            message,
            msg_r,
            11.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        if !action_label.is_empty() {
            fill_rrect(engine, act_r, 14.0, ctx.accent.with_alpha(0.14));
            draw_text(
                engine,
                action_label,
                act_r,
                11.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.accent,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ContextMenuItem<'a> {
    pub icon: Icon,
    pub label: &'a str,
    pub shortcut: &'a str,
    pub destructive: bool,
    pub divider_before: bool,
}

/// Extended menu item supporting checkmarks, disabled state, and cascading submenus.
#[derive(Debug, Clone, Copy)]
pub struct RichMenuItem<'a> {
    pub icon: Icon,
    pub label: &'a str,
    pub shortcut: &'a str,
    pub checked: bool,
    pub disabled: bool,
    pub destructive: bool,
    pub divider_before: bool,
    pub submenu: &'a [RichMenuItem<'a>],
}

impl<'a> RichMenuItem<'a> {
    pub const fn item(icon: Icon, label: &'a str, shortcut: &'a str) -> Self {
        Self {
            icon,
            label,
            shortcut,
            checked: false,
            disabled: false,
            destructive: false,
            divider_before: false,
            submenu: &[],
        }
    }
    pub const fn checked(mut self, c: bool) -> Self {
        self.checked = c;
        self
    }
    pub const fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }
    pub const fn destructive(mut self, d: bool) -> Self {
        self.destructive = d;
        self
    }
    pub const fn divider_before(mut self, d: bool) -> Self {
        self.divider_before = d;
        self
    }
    pub const fn submenu(mut self, s: &'a [RichMenuItem<'a>]) -> Self {
        self.submenu = s;
        self
    }
}

/// Horizontal macOS-style top menu bar (`GlassMenuBar`) using `GlassSurfaceRole::Toolbar`.
pub struct GlassMenuBar;

impl GlassMenuBar {
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        titles: &[&str],
        active_idx: Option<usize>,
        hovered_idx: Option<usize>,
    ) -> Vec<Rect> {
        let bar_glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::Toolbar, ctx.is_dark, ctx.reduce_transparency);
        let rad = ctx.corner_radius(GlassSurfaceRole::Toolbar, rect);
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            rad,
            &bar_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        let pad = 3.0_f32;
        let mut x = rect.x + pad;
        let mut out = Vec::with_capacity(titles.len());
        for (i, title) in titles.iter().enumerate() {
            let w = (title.chars().count() as f32 * 10.5 + 22.0).clamp(44.0, 120.0);
            let tr = Rect::new(x, rect.y + pad, w, (rect.h - pad * 2.0).max(16.0));
            let inner_rad = concentric_radius(rad, pad, tr);
            out.push(tr);
            let active = active_idx == Some(i);
            let hov = hovered_idx == Some(i);
            if active || hov {
                fill_rrect(
                    engine,
                    tr,
                    inner_rad,
                    if active {
                        if ctx.is_dark {
                            ctx.accent.with_alpha(0.75)
                        } else {
                            ctx.accent.with_alpha(0.16)
                        }
                    } else {
                        ctx.subtle_fill()
                    },
                );
            }
            draw_text(
                engine,
                title,
                tr,
                11.5,
                if active {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_MEDIUM
                },
                if active {
                    if ctx.is_dark {
                        ColorF::WHITE
                    } else {
                        ctx.accent
                    }
                } else {
                    ctx.txt_primary()
                },
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            x += w + 2.0;
        }
        engine.end_d2d();
        out
    }
}

/// Cascading Liquid Glass submenu renderer (supports checkmarks, disabled rows, chevron indicators).
pub struct GlassSubmenu;

impl GlassSubmenu {
    pub fn measure(menu_w_dp: f32, items: &[RichMenuItem]) -> (f32, Vec<Rect>) {
        let mut y = 8.0;
        let mut rects = Vec::with_capacity(items.len());
        for it in items {
            if it.divider_before {
                y += 9.0;
            }
            rects.push(Rect::new(6.0, y, (menu_w_dp - 12.0).max(40.0), 30.0));
            y += 32.0;
        }
        (y + 6.0, rects)
    }

    /// Shared Direct2D renderer used by both in-window `GlassSubmenu::draw` and OS-level
    /// out-of-window `SmoothGlassPopup`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_items_raw(
        dc: &ID2D1DeviceContext,
        factory: &ID2D1Factory1,
        dwrite: &IDWriteFactory,
        m: Rect,
        items: &[RichMenuItem],
        hovered_idx: Option<usize>,
        theme: &ThemeConfig,
        is_dark: bool,
    ) -> Vec<Rect> {
        let (_, local_rects) = Self::measure(m.w, items);
        let sep = theme.separator(is_dark);
        let txt_primary = theme.text_primary(is_dark);
        let txt_secondary = theme.text_secondary(is_dark);
        let accent = theme.accent_color();
        let menu_rad = theme
            .corner_radius_for(GlassSurfaceRole::ContextMenu)
            .min(m.w.min(m.h) * 0.5)
            .max(0.0);
        let mut abs_rects = Vec::with_capacity(local_rects.len());
        for (i, it) in items.iter().enumerate() {
            if it.divider_before {
                raw_fill_rect(
                    dc,
                    Rect::new(m.x + 12.0, m.y + local_rects[i].y - 5.0, m.w - 24.0, 1.0),
                    sep,
                );
            }
            let row = Rect::new(
                m.x + local_rects[i].x,
                m.y + local_rects[i].y,
                local_rects[i].w,
                local_rects[i].h,
            );
            abs_rects.push(row);
            let hov = !it.disabled && hovered_idx == Some(i);
            if hov {
                let sel_rad = concentric_radius(menu_rad, 6.0, row);
                raw_fill_rrect(dc, row, sel_rad, accent.with_alpha(SELECTION_BLOCK_ALPHA));
            }
            let fg = if it.disabled {
                txt_secondary.with_alpha(0.45)
            } else if hov {
                ColorF::WHITE
            } else if it.destructive {
                ColorF::from_hex(0xEF4444)
            } else {
                txt_primary
            };
            if it.checked {
                if let Some(b) = raw_brush(dc, if hov { ColorF::WHITE } else { accent }) {
                    draw_icon(
                        dc,
                        factory,
                        Icon::Check,
                        row.x + 12.0,
                        row.center_y(),
                        11.0,
                        2.0,
                        &b,
                    );
                }
            }
            if let Some(b) = raw_brush(dc, fg) {
                draw_icon(
                    dc,
                    factory,
                    it.icon,
                    row.x + 28.0,
                    row.center_y(),
                    13.0,
                    1.65,
                    &b,
                );
            }
            raw_draw_text(
                dc,
                dwrite,
                it.label,
                Rect::new(row.x + 44.0, row.y, (row.w - 86.0).max(20.0), row.h),
                11.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            );
            if !it.submenu.is_empty() {
                if let Some(b) = raw_brush(dc, if hov { ColorF::WHITE } else { txt_secondary }) {
                    draw_icon(
                        dc,
                        factory,
                        Icon::ChevronRight,
                        row.right() - 12.0,
                        row.center_y(),
                        10.0,
                        1.7,
                        &b,
                    );
                }
            } else if !it.shortcut.is_empty() {
                raw_draw_text(
                    dc,
                    dwrite,
                    it.shortcut,
                    Rect::new(row.right() - 56.0, row.y, 48.0, row.h),
                    9.5,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    if hov {
                        ColorF::rgba(1.0, 1.0, 1.0, 0.85)
                    } else {
                        txt_secondary
                    },
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                );
            }
        }
        abs_rects
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        origin: (f32, f32),
        width: f32,
        items: &[RichMenuItem],
        hovered_idx: Option<usize>,
        anim_progress: f32,
    ) -> (Rect, Vec<Rect>) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 || items.is_empty() {
            return (Rect::default(), Vec::new());
        }
        let ctx = &ctx.overlay(engine, GlassSurfaceRole::ContextMenu);
        let (h, _) = Self::measure(width, items);
        let base = Rect::new(origin.0, origin.1 + (1.0 - p) * -4.0, width, h);
        let m = scale_about_center(base, 0.96 + 0.04 * p);
        let menu_glass = ctx
            .theme
            .resolve_role_with_reduce(GlassSurfaceRole::ContextMenu, ctx.is_dark, ctx.reduce_transparency);
        let menu_rad = ctx.corner_radius(GlassSurfaceRole::ContextMenu, m);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            m,
            menu_rad,
            &menu_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        let abs_rects = Self::draw_items_raw(
            &engine.d2d_dc,
            &engine.d2d_factory,
            &engine.dwrite,
            m,
            items,
            hovered_idx,
            ctx.theme,
            ctx.is_dark,
        );
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        (base, abs_rects)
    }
}

pub struct GlassContextMenu;

impl GlassContextMenu {
    /// Computes `(menu_height_dp, menu_local_item_rects_dp)` shared by both in-window
    /// and out-of-window OS-level floating Liquid Glass context menus.
    pub fn measure(menu_w_dp: f32, items: &[ContextMenuItem]) -> (f32, Vec<Rect>) {
        let mut y = 10.0;
        let mut rects = Vec::with_capacity(items.len());
        for item in items {
            if item.divider_before {
                y += 10.0;
            }
            rects.push(Rect::new(8.0, y, (menu_w_dp - 16.0).max(40.0), 36.0));
            y += 40.0;
        }
        (y + 6.0, rects)
    }

    /// Renders menu items onto an arbitrary Direct2D context (used by `SmoothGlassPopup`
    /// so out-of-window OS-level popups share 100% identical visuals with in-window menus).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_items_raw(
        dc: &ID2D1DeviceContext,
        factory: &ID2D1Factory1,
        dwrite: &IDWriteFactory,
        m: Rect,
        items: &[ContextMenuItem],
        hovered_idx: Option<usize>,
        theme: &ThemeConfig,
        is_dark: bool,
    ) {
        let sep = theme.separator(is_dark);
        let txt_primary = theme.text_primary(is_dark);
        let txt_secondary = theme.text_secondary(is_dark);
        let destructive_col = ColorF::from_hex(0xEF4444);
        let sel_fill = theme.accent_color().with_alpha(SELECTION_BLOCK_ALPHA);
        let family = HSTRING::from("Microsoft YaHei UI");
        let locale = HSTRING::from("zh-CN");

        let mk_brush = |c: ColorF| unsafe {
            dc.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: c.r,
                    g: c.g,
                    b: c.b,
                    a: c.a,
                },
                None,
            )
            .ok()
        };
        let mk_fmt = |size: f32, weight| unsafe {
            dwrite
                .CreateTextFormat(
                    &family,
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    &locale,
                )
                .ok()
        };

        let label_fmt = mk_fmt(12.0, DWRITE_FONT_WEIGHT_MEDIUM);
        let shortcut_fmt = mk_fmt(10.0, DWRITE_FONT_WEIGHT_NORMAL);

        let mut y = m.y + 10.0;
        for (i, item) in items.iter().enumerate() {
            if item.divider_before {
                if let Some(sb) = mk_brush(sep) {
                    unsafe {
                        dc.FillRectangle(
                            &D2D_RECT_F {
                                left: m.x + 14.0,
                                top: y + 3.0,
                                right: m.right() - 14.0,
                                bottom: y + 4.0,
                            },
                            &sb,
                        );
                    }
                }
                y += 10.0;
            }
            let row = Rect::new(m.x + 8.0, y, m.w - 16.0, 36.0);
            let hovered = hovered_idx == Some(i);
            if hovered {
                let sel_rad = (theme.corner_radius_for(GlassSurfaceRole::ContextMenu) - 8.0)
                    .clamp(0.0, row.h * 0.5);
                if let Some(hb) = mk_brush(sel_fill) {
                    unsafe {
                        dc.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: D2D_RECT_F {
                                    left: row.x,
                                    top: row.y,
                                    right: row.right(),
                                    bottom: row.bottom(),
                                },
                                radiusX: sel_rad,
                                radiusY: sel_rad,
                            },
                            &hb,
                        );
                    }
                }
            }
            let fg = if hovered {
                ColorF::WHITE
            } else if item.destructive {
                destructive_col
            } else {
                txt_primary
            };
            if let Some(b) = mk_brush(fg) {
                draw_icon(
                    dc,
                    factory,
                    item.icon,
                    row.x + 18.0,
                    row.center_y(),
                    14.5,
                    1.65,
                    &b,
                );
                if let Some(fmt) = label_fmt.as_ref() {
                    let ws = HSTRING::from(item.label);
                    unsafe {
                        let _ = fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                        let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                        let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                        dc.DrawText(
                            &ws,
                            fmt,
                            &D2D_RECT_F {
                                left: row.x + 36.0,
                                top: row.y,
                                right: row.right() - 52.0,
                                bottom: row.bottom(),
                            },
                            &b,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    }
                }
            }
            let shortcut_col = if hovered {
                ColorF::rgba(1.0, 1.0, 1.0, 0.85)
            } else {
                txt_secondary
            };
            if let (Some(sb), Some(fmt)) = (mk_brush(shortcut_col), shortcut_fmt.as_ref()) {
                let ws = HSTRING::from(item.shortcut);
                unsafe {
                    let _ = fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_TRAILING);
                    let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                    dc.DrawText(
                        &ws,
                        fmt,
                        &D2D_RECT_F {
                            left: row.right() - 56.0,
                            top: row.y,
                            right: row.right() - 10.0,
                            bottom: row.bottom(),
                        },
                        &sb,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
            }
            y += 40.0;
        }
    }

    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        base_rect: Rect,
        items: &[ContextMenuItem],
        hovered_idx: Option<usize>,
        anim_progress: f32,
    ) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return;
        }
        let ctx = &ctx.overlay(engine, GlassSurfaceRole::ContextMenu);
        // Authentic SwiftUI 27 macOS menu transition: fade cleanly from 0 -> 1 together with items,
        // subtle top-anchored settle (0.96 -> 1.0, -4 dp -> 0). Zero 35% box pop or 45% item snap!
        let s = 0.96 + 0.04 * p;
        let m = Rect::new(
            base_rect.x,
            base_rect.y + (1.0 - p) * -4.0,
            base_rect.w * s,
            base_rect.h * s,
        );
        let menu_glass = ctx
            .theme
            .resolve_role_with_reduce(glass_core::GlassSurfaceRole::ContextMenu, ctx.is_dark, ctx.reduce_transparency);
        let menu_rad = ctx
            .theme
            .corner_radius_for(glass_core::GlassSurfaceRole::ContextMenu)
            .max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            m,
            menu_rad,
            &menu_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        Self::draw_items_raw(
            &engine.d2d_dc,
            &engine.d2d_factory,
            &engine.dwrite,
            m,
            items,
            hovered_idx,
            ctx.theme,
            ctx.is_dark,
        );
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CommandEntry<'a> {
    pub icon: Icon,
    pub label: &'a str,
    pub hint: &'a str,
}

pub struct GlassCommandPalette;

impl GlassCommandPalette {
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        win_w: f32,
        win_h: f32,
        base_rect: Rect,
        placeholder: &str,
        entries: &[CommandEntry],
        selected_idx: usize,
        anim_progress: f32,
    ) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return;
        }
        let ctx = &ctx.overlay(engine, GlassSurfaceRole::Popover);
        engine.begin_d2d(None, None);
        fill_rect(
            engine,
            Rect::new(0.0, 0.0, win_w, win_h),
            ColorF::rgba(0.0, 0.0, 0.0, (if ctx.is_dark { 0.34 } else { 0.14 }) * p),
        );
        engine.end_d2d();

        let shifted = Rect::new(
            base_rect.x,
            base_rect.y + (1.0 - p) * -6.0,
            base_rect.w,
            base_rect.h,
        );
        let pr = scale_about_center(shifted, 0.97 + 0.03 * p);
        let pop_glass = ctx
            .theme
            .resolve_role_with_reduce(glass_core::GlassSurfaceRole::Popover, ctx.is_dark, ctx.reduce_transparency);
        let pop_rad = ctx
            .theme
            .corner_radius_for(glass_core::GlassSurfaceRole::Popover)
            .max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            pr,
            pop_rad,
            &pop_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);

        if let Ok(ab) = engine.brush(ctx.accent) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::Search,
                pr.x + 28.0,
                pr.y + 28.0,
                17.0,
                2.0,
                &ab,
            );
        }
        draw_text(
            engine,
            placeholder,
            Rect::new(pr.x + 48.0, pr.y + 10.0, pr.w - 110.0, 36.0),
            14.0,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            "ESC",
            Rect::new(pr.right() - 56.0, pr.y + 16.0, 40.0, 24.0),
            10.0,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        fill_rect(
            engine,
            Rect::new(pr.x + 14.0, pr.y + 52.0, pr.w - 28.0, 1.0),
            ctx.separator(),
        );

        for (i, entry) in entries.iter().enumerate() {
            let row = Rect::new(
                pr.x + 12.0,
                pr.y + 58.0 + i as f32 * 44.0,
                pr.w - 24.0,
                38.0,
            );
            let sel = selected_idx == i;
            if sel {
                let (fill, rad) = ctx.selection_block(GlassSurfaceRole::Popover, row, 12.0);
                fill_rrect(engine, row, rad, fill);
            }
            let fg = if sel {
                ColorF::WHITE
            } else {
                ctx.txt_primary()
            };
            if let Ok(b) = engine.brush(fg) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    entry.icon,
                    row.x + 20.0,
                    row.center_y(),
                    15.0,
                    1.8,
                    &b,
                );
            }
            draw_text(
                engine,
                entry.label,
                Rect::new(row.x + 42.0, row.y, row.w - 110.0, row.h),
                12.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            draw_text(
                engine,
                entry.hint,
                Rect::new(row.right() - 72.0, row.y, 60.0, row.h),
                10.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                if sel {
                    ColorF::rgba(1.0, 1.0, 1.0, 0.85)
                } else {
                    ctx.txt_secondary()
                },
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
    }
}
