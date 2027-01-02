//! Canonical merged Liquid Glass optical tokens and material presets.
//!
//! Single source of truth shared across Windows (D3D11/HLSL), Android (AGSL),
//! and macOS (SwiftUI 27 mapping). Matches `LiquidGlassTokens` & `SWIFTUI27_MAPPING.md`.

use crate::theme::ColorF;

/// Canonical merged optical constants.
pub struct LiquidGlassTokens;

impl LiquidGlassTokens {
    /// Crisp default Gaussian blur radius for floating bars, tabs, buttons, and toolbars (dp).
    pub const DEFAULT_BLUR_RADIUS_DP: f32 = crate::contract_generated::OPTICAL_DEFAULT_BLUR_RADIUS_DP;
    /// Ultra-clear glass blur radius (dp).
    pub const CLEAR_BLUR_RADIUS_DP: f32 = crate::contract_generated::OPTICAL_CLEAR_BLUR_RADIUS_DP;
    /// Overlay glass blur radius for dialogs, sheets, popovers, command palettes (dp).
    pub const OVERLAY_BLUR_RADIUS_DP: f32 = crate::contract_generated::OPTICAL_OVERLAY_BLUR_RADIUS_DP;

    /// Backdrop vibrancy saturation multiplier.
    pub const DEFAULT_SATURATION: f32 = crate::contract_generated::OPTICAL_DEFAULT_SATURATION;

    /// Light mode liquid glass fill tint: White @ 24%.
    pub const LIGHT_TINT: ColorF = crate::contract_generated::OPTICAL_LIGHT_TINT;
    /// Dark mode liquid glass fill tint: #211F26 @ 24%.
    pub const DARK_TINT: ColorF = crate::contract_generated::OPTICAL_DARK_TINT;

    /// Outer lens refraction band height & displacement (dp).
    pub const OUTER_REFRACTION_HEIGHT_DP: f32 = crate::contract_generated::OPTICAL_OUTER_REFRACTION_HEIGHT_DP;
    pub const OUTER_REFRACTION_AMOUNT_DP: f32 = crate::contract_generated::OPTICAL_OUTER_REFRACTION_AMOUNT_DP;

    /// Active floating pill pressed lens refraction & 7-band chromatic dispersion.
    pub const PILL_REFRACTION_HEIGHT_DP: f32 = crate::contract_generated::OPTICAL_PILL_REFRACTION_HEIGHT_DP;
    pub const PILL_REFRACTION_AMOUNT_DP: f32 = crate::contract_generated::OPTICAL_PILL_REFRACTION_AMOUNT_DP;
    pub const PILL_CHROMATIC_ABERRATION: f32 = crate::contract_generated::OPTICAL_PILL_CHROMATIC_ABERRATION;

    /// Dual-peak bloom stroke thickness (dp) & base alpha multiplier.
    pub const STROKE_WIDTH_DP: f32 = crate::contract_generated::OPTICAL_STROKE_WIDTH_DP;
    pub const STROKE_BASE_ALPHA: f32 = crate::contract_generated::OPTICAL_STROKE_BASE_ALPHA;

    /// Default bloom stroke light rotations (0° = pure vertical top/bottom highlight, zero left/right).
    pub const PANEL_STROKE_ROTATION_DEG: f32 = crate::contract_generated::OPTICAL_PANEL_STROKE_ROTATION_DEG;
    pub const PILL_STROKE_ROTATION_DEG: f32 = crate::contract_generated::OPTICAL_PILL_STROKE_ROTATION_DEG;

    /// Multiplier for top/bottom bloom stroke in dark mode.
    pub const DARK_HIGHLIGHT_STRENGTH: f32 = crate::contract_generated::OPTICAL_DARK_HIGHLIGHT_STRENGTH;
    /// Multiplier for active pill bloom stroke in dark mode while pressed.
    pub const DARK_PILL_HIGHLIGHT_STRENGTH: f32 = crate::contract_generated::OPTICAL_DARK_PILL_HIGHLIGHT_STRENGTH;

