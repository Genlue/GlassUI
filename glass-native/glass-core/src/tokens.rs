//! Canonical merged Liquid Glass optical tokens and material presets.
//!
//! Single source of truth shared across Windows (D3D11/HLSL), Android (AGSL),
//! and macOS (SwiftUI 27 mapping). Matches `LiquidGlassTokens` & `SWIFTUI27_MAPPING.md`.

use crate::theme::ColorF;

/// Canonical merged optical constants.
pub struct LiquidGlassTokens;

impl LiquidGlassTokens {
    /// Crisp default Gaussian blur radius for floating bars, tabs, buttons, and toolbars (dp).
    pub const DEFAULT_BLUR_RADIUS_DP: f32 = 4.0;
    /// Ultra-clear glass blur radius (dp).
    pub const CLEAR_BLUR_RADIUS_DP: f32 = 2.0;
    /// Overlay glass blur radius for dialogs, sheets, popovers, command palettes (dp).
    pub const OVERLAY_BLUR_RADIUS_DP: f32 = 8.0;

    /// Backdrop vibrancy saturation multiplier.
    pub const DEFAULT_SATURATION: f32 = 1.5;

    /// Light mode liquid glass fill tint: White @ 24%.
    pub const LIGHT_TINT: ColorF = ColorF::rgba(1.0, 1.0, 1.0, 0.24);
    /// Dark mode liquid glass fill tint: #211F26 @ 24%.
    pub const DARK_TINT: ColorF = ColorF::rgba(0x21 as f32 / 255.0, 0x1F as f32 / 255.0, 0x26 as f32 / 255.0, 0.24);

    /// Outer lens refraction band height & displacement (dp).
    pub const OUTER_REFRACTION_HEIGHT_DP: f32 = 12.0;
    pub const OUTER_REFRACTION_AMOUNT_DP: f32 = 10.0;

    /// Active floating pill pressed lens refraction & 7-band chromatic dispersion.
    pub const PILL_REFRACTION_HEIGHT_DP: f32 = 10.0;
    pub const PILL_REFRACTION_AMOUNT_DP: f32 = 14.0;
    pub const PILL_CHROMATIC_ABERRATION: f32 = 0.5;

    /// Dual-peak bloom stroke thickness (dp) & base alpha multiplier.
    pub const STROKE_WIDTH_DP: f32 = 1.0;
    pub const STROKE_BASE_ALPHA: f32 = 0.12;

    /// Default bloom stroke light rotations (0° = pure vertical top/bottom highlight, zero left/right).
    pub const PANEL_STROKE_ROTATION_DEG: f32 = 0.0;
    pub const PILL_STROKE_ROTATION_DEG: f32 = 0.0;

    /// Multiplier for top/bottom bloom stroke in dark mode.
    pub const DARK_HIGHLIGHT_STRENGTH: f32 = 0.58;
    /// Multiplier for active pill bloom stroke in dark mode while pressed.
    pub const DARK_PILL_HIGHLIGHT_STRENGTH: f32 = 0.52;

    /// macOS 27 style behind-window frosted sidebar veil opacity (balanced crisp frost letting window-behind color breathe).
    pub const SIDEBAR_LIGHT_VEIL_ALPHA: f32 = 0.62;
    pub const SIDEBAR_DARK_VEIL_ALPHA: f32 = 0.62;
    pub const SIDEBAR_WIDTH_DP: f32 = 232.0;
    pub const INSPECTOR_WIDTH_DP: f32 = 264.0;

    /// Ambient floating shadow blur radius (dp) and whisper-light airy SwiftUI 27 alphas.
    pub const SHADOW_BLUR_RADIUS_DP: f32 = 7.5;
    pub const LIGHT_SHADOW_ALPHA: f32 = 0.055;
    pub const DARK_SHADOW_ALPHA: f32 = 0.065;

    /// Floating bottom navigation bar geometry (dp).
    pub const BAR_HEIGHT_DP: f32 = 56.0;
    pub const TAB_WIDTH_DP: f32 = 76.0;
    pub const MIN_TAB_WIDTH_DP: f32 = 64.0;
    pub const MAX_TAB_WIDTH_DP: f32 = 92.0;
    pub const MAX_BAR_WIDTH_DP: f32 = 380.0;
    pub const BAR_INNER_PADDING_DP: f32 = 4.0;

    /// Inward continuous squircle curve parameter (-1.0 = G2 inward continuous corner).
    pub const CORNER_SMOOTHING: f32 = -1.0;

    /// Resting indicator pill fill alpha.
    pub const RESTING_INDICATOR_ALPHA: f32 = 0.10;

