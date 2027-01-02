// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.material

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.material.internal.DesignContractGenerated
import top.yukonga.glassui.kmp.material.internal.GlassTokensGenerated

/**
 * Mirrors SwiftUI 27 `@Environment(\.appearsActive)`.
 *
 * When `false` (e.g. an unfocused Desktop/Windows window or inactive split-screen pane),
 * liquid glass surfaces gently soften specular highlights and tint contrast to communicate
 * window focus — keeping macOS (SwiftUI 27), Windows (Skiko), and Android aligned.
 */
val LocalAppearsActive = compositionLocalOf { true }

/**
 * Global Liquid Glass clarity knob (`0f..1f`) — the single app-wide transparency control,
 * mirroring iOS 27's Liquid Glass appearance slider and Windows' `ThemeConfig.set_glass_clarity`.
 *
 * Clarity is a **blur + veil knob**: it scales the glass blur radius
 * ([LiquidGlassTokens.resolveClarityBlur]) and the translucent veil alpha
 * ([LiquidGlassTokens.resolveClarityTint]) together.
 *
 * - `0.0f`: 最通透 — low veil, crisp light blur
 * - `0.35f`: Canonical cross-platform default ([DefaultGlassClarity], from `contract.v1.json`)
 * - `0.5f`: Mathematical neutral scaling point for blur/veil interpolation
 * - `1.0f`: 最浓色 — high-contrast tinted frost (higher veil opacity & heavier blur)
 *
 * Wire it once at the app root (see `GlassUITheme`) so every liquid glass surface follows it.
 */
val LocalGlassClarity = compositionLocalOf { DefaultGlassClarity }

/**
 * Mirrors iOS's **Reduce Transparency** accessibility setting.
 * When `true`, liquid glass chrome gracefully falls back to high-contrast solid surfaces.
 */
val LocalReduceTransparency = compositionLocalOf { false }

/**
 * Single source of truth for dark-theme polarity across all glass components, avoiding repeated
 * `GlassTheme.colorScheme.background.luminance() < 0.5f` checks.
 */
val LocalIsDarkTheme = compositionLocalOf<Boolean?> { null }

/**
 * Canonical design tokens derived from LiquidTab's liquid glass material and floating language,
 * aligned with SwiftUI 27's clear chrome-over-solid-content hierarchy.
 */
object LiquidGlassTokens {
    /** Canonical blur radii generated from Windows `glass-core/src/tokens.rs`. */
    val DefaultBlurRadius: Dp = GlassTokensGenerated.DEFAULT_BLUR_RADIUS_DP.dp
    val ClearBlurRadius: Dp = GlassTokensGenerated.CLEAR_BLUR_RADIUS_DP.dp
    val OverlayBlurRadius: Dp = GlassTokensGenerated.OVERLAY_BLUR_RADIUS_DP.dp
    const val DefaultSaturation: Float = GlassTokensGenerated.DEFAULT_SATURATION

    /** Canonical translucent chrome veil (White / #211F26 at 24%). */
    val LightTint: Color = Color(
        GlassTokensGenerated.LIGHT_TINT_R,
        GlassTokensGenerated.LIGHT_TINT_G,
        GlassTokensGenerated.LIGHT_TINT_B,
        GlassTokensGenerated.LIGHT_TINT_A,
    )
    val DarkTint: Color = Color(
        GlassTokensGenerated.DARK_TINT_R,
        GlassTokensGenerated.DARK_TINT_G,
        GlassTokensGenerated.DARK_TINT_B,
        GlassTokensGenerated.DARK_TINT_A,
    )

    /** Solid content palette sourced from `design-contract/contract.v1.json`. */
    val LightPageBg: Color = DesignContractGenerated.LIGHT_PALETTE.surfaceCanvas
    val DarkPageBg: Color = DesignContractGenerated.DARK_PALETTE.surfaceCanvas
    val LightCardBg: Color = DesignContractGenerated.LIGHT_PALETTE.surfacePrimary
    val DarkCardBg: Color = DesignContractGenerated.DARK_PALETTE.surfacePrimary
    val LightInspectorBg: Color = DesignContractGenerated.LIGHT_PALETTE.surfaceSecondary
    val DarkInspectorBg: Color = DesignContractGenerated.DARK_PALETTE.surfaceSecondary
    val LightFillBg: Color = DesignContractGenerated.LIGHT_PALETTE.fillSecondary
    val DarkFillBg: Color = DesignContractGenerated.DARK_PALETTE.fillSecondary
    val LightHairline: Color = DesignContractGenerated.LIGHT_PALETTE.borderSeparator
    val DarkHairline: Color = DesignContractGenerated.DARK_PALETTE.borderSeparator
    val CardCornerRadius: Dp = DesignContractGenerated.SHAPE_CARD_RADIUS_DP.dp

