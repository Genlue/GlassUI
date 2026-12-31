// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.material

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
import top.yukonga.glassui.kmp.material.internal.LiquidTabShaders
import top.yukonga.glassui.kmp.material.sensor.DeviceTilt
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sin
import kotlin.math.sqrt

private const val GRAVITY_DIR_THRESHOLD_SQ = 0.01f // |g_xy| > 0.1 ≈ 6° tilt
private val bloomShaderCache = DefaultRuntimeShaderCache()

/**
 * Appends the canonical rounded silhouette. With the default negative [smoothing] this is the
 * same AppleGlass-17 continuous-corner field Windows uses (`nativeGlassRoundedField` in
 * `glass-win/src/shaders.rs`): full-radius capsules/circles collapse to true circular arcs,
 * while smaller panel corners get Apple's continuous rounding. `smoothing == 0f` keeps an
 * exact circular rounded rectangle; positive values keep the previous outward cubic profile.
 */
fun Path.addLiquidSquircle(
    width: Float,
    height: Float,
    radius: Float,
    smoothing: Float = LiquidGlassTokens.CornerSmoothing,
) = addLiquidSquirclePerCorner(width, height, radius, radius, radius, radius, smoothing)

/** AppleGlass-17 corner reference: expanded radius factor from `glass-preview.js`. */
private const val APPLE_EXPANDED_RADIUS = 1.5286649465560913f
private const val APPLE_CURVATURE_BASE = 2.8915570351735034f
private const val APPLE_CURVATURE_SLOPE = 1.4457785175867517f
private const val APPLE_SQUIRCLE_STEPS = 16
private const val APPLE_CORNER_CHORD_PX = 2f
private const val APPLE_CORNER_REFINE_PASSES = 8
private const val APPLE_PATH_CACHE_LIMIT = 128

private data class ApplePathCacheKey(
    val widthPx: Int,
    val heightPx: Int,
    val tlPx: Int,
    val trPx: Int,
    val brPx: Int,
    val blPx: Int,
    val smoothingMilli: Int,
)

private val applePathCache = LinkedHashMap<ApplePathCacheKey, Path>(APPLE_PATH_CACHE_LIMIT, 0.75f, true)

private fun obtainCachedAppleGlassPath(
    width: Float,
    height: Float,
    topLeft: Float,
    topRight: Float,
    bottomRight: Float,
    bottomLeft: Float,
    smoothing: Float,
): Path {
    val key = ApplePathCacheKey(
        widthPx = (width * 2f).toInt(),
        heightPx = (height * 2f).toInt(),
        tlPx = (topLeft * 2f).toInt(),
        trPx = (topRight * 2f).toInt(),
        brPx = (bottomRight * 2f).toInt(),
        blPx = (bottomLeft * 2f).toInt(),
        smoothingMilli = (smoothing * 1000f).toInt(),
    )
    applePathCache[key]?.let { return it }
    val path = Path().apply {
        addLiquidSquirclePerCorner(width, height, topLeft, topRight, bottomRight, bottomLeft, smoothing)
    }
    if (applePathCache.size >= APPLE_PATH_CACHE_LIMIT) {
        val firstKey = applePathCache.keys.firstOrNull()
        if (firstKey != null) applePathCache.remove(firstKey)
    }
    applePathCache[key] = path
    return path
}

/**
 * Scalar of the AppleGlass-17 rounded field for one corner radius (the same math as the AGSL
 * `agRoundedField` and Windows `nativeGlassRoundedField`, `normalMix = 0`). Negative inside.
 */
