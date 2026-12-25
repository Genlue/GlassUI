// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass.internal

import androidx.compose.foundation.shape.CornerBasedShape
import androidx.compose.ui.graphics.RenderEffect
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.util.fastCoerceAtMost
import top.yukonga.miuix.kmp.blur.BackdropEffectScope
import top.yukonga.miuix.kmp.blur.buildRuntimeShaderEffect
import top.yukonga.miuix.kmp.blur.runtimeShaderEffect
import top.yukonga.miuix.kmp.material.GlassColorLayer
import top.yukonga.miuix.kmp.material.GlassMaterial
import top.yukonga.miuix.kmp.material.RuntimeShader
import top.yukonga.miuix.kmp.material.internal.LiquidTabShaders
import top.yukonga.miuix.kmp.material.isRuntimeShaderSupported

/**
 * Applies LiquidTab's SDF rim magnifying lens or 7-band chromatic dispersion lens to this
 * [BackdropEffectScope] (`managerLens` / `ROUNDED_RECT_REFRACTION_SHADER` /
 * `ROUNDED_RECT_DISPERSION_SHADER`).
 *
 * Ensures [BackdropEffectScope.padding] covers [refractionAmountPx] so edge sampling never clips.
 */
internal fun BackdropEffectScope.liquidLensEffect(
    refractionHeightPx: Float,
    refractionAmountPx: Float,
    depthEffect: Boolean = false,
    chromaticAberration: Float = 0f,
) {
    if (!isRuntimeShaderSupported() || refractionHeightPx <= 0f || refractionAmountPx <= 0f) return
    if (size.width <= 0f || size.height <= 0f) return
    if (padding < refractionAmountPx) padding = refractionAmountPx
    val cornerShape = shape as? CornerBasedShape ?: return
    val maxRadius = size.minDimension * 0.5f
    val isLtr = layoutDirection == LayoutDirection.Ltr
    val radii = floatArrayOf(
        (if (isLtr) cornerShape.topStart else cornerShape.topEnd).toPx(size, this),
        (if (isLtr) cornerShape.topEnd else cornerShape.topStart).toPx(size, this),
        (if (isLtr) cornerShape.bottomEnd else cornerShape.bottomStart).toPx(size, this),
        (if (isLtr) cornerShape.bottomStart else cornerShape.bottomEnd).toPx(size, this),
    )
    val sf = downscaleFactor.coerceAtLeast(1f)
    val dispersion = chromaticAberration > 0.001f
    runtimeShaderEffect(
        key = if (dispersion) LiquidTabShaders.DISPERSION_SHADER_KEY else LiquidTabShaders.LENS_SHADER_KEY,
        shaderString = if (dispersion) LiquidTabShaders.DISPERSION_SHADER else LiquidTabShaders.LENS_SHADER,
        uniformShaderName = "content",
    ) {
        setFloatUniform("size", size.width / sf, size.height / sf)
        setFloatUniform("offset", -padding / sf, -padding / sf)
        setFloatUniform("cornerRadii", FloatArray(4) { radii[it].fastCoerceAtMost(maxRadius) / sf })
        setFloatUniform("refractionHeight", refractionHeightPx / sf)
        setFloatUniform("refractionAmount", -refractionAmountPx / sf)
        setFloatUniform("depthEffect", if (depthEffect) 1f else 0f)
        if (dispersion) {
            setFloatUniform("chromaticAberration", chromaticAberration)
        }
    }
}

/**
 * Builds a clean single-pass translucent tint [RenderEffect] for a [GlassMaterial].
 */
internal fun BackdropEffectScope.buildColorBlendEffect(
    material: GlassMaterial,
    alpha: Float,
    key: String = GLASS_COLOR_BLEND_SHADER_KEY,
): RenderEffect? {
    val first = material.first
    val second = material.second
    val third = material.third
    val count = 1 + (if (second != null) 1 else 0) + (if (third != null) 1 else 0)
    val surfaceAlpha = alpha.coerceIn(0f, 1f)
    return buildRuntimeShaderEffect(key, GLASS_COLOR_BLEND_SHADER, "child") {
        setFloatUniform(
            "in_blend0",
            first.color.red,
            first.color.green,
            first.color.blue,
            first.color.alpha * surfaceAlpha,
        )
        setLayerUniform(1, second, surfaceAlpha)
        setLayerUniform(2, third, surfaceAlpha)
        setFloatUniform("in_blendMode", 0f, 0f, 0f, count.toFloat())
    }
}

private fun RuntimeShader.setLayerUniform(index: Int, layer: GlassColorLayer?, surfaceAlpha: Float) {
    if (layer == null) {
        setFloatUniform("in_blend$index", 0f, 0f, 0f, 0f)
    } else {
        setFloatUniform(
            "in_blend$index",
            layer.color.red,
            layer.color.green,
            layer.color.blue,
            layer.color.alpha * surfaceAlpha,
        )
    }
}
