// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.material

import androidx.compose.runtime.Stable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

/**
 * Predefined glass materials re-authored to LiquidTab's clear liquid glass language.
 *
 * Miuix's original HyperOS heavy-frosted 3-layer blend stack (`PlusDarker` / `SoftLight` /
 * `HardLight` / `Luminosity` / `Overlay` at 20–60 dp blur) has been replaced by crisp,
 * low-radius GPU blur + 1.5x vibrancy + single translucent tint (`0.40f` light white /
 * `0.40f` dark `#211F26`).
 */
object GlassMaterials {

    /** Light liquid material for floating bars, tabs, buttons, and toolbars (2 dp crisp blur). */
    @Stable
    val PuredThinGlassLight: GlassMaterial = GlassMaterial(
        blurRadius = LiquidGlassTokens.DefaultBlurRadius,
        first = GlassColorLayer(LiquidGlassTokens.LightTint, GlassColorBlendMode.SrcOver),
    )

    /** Dark liquid material for floating bars, tabs, buttons, and toolbars (2 dp crisp blur). */
    @Stable
    val PuredThinGlassDark: GlassMaterial = GlassMaterial(
        blurRadius = LiquidGlassTokens.DefaultBlurRadius,
        first = GlassColorLayer(LiquidGlassTokens.DarkTint, GlassColorBlendMode.SrcOver),
    )

    /** Light liquid popup material (8 dp crisp blur, airy translucent white tint). */
    @Stable
    val PopupViewGlassLight: GlassMaterial = GlassMaterial(
        blurRadius = LiquidGlassTokens.OverlayBlurRadius,
        first = GlassColorLayer(Color.White.copy(alpha = 0.34f), GlassColorBlendMode.SrcOver),
    )

    /** Dark liquid popup material (8 dp crisp blur, airy translucent dark tint). */
    @Stable
    val PopupViewGlassDark: GlassMaterial = GlassMaterial(
        blurRadius = LiquidGlassTokens.OverlayBlurRadius,
        first = GlassColorLayer(Color(0xFF211F26).copy(alpha = 0.36f), GlassColorBlendMode.SrcOver),
    )

    /** Light liquid dialog / bottom-sheet material (8 dp crisp blur, airy translucent white tint). */
    @Stable
    val DialogGlassLight: GlassMaterial = GlassMaterial(
        blurRadius = LiquidGlassTokens.OverlayBlurRadius,
        first = GlassColorLayer(Color.White.copy(alpha = 0.38f), GlassColorBlendMode.SrcOver),
    )

    /** Dark liquid dialog / bottom-sheet material (8 dp crisp blur, airy translucent dark tint). */
    @Stable
    val DialogGlassDark: GlassMaterial = GlassMaterial(
        blurRadius = LiquidGlassTokens.OverlayBlurRadius,
        first = GlassColorLayer(Color(0xFF211F26).copy(alpha = 0.40f), GlassColorBlendMode.SrcOver),
    )

    /** Light minimal underlay for action bars (zero milky frost slab). */
    @Stable
    val ActionBarMaskLight: GlassMaterial = GlassMaterial(
        blurRadius = 0.dp,
        first = GlassColorLayer(Color.White.copy(alpha = 0.08f), GlassColorBlendMode.SrcOver),
    )

    /** Dark minimal underlay for action bars (zero milky frost slab). */
    @Stable
    val ActionBarMaskDark: GlassMaterial = GlassMaterial(
        blurRadius = 0.dp,
        first = GlassColorLayer(Color(0xFF211F26).copy(alpha = 0.12f), GlassColorBlendMode.SrcOver),
    )

    /** Selects a material from a light/dark theme pair. */
    @Stable
    fun forTheme(isDark: Boolean, light: GlassMaterial, dark: GlassMaterial): GlassMaterial = if (isDark) dark else light

    /** Returns the predefined light or dark liquid material for floating bars. */
    @Stable
    fun puredThinGlass(isDark: Boolean): GlassMaterial = forTheme(isDark, PuredThinGlassLight, PuredThinGlassDark)

    /** Returns the predefined light or dark liquid popup material. */
    @Stable
    fun popupViewGlass(isDark: Boolean): GlassMaterial = forTheme(isDark, PopupViewGlassLight, PopupViewGlassDark)

    /** Returns the predefined light or dark liquid dialog / sheet material. */
    @Stable
    fun dialogGlass(isDark: Boolean): GlassMaterial = forTheme(isDark, DialogGlassLight, DialogGlassDark)

    /** Returns the predefined light or dark action-bar underlay material. */
    @Stable
    fun actionBarMask(isDark: Boolean): GlassMaterial = forTheme(isDark, ActionBarMaskLight, ActionBarMaskDark)
}
