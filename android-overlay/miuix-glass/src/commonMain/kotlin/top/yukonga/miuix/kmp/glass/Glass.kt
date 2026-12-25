// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.fastCoerceAtLeast
import androidx.compose.ui.util.fastCoerceIn
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.blur.BackdropEffectScope
import top.yukonga.miuix.kmp.blur.BackdropPipeline
import top.yukonga.miuix.kmp.blur.drawBackdrop
import top.yukonga.miuix.kmp.blur.liquidVibrancyBlur
import top.yukonga.miuix.kmp.glass.internal.liquidLensEffect
import top.yukonga.miuix.kmp.material.EdgeStroke
import top.yukonga.miuix.kmp.material.GlassColorBlendMode
import top.yukonga.miuix.kmp.material.GlassColorLayer
import top.yukonga.miuix.kmp.material.GlassDefaults
import top.yukonga.miuix.kmp.material.GlassMaterial
import top.yukonga.miuix.kmp.material.GlassShadow
import top.yukonga.miuix.kmp.material.GlassShadows
import top.yukonga.miuix.kmp.material.GlassShape
import top.yukonga.miuix.kmp.material.GlassStyle
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.drawLiquidBloomStroke
import top.yukonga.miuix.kmp.material.isRuntimeShaderSupported
import top.yukonga.miuix.kmp.material.sensor.DeviceTilt
import top.yukonga.miuix.kmp.theme.MiuixTheme

/**
 * Applies LiquidTab's clear liquid glass surface over [backdrop].
 *
 * Pipeline (replacing Miuix's HyperOS frosted shader and 3-layer milky blend stack):
 * 1. Vibrancy boost (`1.5x` saturation via GPU `ColorMatrix` on Android / `colorControls` on Skiko)
 * 2. Crisp low-radius Gaussian blur (`2 dp` default for chrome, `4 dp` for overlays) at `downscaleFactor = 1f`
 * 3. LiquidTab SDF magnifying rim lens (`ROUNDED_RECT_REFRACTION_SHADER`, 24/24 dp)
 * 4. Clean single translucent tint (`0.40f` white light / `0.40f` `#211F26` dark, or explicit `material`/`tint`)
 * 5. Dual-peak gravity-rotated specular bloom stroke (`BLOOM_STROKE_DUAL_SHADER`, `BlendMode.Plus`)
 */
fun Modifier.glass(
    backdrop: Backdrop,
    shape: GlassShape,
    style: GlassStyle = GlassDefaults.Style,
    alpha: Float = 1f,
    tint: Color = Color.Unspecified,
    material: GlassMaterial? = null,
    noiseCoefficient: Float = GlassDefaults.NoiseCoefficient,
    stroke: EdgeStroke? = null,
    contentBlendMode: BlendMode = BlendMode.SrcOver,
    enabled: Boolean = true,
    shading: Boolean = true,
): Modifier = glassImpl(
    backdrop = backdrop,
    shape = shape,
    style = style,
    alpha = alpha,
    tint = tint,
    material = material,
    underlayMaterial = null,
    noiseCoefficient = noiseCoefficient,
    stroke = stroke,
    strokeProvider = null,
    contentBlendMode = contentBlendMode,
    enabled = enabled,
    shading = shading,
)

/**
 * Overload reading [stroke] during the draw phase so sensor/animation updates do not trigger
 * recomposition or rebuild backdrop blur effects.
 */
fun Modifier.glass(
    backdrop: Backdrop,
    shape: GlassShape,
    style: GlassStyle = GlassDefaults.Style,
    alpha: Float = 1f,
    tint: Color = Color.Unspecified,
    material: GlassMaterial? = null,
    noiseCoefficient: Float = GlassDefaults.NoiseCoefficient,
    stroke: () -> EdgeStroke?,
    contentBlendMode: BlendMode = BlendMode.SrcOver,
    enabled: Boolean = true,
    shading: Boolean = true,
): Modifier = glassImpl(
    backdrop = backdrop,
    shape = shape,
    style = style,
    alpha = alpha,
    tint = tint,
    material = material,
    underlayMaterial = null,
    noiseCoefficient = noiseCoefficient,
    stroke = null,
    strokeProvider = stroke,
    contentBlendMode = contentBlendMode,
    enabled = enabled,
    shading = shading,
)

