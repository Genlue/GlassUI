//! Overlay Liquid Glass components (`GlassToast`, `GlassContextMenu`, `GlassCommandPalette`).

use glass_core::{ColorF, Rect};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::primitives::{draw_icon, draw_text, fill_rect, fill_rrect, scale_about_center, GlassContext, Icon};

pub struct GlassToast;

impl GlassToast {
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        base_rect: Rect,
        action_rect: Rect,
        message: &str,
        action_label: &str,
        anim_progress: f32,
    ) {
        if anim_progress <= 0.01 {
            return;
        }
        let p = anim_progress.clamp(0.0, 1.15);
        let y_off = (1.0 - p) * 24.0;
        let r = Rect::new(base_rect.x, base_rect.y + y_off, base_rect.w, base_rect.h);
        let act_r = Rect::new(action_rect.x, action_rect.y + y_off, action_rect.w, action_rect.h);

        engine.draw_glass_dp(ctx.overlay_backdrop, r, r.h * 0.5, &ctx.overlay_glass, ctx.is_dark, ctx.appears_active, true, (0.0, 0.0), None);
        engine.begin_d2d(None, None);
        if let Ok(ab) = engine.brush(ctx.accent) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Sparkle, r.x + 20.0, r.center_y(), 14.0, 1.8, &ab);
        }
        draw_text(engine, message, Rect::new(r.x + 36.0, r.y, r.w - 118.0, r.h), 11.5, DWRITE_FONT_WEIGHT_MEDIUM, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        fill_rrect(engine, act_r, 14.0, ctx.accent.with_alpha(0.14));
        draw_text(engine, action_label, act_r, 11.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, ctx.accent, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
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

pub struct GlassContextMenu;

impl GlassContextMenu {
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        base_rect: Rect,
        items: &[ContextMenuItem],
        hovered_idx: Option<usize>,
        anim_progress: f32,
    ) {
        if anim_progress <= 0.01 {
            return;
        }
        let p = anim_progress.clamp(0.0, 1.08);
        let m = scale_about_center(base_rect, 0.90 + 0.10 * p);
        engine.draw_glass_dp(ctx.overlay_backdrop, m, 14.0, &ctx.overlay_glass, ctx.is_dark, ctx.appears_active, true, (0.0, 0.0), None);
        engine.begin_d2d(None, None);

        let mut y = m.y + 10.0;
        for (i, item) in items.iter().enumerate() {
            if item.divider_before {
                fill_rect(engine, Rect::new(m.x + 14.0, y + 3.0, m.w - 28.0, 1.0), ctx.separator());
                y += 10.0;
            }
            let row = Rect::new(m.x + 8.0, y, m.w - 16.0, 36.0);
            if hovered_idx == Some(i) {
                fill_rrect(engine, row, 8.0, if item.destructive { ColorF::from_hex(0xEF4444).with_alpha(0.14) } else { ctx.accent.with_alpha(0.16) });
            }
            let fg = if item.destructive { ColorF::from_hex(0xEF4444) } else { ctx.txt_primary() };
            if let Ok(b) = engine.brush(fg) {
                draw_icon(&engine.d2d_dc, &engine.d2d_factory, item.icon, row.x + 18.0, row.center_y(), 14.5, 1.65, &b);
            }
            draw_text(engine, item.label, Rect::new(row.x + 36.0, row.y, row.w - 88.0, row.h), 12.0, DWRITE_FONT_WEIGHT_MEDIUM, fg, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
            draw_text(engine, item.shortcut, Rect::new(row.right() - 56.0, row.y, 46.0, row.h), 10.0, DWRITE_FONT_WEIGHT_NORMAL, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
            y += 40.0;
        }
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
        if anim_progress <= 0.01 {
            return;
        }
        let p = anim_progress.clamp(0.0, 1.06);
        engine.begin_d2d(None, None);
        fill_rect(engine, Rect::new(0.0, 0.0, win_w, win_h), ColorF::rgba(0.0, 0.0, 0.0, (if ctx.is_dark { 0.34 } else { 0.14 }) * p.min(1.0)));
        engine.end_d2d();

        let pr = scale_about_center(base_rect, 0.92 + 0.08 * p);
        engine.draw_glass_dp(ctx.overlay_backdrop, pr, 18.0, &ctx.overlay_glass, ctx.is_dark, ctx.appears_active, true, (0.0, 0.0), None);
        engine.begin_d2d(None, None);

        if let Ok(ab) = engine.brush(ctx.accent) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Search, pr.x + 28.0, pr.y + 28.0, 17.0, 2.0, &ab);
        }
        draw_text(engine, placeholder, Rect::new(pr.x + 48.0, pr.y + 10.0, pr.w - 110.0, 36.0), 14.0, DWRITE_FONT_WEIGHT_MEDIUM, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, "ESC", Rect::new(pr.right() - 56.0, pr.y + 16.0, 40.0, 24.0), 10.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        fill_rect(engine, Rect::new(pr.x + 14.0, pr.y + 52.0, pr.w - 28.0, 1.0), ctx.separator());

        for (i, entry) in entries.iter().enumerate() {
            let row = Rect::new(pr.x + 12.0, pr.y + 58.0 + i as f32 * 44.0, pr.w - 24.0, 38.0);
            let sel = selected_idx == i;
            if sel {
                fill_rrect(engine, row, 10.0, ctx.accent);
            }
            let fg = if sel { ColorF::WHITE } else { ctx.txt_primary() };
            if let Ok(b) = engine.brush(fg) {
                draw_icon(&engine.d2d_dc, &engine.d2d_factory, entry.icon, row.x + 20.0, row.center_y(), 15.0, 1.8, &b);
            }
            draw_text(engine, entry.label, Rect::new(row.x + 42.0, row.y, row.w - 110.0, row.h), 12.5, DWRITE_FONT_WEIGHT_MEDIUM, fg, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
            draw_text(engine, entry.hint, Rect::new(row.right() - 72.0, row.y, 60.0, row.h), 10.5, DWRITE_FONT_WEIGHT_NORMAL, if sel { ColorF::rgba(1.0, 1.0, 1.0, 0.85) } else { ctx.txt_secondary() }, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        }
        engine.end_d2d();
    }
}
