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
private val glassDebugFlags: Set<String> by lazy {
    val raw = runCatching {
        val cls = Class.forName("android.os.SystemProperties")
        val m = cls.getMethod("get", String::class.java, String::class.java)
        m.invoke(null, "debug.glassui.flags", "") as String
    }.getOrDefault("")
    raw.split(',').map { it.trim() }.filter { it.isNotEmpty() }.toSet()
}

private val debugRadiusOverride: Float by lazy {
    runCatching {
        val cls = Class.forName("android.os.SystemProperties")
        val m = cls.getMethod("get", String::class.java, String::class.java)
        (m.invoke(null, "debug.glassui.r", "") as String).toFloatOrNull() ?: Float.NaN
    }.getOrDefault(Float.NaN)
}

private object NativeLiquidBackdropBlur {
    private data class Key(val radius: Float, val saturation: Float, val mode: String)

    private val cache = LruCache<Key, RenderEffect>(24)

    @RequiresApi(Build.VERSION_CODES.S)
    @Synchronized
    fun effect(radiusPx: Float, saturation: Float): RenderEffect {
        val dbg = glassDebugFlags
        val override = debugRadiusOverride
        val baseRadius = if (override.isFinite()) override else radiusPx
        val radius = if (baseRadius.isFinite()) baseRadius.coerceIn(0f, 180f) else 0f
        val sat = if (saturation.isFinite()) saturation.coerceIn(0f, 3f) else 1f
        val mode = if ("decal" in dbg) "decal" else "clamp"
        val key = Key(radius, sat, mode)
        cache.get(key)?.let { return it }
        val noBlur = "noblur" in dbg
        val noSat = "nosat" in dbg
        val effRadius = if (noBlur) 0f else radius
        val effSat = if (noSat) 1f else sat
        if ("log" in dbg) println("GlassUI-DBG effect original(radius=$radiusPx, sat=$saturation) -> ($effRadius, $effSat) mode=$mode flags=$dbg")
        // Apply Gaussian blur FIRST, then saturation — on Adreno 640 / GLES 3.2 HWUI, feeding an
        // out-of-gamut saturated ColorFilter directly into createBlurEffect with large radii
        // can produce quantized zeroed/negative tiles inside intermediate F16/8888 buffers.
        val isNeutralSat = kotlin.math.abs(effSat - 1f) < 0.01f
        val tileMode = if (mode == "decal") Shader.TileMode.DECAL else Shader.TileMode.CLAMP
        val result = when {
            effRadius > 0f && isNeutralSat ->
                RenderEffect.createBlurEffect(effRadius, effRadius, tileMode)
            effRadius > 0f -> {
                val blur = RenderEffect.createBlurEffect(effRadius, effRadius, tileMode)
                val color = RenderEffect.createColorFilterEffect(
                    ColorMatrixColorFilter(ColorMatrix().apply { setSaturation(effSat) }),
                    blur,
                )
                color
            }
            else -> RenderEffect.createColorFilterEffect(
                ColorMatrixColorFilter(ColorMatrix().apply { setSaturation(effSat) }),
            )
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
    GlassDebug.flags = glassDebugFlags
    val clampedRadius = if (radiusPx.isFinite()) radiusPx.coerceAtLeast(0f) else 0f
    if (GlassDebug.on("agblur")) {
        val effSat = if (GlassDebug.on("nosat")) 1f else saturation
        if (effSat != 1f) colorControls(brightness = 0f, contrast = 1f, saturation = effSat)
        if (clampedRadius > 0f) blur(clampedRadius)
        if (GlassDebug.on("log")) {
            println("GlassUI-DBG agblur radius=$clampedRadius sat=$effSat pad=$padding downscale=$downscaleFactor effect=${renderEffect != null}")
        }
        return
    }
    val effectiveRadius = if (debugRadiusOverride.isFinite()) debugRadiusOverride else clampedRadius
    effect(NativeLiquidBackdropBlur.effect(clampedRadius, saturation).asComposeRenderEffect())
    downscaleFactor = 1f
    padding = NativeLiquidBackdropBlur.padding(effectiveRadius, padding)
}

actual fun BackdropEffectScope.frostedBackdropBlur(
    radiusDp: Float,
    saturation: Float,
) {
    if (!isRuntimeShaderSupported()) return
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return
    GlassDebug.flags = glassDebugFlags
    val clampedDp = radiusDp.fastCoerceIn(0f, BlurDefaults.MaxBlurRadius)
    val sigmaPx = clampedDp * density * BLUR_RADIUS_TO_SIGMA
    if (sigmaPx <= 0f && saturation == 1f) return
    if (GlassDebug.on("agblur")) {
        if (saturation != 1f) colorControls(brightness = 0f, contrast = 1f, saturation = saturation)
        if (clampedDp > 0f) blur(clampedDp * density)
        return
    }
    effect(NativeLiquidBackdropBlur.effect(sigmaPx, saturation).asComposeRenderEffect())
    downscaleFactor = 1f
    padding = NativeLiquidBackdropBlur.padding(sigmaPx, padding)
}
