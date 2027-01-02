//! SwiftUI 27 `.buttonStyle(.glass)` / `.glassProminent` / `GlassIconButton`.
//!
//! 1:1 mapping:
//! - macOS SwiftUI 27: `Button(...).buttonStyle(.glass)` / `.buttonStyle(.glassProminent)`
//! - Android miuix-glass: `GlassIconButton` / `GlassFloatingActionButton`

use glass_core::{
    resolve_component_style, ColorEnvironment, ColorF, ComponentInteractionState,
    ComponentSemantic, ContrastPreference, GlassSurfaceRole, Rect, StatusRole,
};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};

use crate::primitives::{
    draw_icon, draw_text, fill_rrect, press_intensity, press_veil, scale_about_center,
    stroke_rrect, GlassContext, Icon,
};
use crate::response::Response;

/// Horizontal title alignment inside a `GlassButton` (see [`ButtonOptions::content_align`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonContentAlign {
    /// Title centred in its text slot (the historical default).
    Center,
    /// Title left-aligned after the leading icon — for list/row style buttons such as
    /// "leading icon + title + trailing chevron".
    Leading,
}

/// Pure content geometry of a `GlassButton` returned by [`GlassButton::content_rects`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonContentRects {
    /// 13.5 dp square centred on the leading icon; `Rect::default()` when the button has no
    /// leading icon.
    pub icon: Rect,
    /// Text layout rect handed to DirectWrite.
    pub text: Rect,
    /// 13.5 dp square centred on the trailing accessory icon; `Rect::default()` when the
    /// button has no trailing icon.
    pub trailing: Rect,
    /// Resolved horizontal text alignment (`Leading` for leading rows, `Center` otherwise).
    pub align: ButtonContentAlign,
}

/// Options builder for `GlassButton`. Replaces the eight positional arguments while
/// preserving defaults (Glass style, press_scale 1.0 = rest, enabled, fully opaque).
/// A pressed button swells (`press_scale > 1.0`, default `1.085`) before springing back to `1.0`.
#[derive(Debug, Clone, Copy)]
pub struct ButtonOptions<'a> {
    pub label: &'a str,
    pub icon: Option<Icon>,
    /// Optional trailing accessory icon (for example `Icon::ChevronRight`) drawn in a 13.5 dp
    /// square centred 16 dp from the button's right edge.
    pub trailing_icon: Option<Icon>,
    /// Title alignment; default [`ButtonContentAlign::Center`] (historical behaviour).
    pub content_align: ButtonContentAlign,
    pub style: GlassButtonStyle,
    pub press_scale: f32,
    pub hovered: bool,
    pub focused: bool,
    pub enabled: bool,
    pub opacity: f32,
    /// Opacity multiplier applied to a disabled button that is still drawn (default `0.42`).
    /// The effective alpha is `opacity * disabled_opacity`, clamped inside `GlassButton::draw_with`.
    pub disabled_opacity: f32,
}

impl<'a> ButtonOptions<'a> {
    pub const fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            trailing_icon: None,
            content_align: ButtonContentAlign::Center,
            style: GlassButtonStyle::Glass,
            press_scale: 1.0,
            hovered: false,
            focused: false,
            enabled: true,
            opacity: 1.0,
            disabled_opacity: 0.42,
        }
    }
    pub const fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Sets the trailing accessory icon (drawn after the title, right-aligned).
    pub const fn trailing_icon(mut self, icon: Icon) -> Self {
        self.trailing_icon = Some(icon);
        self
    }
    /// Sets the title alignment (`Center` default, or `Leading` for row-style buttons).
    pub const fn content_align(mut self, align: ButtonContentAlign) -> Self {
        self.content_align = align;
        self
    }
    /// Convenience toggle: `true` = [`ButtonContentAlign::Leading`], `false` = `Center`.
    pub const fn leading_text(mut self, leading: bool) -> Self {
        self.content_align = if leading {
            ButtonContentAlign::Leading
        } else {
            ButtonContentAlign::Center
        };
        self
    }
    pub const fn style(mut self, style: GlassButtonStyle) -> Self {
        self.style = style;
        self
    }
    /// Press swell factor: `1.0` = rest, `> 1.0` = pressed/expanded (default press is
    /// `PressFeedback::scale_for_depth(0.085)` → `1.085`; `press_intensity` reads `scale - 1.0`).
    pub const fn press_scale(mut self, scale: f32) -> Self {
        self.press_scale = scale;
        self
    }
    pub const fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }
    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub const fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }
    /// Sets the opacity multiplier used while the button is disabled (default `0.42`).
    pub const fn disabled_opacity(mut self, disabled_opacity: f32) -> Self {
        self.disabled_opacity = disabled_opacity;
        self
    }
}

