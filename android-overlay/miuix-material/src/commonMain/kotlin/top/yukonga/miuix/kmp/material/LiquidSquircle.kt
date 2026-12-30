// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.material

import androidx.compose.foundation.shape.CornerBasedShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Immutable
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.material.internal.LiquidTabShaders
import top.yukonga.miuix.kmp.material.sensor.DeviceTilt
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.min
import kotlin.math.sin
import kotlin.math.sqrt

private const val GRAVITY_DIR_THRESHOLD_SQ = 0.01f // |g_xy| > 0.1 ≈ 6° tilt
private val bloomShaderCache = DefaultRuntimeShaderCache()

/**
 * Pure-KMP continuous squircle path matching LiquidTab's corner curve (`smoothing` in `-1..1`).
 *
 * - `smoothing == 0f`: standard circular rounded rectangle.
 * - `smoothing > 0f`: outward continuous curve (extent `1.0..1.2`, control `0.448..0.266`).
 * - `smoothing < 0f`: smooth inward continuous corner (G2-like cubic easing keeping rectangle
 *   bounds fixed, matching LiquidTab's default `cornerSmoothing = -1f`).
 */
fun Path.addLiquidSquircle(
    width: Float,
    height: Float,
    radius: Float,
    smoothing: Float = LiquidGlassTokens.CornerSmoothing,
) {
    if (width <= 0f || height <= 0f) return
    val maxR = min(width, height) * 0.5f
    val cornerRadius = radius.coerceAtLeast(0f).coerceAtMost(maxR)
    if (cornerRadius <= 0f) {
        addRect(Rect(0f, 0f, width, height))
        return
    }
    val strength = smoothing.coerceIn(-1f, 1f)
    val extent: Float
    val control: Float
    if (strength < 0f) {
        // Pure-KMP continuous inward corner keeping bounds fixed.
        val s = -strength
        extent = (cornerRadius * (1f + 0.18f * s)).coerceAtMost(maxR)
        val controlRatio = 0.448f - 0.10f * s
        control = extent * controlRatio
    } else {
        extent = (cornerRadius * (1f + 0.2f * strength)).coerceAtMost(maxR)
        val controlRatio = 0.448f - 0.182f * strength
        control = extent * controlRatio
    }
    moveTo(extent, 0f)
    lineTo(width - extent, 0f)
    cubicTo(width - control, 0f, width, control, width, extent)
    lineTo(width, height - extent)
    cubicTo(width, height - control, width - control, height, width - extent, height)
    lineTo(extent, height)
    cubicTo(control, height, 0f, height - control, 0f, height - extent)
    lineTo(0f, extent)
    cubicTo(0f, control, control, 0f, extent, 0f)
    close()
}

/**
 * Pure-KMP continuous squircle shape with per-corner radius support.
 * Used across Android & Desktop/Windows for identical capsule/card silhouettes.
 */
@Immutable
class LiquidSquircleShape(
    topStart: CornerSize,
    topEnd: CornerSize,
    bottomEnd: CornerSize,
    bottomStart: CornerSize,
    val smoothing: Float = LiquidGlassTokens.CornerSmoothing,
) : CornerBasedShape(topStart, topEnd, bottomEnd, bottomStart) {
    constructor(
        corner: CornerSize,
        smoothing: Float = LiquidGlassTokens.CornerSmoothing,
    ) : this(corner, corner, corner, corner, smoothing)

    override fun createOutline(
        size: Size,
        topStart: Float,
        topEnd: Float,
        bottomEnd: Float,
        bottomStart: Float,
        layoutDirection: LayoutDirection,
    ): Outline {
        val isLtr = layoutDirection == LayoutDirection.Ltr
        val topLeft = if (isLtr) topStart else topEnd
        val topRight = if (isLtr) topEnd else topStart
        val bottomRight = if (isLtr) bottomEnd else bottomStart
        val bottomLeft = if (isLtr) bottomStart else bottomEnd
        return Outline.Generic(
            Path().apply {
                addLiquidSquirclePerCorner(
                    width = size.width,
                    height = size.height,
                    topLeft = topLeft,
                    topRight = topRight,
                    bottomRight = bottomRight,
                    bottomLeft = bottomLeft,
                    smoothing = smoothing,
                )
            },
        )
    }

    override fun copy(
        topStart: CornerSize,
        topEnd: CornerSize,
        bottomEnd: CornerSize,
        bottomStart: CornerSize,
    ): CornerBasedShape = LiquidSquircleShape(topStart, topEnd, bottomEnd, bottomStart, smoothing)

    override fun equals(other: Any?): Boolean = other is LiquidSquircleShape &&
        topStart == other.topStart &&
        topEnd == other.topEnd &&
        bottomEnd == other.bottomEnd &&
        bottomStart == other.bottomStart &&
        smoothing == other.smoothing

    override fun hashCode(): Int {
        var result = topStart.hashCode()
        result = 31 * result + topEnd.hashCode()
        result = 31 * result + bottomEnd.hashCode()
        result = 31 * result + bottomStart.hashCode()
        result = 31 * result + smoothing.hashCode()
        return result
    }
}

