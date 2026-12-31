//! Shared theme contract and accent presets across Android, Windows, and macOS SwiftUI 27.
//!
//! Critical rule: `follow_system_accent` defaults to `false` so all three platforms
//! honor the unified backend's `accent_color_hex` instead of silently falling back to OS colors.

use crate::tokens::{
    GlassClarityRange, GlassSurfaceRole, LiquidGlass, LiquidGlassTokens, ResolvedGlassSurface,
};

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

    /// Converts HSV (`h` in degrees `0..360`, `s`/`v` in `0..1`) to opaque sRGB.
    #[inline]
    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let h = h.rem_euclid(360.0) / 60.0;
        let s = s.clamp(0.0, 1.0);
        let v = v.clamp(0.0, 1.0);
        let c = v * s;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = v - c;
        Self::rgb(r + m, g + m, b + m)
    }

    /// Converts sRGB to HSV (`h` in degrees `0..360`, `s`/`v` in `0..1`).
    #[inline]
    pub fn to_hsv(self) -> (f32, f32, f32) {
        let r = self.r.clamp(0.0, 1.0);
        let g = self.g.clamp(0.0, 1.0);
        let b = self.b.clamp(0.0, 1.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let h = if d <= 1e-6 {
            0.0
        } else if max == r {
            60.0 * (((g - b) / d).rem_euclid(6.0))
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        let s = if max <= 1e-6 { 0.0 } else { d / max };
        (h.rem_euclid(360.0), s, max)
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
    /// Unified macOS 27 / SwiftUI 27 Liquid Glass transparency / clarity knob:
    /// `0.0` = 最通透 (Ultra-Clear: desktop widgets hit 0 dp blur, context menus retain 6 dp blur)
    /// `0.5` = 标准 (Regular default)
    /// `1.0` = 浓雾着色 (Tinted / high legibility)
    pub glass_clarity: f32,
    /// Mirrors macOS `Accessibility > Display > Reduce Transparency`.
    pub reduce_transparency: bool,
    /// Tunable per-role clarity range, corner radius & mask colors (`参数调节` tab).
    pub role_specs: [GlassClarityRange; GlassSurfaceRole::COUNT],
    pub glass_blur_dp: f32,
    pub glass_tint_alpha: f32,
    pub sidebar_veil_alpha: f32,
    pub outer_refraction_height_dp: f32,
    pub outer_refraction_amount_dp: f32,
    pub pill_chromatic_aberration: f32,
    /// Press-lens magnification (`1.0` = resting pill size, `1.60` = default swell).
    /// Drives the tab-bar press lens (`GlassTabView`); tunable in the `按压透镜` role card.
    pub lens_press_scale: f32,
    /// Press-lens own refraction bevel depth (dp) — independent from the global optics.
    pub lens_refraction_height_dp: f32,
    /// Press-lens own refraction displacement (dp) — independent from the global optics.
    pub lens_refraction_amount_dp: f32,
    /// Press-lens spring bounce (`0.0` critically damped .. `0.75` very bouncy): drives the
    /// jelly overshoot of the lens swell and the inertial glide to the selected tab on release.
    pub lens_bounce: f32,
    /// Squash & stretch amount (`0.0..=1.0`) applied from the lens's own velocity while it
    /// swells / glides, giving the press lens its jelly-like deformation.
    pub lens_squash: f32,
    pub dark_highlight_strength: f32,
    pub auto_contrast_foreground: bool,
    pub top_blur_pyramid_enabled: bool,
    /// Top scroll-edge blur bar height (dp) — progressive Gaussian pyramid.
    pub top_blur_height_dp: f32,
    /// Sidebar scroll-edge blur pyramid height (dp).
    pub sidebar_blur_height_dp: f32,
    /// Multiplier for the pyramid's blur radii (0.4..=2.0).
    pub top_blur_radius_scale: f32,
    /// Overall opacity multiplier for the top bar & sidebar pyramid.
    pub top_blur_strength: f32,
    /// Multiplier for the veil (tint alpha) inside the top bar & sidebar pyramid.
    pub top_blur_veil_alpha: f32,
    /// RGB hex (`0xRRGGBB`) for the top blur bar's mask (veil) color, light / dark.
    pub top_blur_tint_light: u32,
    pub top_blur_tint_dark: u32,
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
            glass_clarity: 0.35,
            reduce_transparency: false,
            role_specs: GlassSurfaceRole::default_ranges(),
            glass_blur_dp: LiquidGlassTokens::DEFAULT_BLUR_RADIUS_DP,
            glass_tint_alpha: 0.24,
            sidebar_veil_alpha: LiquidGlassTokens::SIDEBAR_LIGHT_VEIL_ALPHA,
            outer_refraction_height_dp: LiquidGlassTokens::OUTER_REFRACTION_HEIGHT_DP,
            outer_refraction_amount_dp: LiquidGlassTokens::OUTER_REFRACTION_AMOUNT_DP,
            pill_chromatic_aberration: 0.40,
            lens_press_scale: 1.60,
            lens_refraction_height_dp: 19.3,
            lens_refraction_amount_dp: 22.2,
            lens_bounce: 0.36,
            lens_squash: 0.50,
            dark_highlight_strength: LiquidGlassTokens::DARK_HIGHLIGHT_STRENGTH,
            auto_contrast_foreground: true,
            top_blur_pyramid_enabled: true,
            top_blur_height_dp: 64.0,
            sidebar_blur_height_dp: 88.0,
            top_blur_radius_scale: 0.4,
            top_blur_strength: 1.0,
            top_blur_veil_alpha: 0.5,
            top_blur_tint_light: 0xF2F2F7,
            top_blur_tint_dark: 0x525255,
            cursor_light_enabled: false,
            appears_active: true,
        }
    }
}

    /// Identifies which surface's mask (veil) color a swatch row / custom picker edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaskTarget {
    /// One of the 12 `GlassSurfaceRole`s.
    Role(GlassSurfaceRole),
    /// The floating top scroll-edge blur bar.
    TopBlurBar,
}