/** Applies a liquid glass surface over an action bar's already-sampled backdrop. */
internal fun Modifier.glassOnActionBar(
    backdrop: Backdrop,
    shape: GlassShape,
    style: GlassStyle,
    alpha: Float,
    material: GlassMaterial?,
    underlayMaterial: GlassMaterial,
    stroke: EdgeStroke?,
    enabled: Boolean = true,
): Modifier = glassImpl(
    backdrop = backdrop,
    shape = shape,
    style = style,
    alpha = alpha,
    tint = Color.Unspecified,
    material = material,
    underlayMaterial = underlayMaterial,
    noiseCoefficient = 0f,
    stroke = stroke,
    strokeProvider = null,
    contentBlendMode = BlendMode.SrcOver,
    enabled = enabled,
    shading = false,
)

private fun Modifier.glassImpl(
    backdrop: Backdrop,
    shape: GlassShape,
    style: GlassStyle,
    alpha: Float,
    tint: Color,
    material: GlassMaterial?,
    underlayMaterial: GlassMaterial?,
    noiseCoefficient: Float,
    stroke: EdgeStroke?,
    strokeProvider: (() -> EdgeStroke?)? = null,
    contentBlendMode: BlendMode,
    enabled: Boolean,
    shading: Boolean,
): Modifier = drawBackdrop(
    backdrop = backdrop,
    pipeline = LiquidGlassPipeline(
        glassShape = shape,
        style = style,
        alpha = alpha,
        tint = tint,
        material = material,
        underlayMaterial = underlayMaterial,
        noiseCoefficient = noiseCoefficient,
        stroke = stroke,
        strokeProvider = strokeProvider,
        shading = shading,
    ),
    contentBlendMode = contentBlendMode,
    enabled = enabled,
)

/**
 * Value-equal backdrop pipeline executing LiquidTab's clear optical stack.
 */
@Immutable
private class LiquidGlassPipeline(
    private val glassShape: GlassShape,
    private val style: GlassStyle,
    private val alpha: Float,
    private val tint: Color,
    private val material: GlassMaterial?,
    private val underlayMaterial: GlassMaterial?,
    private val noiseCoefficient: Float,
    private val stroke: EdgeStroke?,
    private val strokeProvider: (() -> EdgeStroke?)?,
    private val shading: Boolean,
) : BackdropPipeline {

    override val shape: Shape get() = glassShape

    private fun resolveBlurRadiusDp(): Float {
        val raw = material?.blurRadius?.value ?: LiquidGlassTokens.DefaultBlurRadius.value
        return raw.fastCoerceIn(0f, 16f)
    }

    private fun resolveTintColor(): Color {
        if (tint.isSpecified) return tint
        val topLayer = material?.third ?: material?.second ?: material?.first
        return topLayer?.color ?: LiquidGlassTokens.LightTint
    }

    private fun resolveIsDark(): Boolean = resolveTintColor().luminance() < 0.5f

    override fun configureEffects(scope: BackdropEffectScope) {
        with(scope) {
            val blurPx = resolveBlurRadiusDp() * density
            liquidVibrancyBlur(
                radiusPx = blurPx,
                saturation = LiquidGlassTokens.DefaultSaturation,
            )
            // Always apply LiquidTab's crisp SDF rim refraction lens (unless pure zero-blur flat mask).
            if (shading || blurPx > 0f) {
                liquidLensEffect(
                    refractionHeightPx = LiquidGlassTokens.OuterRefractionHeight.toPx(),
                    refractionAmountPx = LiquidGlassTokens.OuterRefractionAmount.toPx(),
                    depthEffect = false,
                    chromaticAberration = 0f,
                )
            }
        }
    }

    override fun requiresOffscreenCompositing(size: Size, density: Density): Boolean = false

    override fun drawFront(scope: DrawScope) {
        with(scope) {
            val clampedAlpha = alpha.fastCoerceIn(0f, 1f)
            if (clampedAlpha <= 0.001f) return
            val fill = resolveTintColor()
            if (fill.alpha > 0.001f) {
                drawRect(fill.copy(alpha = (fill.alpha * clampedAlpha).fastCoerceIn(0f, 1f)))
            }
            val currentStroke = strokeProvider?.invoke() ?: stroke
            if (currentStroke != null && currentStroke.width.value > 0f) {
                val isDark = resolveIsDark()
                val lightDx = currentStroke.primary.x - 0.5f
                val lightDy = currentStroke.primary.y - 0.7f
                val tilt = if (lightDx * lightDx + lightDy * lightDy > 0.001f) {
                    DeviceTilt(pitch = 0f, roll = 0f, gravityX = lightDx, gravityY = lightDy)
                } else {
                    DeviceTilt.Zero
                }
                drawLiquidBloomStroke(
                    shape = glassShape,
                    alpha = clampedAlpha,
                    isDark = isDark,
                    rotationDegrees = LiquidGlassTokens.PanelStrokeRotationDegrees,
                    darkHighlightStrength = LiquidGlassTokens.DarkHighlightStrength,
                    tilt = tilt,
                    strokeWidth = currentStroke.width,
                    smoothing = LiquidGlassTokens.CornerSmoothing,
                )
            }
        }
    }

    override fun hasSameBackdropEffects(other: BackdropPipeline): Boolean = other is LiquidGlassPipeline &&
        other.glassShape == glassShape &&
        other.alpha == alpha &&
        other.material == material &&
        other.underlayMaterial == underlayMaterial &&
        other.shading == shading

    override fun equals(other: Any?): Boolean = other is LiquidGlassPipeline &&
        other.glassShape == glassShape &&
        other.style == style &&
        other.alpha == alpha &&
        other.tint == tint &&
        other.material == material &&
        other.underlayMaterial == underlayMaterial &&
        other.noiseCoefficient == noiseCoefficient &&
        other.stroke == stroke &&
        other.strokeProvider === strokeProvider &&
        other.shading == shading

    override fun hashCode(): Int {
        var result = glassShape.hashCode()
        result = 31 * result + style.hashCode()
        result = 31 * result + alpha.hashCode()
        result = 31 * result + tint.hashCode()
        result = 31 * result + (material?.hashCode() ?: 0)
        result = 31 * result + (underlayMaterial?.hashCode() ?: 0)
        result = 31 * result + noiseCoefficient.hashCode()
        result = 31 * result + (stroke?.hashCode() ?: 0)
        result = 31 * result + (strokeProvider?.hashCode() ?: 0)
        result = 31 * result + shading.hashCode()
        return result
    }
}

