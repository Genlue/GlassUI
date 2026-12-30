//! Extended SwiftUI 27 overlay & disclosure components with true `0 -> 1` opacity transitions:
//! - `GlassPopover`: anchored glass bubble with crisp pointer arrow
//! - `GlassSheet`: modal liquid glass sheet with dimmer & header/action bar
//! - `GlassAlert`: centered glass alert dialog with primary / cancel / destructive buttons
//! - `GlassTooltip`: delayed hover pill tooltip (`.help(_:)`)
//! - `GlassDisclosureGroup`: expandable chevron card/row container

use glass_core::{ColorF, Rect, ThemeConfig};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED};
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows_numerics::Vector2;

use crate::button::{GlassButton, GlassButtonStyle};
use crate::primitives::{
    draw_icon, draw_text, fill_rect, fill_rrect, raw_draw_text, scale_about_center, stroke_rrect,
    GlassContext, Icon,
};

pub struct GlassPopover;

impl GlassPopover {
    /// Shared Direct2D content renderer for OS-level floating `SmoothGlassPopup`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_raw(
        dc: &ID2D1DeviceContext,
        dwrite: &IDWriteFactory,
        r: Rect,
        title: &str,
        body: &str,
        theme: &ThemeConfig,
        is_dark: bool,
    ) {
        raw_draw_text(dc, dwrite, title, Rect::new(r.x + 16.0, r.y + 12.0, r.w - 32.0, 20.0), 12.5, DWRITE_FONT_WEIGHT_BOLD, theme.text_primary(is_dark), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let body_fmt = unsafe {
            dwrite.CreateTextFormat(
                &windows::core::HSTRING::from("Microsoft YaHei UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STYLE_NORMAL,
                windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH_NORMAL,
                11.0,
                &windows::core::HSTRING::from("zh-CN"),
            )
        };
        if let (Ok(fmt), Some(b)) = (body_fmt, crate::primitives::raw_brush(dc, theme.text_secondary(is_dark))) {
            let ws = windows::core::HSTRING::from(body);
            unsafe {
                let _ = fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR);
                let _ = fmt.SetWordWrapping(windows::Win32::Graphics::DirectWrite::DWRITE_WORD_WRAPPING_WRAP);
                dc.DrawText(&ws, &fmt, &crate::primitives::d2d_rect(Rect::new(r.x + 16.0, r.y + 34.0, r.w - 32.0, (r.h - 46.0).max(16.0))), &b, windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_CLIP | windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NO_SNAP, windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL);
            }
        }
    }

    /// Renders an anchored glass popover bubble above `anchor` with a subtle triangle pointer.
    /// Matches SwiftUI 27 `.popover`: smooth fade from `alpha = 0` with gentle `0.96 -> 1.0` settle.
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
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return Rect::default();
        }
        let base = Rect::new(
            (anchor.center_x() - width * 0.5).max(anchor.x - 4.0),
            anchor.y - height - 12.0 + (1.0 - p) * 6.0,
            width,
            height,
        );
        let r = scale_about_center(base, 0.96 + 0.04 * p);

        let pop_glass = ctx.theme.glass_for_role(glass_core::GlassSurfaceRole::Popover, ctx.is_dark);
        let pop_rad = ctx.theme.corner_radius_for(glass_core::GlassSurfaceRole::Popover).max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            r,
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
            let arrow_col = ctx.theme.resolve_role(glass_core::GlassSurfaceRole::Popover, ctx.is_dark).tint_color;
            if let Ok(ab) = engine.brush(arrow_col) {
                unsafe { engine.d2d_dc.FillGeometry(&geo, &ab, None) };
            }
            if let Ok(bb) = engine.brush(ctx.card_border()) {
                unsafe { engine.d2d_dc.DrawGeometry(&geo, &bb, 0.8, None) };
            }
        }

        draw_text(engine, title, Rect::new(r.x + 16.0, r.y + 12.0, r.w - 32.0, 20.0), 12.5, DWRITE_FONT_WEIGHT_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, body, Rect::new(r.x + 16.0, r.y + 34.0, r.w - 32.0, (r.h - 46.0).max(16.0)), 11.0, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
        engine.pop_opacity_layer(layer);
        engine.end_d2d();
        base
    }
}

pub struct GlassSheet;

