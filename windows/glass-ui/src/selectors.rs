//! SwiftUI 27 selectors, steppers, color picker, progress indicators, and gauges:
//! - `GlassStepper`: glass capsule `− | +` numeric stepper with value label
//! - `GlassPicker`: `.menu` dropdown button + glass popover option list
//! - `GlassColorPicker`: 8-swatch preset bar aligned with `ACCENT_PRESETS` + Hex readout
//! - `GlassProgressView`: linear bar & spinning indeterminate ring
//! - `GlassGauge`: crisp semicircular/arc meter in monochrome + accent fill

use glass_core::{ColorF, GlassSurfaceRole, Rect, ThemeConfig, ACCENT_PRESETS};
use glass_win::GlassEngine;
use windows::core::Interface;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL,
    D2D1_CAP_STYLE_ROUND, D2D1_STROKE_STYLE_PROPERTIES1, D2D1_SWEEP_DIRECTION_CLOCKWISE,
};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows_numerics::Vector2;

use crate::primitives::{
    concentric_radius, draw_icon, draw_text, fill_rect, fill_rrect, press_intensity, press_veil,
    raw_brush, raw_draw_text, raw_fill_rrect, scale_about_center, stroke_rrect, GlassContext, Icon,
    SELECTION_BLOCK_ALPHA,
};

pub struct GlassStepper;

impl GlassStepper {
    /// Renders a capsule glass `− | +` stepper; returns `(minus_rect, plus_rect)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        value_text: &str,
        minus_enabled: bool,
        plus_enabled: bool,
        pressed_side: Option<usize>, // Some(0) = minus, Some(1) = plus
        press_scale: f32,
    ) -> (Rect, Rect) {
        let cap_w = 78.0_f32.min(rect.w);
        let cap = Rect::new(rect.right() - cap_w, rect.center_y() - 15.0, cap_w, 30.0);
        let minus_r = Rect::new(cap.x, cap.y, cap.w * 0.5, cap.h);
        let plus_r = Rect::new(cap.x + cap.w * 0.5, cap.y, cap.w * 0.5, cap.h);

        let press_t = match pressed_side {
            Some(_) => press_intensity(press_scale),
            None => 0.0,
        };
        let scale = match pressed_side {
            Some(_) => 1.0 + (press_scale - 1.0) * 0.65,
            None => 1.0,
        };
        let draw_cap = scale_about_center(cap, scale);
        let draw_minus = Rect::new(draw_cap.x, draw_cap.y, draw_cap.w * 0.5, draw_cap.h);
        let draw_plus = Rect::new(
            draw_cap.x + draw_cap.w * 0.5,
            draw_cap.y,
            draw_cap.w * 0.5,
            draw_cap.h,
        );
        let tint = ctx.tint.with_alpha((ctx.tint.a + 0.10 * press_t).min(1.0));

        let cap_rad = ctx.corner_radius(GlassSurfaceRole::Chrome, draw_cap);
        engine.draw_glass_dp(
            ctx.backdrop,
            draw_cap,
            cap_rad,
            &ctx.glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(tint),
        );
        engine.begin_d2d(None, None);
        if rect.w > cap_w + 16.0 {
            draw_text(
                engine,
                value_text,
                Rect::new(rect.x, rect.y, rect.w - cap_w - 10.0, rect.h),
                glass_core::TypeScale::callout_dp(),
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        fill_rect(
            engine,
            Rect::new(
                draw_cap.center_x() - 0.5,
                draw_cap.y + 7.0,
                1.0,
                draw_cap.h - 14.0,
            ),
            ctx.separator(),
        );

        let m_col = if minus_enabled {
            ctx.txt_primary()
        } else {
            ctx.txt_secondary().with_alpha(0.35)
        };
        let p_col = if plus_enabled {
            ctx.txt_primary()
        } else {
            ctx.txt_secondary().with_alpha(0.35)
        };
        let mv = Rect::new(
            draw_minus.x + 2.0,
            draw_minus.y + 2.0,
            draw_minus.w - 3.0,
            draw_minus.h - 4.0,
        );
        let pv = Rect::new(
            draw_plus.x + 1.0,
            draw_plus.y + 2.0,
            draw_plus.w - 3.0,
            draw_plus.h - 4.0,
        );
        let veil_rad = concentric_radius(cap_rad, 2.0, mv);
        if pressed_side == Some(0) && press_t > 0.01 {
            fill_rrect(engine, mv, veil_rad, press_veil(ctx.is_dark, press_t));
        }
        if pressed_side == Some(1) && press_t > 0.01 {
            fill_rrect(engine, pv, veil_rad, press_veil(ctx.is_dark, press_t));
        }
        // Press swells the stepper capsule; the pressed glyph grows with it.
        let m_sz = if pressed_side == Some(0) {
            12.0 * (1.0 + 0.14 * press_t)
        } else {
            12.0
        };
        let p_sz = if pressed_side == Some(1) {
            12.0 * (1.0 + 0.14 * press_t)
        } else {
            12.0
        };
        if let Ok(mb) = engine.brush(m_col) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::Minus,
                draw_minus.center_x(),
                draw_minus.center_y(),
                m_sz,
                1.85,
                &mb,
            );
        }
        if let Ok(pb) = engine.brush(p_col) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::Plus,
                draw_plus.center_x(),
                draw_plus.center_y(),
                p_sz,
                1.85,
                &pb,
            );
        }
        engine.end_d2d();
        (minus_r, plus_r)
    }
}

