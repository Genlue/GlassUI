// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.material

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * Mirrors SwiftUI 27 `@Environment(\.appearsActive)`.
 *
 * When `false` (e.g. an unfocused Desktop/Windows window or inactive split-screen pane),
 * liquid glass surfaces gently soften specular highlights and tint contrast to communicate
 * window focus — keeping macOS (SwiftUI 27), Windows (Skiko), and Android aligned.
 */
val LocalAppearsActive = compositionLocalOf { true }

/**
 * Canonical design tokens derived from LiquidTab's liquid glass material and floating language,
 * aligned with SwiftUI 27's clear chrome-over-solid-content hierarchy.
 */
object LiquidGlassTokens {
    /** Crisp default blur radius for floating bars, tabs, buttons, and toolbars. */
    val DefaultBlurRadius: Dp = 4.dp

    /** Slightly softer blur for floating dialogs, bottom sheets, and popups so text stays crisp. */
    val OverlayBlurRadius: Dp = 8.dp

    /** Backdrop vibrancy multiplier (`ColorMatrix.setSaturation`). */
    const val DefaultSaturation: Float = 1.5f

    /** Light mode liquid glass fill tint (24% white — crisp translucent glass without washing out content). */
    val LightTint: Color = Color.White.copy(alpha = 0.24f)

    /** Dark mode liquid glass fill tint (24% #211F26 — airy smoke glass without over-darkening backdrops). */
    val DarkTint: Color = Color(0xFF211F26).copy(alpha = 0.24f)

    /** Outer lens refraction band height & displacement (crisp optical rim without center streaks). */
    val OuterRefractionHeight: Dp = 12.dp
    val OuterRefractionAmount: Dp = 10.dp

    /** Active indicator pressed lens refraction & chromatic dispersion (LiquidTab 10/14 dp, 0.5). */
    val PillRefractionHeight: Dp = 10.dp
    val PillRefractionAmount: Dp = 14.dp
    const val PillChromaticAberration: Float = 0.5f

    /** Dual-peak bloom stroke thickness & base alpha multiplier. */
    val StrokeWidth: Dp = 1.dp
    const val StrokeBaseAlpha: Float = 0.12f

    /** Default bloom stroke light rotations (degrees, UV-clockwise). */
    const val PanelStrokeRotationDegrees: Float = -45f
    const val PillStrokeRotationDegrees: Float = 90f

    /** Multiplier for outer bar/panel bloom stroke in dark mode (LiquidTab default = 0.5). */
    const val DarkHighlightStrength: Float = 0.5f

    /** Multiplier for active pill bloom stroke in dark mode while pressed. */
    const val DarkPillHighlightStrength: Float = 0.48f

    /** Ambient floating drop shadow (LiquidTab: 10 dp, light 0.19, dark 0.14). */
    val ShadowBlurRadius: Dp = 10.dp
    const val LightShadowAlpha: Float = 0.19f
    const val DarkShadowAlpha: Float = 0.14f

    /** Floating bottom navigation bar geometry (LiquidTab default metrics). */
    val BarHeight: Dp = 56.dp
    val TabWidth: Dp = 76.dp
    val MinTabWidth: Dp = 64.dp
    val MaxTabWidth: Dp = 92.dp
    val MaxBarWidth: Dp = 380.dp
    val BarInnerPadding: Dp = 4.dp

    /** Inward continuous squircle curve parameter (LiquidTab default = -1). */
    const val CornerSmoothing: Float = -1f

    /** Resting indicator pill fill alpha. */
    const val RestingIndicatorAlpha: Float = 0.10f

    /** Active indicator press magnification (LiquidTab: 78 / 56 ≈ 1.393x). */
    const val PillPressScale: Float = 78f / 56f

    /** Tab icon/label magnification inside the refracting pill while pressed. */
    const val TabPressScale: Float = 1.20f

    /** Softened alpha factor when [LocalAppearsActive] is `false`. */
    const val InactiveSpecularFactor: Float = 0.45f
    const val InactiveTintFactor: Float = 0.85f

    /** Returns the canonical light or dark translucent tint. */
    @Stable
    fun defaultTint(isDark: Boolean): Color = if (isDark) DarkTint else LightTint

    /** Returns the canonical ambient drop shadow alpha. */
    @Stable
    fun shadowAlpha(isDark: Boolean): Float = if (isDark) DarkShadowAlpha else LightShadowAlpha
}

/**
 * SwiftUI 27-aligned Liquid Glass material descriptor (`Glass.regular`, `Glass.clear`, `Glass.identity`).
 *
 * Rendered via LiquidTab's clear optical pipeline:
 * vibrancy (1.5x saturation) → crisp Gaussian blur → SDF rim refraction / 7-band dispersion →
 * clean translucent tint → dual-peak gravity-rotated specular bloom stroke.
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
    val strokeEnabled: Boolean = true,
    val strokeRotationDegrees: Float = LiquidGlassTokens.PanelStrokeRotationDegrees,
    val darkHighlightStrength: Float = LiquidGlassTokens.DarkHighlightStrength,
    val isIdentity: Boolean = false,
) {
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

    /** Enables or disables the dual-peak specular bloom stroke. */
    @Stable
    fun stroke(enabled: Boolean): LiquidGlass = copy(strokeEnabled = enabled)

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
         * Uses 2 dp crisp blur, 1.5x vibrancy, 24/24 dp rim refraction, 40% tint, and dual-peak stroke.
         */
        @Stable
        val Regular: LiquidGlass = LiquidGlass()

    /**
     * Ultra-clear liquid glass with minimal tint and refraction (mirrors SwiftUI `Glass.clear`).
     */
    @Stable
    val Clear: LiquidGlass = LiquidGlass(
        blurRadius = 2.dp,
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
            strokeEnabled = false,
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
