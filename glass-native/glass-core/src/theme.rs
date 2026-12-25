//! Shared theme contract and accent presets across Android, Windows, and macOS SwiftUI 27.
//!
//! Critical rule: `follow_system_accent` defaults to `false` so all three platforms
//! honor the unified backend's `accent_color_hex` instead of silently falling back to OS colors.

use crate::tokens::LiquidGlassTokens;

/// Linear/sRGB floating-point RGBA color (`0.0..=1.0`).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ColorF {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl ColorF {
    pub const TRANSPARENT: Self = Self::rgba(0.0, 0.0, 0.0, 0.0);
    pub const WHITE: Self = Self::rgba(1.0, 1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::rgba(0.0, 0.0, 0.0, 1.0);

    #[inline]
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    #[inline]
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    #[inline]
    pub const fn from_hex(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as f32 / 255.0,
            g: ((hex >> 8) & 0xFF) as f32 / 255.0,
            b: (hex & 0xFF) as f32 / 255.0,
            a: 1.0,
        }
    }

    #[inline]
    pub const fn from_argb(argb: u32) -> Self {
        Self {
            a: ((argb >> 24) & 0xFF) as f32 / 255.0,
            r: ((argb >> 16) & 0xFF) as f32 / 255.0,
            g: ((argb >> 8) & 0xFF) as f32 / 255.0,
            b: (argb & 0xFF) as f32 / 255.0,
        }
    }

    #[inline]
    pub const fn with_alpha(self, alpha: f32) -> Self {
        Self { a: alpha, ..self }
    }

    #[inline]
    pub const fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    #[inline]
    pub fn premultiplied(self) -> [f32; 4] {
        [self.r * self.a, self.g * self.a, self.b * self.a, self.a]
    }

    #[inline]
    pub fn luminance(self) -> f32 {
        let lin = |c: f32| c.max(0.0).powf(2.2);
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    #[inline]
    pub fn to_hex(self) -> u32 {
        let r = (self.r.clamp(0.0, 1.0) * 255.0).round() as u32;
        let g = (self.g.clamp(0.0, 1.0) * 255.0).round() as u32;
        let b = (self.b.clamp(0.0, 1.0) * 255.0).round() as u32;
        (r << 16) | (g << 8) | b
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    Light = 0,
    Dark = 1,
    System = 2,
}

/// Preset accent swatch synchronized with `SWIFTUI27_MAPPING.md` Section 7.
#[derive(Debug, Clone, Copy)]
pub struct AccentPreset {
    pub index: u32,
    pub name: &'static str,
    pub hex: u32,
}

pub const ACCENT_PRESETS: [AccentPreset; 8] = [
    AccentPreset { index: 0, name: "默认 Default", hex: 0x3482FF },
    AccentPreset { index: 1, name: "海蓝 Blue", hex: 0x3482FF },
    AccentPreset { index: 2, name: "翠绿 Green", hex: 0x36D167 },
    AccentPreset { index: 3, name: "极光紫 Purple", hex: 0x7C4DFF },
    AccentPreset { index: 4, name: "琥珀黄 Yellow", hex: 0xFFB21D },
    AccentPreset { index: 5, name: "落日橙 Orange", hex: 0xFF5722 },
    AccentPreset { index: 6, name: "绯粉 Pink", hex: 0xE91E63 },
    AccentPreset { index: 7, name: "青碧 Teal", hex: 0x00BCD4 },
];

/// Canonical backend-to-client theme contract.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeConfig {
    pub color_mode: ColorMode,
    pub accent_hex: u32,
    /// Must default to `false` across Android, Windows, and macOS SwiftUI 27.
    pub follow_system_accent: bool,
    pub glass_enabled: bool,
    pub glass_blur_dp: f32,
    pub glass_tint_alpha: f32,
    pub sidebar_veil_alpha: f32,
    pub outer_refraction_height_dp: f32,
    pub outer_refraction_amount_dp: f32,
    pub pill_chromatic_aberration: f32,
    pub dark_highlight_strength: f32,
    pub auto_contrast_foreground: bool,
    pub top_blur_pyramid_enabled: bool,
    pub cursor_light_enabled: bool,
    /// Window focus state mirroring `@Environment(\.appearsActive)` / `LocalAppearsActive`.
    pub appears_active: bool,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            color_mode: ColorMode::Light,
            accent_hex: 0x3482FF,
            follow_system_accent: false,
            glass_enabled: true,
            glass_blur_dp: LiquidGlassTokens::DEFAULT_BLUR_RADIUS_DP,
            glass_tint_alpha: 0.24,
            sidebar_veil_alpha: LiquidGlassTokens::SIDEBAR_LIGHT_VEIL_ALPHA,
            outer_refraction_height_dp: LiquidGlassTokens::OUTER_REFRACTION_HEIGHT_DP,
            outer_refraction_amount_dp: LiquidGlassTokens::OUTER_REFRACTION_AMOUNT_DP,
            pill_chromatic_aberration: LiquidGlassTokens::PILL_CHROMATIC_ABERRATION,
            dark_highlight_strength: LiquidGlassTokens::DARK_HIGHLIGHT_STRENGTH,
            auto_contrast_foreground: true,
            top_blur_pyramid_enabled: true,
            cursor_light_enabled: false,
            appears_active: true,
        }
    }
}

