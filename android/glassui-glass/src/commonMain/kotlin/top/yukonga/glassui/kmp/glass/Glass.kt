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
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.unit.Dp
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
import top.yukonga.glassui.kmp.material.GlassDefaults
import top.yukonga.glassui.kmp.material.GlassShadow
import top.yukonga.glassui.kmp.material.GlassShadows
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidGlassVariant
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalColorEnvironment
import top.yukonga.glassui.kmp.material.LocalGlassClarity
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.material.StandardMaterial
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.material.resolveForEnvironment
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * Charter 10.1.A standard backdrop material modifier — strictly separated from [LiquidGlass]
 * refraction and specular edge optics. Resolves blur/tint/saturation through
 * [StandardMaterial.resolve] and automatically collapses to an opaque surface under
 * `TransparencyPreference.Reduced`.
 */
fun Modifier.standardMaterial(
    material: StandardMaterial = StandardMaterial.Regular,
    shape: Shape,
    backdrop: Backdrop? = null,
    alpha: Float = 1f,
): Modifier = composed {
    val colorEnv = LocalColorEnvironment.current
    val resolvedBackdrop = backdrop ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current
    val resolved = remember(material, colorEnv) { material.resolve(colorEnv) }
    val clampedAlpha = alpha.fastCoerceIn(0f, 1f)
    val fillColor = if (resolved.isReducedTransparencyFallback) {
        resolved.tintColor.copy(alpha = clampedAlpha)
    } else {
        resolved.tintColor.copy(alpha = (resolved.tintColor.alpha * clampedAlpha).fastCoerceIn(0f, 1f))
    }
    if (resolvedBackdrop == null || resolved.isReducedTransparencyFallback || !isRuntimeShaderSupported() || resolved.blurDp <= 0.1f) {
        this.glassBackgroundFill(shape, fillColor)
    } else {
        this.drawBackdrop(
            backdrop = resolvedBackdrop,
            shape = { shape },
            effects = {
                liquidVibrancyBlur(
                    radiusPx = resolved.blurDp.dp.toPx(),
                    saturation = resolved.saturation,
                )
            },
            onDrawSurface = {
                drawRect(fillColor)
            },
        )
    }
}

/**
 * Charter 10.1.B bridge: applies a configurable [LiquidGlassEffect] (`Regular` / `Clear` /
 * `Identity` + `.interactive()` / `.tint()`) directly through the live AppleGlass pipeline.
 */
fun Modifier.liquidGlassEffect(
    effect: LiquidGlassEffect,
    shape: Shape,
    backdrop: Backdrop? = null,
    alpha: Float = 1f,
): Modifier {
    if (effect.variant == LiquidGlassVariant.Identity) {
        return this
    }
    val base = when (effect.variant) {
        LiquidGlassVariant.Regular -> LiquidGlass.Regular
        LiquidGlassVariant.Clear -> LiquidGlass.Clear
        LiquidGlassVariant.Identity -> LiquidGlass.Identity
    }
    val configured = base
        .let { if (effect.interactive) it.interactive() else it }
        .let { if (effect.tint != null) it.tint(effect.tint!!) else it }
    return this.glass(
        backdrop = backdrop,
        shape = shape,
        glass = configured,
        alpha = alpha,
    )
}

/**
 * AppleGlass optical surface over [backdrop] using one [LiquidGlass] descriptor.
 *
 * Pipeline (single AppleGlass-17 path for every glass surface): vibrancy blur → SDF lens
 * refraction → AppleGlass-17 face (`agGlassFaceToneTinted`, role tint folded into the veil) +
 * highlight/side-darkening edge. Reads [LocalGlassClarity], [LocalReduceTransparency] and
 * [LocalAppearsActive] once via [resolveForEnvironment].
 */