    /** Outer lens refraction band height & displacement (crisp optical rim without center streaks). */
    val OuterRefractionHeight: Dp = GlassTokensGenerated.OUTER_REFRACTION_HEIGHT_DP.dp
    val OuterRefractionAmount: Dp = GlassTokensGenerated.OUTER_REFRACTION_AMOUNT_DP.dp

    /** Active indicator pressed lens refraction & chromatic dispersion. */
    val PillRefractionHeight: Dp = GlassTokensGenerated.PILL_REFRACTION_HEIGHT_DP.dp
    val PillRefractionAmount: Dp = GlassTokensGenerated.PILL_REFRACTION_AMOUNT_DP.dp
    const val PillChromaticAberration: Float = GlassTokensGenerated.PILL_CHROMATIC_ABERRATION

    /** Dual-peak bloom stroke thickness & base alpha multiplier. */
    val StrokeWidth: Dp = GlassTokensGenerated.STROKE_WIDTH_DP.dp
    const val StrokeBaseAlpha: Float = GlassTokensGenerated.STROKE_BASE_ALPHA
    const val PanelStrokeRotationDegrees: Float = GlassTokensGenerated.PANEL_STROKE_ROTATION_DEG
    const val PillStrokeRotationDegrees: Float = GlassTokensGenerated.PILL_STROKE_ROTATION_DEG
    const val DarkHighlightStrength: Float = GlassTokensGenerated.DARK_HIGHLIGHT_STRENGTH
    const val DarkPillHighlightStrength: Float = GlassTokensGenerated.DARK_PILL_HIGHLIGHT_STRENGTH

    /** Whisper-light airy ambient drop shadow. */
    val ShadowBlurRadius: Dp = GlassTokensGenerated.SHADOW_BLUR_RADIUS_DP.dp
    const val LightShadowAlpha: Float = GlassTokensGenerated.LIGHT_SHADOW_ALPHA
    const val DarkShadowAlpha: Float = GlassTokensGenerated.DARK_SHADOW_ALPHA

    /** Floating bottom navigation bar geometry. */
    val BarHeight: Dp = GlassTokensGenerated.BAR_HEIGHT_DP.dp
    val TabWidth: Dp = GlassTokensGenerated.TAB_WIDTH_DP.dp
    val MinTabWidth: Dp = GlassTokensGenerated.MIN_TAB_WIDTH_DP.dp
    val MaxTabWidth: Dp = GlassTokensGenerated.MAX_TAB_WIDTH_DP.dp
    val MaxBarWidth: Dp = GlassTokensGenerated.MAX_BAR_WIDTH_DP.dp
    val BarInnerPadding: Dp = GlassTokensGenerated.BAR_INNER_PADDING_DP.dp

    /** Docked sidebar / inspector metrics. */
    val SidebarWidth: Dp = GlassTokensGenerated.SIDEBAR_WIDTH_DP.dp
    val InspectorWidth: Dp = GlassTokensGenerated.INSPECTOR_WIDTH_DP.dp
    const val SidebarLockedVeilAlpha: Float = GlassTokensGenerated.SIDEBAR_LOCKED_VEIL_ALPHA
    const val SidebarLockedFrost: Float = GlassTokensGenerated.SIDEBAR_LOCKED_FROST_DP
    const val SidebarLightVeilAlpha: Float = GlassTokensGenerated.SIDEBAR_LIGHT_VEIL_ALPHA