    /// Default docked sidebar glass fallback values (live values come from `GlassSurfaceRole::Sidebar`).
    pub const SIDEBAR_LOCKED_VEIL_ALPHA: f32 = crate::contract_generated::OPTICAL_SIDEBAR_LOCKED_VEIL_ALPHA;
    pub const SIDEBAR_LOCKED_FROST_DP: f32 = crate::contract_generated::OPTICAL_SIDEBAR_LOCKED_FROST_DP;
    pub const SIDEBAR_LIGHT_VEIL_ALPHA: f32 = crate::contract_generated::OPTICAL_SIDEBAR_LIGHT_VEIL_ALPHA;
    pub const SIDEBAR_WIDTH_DP: f32 = crate::contract_generated::OPTICAL_SIDEBAR_WIDTH_DP;
    pub const INSPECTOR_WIDTH_DP: f32 = crate::contract_generated::OPTICAL_INSPECTOR_WIDTH_DP;

    /// Ambient floating shadow blur radius (dp) and whisper-light airy SwiftUI 27 alphas.
    pub const SHADOW_BLUR_RADIUS_DP: f32 = crate::contract_generated::OPTICAL_SHADOW_BLUR_RADIUS_DP;
    pub const LIGHT_SHADOW_ALPHA: f32 = crate::contract_generated::OPTICAL_LIGHT_SHADOW_ALPHA;
    pub const DARK_SHADOW_ALPHA: f32 = crate::contract_generated::OPTICAL_DARK_SHADOW_ALPHA;

    /// Floating bottom navigation bar geometry (dp).
    pub const BAR_HEIGHT_DP: f32 = crate::contract_generated::OPTICAL_BAR_HEIGHT_DP;
    pub const TAB_WIDTH_DP: f32 = crate::contract_generated::OPTICAL_TAB_WIDTH_DP;
    pub const MIN_TAB_WIDTH_DP: f32 = crate::contract_generated::OPTICAL_MIN_TAB_WIDTH_DP;
    pub const MAX_TAB_WIDTH_DP: f32 = crate::contract_generated::OPTICAL_MAX_TAB_WIDTH_DP;
    pub const MAX_BAR_WIDTH_DP: f32 = crate::contract_generated::OPTICAL_MAX_BAR_WIDTH_DP;
    pub const BAR_INNER_PADDING_DP: f32 = crate::contract_generated::OPTICAL_BAR_INNER_PADDING_DP;

    /// Inward continuous squircle curve parameter (-1.0 = G2 inward continuous corner).
    pub const CORNER_SMOOTHING: f32 = crate::contract_generated::OPTICAL_CORNER_SMOOTHING;

    /// Resting indicator pill fill alpha.
    pub const RESTING_INDICATOR_ALPHA: f32 = crate::contract_generated::OPTICAL_RESTING_INDICATOR_ALPHA;

    /// Active indicator press magnification (78 / 56 ≈ 1.392857x).
    pub const PILL_PRESS_SCALE: f32 = crate::contract_generated::OPTICAL_PILL_PRESS_SCALE;
    /// Tab icon/label magnification inside the refracting pill while pressed.
    pub const TAB_PRESS_SCALE: f32 = crate::contract_generated::OPTICAL_TAB_PRESS_SCALE;

    /// Softened alpha factors when window loses focus (`appearsActive == false`).
    pub const INACTIVE_SPECULAR_FACTOR: f32 = crate::contract_generated::OPTICAL_INACTIVE_SPECULAR_FACTOR;
    pub const INACTIVE_TINT_FACTOR: f32 = crate::contract_generated::OPTICAL_INACTIVE_TINT_FACTOR;

    /// Top progressive Gaussian pyramid blur radii (dp). Bottom blur is globally disabled.
    pub const TOP_BLUR_PYRAMID_RADII_DP: [f32; 5] = [32.0, 18.0, 8.0, 2.0, 0.0];

