//! Core SwiftUI 27 form & typographic primitives:
//! - `GlassCheckbox`: `Toggle(isOn:).toggleStyle(.checkbox)`
//! - `GlassRadioGroup`: `Picker(.radioGroup)`
//! - `GlassTextEditor`: multi-line editable text area (reusing `TextInputState` & IMM32 IME)
//! - `GlassLabel`: icon + title (+ optional subtitle)
//! - `GlassKeyHint`: compact keyboard shortcut cap (`Ctrl+K`, `⌘K`)
//! - `GlassDivider`: hairline horizontal/vertical separator
//! - `GlassLink`: interactive accent link with trailing chevron

use glass_core::{
    best_contrast_foreground, BorderRole, ColorEnvironment, ColorF, ContrastPreference, Rect,
};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows_numerics::Vector2;

use crate::input::TextInputState;
use crate::primitives::{
    draw_icon, draw_text, fill_rect, fill_rrect, stroke_rrect, GlassContext, Icon,
};

pub struct GlassCheckbox;

impl GlassCheckbox {
    /// Renders a macOS / SwiftUI 27 checkbox row; returns the full row hit rect.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        y: f32,
        w: f32,
        label: &str,
        checked_t: f32,
        hovered: bool,
    ) -> Rect {
        let h = 24.0;
        let row = Rect::new(x, y, w, h);
        let box_sz = 16.0;
        let bx = Rect::new(x, y + (h - box_sz) * 0.5, box_sz, box_sz);
        let t = checked_t.clamp(0.0, 1.0);

        let high_contrast = ctx.contrast == ContrastPreference::Increased;
        let strong_border = if high_contrast {
            let mut env = ColorEnvironment::from_theme(ctx.theme, ctx.is_dark);
            env.contrast = ctx.contrast;
            Some(env.border(BorderRole::StrongBorder))
        } else {
            None
        };
        engine.begin_d2d(None, None);
        if t > 0.01 {
            let fill = ctx.accent.with_alpha(t);
            fill_rrect(engine, bx, 5.0, fill);
            if let Some(sb) = strong_border {
                stroke_rrect(engine, bx, 5.0, sb, 1.25);
            } else if t < 0.99 {
                stroke_rrect(engine, bx, 5.0, ctx.card_border().with_alpha(1.0 - t), 1.0);
            }
            let check_ink = best_contrast_foreground(ctx.accent).with_alpha(t);
            if let Ok(wb) = engine.brush(check_ink) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    Icon::Check,
                    bx.center_x(),
                    bx.center_y(),
                    10.5 * (0.7 + 0.3 * t),
                    2.0,
                    &wb,
                );
            }
        } else {
            let bg = if hovered {
                ctx.subtle_fill()
            } else if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.05)
            } else {
                ColorF::WHITE
            };
            fill_rrect(engine, bx, 5.0, bg);
            let bd = if let Some(sb) = strong_border {
                sb
            } else if hovered {
                ctx.accent.with_alpha(0.65)
            } else {
                ctx.txt_secondary().with_alpha(0.38)
            };
            stroke_rrect(engine, bx, 5.0, bd, if high_contrast { 1.25 } else { 1.1 });
        }

        draw_text(
            engine,
            label,
            Rect::new(bx.right() + 9.0, y, (w - box_sz - 9.0).max(0.0), h),
            glass_core::TypeScale::callout_dp(),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
        row
    }
}

pub struct GlassRadioGroup;

impl GlassRadioGroup {
    /// Renders a horizontal or vertical SwiftUI 27 `.radioGroup`; writes option hit rects into `out_rects`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        y: f32,
        w: f32,
        options: &[&str],
        selected_idx: usize,
        hovered_idx: Option<usize>,
        horizontal: bool,
        out_rects: &mut [Rect],
    ) {
        if options.is_empty() {
            return;
        }
        let item_h = 24.0;
        let slot_w = if horizontal {
            w / options.len() as f32
        } else {
            w
        };

        let high_contrast = ctx.contrast == ContrastPreference::Increased;
        let strong_border = if high_contrast {
            let mut env = ColorEnvironment::from_theme(ctx.theme, ctx.is_dark);
            env.contrast = ctx.contrast;
            Some(env.border(BorderRole::StrongBorder))
        } else {
            None
        };
        let dot_ink = best_contrast_foreground(ctx.accent);
        engine.begin_d2d(None, None);
        for (i, label) in options.iter().enumerate() {
            let r = if horizontal {
                Rect::new(x + i as f32 * slot_w, y, slot_w, item_h)
            } else {
                Rect::new(x, y + i as f32 * (item_h + 6.0), slot_w, item_h)
            };
            if i < out_rects.len() {
                out_rects[i] = r;
            }
            let sel = selected_idx == i;
            let hov = hovered_idx == Some(i);
            let cx = r.x + 8.0;
            let cy = r.center_y();
            let rad = 7.5;
            let ell = D2D1_ELLIPSE {
                point: Vector2 { X: cx, Y: cy },
                radiusX: rad,
                radiusY: rad,
            };
            let bg = if sel {
                ctx.accent
            } else if hov {
                ctx.subtle_fill()
            } else if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.05)
            } else {
                ColorF::WHITE
            };
            if let Ok(b) = engine.brush(bg) {
                unsafe { engine.d2d_dc.FillEllipse(&ell, &b) };
            }
            let ring_col = if let Some(sb) = strong_border {
                sb
            } else if sel {
                ctx.accent
            } else if hov {
                ctx.accent.with_alpha(0.60)
            } else {
                ctx.txt_secondary().with_alpha(0.38)
            };
            if let Ok(rb) = engine.brush(ring_col) {
                unsafe {
                    engine
                        .d2d_dc
                        .DrawEllipse(&ell, &rb, if high_contrast { 1.35 } else { 1.15 }, None)
                };
            }
            if sel {
                let inner = D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: 3.1,
                    radiusY: 3.1,
                };
                if let Ok(wb) = engine.brush(dot_ink) {
                    unsafe { engine.d2d_dc.FillEllipse(&inner, &wb) };
                }
            }
            draw_text(
                engine,
                label,
                Rect::new(r.x + 22.0, r.y, (r.w - 26.0).max(0.0), r.h),
                glass_core::TypeScale::callout_dp(),
                if sel {
                    DWRITE_FONT_WEIGHT_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                },
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        engine.end_d2d();
    }
}

