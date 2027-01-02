// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.unit.Density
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
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalColorEnvironment
import top.yukonga.glassui.kmp.material.LocalGlassClarity
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.material.StandardMaterial
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported

/**
 * Charter 10.1.A standard backdrop material modifier — strictly separated from [LiquidGlassEffect]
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
 * Single unified Liquid Glass modifier (replaces the old `Modifier.glass`, `Modifier.glassEffect`,
 * and `Modifier.liquidGlassEffect` triple path).
 *
 * Pipeline: vibrancy blur → SDF lens refraction → AppleGlass-17 face (`agGlassFaceToneTinted`,
 * role tint folded into the veil) + highlight/side-darkening edge.
 * Automatically inherits the enclosing [GlassEffectContainer] or [GlassScene] backdrop, and
 * responds to [LocalAppearsActive], [LocalGlassClarity], and [LocalReduceTransparency].
 */
fun Modifier.glassEffect(
    effect: LiquidGlassEffect = LiquidGlassEffect.Regular,
    shape: Shape = CircleShape,
    backdrop: Backdrop? = null,
    isEnabled: Boolean = true,
    showShadow: Boolean = false,
    alpha: Float = 1f,
    contentBlendMode: BlendMode = BlendMode.SrcOver,
    shading: Boolean = true,
    minBlurRadius: Dp = 0.dp,
    interactionSource: MutableInteractionSource? = null,
    applyPressScale: Boolean = interactionSource != null,
): Modifier = composed {
    if (!isEnabled || effect.isIdentity) return@composed this

    val resolvedBackdrop = backdrop ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current
    val isDark = isGlassDarkTheme()
    val appearsActive = LocalAppearsActive.current
    val clarity = LocalGlassClarity.current
    val reduceTransparency = LocalReduceTransparency.current
    val resolved = remember(effect, isDark, clarity, appearsActive, reduceTransparency) {
        effect.resolveForEnvironment(isDark, clarity, appearsActive, reduceTransparency)
    }
    val clampedAlpha = alpha.fastCoerceIn(0f, 1f)
    // Bare ad-hoc glass keeps the canonical AppleGlass-17 default face (tint.a == 0);
    // role-backed or explicitly tinted glass folds its tint into the same AppleGlass face.
    val faceTint = if (effect.role != null || (effect.tint != null && effect.tint != Color.Unspecified)) {
        resolved.tintColor.copy(alpha = (resolved.tintColor.alpha * clampedAlpha).fastCoerceIn(0f, 1f))
    } else {
        Color.Transparent
    }
    val highlightAlpha = resolved.highlightFactor * clampedAlpha

    val hasPressTracking = effect.interactive && interactionSource != null
    val fallbackPressSource = remember { MutableInteractionSource() }
    val pressSource = interactionSource ?: fallbackPressSource
    val pressProgressState = rememberGlassPressProgress(
        interactionSource = pressSource,
        enabled = hasPressTracking,
    )
    val lensTracksPress = hasPressTracking && resolved.chromaticAberration > 0f
    val lensScale = if (lensTracksPress) pressProgressState.value else 1f
    val scalesOnPress = hasPressTracking && applyPressScale

    val shadowMod = if (showShadow && !reduceTransparency) {
        Modifier.dropShadow(
            shape = shape,
            shadow = Shadow(
                radius = LiquidGlassTokens.ShadowBlurRadius,
                color = Color.Black,
                alpha = LiquidGlassTokens.shadowAlpha(isDark) * highlightAlpha,
            ),
        )
    } else {
        Modifier
    }

    val pressScaleMod = if (scalesOnPress) {
        Modifier.graphicsLayer {
            val s = 1f + GlassMotion.PRESS_SCALE_DEPTH * pressProgressState.value
            scaleX = s
            scaleY = s
        }
    } else {
        Modifier
    }

    val surfaceMod = if (resolved.isSolidFallback) {
        Modifier
            .glassBackgroundFill(shape, LiquidGlassTokens.solidFallback(isDark).copy(alpha = clampedAlpha))
            .then(pressScaleMod)
    } else if (resolvedBackdrop != null && isRuntimeShaderSupported()) {
        val pipeline = LiquidGlassPipeline(
            shape = shape,
            effectiveBlurDp = maxOf(resolved.blurRadius, minBlurRadius),
            saturation = resolved.saturation,
            refractionHeight = if (shading) resolved.refractionHeight else 0.dp,
            refractionAmount = if (shading) resolved.refractionAmount else 0.dp,
            depthEffect = resolved.depthEffect,
            chromaticAberration = resolved.chromaticAberration,
            strokeEnabled = resolved.strokeEnabled,
            isDark = isDark,
            edgeAlpha = highlightAlpha,
            clarity = clarity,
            faceTint = faceTint,
            lensScale = lensScale,
        )
        Modifier
            .then(pressScaleMod)
            .drawBackdrop(
                backdrop = resolvedBackdrop,
                pipeline = pipeline,
                contentBlendMode = contentBlendMode,
                enabled = isEnabled,
            )
            .then(
                if (hasPressTracking) {
                    Modifier.drawWithCache {
                        val outline = shape.createOutline(size, layoutDirection, this)
                        onDrawWithContent {
                            drawContent()
                            val p = pressProgressState.value
                            if (p > 0.001f) {
                                drawOutline(outline, Color.White.copy(alpha = 0.06f * p))
                            }
                        }
                    }
                } else {
                    Modifier
                },
            )
    } else {
        val fallbackFill = if (resolved.tintColor != Color.Unspecified) {
            resolved.tintColor.copy(alpha = (resolved.tintColor.alpha * clampedAlpha).fastCoerceIn(0f, 1f))
        } else {
            LiquidGlassTokens.solidFallback(isDark).copy(alpha = (0.90f * clampedAlpha).fastCoerceIn(0f, 1f))
        }
        Modifier
            .glassBackgroundFill(shape, fallbackFill)
            .then(
                if (resolved.strokeEnabled) {
                    Modifier.glassFallbackEdge(shape, isDark, highlightAlpha)
                } else {
                    Modifier
                },
            )
            .then(pressScaleMod)
    }

    this
        .then(shadowMod)
        .then(surfaceMod)
}

