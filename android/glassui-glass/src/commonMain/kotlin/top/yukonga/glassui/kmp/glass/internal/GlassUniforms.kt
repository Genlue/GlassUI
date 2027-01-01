// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@file:OptIn(InternalGraphicsResourceApi::class)

package top.yukonga.glassui.kmp.glass.internal

import androidx.compose.foundation.shape.CornerBasedShape
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RenderEffect
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.util.fastCoerceAtMost
import top.yukonga.glassui.kmp.blur.BackdropEffectScope
import top.yukonga.glassui.kmp.blur.backdropTextureOrigin
import top.yukonga.glassui.kmp.blur.runtimeShaderEffect
import top.yukonga.glassui.kmp.material.RuntimeShader
import top.yukonga.glassui.kmp.material.internal.InternalGraphicsResourceApi
import top.yukonga.glassui.kmp.material.internal.LiquidTabShaders
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported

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
    blurRadiusPx: Float = 8f,
) {
    if (!isRuntimeShaderSupported() || refractionHeightPx <= 0f || refractionAmountPx <= 0f) return
    if (size.width <= 0f || size.height <= 0f) return
    if (top.yukonga.glassui.kmp.blur.GlassDebug.on("nolens") || top.yukonga.glassui.kmp.blur.GlassDebug.on("noshader")) return
    if (top.yukonga.glassui.kmp.blur.GlassDebug.on("log")) {
        println("GlassUI-DBG lens size=$size density=$density pad=${padding} downscale=$downscaleFactor refrH=$refractionHeightPx refrA=$refractionAmountPx origin=$backdropTextureOrigin")
    }
    // Prevent low-clarity / low-blur surfaces from violently displacing sharp underlying text into slices.
    val opticalCap = if (depthEffect && chromaticAberration > 0.01f) {
        refractionAmountPx
    } else {
        val blurFactor = (blurRadiusPx / (6f * density)).coerceIn(0f, 1f)
        val maxClearPx = (3.5f + 6.5f * blurFactor) * density
        minOf(refractionAmountPx, maxClearPx)
    }
    if (opticalCap <= 0.1f) return
    if (padding < opticalCap) padding = opticalCap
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
    val origin = backdropTextureOrigin
    val dispersion = chromaticAberration > 0.001f
    runtimeShaderEffect(
        key = if (dispersion) LiquidTabShaders.DISPERSION_SHADER_KEY else LiquidTabShaders.LENS_SHADER_KEY,
        shaderString = if (dispersion) LiquidTabShaders.DISPERSION_SHADER else LiquidTabShaders.LENS_SHADER,
        uniformShaderName = "content",
    ) {
        setFloatUniform("size", size.width / sf, size.height / sf)
        setFloatUniform("offset", -origin.x, -origin.y)
        setFloatUniform("cornerRadii", FloatArray(4) { radii[it].fastCoerceAtMost(maxRadius) / sf })
        setFloatUniform("refractionHeight", refractionHeightPx / sf)
        setFloatUniform("refractionAmount", -opticalCap / sf)
        setFloatUniform("depthEffect", if (depthEffect) 1f else 0f)
        if (dispersion) {
            setFloatUniform("chromaticAberration", chromaticAberration)
        }
    }
}

/**
 * Applies verbatim `AppleGlass-17` highlight (高光), side-darkening (两侧黑线 / `colorBias = -0.3`),
 * and ring shadow via `APPLE_GLASS_EDGE_SHADER` to this [BackdropEffectScope].
 */
internal fun BackdropEffectScope.appleGlassEdgeEffect(
    isDark: Boolean,
    edgeAlpha: Float = 1f,
    clarity: Float = 0.5f,
    tintColor: Color = Color.Unspecified,
) {
    if (!isRuntimeShaderSupported() || edgeAlpha <= 0.001f) return
    if (size.width <= 0f || size.height <= 0f) return
    if (top.yukonga.glassui.kmp.blur.GlassDebug.on("noedge") || top.yukonga.glassui.kmp.blur.GlassDebug.on("noshader")) return
    val cornerShape = shape as? CornerBasedShape
    val maxRadius = size.minDimension * 0.5f
    val isLtr = layoutDirection == LayoutDirection.Ltr
    val radii = if (cornerShape != null) {
        floatArrayOf(
            (if (isLtr) cornerShape.topStart else cornerShape.topEnd).toPx(size, this),
            (if (isLtr) cornerShape.topEnd else cornerShape.topStart).toPx(size, this),
            (if (isLtr) cornerShape.bottomEnd else cornerShape.bottomStart).toPx(size, this),
            (if (isLtr) cornerShape.bottomStart else cornerShape.bottomEnd).toPx(size, this),
        )
    } else {
        floatArrayOf(maxRadius, maxRadius, maxRadius, maxRadius)
    }
    val sf = downscaleFactor.coerceAtLeast(1f)
    val origin = backdropTextureOrigin
    runtimeShaderEffect(
        key = LiquidTabShaders.APPLE_GLASS_EDGE_SHADER_KEY,
        shaderString = LiquidTabShaders.APPLE_GLASS_EDGE_SHADER,
        uniformShaderName = "content",
    ) {
        setFloatUniform("size", size.width / sf, size.height / sf)
        setFloatUniform("offset", -origin.x, -origin.y)
        setFloatUniform("cornerRadii", FloatArray(4) { radii[it].fastCoerceAtMost(maxRadius) / sf })
        setFloatUniform("density", (density / sf).coerceAtLeast(1f))
        setFloatUniform("edgeAlpha", edgeAlpha.coerceIn(0f, 1f))
        setFloatUniform("isDarkMode", if (isDark) 1f else 0f)
        setFloatUniform("clarity", clarity.coerceIn(0f, 1f))
        if (tintColor != Color.Unspecified) {
            setFloatUniform("tintColor", tintColor.red, tintColor.green, tintColor.blue, tintColor.alpha.coerceIn(0f, 1f))
        } else {
            setFloatUniform("tintColor", 0f, 0f, 0f, 0f)
        }
    }
}
