//! macOS 27 window chrome primitives:
//! - `TrafficLights`: exact 12 dp diameter, 20 dp pitch, #FF5F57 / #FEBC2E / #28C840
//! - `SidebarToggleCapsule`: unified Liquid Glass pill gliding smoothly from sidebar top-right to traffic lights
//! - `DockedSidebar`: clean opaque macOS sidebar surface (`#ECEEF2` / `#15161A`) included in `pool.page`

use glass_core::{ColorF, GlassSurfaceRole, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows_numerics::Vector2;

use crate::primitives::{
    concentric_radius, draw_icon, draw_text, fill_rect, fill_rrect, press_intensity, press_veil,
    scale_about_center, stroke_rrect, GlassContext, Icon,
};

pub struct TrafficLights;

impl TrafficLights {
    /// Pixel-accurate macOS 27 Liquid Glass traffic lights (`14 dp` diameter, `23 dp` pitch,
    /// vertical-only caustic specular rims, glowing glass marble inner bounce, bold rounded glyphs,
    /// and smoked Liquid Glass unfocused beads).
    pub fn draw(
        engine: &GlassEngine,
        rects: &[Rect; 3],
        hover_group: bool,
        appears_active: bool,
        is_dark: bool,
    ) {
        // Exact colors measured from real macOS 27 2x Retina captures:
        // (top_body, mid_body, bot_caustic, top_rim, bot_rim, inner_glow, side_edge_dark, glyph_color)
        let specs: [(ColorF, ColorF, ColorF, ColorF, ColorF, ColorF, ColorF, ColorF); 3] = [
            // Close (Red)
            (
                ColorF::from_hex(0xE76C60),
                ColorF::from_hex(0xE26156),
                ColorF::from_hex(0xDF7266),
                ColorF::from_hex(0xF5C6BB),
                ColorF::from_hex(0xFF9D94),
                ColorF::rgba(1.0, 0.72, 0.68, 0.42),
                ColorF::from_hex(0x8F2218),
                ColorF::from_hex(0x850000),
            ),
            // Minimize (Yellow)
            (
                ColorF::from_hex(0xF1B832),
                ColorF::from_hex(0xF2BC00),
                ColorF::from_hex(0xF7D054),
                ColorF::from_hex(0xF5F580),
                ColorF::from_hex(0xFFF172),
                ColorF::rgba(1.0, 0.96, 0.62, 0.48),
                ColorF::from_hex(0x9E6200),
                ColorF::from_hex(0xAA3600),
            ),
            // Zoom (Green)
            (
                ColorF::from_hex(0x6BC23F),
                ColorF::from_hex(0x55BB00),
                ColorF::from_hex(0x71C150),
                ColorF::from_hex(0xBFF59A),
                ColorF::from_hex(0x96E976),
                ColorF::rgba(0.70, 0.98, 0.60, 0.44),
                ColorF::from_hex(0x1B7200),
                ColorF::from_hex(0x005200),
            ),
        ];

        engine.begin_d2d(None, None);
        for i in 0..3 {
            let r = rects[i];
            let cx = r.center_x();
            let cy = r.center_y();
            let rad = r.w * 0.5;
            let ell = D2D1_ELLIPSE {
                point: Vector2 { X: cx, Y: cy },
                radiusX: rad,
                radiusY: rad,
            };

            if appears_active || hover_group {
                let (top_b, mid_b, bot_b, top_rim, bot_rim, inner_glow, side_dark, glyph_col) = specs[i];
                // 1) Subtle contact drop shadow beneath bead
                let sh = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy + 0.8 },
                    radiusX: rad,
                    radiusY: rad,
                };
                if let Ok(sb) = engine.brush(ColorF::rgba(0.0, 0.0, 0.0, if is_dark { 0.24 } else { 0.12 })) {
                    unsafe { engine.d2d_dc.FillEllipse(&sh, &sb) };
                }
                // 2) Vertical glass bead body gradient
                if let Some(bg) = crate::primitives::make_linear_gradient(
                    engine,
                    (cx, cy - rad),
                    (cx, cy + rad),
                    &[(0.0, top_b), (0.45, mid_b), (1.0, bot_b)],
                ) {
                    unsafe { engine.d2d_dc.FillEllipse(&ell, &bg) };
                }
                // 3) Lower inner caustic bounce highlight (gives the Liquid Glass marble depth!)
                if let Some(rg) = crate::primitives::make_radial_gradient(
                    engine,
                    (cx, cy + rad * 0.42),
                    rad * 0.72,
                    rad * 0.62,
                    &[(0.0, inner_glow), (1.0, inner_glow.with_alpha(0.0))],
                ) {
                    unsafe { engine.d2d_dc.FillEllipse(&ell, &rg) };
                }
                // 4) Soft top specular crescent (drawn on full `&ell` so it fades seamlessly with zero seam!)
                if let Some(sg) = crate::primitives::make_radial_gradient(
                    engine,
                    (cx, cy - rad * 0.60),
                    rad * 0.90,
                    rad * 0.64,
                    &[(0.0, top_rim.with_alpha(0.42)), (1.0, top_rim.with_alpha(0.0))],
                ) {
                    unsafe { engine.d2d_dc.FillEllipse(&ell, &sg) };
                }
                // 5) Pure vertical top/bottom Liquid Glass specular rim (ZERO left/right glow!)
                let rim_ell = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: rad - 0.35,
                    radiusY: rad - 0.35,
                };
                if let Some(rim_g) = crate::primitives::make_linear_gradient(
                    engine,
                    (cx, cy - rad),
                    (cx, cy + rad),
                    &[
                        (0.0, top_rim.with_alpha(0.95)),
                        (0.28, top_rim.with_alpha(0.16)),
                        (0.50, ColorF::TRANSPARENT),
                        (0.72, bot_rim.with_alpha(0.18)),
                        (1.0, bot_rim.with_alpha(0.95)),
                    ],
                ) {
                    unsafe { engine.d2d_dc.DrawEllipse(&rim_ell, &rim_g, 0.85, None) };
                }
                // 5b) Per-color crisp outer side contour: pushed outward closer to the true edge,
                // elongated vertically, thinner (0.45 dp), and sharper for authentic Liquid Glass bite!
                let side_a = if is_dark { 0.82 } else { 0.66 };
                let outer_ell = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: rad + 0.12,
                    radiusY: rad + 0.12,
                };
                if let Some(dark_g) = crate::primitives::make_linear_gradient(
                    engine,
                    (cx, cy - rad),
                    (cx, cy + rad),
                    &[
                        (0.0, side_dark.with_alpha(0.0)),
                        (0.08, side_dark.with_alpha(side_a * 0.42)),
                        (0.18, side_dark.with_alpha(side_a * 0.92)),
                        (0.50, side_dark.with_alpha(side_a)),
                        (0.82, side_dark.with_alpha(side_a * 0.92)),
                        (0.92, side_dark.with_alpha(side_a * 0.42)),
                        (1.0, side_dark.with_alpha(0.0)),
                    ],
                ) {
                    unsafe { engine.d2d_dc.DrawEllipse(&outer_ell, &dark_g, 0.45, None) };
                }
                // 6) Bold rounded hover glyphs synchronized across all 3 beads
                if hover_group {
                    if let Ok(gb) = engine.brush(glyph_col) {
                        match i {
                            0 => {
                                // Bold rounded ×
                                draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Close, cx, cy, 7.6, 1.75, &gb);
                            }
                            1 => {
                                // Bold rounded − bar (macOS 27 proportions)
                                draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Minus, cx, cy, 8.8, 1.95, &gb);
                            }
                            _ => {
                                // Bold rounded + cross (macOS 27 zoom button)
                                draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Plus, cx, cy, 8.6, 1.85, &gb);
                            }
                        }
                    }
                }
            } else {
                // Unfocused Liquid Glass smoked monochrome bead at 50% opacity:
                // Light mode deepened (#A8A8B0 -> #94949D) & dark mode lightened (#8A8A90 -> #76767C).
                let unfocused_layer = engine.push_opacity_layer(0.50);
                let (u_top, u_bot, rim_top, rim_bot) = if is_dark {
                    (
                        ColorF::from_hex(0x8A8A90),
                        ColorF::from_hex(0x76767C),
                        ColorF::rgba(1.0, 1.0, 1.0, 0.72),
                        ColorF::rgba(1.0, 1.0, 1.0, 0.56),
                    )
                } else {
                    (
                        ColorF::from_hex(0xA8A8B0),
                        ColorF::from_hex(0x94949D),
                        ColorF::rgba(1.0, 1.0, 1.0, 0.74),
                        ColorF::rgba(1.0, 1.0, 1.0, 0.55),
                    )
                };
                if let Some(ug) = crate::primitives::make_linear_gradient(
                    engine,
                    (cx, cy - rad),
                    (cx, cy + rad),
                    &[(0.0, u_top), (1.0, u_bot)],
                ) {
                    unsafe { engine.d2d_dc.FillEllipse(&ell, &ug) };
                }
                let rim_ell = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: rad - 0.5,
                    radiusY: rad - 0.5,
                };
                if let Some(rim_g) = crate::primitives::make_linear_gradient(
                    engine,
                    (cx, cy - rad),
                    (cx, cy + rad),
                    &[
                        (0.0, rim_top),
                        (0.32, rim_top.with_alpha(0.18)),
                        (0.50, ColorF::TRANSPARENT),
                        (0.68, rim_bot.with_alpha(0.18)),
                        (1.0, rim_bot),
                    ],
                ) {
                    unsafe { engine.d2d_dc.DrawEllipse(&rim_ell, &rim_g, 1.0, None) };
                }
                if !is_dark {
                    if let Ok(ob) = engine.brush(ColorF::rgba(0.0, 0.0, 0.0, 0.22)) {
                        unsafe { engine.d2d_dc.DrawEllipse(&ell, &ob, 0.75, None) };
                    }
                }
                engine.pop_opacity_layer(unfocused_layer);
            }
        }
        engine.end_d2d();
    }
}

