//! Unified Appearance, Semantic Color Roles, Component Style Resolution,
//! and strict separation of Standard Material vs Liquid Glass Effect.
//!
//! Aligns with `GlassUI_长期愿景与理想架构.md` Chapters 9 & 10 and
//! `design-contract/contract.v1.json`.

use crate::contract_generated::*;
use crate::theme::{ColorF, ColorMode, ThemeConfig};
use crate::tokens::{GlassSurfaceRole, ResolvedGlassSurface};

/// Accessibility contrast preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ContrastPreference {
    #[default]
    Standard,
    Increased,
}

/// System accessibility transparency preference (distinct from `glass_clarity`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TransparencyPreference {
    #[default]
    Normal,
    Reduced,
}

/// Accent source policy (Charter 9.3).
/// Defaults to `AppDefined(DEFAULT_ACCENT_HEX)` to preserve `follow_system_accent = false`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AccentPolicy {
    FollowPlatform,
    AppDefined(ColorF),
    UserSelected(ColorF),
}

impl Default for AccentPolicy {
    fn default() -> Self {
        Self::AppDefined(ColorF::from_hex(DEFAULT_ACCENT_HEX))
    }
}

/// Hierarchical foreground roles (Charter 9.2.A).
/// Derived hierarchically from the active foreground base rather than hardcoded grays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ForegroundRole {
    Primary,
    Secondary,
    Tertiary,
    Quaternary,
    Quinary,
}

/// Surface hierarchy roles (Charter 9.2.B).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SurfaceRole {
    Canvas,
    #[default]
    Surface,
    SecondarySurface,
    ElevatedSurface,
    InsetSurface,
    GroupedSurface,
}

/// Control fill roles (Charter 9.2.C).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControlFillRole {
    PrimaryFill,
    SecondaryFill,
    SubtleFill,
    SelectionFill,
}

/// Border and separator roles (Charter 9.2.D).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BorderRole {
    Separator,
    SubtleBorder,
    StrongBorder,
    FocusIndicator,
}

/// Accent roles (Charter 9.2.E).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccentRole {
    Accent,
    AccentForeground,
    AccentContainer,
    AccentContainerForeground,
}

/// Semantic status roles (Charter 9.2.F).
/// Status must never rely solely on color; pair with icon/text/shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusRole {
    Success,
    Warning,
    Danger,
    Information,
}

/// Component interaction state — input to `ComponentStyleResolver`,
/// intentionally kept separate from global semantic color roles (Charter 9.2.G).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ComponentInteractionState {
    #[default]
    Normal,
    Hovered,
    Pressed,
    Focused,
    Selected,
    Disabled,
}

/// Component semantic role (Charter 9.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ComponentSemantic {
    Prominent,
    #[default]
    Secondary,
    Plain,
    Bordered,
    Destructive,
    Tinted,
}

/// Target rendering backend for materials (Charter 10.1.D).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialBackend {
    WindowsD3D11D2D,
    AndroidAgslRenderEffect,
    MacOsNativeSwiftUi,
    SoftwareFallback,
}

/// Standard backdrop material (Charter 10.1.A).
/// Strictly separated from `LiquidGlassEffect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StandardMaterial {
    UltraThin,
    Thin,
    Regular,
    Thick,
    UltraThick,
    Bar,
}

/// Resolved parameters for a `StandardMaterial` after accessibility evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedStandardMaterial {
    pub material: StandardMaterial,
    pub blur_dp: f32,
    pub tint_color: ColorF,
    pub saturation: f32,
    pub is_reduced_transparency_fallback: bool,
}

impl StandardMaterial {
    pub const fn tokens(self) -> StandardMaterialTokens {
        match self {
            Self::UltraThin => STANDARD_MATERIAL_ULTRA_THIN,
            Self::Thin => STANDARD_MATERIAL_THIN,
            Self::Regular => STANDARD_MATERIAL_REGULAR,
            Self::Thick => STANDARD_MATERIAL_THICK,
            Self::UltraThick => STANDARD_MATERIAL_ULTRA_THICK,
            Self::Bar => STANDARD_MATERIAL_BAR,
        }
    }

