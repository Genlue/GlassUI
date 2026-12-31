// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.fastCoerceAtLeast
import androidx.compose.ui.util.fastCoerceIn
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.BackdropEffectScope
import top.yukonga.glassui.kmp.blur.BackdropPipeline
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.liquidVibrancyBlur
import top.yukonga.glassui.kmp.glass.internal.appleGlassEdgeEffect
import top.yukonga.glassui.kmp.glass.internal.liquidLensEffect
import top.yukonga.glassui.kmp.glass.internal.liquidTintEffect
import top.yukonga.glassui.kmp.material.GlassDefaults
import top.yukonga.glassui.kmp.material.GlassShadow
import top.yukonga.glassui.kmp.material.GlassShadows
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalGlassClarity
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.material.resolveForEnvironment
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * AppleGlass optical surface over [backdrop] using one [LiquidGlass] descriptor.
 *
 * Pipeline: vibrancy blur → SDF lens refraction → tint veil (inside the effect chain, beneath
 * content) → AppleGlass-17 highlight/side-darkening edge. Reads [LocalGlassClarity],
 * [LocalReduceTransparency] and [LocalAppearsActive] once via [resolveForEnvironment].
 */
fun Modifier.glass(
    backdrop: Backdrop,
    shape: Shape,
    glass: LiquidGlass = LiquidGlass.Regular,
    alpha: Float = 1f,
    contentBlendMode: BlendMode = BlendMode.SrcOver,
    enabled: Boolean = true,
    shading: Boolean = true,
): Modifier = composed {
    if (!enabled || glass.isIdentity) return@composed this
    val clarity = LocalGlassClarity.current
    val reduceTransparency = LocalReduceTransparency.current
    val appearsActive = LocalAppearsActive.current
    val isDark = isGlassDarkTheme()
    val useAppleFace = glass.tintColor == Color.Unspecified
    val resolved = remember(glass, clarity, reduceTransparency, appearsActive, isDark) {
        glass.resolveForEnvironment(isDark, clarity, appearsActive, reduceTransparency)
    }
    if (resolved.isSolidFallback || !isRuntimeShaderSupported()) {
        val fill = if (resolved.tintColor != Color.Unspecified) {
            resolved.tintColor
        } else if (isDark) {
            Color(0xFF2C2C2E)
        } else {
            Color(0xFFE5E5EA)
        }
        val effectiveFill = if (resolved.isSolidFallback) fill.copy(alpha = 1f) else fill.copy(alpha = (fill.alpha * alpha).fastCoerceIn(0f, 1f))
        this
            .clip(shape)
            .background(effectiveFill)
            .then(
                if (resolved.strokeEnabled) {
                    Modifier.glassFallbackEdge(shape, isDark, resolved.highlightFactor * alpha.fastCoerceIn(0f, 1f))
                } else {
                    Modifier
                },
            )
    } else {
        this.drawBackdrop(
            backdrop = backdrop,
            pipeline = LiquidGlassPipeline(
                shape = shape,
                glass = glass,
                alpha = alpha,
                shading = shading,
                clarity = clarity,
                reduceTransparency = reduceTransparency,
                appearsActive = appearsActive,
                isDark = isDark,
                useAppleFace = useAppleFace,
            ),
            contentBlendMode = contentBlendMode,
            enabled = enabled,
        )
    }
}