impl ThemeConfig {
    /// Mask (veil) color RGB for `target` in the given appearance.
    #[inline]
    pub fn mask_rgb(&self, target: MaskTarget, is_dark: bool) -> u32 {
        match target {
            MaskTarget::Role(role) => self.role_specs[role as usize].mask_rgb(is_dark),
            MaskTarget::TopBlurBar => {
                if is_dark {
                    self.top_blur_tint_dark
                } else {
                    self.top_blur_tint_light
                }
            }
        }
    }

    /// Writes a mask (veil) color RGB (`0xRRGGBB`) for `target` in the given appearance.
    #[inline]
    pub fn set_mask_rgb(&mut self, target: MaskTarget, is_dark: bool, hex: u32) {
        let hex = hex & 0xFFFFFF;
        match target {
            MaskTarget::Role(role) => {
                let spec = &mut self.role_specs[role as usize];
                if is_dark {
                    spec.tint_rgb_dark = hex;
                } else {
                    spec.tint_rgb_light = hex;
                }
            }
            MaskTarget::TopBlurBar => {
                if is_dark {
                    self.top_blur_tint_dark = hex;
                } else {
                    self.top_blur_tint_light = hex;
                }
            }
        }
    }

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

    /// Docked sidebar surface (`pool.page`) = window background veiled by the resolved
    /// `GlassSurfaceRole::Sidebar` mask color & tint alpha (same source of truth as the live veil).
    #[inline]
    pub fn sidebar_bg(&self, is_dark: bool) -> ColorF {
        let base = self.window_bg(is_dark);
        let s = self.resolve_role(GlassSurfaceRole::Sidebar, is_dark);
        let a = s.tint_alpha.clamp(0.0, 1.0);
        ColorF::rgb(
            base.r + (s.tint_color.r - base.r) * a,
            base.g + (s.tint_color.g - base.g) * a,
            base.b + (s.tint_color.b - base.b) * a,
        )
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

    /// Sets the unified SwiftUI 27 transparency / clarity slider (`0.0 = Ultra-Clear`, `1.0 = Tinted`)
    /// and updates legacy aggregate fields from the active `role_specs` table.
    pub fn set_glass_clarity(&mut self, clarity: f32) {
        let c = clarity.clamp(0.0, 1.0);
        self.glass_clarity = c;
        let chrome = self.resolve_role(GlassSurfaceRole::Chrome, false);
        let sidebar = self.resolve_role(GlassSurfaceRole::Sidebar, false);
        self.glass_blur_dp = chrome.blur_dp;
        self.glass_tint_alpha = chrome.tint_alpha;
        self.outer_refraction_amount_dp = chrome.refraction_amount_dp;
        self.outer_refraction_height_dp = chrome.refraction_height_dp;
        self.sidebar_veil_alpha = sidebar.tint_alpha;
    }

    /// Resolves per-role optical parameters from the single unified `glass_clarity` knob
    /// and the mutable `role_specs` table.
    #[inline]
    pub fn resolve_role(&self, role: GlassSurfaceRole, is_dark: bool) -> ResolvedGlassSurface {
        role.resolve_with_range(
            self.role_specs[role as usize],
            self.glass_clarity,
            is_dark,
            self.appears_active,
            self.reduce_transparency || !self.glass_enabled,
        )
    }

    /// Builds a `LiquidGlass` material for a specific component role.
    #[inline]
    pub fn glass_for_role(&self, role: GlassSurfaceRole, is_dark: bool) -> LiquidGlass {
        role.to_liquid_glass_with_range(
            self.role_specs[role as usize],
            self.glass_clarity,
            is_dark,
            self.appears_active,
            self.reduce_transparency || !self.glass_enabled,
        )
    }

    /// Returns the live configured corner radius for a role.
    #[inline]
    pub fn corner_radius_for(&self, role: GlassSurfaceRole) -> f32 {
        self.role_specs[role as usize].corner_radius_dp
    }

    /// Exports exact Rust `GlassClarityRange` constants so after manual tuning they can be locked down.
    pub fn to_role_specs_rust(&self) -> String {
        let mut s = String::from("// === GlassUI Locked Per-Role Specs ===\n");
        for role in GlassSurfaceRole::ALL {
            let r = self.role_specs[role as usize];
            s.push_str(&format!(
                "// {:?}: blur [{:.1}..={:.1}] dp | tint L[{:.2}..={:.2}] #{:06X} D[{:.2}..={:.2}] #{:06X} | radius {:.1} dp\n",
                role, r.blur_min_dp, r.blur_max_dp,
                r.tint_min_light, r.tint_max_light, r.tint_rgb_light & 0xFFFFFF,
                r.tint_min_dark, r.tint_max_dark, r.tint_rgb_dark & 0xFFFFFF,
                r.corner_radius_dp
            ));
        }
        s.push_str(&format!(
            "// Default global clarity: {:.2} | Sidebar veil: {:.2} | Sidebar frost: {:.1} dp\n",
            self.glass_clarity, self.sidebar_veil_alpha, self.resolve_role(GlassSurfaceRole::Sidebar, false).blur_dp
        ));
        s
    }

    /// Exports the canonical JSON theme contract for Android / macOS / Windows interop.
    pub fn to_contract_json(&self) -> String {
        let mode = match self.color_mode {
            ColorMode::Light => "light",
            ColorMode::Dark => "dark",
            ColorMode::System => "system",
        };
        format!(
            "{{\n  \"colorMode\": \"{}\",\n  \"accentColorHex\": \"#{:06X}\",\n  \"followSystemAccent\": {},\n  \"glassEnabled\": {},\n  \"glassClarity\": {:.2},\n  \"reduceTransparency\": {},\n  \"glassBlurDp\": {:.2},\n  \"glassTintAlpha\": {:.3},\n  \"sidebarVeilAlpha\": {:.3},\n  \"specularAxis\": \"vertical\",\n  \"autoContrastForeground\": {}\n}}",
            mode,
            self.accent_hex & 0xFFFFFF,
            self.follow_system_accent,
            self.glass_enabled,
            self.glass_clarity,
            self.reduce_transparency,
            self.glass_blur_dp,
            self.glass_tint_alpha,
            self.sidebar_veil_alpha,
            self.auto_contrast_foreground,
        )
    }
}