    pub fn resolve(self, env: &ColorEnvironment) -> ResolvedStandardMaterial {
        let is_dark = env.is_dark();
        let palette = if is_dark { DARK_PALETTE } else { LIGHT_PALETTE };
        if env.transparency == TransparencyPreference::Reduced {
            return ResolvedStandardMaterial {
                material: self,
                blur_dp: 0.0,
                tint_color: palette.reduced_transparency_surface,
                saturation: 1.0,
                is_reduced_transparency_fallback: true,
            };
        }
        let t = self.tokens();
        let base = if is_dark {
            palette.surface_primary
        } else {
            ColorF::WHITE
        };
        let alpha = if is_dark {
            t.tint_alpha_dark
        } else {
            t.tint_alpha_light
        };
        ResolvedStandardMaterial {
            material: self,
            blur_dp: t.blur_dp,
            tint_color: base.with_alpha(alpha),
            saturation: t.saturation,
            is_reduced_transparency_fallback: false,
        }
    }
}

/// Liquid Glass base variant (Charter 10.1.B).
/// `interactive` and `tint` are configuration modifiers on `LiquidGlassEffect`,
/// never sibling enum variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LiquidGlassVariant {
    #[default]
    Regular,
    Clear,
    Identity,
}

/// Configurable Liquid Glass Effect (Charter 10.1.B).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiquidGlassEffect {
    pub variant: LiquidGlassVariant,
    pub interactive: bool,
    pub tint: Option<ColorF>,
}

impl Default for LiquidGlassEffect {
    fn default() -> Self {
        Self::regular()
    }
}

impl LiquidGlassEffect {
    pub const fn regular() -> Self {
        Self {
            variant: LiquidGlassVariant::Regular,
            interactive: false,
            tint: None,
        }
    }

    pub const fn clear() -> Self {
        Self {
            variant: LiquidGlassVariant::Clear,
            interactive: false,
            tint: None,
        }
    }

    pub const fn identity() -> Self {
        Self {
            variant: LiquidGlassVariant::Identity,
            interactive: false,
            tint: None,
        }
    }

    pub const fn interactive(mut self, enabled: bool) -> Self {
        self.interactive = enabled;
        self
    }

    pub const fn tint(mut self, color: ColorF) -> Self {
        self.tint = Some(color);
        self
    }

    pub const fn prominent(accent: ColorF) -> Self {
        Self {
            variant: LiquidGlassVariant::Regular,
            interactive: true,
            tint: Some(accent),
        }
    }

    /// Resolves this Liquid Glass effect for a given `GlassSurfaceRole`, `ThemeConfig`, and `ColorEnvironment`.
    /// Accessibility `TransparencyPreference::Reduced` always overrides `glass_clarity`.
    pub fn resolve_surface(
        self,
        role: GlassSurfaceRole,
        theme: &ThemeConfig,
        env: &ColorEnvironment,
    ) -> ResolvedGlassSurface {
        let is_dark = env.is_dark();
        let reduce = theme.reduce_transparency || env.transparency == TransparencyPreference::Reduced;
        if self.variant == LiquidGlassVariant::Identity {
            return ResolvedGlassSurface {
                role,
                blur_dp: 0.0,
                tint_alpha: 0.0,
                tint_color: ColorF::TRANSPARENT,
                refraction_height_dp: 0.0,
                refraction_amount_dp: 0.0,
                saturation: 1.0,
                corner_radius_dp: theme.corner_radius_for(role),
                depth_effect: false,
                chromatic_aberration: 0.0,
                interactive: false,
                stroke_rotation_deg: 0.0,
                dark_highlight_strength: 0.0,
                is_identity: true,
                own_optics: false,
            };
        }
        let clarity = match self.variant {
            LiquidGlassVariant::Regular => theme.glass_clarity,
            LiquidGlassVariant::Clear => (theme.glass_clarity * 0.45).clamp(0.0, 1.0),
            LiquidGlassVariant::Identity => 0.0,
        };
        let mut resolved = role.resolve_with_range(
            theme.role_specs[role as usize],
            clarity,
            is_dark,
            env.window_active && theme.appears_active,
            reduce,
        );
        resolved.interactive = self.interactive;
        if !reduce {
            if let Some(tint) = self.tint {
                resolved.tint_color = resolved.tint_color.mix(tint.with_alpha(resolved.tint_alpha), 0.35);
            }
        }
        resolved
    }
}