    /// WCAG auto-contrast thresholds calibrated for 24% liquid glass veil.
    pub const AUTO_CONTRAST_LIGHT_LOW: f32 = crate::contract_generated::OPTICAL_AUTO_CONTRAST_LIGHT_LOW;
    pub const AUTO_CONTRAST_LIGHT_HIGH: f32 = crate::contract_generated::OPTICAL_AUTO_CONTRAST_LIGHT_HIGH;
    pub const AUTO_CONTRAST_DARK_LOW: f32 = crate::contract_generated::OPTICAL_AUTO_CONTRAST_DARK_LOW;
    pub const AUTO_CONTRAST_DARK_HIGH: f32 = crate::contract_generated::OPTICAL_AUTO_CONTRAST_DARK_HIGH;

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

/// Verbatim AppleGlass-17 (`webroot/glass-preview.js`) highlight & side-darkening parameters.
/// All scales default to `1.0` so the math matches `glass-preview.js` 1:1 verbatim.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppleGlassEdgeParams {
    /// Master enable for AppleGlass-17 verbatim highlight & side-darkening.
    pub enabled: bool,
    /// Specular rim edge scale (`rimscale` in settings.js). `1.0` = verbatim `glass-preview.js`.
    pub rim_scale: f32,
    /// Top/bottom vibrant highlight intensity (`highlightscale`). `1.0` = verbatim `glass-preview.js`.
    pub highlight_scale: f32,
    /// Inner shadow ring diffusion (`ringscale`). `1.0` = verbatim `glass-preview.js`.
    pub ring_scale: f32,
    /// Side darkening bias multiplier (`edgebias`). `1.0` -> `colorBias = -0.30` verbatim.
    pub edge_bias_scale: f32,
    /// Side dark arc angular spread (`arcspread`). `1.0` = verbatim `glass-preview.js` angle.
    pub arc_spread_scale: f32,
    /// Clear fraction for `nativeGlassRingCoverage` (0.0..=1.0).
    pub clear_fraction: f32,
}

impl Default for AppleGlassEdgeParams {
    /// Exact 1:1 verbatim defaults from `AppleGlass-17/webroot/glass-preview.js`.
    fn default() -> Self {
        Self {
            enabled: true,
            rim_scale: 1.0,
            highlight_scale: 1.0,
            ring_scale: 1.0,
            edge_bias_scale: 1.0,
            arc_spread_scale: 1.0,
            clear_fraction: 0.0,
        }
    }
}

impl AppleGlassEdgeParams {
    /// Verbatim from `AppleGlass-17/webroot/glass-preview.js`.
    pub const DARK_ANGLE: f32 = 1.308_997_0;
    /// Verbatim from `AppleGlass-17/webroot/glass-preview.js`.
    pub const REGULAR_ANGLE_SDR: f32 = 1.850_049_0;

    /// Computes `uNativeKeyThreshold = cos(angle)`.
    /// At `arc_spread_scale == 1.0`, matches `glass-preview.js` 1:1 verbatim.
    #[inline]
    pub fn key_threshold(&self, is_dark: bool) -> f32 {
        let base = if is_dark {
            Self::DARK_ANGLE
        } else {
            Self::REGULAR_ANGLE_SDR
        };
        let eff = (base * self.arc_spread_scale.clamp(0.05, 2.0)).clamp(0.15, 2.95);
        eff.cos()
    }

