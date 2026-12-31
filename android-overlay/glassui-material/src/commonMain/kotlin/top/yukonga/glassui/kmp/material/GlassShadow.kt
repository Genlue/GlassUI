// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.material

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.ui.graphics.Color

/**
 * Defines the ambient shadow cast by a floating liquid glass surface.
 *
 * @property color Shadow colour; its alpha is the strength at full opacity.
 * @property offsetX Horizontal displacement (authored at [GlassDefaults.SourceDensity]).
 * @property offsetY Vertical displacement (authored at [GlassDefaults.SourceDensity]).
 * @property radius Distance the shadow extends beyond the silhouette (authored at [GlassDefaults.SourceDensity]).
 * @property dispersion Falloff distribution.
 */
@Immutable
data class GlassShadow(
    val color: Color,
    val offsetX: Float,
    val offsetY: Float,
    val radius: Float,
    val dispersion: Float,
)

/**
 * Predefined shadows tuned to iOS 27 / v1.0.0 airy floating capsule language
 * (`7.5 dp` radius, light `0.055f` / dark `0.065f` ambient falloff).
 */
object GlassShadows {

    private val Ambient = Color(0f, 0f, 0f, LiquidGlassTokens.LightShadowAlpha)
    private val Subtle = Color(0f, 0f, 0f, LiquidGlassTokens.DarkShadowAlpha)

    /** Low-elevation floating surface shadow. */
    @Stable
    val Low: GlassShadow = GlassShadow(Subtle, 0f, 0f, 18f, 0.5f)

    /** Standard floating panel shadow (7.5 dp airy ambient at 3x source density). */
    @Stable
    val Regular: GlassShadow = GlassShadow(Ambient, 0f, 0f, 22.5f, 0.5f)

    /** Elevated floating surface shadow. */
    @Stable
    val High: GlassShadow = GlassShadow(Color(0f, 0f, 0f, 0.11f), 0f, 3f, 30f, 0.5f)

    /** Dialog shadow over a dimmed page. */
    @Stable
    val ExtraHigh: GlassShadow = GlassShadow(Color(0f, 0f, 0f, 0.16f), 0f, 12f, 45f, 0.5f)

    /** Floating bar / pill / control shadow (7.5 dp airy ambient). */
    @Stable
    val Float: GlassShadow = GlassShadow(Ambient, 0f, 0f, 22.5f, 0.5f)
}