/// Pure menu geometry returned by [`GlassPicker::menu_frame`].
///
/// `base` is the unscaled menu rectangle anchored to the picker trigger (the selected row is
/// centred on `anchor.center_y()`), and `items` are the absolute row hit rects in the same
/// coordinate space as `anchor`. [`GlassPicker::draw_menu_aligned`] paints its entrance-scale
/// animation around this same `base`, so hit rects and painted rows share one formula.
#[derive(Debug, Clone, PartialEq)]
pub struct PickerMenuFrame {
    /// Unscaled menu rect: `x = anchor.x`, width `max(anchor.w, 164)`, selected row centred
    /// on `anchor.center_y()`.
    pub base: Rect,
    /// One absolute row rect per option, in option order.
    pub items: Vec<Rect>,
}

pub struct GlassPicker;

impl GlassPicker {
    /// Draws the closed `.menu` picker trigger capsule.
    pub fn draw_trigger(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        selected_label: &str,
        open: bool,
        hovered: bool,
    ) {
        let glass = if open {
            ctx.glass
                .with_tint(ctx.tint.with_alpha((ctx.tint.a + 0.12).min(1.0)))
        } else {
            ctx.glass
        };
        let trigger_rad = ctx.corner_radius(GlassSurfaceRole::Chrome, rect);
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            trigger_rad,
            &glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        if open || hovered {
            stroke_rrect(
                engine,
                rect,
                trigger_rad,
                if open {
                    ctx.accent.with_alpha(0.75)
                } else {
                    ctx.card_border()
                },
                1.0,
            );
        }
        draw_text(
            engine,
            selected_label,
            Rect::new(rect.x + 12.0, rect.y, (rect.w - 38.0).max(16.0), rect.h),
            glass_core::TypeScale::callout_dp(),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        let chev_col = if open {
            ctx.accent
        } else {
            ctx.txt_secondary()
        };
        if let Ok(b) = engine.brush(chev_col) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::ChevronDown,
                rect.right() - 16.0,
                rect.center_y(),
                11.0,
                1.75,
                &b,
            );
        }
        engine.end_d2d();
    }

    /// Computes `(menu_w_dp, menu_h_dp, sel_center_offset_dp, local_item_rects_dp)`.
    ///
    /// `local_item_rects_dp` are relative to the menu's top-left corner. For absolute
    /// geometry anchored to a trigger rect (and the unscaled menu base), prefer
    /// [`Self::menu_frame`], which is built on this function.
    pub fn measure(
        anchor_w: f32,
        options: &[&str],
        selected_idx: usize,
    ) -> (f32, f32, f32, Vec<Rect>) {
        let row_h = 32.0;
        let pad = 6.0;
        let w = anchor_w.max(164.0);
        let h = options.len() as f32 * row_h + pad * 2.0;
        let sel = selected_idx.min(options.len().saturating_sub(1));
        let sel_center_offset = pad + sel as f32 * row_h + row_h * 0.5;
        let rects = (0..options.len())
            .map(|i| {
                Rect::new(
                    pad,
                    pad + i as f32 * row_h,
                    (w - pad * 2.0).max(20.0),
                    row_h,
                )
            })
            .collect();
        (w, h, sel_center_offset, rects)
    }

    /// Pure, draw-free geometry of the dropdown menu anchored to `anchor`.
    ///
    /// `base` is the unscaled menu rect; `items` are the absolute row hit rects (same
    /// coordinate space as `anchor`). `draw_menu_aligned` paints with this same `base`, so
    /// hosts can route clicks in `layout()` without recomputing the anchor formula:
    ///
    /// ```ignore
    /// let menu = GlassPicker::menu_frame(trigger, &["标准地图", "混合地图"], selected);
    /// let clicked = menu.items.iter().position(|r| r.contains(px, py));
    /// ```
    ///
    /// `options` empty yields an empty `items` list and a 12 dp-tall padding-only base;
    /// `selected` is clamped to the valid index range (`0` when empty).
    pub fn menu_frame(anchor: Rect, options: &[&str], selected_idx: usize) -> PickerMenuFrame {
        let (w, h, sel_center_offset, local) = Self::measure(anchor.w, options, selected_idx);
        let base = Rect::new(anchor.x, anchor.center_y() - sel_center_offset, w, h);
        let items = local
            .into_iter()
            .map(|r| Rect::new(base.x + r.x, base.y + r.y, r.w, r.h))
            .collect();
        PickerMenuFrame { base, items }
    }

    /// Shared Direct2D renderer used by both in-window `GlassPicker::draw_menu_aligned`
    /// and OS-level out-of-window `SmoothGlassPopup`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_items_raw(
        dc: &ID2D1DeviceContext,
        factory: &ID2D1Factory1,
        dwrite: &IDWriteFactory,
        m: Rect,
        options: &[&str],
        selected_idx: usize,
        hovered_idx: Option<usize>,
        theme: &ThemeConfig,
        is_dark: bool,
    ) {
        let pad = 6.0;
        let row_h = if options.is_empty() {
            32.0
        } else {
            (m.h - pad * 2.0) / options.len() as f32
        };
        let sel = selected_idx.min(options.len().saturating_sub(1));
        let menu_rad = theme
            .corner_radius_for(GlassSurfaceRole::ContextMenu)
            .min(m.w.min(m.h) * 0.5)
            .max(0.0);
        let accent = theme.accent_color();
        let txt_primary = theme.text_primary(is_dark);
        for (i, label) in options.iter().enumerate() {
            let row = Rect::new(
                m.x + pad,
                m.y + pad + i as f32 * row_h,
                (m.w - pad * 2.0).max(20.0),
                row_h,
            );
            let sel_item = sel == i;
            let hovered = hovered_idx == Some(i);
            if hovered {
                let rad = concentric_radius(menu_rad, pad, row);
                raw_fill_rrect(dc, row, rad, accent.with_alpha(SELECTION_BLOCK_ALPHA));
            }
            if sel_item {
                let check_col = if hovered { ColorF::WHITE } else { accent };
                if let Some(ab) = raw_brush(dc, check_col) {
                    draw_icon(
                        dc,
                        factory,
                        Icon::Check,
                        row.x + 12.0,
                        row.center_y(),
                        11.0,
                        2.0,
                        &ab,
                    );
                }
            }
            raw_draw_text(
                dc,
                dwrite,
                label,
                Rect::new(row.x + 26.0, row.y, row.w - 32.0, row.h),
                glass_core::TypeScale::callout_dp(),
                if sel_item {
                    DWRITE_FONT_WEIGHT_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                },
                if hovered {
                    ColorF::WHITE
                } else if sel_item {
                    accent
                } else {
                    txt_primary
                },
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            );
        }
    }

    /// Draws the open floating glass dropdown menu using native macOS / SwiftUI 27 `.menu`
    /// selected-row anchoring: the currently selected item aligns directly over `anchor`,
    /// expanding remaining options upward and downward around it with NO window-edge clamping.
    pub fn draw_menu(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        options: &[&str],
        selected_idx: usize,
        hovered_idx: Option<usize>,
        anim_progress: f32,
    ) -> Rect {
        Self::draw_menu_aligned(
            engine,
            ctx,
            anchor,
            options,
            selected_idx,
            hovered_idx,
            960.0,
            anim_progress,
        )
    }

    /// Native macOS Picker popup positioning aligned strictly to `anchor.center_y()` (does NOT
    /// avoid or flip against parent window boundaries; use `SmoothGlassPopup` with
    /// `PopupPlacement::DesktopClamp` in live mode for true monitor-`rcWork`-only bounds).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_menu_aligned(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        options: &[&str],
        selected_idx: usize,
        hovered_idx: Option<usize>,
        _win_h: f32,
        anim_progress: f32,
    ) -> Rect {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 || options.is_empty() {
            return Rect::default();
        }
        let ctx = &ctx.overlay(engine, glass_core::GlassSurfaceRole::ContextMenu);
        // Unscaled menu rect comes from the same pure function hosts use for hit testing.
        let frame = Self::menu_frame(anchor, options, selected_idx);
        let base = frame.base;

        // Scale around the anchor row's vertical center so the selected option stays glued to the button!
        let s = 0.96 + 0.04 * p;
        let pivot_y = anchor.center_y().clamp(base.y, base.bottom());
        let mh = base.h * s;
        let mw = base.w * s;
        let m = Rect::new(
            base.center_x() - mw * 0.5,
            pivot_y - (pivot_y - base.y) * s,
            mw,
            mh,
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
            options,
            selected_idx,
            hovered_idx,
            ctx.theme,
            ctx.is_dark,
        );
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        base
    }
}