internal fun appleGlassRoundedField(px: Float, py: Float, halfWidth: Float, halfHeight: Float, radius: Float): Float {
    val r = max(radius, 0.001f)
    val expandedRadius = r * APPLE_EXPANDED_RADIUS
    val curvatureX = (APPLE_CURVATURE_BASE - APPLE_CURVATURE_SLOPE * (halfWidth * 2f) / expandedRadius).coerceIn(0f, 1f)
    val curvatureY = (APPLE_CURVATURE_BASE - APPLE_CURVATURE_SLOPE * (halfHeight * 2f) / expandedRadius).coerceIn(0f, 1f)
    val baseRadius = expandedRadius + (r - expandedRadius) * max(curvatureX, curvatureY)
    val edgeX = abs(px) - halfWidth
    val edgeY = abs(py) - halfHeight
    val circleX = edgeX + baseRadius
    val circleY = edgeY + baseRadius
    val interior = min(max(circleX, circleY), 0f)
    val zx = max((edgeX + expandedRadius) / expandedRadius, 0f)
    val zy = max((edgeY + expandedRadius) / expandedRadius, 0f)
    val largest = max(zx, zy)
    val t = if (largest > 0f) (min(zx, zy) / largest).coerceIn(0f, 1f) else 0f
    val d = sqrt(zx * zx + zy * zy)
    val polynomial = ((((-0.926054f * t + 3.15601f) * t - 3.64122f) * t + 1.26803f) * t + 0.268531f) * t * t
    val raw = d + 1f - 1f / (1f - polynomial * d.coerceIn(0f, 1f))
    val ax = max(APPLE_EXPANDED_RADIUS * zx - 0.528665f, 0f)
    val ay = max(APPLE_EXPANDED_RADIUS * zy - 0.528665f, 0f)
    val alternate = 0.3458344340324402f + 0.6541655659675598f * sqrt(ax * ax + ay * ay)
    val weight = (((if (zy > zx) 1f else -1f) * (t - 1f)) + 0.5f).coerceIn(0f, 1f)
    val corrected = (raw + (alternate - raw) * curvatureX) * (1f - weight) +
        (raw + (alternate - raw) * curvatureY) * weight
    return interior + expandedRadius * (corrected - 1f)
}

/** Samples one AppleGlass-17 corner from the outer corner inward along rays. */
private fun Path.appleGlassCorner(
    halfWidth: Float,
    halfHeight: Float,
    outerX: Float,
    outerY: Float,
    startDirX: Float,
    startDirY: Float,
    endDirX: Float,
    endDirY: Float,
    radius: Float,
): List<Offset> {
    if (radius <= 0.5f) {
        val squareCorner = Offset(outerX + halfWidth, outerY + halfHeight)
        return ArrayList<Offset>(APPLE_SQUIRCLE_STEPS + 1).apply { repeat(APPLE_SQUIRCLE_STEPS + 1) { add(squareCorner) } }
    }
    fun solveDistance(theta: Float): Float {
        val c = cos(theta)
        val s = sin(theta)
        val dirX = startDirX * c + endDirX * s
        val dirY = startDirY * c + endDirY * s
        val tx = if (abs(dirX) > 0.00001f) halfWidth / abs(dirX) else Float.POSITIVE_INFINITY
        val ty = if (abs(dirY) > 0.00001f) halfHeight / abs(dirY) else Float.POSITIVE_INFINITY
        var lo = 0f
        var hi = min(tx, ty)
        repeat(20) {
            val mid = (lo + hi) * 0.5f
            val fx = outerX + dirX * mid
            val fy = outerY + dirY * mid
            if (appleGlassRoundedField(fx, fy, halfWidth, halfHeight, radius) > 0f) lo = mid else hi = mid
        }
        return (lo + hi) * 0.5f
    }
    fun pointAt(theta: Float, dist: Float): Offset {
        val c = cos(theta)
        val s = sin(theta)
        val dirX = startDirX * c + endDirX * s
        val dirY = startDirY * c + endDirY * s
        return Offset(outerX + dirX * dist + halfWidth, outerY + dirY * dist + halfHeight)
    }
    var thetas = FloatArray(APPLE_SQUIRCLE_STEPS + 1) { PI.toFloat() * 0.5f * it / APPLE_SQUIRCLE_STEPS }
    var distances = FloatArray(thetas.size) { solveDistance(thetas[it]) }
    var points = Array(thetas.size) { pointAt(thetas[it], distances[it]) }
    // Rays from the outer corner bunch up near the tangent, so refine by chord length instead of angle.
    // Every appended point is solved on the same AppleGlass field; the chord bound keeps the outline
    // within a fraction of a pixel of the true continuous curve at any size.
    repeat(APPLE_CORNER_REFINE_PASSES) {
        var refined = false
        val nextThetas = ArrayList<Float>(thetas.size * 2)
        val nextDistances = ArrayList<Float>(distances.size * 2)
        for (i in thetas.indices) {
            nextThetas.add(thetas[i])
            nextDistances.add(distances[i])
            if (i == thetas.lastIndex) break
            val chord = hypot(points[i + 1].x - points[i].x, points[i + 1].y - points[i].y)
            if (chord > APPLE_CORNER_CHORD_PX) {
                val midTheta = (thetas[i] + thetas[i + 1]) * 0.5f
                nextThetas.add(midTheta)
                nextDistances.add(solveDistance(midTheta))
                refined = true
            }
        }
        if (!refined) return points.toList()
        thetas = nextThetas.toFloatArray()
        distances = nextDistances.toFloatArray()
        points = Array(thetas.size) { pointAt(thetas[it], distances[it]) }
    }
    return points.toList()
}