/** Single value-equal AppleGlass backdrop pipeline shared by every Liquid Glass surface. */
@Immutable
private data class LiquidGlassPipeline(
    override val shape: Shape,
    private val effectiveBlurDp: Dp,
    private val saturation: Float,
    private val refractionHeight: Dp,
    private val refractionAmount: Dp,
    private val depthEffect: Boolean,
    private val chromaticAberration: Float,
    private val strokeEnabled: Boolean,
    private val isDark: Boolean,
    private val edgeAlpha: Float,
    private val clarity: Float,
    private val faceTint: Color,
    private val lensScale: Float,
) : BackdropPipeline {
    override fun configureEffects(scope: BackdropEffectScope) {
        with(scope) {
            val blurPx = effectiveBlurDp.value * density
            if (blurPx > 0f || saturation != 1f) {
                liquidVibrancyBlur(radiusPx = blurPx, saturation = saturation)
            }
            val rH = refractionHeight.toPx() * lensScale
            val rA = refractionAmount.toPx() * lensScale
            if (rH > 0f && rA > 0f) {
                liquidLensEffect(
                    refractionHeightPx = rH,
                    refractionAmountPx = rA,
                    depthEffect = depthEffect,
                    chromaticAberration = chromaticAberration,
                    blurRadiusPx = blurPx,
                )
            }
            if (strokeEnabled) {
                appleGlassEdgeEffect(
                    isDark = isDark,
                    edgeAlpha = edgeAlpha,
                    clarity = clarity,
                    tintColor = faceTint,
                )
            }
        }
    }

    override fun requiresOffscreenCompositing(size: Size, density: Density): Boolean = false

    override fun hasSameBackdropEffects(other: BackdropPipeline): Boolean = other == this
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
