// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@file:OptIn(InternalGraphicsResourceApi::class)

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PixelMap
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.positionInWindow
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.BackdropEffectScope
import top.yukonga.glassui.kmp.blur.LayerBackdrop
import top.yukonga.glassui.kmp.blur.backdropInputTextureSize
import top.yukonga.glassui.kmp.blur.backdropTextureOrigin
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.runtimeShaderEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.internal.InternalGraphicsResourceApi
import top.yukonga.glassui.kmp.material.internal.LiquidTabShaders
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.time.TimeSource

/**
 * Temporal hysteresis controller for adaptive contrast ink.
 *
 * Combines exponential moving average smoothing, a wide theme-aware Schmitt-trigger deadband,
 * and a minimum hold duration so text/icon polarity never strobes while scrolling rapidly over
 * alternating light and dark content.
 */
@Stable
class LiquidAutoContrastHysteresis(
    private val isDarkTheme: Boolean,
    private val smoothingAlpha: Float = 0.28f,
    private val minHoldMs: Long = 240L,
) {
    /** Currently latched background polarity (`true` = light bg -> dark ink, `false` = dark bg -> light ink). */
    var isLightBackground: Boolean = !isDarkTheme
        private set

    private var smoothedLuminance: Float = if (isDarkTheme) 0.08f else 0.88f
    private var lastFlipMs: Long = -minHoldMs

    /** Lower/upper Schmitt thresholds for flipping between dark ink and light ink. */
    val flipToLightInkThreshold: Float = if (isDarkTheme) 0.24f else 0.14f
    val flipToDarkInkThreshold: Float = if (isDarkTheme) 0.42f else 0.28f

    /**
     * Feeds a new WCAG linear luminance sample (0..1) captured at [nowMs] and returns the latched
     * `isLightBackground` polarity (`true` -> use dark ink, `false` -> use light ink).
     */
    fun update(rawLuminance: Float, nowMs: Long): Boolean {
        val clamped = rawLuminance.coerceIn(0f, 1f)
        val a = smoothingAlpha.coerceIn(0.05f, 1f)
        smoothedLuminance += (clamped - smoothedLuminance) * a

        val elapsed = nowMs - lastFlipMs
        if (elapsed < minHoldMs) {
            return isLightBackground
        }

        val next = if (isLightBackground) {
            if (smoothedLuminance < flipToLightInkThreshold) false else true
        } else {
            if (smoothedLuminance > flipToDarkInkThreshold) true else false
        }

        if (next != isLightBackground) {
            isLightBackground = next
            lastFlipMs = nowMs
        }
        return isLightBackground
    }

    /** Resets internal state when the host theme changes. */
    fun reset(darkTheme: Boolean = isDarkTheme) {
        isLightBackground = !darkTheme
        smoothedLuminance = if (darkTheme) 0.08f else 0.88f
        lastFlipMs = -minHoldMs
    }
}

/**
 * Computes average WCAG linear relative luminance across a 5×3 grid inside `[left, top, right, bottom]`
 * of [pixelMap]. Returns `null` if the region has no visible opaque/semi-opaque samples.
 */
internal fun sampleAverageLinearLuminance(
    pixelMap: PixelMap,
    left: Float,
    top: Float,
    right: Float,
    bottom: Float,
): Float? {
    val maxX = pixelMap.width - 1
    val maxY = pixelMap.height - 1
    if (maxX < 0 || maxY < 0) return null

    val l = left.coerceIn(0f, maxX.toFloat())
    val t = top.coerceIn(0f, maxY.toFloat())
    val r = right.coerceIn(l, maxX.toFloat())
    val b = bottom.coerceIn(t, maxY.toFloat())
    val w = (r - l).coerceAtLeast(0f)
    val h = (b - t).coerceAtLeast(0f)

    var lumSum = 0f
    var weightSum = 0f
    val cols = 5
    val rows = 3
    for (row in 0 until rows) {
        val fy = (row + 0.5f) / rows
        val y = (t + h * fy).roundToInt().coerceIn(0, maxY)
        for (col in 0 until cols) {
            val fx = (col + 0.5f) / cols
            val x = (l + w * fx).roundToInt().coerceIn(0, maxX)
            val c = pixelMap[x, y]
            if (c.alpha <= 0.05f) continue
            // Give slightly higher weight to the center samples directly behind the glyph baseline.
            val cx = (fx - 0.5f) * 2f
            val cy = (fy - 0.5f) * 2f
            val weight = (1.35f - 0.35f * (cx * cx + cy * cy)).coerceAtLeast(0.5f) * c.alpha
            val linR = c.red.coerceIn(0f, 1f).pow(2.2f)
            val linG = c.green.coerceIn(0f, 1f).pow(2.2f)
            val linB = c.blue.coerceIn(0f, 1f).pow(2.2f)
            lumSum += (0.2126f * linR + 0.7152f * linG + 0.0722f * linB) * weight
            weightSum += weight
        }
    }
    if (weightSum <= 0.01f) return null
    return (lumSum / weightSum).coerceIn(0f, 1f)
}