/// Options builder for `GlassIconButton`.
#[derive(Debug, Clone, Copy)]
pub struct IconButtonOptions {
    pub icon: Icon,
    pub accent_override: Option<ColorF>,
    pub prominent: bool,
    pub press_scale: f32,
    pub hovered: bool,
    pub draw_surface: bool,
    pub enabled: bool,
    /// Explicit surface corner radius in dp (`Some(r)` is clamped to `0..=min(w, h) / 2`, so
    /// `Some(0.0)` gives a square, `Some(10.0)` a rounded square and a large value a circle).
    /// `None` (default) keeps the `Chrome` role radius, which is pixel-identical to the
    /// historical circular/capsule output.
    pub radius: Option<f32>,
    /// Glyph size in dp; `None` (default) uses the SwiftUI 27 inline icon scale (20 dp;
    /// stroke widths scale proportionally with the size).
    pub icon_size: Option<f32>,
}

/// Default glyph size (dp) of `GlassIconButton` — `IconScale::inline_dp()` (16.2 dp box at
/// the default UI scale 1.0; follows [`glass_core::set_ui_scale`]).
#[inline]
pub fn icon_button_icon_size_dp() -> f32 {
    glass_core::IconScale::inline_dp()
}

impl IconButtonOptions {
    pub const fn new(icon: Icon) -> Self {
        Self {
            icon,
            accent_override: None,
            prominent: false,
            press_scale: 1.0,
            hovered: false,
            draw_surface: true,
            enabled: true,
            radius: None,
            icon_size: None,
        }
    }
    /// Sets an explicit surface corner radius in dp (clamped to `min(w, h) / 2`).
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }
    /// Sets the glyph size in dp (default `icon_button_icon_size_dp()`, 20 dp).
    pub const fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = Some(icon_size);
        self
    }
    pub const fn accent(mut self, color: ColorF) -> Self {
        self.accent_override = Some(color);
        self
    }
    pub const fn prominent(mut self, prominent: bool) -> Self {
        self.prominent = prominent;
        self
    }
    /// Press swell factor: `1.0` = rest, `> 1.0` = pressed/expanded (default press is
    /// `PressFeedback::scale_for_depth(0.085)` → `1.085`; `press_intensity` reads `scale - 1.0`).
    pub const fn press_scale(mut self, scale: f32) -> Self {
        self.press_scale = scale;
        self
    }
    pub const fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }
    pub const fn draw_surface(mut self, draw_surface: bool) -> Self {
        self.draw_surface = draw_surface;
        self
    }
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlassButtonStyle {
    /// SwiftUI `.buttonStyle(.glass)` — clear liquid glass pill with pure top/bottom highlight.
    Glass,
    /// SwiftUI `.buttonStyle(.glassProminent)` — accent-tinted liquid glass (exempt from auto-contrast!).
    Prominent,
    /// Clean bordered neutral button inside solid forms.
    Bordered,
    /// Destructive semantic button (exempt from auto-contrast).
    Destructive,
}

pub struct GlassButton;

impl GlassButton {
    /// Options-builder entry point returning a uniform `Response`.
    ///
    /// - Enabled: painted at `options.opacity`; the response reports hover/press state.
    /// - Disabled: still painted, weakened by `options.opacity * options.disabled_opacity`
    ///   without hover/press feedback.
    ///
    /// Disabled buttons always report `hovered = false` and `pressed = false`, so hosts never
    /// treat a disabled button as interactive regardless of the hovered/press_scale options.
    pub fn draw_with(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        options: ButtonOptions<'_>,
    ) -> Response {
        if options.enabled {
            Self::paint(
                engine,
                ctx,
                rect,
                options.label,
                options.icon,
                options.trailing_icon,
                options.content_align,
                options.style,
                options.press_scale,
                options.hovered,
                options.focused,
                options.opacity,
            );
        } else {
            // Draw the disabled button as a weakened, non-interactive pill: ignore hover and
            // press-state visuals so it never looks clickable.
            Self::paint(
                engine,
                ctx,
                rect,
                options.label,
                options.icon,
                options.trailing_icon,
                options.content_align,
                options.style,
                1.0,
                false,
                false,
                options.opacity * options.disabled_opacity,
            );
        }
        Response::new(rect)
            .hovered(options.enabled && options.hovered)
            .pressed(options.enabled && press_intensity(options.press_scale) > 0.05)
    }