pub struct SidebarToggleCapsule;

impl SidebarToggleCapsule {
    /// Unified header glass capsule with refined macOS 27 gray-tinted glass material.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        sidebar_open: bool,
        press_scale: f32,
    ) {
        let press_t = press_intensity(press_scale);
        let r = scale_about_center(rect, press_scale);
        let rad = ctx.corner_radius(GlassSurfaceRole::Chrome, r);
        let tint = ctx.tint.with_alpha((ctx.tint.a + 0.12 * press_t).min(1.0));
        engine.draw_glass_dp(
            ctx.backdrop,
            r,
            rad,
            &ctx.glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(tint),
        );
        engine.begin_d2d(None, None);
        if press_t > 0.01 {
            fill_rrect(engine, r, rad, press_veil(ctx.is_dark, press_t));
        }
        if !engine.apple_edge.enabled {
            let rim = if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.20)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.115)
            };
            stroke_rrect(engine, Rect::new(r.x + 0.15, r.y + 0.15, r.w - 0.3, r.h - 0.3), (rad - 0.15).max(0.0), rim, 0.55);
        }
        let fg = if sidebar_open {
            ctx.txt_primary()
        } else if ctx.appears_active {
            ctx.accent
        } else {
            ctx.txt_secondary()
        };
        if let Ok(b) = engine.brush(fg) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Columns, r.center_x(), r.center_y(), 15.0 * (1.0 - 0.08 * press_t), 1.7, &b);
        }
        engine.end_d2d();
    }
}