/**
 * Samples the **already-processed lower surface layer** ([surfaceBackdrop]: post-blur, post-scrim,
 * post-veil, post-tint, post-AppleGlass-face) directly underneath the element positioned at
 * [elementCoordinates], stabilizes polarity with [LiquidAutoContrastHysteresis], and returns a
 * smoothly animated foreground ink color.
 *
 * Always initializes and falls back safely to [lightBgInk] / [darkBgInk] derived from [isDarkTheme]
 * — never emits an invisible `Color.White` mask when sampling is unavailable or skipped.
 */
@Composable
fun rememberAutoContrastInkColor(
    surfaceBackdrop: LayerBackdrop?,
    isDarkTheme: Boolean,
    enabled: Boolean = true,
    elementCoordinates: LayoutCoordinates? = null,
    sampleIntervalMs: Long = 180L,
    darkInk: Color = LiquidGlassTokens.primaryInk(isDark = false),
    lightInk: Color = LiquidGlassTokens.primaryInk(isDark = true),
    minHoldMs: Long = 240L,
): State<Color> {
    val hysteresis = remember(isDarkTheme, minHoldMs) {
        LiquidAutoContrastHysteresis(isDarkTheme = isDarkTheme, minHoldMs = minHoldMs)
    }
    var isLightBg by remember(isDarkTheme) { mutableStateOf(!isDarkTheme) }
    val currentCoords by rememberUpdatedState(elementCoordinates)
    val startMark = remember { TimeSource.Monotonic.markNow() }

    LaunchedEffect(surfaceBackdrop, enabled, isDarkTheme, sampleIntervalMs) {
        if (!enabled || surfaceBackdrop == null) {
            isLightBg = !isDarkTheme
            return@LaunchedEffect
        }
        // Small initial delay lets the first frame record into surfaceBackdrop cleanly.
        delay(40L)
        while (isActive) {
            val layerCoords = surfaceBackdrop.backdropCoordinates
            if (layerCoords != null && !surfaceBackdrop.isCurrentlyRecording()) {
                val sampleRect = computeSampleRect(layerCoords, currentCoords)
                if (sampleRect != null && sampleRect.width >= 1f && sampleRect.height >= 1f) {
                    val bitmap = try {
                        surfaceBackdrop.graphicsLayer.toImageBitmap()
                    } catch (_: Throwable) {
                        null
                    }
                    if (bitmap != null && bitmap.width > 0 && bitmap.height > 0) {
                        val scaleX = bitmap.width.toFloat() / layerCoords.size.width.coerceAtLeast(1).toFloat()
                        val scaleY = bitmap.height.toFloat() / layerCoords.size.height.coerceAtLeast(1).toFloat()
                        val lum = try {
                            sampleAverageLinearLuminance(
                                pixelMap = bitmap.toPixelMap(),
                                left = sampleRect.left * scaleX,
                                top = sampleRect.top * scaleY,
                                right = sampleRect.right * scaleX,
                                bottom = sampleRect.bottom * scaleY,
                            )
                        } catch (_: Throwable) {
                            null
                        }
                        if (lum != null) {
                            val nowMs = startMark.elapsedNow().inWholeMilliseconds
                            val next = hysteresis.update(lum, nowMs)
                            if (next != isLightBg) {
                                isLightBg = next
                            }
                        }
                    }
                }
            }
            delay(sampleIntervalMs.coerceAtLeast(80L))
        }
    }

    val targetColor = if (enabled && surfaceBackdrop != null) {
        if (isLightBg) darkInk else lightInk
    } else {
        if (isDarkTheme) lightInk else darkInk
    }
    return animateColorAsState(
        targetValue = targetColor,
        animationSpec = tween(durationMillis = 180),
        label = "autoContrastInk",
    )
}