    /// Pure content geometry: leading icon box, title rect and trailing icon box for `rect`.
    ///
    /// Shared by `draw_button_content` and hosts that need the title rect without a GPU.
    /// With [`ButtonContentAlign::Center`], no trailing icon and no leading icon the title
    /// rect is the full button rect; with a leading icon it is
    /// `(rect.x + 26, rect.y, max(rect.w - 34, 0), rect.h)` — both pixel-identical to the
    /// historical renderer. `Leading` rows start the title at `rect.x + 14` (no leading icon)
    /// or `rect.x + 26` (leading icon) and reserve 34 dp on the right for a trailing icon
    /// (12 dp otherwise). Icon boxes are 18 dp squares centred 16 dp from the left / right
    /// edge; absent icons report `Rect::default()`.
    pub fn content_rects(
        rect: Rect,
        has_icon: bool,
        has_trailing: bool,
        align: ButtonContentAlign,
    ) -> ButtonContentRects {
        let icon_box: f32 = glass_core::IconScale::button_glyph_box_dp();
        let cy = rect.center_y();
        let icon = if has_icon {
            Rect::new(
                rect.x + 16.0 - icon_box * 0.5,
                cy - icon_box * 0.5,
                icon_box,
                icon_box,
            )
        } else {
            Rect::default()
        };
        let trailing = if has_trailing {
            Rect::new(
                rect.right() - 16.0 - icon_box * 0.5,
                cy - icon_box * 0.5,
                icon_box,
                icon_box,
            )
        } else {
            Rect::default()
        };
        let (text, resolved) = match (align, has_trailing) {
            // Historical centred layout, kept bit-for-bit identical.
            (ButtonContentAlign::Center, false) => {
                let text = if has_icon {
                    Rect::new(rect.x + 26.0, rect.y, (rect.w - 34.0).max(0.0), rect.h)
                } else {
                    rect
                };
                (text, ButtonContentAlign::Center)
            }
            // Centred title with a trailing accessory: reserve symmetric-ish side slots.
            (ButtonContentAlign::Center, true) => {
                let left = if has_icon { 26.0 } else { 34.0 };
                (
                    Rect::new(
                        rect.x + left,
                        rect.y,
                        (rect.w - left - 34.0).max(0.0),
                        rect.h,
                    ),
                    ButtonContentAlign::Center,
                )
            }
            // Row-style leading title with optional trailing accessory.
            (ButtonContentAlign::Leading, _) => {
                let left = if has_icon { 26.0 } else { 14.0 };
                let right = if has_trailing { 34.0 } else { 12.0 };
                (
                    Rect::new(
                        rect.x + left,
                        rect.y,
                        (rect.w - left - right).max(0.0),
                        rect.h,
                    ),
                    ButtonContentAlign::Leading,
                )
            }
        };
        ButtonContentRects {
            icon,
            text,
            trailing,
            align: resolved,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        label: &str,
        icon: Option<Icon>,
        trailing_icon: Option<Icon>,
        content_align: ButtonContentAlign,
        style: GlassButtonStyle,
        press_scale: f32,
        hovered: bool,
        focused: bool,
        opacity: f32,
    ) {
        let op = opacity.clamp(0.0, 1.0);
        if op <= 0.004 {
            return;
        }
        let press_t = press_intensity(press_scale);
        let r = scale_about_center(rect, press_scale);
        let rad = ctx.corner_radius(GlassSurfaceRole::Chrome, r);

        let mut env = ColorEnvironment::from_theme(ctx.theme, ctx.is_dark);
        env.tint_override = Some(ctx.accent);
        env.contrast = ctx.contrast;
        let semantic = match style {
            GlassButtonStyle::Glass => ComponentSemantic::Secondary,
            GlassButtonStyle::Prominent => ComponentSemantic::Prominent,
            GlassButtonStyle::Bordered => ComponentSemantic::Bordered,
            GlassButtonStyle::Destructive => ComponentSemantic::Destructive,
        };
        let state = if focused {
            ComponentInteractionState::Focused
        } else if press_t > 0.01 {
            ComponentInteractionState::Pressed
        } else if hovered {
            ComponentInteractionState::Hovered
        } else {
            ComponentInteractionState::Normal
        };
        let resolved = resolve_component_style(semantic, state, &env);
        let high_contrast = ctx.contrast == ContrastPreference::Increased;

        match style {
            GlassButtonStyle::Glass => {
                let tint = if hovered || press_t > 0.01 {
                    ctx.tint.with_alpha(
                        (ctx.tint.a + (if hovered { 0.08 } else { 0.0 }) + 0.14 * press_t).min(1.0),
                    )
                } else {
                    ctx.tint
                };
                engine.draw_glass_dp_alpha(
                    ctx.backdrop,
                    r,
                    rad,
                    &ctx.glass,
                    ctx.is_dark,
                    ctx.appears_active,
                    true,
                    (0.0, 0.0),
                    Some(tint),
                    op,
                );
                if press_t > 0.01 {
                    engine.begin_d2d(None, None);
                    let veil = press_veil(ctx.is_dark, press_t);
                    fill_rrect(engine, r, rad, veil.with_alpha(veil.a * op));
                    engine.end_d2d();
                }
                if high_contrast {
                    if let Some(border) = resolved.border {
                        engine.begin_d2d(None, None);
                        stroke_rrect(engine, r, rad, border.with_alpha(border.a * op), 1.25);
                        engine.end_d2d();
                    }
                }
                let fg = resolved.foreground.with_alpha(resolved.foreground.a * op);
                draw_button_content(
                    engine,
                    r,
                    label,
                    icon,
                    trailing_icon,
                    content_align,
                    fg,
                    false,
                );
            }
            GlassButtonStyle::Prominent => {
                let prom = ctx
                    .glass
                    .with_tint(ctx.accent.with_alpha(0.86))
                    .with_lens(18.0, 16.0, false, 0.0)
                    .with_interactive(true);
                let eff_alpha = if ctx.appears_active {
                    ((if hovered { 0.94 } else { 0.86 }) + 0.10 * press_t).min(1.0)
                } else {
                    0.72
                };
                engine.draw_glass_dp_alpha(
                    ctx.backdrop,
                    r,
                    rad,
                    &prom,
                    ctx.is_dark,
                    ctx.appears_active,
                    true,
                    (0.0, 0.0),
                    Some(ctx.accent.with_alpha(eff_alpha)),
                    op,
                );
                if press_t > 0.01 {
                    engine.begin_d2d(None, None);
                    fill_rrect(
                        engine,
                        r,
                        rad,
                        ColorF::rgba(0.0, 0.0, 0.0, 0.14 * press_t * op),
                    );
                    engine.end_d2d();
                }
                let fg = resolved.foreground.with_alpha(resolved.foreground.a * op);
                draw_button_content(
                    engine,
                    r,
                    label,
                    icon,
                    trailing_icon,
                    content_align,
                    fg,
                    true,
                );
            }
            GlassButtonStyle::Bordered => {
                engine.begin_d2d(None, None);
                let base_bg = if high_contrast {
                    resolved.background
                } else if hovered {
                    if ctx.is_dark {
                        ColorF::rgba(1.0, 1.0, 1.0, 0.12)
                    } else {
                        ColorF::rgba(0.0, 0.0, 0.0, 0.08)
                    }
                } else {
                    ctx.subtle_fill()
                };
                let bg = base_bg.with_alpha((base_bg.a + 0.10 * press_t).min(1.0));
                fill_rrect(engine, r, rad, bg.with_alpha(bg.a * op));
                let (bd, bd_w) = if high_contrast {
                    (resolved.border.unwrap_or_else(|| ctx.card_border()), 1.25)
                } else {
                    (ctx.card_border(), 1.0)
                };
                stroke_rrect(engine, r, rad, bd.with_alpha(bd.a * op), bd_w);
                engine.end_d2d();
                let fg = resolved.foreground;
                draw_button_content(
                    engine,
                    r,
                    label,
                    icon,
                    trailing_icon,
                    content_align,
                    fg.with_alpha(fg.a * op),
                    false,
                );
            }
            GlassButtonStyle::Destructive => {
                let red = env.status(StatusRole::Danger);
                let alpha = ((if hovered { 0.24 } else { 0.16 }) + 0.16 * press_t).min(1.0);
                let d_glass = ctx.glass.with_tint(red.with_alpha(alpha));
                engine.draw_glass_dp_alpha(
                    ctx.backdrop,
                    r,
                    rad,
                    &d_glass,
                    ctx.is_dark,
                    ctx.appears_active,
                    true,
                    (0.0, 0.0),
                    Some(red.with_alpha(alpha)),
                    op,
                );
                if press_t > 0.01 {
                    engine.begin_d2d(None, None);
                    fill_rrect(engine, r, rad, red.with_alpha(0.10 * press_t * op));
                    engine.end_d2d();
                }
                draw_button_content(
                    engine,
                    r,
                    label,
                    icon,
                    trailing_icon,
                    content_align,
                    red.with_alpha(op),
                    true,
                );
            }
        }
        // High-contrast border (non-Bordered styles already handled inside Bordered) and focus ring
        // are rendered directly at the scaled geometry `r` instead of double-drawing upstream.
        let need_hc_stroke = high_contrast && !matches!(style, GlassButtonStyle::Bordered);
        let focus_ring = resolved.focus_ring;
        if need_hc_stroke || focus_ring.is_some() {
            engine.begin_d2d(None, None);
            if need_hc_stroke {
                if let Some(hc_border) = resolved.border {
                    stroke_rrect(engine, r, rad, hc_border.with_alpha(hc_border.a * op), 1.25);
                }
            }
            if let Some(ring) = focus_ring {
                stroke_rrect(engine, r, rad, ring.with_alpha(ring.a * op), 1.5);
            }
            engine.end_d2d();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_options_disabled_defaults_and_builders() {
        let defaults = ButtonOptions::new("Save");
        assert_eq!(defaults.label, "Save");
        assert!(defaults.enabled);
        assert_eq!(defaults.opacity, 1.0);
        assert_eq!(defaults.disabled_opacity, 0.42);
        assert_eq!(defaults.icon, None);
        assert_eq!(defaults.style, GlassButtonStyle::Glass);
        assert_eq!(defaults.press_scale, 1.0);
        assert!(!defaults.hovered);

        let custom = ButtonOptions::new("Delete")
            .enabled(false)
            .opacity(0.8)
            .disabled_opacity(0.25)
            .hovered(true);
        assert!(!custom.enabled);
        assert_eq!(custom.opacity, 0.8);
        assert_eq!(custom.disabled_opacity, 0.25);
        assert!(custom.hovered);
        // Effective disabled alpha is the product of the two opacity knobs.
        assert!((custom.opacity * custom.disabled_opacity - 0.2).abs() < 1e-6);

        // Builders are const-usable and preserve the other defaults.
        const CONST_DISABLED: ButtonOptions<'static> =
            ButtonOptions::new("x").disabled_opacity(0.3);
        assert_eq!(CONST_DISABLED.disabled_opacity, 0.3);
        assert!(CONST_DISABLED.enabled);
        // Layout additions default to the historical centered, no-accessory button.
        assert_eq!(defaults.trailing_icon, None);
        assert_eq!(defaults.content_align, ButtonContentAlign::Center);
        assert_eq!(CONST_DISABLED.trailing_icon, None);
        assert_eq!(CONST_DISABLED.content_align, ButtonContentAlign::Center);
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn button_default_content_rects_match_the_legacy_centered_layout() {
        let r = Rect::new(20.0, 40.0, 200.0, 36.0);
        // No icon, centered, no trailing: title uses the whole button rect (legacy).
        let plain = GlassButton::content_rects(r, false, false, ButtonContentAlign::Center);
        assert_eq!(plain.text, r);
        assert_eq!(plain.icon, Rect::default());
        assert_eq!(plain.trailing, Rect::default());
        assert_eq!(plain.align, ButtonContentAlign::Center);

        // Leading icon: icon centre at (r.x + 16, cy), text at (r.x + 26, y, w - 34, h).
        let with_icon = GlassButton::content_rects(r, true, false, ButtonContentAlign::Center);
        assert_eq!(with_icon.text, Rect::new(46.0, 40.0, 166.0, 36.0));
        assert!(close(with_icon.icon.center_x(), 36.0));
        assert!(close(with_icon.icon.center_y(), 58.0));
        assert!(close(with_icon.icon.w, glass_core::IconScale::button_glyph_box_dp()));
        assert!(close(with_icon.icon.h, glass_core::IconScale::button_glyph_box_dp()));
        assert_eq!(with_icon.trailing, Rect::default());
        assert_eq!(with_icon.align, ButtonContentAlign::Center);

        // Narrow buttons never produce negative text widths.
        let tiny = Rect::new(0.0, 0.0, 20.0, 30.0);
        assert_eq!(
            GlassButton::content_rects(tiny, true, false, ButtonContentAlign::Center)
                .text
                .w,
            0.0
        );
    }

    #[test]
    fn button_leading_row_layout_places_title_left_and_accessory_right() {
        let r = Rect::new(20.0, 40.0, 260.0, 36.0);
        let row = ButtonOptions::new("收藏的地点")
            .icon(Icon::Map)
            .trailing_icon(Icon::ChevronRight)
            .leading_text(true);
        assert_eq!(row.content_align, ButtonContentAlign::Leading);
        assert_eq!(row.trailing_icon, Some(Icon::ChevronRight));

        let g = GlassButton::content_rects(
            r,
            row.icon.is_some(),
            row.trailing_icon.is_some(),
            row.content_align,
        );
        assert_eq!(g.align, ButtonContentAlign::Leading);
        // Leading icon at x + 16, title starts at x + 26 and stops 34 dp before the right edge.
        assert!(close(g.icon.center_x(), 36.0));
        assert_eq!(g.text, Rect::new(46.0, 40.0, 200.0, 36.0));
        // Trailing accessory centred 16 dp from the right edge.
        assert!(close(g.trailing.center_x(), 264.0));
        assert!(close(g.trailing.center_y(), 58.0));

        // Leading title without icons: 14 dp left inset, 12 dp right inset.
        let text_only = GlassButton::content_rects(r, false, false, ButtonContentAlign::Leading);
        assert_eq!(text_only.text, Rect::new(34.0, 40.0, 234.0, 36.0));
        assert_eq!(text_only.icon, Rect::default());
        assert_eq!(text_only.trailing, Rect::default());

        // Centered + trailing reserves a right slot but keeps text centered.
        let centered = GlassButton::content_rects(r, true, true, ButtonContentAlign::Center);
        assert_eq!(centered.align, ButtonContentAlign::Center);
        assert_eq!(centered.text, Rect::new(46.0, 40.0, 200.0, 36.0));
        assert!(close(centered.trailing.center_x(), 264.0));

        // `content_align` is the explicit equivalent of `leading_text`, and both are const.
        const ROW: ButtonOptions<'static> = ButtonOptions::new("x")
            .leading_text(true)
            .trailing_icon(Icon::ChevronRight);
        const EXPLICIT: ButtonOptions<'static> =
            ButtonOptions::new("x").content_align(ButtonContentAlign::Leading);
        assert_eq!(ROW.content_align, EXPLICIT.content_align);
        assert_eq!(ROW.trailing_icon, Some(Icon::ChevronRight));
        assert_eq!(
            ButtonOptions::new("x").leading_text(false).content_align,
            ButtonContentAlign::Center
        );
    }

    #[test]
    fn icon_button_options_expose_radius_and_icon_size_with_identical_defaults() {
        let defaults = IconButtonOptions::new(Icon::Plus);
        assert_eq!(defaults.radius, None);
        assert_eq!(defaults.icon_size, None);
        assert!(defaults.draw_surface);
        assert!(defaults.enabled);
        assert!(defaults.accent_override.is_none());

        let custom = IconButtonOptions::new(Icon::Plus)
            .radius(12.0)
            .icon_size(20.0)
            .prominent(true)
            .hovered(true);
        assert_eq!(custom.radius, Some(12.0));
        assert_eq!(custom.icon_size, Some(20.0));

        const CONST_CUSTOM: IconButtonOptions = IconButtonOptions::new(Icon::Close)
            .radius(0.0)
            .icon_size(10.0);
        assert_eq!(CONST_CUSTOM.radius, Some(0.0));
        assert_eq!(CONST_CUSTOM.icon_size, Some(10.0));

        // Explicit radius is clamped to 0..=min(w, h) / 2 (0 = square, half = circle).
        let r = Rect::new(0.0, 0.0, 44.0, 36.0);
        assert!(close(icon_button_radius(r, 10.0), 10.0));
        assert!(close(
            icon_button_radius(Rect::new(0.0, 0.0, 44.0, 44.0), 999.0),
            22.0
        ));
        assert!(close(icon_button_radius(r, -4.0), 0.0));
        assert!(close(icon_button_radius(r, f32::NAN), 0.0));
        assert!(close(
            icon_button_radius(Rect::new(0.0, 0.0, 0.0, 36.0), 8.0),
            0.0
        ));
        // R8 shape rule: a square icon button is a perfect circle, whatever the radius knob.
        for requested in [0.0, 6.0, 12.0, 18.0, 19.0, 40.0, f32::NAN, -3.0] {
            assert!(close(
                icon_button_radius(Rect::new(0.0, 0.0, 38.0, 38.0), requested),
                19.0
            ));
        }
        // Press swell keeps it square (uniform scale about the centre) -> still a circle.
        let press = 1.085_f32;
        assert!(close(
            icon_button_radius(
                Rect::new(0.0, 0.0, 38.0 * press, 38.0 * press),
                12.0
            ),
            19.0 * press
        ));
        // Default radius path (no explicit radius) resolves Chrome's role radius through
        // `GlassContext::corner_radius`, which applies the same square -> circle rule.

        // Default icon size is the inline icon scale (18 dp box, R8 harmonisation);
        // invalid explicit sizes fall back to it.
        assert_eq!(icon_button_icon_size_dp(), glass_core::IconScale::inline_dp());
        assert_eq!(icon_button_icon_size_dp(), 16.2);
        assert_eq!(icon_button_icon_size(f32::NAN), 16.2);
        assert_eq!(icon_button_icon_size(0.0), 16.2);
        assert_eq!(icon_button_icon_size(-3.0), 16.2);
        assert_eq!(icon_button_icon_size(22.0), 22.0);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_button_content(
    engine: &GlassEngine,
    r: Rect,
    label: &str,
    icon: Option<Icon>,
    trailing_icon: Option<Icon>,
    align: ButtonContentAlign,
    color: ColorF,
    bold: bool,
) {
    // Single geometry source: the same pure function hosts can call for layout.
    let layout = GlassButton::content_rects(r, icon.is_some(), trailing_icon.is_some(), align);
    engine.begin_d2d(None, None);
    // SwiftUI 27 bold type: prominent labels go Bold, regular labels SemiBold.
    let wt = if bold {
        DWRITE_FONT_WEIGHT_BOLD
    } else {
        DWRITE_FONT_WEIGHT_SEMI_BOLD
    };
    if let Some(ic) = icon {
        if let Ok(b) = engine.brush(color) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                ic,
                layout.icon.center_x(),
                layout.icon.center_y(),
                glass_core::IconScale::button_glyph_dp(),
                1.9,
                &b,
            );
        }
    }
    draw_text(
        engine,
        label,
        layout.text,
        glass_core::TypeScale::callout_dp(),
        wt,
        color,
        match layout.align {
            ButtonContentAlign::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
            ButtonContentAlign::Leading => DWRITE_TEXT_ALIGNMENT_LEADING,
        },
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    if let Some(trailing) = trailing_icon {
        if let Ok(b) = engine.brush(color) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                trailing,
                layout.trailing.center_x(),
                layout.trailing.center_y(),
                glass_core::IconScale::button_glyph_dp(),
                1.9,
                &b,
            );
        }
    }
    engine.end_d2d();
}

pub struct GlassIconButton;

impl GlassIconButton {
    /// Options-builder entry point returning a uniform `Response`.
    pub fn draw_with(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        options: IconButtonOptions,
    ) -> Response {
        if options.enabled {
            Self::draw_full(
                engine,
                ctx,
                rect,
                options.icon,
                options.accent_override,
                options.prominent,
                options.press_scale,
                options.hovered,
                options.draw_surface,
                options.radius,
                options.icon_size,
            );
        }
        Response::new(rect)
            .hovered(options.enabled && options.hovered)
            .pressed(options.enabled && press_intensity(options.press_scale) > 0.05)
    }

    /// Shared renderer behind [`Self::draw_with`].
    #[allow(clippy::too_many_arguments)]
    fn draw_full(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        icon: Icon,
        accent_override: Option<ColorF>,
        prominent: bool,
        press_scale: f32,
        hovered: bool,
        draw_surface: bool,
        radius: Option<f32>,
        icon_size: Option<f32>,
    ) {
        let press_t = press_intensity(press_scale);
        let r = scale_about_center(rect, press_scale);
        let rad = match radius {
            Some(radius) => icon_button_radius(r, radius),
            None => ctx.corner_radius(GlassSurfaceRole::Chrome, r),
        };
        let default_size = icon_button_icon_size_dp();
        let size = icon_size.map_or(default_size, icon_button_icon_size);
        // Stroke widths below are authored for the default glyph and scale with the glyph.
        let stroke_scale = size / default_size;

        if draw_surface {
            if prominent {
                let c = accent_override.unwrap_or(ctx.accent);
                let prom = ctx
                    .glass
                    .with_tint(c.with_alpha(0.86))
                    .with_lens(18.0, 16.0, false, 0.0)
                    .with_interactive(true);
                engine.draw_glass_dp(
                    ctx.backdrop,
                    r,
                    rad,
                    &prom,
                    ctx.is_dark,
                    ctx.appears_active,
                    true,
                    (0.0, 0.0),
                    Some(c.with_alpha(if ctx.appears_active {
                        (0.88 + 0.10 * press_t).min(1.0)
                    } else {
                        0.72
                    })),
                );
                if press_t > 0.01 {
                    engine.begin_d2d(None, None);
                    fill_rrect(engine, r, rad, ColorF::rgba(0.0, 0.0, 0.0, 0.14 * press_t));
                    engine.end_d2d();
                }
            } else {
                let tint = if hovered || press_t > 0.01 {
                    ctx.tint.with_alpha(
                        (ctx.tint.a + (if hovered { 0.08 } else { 0.0 }) + 0.14 * press_t).min(1.0),
                    )
                } else {
                    ctx.tint
                };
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
                if press_t > 0.01 {
                    engine.begin_d2d(None, None);
                    fill_rrect(engine, r, rad, press_veil(ctx.is_dark, press_t));
                    engine.end_d2d();
                }
            }
        }

        if prominent {
            engine.begin_d2d(None, None);
            if let Ok(wb) = engine.brush(ColorF::WHITE) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    icon,
                    r.center_x(),
                    r.center_y(),
                    size,
                    1.9 * stroke_scale,
                    &wb,
                );
            }
            engine.end_d2d();
        } else if let Some(c) = accent_override {
            engine.begin_d2d(None, None);
            if let Ok(cb) = engine.brush(c) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    icon,
                    r.center_x(),
                    r.center_y(),
                    size,
                    1.85 * stroke_scale,
                    &cb,
                );
            }
            engine.end_d2d();
        } else if ctx.theme.auto_contrast_foreground {
            engine.begin_d2d(Some(&engine.pool.mask), Some([0.0, 0.0, 0.0, 0.0]));
            if let Ok(wb) = engine.brush(ColorF::WHITE) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    icon,
                    r.center_x(),
                    r.center_y(),
                    size,
                    1.7 * stroke_scale,
                    &wb,
                );
            }
            engine.end_d2d();
            engine.composite_auto_contrast_dp(
                ctx.crisp_backdrop,
                r,
                ctx.tint,
                ctx.is_dark,
                0.92,
                false,
            );
        } else {
            engine.begin_d2d(None, None);
            if let Ok(pb) = engine.brush(ctx.txt_primary()) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    icon,
                    r.center_x(),
                    r.center_y(),
                    size,
                    1.7 * stroke_scale,
                    &pb,
                );
            }
            engine.end_d2d();
        }
    }
}

/// Resolves an explicit `IconButtonOptions::radius` against the (press-scaled) button rect:
/// clamped to `0.0..=min(w, h) / 2`; empty rects and NaN resolve to `0.0`. **A square icon
/// button (w == h, e.g. the default 38 dp button) is always a perfect circle** — radius
/// `min(w, h) / 2` — whatever radius was requested (R8 shape rule, pure).
#[inline]
pub fn icon_button_radius(rect: Rect, radius: f32) -> f32 {
    glass_core::corner_radius_for_shape(rect, radius)
}

/// Sanitises an explicit `IconButtonOptions::icon_size`: non-positive / non-finite values fall
/// back to the default (`icon_button_icon_size_dp()`, 20 dp) so the glyph never disappears. Pure.
#[inline]
pub fn icon_button_icon_size(size: f32) -> f32 {
    if size.is_finite() && size > 0.0 {
        size
    } else {
        icon_button_icon_size_dp()
    }
}