    /// Computes `colorBias` for `nativeGlassBackgroundCompletion` (`-0.3` verbatim when `edge_bias_scale == 1.0`).
    #[inline]
    pub fn color_bias(&self) -> f32 {
        -0.3 * self.edge_bias_scale.clamp(0.0, 2.5)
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
    pub stroke_rotation_deg: f32,
    pub dark_highlight_strength: f32,
    pub is_identity: bool,
    /// When `true`, the engine uses this glass's own `refraction_*` / `chromatic_aberration`
    /// instead of the global smooth-optics parameters (used by the separately tunable press lens).
    pub own_optics: bool,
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
            stroke_rotation_deg: LiquidGlassTokens::PANEL_STROKE_ROTATION_DEG,
            dark_highlight_strength: LiquidGlassTokens::DARK_HIGHLIGHT_STRENGTH,
            is_identity: false,
            own_optics: false,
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
            stroke_rotation_deg: LiquidGlassTokens::PANEL_STROKE_ROTATION_DEG,
            dark_highlight_strength: LiquidGlassTokens::DARK_HIGHLIGHT_STRENGTH,
            is_identity: false,
            own_optics: false,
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
            stroke_rotation_deg: LiquidGlassTokens::PANEL_STROKE_ROTATION_DEG,
            dark_highlight_strength: LiquidGlassTokens::DARK_HIGHLIGHT_STRENGTH,
            is_identity: false,
            own_optics: false,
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
            stroke_rotation_deg: LiquidGlassTokens::PILL_STROKE_ROTATION_DEG,
            dark_highlight_strength: LiquidGlassTokens::DARK_PILL_HIGHLIGHT_STRENGTH,
            is_identity: false,
            own_optics: false,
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
            stroke_rotation_deg: 0.0,
            dark_highlight_strength: 0.0,
            is_identity: true,
            own_optics: false,
        }
    }

    /// Whether this glass surface draws the mandatory `AppleGlass-17` optical edge highlight.
    /// Returns `false` for `Identity` and opaque `ReduceTransparency` fallbacks.
    #[inline]
    pub const fn has_edge(&self) -> bool {
        !self.is_identity
            && (self.blur_radius_dp > 0.0
                || self.refraction_height_dp > 0.0
                || self.refraction_amount_dp > 0.0)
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

    /// Opt out of the global smooth-optics override so this glass keeps its own lens params.
    #[inline]
    pub const fn with_own_optics(mut self, enabled: bool) -> Self {
        self.own_optics = enabled;
        self
    }

    /// Resolves the effective fill tint for a material not built from a role.
    ///
    /// Role-resolved glasses (`GlassSurfaceRole::to_liquid_glass_with_range`) already carry the
    /// window-inactive attenuation in `tint_color`, so this must NOT apply it a second time.
    #[inline]
    pub fn resolve_tint(&self, is_dark: bool) -> ColorF {
        self.tint_color
            .unwrap_or_else(|| LiquidGlassTokens::default_tint(is_dark))
    }
}

/// Semantic usage/environment role for Liquid Glass surfaces.
///
/// Mirrors SwiftUI 27 / macOS 27's unified Liquid Glass transparency slider:
/// ONE global `glass_clarity` knob (`0.0` = Ultra-Clear / 最透明 .. `1.0` = Tinted / 最磨砂)
/// maps through each role's own clarity curve so, for example, at `0.0`:
/// - `DesktopWidget` has `0.0 dp` blur (crystal clear, zero blur)
/// - `ContextMenu` still retains `7.5 dp` blur (always legible!)
/// - `Modal` retains `16.0 dp` blur (strong readability floor)
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GlassSurfaceRole {
    /// Desktop / ambient floating widgets (`0.0 ..= 14.0 dp` blur — 0 dp at ultra-clear).
    DesktopWidget = 0,
    /// Toolbar capsules, icon buttons, floating tab bars (`0.0 ..= 5.0 dp`).
    Chrome = 1,
    /// `NavigationSplitView` docked sidebar (`10.0 ..= 18.0 dp` blur, 75%–85% veil).
    Sidebar = 2,
    /// Right-click `.contextMenu`, `Menu`, `Picker` dropdown (`7.5 ..= 18.0 dp` — retains blur).
    ContextMenu = 3,
    /// `.popover`, `.help` tooltip, Spotlight command palette (`5.0 ..= 18.0 dp`).
    Popover = 4,
    /// `.sheet` & `.alert` modal presentations (`16.0 ..= 30.0 dp`, frosted modal readability floor).
    Modal = 5,
    /// Floating notification / status toast (`4.0 ..= 16.0 dp`).
    Toast = 6,
    /// Press-to-glassify slider / toggle thumb lens (`0.0 dp` blur, 50% veil, press-swell lens).
    ControlLens = 7,
    /// Floating SwiftUI 27 `TabView` capsule bar (`2.0 ..= 14.0 dp`, supports prominent tab & badges).
    TabBar = 8,
    /// Grouped `.toolbar`, `ToolbarOverflowMenu` & `GlassMenuBar` (`2.0 ..= 12.0 dp`).
    Toolbar = 9,
    /// Docked right `.inspector` Liquid Glass pane (`8.0 ..= 20.0 dp`, high readability veil).
    Inspector = 10,
    /// Glass input chrome (`GlassSearchField`, `GlassComboBox`, `GlassTokenField`, `GlassRangeSlider`).
    InputGlass = 11,
}

