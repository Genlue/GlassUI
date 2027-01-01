// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import kotlin.math.roundToInt

/** Preferred side on which an anchored overlay opens relative to its trigger. */
enum class GlassAnchorEdge {
    Top,
    Bottom,
    Start,
    End,
}

/** Computed position (in container coordinates) and scale pivot pointing back at the anchor. */
@Immutable
data class GlassAnchorPlacement(
    val offset: IntOffset,
    val transformOrigin: TransformOrigin,
)

/**
 * Computes smart anchored placement for an in-scene overlay (`GlassContextMenu`, `GlassPopover`,
 * `GlassTooltip`) relative to [anchorBounds] inside [containerSize].
 *
 * - Prefers [preferredEdge]; automatically flips to the opposite edge when insufficient space.
 * - Clamps cleanly inside `[marginPx .. containerSize - overlaySize - marginPx]`.
 * - Returns a [TransformOrigin] aligned to the trigger center so enter/exit springs radiate from
 *   the actual button/control that opened the overlay.
 */
fun computeAnchoredOverlayPlacement(
    anchorBounds: Rect,
    overlaySize: IntSize,
    containerSize: IntSize,
    preferredEdge: GlassAnchorEdge = GlassAnchorEdge.Bottom,
    marginPx: Float = 16f,
    gapPx: Float = 8f,
    topSafeMarginPx: Float = marginPx,
    bottomSafeMarginPx: Float = marginPx,
): GlassAnchorPlacement {
    val ow = overlaySize.width.toFloat().coerceAtLeast(1f)
    val oh = overlaySize.height.toFloat().coerceAtLeast(1f)
    val cw = containerSize.width.toFloat().coerceAtLeast(1f)
    val ch = containerSize.height.toFloat().coerceAtLeast(1f)

    val minX = marginPx
    val maxX = (cw - ow - marginPx).coerceAtLeast(minX)
    val minY = topSafeMarginPx
    val maxY = (ch - oh - bottomSafeMarginPx).coerceAtLeast(minY)

    val spaceBelow = ch - bottomSafeMarginPx - (anchorBounds.bottom + gapPx)
    val spaceAbove = (anchorBounds.top - gapPx) - topSafeMarginPx
    val spaceEnd = cw - marginPx - (anchorBounds.right + gapPx)
    val spaceStart = (anchorBounds.left - gapPx) - marginPx

    val resolvedEdge = when (preferredEdge) {
        GlassAnchorEdge.Bottom -> if (spaceBelow >= oh || spaceBelow >= spaceAbove) GlassAnchorEdge.Bottom else GlassAnchorEdge.Top
        GlassAnchorEdge.Top -> if (spaceAbove >= oh || spaceAbove >= spaceBelow) GlassAnchorEdge.Top else GlassAnchorEdge.Bottom
        GlassAnchorEdge.End -> if (spaceEnd >= ow || spaceEnd >= spaceStart) GlassAnchorEdge.End else GlassAnchorEdge.Start
        GlassAnchorEdge.Start -> if (spaceStart >= ow || spaceStart >= spaceEnd) GlassAnchorEdge.Start else GlassAnchorEdge.End
    }

    val rawX = when (resolvedEdge) {
        GlassAnchorEdge.Bottom, GlassAnchorEdge.Top -> anchorBounds.center.x - ow * 0.5f
        GlassAnchorEdge.End -> anchorBounds.right + gapPx
        GlassAnchorEdge.Start -> anchorBounds.left - gapPx - ow
    }
    val rawY = when (resolvedEdge) {
        GlassAnchorEdge.Bottom -> anchorBounds.bottom + gapPx
        GlassAnchorEdge.Top -> anchorBounds.top - gapPx - oh
        GlassAnchorEdge.Start, GlassAnchorEdge.End -> anchorBounds.center.y - oh * 0.5f
    }

    val x = rawX.coerceIn(minX, maxX)
    val y = rawY.coerceIn(minY, maxY)

    val pivotX = ((anchorBounds.center.x - x) / ow).coerceIn(0f, 1f)
    val pivotY = when (resolvedEdge) {
        GlassAnchorEdge.Bottom -> 0f
        GlassAnchorEdge.Top -> 1f
        GlassAnchorEdge.Start, GlassAnchorEdge.End -> ((anchorBounds.center.y - y) / oh).coerceIn(0f, 1f)
    }

    return GlassAnchorPlacement(
        offset = IntOffset(x.roundToInt(), y.roundToInt()),
        transformOrigin = TransformOrigin(pivotX, pivotY),
    )
}

/**
 * Tracks trigger bounds in window coordinates so detached overlays (e.g. declared on `GlassScene`)
 * can anchor cleanly to any descendant marked with [Modifier.glassAnchor].
 */
@Stable
class GlassAnchorRegistry {
    private val anchors = mutableStateMapOf<Any, Rect>()

    fun update(key: Any, boundsInWindow: Rect) {
        anchors[key] = boundsInWindow
    }

    fun remove(key: Any) {
        anchors.remove(key)
    }

    fun boundsOf(key: Any?): Rect? = if (key == null) null else anchors[key]

    /** Converts [windowBounds] into coordinates relative to a container whose top-left is [containerOriginInWindow]. */
    fun toContainerBounds(windowBounds: Rect?, containerOriginInWindow: Offset): Rect? {
        if (windowBounds == null) return null
        return windowBounds.translate(-containerOriginInWindow.x, -containerOriginInWindow.y)
    }
}

/** Enclosing [GlassScene]'s anchor registry, if present. */
val LocalGlassAnchorRegistry = compositionLocalOf<GlassAnchorRegistry?> { null }

/** Records this composable's bounds in window space under [key] inside the nearest [GlassScene]. */
@Composable
fun Modifier.glassAnchor(key: Any): Modifier {
    val registry = LocalGlassAnchorRegistry.current ?: return this
    DisposableEffect(registry, key) {
        onDispose { registry.remove(key) }
    }
    return this.onGloballyPositioned { coords ->
        if (coords.isAttached) {
            registry.update(key, coords.boundsInWindow())
        }
    }
}

/** Converts a window-space anchor rect to container-local space when valid. */
internal fun windowBoundsToLocal(windowBounds: Rect?, containerOriginInWindow: Offset): Rect? {
    if (windowBounds == null || windowBounds.width <= 0f || windowBounds.height <= 0f) return null
    return windowBounds.translate(-containerOriginInWindow.x, -containerOriginInWindow.y)
}

/** Returns whether a rect looks like a real trigger control rather than an entire full-screen root. */
internal fun isTriggerSizedAnchor(anchor: Rect?, containerSize: IntSize): Boolean {
    if (anchor == null || anchor.width <= 0f || anchor.height <= 0f) return false
    if (containerSize.width <= 0 || containerSize.height <= 0) return false
    val coversFullWidth = anchor.width >= containerSize.width * 0.92f
    val coversFullHeight = anchor.height >= containerSize.height * 0.92f
    return !(coversFullWidth && coversFullHeight)
}