pub struct HistoryNavCapsule;

impl HistoryNavCapsule {
    /// Permanent SwiftUI 27 / macOS 27 Back & Forward (`< | >`) gray-tinted Liquid Glass capsule
    /// sitting on the left side of the top scroll-edge blur bar (height `34 dp`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        can_back: bool,
        can_forward: bool,
        hovered_side: Option<usize>, // Some(0) = back, Some(1) = forward
        pressed_side: Option<usize>,
        press_scale: f32,
    ) {
        let press_t = match pressed_side {
            Some(_) => press_intensity(press_scale),
            None => 0.0,
        };
        let s = match pressed_side {
            Some(_) => 1.0 + (press_scale - 1.0) * 0.65,
            None => 1.0,
        };
        let r = scale_about_center(rect, s);
        let rad = ctx.corner_radius(GlassSurfaceRole::Chrome, r);
        let tint = ctx.tint.with_alpha((ctx.tint.a + 0.10 * press_t).min(1.0));
        engine.draw_glass_dp(
            ctx.backdrop,
            r,
            rad,
            &ctx.glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(tint),
        );
        engine.begin_d2d(None, None);
        if !engine.apple_edge.enabled {
            let rim = if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.20)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.115)
            };
            stroke_rrect(engine, Rect::new(r.x + 0.15, r.y + 0.15, r.w - 0.3, r.h - 0.3), (rad - 0.15).max(0.0), rim, 0.55);
        }

        let half_w = r.w * 0.5;
        let left_r = Rect::new(r.x, r.y, half_w, r.h);
        let right_r = Rect::new(r.x + half_w, r.y, half_w, r.h);

        let left_pill = Rect::new(left_r.x + 3.0, left_r.y + 3.0, left_r.w - 4.0, left_r.h - 6.0);
        let right_pill = Rect::new(right_r.x + 1.0, right_r.y + 3.0, right_r.w - 4.0, right_r.h - 6.0);
        let pill_rad = concentric_radius(rad, 3.0, left_pill);
        if pressed_side == Some(0) && press_t > 0.01 {
            fill_rrect(engine, left_pill, pill_rad, press_veil(ctx.is_dark, press_t));
        } else if can_back && hovered_side == Some(0) {
            fill_rrect(engine, left_pill, pill_rad, ctx.subtle_fill());
        }
        if pressed_side == Some(1) && press_t > 0.01 {
            fill_rrect(engine, right_pill, pill_rad, press_veil(ctx.is_dark, press_t));
        } else if can_forward && hovered_side == Some(1) {
            fill_rrect(engine, right_pill, pill_rad, ctx.subtle_fill());
        }

        // Crisp center divider matching macOS 27 segmented navigation pill
        let div_col = if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.24)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.18)
        };
        fill_rect(engine, Rect::new(r.center_x() - 0.5, r.y + 9.0, 1.0, r.h - 18.0), div_col);

        let back_col = if can_back { ctx.txt_primary() } else { if ctx.is_dark { ColorF::rgba(0.68, 0.68, 0.70, 0.62) } else { ColorF::rgba(0.45, 0.45, 0.47, 0.55) } };
        let fwd_col = if can_forward { ctx.txt_primary() } else { if ctx.is_dark { ColorF::rgba(0.68, 0.68, 0.70, 0.62) } else { ColorF::rgba(0.45, 0.45, 0.47, 0.55) } };
        let back_sz = if pressed_side == Some(0) { 13.0 * (1.0 - 0.14 * press_t) } else { 13.0 };
        let fwd_sz = if pressed_side == Some(1) { 13.0 * (1.0 - 0.14 * press_t) } else { 13.0 };
        if let Ok(b) = engine.brush(back_col) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::ChevronLeft, left_r.center_x() + 0.5, left_r.center_y(), back_sz, 1.85, &b);
        }
        if let Ok(b) = engine.brush(fwd_col) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::ChevronRight, right_r.center_x() - 0.5, right_r.center_y(), fwd_sz, 1.85, &b);
        }
        engine.end_d2d();
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SidebarNavItem<'a> {
    pub icon: Icon,
    pub label: &'a str,
    pub label_en: &'a str,
}