    /** Inward continuous squircle curve parameter (G2, -1). */
    const val CornerSmoothing: Float = GlassTokensGenerated.CORNER_SMOOTHING
    const val RestingIndicatorAlpha: Float = GlassTokensGenerated.RESTING_INDICATOR_ALPHA
    const val PillPressScale: Float = GlassTokensGenerated.PILL_PRESS_SCALE
    const val TabPressScale: Float = GlassTokensGenerated.TAB_PRESS_SCALE
    const val InactiveSpecularFactor: Float = GlassTokensGenerated.INACTIVE_SPECULAR_FACTOR
    const val InactiveTintFactor: Float = GlassTokensGenerated.INACTIVE_TINT_FACTOR
    const val AutoContrastLightLow: Float = GlassTokensGenerated.AUTO_CONTRAST_LIGHT_LOW
    const val AutoContrastLightHigh: Float = GlassTokensGenerated.AUTO_CONTRAST_LIGHT_HIGH
    const val AutoContrastDarkLow: Float = GlassTokensGenerated.AUTO_CONTRAST_DARK_LOW
    const val AutoContrastDarkHigh: Float = GlassTokensGenerated.AUTO_CONTRAST_DARK_HIGH

    /** Returns the canonical light or dark translucent tint. */
    @Stable
    fun defaultTint(isDark: Boolean): Color = if (isDark) DarkTint else LightTint

    /** Returns the canonical ambient drop shadow alpha. */
    @Stable
    fun shadowAlpha(isDark: Boolean): Float = if (isDark) DarkShadowAlpha else LightShadowAlpha

    @Stable
    fun pageBackground(isDark: Boolean): Color = if (isDark) DarkPageBg else LightPageBg

    @Stable
    fun cardBackground(isDark: Boolean): Color = if (isDark) DarkCardBg else LightCardBg

    @Stable
    fun cardBorder(isDark: Boolean): Color =
        if (isDark) DesignContractGenerated.DARK_PALETTE.borderSubtle else DesignContractGenerated.LIGHT_PALETTE.borderSubtle

    @Stable
    fun inputFill(isDark: Boolean): Color = if (isDark) DarkFillBg else LightFillBg

    @Stable
    fun textFieldBackground(isDark: Boolean, focused: Boolean = false): Color = when {
        isDark && focused -> Color(0x14FFFFFF)
        isDark -> Color(0x0DFFFFFF)
        focused -> Color.White
        else -> Color(0x08000000)
    }

    @Stable
    fun hairline(isDark: Boolean): Color = if (isDark) DarkHairline else LightHairline

    @Stable
    fun primaryInk(isDark: Boolean): Color =
        if (isDark) DesignContractGenerated.DARK_PALETTE.foregroundBase else DesignContractGenerated.LIGHT_PALETTE.foregroundBase

    @Stable
    fun secondaryInk(isDark: Boolean): Color =
        primaryInk(isDark).copy(alpha = DesignContractGenerated.FOREGROUND_ALPHA_SECONDARY)

    /** Canonical destructive semantic color sourced from `design-contract/contract.v1.json`. */
    val DestructiveColor: Color = DesignContractGenerated.LIGHT_PALETTE.statusDanger

    @Stable
    fun destructiveColor(isDark: Boolean): Color =
        if (isDark) DesignContractGenerated.DARK_PALETTE.statusDanger else DesignContractGenerated.LIGHT_PALETTE.statusDanger

    /** Global selected-row block alpha (`SELECTION_BLOCK_ALPHA = 0.90` in `primitives.rs`). */
    const val SelectionBlockAlpha: Float = 0.90f

    @Stable
    fun selectionBlock(accent: Color): Color = accent.copy(alpha = SelectionBlockAlpha)

    @Stable
    fun rowSelectedFill(accent: Color, isDark: Boolean): Color =
        accent.copy(alpha = if (isDark) 0.22f else 0.11f)

    /** Modal presentation dimmer; strong enough to separate sheets / dialogs from busy content. */
    @Stable
    fun modalScrim(isDark: Boolean): Color =
        Color.Black.copy(alpha = if (isDark) 0.50f else 0.28f)

    @Stable
    fun hoverFill(isDark: Boolean): Color =
        if (isDark) Color(0x1FFFFFFF) else Color(0x14000000)

    @Stable
    fun pressVeil(isDark: Boolean): Color =
        if (isDark) Color(0x24FFFFFF) else Color(0x18000000)

    @Stable
    fun solidFallback(isDark: Boolean): Color =
        if (isDark) DesignContractGenerated.DARK_PALETTE.reducedTransparencySurface
        else DesignContractGenerated.LIGHT_PALETTE.reducedTransparencySurface

    @Stable
    fun toggleInactiveTrack(isDark: Boolean): Color =
        if (isDark) Color(0x29FFFFFF) else Color(0x21000000)

    @Stable
    fun sliderTrack(isDark: Boolean): Color =
        if (isDark) Color(0x24FFFFFF) else Color(0x1A000000)

