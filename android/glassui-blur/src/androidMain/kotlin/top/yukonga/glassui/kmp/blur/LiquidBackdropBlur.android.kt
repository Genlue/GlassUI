// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.blur

import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.RenderEffect
import android.graphics.Shader
import android.os.Build
import android.util.LruCache
import androidx.annotation.RequiresApi
import androidx.compose.ui.graphics.asComposeRenderEffect
import androidx.compose.ui.util.fastCoerceIn
import top.yukonga.glassui.kmp.blur.internal.BLUR_RADIUS_TO_SIGMA
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import kotlin.math.ceil
import kotlin.math.max

/**
 * Exact Android port of LiquidTab's `NativeBackdropBlur`:
 * keeps sampling in source pixel coordinates (`downscaleFactor = 1f`) so HWUI performs its own
 * GPU blur optimization without coarse downscale-grid shimmer.
 */
private object NativeLiquidBackdropBlur {
    private data class Key(val radius: Float, val saturation: Float)

    private val cache = LruCache<Key, RenderEffect>(24)

    @RequiresApi(Build.VERSION_CODES.S)
    @Synchronized
    fun effect(radiusPx: Float, saturation: Float): RenderEffect {
        val radius = if (radiusPx.isFinite()) radiusPx.coerceAtLeast(0f) else 0f
        val sat = if (saturation.isFinite()) saturation.coerceAtLeast(0f) else 1f
        val key = Key(radius, sat)
        cache.get(key)?.let { return it }
        val result = when {
            radius > 0f && sat == 1f ->
                RenderEffect.createBlurEffect(radius, radius, Shader.TileMode.CLAMP)
            else -> {
                val color = RenderEffect.createColorFilterEffect(
                    ColorMatrixColorFilter(ColorMatrix().apply { setSaturation(sat) }),
                )
                if (radius > 0f) {
                    RenderEffect.createBlurEffect(radius, radius, color, Shader.TileMode.CLAMP)
                } else {
                    color
                }
            }
        }
        cache.put(key, result)
        return result
    }

    fun padding(radiusPx: Float, minimumPx: Float): Float = max(minimumPx, ceil(radiusPx.coerceAtLeast(0f) * 3f))
}

actual fun BackdropEffectScope.liquidVibrancyBlur(
    radiusPx: Float,
    saturation: Float,
) {
    if (!isRuntimeShaderSupported()) return
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return
    val clampedRadius = if (radiusPx.isFinite()) radiusPx.coerceAtLeast(0f) else 0f
    effect(NativeLiquidBackdropBlur.effect(clampedRadius, saturation).asComposeRenderEffect())
    downscaleFactor = 1f
    padding = NativeLiquidBackdropBlur.padding(clampedRadius, padding)
}

actual fun BackdropEffectScope.frostedBackdropBlur(
    radiusDp: Float,
    saturation: Float,
) {
    if (!isRuntimeShaderSupported()) return
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return
    val clampedDp = radiusDp.fastCoerceIn(0f, BlurDefaults.MaxBlurRadius)
    val sigmaPx = clampedDp * density * BLUR_RADIUS_TO_SIGMA
    if (sigmaPx <= 0f && saturation == 1f) return
    effect(NativeLiquidBackdropBlur.effect(sigmaPx, saturation).asComposeRenderEffect())
    downscaleFactor = 1f
    padding = NativeLiquidBackdropBlur.padding(sigmaPx, padding)
}