impl ThemeConfig {
    #[inline]
    pub fn is_dark(&self, system_dark: bool) -> bool {
        match self.color_mode {
            ColorMode::Light => false,
            ColorMode::Dark => true,
            ColorMode::System => system_dark,
        }
    }

    #[inline]
    pub fn accent_color(&self) -> ColorF {
        ColorF::from_hex(self.accent_hex)
    }

    /// Surface background color behind solid content cards (clean monochrome SwiftUI 27 palette).
    #[inline]
    pub fn window_bg(&self, is_dark: bool) -> ColorF {
        if is_dark {
            ColorF::from_hex(0x111114)
        } else {
            ColorF::from_hex(0xF5F5F7)
        }
    }

    /// Solid card surface color (pure crisp white in light mode, clean elevated graphite in dark).
    #[inline]
    pub fn card_bg(&self, is_dark: bool) -> ColorF {
        if is_dark {
            ColorF::from_hex(0x1B1C20)
        } else {
            ColorF::WHITE
        }
    }

    /// Docked right inspector surface color.
    #[inline]
    pub fn inspector_bg(&self, is_dark: bool) -> ColorF {
        if is_dark {
            ColorF::from_hex(0x16171B)
        } else {
            ColorF::from_hex(0xFAFAFC)
        }
    }

    /// Clean opaque macOS-style docked sidebar surface included inside `pool.page`
    /// so glass capsules over the sidebar refract the exact real pixels underneath.
    #[inline]
    pub fn sidebar_bg(&self, is_dark: bool) -> ColorF {
        let t = ((self.sidebar_veil_alpha - 0.40) / 0.54).clamp(0.0, 1.0);
        if is_dark {
            // #131418 .. #1E1F25, default ~#15161A
            let lerp = |a: f32, b: f32| a + (b - a) * t;
            ColorF::rgb(
                lerp(0x12 as f32 / 255.0, 0x1E as f32 / 255.0),
                lerp(0x13 as f32 / 255.0, 0x1F as f32 / 255.0),
                lerp(0x17 as f32 / 255.0, 0x24 as f32 / 255.0),
            )
        } else {
            // #E8EBF0 .. #F4F5F8, default ~#ECEEF2
            let lerp = |a: f32, b: f32| a + (b - a) * t;
            ColorF::rgb(
                lerp(0xE6 as f32 / 255.0, 0xF4 as f32 / 255.0),
                lerp(0xE9 as f32 / 255.0, 0xF5 as f32 / 255.0),
                lerp(0xEE as f32 / 255.0, 0xF8 as f32 / 255.0),
            )
        }
    }

    /// Legacy alias returning the clean opaque sidebar background so glass overlays refract cleanly.
    #[inline]
    pub fn sidebar_veil(&self, is_dark: bool) -> ColorF {
        self.sidebar_bg(is_dark)
    }

    /// Subtle hairline divider color between docked panes and cards.
    #[inline]
    pub fn separator(&self, is_dark: bool) -> ColorF {
        if is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.085)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.075)
        }
    }

    #[inline]
    pub fn card_border(&self, is_dark: bool) -> ColorF {
        if is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.075)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.06)
        }
    }

    #[inline]
    pub fn text_primary(&self, is_dark: bool) -> ColorF {
        if is_dark {
            ColorF::from_hex(0xF5F5F7)
        } else {
            ColorF::from_hex(0x111114)
        }
    }

    #[inline]
    pub fn text_secondary(&self, is_dark: bool) -> ColorF {
        if is_dark {
            ColorF::rgba(0.92, 0.92, 0.95, 0.58)
        } else {
            ColorF::rgba(0.11, 0.11, 0.14, 0.56)
        }
    }

    #[inline]
    pub fn glass_tint(&self, is_dark: bool, alpha_override: Option<f32>) -> ColorF {
        let base = if is_dark {
            ColorF::from_hex(0x211F26)
        } else {
            ColorF::WHITE
        };
        let a = alpha_override.unwrap_or(self.glass_tint_alpha);
        let eff = if self.appears_active {
            a
        } else {
            a * LiquidGlassTokens::INACTIVE_TINT_FACTOR
        };
        base.with_alpha(eff.clamp(0.0, 1.0))
    }

    /// Exports the canonical JSON theme contract for Android / macOS / Windows interop.
    pub fn to_contract_json(&self) -> String {
        let mode = match self.color_mode {
            ColorMode::Light => "light",
            ColorMode::Dark => "dark",
            ColorMode::System => "system",
        };
        format!(
            "{{\n  \"colorMode\": \"{}\",\n  \"accentColorHex\": \"#{:06X}\",\n  \"followSystemAccent\": {},\n  \"glassEnabled\": {},\n  \"glassBlurDp\": {:.2},\n  \"glassTintAlpha\": {:.3},\n  \"sidebarVeilAlpha\": {:.3},\n  \"specularAxis\": \"vertical\",\n  \"autoContrastForeground\": {}\n}}",
            mode,
            self.accent_hex & 0xFFFFFF,
            self.follow_system_accent,
            self.glass_enabled,
            self.glass_blur_dp,
            self.glass_tint_alpha,
            self.sidebar_veil_alpha,
            self.auto_contrast_foreground,
        )
    }
}
