//! Extended SwiftUI 27 overlay & disclosure components:
//! - `GlassPopover`: anchored glass bubble with crisp pointer arrow
//! - `GlassSheet`: modal liquid glass sheet with dimmer & header/action bar
//! - `GlassAlert`: centered glass alert dialog with primary / cancel / destructive buttons
//! - `GlassTooltip`: delayed hover pill tooltip (`help(_:)`)
//! - `GlassDisclosureGroup`: expandable chevron card/row container

use glass_core::{ColorF, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows_numerics::Vector2;

use crate::button::{GlassButton, GlassButtonStyle};
use crate::primitives::{
    draw_icon, draw_text, fill_rect, fill_rrect, scale_about_center, stroke_rrect, GlassContext, Icon,
};

pub struct GlassPopover;

impl GlassPopover {
    /// Renders an anchored glass popover bubble above/below `anchor` with a subtle triangle pointer.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor: Rect,
        width: f32,
        height: f32,
        title: &str,
        body: &str,
        anim_progress: f32,
    ) -> Rect {
        if anim_progress <= 0.01 {
            return Rect::default();
        }
        let p = anim_progress.clamp(0.0, 1.08);
        let base = Rect::new(
            (anchor.center_x() - width * 0.5).max(anchor.x - 4.0),
            anchor.y - height - 12.0,
            width,
            height,
        );
        let r = scale_about_center(base, 0.90 + 0.10 * p);

        engine.draw_glass_dp(
            ctx.overlay_backdrop,
            r,
            14.0,
            &ctx.overlay_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        // Subtle downward triangle arrow connecting popover to anchor.
        let ax = anchor.center_x().clamp(r.x + 18.0, r.right() - 18.0);
        let ay = r.bottom() - 0.5;
        if let Ok(geo) = unsafe { engine.d2d_factory.CreatePathGeometry() } {
            if let Ok(sink) = unsafe { geo.Open() } {
                unsafe {
                    sink.BeginFigure(Vector2 { X: ax - 7.0, Y: ay }, D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(Vector2 { X: ax, Y: ay + 7.5 });
                    sink.AddLine(Vector2 { X: ax + 7.0, Y: ay });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                }
            }
            let arrow_col = ctx.theme.glass_tint(ctx.is_dark, Some(if ctx.is_dark { 0.72 } else { 0.88 }));
            if let Ok(ab) = engine.brush(arrow_col) {
                unsafe { engine.d2d_dc.FillGeometry(&geo, &ab, None) };
            }
            if let Ok(bb) = engine.brush(ctx.card_border()) {
                unsafe { engine.d2d_dc.DrawGeometry(&geo, &bb, 0.8, None) };
            }
        }

        draw_text(engine, title, Rect::new(r.x + 16.0, r.y + 12.0, r.w - 32.0, 20.0), 12.5, DWRITE_FONT_WEIGHT_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, body, Rect::new(r.x + 16.0, r.y + 34.0, r.w - 32.0, (r.h - 46.0).max(16.0)), 11.0, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
        engine.end_d2d();
        base
    }
}

pub struct GlassSheet;

impl GlassSheet {
    /// Renders a centered SwiftUI 27 modal `.sheet` over a soft dimmed scrim.
    /// Returns `(close_btn_rect, confirm_btn_rect)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        win_w: f32,
        win_h: f32,
        sheet_w: f32,
        sheet_h: f32,
        title: &str,
        subtitle: &str,
        body: &str,
        anim_progress: f32,
    ) -> (Rect, Rect) {
        if anim_progress <= 0.01 {
            return (Rect::default(), Rect::default());
        }
        let p = anim_progress.clamp(0.0, 1.06);
        engine.begin_d2d(None, None);
        fill_rect(
            engine,
            Rect::new(0.0, 0.0, win_w, win_h),
            ColorF::rgba(0.0, 0.0, 0.0, (if ctx.is_dark { 0.42 } else { 0.18 }) * p.min(1.0)),
        );
        engine.end_d2d();

        let base = Rect::new((win_w - sheet_w) * 0.5, (win_h - sheet_h) * 0.5 + (1.0 - p) * 20.0, sheet_w, sheet_h);
        let r = scale_about_center(base, 0.94 + 0.06 * p);

        engine.draw_glass_dp(
            ctx.overlay_backdrop,
            r,
            20.0,
            &ctx.overlay_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        // Header band & separator
        draw_text(engine, title, Rect::new(r.x + 24.0, r.y + 20.0, r.w - 84.0, 24.0), 16.0, DWRITE_FONT_WEIGHT_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, subtitle, Rect::new(r.x + 24.0, r.y + 45.0, r.w - 84.0, 18.0), 11.5, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        fill_rect(engine, Rect::new(r.x + 20.0, r.y + 72.0, r.w - 40.0, 1.0), ctx.separator());

        // Solid readable inner content card inside the modal glass sheet
        let inner = Rect::new(r.x + 22.0, r.y + 86.0, r.w - 44.0, (r.h - 154.0).max(40.0));
        fill_rrect(engine, inner, 12.0, ctx.card_bg().with_alpha(if ctx.is_dark { 0.72 } else { 0.85 }));
        stroke_rrect(engine, inner, 12.0, ctx.card_border(), 1.0);
        draw_text(engine, body, Rect::new(inner.x + 16.0, inner.y + 14.0, inner.w - 32.0, inner.h - 28.0), 12.0, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
        engine.end_d2d();

        let close_r = Rect::new(r.right() - 196.0, r.bottom() - 52.0, 82.0, 32.0);
        let ok_r = Rect::new(r.right() - 104.0, r.bottom() - 52.0, 82.0, 32.0);
        GlassButton::draw(engine, ctx, close_r, "取消", None, GlassButtonStyle::Bordered, 1.0, false);
        GlassButton::draw(engine, ctx, ok_r, "完成", Some(Icon::Check), GlassButtonStyle::Prominent, 1.0, false);
        (close_r, ok_r)
    }
}

pub struct GlassAlert;

impl GlassAlert {
    /// Renders a centered SwiftUI 27 `.alert` dialog.
    /// Returns `(cancel_rect, destructive_or_ok_rect)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        win_w: f32,
        win_h: f32,
        title: &str,
        message: &str,
        cancel_label: &str,
        action_label: &str,
        destructive: bool,
        anim_progress: f32,
    ) -> (Rect, Rect) {
        if anim_progress <= 0.01 {
            return (Rect::default(), Rect::default());
        }
        let p = anim_progress.clamp(0.0, 1.06);
        engine.begin_d2d(None, None);
        fill_rect(
            engine,
            Rect::new(0.0, 0.0, win_w, win_h),
            ColorF::rgba(0.0, 0.0, 0.0, (if ctx.is_dark { 0.44 } else { 0.18 }) * p.min(1.0)),
        );
        engine.end_d2d();

        let aw = 324.0;
        let ah = 186.0;
        let base = Rect::new((win_w - aw) * 0.5, (win_h - ah) * 0.5, aw, ah);
        let r = scale_about_center(base, 0.90 + 0.10 * p);

        engine.draw_glass_dp(
            ctx.overlay_backdrop,
            r,
            20.0,
            &ctx.overlay_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        let icon_col = if destructive { ColorF::from_hex(0xEF4444) } else { ctx.accent };
        let badge = Rect::new(r.center_x() - 18.0, r.y + 18.0, 36.0, 36.0);
        fill_rrect(engine, badge, 18.0, icon_col.with_alpha(0.14));
        if let Ok(ib) = engine.brush(icon_col) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, if destructive { Icon::Warning } else { Icon::Info }, badge.center_x(), badge.center_y(), 18.0, 1.8, &ib);
        }
        draw_text(engine, title, Rect::new(r.x + 20.0, r.y + 62.0, r.w - 40.0, 22.0), 14.5, DWRITE_FONT_WEIGHT_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, message, Rect::new(r.x + 24.0, r.y + 88.0, r.w - 48.0, 38.0), 11.5, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
        engine.end_d2d();

        let bw = (r.w - 44.0 - 10.0) * 0.5;
        let by = r.bottom() - 48.0;
        let cancel_r = Rect::new(r.x + 22.0, by, bw, 32.0);
        let act_r = Rect::new(cancel_r.right() + 10.0, by, bw, 32.0);
        GlassButton::draw(engine, ctx, cancel_r, cancel_label, None, GlassButtonStyle::Bordered, 1.0, false);
        GlassButton::draw(
            engine,
            ctx,
            act_r,
            action_label,
            None,
            if destructive { GlassButtonStyle::Destructive } else { GlassButtonStyle::Prominent },
            1.0,
            false,
        );
        (cancel_r, act_r)
    }
}

pub struct GlassTooltip;

impl GlassTooltip {
    /// Renders a compact capsule hover tooltip (`.help(_:)`) above `(anchor_x, anchor_y)`.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor_x: f32,
        anchor_y: f32,
        text: &str,
        opacity: f32,
    ) {
        if opacity <= 0.02 || text.is_empty() {
            return;
        }
        let est_w = (text.chars().count() as f32 * 9.5 + 24.0).clamp(64.0, 260.0);
        let h = 28.0;
        let r = Rect::new((anchor_x - est_w * 0.5).max(8.0), (anchor_y - h - 10.0).max(8.0), est_w, h);
        let g = ctx.overlay_glass.with_tint(ctx.theme.glass_tint(ctx.is_dark, Some(0.84 * opacity)));
        engine.draw_glass_dp(ctx.overlay_backdrop, r, r.h * 0.5, &g, ctx.is_dark, ctx.appears_active, true, (0.0, 0.0), None);
        engine.begin_d2d(None, None);
        draw_text(
            engine,
            text,
            r,
            10.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_primary().with_alpha(opacity.clamp(0.0, 1.0)),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
    }
}

pub struct GlassDisclosureGroup;

impl GlassDisclosureGroup {
    /// Renders a clean collapsible disclosure section card; returns `(header_rect, total_height)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        y: f32,
        w: f32,
        title: &str,
        summary: &str,
        body: &str,
        expand_t: f32,
    ) -> (Rect, f32) {
        let t = expand_t.clamp(0.0, 1.0);
        let header_h = 40.0;
        let body_h = 54.0 * t;
        let total_h = header_h + body_h;
        let r = Rect::new(x, y, w, total_h);
        let hdr = Rect::new(x, y, w, header_h);

        engine.begin_d2d(None, None);
        fill_rrect(engine, r, 12.0, if ctx.is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.04) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.026) });
        stroke_rrect(engine, r, 12.0, ctx.card_border(), 1.0);

        let icon = if t > 0.5 { Icon::ChevronDown } else { Icon::ChevronRight };
        if let Ok(b) = engine.brush(if t > 0.5 { ctx.accent } else { ctx.txt_secondary() }) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, icon, hdr.x + 18.0, hdr.center_y(), 11.5, 1.8, &b);
        }
        draw_text(engine, title, Rect::new(hdr.x + 34.0, hdr.y, hdr.w * 0.55, hdr.h), 12.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, summary, Rect::new(hdr.x + hdr.w * 0.5, hdr.y, hdr.w * 0.5 - 16.0, hdr.h), 10.5, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);

        if t > 0.12 {
            fill_rect(engine, Rect::new(r.x + 14.0, hdr.bottom(), r.w - 28.0, 1.0), ctx.separator().with_alpha(t));
            draw_text(
                engine,
                body,
                Rect::new(r.x + 16.0, hdr.bottom() + 8.0, r.w - 32.0, (body_h - 14.0).max(0.0)),
                11.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                ctx.txt_secondary().with_alpha(t),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
                true,
            );
        }
        engine.end_d2d();
        (hdr, total_h)
    }
}