private fun Path.addAppleGlassRoundedRect(
    width: Float,
    height: Float,
    topLeft: Float,
    topRight: Float,
    bottomRight: Float,
    bottomLeft: Float,
) {
    val hx = width * 0.5f
    val hy = height * 0.5f
    val maxR = min(hx, hy)
    val tlR = topLeft.coerceIn(0f, maxR)
    val trR = topRight.coerceIn(0f, maxR)
    val brR = bottomRight.coerceIn(0f, maxR)
    val blR = bottomLeft.coerceIn(0f, maxR)
    if (tlR <= 0f && trR <= 0f && brR <= 0f && blR <= 0f) {
        addRect(Rect(0f, 0f, width, height))
        return
    }
    // Same clockwise ray order as the AGSL field: each corner is traced from the preceding edge to the next.
    val topRight = appleGlassCorner(hx, hy, hx, -hy, -1f, 0f, 0f, 1f, trR)
    val bottomRight = appleGlassCorner(hx, hy, hx, hy, 0f, -1f, -1f, 0f, brR)
    val bottomLeft = appleGlassCorner(hx, hy, -hx, hy, 1f, 0f, 0f, -1f, blR)
    val topLeft = appleGlassCorner(hx, hy, -hx, -hy, 0f, 1f, 1f, 0f, tlR)
    moveTo(topLeft.last().x, topLeft.last().y)
    lineTo(topRight.first().x, topRight.first().y)
    topRight.drop(1).forEach { lineTo(it.x, it.y) }
    lineTo(bottomRight.first().x, bottomRight.first().y)
    bottomRight.drop(1).forEach { lineTo(it.x, it.y) }
    lineTo(bottomLeft.first().x, bottomLeft.first().y)
    bottomLeft.drop(1).forEach { lineTo(it.x, it.y) }
    lineTo(topLeft.first().x, topLeft.first().y)
    topLeft.subList(1, topLeft.size - 1).forEach { lineTo(it.x, it.y) }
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
            obtainCachedAppleGlassPath(
                width = size.width,
                height = size.height,
                topLeft = topLeft,
                topRight = topRight,
                bottomRight = bottomRight,
                bottomLeft = bottomLeft,
                smoothing = smoothing,
            ),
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

/**
 * Nested surface shape whose corners stay concentric with a container of [outerRadius].
 * Uses the same `(outerRadius - inset)` rule as Windows `concentric_radius` and
 * [LiquidGlassTokens.concentricRadius]; the shape clamps the result to half the inner short side.
 */
fun glassConcentricShape(
    outerRadius: Dp,
    inset: Dp,
    smoothing: Float = LiquidGlassTokens.CornerSmoothing,
): LiquidSquircleShape = LiquidSquircleShape(LiquidGlassTokens.concentricRadius(outerRadius, inset), smoothing)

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
    val strength = smoothing.coerceIn(-1f, 1f)
    if (strength < -0.01f) {
        addAppleGlassRoundedRect(width, height, rTL, rTR, rBR, rBL)
        return
    }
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