/// Environment context for color and appearance resolution (Charter 9.1 & 9.5).
/// Distinct from `ThemeConfig`: inheritable and locally overridable per subtree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorEnvironment {
    pub color_scheme: ColorMode,
    pub system_dark: bool,
    pub contrast: ContrastPreference,
    pub transparency: TransparencyPreference,
    pub accent_policy: AccentPolicy,
    pub platform_accent: Option<ColorF>,
    pub tint_override: Option<ColorF>,
    pub surface_context: SurfaceRole,
    pub window_active: bool,
    pub show_borders: bool,
    pub dynamic_type_scale: f32,
}

impl Default for ColorEnvironment {
    fn default() -> Self {
        Self {
            color_scheme: ColorMode::Light,
            system_dark: false,
            contrast: ContrastPreference::Standard,
            transparency: TransparencyPreference::Normal,
            accent_policy: AccentPolicy::default(),
            platform_accent: None,
            tint_override: None,
            surface_context: SurfaceRole::Surface,
            window_active: true,
            show_borders: false,
            dynamic_type_scale: 1.0,
        }
    }
}

impl ColorEnvironment {
    pub fn from_theme(theme: &ThemeConfig, system_dark: bool) -> Self {
        let accent_policy = if theme.follow_system_accent {
            AccentPolicy::FollowPlatform
        } else {
            AccentPolicy::AppDefined(theme.accent_color())
        };
        Self {
            color_scheme: theme.color_mode,
            system_dark,
            contrast: ContrastPreference::Standard,
            transparency: if theme.reduce_transparency {
                TransparencyPreference::Reduced
            } else {
                TransparencyPreference::Normal
            },
            accent_policy,
            platform_accent: None,
            tint_override: None,
            surface_context: SurfaceRole::Surface,
            window_active: theme.appears_active,
            show_borders: false,
            dynamic_type_scale: 1.0,
        }
    }

    /// Creates a child environment with a local tint override (Charter 9.3).
    pub const fn with_tint(mut self, tint: ColorF) -> Self {
        self.tint_override = Some(tint);
        self
    }

    pub const fn with_surface(mut self, surface: SurfaceRole) -> Self {
        self.surface_context = surface;
        self
    }

    pub const fn with_contrast(mut self, contrast: ContrastPreference) -> Self {
        self.contrast = contrast;
        self
    }

    pub const fn with_transparency(mut self, transparency: TransparencyPreference) -> Self {
        self.transparency = transparency;
        self
    }

    pub const fn is_dark(&self) -> bool {
        match self.color_scheme {
            ColorMode::Light => false,
            ColorMode::Dark => true,
            ColorMode::System => self.system_dark,
        }
    }

    /// Resolves the app-level accent according to `AccentPolicy`.
    pub fn resolved_accent(&self) -> ColorF {
        match self.accent_policy {
            AccentPolicy::FollowPlatform => self
                .platform_accent
                .unwrap_or_else(|| ColorF::from_hex(DEFAULT_ACCENT_HEX)),
            AccentPolicy::AppDefined(c) | AccentPolicy::UserSelected(c) => c,
        }
    }

    /// Resolves effective tint for controls that consume tint: local override > app accent.
    pub fn effective_tint(&self) -> ColorF {
        self.tint_override.unwrap_or_else(|| self.resolved_accent())
    }

    fn palette(&self) -> ContractPalette {
        if self.is_dark() {
            DARK_PALETTE
        } else {
            LIGHT_PALETTE
        }
    }

    /// Resolves a hierarchical `ForegroundRole` from the active foreground base (or custom content color).
    pub fn foreground(&self, role: ForegroundRole) -> ColorF {
        self.foreground_from(self.palette().foreground_base, role)
    }