pub struct GlassColorPicker;

impl GlassColorPicker {
    /// Inline 8-preset color swatch picker synchronized with `SWIFTUI27_MAPPING.md` Section 7.
    /// Returns the 8 swatch hit rects.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        selected_idx: usize,
        custom_hex_label: Option<&str>,
    ) -> [Rect; 8] {
        let mut out = [Rect::default(); 8];
        let hex = ACCENT_PRESETS[selected_idx.min(7)].hex;
        let hex_buf = format!("#{:06X}", hex);
        let hex_txt = custom_hex_label.unwrap_or(&hex_buf);

        let sw = 20.0;
        let gap = 7.0;
        let sy = rect.center_y() - sw * 0.5;
        engine.begin_d2d(None, None);
        for (i, preset) in ACCENT_PRESETS.iter().enumerate() {
            let sr = Rect::new(rect.x + i as f32 * (sw + gap), sy, sw, sw);
            out[i] = sr;
            fill_rrect(engine, sr, sw * 0.5, ColorF::from_hex(preset.hex));
            if i == selected_idx {
                stroke_rrect(
                    engine,
                    Rect::new(sr.x - 2.0, sr.y - 2.0, sr.w + 4.0, sr.h + 4.0),
                    sw * 0.5 + 2.0,
                    ctx.txt_primary(),
                    1.6,
                );
                if let Ok(wb) = engine.brush(ColorF::WHITE) {
                    draw_icon(
                        &engine.d2d_dc,
                        &engine.d2d_factory,
                        Icon::Check,
                        sr.center_x(),
                        sr.center_y(),
                        10.0,
                        2.0,
                        &wb,
                    );
                }
            }
        }
        let chip_x = rect.x + 8.0 * (sw + gap) + 4.0;
        if rect.right() > chip_x + 56.0 {
            let chip = Rect::new(
                chip_x,
                rect.center_y() - 12.0,
                (rect.right() - chip_x).min(80.0),
                24.0,
            );
            fill_rrect(engine, chip, 8.0, ctx.subtle_fill());
            draw_text(
                engine,
                hex_txt,
                chip,
                10.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        engine.end_d2d();
        out
    }
}

fn round_cap_stroke(
    engine: &GlassEngine,
) -> Option<windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle> {
    let props = D2D1_STROKE_STYLE_PROPERTIES1 {
        startCap: D2D1_CAP_STYLE_ROUND,
        endCap: D2D1_CAP_STYLE_ROUND,
        dashCap: D2D1_CAP_STYLE_ROUND,
        ..Default::default()
    };
    unsafe {
        engine
            .d2d_factory
            .CreateStrokeStyle(&props, None)
            .ok()?
            .cast()
            .ok()
    }
}

fn draw_arc(
    engine: &GlassEngine,
    cx: f32,
    cy: f32,
    radius: f32,
    start_deg: f32,
    sweep_deg: f32,
    stroke_w: f32,
    color: ColorF,
) {
    if sweep_deg.abs() < 0.5 {
        return;
    }
    let clamped = sweep_deg.clamp(-359.5, 359.5);
    let a0 = start_deg.to_radians();
    let a1 = (start_deg + clamped).to_radians();
    let p0 = Vector2 {
        X: cx + radius * a0.cos(),
        Y: cy + radius * a0.sin(),
    };
    let p1 = Vector2 {
        X: cx + radius * a1.cos(),
        Y: cy + radius * a1.sin(),
    };
    let Ok(geo) = (unsafe { engine.d2d_factory.CreatePathGeometry() }) else {
        return;
    };
    let Ok(sink) = (unsafe { geo.Open() }) else {
        return;
    };
    unsafe {
        sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: p1,
            size: D2D_SIZE_F {
                width: radius,
                height: radius,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: if clamped.abs() > 180.0 {
                D2D1_ARC_SIZE_LARGE
            } else {
                D2D1_ARC_SIZE_SMALL
            },
        });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        let _ = sink.Close();
    }
    if let Ok(b) = engine.brush(color) {
        let st = round_cap_stroke(engine);
        unsafe { engine.d2d_dc.DrawGeometry(&geo, &b, stroke_w, st.as_ref()) };
    }
}