/// Per-role clarity range endpoints & corner radius for `clarity = 0.0` (ultra-clear) to `1.0` (tinted).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassClarityRange {
    pub blur_min_dp: f32,
    pub blur_max_dp: f32,
    pub tint_min_light: f32,
    pub tint_max_light: f32,
    pub tint_min_dark: f32,
    pub tint_max_dark: f32,
    pub refr_clear_dp: f32,
    pub refr_tinted_dp: f32,
    pub sat_clear: f32,
    pub sat_tinted: f32,
    pub corner_radius_dp: f32,
    /// Straight RGB hex (`0xRRGGBB`) for light-mode veil tint.
    pub tint_rgb_light: u32,
    /// Straight RGB hex (`0xRRGGBB`) for dark-mode veil tint.
    pub tint_rgb_dark: u32,
}

impl GlassClarityRange {
    /// Mask (veil) color RGB for the given appearance.
    #[inline]
    pub const fn mask_rgb(&self, is_dark: bool) -> u32 {
        if is_dark {
            self.tint_rgb_dark
        } else {
            self.tint_rgb_light
        }
    }
}

/// Resolved concrete optical parameters for a specific `GlassSurfaceRole`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedGlassSurface {
    pub role: GlassSurfaceRole,
    pub blur_dp: f32,
    pub tint_alpha: f32,
    pub tint_color: ColorF,
    pub refraction_height_dp: f32,
    pub refraction_amount_dp: f32,
    pub saturation: f32,
    pub corner_radius_dp: f32,
}

impl GlassSurfaceRole {
    pub const COUNT: usize = 12;

    pub const ALL: [Self; Self::COUNT] = [
        Self::DesktopWidget,
        Self::Chrome,
        Self::Sidebar,
        Self::ContextMenu,
        Self::Popover,
        Self::Modal,
        Self::Toast,
        Self::ControlLens,
        Self::TabBar,
        Self::Toolbar,
        Self::Inspector,
        Self::InputGlass,
    ];

    /// All 12 roles shown in the `参数调节` tab (defaults are the tuned, frozen values).
    pub const TUNABLE: [Self; Self::COUNT] = Self::ALL;

    #[inline]
    pub const fn default_ranges() -> [GlassClarityRange; Self::COUNT] {
        [
            Self::DesktopWidget.range(),
            Self::Chrome.range(),
            Self::Sidebar.range(),
            Self::ContextMenu.range(),
            Self::Popover.range(),
            Self::Modal.range(),
            Self::Toast.range(),
            Self::ControlLens.range(),
            Self::TabBar.range(),
            Self::Toolbar.range(),
            Self::Inspector.range(),
            Self::InputGlass.range(),
        ]
    }