fun Modifier.glass(
    backdrop: Backdrop? = null,
    shape: Shape,
    glass: LiquidGlass = LiquidGlass.Regular,
    alpha: Float = 1f,
    contentBlendMode: BlendMode = BlendMode.SrcOver,
    enabled: Boolean = true,
    shading: Boolean = true,
    minBlurRadius: Dp = 0.dp,
): Modifier = composed {
    if (!enabled || glass.isIdentity) return@composed this
    val resolvedBackdrop = backdrop ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current
    val clarity = LocalGlassClarity.current
    val reduceTransparency = LocalReduceTransparency.current
    val appearsActive = LocalAppearsActive.current
    val isDark = isGlassDarkTheme()
    val resolved = remember(glass, clarity, reduceTransparency, appearsActive, isDark) {
        glass.resolveForEnvironment(isDark, clarity, appearsActive, reduceTransparency)
    }
    // Bare ad-hoc glass keeps the canonical AppleGlass-17 default face (tint.a == 0);
    // role-backed or explicitly tinted glass folds its tint into the same AppleGlass face.
    val faceTint = if (glass.role != null || glass.tintColor != Color.Unspecified) {
        resolved.tintColor.copy(alpha = (resolved.tintColor.alpha * alpha).fastCoerceIn(0f, 1f))
    } else {
        Color.Transparent
    }
    if (resolvedBackdrop == null || resolved.isSolidFallback || !isRuntimeShaderSupported()) {
        val fill = if (resolved.tintColor != Color.Unspecified) {
            resolved.tintColor
        } else if (isDark) {
            Color(0xFF2C2C2E)
        } else {
            Color(0xFFE5E5EA)
        }
        val effectiveFill = if (resolved.isSolidFallback) fill.copy(alpha = 1f) else fill.copy(alpha = (fill.alpha * alpha).fastCoerceIn(0f, 1f))
        this
            .glassBackgroundFill(shape, effectiveFill)
            .then(
                if (resolved.strokeEnabled) {
                    Modifier.glassFallbackEdge(shape, isDark, resolved.highlightFactor * alpha.fastCoerceIn(0f, 1f))
                } else {
                    Modifier
                },
            )
    } else {
        this.drawBackdrop(
            backdrop = resolvedBackdrop,
            pipeline = LiquidGlassPipeline(
                shape = shape,
                glass = glass,
                alpha = alpha,
                shading = shading,
                clarity = clarity,
                reduceTransparency = reduceTransparency,
                appearsActive = appearsActive,
                isDark = isDark,
                faceTint = faceTint,
                minBlurRadius = minBlurRadius,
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
    private val faceTint: Color,
    private val minBlurRadius: Dp = 0.dp,
) : BackdropPipeline {

    override fun configureEffects(scope: BackdropEffectScope) {
        val resolved = glass.resolveForEnvironment(isDark, clarity, appearsActive, reduceTransparency)
        with(scope) {
            val effectiveBlurDp = if (resolved.isSolidFallback) {
                0.dp
            } else {
                maxOf(resolved.blurRadius, minBlurRadius)
            }
            val blurPx = effectiveBlurDp.value * density
            if (blurPx > 0f || resolved.saturation != 1f) {
                liquidVibrancyBlur(radiusPx = blurPx, saturation = resolved.saturation)
            }
            if (shading) {
                liquidLensEffect(
                    refractionHeightPx = resolved.refractionHeight.toPx(),
                    refractionAmountPx = resolved.refractionAmount.toPx(),
                    depthEffect = resolved.depthEffect,
                    chromaticAberration = resolved.chromaticAberration,
                    blurRadiusPx = blurPx,
                )
            }
            if (resolved.strokeEnabled) {
                appleGlassEdgeEffect(
                    isDark = isDark,
                    edgeAlpha = alpha.fastCoerceIn(0f, 1f) * resolved.highlightFactor,
                    clarity = clarity,
                    tintColor = faceTint,
                )
            }
        }
    }

    override fun requiresOffscreenCompositing(size: androidx.compose.ui.geometry.Size, density: androidx.compose.ui.unit.Density): Boolean = false

    override fun hasSameBackdropEffects(other: BackdropPipeline): Boolean = other is LiquidGlassPipeline &&
        other.shape == shape && other.glass == glass && other.alpha == alpha &&
        other.shading == shading && other.clarity == clarity && other.reduceTransparency == reduceTransparency &&
        other.appearsActive == appearsActive && other.isDark == isDark && other.faceTint == faceTint &&
        other.minBlurRadius == minBlurRadius

    override fun equals(other: Any?): Boolean = other is LiquidGlassPipeline &&
        other.shape == shape && other.glass == glass && other.alpha == alpha &&
        other.shading == shading && other.clarity == clarity && other.reduceTransparency == reduceTransparency &&
        other.appearsActive == appearsActive && other.isDark == isDark && other.faceTint == faceTint &&
        other.minBlurRadius == minBlurRadius

    override fun hashCode(): Int {
        var result = shape.hashCode()
        result = 31 * result + glass.hashCode()
        result = 31 * result + alpha.hashCode()
        result = 31 * result + shading.hashCode()
        result = 31 * result + clarity.hashCode()
        result = 31 * result + reduceTransparency.hashCode()
        result = 31 * result + appearsActive.hashCode()
        result = 31 * result + isDark.hashCode()
        result = 31 * result + faceTint.hashCode()
        result = 31 * result + minBlurRadius.hashCode()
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

/**
 * Draws [color] **behind** the content clipped to [shape], without clipping the content itself.
 *
 * Use this for glass/fallback surface fills on containers that host content: press-swell scales,
 * drop shadows and lens spills from children must be allowed to extend past the container's
 * rounded silhouette (only the background is rounded). `Modifier.clip(shape)` on a content
 * container clips every descendant and truncates those effects at the boundary.
 */
internal fun Modifier.glassBackgroundFill(shape: Shape, color: Color): Modifier = drawWithCache {
    val outline = shape.createOutline(size, layoutDirection, this)
    onDrawBehind {
        if (color.alpha > 0f) {
            drawOutline(outline, color)
        }
    }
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