    /// Active indicator press magnification (78 / 56 ≈ 1.392857x).
    pub const PILL_PRESS_SCALE: f32 = 78.0 / 56.0;
    /// Tab icon/label magnification inside the refracting pill while pressed.
    pub const TAB_PRESS_SCALE: f32 = 1.20;

    /// Softened alpha factors when window loses focus (`appearsActive == false`).
    pub const INACTIVE_SPECULAR_FACTOR: f32 = 0.45;
    pub const INACTIVE_TINT_FACTOR: f32 = 0.85;

    /// Top progressive Gaussian pyramid blur radii (dp). Bottom blur is globally disabled.
    pub const TOP_BLUR_PYRAMID_RADII_DP: [f32; 5] = [32.0, 18.0, 8.0, 2.0, 0.0];

    /// WCAG auto-contrast thresholds calibrated for 24% liquid glass veil.
    pub const AUTO_CONTRAST_LIGHT_LOW: f32 = 0.16;
    pub const AUTO_CONTRAST_LIGHT_HIGH: f32 = 0.19;
    pub const AUTO_CONTRAST_DARK_LOW: f32 = 0.22;
    pub const AUTO_CONTRAST_DARK_HIGH: f32 = 0.26;

    #[inline]
    pub const fn default_tint(is_dark: bool) -> ColorF {
        if is_dark {
            Self::DARK_TINT
        } else {
            Self::LIGHT_TINT
        }
    }

    #[inline]
    pub const fn shadow_alpha(is_dark: bool) -> f32 {
        if is_dark {
            Self::DARK_SHADOW_ALPHA
        } else {
            Self::LIGHT_SHADOW_ALPHA
        }
    }
}

/// Optical material descriptor mirroring SwiftUI 27 `Glass` & KMP `LiquidGlass`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiquidGlass {
    pub blur_radius_dp: f32,
    pub saturation: f32,
    /// `None` means resolve dynamically from `LiquidGlassTokens::default_tint(is_dark)`.
    pub tint_color: Option<ColorF>,
    pub refraction_height_dp: f32,
    pub refraction_amount_dp: f32,
    pub depth_effect: bool,
    pub chromatic_aberration: f32,
    pub interactive: bool,
    pub stroke_enabled: bool,
    pub stroke_rotation_deg: f32,
    pub dark_highlight_strength: f32,
    pub is_identity: bool,
}

impl Default for LiquidGlass {
    fn default() -> Self {
        Self::regular()
    }
}

impl LiquidGlass {
    /// Standard floating chrome glass (`Glass.regular`).
    #[inline]
    pub const fn regular() -> Self {
        Self {
            blur_radius_dp: LiquidGlassTokens::DEFAULT_BLUR_RADIUS_DP,
            saturation: LiquidGlassTokens::DEFAULT_SATURATION,
            tint_color: None,
            refraction_height_dp: LiquidGlassTokens::OUTER_REFRACTION_HEIGHT_DP,
            refraction_amount_dp: LiquidGlassTokens::OUTER_REFRACTION_AMOUNT_DP,
            depth_effect: false,
            chromatic_aberration: 0.0,
            interactive: false,
            stroke_enabled: true,
            stroke_rotation_deg: LiquidGlassTokens::PANEL_STROKE_ROTATION_DEG,
            dark_highlight_strength: LiquidGlassTokens::DARK_HIGHLIGHT_STRENGTH,
            is_identity: false,
        }
    }

    /// Ultra-clear glass (`Glass.clear`).
    #[inline]
    pub const fn clear() -> Self {
        Self {
            blur_radius_dp: LiquidGlassTokens::CLEAR_BLUR_RADIUS_DP,
            saturation: 1.35,
            tint_color: Some(ColorF::rgba(1.0, 1.0, 1.0, 0.12)),
            refraction_height_dp: 10.0,
            refraction_amount_dp: 10.0,
            depth_effect: false,
            chromatic_aberration: 0.0,
            interactive: false,
            stroke_enabled: true,
            stroke_rotation_deg: LiquidGlassTokens::PANEL_STROKE_ROTATION_DEG,
            dark_highlight_strength: LiquidGlassTokens::DARK_HIGHLIGHT_STRENGTH,
            is_identity: false,
        }
    }

