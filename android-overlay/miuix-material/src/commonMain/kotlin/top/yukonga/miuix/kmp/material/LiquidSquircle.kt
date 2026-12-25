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
import top.yukonga.miuix.kmp.material.internal.sharedShaderCache
import top.yukonga.miuix.kmp.material.sensor.DeviceTilt
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.min
import kotlin.math.sin
import kotlin.math.sqrt

private const val GRAVITY_DIR_THRESHOLD_SQ = 0.01f // |g_xy| > 0.1 ≈ 6° tilt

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
    corner: CornerSize,
    val smoothing: Float = LiquidGlassTokens.CornerSmoothing,
) : CornerBasedShape(
    topStart = corner,
    topEnd = corner,
    bottomEnd = corner,
    bottomStart = corner,
) {
    override fun createOutline(
        size: Size,
        topStart: Float,
        topEnd: Float,
        bottomEnd: Float,
        bottomStart: Float,
        layoutDirection: LayoutDirection,
    ): Outline = Outline.Generic(
        Path().apply {
            addLiquidSquircle(
                width = size.width,
                height = size.height,
                radius = minOf(topStart, topEnd, bottomEnd, bottomStart),
                smoothing = smoothing,
            )
        },
    )

    override fun copy(
        topStart: CornerSize,
        topEnd: CornerSize,
        bottomEnd: CornerSize,
        bottomStart: CornerSize,
    ): CornerBasedShape = LiquidSquircleShape(topStart, smoothing)

    override fun equals(other: Any?): Boolean = other is LiquidSquircleShape &&
        topStart == other.topStart &&
        smoothing == other.smoothing

    override fun hashCode(): Int = 31 * topStart.hashCode() + smoothing.hashCode()
}

/**
 * Computes the screen-plane gravity-rotated primary light direction matching LiquidTab's
 * `BloomTiltTracker` + `setBloomLight`.
 *
 * When the device is flat or lacks a tilt sensor (e.g. Desktop/Windows), keeps the upright
 * `(0, -1)` reference direction rotated by [rotationDegrees] (`-45°` panel, `+90°` pill).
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
    smoothing: Float = (shape as? GlassShape)?.smoothing
        ?: (shape as? LiquidSquircleShape)?.smoothing
        ?: LiquidGlassTokens.CornerSmoothing,
) {
    if (alpha <= 0.001f || size.width <= 0f || size.height <= 0f) return
    val clampedAlpha = alpha.coerceIn(0f, 1f)
    val effectiveAlpha = if (isDark) clampedAlpha * darkHighlightStrength.coerceIn(0f, 1.7f) else clampedAlpha
    if (effectiveAlpha <= 0.001f) return

    val path = buildStrokePath(shape, smoothing)
    val (dx1, dy1) = liquidPrimaryLightDirection(tilt, rotationDegrees)
    val dz1 = -0.05f
    val len1 = sqrt(dx1 * dx1 + dy1 * dy1 + dz1 * dz1).coerceAtLeast(1e-5f)

    val dx2 = 0f
    val dy2 = 0.1f
    val dz2 = -0.5f
    val len2 = sqrt(dx2 * dx2 + dy2 * dy2 + dz2 * dz2).coerceAtLeast(1e-5f)

    val strokePx = strokeWidth.toPx().coerceAtLeast(1f)
    val brush: Brush = if (isRuntimeShaderSupported()) {
        val shader = sharedShaderCache.obtainRuntimeShader(
            LiquidTabShaders.BLOOM_STROKE_SHADER_KEY,
            LiquidTabShaders.BLOOM_STROKE_SHADER,
        )
        shader.setFloatUniform("halfView", size.width * 0.5f, size.height * 0.5f)
        shader.setFloatUniform("highlightAlpha", effectiveAlpha)
        shader.setFloatUniform("strokeColor", 1f, 1f, 1f, 1f)
        shader.setFloatUniform("strokeAlphaMul", LiquidGlassTokens.StrokeBaseAlpha)
        shader.setFloatUniform("lightDir1", dx1 / len1, dy1 / len1, dz1 / len1)
        shader.setFloatUniform("lightColor1", 1f, 1f, 1f, 1f)
        shader.setFloatUniform("lightIntensity1", 1f)
        shader.setFloatUniform("lightDir2", dx2 / len2, dy2 / len2, dz2 / len2)
        shader.setFloatUniform("lightColor2", 1f, 1f, 1f, 1f)
        shader.setFloatUniform("lightIntensity2", 0.4f)
        shader.asBrush()
    } else {
        val reach = size.maxDimension * 0.58f
        val center = Offset(size.width * 0.5f, size.height * 0.5f)
        val peak = if (isDark) 0.50f * darkHighlightStrength else 0.68f
        Brush.linearGradient(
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
    }

    drawPath(
        path = path,
        brush = brush,
        style = Stroke(width = strokePx),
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