    pub fn foreground_from(&self, base: ColorF, role: ForegroundRole) -> ColorF {
        let mut alpha = match role {
            ForegroundRole::Primary => FOREGROUND_ALPHA_PRIMARY,
            ForegroundRole::Secondary => FOREGROUND_ALPHA_SECONDARY,
            ForegroundRole::Tertiary => FOREGROUND_ALPHA_TERTIARY,
            ForegroundRole::Quaternary => FOREGROUND_ALPHA_QUATERNARY,
            ForegroundRole::Quinary => FOREGROUND_ALPHA_QUINARY,
        };
        if self.contrast == ContrastPreference::Increased {
            alpha = (alpha + 0.18).min(1.0);
        }
        base.multiply_alpha(alpha)
    }

    pub fn surface(&self, role: SurfaceRole) -> ColorF {
        let p = self.palette();
        match role {
            SurfaceRole::Canvas => p.surface_canvas,
            SurfaceRole::Surface => p.surface_primary,
            SurfaceRole::SecondarySurface => p.surface_secondary,
            SurfaceRole::ElevatedSurface => p.surface_elevated,
            SurfaceRole::InsetSurface => p.surface_inset,
            SurfaceRole::GroupedSurface => p.surface_grouped,
        }
    }

    pub fn control_fill(&self, role: ControlFillRole) -> ColorF {
        let p = self.palette();
        match role {
            ControlFillRole::PrimaryFill => p.fill_primary,
            ControlFillRole::SecondaryFill => p.fill_secondary,
            ControlFillRole::SubtleFill => p.fill_subtle,
            ControlFillRole::SelectionFill => {
                if self.tint_override.is_some() {
                    self.effective_tint().with_alpha(p.fill_selection.a)
                } else {
                    p.fill_selection
                }
            }
        }
    }

    pub fn border(&self, role: BorderRole) -> ColorF {
        let p = self.palette();
        match role {
            BorderRole::Separator => {
                if self.contrast == ContrastPreference::Increased {
                    p.border_strong
                } else {
                    p.border_separator
                }
            }
            BorderRole::SubtleBorder => {
                if self.contrast == ContrastPreference::Increased || self.show_borders {
                    p.border_strong
                } else {
                    p.border_subtle
                }
            }
            BorderRole::StrongBorder => p.border_strong,
            BorderRole::FocusIndicator => self.effective_tint().with_alpha(0.95),
        }
    }

    pub fn accent(&self, role: AccentRole) -> ColorF {
        let accent = self.effective_tint();
        match role {
            AccentRole::Accent => accent,
            AccentRole::AccentForeground => best_contrast_foreground(accent),
            AccentRole::AccentContainer => {
                accent.with_alpha(if self.is_dark() { 0.26 } else { 0.16 })
            }
            AccentRole::AccentContainerForeground => {
                if self.is_dark() {
                    accent.lighten(0.25)
                } else {
                    accent.darken(0.20)
                }
            }
        }
    }

    pub fn status(&self, role: StatusRole) -> ColorF {
        let p = self.palette();
        match role {
            StatusRole::Success => p.status_success,
            StatusRole::Warning => p.status_warning,
            StatusRole::Danger => p.status_danger,
            StatusRole::Information => p.status_information,
        }
    }
}

/// Resolved visual style for a component (Charter 9.4 & 9.6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedComponentStyle {
    pub foreground: ColorF,
    pub background: ColorF,
    pub border: Option<ColorF>,
    pub focus_ring: Option<ColorF>,
    pub uses_tint: bool,
    pub contrast_ratio: f32,
}

