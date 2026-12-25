// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.material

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
 * Predefined shadows tuned to LiquidTab's crisp floating capsule language
 * (`10 dp` radius, light `0.19f` / dark `0.14f` ambient falloff).
 */
object GlassShadows {

    private val Ambient = Color(0f, 0f, 0f, LiquidGlassTokens.LightShadowAlpha)
    private val Subtle = Color(0f, 0f, 0f, LiquidGlassTokens.DarkShadowAlpha)

    /** Low-elevation floating surface shadow. */
    @Stable
    val Low: GlassShadow = GlassShadow(Subtle, 0f, 0f, 24f, 0.5f)

    /** Standard floating panel shadow (10 dp ambient). */
    @Stable
    val Regular: GlassShadow = GlassShadow(Ambient, 0f, 0f, 30f, 0.5f)

    /** Elevated floating surface shadow. */
    @Stable
    val High: GlassShadow = GlassShadow(Ambient, 0f, 4f, 42f, 0.5f)

    /** Dialog shadow over a dimmed page. */
    @Stable
    val ExtraHigh: GlassShadow = GlassShadow(Color(0f, 0f, 0f, 0.22f), 0f, 18f, 60f, 0.5f)

    /** Floating bar / pill / control shadow (LiquidTab 10 dp ambient). */
    @Stable
    val Float: GlassShadow = GlassShadow(Ambient, 0f, 0f, 30f, 0.5f)
}
