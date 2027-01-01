// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.blur

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.isSpecified
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.positionInWindow
import kotlin.math.abs

/**
 * Affine mapping from a backdrop consumer's local coordinate space into a [LayerBackdrop]'s
 * recorded coordinate space:
 *
 * `p_layer = origin + p_consumer.x * basisX + p_consumer.y * basisY`
 *
 * Works identically whether the consumer lives in the same Compose tree (including arbitrary
 * ancestor `graphicsLayer` scales/rotations/translations from transitions, `AnimatedVisibility`,
 * or press feedback) or in a detached window such as an Android `Popup` / `Dialog`.
 */
internal data class BackdropRelativeTransform(
    val origin: Offset,
    val basisX: Offset,
    val basisY: Offset,
    val isCrossWindow: Boolean,
) {
    val isIdentityLinear: Boolean
        get() = abs(basisX.x - 1f) < EPS &&
            abs(basisX.y) < EPS &&
            abs(basisY.x) < EPS &&
            abs(basisY.y - 1f) < EPS

    val isAxisAligned: Boolean
        get() = abs(basisX.y) < EPS && abs(basisY.x) < EPS

    companion object {
        private const val EPS = 1e-3f
    }
}

/**
 * Returns the screen-space position of [LayoutCoordinates]'s origin when supported by the host
 * platform, falling back to [positionInWindow] on headless / non-windowed test hosts.
 */
internal fun LayoutCoordinates.safeScreenPosition(): Offset {
    if (!isAttached) return Offset.Unspecified
    val onScreen = try {
        localToScreen(Offset.Zero)
    } catch (_: Exception) {
        Offset.Unspecified
    }
    if (onScreen.isSpecified) return onScreen
    return try {
        positionInWindow()
    } catch (_: Exception) {
        Offset.Unspecified
    }
}

/**
 * Maps a point [pointInSource] from [source] local space into [target] local space.
 *
 * - Same Compose root: uses `target.localPositionOf(source, pointInSource)` (exact through all
 *   layout and `graphicsLayer` transforms).
 * - Different Compose root / window (e.g. Android `Popup` or `Dialog`): maps through screen
 *   coordinates via `source.localToScreen` + `target.screenToLocal`, so a popup positioned
 *   anywhere on screen samples the exact backdrop pixels directly underneath it rather than
 *   collapsing to `(0, 0)` in its own window.
 */
internal fun mapPointBetweenCoordinates(
    target: LayoutCoordinates,
    source: LayoutCoordinates,
    pointInSource: Offset,
): Pair<Offset, Boolean>? {
    if (!target.isAttached || !source.isAttached) return null
    try {
        val local = target.localPositionOf(source, pointInSource)
        if (local.isSpecified) return local to false
    } catch (_: Exception) {
        // Different Compose root / window (Popup, Dialog, secondary Window).
    }
    val onScreen = try {
        source.localToScreen(pointInSource)
    } catch (_: Exception) {
        Offset.Unspecified
    }
    if (onScreen.isSpecified) {
        val inTarget = try {
            target.screenToLocal(onScreen)
        } catch (_: Exception) {
            Offset.Unspecified
        }
        if (inTarget.isSpecified) return inTarget to true
    }
    return try {
        val fallback = source.localToWindow(pointInSource) - target.positionInWindow()
        if (fallback.isSpecified) fallback to true else null
    } catch (_: Exception) {
        null
    }
}

/**
 * Resolves the local-to-backdrop origin and 2D linear basis vectors mapping [consumer] into
 * [layer] coordinates.
 */
internal fun resolveBackdropTransform(
    layer: LayoutCoordinates,
    consumer: LayoutCoordinates,
): BackdropRelativeTransform? {
    val (origin, crossWindow) = mapPointBetweenCoordinates(layer, consumer, Offset.Zero) ?: return null
    val ref = 100f
    val px = mapPointBetweenCoordinates(layer, consumer, Offset(ref, 0f))?.first
    val py = mapPointBetweenCoordinates(layer, consumer, Offset(0f, ref))?.first
    val basisX = if (px != null) (px - origin) / ref else Offset(1f, 0f)
    val basisY = if (py != null) (py - origin) / ref else Offset(0f, 1f)
    return BackdropRelativeTransform(
        origin = origin,
        basisX = basisX,
        basisY = basisY,
        isCrossWindow = crossWindow,
    )
}

/** Convenience helper returning only the consumer's top-left origin inside [layer] coordinates. */
fun resolveBackdropPosition(
    layer: LayoutCoordinates,
    consumer: LayoutCoordinates,
): Offset? = mapPointBetweenCoordinates(layer, consumer, Offset.Zero)?.first