    @Stable
    fun segmentedTrack(isDark: Boolean): Color =
        if (isDark) Color(0x12FFFFFF) else Color(0x0D000000)

    @Stable
    fun segmentedThumb(isDark: Boolean): Color =
        if (isDark) Color(0xE03D404C) else Color(0xF5FFFFFF)

    @Stable
    fun progressTrack(isDark: Boolean): Color =
        if (isDark) Color(0x24FFFFFF) else Color(0x17000000)

    @Stable
    fun tabRestingPill(isDark: Boolean): Color =
        if (isDark) Color(0x3D000000) else Color(0x16000000)

    @Stable
    fun badgeBackground(color: Color, isDark: Boolean): Color =
        color.copy(alpha = if (isDark) 0.18f else 0.11f)

    @Stable
    fun tableZebra(isDark: Boolean): Color =
        if (isDark) Color(0x06FFFFFF) else Color(0x05000000)

    /**
     * Scales an ad-hoc (non-role) glass tint alpha by the global [clarity] knob (`0f..1f`).
     * Role-backed surfaces use the per-role endpoints in [GlassSurfaceRole.resolve] instead.
     */
    @Stable
    fun resolveClarityTint(baseTint: Color, clarity: Float, isDark: Boolean): Color {
        // An explicit fully-transparent tint never invents a veil at any clarity.
        if (baseTint.alpha <= 0.0001f) return baseTint
        val c = clarity.coerceIn(0f, 1f)
        val a = if (c <= 0.5f) {
            val t = c / 0.5f
            // Purely proportional low endpoint: transparent/low-alpha glass must never become MORE opaque
            // at clarity 0 (which previously caused a non-monotonic jump for Clear/transparent tints).
            val low = baseTint.alpha * 0.45f
            low + (baseTint.alpha - low) * t
        } else {
            val t = (c - 0.5f) / 0.5f
            val high = maxOf(baseTint.alpha, if (isDark) 0.90f else 0.92f)
            baseTint.alpha + (high - baseTint.alpha) * t
        }
        return baseTint.copy(alpha = a.coerceIn(0f, 1f))
    }

    /** Scales an ad-hoc (non-role) blur radius by the global [clarity] knob (`0f..1f`). */
    @Stable
    fun resolveClarityBlur(baseBlur: Dp, clarity: Float): Dp {
        if (baseBlur.value <= 0f) return 0.dp
        val c = clarity.coerceIn(0f, 1f)
        val mult = if (c <= 0.5f) {
            0.55f + (c / 0.5f) * 0.45f
        } else {
            1.0f + ((c - 0.5f) / 0.5f) * 1.15f
        }
        return (baseBlur.value * mult).dp
    }

    /**
     * SwiftUI 27 `ConcentricRectangle` / Windows `concentric_radius` helper:
     * `(outerRadius - inset).clamp(0, innerMinDimension / 2)`.
     */
    @Stable
    fun concentricRadius(outerRadius: Dp, inset: Dp, innerMinDimension: Dp = Dp.Unspecified): Dp {
        val raw = (outerRadius - inset).coerceAtLeast(0.dp)
        return if (innerMinDimension == Dp.Unspecified) {
            raw
        } else {
            raw.coerceAtMost((innerMinDimension / 2f).coerceAtLeast(0.dp))
        }
    }
}

/**
 * SwiftUI 27-aligned Liquid Glass material descriptor (`Glass.regular`, `Glass.clear`, `Glass.identity`).
 *
 * Rendered via the single AppleGlass-17 optical pipeline:
 * vibrancy (1.5x saturation) → crisp Gaussian blur → SDF rim refraction / 7-band dispersion →
 * AppleGlass-17 tone-mapped face (role tint folded into the clarity-driven veil) + verbatim
 * highlight / side-darkening edge.
 *
 * Fluent modifiers mirror SwiftUI 27:
 * ```kotlin
 * LiquidGlass.Regular.tint(primary.copy(alpha = 0.72f)).interactive()
 * ```
 */