/**
 * Draws LiquidTab's soft ambient floating shadow beneath this composable using [shape].
 *
 * Replaces Miuix's custom `GLASS_SHADOW_SHADER` with standard hardware-accelerated `dropShadow`,
 * rendering identically on Android & Desktop/Windows.
 */
fun Modifier.glassShadow(
    shape: GlassShape,
    shadow: GlassShadow? = GlassShadows.Regular,
    alpha: Float = 1f,
): Modifier = if (shadow == null) {
    this
} else {
    fallbackGlassShadow(shape, shadow) { alpha }
}

internal fun Modifier.glassShadow(
    shape: GlassShape,
    shadow: GlassShadow?,
    alpha: () -> Float,
): Modifier = if (shadow == null) {
    this
} else {
    fallbackGlassShadow(shape, shadow, alpha)
}

/** Hardware-accelerated ambient drop shadow matching LiquidTab's 10 dp soft shadow language. */
internal fun Modifier.fallbackGlassShadow(
    shape: GlassShape,
    shadow: GlassShadow,
    alpha: () -> Float,
): Modifier = dropShadow(shape) {
    val sourceScale = density / GlassDefaults.SourceDensity
    radius = (shadow.radius * sourceScale).fastCoerceAtLeast(1f)
    offset = Offset(shadow.offsetX * sourceScale, shadow.offsetY * sourceScale)
    color = shadow.color
    this.alpha = alpha().fastCoerceIn(0f, 1f)
}

/**
 * Returns a clean single-layer liquid glass tint material adapted to light/dark/dynamic themes.
 */
@Composable
internal fun dynamicGlassMaterial(
    base: GlassMaterial,
    tint: Color = MiuixTheme.colorScheme.surfaceContainerHigh,
    alpha: Float = 0.40f,
): GlassMaterial = if (MiuixTheme.isDynamicColor) {
    remember(base, tint, alpha) {
        GlassMaterial(
            blurRadius = base.blurRadius,
            first = GlassColorLayer(tint.copy(alpha = alpha), GlassColorBlendMode.SrcOver),
        )
    }
} else {
    base
}