impl GlassSheet {
    /// Renders a centered SwiftUI 27 modal `.sheet` over a soft dimmed scrim.
    /// Fades cleanly from `alpha = 0` with gentle rise (`+24 dp -> 0`) and zero overshoot.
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
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return (Rect::default(), Rect::default());
        }
        engine.begin_d2d(None, None);
        fill_rect(
            engine,
            Rect::new(0.0, 0.0, win_w, win_h),
            ColorF::rgba(0.0, 0.0, 0.0, (if ctx.is_dark { 0.42 } else { 0.18 }) * p),
        );
        engine.end_d2d();

        let base = Rect::new(
            (win_w - sheet_w) * 0.5,
            (win_h - sheet_h) * 0.5 + (1.0 - p) * 24.0,
            sheet_w,
            sheet_h,
        );
        let r = scale_about_center(base, 0.98 + 0.02 * p);

        let modal_glass = ctx.theme.glass_for_role(glass_core::GlassSurfaceRole::Modal, ctx.is_dark);
        let modal_rad = ctx.theme.corner_radius_for(glass_core::GlassSurfaceRole::Modal).max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            r,
            modal_rad,
            &modal_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        // Header band & separator
        draw_text(engine, title, Rect::new(r.x + 24.0, r.y + 20.0, r.w - 84.0, 24.0), 16.0, DWRITE_FONT_WEIGHT_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, subtitle, Rect::new(r.x + 24.0, r.y + 45.0, r.w - 84.0, 18.0), 11.5, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        fill_rect(engine, Rect::new(r.x + 20.0, r.y + 72.0, r.w - 40.0, 1.0), ctx.separator());

        // Solid readable inner content card inside the modal glass sheet
        let inner = Rect::new(r.x + 22.0, r.y + 86.0, r.w - 44.0, (r.h - 154.0).max(40.0));
        fill_rrect(engine, inner, 12.0, ctx.card_bg().with_alpha(if ctx.is_dark { 0.78 } else { 0.88 }));
        stroke_rrect(engine, inner, 12.0, ctx.card_border(), 1.0);
        draw_text(engine, body, Rect::new(inner.x + 16.0, inner.y + 14.0, inner.w - 32.0, inner.h - 28.0), 12.0, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
        engine.pop_opacity_layer(layer);
        engine.end_d2d();

        let close_r = Rect::new(r.right() - 196.0, r.bottom() - 52.0, 82.0, 32.0);
        let ok_r = Rect::new(r.right() - 104.0, r.bottom() - 52.0, 82.0, 32.0);
        GlassButton::draw_alpha(engine, ctx, close_r, "取消", None, GlassButtonStyle::Bordered, 1.0, false, p);
        GlassButton::draw_alpha(engine, ctx, ok_r, "完成", Some(Icon::Check), GlassButtonStyle::Prominent, 1.0, false, p);
        (close_r, ok_r)
    }
}

pub struct GlassAlert;

impl GlassAlert {
    /// Renders a centered SwiftUI 27 `.alert` dialog.
    /// Fades cleanly from `alpha = 0` with gentle `0.96 -> 1.0` settle and zero overshoot.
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
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return (Rect::default(), Rect::default());
        }
        engine.begin_d2d(None, None);
        fill_rect(
            engine,
            Rect::new(0.0, 0.0, win_w, win_h),
            ColorF::rgba(0.0, 0.0, 0.0, (if ctx.is_dark { 0.44 } else { 0.18 }) * p),
        );
        engine.end_d2d();

        let aw = 324.0;
        let ah = 186.0;
        let base = Rect::new((win_w - aw) * 0.5, (win_h - ah) * 0.5, aw, ah);
        let r = scale_about_center(base, 0.96 + 0.04 * p);

        let modal_glass = ctx.theme.glass_for_role(glass_core::GlassSurfaceRole::Modal, ctx.is_dark);
        let modal_rad = ctx.theme.corner_radius_for(glass_core::GlassSurfaceRole::Modal).max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            r,
            modal_rad,
            &modal_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        let icon_col = if destructive { ColorF::from_hex(0xEF4444) } else { ctx.accent };
        let badge = Rect::new(r.center_x() - 18.0, r.y + 18.0, 36.0, 36.0);
        fill_rrect(engine, badge, 18.0, icon_col.with_alpha(0.14));
        if let Ok(ib) = engine.brush(icon_col) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, if destructive { Icon::Warning } else { Icon::Info }, badge.center_x(), badge.center_y(), 18.0, 1.8, &ib);
        }
        draw_text(engine, title, Rect::new(r.x + 20.0, r.y + 62.0, r.w - 40.0, 22.0), 14.5, DWRITE_FONT_WEIGHT_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, message, Rect::new(r.x + 24.0, r.y + 88.0, r.w - 48.0, 38.0), 11.5, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
        engine.pop_opacity_layer(layer);
        engine.end_d2d();

        let bw = (r.w - 44.0 - 10.0) * 0.5;
        let by = r.bottom() - 48.0;
        let cancel_r = Rect::new(r.x + 22.0, by, bw, 32.0);
        let act_r = Rect::new(cancel_r.right() + 10.0, by, bw, 32.0);
        GlassButton::draw_alpha(engine, ctx, cancel_r, cancel_label, None, GlassButtonStyle::Bordered, 1.0, false, p);
        GlassButton::draw_alpha(
            engine,
            ctx,
            act_r,
            action_label,
            None,
            if destructive { GlassButtonStyle::Destructive } else { GlassButtonStyle::Prominent },
            1.0,
            false,
            p,
        );
        (cancel_r, act_r)
    }
}