private fun computeSampleRect(
    layerCoords: LayoutCoordinates,
    elementCoords: LayoutCoordinates?,
): Rect? {
    val lw = layerCoords.size.width.toFloat()
    val lh = layerCoords.size.height.toFloat()
    if (lw <= 0f || lh <= 0f) return null
    val el = elementCoords?.takeIf { it.isAttached } ?: return Rect(0f, 0f, lw, lh)
    val ew = el.size.width.toFloat()
    val eh = el.size.height.toFloat()
    if (ew <= 0f || eh <= 0f) return null
    val origin = try {
        layerCoords.localPositionOf(el)
    } catch (_: Exception) {
        el.positionInWindow() - layerCoords.positionInWindow()
    }
    val padX = ew * 0.15f
    val padY = eh * 0.15f
    val left = (origin.x - padX).coerceIn(0f, lw)
    val top = (origin.y - padY).coerceIn(0f, lh)
    val right = (origin.x + ew + padX).coerceIn(left, lw)
    val bottom = (origin.y + eh + padY).coerceIn(top, lh)
    return if (right > left && bottom > top) Rect(left, top, right, bottom) else Rect(0f, 0f, lw, lh)
}

/**
 * Applies GPU per-element theme-aware automatic contrast inversion to non-accent foreground
 * content (text glyphs and monochrome icons) placed inside a liquid glass surface.
 *
 * Prefer passing the **already-processed surface layer** directly beneath the text with
 * [alreadyProcessed] = `true` so the shader measures post-veil / post-scrim / post-AppleGlass
 * luminance rather than raw page pixels.
 *
 * For temporally-stabilized (anti-flicker) contrast during scrolling, prefer
 * [rememberAutoContrastInkColor] paired with a sibling processed [LayerBackdrop].
 */
fun Modifier.liquidAutoContrastContent(
    backdrop: Backdrop?,
    glassTint: Color,
    enabled: Boolean = true,
    alpha: Float = 0.92f,
    isDarkTheme: Boolean = glassTint.luminance() < 0.5f,
    perPixel: Boolean = false,
    alreadyProcessed: Boolean = false,
): Modifier = if (
    !enabled ||
    backdrop == null ||
    !isRuntimeShaderSupported() ||
    (backdrop is LayerBackdrop && backdrop.isCurrentlyRecording())
) {
    this
} else {
    this.drawBackdrop(
        backdrop = backdrop,
        shape = { RectangleShape },
        effects = {
            liquidAutoContrastEffect(
                glassTint = glassTint,
                contrastAlpha = alpha,
                isDarkTheme = isDarkTheme,
                perPixel = perPixel,
                alreadyProcessed = alreadyProcessed,
            )
        },
        contentBlendMode = BlendMode.DstIn,
        enabled = true,
    )
}

internal fun BackdropEffectScope.liquidAutoContrastEffect(
    glassTint: Color,
    contrastAlpha: Float = 0.92f,
    isDarkTheme: Boolean = glassTint.luminance() < 0.5f,
    perPixel: Boolean = false,
    alreadyProcessed: Boolean = false,
    lowEdge: Float = if (isDarkTheme) LiquidGlassTokens.AutoContrastDarkLow else LiquidGlassTokens.AutoContrastLightLow,
    highEdge: Float = if (isDarkTheme) LiquidGlassTokens.AutoContrastDarkHigh + 0.04f else LiquidGlassTokens.AutoContrastLightHigh + 0.04f,
) {
    if (!isRuntimeShaderSupported() || size.width <= 0f || size.height <= 0f) return
    downscaleFactor = 1f
    val origin = backdropTextureOrigin
    val texSize = backdropInputTextureSize
    val maxW = (texSize.width - 0.5f).coerceAtLeast(0.5f)
    val maxH = (texSize.height - 0.5f).coerceAtLeast(0.5f)
    runtimeShaderEffect(
        key = LiquidTabShaders.AUTO_CONTRAST_SHADER_KEY,
        shaderString = LiquidTabShaders.AUTO_CONTRAST_SHADER,
        uniformShaderName = "content",
    ) {
        setFloatUniform("sampleOrigin", origin.x, origin.y)
        setFloatUniform("sampleSize", size.width, size.height)
        setFloatUniform("texMax", maxW, maxH)
        setFloatUniform("glassTint", glassTint.red, glassTint.green, glassTint.blue, glassTint.alpha)
        setFloatUniform("contrastAlpha", contrastAlpha.coerceIn(0f, 1f))
        setFloatUniform("isDarkMode", if (isDarkTheme) 1f else 0f)
        setFloatUniform("perPixel", if (perPixel) 1f else 0f)
        setFloatUniform("alreadyProcessed", if (alreadyProcessed) 1f else 0f)
        setFloatUniform("lowEdge", lowEdge)
        setFloatUniform("highEdge", highEdge)
    }
}