pub struct GlassProgressView;

impl GlassProgressView {
    /// Linear progress bar (determinate if `value` is `Some`, animated shimmer if `None`).
    pub fn draw_linear(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        value: Option<f32>,
        phase: f32,
        label: Option<(&str, &str)>,
    ) {
        let track_h = 5.0;
        let track = Rect::new(rect.x, rect.center_y() - track_h * 0.5, rect.w, track_h);
        let track_col = if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.14)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.09)
        };
        engine.begin_d2d(None, None);
        if let Some((l, r)) = label {
            draw_text(
                engine,
                l,
                Rect::new(rect.x, rect.y - 14.0, rect.w * 0.65, 14.0),
                11.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            draw_text(
                engine,
                r,
                Rect::new(rect.x + rect.w * 0.6, rect.y - 14.0, rect.w * 0.4, 14.0),
                10.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.accent,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        fill_rrect(engine, track, track_h * 0.5, track_col);
        match value {
            Some(v) => {
                let w = track.w * v.clamp(0.0, 1.0);
                if w > 2.0 {
                    fill_rrect(
                        engine,
                        Rect::new(track.x, track.y, w, track.h),
                        track_h * 0.5,
                        ctx.accent,
                    );
                }
            }
            None => {
                let seg_w = track.w * 0.30;
                let t = (phase * 0.75).fract();
                let sx = track.x + (track.w + seg_w) * t - seg_w;
                let x0 = sx.max(track.x);
                let x1 = (sx + seg_w).min(track.right());
                if x1 > x0 + 2.0 {
                    fill_rrect(
                        engine,
                        Rect::new(x0, track.y, x1 - x0, track.h),
                        track_h * 0.5,
                        ctx.accent,
                    );
                }
            }
        }
        engine.end_d2d();
    }

    /// Circular ring progress indicator (indeterminate spinning arc).
    pub fn draw_ring(
        engine: &GlassEngine,
        ctx: &GlassContext,
        cx: f32,
        cy: f32,
        radius: f32,
        stroke_w: f32,
        progress: Option<f32>,
        phase: f32,
    ) {
        let track_col = if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.14)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.09)
        };
        engine.begin_d2d(None, None);
        draw_arc(engine, cx, cy, radius, -90.0, 359.0, stroke_w, track_col);
        match progress {
            Some(v) => {
                draw_arc(
                    engine,
                    cx,
                    cy,
                    radius,
                    -90.0,
                    359.0 * v.clamp(0.0, 1.0),
                    stroke_w,
                    ctx.accent,
                );
            }
            None => {
                let start = (phase * 280.0) % 360.0;
                draw_arc(engine, cx, cy, radius, start, 108.0, stroke_w, ctx.accent);
            }
        }
        engine.end_d2d();
    }
}