pub struct GlassTooltip;

impl GlassTooltip {
    /// Measures `(width_dp, height_dp)` for a compact tooltip pill.
    pub fn measure(text: &str) -> (f32, f32) {
        ((text.chars().count() as f32 * 9.5 + 24.0).clamp(64.0, 260.0), 28.0)
    }

    /// Shared Direct2D renderer for OS-level floating `SmoothGlassPopup` tooltips.
    pub fn draw_raw(
        dc: &ID2D1DeviceContext,
        dwrite: &IDWriteFactory,
        r: Rect,
        text: &str,
        theme: &ThemeConfig,
        is_dark: bool,
    ) {
        raw_draw_text(dc, dwrite, text, r, 10.5, DWRITE_FONT_WEIGHT_MEDIUM, theme.text_primary(is_dark), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
    }

    /// Renders a compact capsule hover tooltip (`.help(_:)`) above `(anchor_x, anchor_y)`.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        anchor_x: f32,
        anchor_y: f32,
        text: &str,
        opacity: f32,
    ) {
        let op = opacity.clamp(0.0, 1.0);
        if op <= 0.01 || text.is_empty() {
            return;
        }
        let est_w = (text.chars().count() as f32 * 9.5 + 24.0).clamp(64.0, 260.0);
        let h = 28.0;
        let r = Rect::new((anchor_x - est_w * 0.5).max(8.0), (anchor_y - h - 10.0 + (1.0 - op) * 3.0).max(8.0), est_w, h);
        let pop_glass = ctx.theme.glass_for_role(glass_core::GlassSurfaceRole::Popover, ctx.is_dark);
        let pop_rad = ctx.theme.corner_radius_for(glass_core::GlassSurfaceRole::Popover).min(h * 0.5).max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            r,
            pop_rad,
            &pop_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            op,
        );
        engine.begin_d2d(None, None);
        draw_text(
            engine,
            text,
            r,
            10.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_primary().with_alpha(op),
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

        if t > 0.04 {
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

pub struct GlassConfirmationDialog;

impl GlassConfirmationDialog {
    /// SwiftUI `.confirmationDialog` action sheet with stacked glass action buttons + cancel.
    /// Returns `(action_rects, cancel_rect)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        win_w: f32,
        win_h: f32,
        title: &str,
        message: &str,
        actions: &[(&str, bool)], // (label, destructive)
        cancel_label: &str,
        anim_progress: f32,
    ) -> (Vec<Rect>, Rect) {
        let p = anim_progress.clamp(0.0, 1.0);
        if p <= 0.004 {
            return (Vec::new(), Rect::default());
        }
        engine.begin_d2d(None, None);
        fill_rect(
            engine,
            Rect::new(0.0, 0.0, win_w, win_h),
            ColorF::rgba(0.0, 0.0, 0.0, (if ctx.is_dark { 0.40 } else { 0.16 }) * p),
        );
        engine.end_d2d();

        let w = 312.0;
        let btn_h = 36.0;
        let gap = 8.0;
        let h = 84.0 + actions.len() as f32 * (btn_h + gap) + btn_h + 24.0;
        let base = Rect::new((win_w - w) * 0.5, win_h - h - 28.0 + (1.0 - p) * 20.0, w, h);
        let modal_glass = ctx.theme.glass_for_role(glass_core::GlassSurfaceRole::Modal, ctx.is_dark);
        let modal_rad = ctx.theme.corner_radius_for(glass_core::GlassSurfaceRole::Modal).max(0.0);
        engine.draw_glass_dp_alpha(
            ctx.overlay_backdrop,
            base,
            modal_rad,
            &modal_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
            p,
        );
        engine.begin_d2d(None, None);
        let layer = engine.push_opacity_layer(p);
        draw_text(engine, title, Rect::new(base.x + 18.0, base.y + 18.0, base.w - 36.0, 22.0), 13.5, DWRITE_FONT_WEIGHT_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, message, Rect::new(base.x + 20.0, base.y + 42.0, base.w - 40.0, 30.0), 11.0, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
        engine.pop_opacity_layer(layer);
        engine.end_d2d();

        let mut act_rects = Vec::with_capacity(actions.len());
        let mut y = base.y + 82.0;
        for (lbl, destructive) in actions {
            let r = Rect::new(base.x + 18.0, y, base.w - 36.0, btn_h);
            GlassButton::draw_alpha(
                engine,
                ctx,
                r,
                lbl,
                None,
                if *destructive { GlassButtonStyle::Destructive } else { GlassButtonStyle::Glass },
                1.0,
                false,
                p,
            );
            act_rects.push(r);
            y += btn_h + gap;
        }
        let cancel_r = Rect::new(base.x + 18.0, y + 4.0, base.w - 36.0, btn_h);
        GlassButton::draw_alpha(engine, ctx, cancel_r, cancel_label, None, GlassButtonStyle::Bordered, 1.0, false, p);
        (act_rects, cancel_r)
    }
}