@Immutable
data class LiquidGlass(
    val blurRadius: Dp = LiquidGlassTokens.DefaultBlurRadius,
    val saturation: Float = LiquidGlassTokens.DefaultSaturation,
    val tintColor: Color = Color.Unspecified,
    val refractionHeight: Dp = LiquidGlassTokens.OuterRefractionHeight,
    val refractionAmount: Dp = LiquidGlassTokens.OuterRefractionAmount,
    val depthEffect: Boolean = false,
    val chromaticAberration: Float = 0f,
    val interactive: Boolean = false,
    val strokeRotationDegrees: Float = LiquidGlassTokens.PanelStrokeRotationDegrees,
    val darkHighlightStrength: Float = LiquidGlassTokens.DarkHighlightStrength,
    val isIdentity: Boolean = false,
    /** Semantic role whose generated endpoint table drives resolution; `null` = ad-hoc glass. */
    val role: GlassSurfaceRole? = null,
) {
    /** Binds this glass descriptor to a semantic role (blur, veil, refraction and saturation follow it). */
    @Stable
    fun withRole(role: GlassSurfaceRole): LiquidGlass = copy(role = role)

    /** Applies a custom translucent tint color (mirrors SwiftUI `.tint(_:)`). */
    @Stable
    fun tint(color: Color): LiquidGlass = copy(tintColor = color)

    /** Marks the glass surface as touch/pointer reactive (mirrors SwiftUI `.interactive(_:)`). */
    @Stable
    fun interactive(isEnabled: Boolean = true): LiquidGlass = copy(interactive = isEnabled)

    /** Overrides the crisp Gaussian backdrop blur radius. */
    @Stable
    fun blur(radius: Dp): LiquidGlass = copy(blurRadius = radius)

    /** Overrides the SDF lens refraction parameters. */
    @Stable
    fun lens(
        refractionHeight: Dp = this.refractionHeight,
        refractionAmount: Dp = this.refractionAmount,
        depthEffect: Boolean = this.depthEffect,
        chromaticAberration: Float = this.chromaticAberration,
    ): LiquidGlass = copy(
        refractionHeight = refractionHeight,
        refractionAmount = refractionAmount,
        depthEffect = depthEffect,
        chromaticAberration = chromaticAberration,
    )

    /** Overrides the primary specular highlight rotation (degrees, UV-clockwise). */
    @Stable
    fun strokeRotation(degrees: Float): LiquidGlass = copy(strokeRotationDegrees = degrees)

    /** Resolves the tint fill for the current theme. */
    @Stable
    fun resolveTint(isDark: Boolean): Color = if (tintColor != Color.Unspecified) {
        tintColor
    } else {
        LiquidGlassTokens.defaultTint(isDark)
    }

    companion object {
        /**
         * Standard LiquidTab floating chrome glass (mirrors SwiftUI `Glass.regular`).
         * Uses 4 dp crisp blur, 1.5x vibrancy, 12/10 dp rim refraction, 24% tint, and 0° vertical dual-peak stroke.
         */
        @Stable
        val Regular: LiquidGlass = LiquidGlass()

        /**
         * Ultra-clear liquid glass with minimal tint and refraction (mirrors SwiftUI `Glass.clear`).
         */
        @Stable
        val Clear: LiquidGlass = LiquidGlass(
            blurRadius = LiquidGlassTokens.ClearBlurRadius,
            saturation = 1.35f,
            tintColor = Color.White.copy(alpha = 0.12f),
            refractionHeight = 10.dp,
            refractionAmount = 10.dp,
        )

        /**
         * Overlay glass for floating dialogs, bottom sheets, and popovers.
         * Keeps LiquidTab's clarity (8 dp crisp blur, zero heavy frosted slab) with readable tint.
         */
        @Stable
        val Overlay: LiquidGlass = LiquidGlass(
            blurRadius = LiquidGlassTokens.OverlayBlurRadius,
            saturation = LiquidGlassTokens.DefaultSaturation,
            refractionHeight = 12.dp,
            refractionAmount = 10.dp,
        )

        /**
         * Active floating pill/indicator glass with 7-band chromatic dispersion.
         */
        @Stable
        val PillLens: LiquidGlass = LiquidGlass(
            blurRadius = 0.dp,
            saturation = 1.0f,
            tintColor = Color.Transparent,
            refractionHeight = LiquidGlassTokens.PillRefractionHeight,
            refractionAmount = LiquidGlassTokens.PillRefractionAmount,
            depthEffect = true,
            chromaticAberration = LiquidGlassTokens.PillChromaticAberration,
            interactive = true,
            strokeRotationDegrees = LiquidGlassTokens.PillStrokeRotationDegrees,
            darkHighlightStrength = LiquidGlassTokens.DarkPillHighlightStrength,
        )

        /**
         * Disabled / identity glass (mirrors SwiftUI `Glass.identity`).
         */
        @Stable
        val Identity: LiquidGlass = LiquidGlass(
            blurRadius = 0.dp,
            saturation = 1f,
            tintColor = Color.Transparent,
            refractionHeight = 0.dp,
            refractionAmount = 0.dp,
            isIdentity = true,
        )

        /**
         * Prominent tinted liquid glass for primary floating actions (mirrors SwiftUI `.glassProminent`).
         */
        @Stable
        fun prominent(tint: Color): LiquidGlass = Regular.copy(
            tintColor = tint.copy(alpha = 0.86f),
            refractionHeight = 18.dp,
            refractionAmount = 16.dp,
            interactive = true,
        )
    }
}