/// Computes WCAG 2.1 relative luminance for an opaque sRGB color.
pub fn relative_luminance(c: ColorF) -> f32 {
    fn lin(ch: f32) -> f32 {
        let v = ch.clamp(0.0, 1.0);
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

/// Alpha-composites `fg` over an opaque `bg`.
pub fn composite_over(fg: ColorF, bg: ColorF) -> ColorF {
    let a = fg.a.clamp(0.0, 1.0);
    ColorF::rgb(
        fg.r * a + bg.r * (1.0 - a),
        fg.g * a + bg.g * (1.0 - a),
        fg.b * a + bg.b * (1.0 - a),
    )
}

/// Computes WCAG 2.1 contrast ratio (`1.0 ..= 21.0`) between foreground and background.
pub fn contrast_ratio(fg: ColorF, bg: ColorF) -> f32 {
    let effective_fg = composite_over(fg, bg);
    let l1 = relative_luminance(effective_fg);
    let l2 = relative_luminance(bg);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Picks either crisp white or dark ink to maximize contrast against `bg`.
pub fn best_contrast_foreground(bg: ColorF) -> ColorF {
    let white = ColorF::WHITE;
    let dark = ColorF::from_hex(0x111114);
    if contrast_ratio(white, bg) >= contrast_ratio(dark, bg) {
        white
    } else {
        dark
    }
}

/// Resolves a component's final colors from semantic role, interaction state, and environment.
///
/// Guarantees:
/// - `Destructive` always preserves danger semantics and ignores local tint overrides.
/// - `Plain` and `Secondary` do not blindly tint text with app accent.
/// - `ContrastPreference::Increased` enforces visible borders and higher foreground contrast.
pub fn resolve_component_style(
    semantic: ComponentSemantic,
    state: ComponentInteractionState,
    env: &ColorEnvironment,
) -> ResolvedComponentStyle {
    let surface_bg = env.surface(env.surface_context);
    let tint = env.effective_tint();
    let danger = env.status(StatusRole::Danger);

    let (mut fg, mut bg, mut border, uses_tint) = match semantic {
        ComponentSemantic::Prominent => {
            let b = tint;
            (best_contrast_foreground(b), b, None, true)
        }
        ComponentSemantic::Tinted => {
            let b = env.accent(AccentRole::AccentContainer);
            let f = env.accent(AccentRole::AccentContainerForeground);
            (f, b, None, true)
        }
        ComponentSemantic::Secondary => (
            env.foreground(ForegroundRole::Primary),
            env.control_fill(ControlFillRole::PrimaryFill),
            Some(env.border(BorderRole::SubtleBorder)),
            false,
        ),
        ComponentSemantic::Plain => (
            env.foreground(ForegroundRole::Primary),
            ColorF::TRANSPARENT,
            None,
            false,
        ),
        ComponentSemantic::Bordered => (
            env.foreground(ForegroundRole::Primary),
            env.control_fill(ControlFillRole::SubtleFill),
            Some(env.border(BorderRole::StrongBorder)),
            false,
        ),
        ComponentSemantic::Destructive => {
            // Destructive semantics MUST NOT be overridden by local tint (Charter 9.3).
            (best_contrast_foreground(danger), danger, None, false)
        }
    };

    match state {
        ComponentInteractionState::Normal => {}
        ComponentInteractionState::Hovered => {
            bg = if bg.a <= 0.01 {
                env.control_fill(ControlFillRole::SubtleFill)
            } else if env.is_dark() {
                bg.lighten(0.08)
            } else {
                bg.darken(0.06)
            };
        }
        ComponentInteractionState::Pressed => {
            bg = if bg.a <= 0.01 {
                env.control_fill(ControlFillRole::PrimaryFill)
            } else if env.is_dark() {
                bg.lighten(0.14)
            } else {
                bg.darken(0.12)
            };
        }
        ComponentInteractionState::Selected => {
            if semantic == ComponentSemantic::Plain || semantic == ComponentSemantic::Secondary {
                bg = env.control_fill(ControlFillRole::SelectionFill);
                fg = tint;
            }
        }
        ComponentInteractionState::Focused => {}
        ComponentInteractionState::Disabled => {
            fg = fg.multiply_alpha(0.38);
            bg = bg.multiply_alpha(0.45);
            if let Some(b) = border {
                border = Some(b.multiply_alpha(0.45));
            }
        }
    }

    if env.contrast == ContrastPreference::Increased || env.show_borders {
        border = Some(border.unwrap_or_else(|| env.border(BorderRole::StrongBorder)));
    }

    let focus_ring = if state == ComponentInteractionState::Focused {
        Some(env.border(BorderRole::FocusIndicator))
    } else {
        None
    };

    let composited_bg = composite_over(bg, surface_bg);
    let min_target = if env.contrast == ContrastPreference::Increased {
        HIGH_CONTRAST_MIN_CONTRAST
    } else {
        BODY_TEXT_MIN_CONTRAST
    };
    let mut ratio = contrast_ratio(fg, composited_bg);
    if state != ComponentInteractionState::Disabled && ratio < min_target {
        let fallback_fg = best_contrast_foreground(composited_bg);
        let fallback_ratio = contrast_ratio(fallback_fg, composited_bg);
        if fallback_ratio > ratio {
            fg = fallback_fg;
            ratio = fallback_ratio;
        }
    }

    ResolvedComponentStyle {
        foreground: fg,
        background: bg,
        border,
        focus_ring,
        uses_tint,
        contrast_ratio: ratio,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_accent_policy_respects_follow_system_false() {
        let env = ColorEnvironment::default();
        assert_eq!(env.resolved_accent(), ColorF::from_hex(DEFAULT_ACCENT_HEX));
        assert!(!DEFAULT_FOLLOW_SYSTEM_ACCENT);
    }

    #[test]
    fn local_tint_overrides_accent_for_prominent_but_never_for_destructive() {
        let custom_tint = ColorF::from_hex(0x36D167);
        let env = ColorEnvironment::default().with_tint(custom_tint);

        let prominent = resolve_component_style(
            ComponentSemantic::Prominent,
            ComponentInteractionState::Normal,
            &env,
        );
        assert!(prominent.uses_tint);
        assert_eq!(prominent.background, custom_tint);

        let destructive = resolve_component_style(
            ComponentSemantic::Destructive,
            ComponentInteractionState::Normal,
            &env,
        );
        assert!(!destructive.uses_tint);
        assert_eq!(destructive.background, env.status(StatusRole::Danger));
        assert_ne!(destructive.background, custom_tint);
    }

    #[test]
    fn plain_and_secondary_do_not_consume_tint_in_normal_state() {
        let env = ColorEnvironment::default().with_tint(ColorF::from_hex(0xE91E63));
        let plain = resolve_component_style(
            ComponentSemantic::Plain,
            ComponentInteractionState::Normal,
            &env,
        );
        let secondary = resolve_component_style(
            ComponentSemantic::Secondary,
            ComponentInteractionState::Normal,
            &env,
        );
        assert!(!plain.uses_tint);
        assert!(!secondary.uses_tint);
        assert!(plain.contrast_ratio >= BODY_TEXT_MIN_CONTRAST);
        assert!(secondary.contrast_ratio >= BODY_TEXT_MIN_CONTRAST);
    }

    #[test]
    fn foreground_hierarchy_is_monotonically_decreasing() {
        let env = ColorEnvironment::default();
        let a1 = env.foreground(ForegroundRole::Primary).a;
        let a2 = env.foreground(ForegroundRole::Secondary).a;
        let a3 = env.foreground(ForegroundRole::Tertiary).a;
        let a4 = env.foreground(ForegroundRole::Quaternary).a;
        let a5 = env.foreground(ForegroundRole::Quinary).a;
        assert!(a1 > a2 && a2 > a3 && a3 > a4 && a4 > a5);
    }

    #[test]
    fn reduced_transparency_overrides_clarity_for_both_standard_and_liquid_glass() {
        let theme = ThemeConfig {
            glass_clarity: 0.0, // ultra-clear preference
            ..ThemeConfig::default()
        };
        let env = ColorEnvironment::from_theme(&theme, false)
            .with_transparency(TransparencyPreference::Reduced);

        let std_mat = StandardMaterial::UltraThin.resolve(&env);
        assert!(std_mat.is_reduced_transparency_fallback);
        assert_eq!(std_mat.blur_dp, 0.0);
        assert_eq!(std_mat.tint_color.a, 1.0);

        let lg = LiquidGlassEffect::clear()
            .interactive(true)
            .tint(ColorF::from_hex(0x3482FF))
            .resolve_surface(GlassSurfaceRole::Chrome, &theme, &env);
        assert_eq!(lg.blur_dp, 0.0);
        assert_eq!(lg.refraction_amount_dp, 0.0);
        assert!(lg.tint_alpha >= 0.92);
    }

    #[test]
    fn increased_contrast_adds_border_and_focus_ring() {
        let env = ColorEnvironment::default().with_contrast(ContrastPreference::Increased);
        let style = resolve_component_style(
            ComponentSemantic::Plain,
            ComponentInteractionState::Focused,
            &env,
        );
        assert!(style.border.is_some());
        assert!(style.focus_ring.is_some());
        assert!(style.contrast_ratio >= HIGH_CONTRAST_MIN_CONTRAST);
    }
}