/** Value-equal AppleGlass backdrop pipeline shared by the panel wrapper. */
@Immutable
private class LiquidGlassPipeline(
    override val shape: Shape,
    private val glass: LiquidGlass,
    private val alpha: Float,
    private val shading: Boolean,
    private val clarity: Float,
    private val reduceTransparency: Boolean,
    private val appearsActive: Boolean,
    private val isDark: Boolean,
    private val useAppleFace: Boolean,
) : BackdropPipeline {

    override fun configureEffects(scope: BackdropEffectScope) {
        val resolved = glass.resolveForEnvironment(isDark, clarity, appearsActive, reduceTransparency)
        with(scope) {
            val blurPx = resolved.blurRadius.value * density
            if (blurPx > 0f || resolved.saturation != 1f) {
                liquidVibrancyBlur(radiusPx = blurPx, saturation = resolved.saturation)
            }
            if (shading) {
                liquidLensEffect(
                    refractionHeightPx = resolved.refractionHeight.toPx(),
                    refractionAmountPx = resolved.refractionAmount.toPx(),
                    depthEffect = resolved.depthEffect,
                    chromaticAberration = resolved.chromaticAberration,
                )
            }
            val veil = resolved.tintColor
            if (!useAppleFace && veil != Color.Unspecified && veil.alpha > 0f) {
                liquidTintEffect(veil.copy(alpha = (veil.alpha * alpha).fastCoerceIn(0f, 1f)))
            }
            if (resolved.strokeEnabled) {
                appleGlassEdgeEffect(
                    isDark = isDark,
                    edgeAlpha = alpha.fastCoerceIn(0f, 1f) * resolved.highlightFactor,
                    clarity = clarity,
                    useAppleFace = useAppleFace,
                )
            }
        }
    }

    override fun requiresOffscreenCompositing(size: androidx.compose.ui.geometry.Size, density: androidx.compose.ui.unit.Density): Boolean = false

    override fun hasSameBackdropEffects(other: BackdropPipeline): Boolean = other is LiquidGlassPipeline &&
        other.shape == shape && other.glass == glass && other.alpha == alpha &&
        other.shading == shading && other.clarity == clarity && other.reduceTransparency == reduceTransparency &&
        other.appearsActive == appearsActive && other.isDark == isDark && other.useAppleFace == useAppleFace

    override fun equals(other: Any?): Boolean = other is LiquidGlassPipeline &&
        other.shape == shape && other.glass == glass && other.alpha == alpha &&
        other.shading == shading && other.clarity == clarity && other.reduceTransparency == reduceTransparency &&
        other.appearsActive == appearsActive && other.isDark == isDark && other.useAppleFace == useAppleFace

    override fun hashCode(): Int {
        var result = shape.hashCode()
        result = 31 * result + glass.hashCode()
        result = 31 * result + alpha.hashCode()
        result = 31 * result + shading.hashCode()
        result = 31 * result + clarity.hashCode()
        result = 31 * result + reduceTransparency.hashCode()
        result = 31 * result + appearsActive.hashCode()
        result = 31 * result + isDark.hashCode()
        result = 31 * result + useAppleFace.hashCode()
        return result
    }
}

/**
 * Draws the canonical airy ambient floating shadow beneath this composable using [shape].
 */
fun Modifier.glassShadow(
    shape: Shape,
    shadow: GlassShadow? = GlassShadows.Regular,
    alpha: Float = 1f,
): Modifier = if (shadow == null) {
    this
} else {
    fallbackGlassShadow(shape, shadow) { alpha }
}

internal fun Modifier.glassShadow(
    shape: Shape,
    shadow: GlassShadow?,
    alpha: () -> Float,
): Modifier = if (shadow == null) {
    this
} else {
    fallbackGlassShadow(shape, shadow, alpha)
}

/** Hardware-accelerated ambient drop shadow matching AppleGlass' 7.5 dp soft shadow. */
internal fun Modifier.fallbackGlassShadow(
    shape: Shape,
    shadow: GlassShadow,
    alpha: () -> Float,
): Modifier = dropShadow(shape) {
    val sourceScale = density / GlassDefaults.SourceDensity
    radius = (shadow.radius * sourceScale).fastCoerceAtLeast(1f)
    offset = Offset(shadow.offsetX * sourceScale, shadow.offsetY * sourceScale)
    color = shadow.color
    this.alpha = alpha().fastCoerceIn(0f, 1f)
}