    #[inline]
    pub const fn label(self) -> &'static str {
        match self {
            Self::DesktopWidget => "桌面组件",
            Self::Chrome => "铬层控件",
            Self::Sidebar => "侧边栏",
            Self::ContextMenu => "右键菜单",
            Self::Popover => "气泡面板",
            Self::Modal => "模态弹层",
            Self::Toast => "轻提示",
            Self::ControlLens => "按压透镜",
            Self::TabBar => "悬浮标签",
            Self::Toolbar => "工具栏",
            Self::Inspector => "检视面板",
            Self::InputGlass => "输入玻璃",
        }
    }

    #[inline]
    pub const fn range(self) -> GlassClarityRange {
        crate::contract_generated::contract_glass_role_range(self)
    }

    /// Evaluates a concrete `GlassClarityRange` for a global `clarity` (`0.0..=1.0`).
    #[inline]
    pub fn resolve_with_range(
        self,
        r: GlassClarityRange,
        clarity: f32,
        is_dark: bool,
        appears_active: bool,
        reduce_transparency: bool,
    ) -> ResolvedGlassSurface {
        let base_rgb = ColorF::from_hex(r.mask_rgb(is_dark));
        if reduce_transparency {
            let solid = if is_dark {
                crate::contract_generated::DARK_PALETTE.reduced_transparency_surface
            } else {
                crate::contract_generated::LIGHT_PALETTE.reduced_transparency_surface
            };
            return ResolvedGlassSurface {
                role: self,
                blur_dp: 0.0,
                tint_alpha: 1.0,
                tint_color: solid.with_alpha(1.0),
                refraction_height_dp: 0.0,
                refraction_amount_dp: 0.0,
                saturation: 1.0,
                corner_radius_dp: r.corner_radius_dp,
            };
        }

        let t = clarity.clamp(0.0, 1.0);
        let lerp = |a: f32, b: f32| a + (b - a) * t;
        let blur_dp = lerp(r.blur_min_dp, r.blur_max_dp.max(r.blur_min_dp));
        let raw_a = if is_dark {
            lerp(r.tint_min_dark, r.tint_max_dark.max(r.tint_min_dark))
        } else {
            lerp(r.tint_min_light, r.tint_max_light.max(r.tint_min_light))
        };
        let eff_a = if appears_active {
            raw_a
        } else {
            raw_a * LiquidGlassTokens::INACTIVE_TINT_FACTOR
        }
        .clamp(0.0, 1.0);
        let refr_amt = lerp(r.refr_clear_dp, r.refr_tinted_dp);

        ResolvedGlassSurface {
            role: self,
            blur_dp,
            tint_alpha: eff_a,
            tint_color: base_rgb.with_alpha(eff_a),
            refraction_height_dp: (refr_amt * 1.2).max(0.0),
            refraction_amount_dp: refr_amt,
            saturation: lerp(r.sat_clear, r.sat_tinted),
            corner_radius_dp: r.corner_radius_dp,
        }
    }

    /// Evaluates this role's default optical parameters for a global `clarity` (`0.0..=1.0`).
    #[inline]
    pub fn resolve(
        self,
        clarity: f32,
        is_dark: bool,
        appears_active: bool,
        reduce_transparency: bool,
    ) -> ResolvedGlassSurface {
        self.resolve_with_range(self.range(), clarity, is_dark, appears_active, reduce_transparency)
    }

    /// Builds a `LiquidGlass` material descriptor directly from this role and global clarity.
    #[inline]
    pub fn to_liquid_glass_with_range(
        self,
        r: GlassClarityRange,
        clarity: f32,
        is_dark: bool,
        appears_active: bool,
        reduce_transparency: bool,
    ) -> LiquidGlass {
        let s = self.resolve_with_range(r, clarity, is_dark, appears_active, reduce_transparency);
        LiquidGlass {
            blur_radius_dp: s.blur_dp,
            saturation: s.saturation,
            tint_color: Some(s.tint_color),
            refraction_height_dp: s.refraction_height_dp,
            refraction_amount_dp: s.refraction_amount_dp,
            depth_effect: matches!(self, Self::ControlLens),
            chromatic_aberration: if matches!(self, Self::ControlLens) && !reduce_transparency {
                LiquidGlassTokens::PILL_CHROMATIC_ABERRATION
            } else {
                0.0
            },
            interactive: matches!(
                self,
                Self::Chrome | Self::ControlLens | Self::DesktopWidget | Self::TabBar | Self::Toolbar
            ),
            stroke_rotation_deg: LiquidGlassTokens::PANEL_STROKE_ROTATION_DEG,
            dark_highlight_strength: LiquidGlassTokens::DARK_HIGHLIGHT_STRENGTH,
            is_identity: false,
            own_optics: false,
        }
    }

    #[inline]
    pub fn to_liquid_glass(
        self,
        clarity: f32,
        is_dark: bool,
        appears_active: bool,
        reduce_transparency: bool,
    ) -> LiquidGlass {
        self.to_liquid_glass_with_range(
            self.range(),
            clarity,
            is_dark,
            appears_active,
            reduce_transparency,
        )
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