/** Creates a uniform-radius [LiquidSquircleShape]. */
fun LiquidSquircleShape(
    cornerRadius: Dp,
    smoothing: Float = LiquidGlassTokens.CornerSmoothing,
): LiquidSquircleShape = LiquidSquircleShape(CornerSize(cornerRadius), smoothing)

/** Creates a per-corner [LiquidSquircleShape] (SwiftUI `UnevenRoundedRectangle`). */
fun LiquidSquircleShape(
    topStart: Dp,
    topEnd: Dp,
    bottomEnd: Dp,
    bottomStart: Dp,
    smoothing: Float = LiquidGlassTokens.CornerSmoothing,
): LiquidSquircleShape = LiquidSquircleShape(
    CornerSize(topStart),
    CornerSize(topEnd),
    CornerSize(bottomEnd),
    CornerSize(bottomStart),
    smoothing,
)

private fun Path.addLiquidSquirclePerCorner(
    width: Float,
    height: Float,
    topLeft: Float,
    topRight: Float,
    bottomRight: Float,
    bottomLeft: Float,
    smoothing: Float,
) {
    if (width <= 0f || height <= 0f) return
    val maxR = min(width, height) * 0.5f
    val rTL = topLeft.coerceIn(0f, maxR)
    val rTR = topRight.coerceIn(0f, maxR)
    val rBR = bottomRight.coerceIn(0f, maxR)
    val rBL = bottomLeft.coerceIn(0f, maxR)
    if (rTL <= 0f && rTR <= 0f && rBR <= 0f && rBL <= 0f) {
        addRect(Rect(0f, 0f, width, height))
        return
    }
    if (rTL == rTR && rTR == rBR && rBR == rBL) {
        addLiquidSquircle(width, height, rTL, smoothing)
        return
    }
    val strength = smoothing.coerceIn(-1f, 1f)
    val factor = if (strength < 0f) 1f + 0.18f * -strength else 1f + 0.2f * strength
    val ratio = if (strength < 0f) 0.448f - 0.10f * -strength else 0.448f - 0.182f * strength
    var eTL = min(rTL * factor, maxR)
    var eTR = min(rTR * factor, maxR)
    var eBR = min(rBR * factor, maxR)
    var eBL = min(rBL * factor, maxR)
    fun fitPair(a: Float, b: Float, limit: Float): Pair<Float, Float> {
        val sum = a + b
        return if (sum > limit && sum > 0f) a * (limit / sum) to b * (limit / sum) else a to b
    }
    fitPair(eTL, eTR, width).let {
        eTL = it.first
        eTR = it.second
    }
    fitPair(eBL, eBR, width).let {
        eBL = it.first
        eBR = it.second
    }
    fitPair(eTL, eBL, height).let {
        eTL = it.first
        eBL = it.second
    }
    fitPair(eTR, eBR, height).let {
        eTR = it.first
        eBR = it.second
    }
    val cTL = eTL * ratio
    val cTR = eTR * ratio
    val cBR = eBR * ratio
    val cBL = eBL * ratio
    moveTo(eTL, 0f)
    lineTo(width - eTR, 0f)
    cubicTo(width - cTR, 0f, width, cTR, width, eTR)
    lineTo(width, height - eBR)
    cubicTo(width, height - cBR, width - cBR, height, width - eBR, height)
    lineTo(eBL, height)
    cubicTo(cBL, height, 0f, height - cBL, 0f, height - eBL)
    lineTo(0f, eTL)
    cubicTo(0f, cTL, cTL, 0f, eTL, 0f)
    close()
}

/**
 * Computes the screen-plane gravity-rotated primary light direction matching LiquidTab's
 * `BloomTiltTracker` + `setBloomLight`.
 *
 * When the device is flat or lacks a tilt sensor (e.g. Desktop/Windows), keeps the upright
 * `(0, -1)` reference direction rotated by [rotationDegrees] (`0°` = pure vertical top/bottom).
 */
fun liquidPrimaryLightDirection(
    tilt: DeviceTilt,
    rotationDegrees: Float,
): Pair<Float, Float> {
    val gx = tilt.gravityX
    val gy = tilt.gravityY
    val gMagSq = gx * gx + gy * gy
    val (lx0, ly0) = if (gMagSq > GRAVITY_DIR_THRESHOLD_SQ) {
        val invMag = 1f / sqrt(gMagSq)
        (gx * invMag) to (gy * invMag)
    } else {
        0f to -1f
    }
    val rad = rotationDegrees * PI / 180.0
    val c = cos(rad).toFloat()
    val s = sin(rad).toFloat()
    return (c * lx0 - s * ly0) to (s * lx0 + c * ly0)
}

/**
 * Strokes the actual silhouette of [shape] with LiquidTab's dual-peak gravity-rotated specular
 * highlight (`BLOOM_STROKE_DUAL_SHADER`), using `BlendMode.Plus` for luminous glass edges.
 *
 * Falls back to a matching directional linear gradient stroke when runtime shaders are unavailable.
 */