pub struct DockedSidebar;

impl DockedSidebar {
    /// Renders the docked macOS-style opaque sidebar surface & scrollable nav list (part of `pool.page`).
    /// Clips scrolling items neatly above the pinned footer so the top progressive blur pyramid
    /// handles content passing beneath the traffic lights & sidebar toggle capsule.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        panel: Rect,
        brand: &str,
        items: &[SidebarNavItem],
        item_rects: &[Rect],
        active_index: usize,
        hovered_index: Option<usize>,
        pill_top: f32,
        pill_bot: f32,
        scroll_y: f32,
        transparent_bg: bool,
    ) -> f32 {
        if panel.w < 20.0 {
            return 0.0;
        }
        if !transparent_bg {
            fill_rect(engine, panel, ctx.theme.sidebar_bg(ctx.is_dark));
        }
        fill_rect(engine, Rect::new(panel.right() - 1.0, 0.0, 1.0, panel.h), ctx.separator());

        let txt_pri = ctx.txt_primary();
        let txt_sec = ctx.txt_secondary();
        let footer_y = panel.h - 68.0;

        // Push axis-aligned clip above the pinned sidebar footer so scrolling items never bleed over it.
        let clip_rc = crate::primitives::d2d_rect(Rect::new(panel.x, 0.0, panel.w - 1.0, footer_y));
        unsafe {
            engine.d2d_dc.PushAxisAlignedClip(&clip_rc, windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED);
        }

        // Brand mark scrolls naturally under the top progressive Gaussian blur pyramid!
        // Desaturates cleanly when window loses focus (`!ctx.appears_active`).
        let logo_y = 56.0 - scroll_y;
        let logo = Rect::new(panel.x + 16.0, logo_y, 24.0, 24.0);
        fill_rrect(engine, logo, 7.0, ctx.subtle_fill());
        let brand_ic_col = if ctx.appears_active {
            ctx.accent
        } else {
            txt_sec
        };
        if let Ok(ab) = engine.brush(brand_ic_col) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Sparkle, logo.center_x(), logo.center_y(), 13.0, 1.85, &ab);
        }
        draw_text(engine, brand, Rect::new(logo.right() + 9.0, logo_y, panel.w - 66.0, 24.0), 13.5, DWRITE_FONT_WEIGHT_BOLD, txt_pri, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);

        draw_text(engine, "导航", Rect::new(panel.x + 18.0, 88.0 - scroll_y, panel.w - 36.0, 16.0), 10.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, txt_sec, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);

        // Elastic Q弹 vertical selection pill
        let pill_r = Rect::new(panel.x + 12.0, pill_top - scroll_y, (panel.w - 24.0).max(0.0), (pill_bot - pill_top).max(28.0));
        fill_rrect(
            engine,
            pill_r,
            9.0,
            if ctx.is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.11) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.068) },
        );

        for (i, item) in items.iter().enumerate() {
            if i >= item_rects.len() {
                break;
            }
            let base = item_rects[i];
            let r = Rect::new(base.x, base.y - scroll_y, base.w, base.h);
            let active = active_index == i;
            if !active && hovered_index == Some(i) {
                fill_rrect(engine, r, 9.0, if ctx.is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.05) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.032) });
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
            if let Ok(b) = engine.brush(fg) {
                draw_icon(&engine.d2d_dc, &engine.d2d_factory, item.icon, r.x + 18.0, r.center_y(), 16.0, if active { 1.9 } else { 1.65 }, &b);
            }
            draw_text(engine, item.label, Rect::new(r.x + 36.0, r.y, 92.0, r.h), 13.0, if active { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_MEDIUM }, if active { txt_pri } else { txt_pri.with_alpha(0.84) }, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
            draw_text(engine, item.label_en, Rect::new(r.right() - 72.0, r.y, 62.0, r.h), 10.0, DWRITE_FONT_WEIGHT_NORMAL, txt_sec, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        }

        // Additional macOS-style catalog sections so sidebar naturally demonstrates smooth scrolling & top pyramid blur!
        let mut sy = 324.0 - scroll_y;
        let groups: [(&str, &[(Icon, &str)]); 3] = [
            ("基础组件", &[
                (Icon::Plus, "按钮与胶囊"),
                (Icon::Sliders, "滑块与开关"),
                (Icon::Search, "文本与中文 IME"),
                (Icon::ChevronDown, "选择器与步进"),
            ]),
            ("材质与光学", &[
                (Icon::Sparkle, "标准 / 极清玻璃"),
                (Icon::Star, "smin 液态融合"),
                (Icon::Info, "纯上下高光"),
                (Icon::Refresh, "9 点自动反色"),
            ]),
            ("弹层与系统", &[
                (Icon::Columns, "分屏与侧栏"),
                (Icon::Bell, "轻提示 Toast"),
                (Icon::Bookmark, "气泡与模态弹层"),
                (Icon::Warning, "对话框 Alert"),
                (Icon::Folder, "目录与折叠组"),
                (Icon::Link, "三端契约 JSON"),
            ]),
        ];
        for (hdr, entries) in groups {
            draw_text(engine, hdr, Rect::new(panel.x + 18.0, sy, panel.w - 36.0, 18.0), 10.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, txt_sec, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
            sy += 24.0;
            for (ic, name) in entries {
                let row = Rect::new(panel.x + 12.0, sy, (panel.w - 24.0).max(0.0), 30.0);
                if let Ok(b) = engine.brush(txt_sec.with_alpha(0.88)) {
                    draw_icon(&engine.d2d_dc, &engine.d2d_factory, *ic, row.x + 18.0, row.center_y(), 14.0, 1.5, &b);
                }
                draw_text(engine, name, Rect::new(row.x + 36.0, row.y, row.w - 44.0, row.h), 12.0, DWRITE_FONT_WEIGHT_NORMAL, txt_pri.with_alpha(0.76), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
                sy += 32.0;
            }
            sy += 12.0;
        }
        let total_content_h = (sy + scroll_y) + 12.0;

        unsafe {
            engine.d2d_dc.PopAxisAlignedClip();
        }

        // Pinned footer info: when `transparent_bg == true`, the unified `SidebarVeil`
        // (0.0 = fully transparent, 1.0 = fully opaque) already covers the entire sidebar cleanly.
        if !transparent_bg {
            fill_rect(engine, Rect::new(panel.x, footer_y, panel.w - 1.0, panel.h - footer_y), ctx.theme.sidebar_bg(ctx.is_dark));
        }
        fill_rect(engine, Rect::new(panel.x + 16.0, footer_y, panel.w - 32.0, 1.0), ctx.separator());
        draw_text(engine, if transparent_bg { "Smooth-U Liquid · 实时折射" } else { "实底侧栏 · 顶部金字塔模糊" }, Rect::new(panel.x + 18.0, footer_y + 14.0, panel.w - 36.0, 18.0), 11.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, txt_pri.with_alpha(0.82), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, "Ctrl+B 折叠 · 滚轮上下滚动", Rect::new(panel.x + 18.0, footer_y + 34.0, panel.w - 36.0, 18.0), 10.5, DWRITE_FONT_WEIGHT_NORMAL, txt_sec, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);

        (total_content_h - footer_y).max(0.0)
    }
}