    /// Overlay glass for dialogs, bottom sheets, popovers, context menus, command palette.
    #[inline]
    pub const fn overlay() -> Self {
        Self {
            blur_radius_dp: LiquidGlassTokens::OVERLAY_BLUR_RADIUS_DP,
            saturation: LiquidGlassTokens::DEFAULT_SATURATION,
            tint_color: None,
            refraction_height_dp: 12.0,
            refraction_amount_dp: 10.0,
            depth_effect: false,
            chromatic_aberration: 0.0,
            interactive: false,
            stroke_enabled: true,
            stroke_rotation_deg: LiquidGlassTokens::PANEL_STROKE_ROTATION_DEG,
            dark_highlight_strength: LiquidGlassTokens::DARK_HIGHLIGHT_STRENGTH,
            is_identity: false,
        }
    }

    /// Active floating pill lens with 7-band chromatic dispersion.
    #[inline]
    pub const fn pill_lens() -> Self {
        Self {
            blur_radius_dp: 0.0,
            saturation: 1.0,
            tint_color: Some(ColorF::TRANSPARENT),
            refraction_height_dp: LiquidGlassTokens::PILL_REFRACTION_HEIGHT_DP,
            refraction_amount_dp: LiquidGlassTokens::PILL_REFRACTION_AMOUNT_DP,
            depth_effect: true,
            chromatic_aberration: LiquidGlassTokens::PILL_CHROMATIC_ABERRATION,
            interactive: true,
            stroke_enabled: true,
            stroke_rotation_deg: LiquidGlassTokens::PILL_STROKE_ROTATION_DEG,
            dark_highlight_strength: LiquidGlassTokens::DARK_PILL_HIGHLIGHT_STRENGTH,
            is_identity: false,
        }
    }

    /// Prominent tinted liquid glass for primary floating actions (`.glassProminent`).
    #[inline]
    pub const fn prominent(accent: ColorF) -> Self {
        Self {
            tint_color: Some(accent.with_alpha(0.86)),
            refraction_height_dp: 18.0,
            refraction_amount_dp: 16.0,
            interactive: true,
            ..Self::regular()
        }
    }

    /// Disabled / identity glass (`Glass.identity`).
    #[inline]
    pub const fn identity() -> Self {
        Self {
            blur_radius_dp: 0.0,
            saturation: 1.0,
            tint_color: Some(ColorF::TRANSPARENT),
            refraction_height_dp: 0.0,
            refraction_amount_dp: 0.0,
            depth_effect: false,
            chromatic_aberration: 0.0,
            interactive: false,
            stroke_enabled: false,
            stroke_rotation_deg: 0.0,
            dark_highlight_strength: 0.0,
            is_identity: true,
        }
    }

    #[inline]
    pub const fn with_tint(mut self, color: ColorF) -> Self {
        self.tint_color = Some(color);
        self
    }

    #[inline]
    pub const fn with_blur(mut self, radius_dp: f32) -> Self {
        self.blur_radius_dp = radius_dp;
        self
    }

    #[inline]
    pub const fn with_interactive(mut self, enabled: bool) -> Self {
        self.interactive = enabled;
        self
    }

    #[inline]
    pub const fn with_lens(
        mut self,
        refraction_height_dp: f32,
        refraction_amount_dp: f32,
        depth_effect: bool,
        chromatic_aberration: f32,
    ) -> Self {
        self.refraction_height_dp = refraction_height_dp;
        self.refraction_amount_dp = refraction_amount_dp;
        self.depth_effect = depth_effect;
        self.chromatic_aberration = chromatic_aberration;
        self
    }

    /// Resolves effective fill tint given theme brightness and window focus state.
    #[inline]
    pub fn resolve_tint(&self, is_dark: bool, appears_active: bool) -> ColorF {
        let base = self
            .tint_color
            .unwrap_or_else(|| LiquidGlassTokens::default_tint(is_dark));
        if appears_active {
            base
        } else {
            base.with_alpha(base.a * LiquidGlassTokens::INACTIVE_TINT_FACTOR)
        }
    }
}

/// Computes primary specular light direction in screen plane (UV coords, y down).
/// Matches `liquidPrimaryLightDirection` in `LiquidSquircle.kt`.
#[inline]
pub fn primary_light_direction(gravity_x: f32, gravity_y: f32, rotation_deg: f32) -> (f32, f32) {
    let g_mag_sq = gravity_x * gravity_x + gravity_y * gravity_y;
    let (lx0, ly0) = if g_mag_sq > 0.01 {
        let inv = 1.0 / g_mag_sq.sqrt();
        (gravity_x * inv, gravity_y * inv)
    } else {
        (0.0, -1.0)
    };
    let rad = rotation_deg.to_radians();
    let (s, c) = rad.sin_cos();
    (c * lx0 - s * ly0, s * lx0 + c * ly0)
}