pub struct GlassGauge;

impl GlassGauge {
    /// SwiftUI 27 open-bottom circular gauge with clean center readout.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        cx: f32,
        cy: f32,
        radius: f32,
        value_01: f32,
        value_label: &str,
        caption: &str,
    ) {
        let v = value_01.clamp(0.0, 1.0);
        let start_deg = 135.0;
        let total_sweep = 270.0;
        let track_col = if ctx.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.12)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.08)
        };
        engine.begin_d2d(None, None);
        draw_arc(
            engine,
            cx,
            cy,
            radius,
            start_deg,
            total_sweep,
            5.5,
            track_col,
        );
        draw_arc(
            engine,
            cx,
            cy,
            radius,
            start_deg,
            total_sweep * v,
            5.5,
            ctx.accent,
        );
        draw_text(
            engine,
            value_label,
            Rect::new(cx - radius, cy - 12.0, radius * 2.0, 22.0),
            14.5,
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            caption,
            Rect::new(cx - radius, cy + 12.0, radius * 2.0, 16.0),
            9.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn picker_menu_frame_anchors_selected_row_to_the_trigger() {
        let anchor = Rect::new(100.0, 40.0, 200.0, 34.0);
        let options = ["标准地图", "混合地图", "卫星地图"];
        let frame = GlassPicker::menu_frame(anchor, &options, 1);
        // Width = max(anchor.w, 164) = 200; height = 3 * 32 + 12 = 108.
        assert_eq!(frame.base.w, 200.0);
        assert_eq!(frame.base.h, 108.0);
        assert_eq!(frame.base.x, anchor.x);
        // Selected row (index 1) is centred on the trigger's vertical centre (57).
        let selected = frame.items[1];
        assert!(close(selected.center_y(), anchor.center_y()));
        // Rows are 6 dp inset horizontally and 32 dp tall, stacked without gaps.
        assert_eq!(frame.items.len(), 3);
        for (i, item) in frame.items.iter().enumerate() {
            assert_eq!(item.x, anchor.x + 6.0);
            assert_eq!(item.w, 188.0);
            assert_eq!(item.h, 32.0);
            assert!(close(item.y, frame.base.y + 6.0 + i as f32 * 32.0));
        }
        // base.y = anchor.center_y() - sel_center_offset = 57 - (6 + 32 + 16) = 3.
        assert!(close(frame.base.y, 3.0));
        assert!(close(frame.base.bottom(), 111.0));

        // The first/last rows keep their menu inside the unclamped base (no window flipping).
        let top = GlassPicker::menu_frame(anchor, &options, 0);
        assert!(close(top.base.y, anchor.center_y() - (6.0 + 16.0)));
        let bottom = GlassPicker::menu_frame(anchor, &options, 2);
        assert!(close(
            bottom.base.y,
            anchor.center_y() - (6.0 + 64.0 + 16.0)
        ));
    }

    #[test]
    fn picker_menu_frame_clamps_selection_and_handles_empty_or_narrow_anchors() {
        let anchor = Rect::new(10.0, 0.0, 80.0, 20.0);
        let options = ["A", "B"];
        // Out-of-range selected index clamps to the last row, exactly like `measure`.
        let clamped = GlassPicker::menu_frame(anchor, &options, 99);
        let last = GlassPicker::menu_frame(anchor, &options, 1);
        assert_eq!(clamped, last);
        // Narrow anchors use the 164 dp minimum menu width.
        assert_eq!(clamped.base.w, 164.0);
        assert_eq!(clamped.items[0].w, 152.0);

        // Empty options: no rows; base keeps the padding-only height with the same anchor
        // offset `measure` reports for index 0 (6 + 0 + row_h / 2 = 22).
        let empty = GlassPicker::menu_frame(anchor, &[], 3);
        assert!(empty.items.is_empty());
        assert_eq!(empty.base.w, 164.0);
        assert_eq!(empty.base.h, 12.0);
        assert!(close(empty.base.y, anchor.center_y() - 22.0));
        assert_eq!(empty, GlassPicker::menu_frame(anchor, &[], usize::MAX));
    }

    #[test]
    fn picker_menu_frame_items_agree_with_measure() {
        // `menu_frame` is derived from `measure`; every item is the measured local rect
        // shifted by the returned base origin.
        let anchor = Rect::new(32.0, 70.0, 240.0, 36.0);
        for options in [
            &["a"][..],
            &["短", "中等长度", "a much longer option label"][..],
            &["1", "2", "3", "4", "5"][..],
        ] {
            for selected in [0, 1, 2, 7] {
                let (w, h, offset, local) = GlassPicker::measure(anchor.w, options, selected);
                let frame = GlassPicker::menu_frame(anchor, options, selected);
                assert_eq!(
                    frame.base,
                    Rect::new(anchor.x, anchor.center_y() - offset, w, h)
                );
                assert_eq!(frame.items.len(), options.len());
                for (item, r) in frame.items.iter().zip(local.iter()) {
                    assert_eq!(
                        *item,
                        Rect::new(frame.base.x + r.x, frame.base.y + r.y, r.w, r.h)
                    );
                    assert!(item.w >= 20.0);
                    assert!(item.right() <= frame.base.right() - 6.0 + 1e-4);
                }
            }
        }
    }
}