/** Effective optical values after applying clarity, window focus and reduce-transparency. */
@Immutable
data class ResolvedLiquidGlass(
    val blurRadius: Dp,
    val saturation: Float,
    val tintColor: Color,
    val refractionHeight: Dp,
    val refractionAmount: Dp,
    val depthEffect: Boolean,
    val chromaticAberration: Float,
    val strokeEnabled: Boolean,
    val highlightFactor: Float,
    val isSolidFallback: Boolean,
)

/**
 * Single resolution path shared by `Modifier.glassEffect` and the panel/glass wrappers.
 * Role-backed glass uses the canonical 12-role endpoint table exactly once; ad-hoc glass uses
 * the generic clarity scaling. `reduceTransparency` collapses every surface to a solid matte.
 */
fun LiquidGlass.resolveForEnvironment(
    isDark: Boolean,
    clarity: Float,
    appearsActive: Boolean,
    reduceTransparency: Boolean,
): ResolvedLiquidGlass {
    val semanticRole = role
    if (semanticRole != null) {
        val s = semanticRole.resolve(clarity, isDark, appearsActive, reduceTransparency)
        val customTint = tintColor != Color.Unspecified
        val resolvedTint = if (customTint) {
            if (reduceTransparency) {
                tintColor.copy(alpha = 1f)
            } else {
                LiquidGlassTokens.resolveClarityTint(tintColor, clarity, isDark).let {
                    if (appearsActive) it else it.copy(alpha = it.alpha * LiquidGlassTokens.InactiveTintFactor)
                }
            }
        } else {
            s.tintColor
        }
        return ResolvedLiquidGlass(
            blurRadius = if (reduceTransparency) 0.dp else s.blurDp.dp,
            saturation = if (reduceTransparency) 1f else s.saturation,
            tintColor = resolvedTint,
            refractionHeight = if (reduceTransparency) 0.dp else s.refractionHeightDp.dp,
            refractionAmount = if (reduceTransparency) 0.dp else s.refractionAmountDp.dp,
            depthEffect = depthEffect && !reduceTransparency,
            chromaticAberration = if (reduceTransparency) 0f else chromaticAberration,
            // AppleGlass-17 highlight + side-darkening is mandatory on every non-identity glass surface.
            strokeEnabled = !reduceTransparency,
            highlightFactor = if (appearsActive) 1f else LiquidGlassTokens.InactiveSpecularFactor,
            isSolidFallback = reduceTransparency,
        )
    }
    val baseTint = resolveTint(isDark)
    val tint = if (reduceTransparency) {
        if (tintColor != Color.Unspecified) tintColor.copy(alpha = 1f) else Color.Unspecified
    } else {
        LiquidGlassTokens.resolveClarityTint(baseTint, clarity, isDark).let {
            if (appearsActive) it else it.copy(alpha = it.alpha * LiquidGlassTokens.InactiveTintFactor)
        }
    }
    return ResolvedLiquidGlass(
        blurRadius = if (reduceTransparency) 0.dp else LiquidGlassTokens.resolveClarityBlur(blurRadius, clarity),
        saturation = if (reduceTransparency) 1f else saturation,
        tintColor = tint,
        refractionHeight = if (reduceTransparency) 0.dp else refractionHeight,
        refractionAmount = if (reduceTransparency) 0.dp else refractionAmount,
        depthEffect = depthEffect && !reduceTransparency,
        chromaticAberration = if (reduceTransparency) 0f else chromaticAberration,
        strokeEnabled = !reduceTransparency,
        highlightFactor = if (appearsActive) 1f else LiquidGlassTokens.InactiveSpecularFactor,
        isSolidFallback = reduceTransparency,
    )
}