pub struct GlassTextEditor;

impl GlassTextEditor {
    /// Multi-line SwiftUI 27 `TextEditor` reusing `TextInputState` with focus ring & character counter.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        state: &mut TextInputState,
        placeholder: &str,
        focused: bool,
        hovered: bool,
    ) {
        let radius = 12.0;
        let bg = if ctx.is_dark {
            if focused {
                ColorF::rgba(1.0, 1.0, 1.0, 0.08)
            } else {
                ColorF::rgba(1.0, 1.0, 1.0, 0.045)
            }
        } else if focused {
            ColorF::WHITE
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.028)
        };
        let border = if focused {
            ctx.accent
        } else if hovered {
            ctx.txt_secondary().with_alpha(0.35)
        } else {
            ctx.card_border()
        };

        engine.begin_d2d(None, None);
        if focused {
            stroke_rrect(
                engine,
                Rect::new(rect.x - 2.0, rect.y - 2.0, rect.w + 4.0, rect.h + 4.0),
                radius + 2.0,
                ctx.accent.with_alpha(0.18),
                2.5,
            );
        }
        fill_rrect(engine, rect, radius, bg);
        stroke_rrect(
            engine,
            rect,
            radius,
            border,
            if focused { 1.35 } else { 1.0 },
        );

        let pad = 12.0;
        let text_r = Rect::new(
            rect.x + pad,
            rect.y + 10.0,
            (rect.w - pad * 2.0).max(20.0),
            (rect.h - 28.0).max(20.0),
        );
        let (full, _, _, _) = state.render_string();
        if full.is_empty() {
            draw_text(
                engine,
                placeholder,
                text_r,
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                ctx.txt_secondary().with_alpha(0.75),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
                true,
            );
        } else {
            draw_text(
                engine,
                &full,
                text_r,
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
                true,
            );
        }
        if focused && state.caret_visible() {
            fill_rect(
                engine,
                Rect::new(
                    text_r.x + (full.chars().count() as f32 * 6.8).min(text_r.w - 4.0),
                    text_r.y + 2.0,
                    1.5,
                    14.0,
                ),
                ctx.accent,
            );
        }

        let count_txt = format!("{} 字", state.char_len());
        draw_text(
            engine,
            &count_txt,
            Rect::new(rect.x + pad, rect.bottom() - 20.0, rect.w - pad * 2.0, 16.0),
            9.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_secondary().with_alpha(0.68),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
    }
}

pub struct GlassLabel;

impl GlassLabel {
    /// SwiftUI `Label("Title", systemImage:)` with optional tinted badge backing.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        icon: Icon,
        title: &str,
        subtitle: Option<&str>,
        tint: Option<ColorF>,
    ) {
        let ic_col = tint.unwrap_or_else(|| ctx.accent);
        let badge = Rect::new(rect.x, rect.center_y() - 13.0, 26.0, 26.0);
        fill_rrect(
            engine,
            badge,
            7.0,
            ic_col.with_alpha(if ctx.is_dark { 0.20 } else { 0.12 }),
        );
        if let Ok(b) = engine.brush(ic_col) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                icon,
                badge.center_x(),
                badge.center_y(),
                13.5,
                1.75,
                &b,
            );
        }
        let tx = badge.right() + 10.0;
        let tw = (rect.right() - tx).max(0.0);
        if let Some(sub) = subtitle {
            draw_text(
                engine,
                title,
                Rect::new(tx, rect.y + 1.0, tw, 18.0),
                12.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            draw_text(
                engine,
                sub,
                Rect::new(tx, rect.y + 18.0, tw, 14.0),
                10.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                ctx.txt_secondary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        } else {
            draw_text(
                engine,
                title,
                Rect::new(tx, rect.y, tw, rect.h),
                12.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_primary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
    }
}

pub struct GlassKeyHint;

impl GlassKeyHint {
    /// Renders a crisp macOS-style keyboard shortcut key cap (e.g. `Ctrl+K`, `⌘B`).
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, text: &str) {
        fill_rrect(
            engine,
            rect,
            6.0,
            if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.08)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.055)
            },
        );
        stroke_rrect(engine, rect, 6.0, ctx.card_border(), 0.8);
        draw_text(
            engine,
            text,
            rect,
            9.5,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
}