fun DrawScope.drawLiquidBloomStroke(
    shape: Shape,
    alpha: Float = 1f,
    isDark: Boolean = false,
    rotationDegrees: Float = LiquidGlassTokens.PanelStrokeRotationDegrees,
    darkHighlightStrength: Float = LiquidGlassTokens.DarkHighlightStrength,
    tilt: DeviceTilt = DeviceTilt.Zero,
    strokeWidth: Dp = LiquidGlassTokens.StrokeWidth,
    smoothing: Float = (shape as? LiquidSquircleShape)?.smoothing
        ?: LiquidGlassTokens.CornerSmoothing,
) {
    if (alpha <= 0.001f || size.width <= 0f || size.height <= 0f) return
    val clampedAlpha = alpha.coerceIn(0f, 1f)
    val effectiveAlpha = if (isDark) clampedAlpha * darkHighlightStrength.coerceIn(0f, 1.7f) else clampedAlpha
    if (effectiveAlpha <= 0.001f) return

    if (isRuntimeShaderSupported()) {
        val cornerShape = shape as? CornerBasedShape
        val isLtr = layoutDirection == LayoutDirection.Ltr
        val maxR = size.minDimension * 0.5f
        val r0 = if (cornerShape != null) (if (isLtr) cornerShape.topStart else cornerShape.topEnd).toPx(size, this).coerceAtMost(maxR) else maxR
        val r1 = if (cornerShape != null) (if (isLtr) cornerShape.topEnd else cornerShape.topStart).toPx(size, this).coerceAtMost(maxR) else maxR
        val r2 = if (cornerShape != null) (if (isLtr) cornerShape.bottomEnd else cornerShape.bottomStart).toPx(size, this).coerceAtMost(maxR) else maxR
        val r3 = if (cornerShape != null) (if (isLtr) cornerShape.bottomStart else cornerShape.bottomEnd).toPx(size, this).coerceAtMost(maxR) else maxR
        val shader = bloomShaderCache.obtainRuntimeShader(
            LiquidTabShaders.APPLE_GLASS_EDGE_OVERLAY_SHADER_KEY,
            LiquidTabShaders.APPLE_GLASS_EDGE_OVERLAY_SHADER,
        )
        shader.setFloatUniform("size", size.width, size.height)
        shader.setFloatUniform("cornerRadii", r0, r1, r2, r3)
        shader.setFloatUniform("density", density.coerceAtLeast(1f))
        shader.setFloatUniform("edgeAlpha", clampedAlpha)
        shader.setFloatUniform("isDarkMode", if (isDark) 1f else 0f)
        drawRect(brush = shader.asBrush(), blendMode = BlendMode.SrcOver)
        return
    }

    val path = buildStrokePath(shape, smoothing)
    val (dx1, dy1) = liquidPrimaryLightDirection(tilt, rotationDegrees)
    val reach = size.maxDimension * 0.58f
    val center = Offset(size.width * 0.5f, size.height * 0.5f)
    val peak = if (isDark) 0.50f * darkHighlightStrength else 0.68f
    val brush = Brush.linearGradient(
        colors = listOf(
            Color.Transparent,
            Color.White.copy(alpha = (peak * 0.14f * clampedAlpha).coerceIn(0f, 1f)),
            Color.White.copy(alpha = (peak * clampedAlpha).coerceIn(0f, 1f)),
            Color.White.copy(alpha = (peak * 0.22f * clampedAlpha).coerceIn(0f, 1f)),
            Color.Transparent,
        ),
        start = center - Offset(dx1 * reach, dy1 * reach),
        end = center + Offset(dx1 * reach, dy1 * reach),
    )
    drawPath(
        path = path,
        brush = brush,
        style = Stroke(width = strokeWidth.toPx().coerceAtLeast(1f)),
        blendMode = BlendMode.Plus,
    )
}

private fun DrawScope.buildStrokePath(shape: Shape, smoothing: Float): Path {
    val path = Path()
    val cornerShape = shape as? CornerBasedShape
    if (cornerShape != null) {
        val isLtr = layoutDirection == LayoutDirection.Ltr
        val r0 = (if (isLtr) cornerShape.topStart else cornerShape.topEnd).toPx(size, this)
        val r1 = (if (isLtr) cornerShape.topEnd else cornerShape.topStart).toPx(size, this)
        val r2 = (if (isLtr) cornerShape.bottomEnd else cornerShape.bottomStart).toPx(size, this)
        val r3 = (if (isLtr) cornerShape.bottomStart else cornerShape.bottomEnd).toPx(size, this)
        val uniformRadius = minOf(r0, r1, r2, r3)
        if (r0 == r1 && r1 == r2 && r2 == r3) {
            path.addLiquidSquircle(size.width, size.height, uniformRadius, smoothing)
            return path
        }
    }
    when (val outline = shape.createOutline(size, layoutDirection, this)) {
        is Outline.Generic -> path.addPath(outline.path)
        is Outline.Rounded -> path.addRoundRect(outline.roundRect)
        is Outline.Rectangle -> path.addRect(outline.rect)
    }
    return path
}