pub struct GlassDivider;

impl GlassDivider {
    pub fn horizontal(engine: &GlassEngine, ctx: &GlassContext, x: f32, y: f32, w: f32) {
        fill_rect(engine, Rect::new(x, y, w, 1.0), ctx.separator());
    }

    pub fn vertical(engine: &GlassEngine, ctx: &GlassContext, x: f32, y: f32, h: f32) {
        fill_rect(engine, Rect::new(x, y, 1.0, h), ctx.separator());
    }
}

pub struct GlassLink;

impl GlassLink {
    /// Renders a SwiftUI `Link` text control with accent color and hover underline.
    pub fn draw(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, label: &str, hovered: bool) {
        draw_text(
            engine,
            label,
            Rect::new(rect.x, rect.y, (rect.w - 18.0).max(0.0), rect.h),
            11.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.accent,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        if let Ok(b) = engine.brush(ctx.accent) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::ChevronRight,
                rect.right() - 8.0,
                rect.center_y(),
                10.5,
                1.8,
                &b,
            );
        }
        if hovered {
            fill_rect(
                engine,
                Rect::new(rect.x, rect.bottom() - 4.0, (rect.w - 22.0).max(0.0), 1.0),
                ctx.accent.with_alpha(0.65),
            );
        }
    }
}

pub struct GlassLabeledContent;

impl GlassLabeledContent {
    /// SwiftUI `LabeledContent("Title") { value }` horizontal settings/inspector row.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: &str,
        value: &str,
        accent_value: bool,
    ) {
        let mid = rect.w * 0.56;
        draw_text(
            engine,
            label,
            Rect::new(rect.x, rect.y, mid, rect.h),
            11.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            value,
            Rect::new(rect.x + mid, rect.y, rect.w - mid, rect.h),
            11.5,
            if accent_value {
                DWRITE_FONT_WEIGHT_SEMI_BOLD
            } else {
                DWRITE_FONT_WEIGHT_NORMAL
            },
            if accent_value {
                ctx.accent
            } else {
                ctx.txt_secondary()
            },
            windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_TRAILING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
}

pub struct GlassFormSection;

impl GlassFormSection {
    /// SwiftUI `Form { Section(header:footer:) { ... } }` inset grouped container.
    /// Returns the inner content `Rect`.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        x: f32,
        y: f32,
        w: f32,
        body_h: f32,
        header: Option<&str>,
        footer: Option<&str>,
    ) -> Rect {
        let mut cy = y;
        if let Some(hdr) = header {
            draw_text(
                engine,
                hdr,
                Rect::new(x + 12.0, cy, w - 24.0, 18.0),
                10.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                ctx.txt_secondary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            cy += 22.0;
        }
        let body = Rect::new(x, cy, w, body_h);
        fill_rrect(
            engine,
            body,
            12.0,
            if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.04)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.025)
            },
        );
        stroke_rrect(engine, body, 12.0, ctx.card_border(), 1.0);
        if let Some(ftr) = footer {
            draw_text(
                engine,
                ftr,
                Rect::new(x + 12.0, body.bottom() + 4.0, w - 24.0, 18.0),
                9.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                ctx.txt_secondary().with_alpha(0.75),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
        body
    }
}

pub struct GlassSearchScopeBar;

impl GlassSearchScopeBar {
    /// SwiftUI `.searchScopes(_:scopes:)` compact scope filter bar attached beneath a search field.
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        scopes: &[&str],
        selected_idx: usize,
        out_rects: &mut [Rect],
    ) {
        if scopes.is_empty() {
            return;
        }
        fill_rrect(engine, rect, 8.0, ctx.subtle_fill());
        let sw = (rect.w - 4.0) / scopes.len() as f32;
        for (i, label) in scopes.iter().enumerate() {
            let sr = Rect::new(rect.x + 2.0 + i as f32 * sw, rect.y + 2.0, sw, rect.h - 4.0);
            if i < out_rects.len() {
                out_rects[i] = sr;
            }
            let sel = i == selected_idx;
            if sel {
                fill_rrect(
                    engine,
                    sr,
                    6.0,
                    if ctx.is_dark {
                        ColorF::rgba(1.0, 1.0, 1.0, 0.14)
                    } else {
                        ColorF::WHITE
                    },
                );
            }
            draw_text(
                engine,
                label,
                sr,
                10.5,
                if sel {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_MEDIUM
                },
                if sel {
                    ctx.txt_primary()
                } else {
                    ctx.txt_secondary()
                },
                DWRITE_TEXT_ALIGNMENT_CENTER,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
        }
    }
}
