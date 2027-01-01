// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.blur

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.GraphicsLayerScope
import androidx.compose.ui.graphics.Matrix
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.layer.GraphicsLayer
import androidx.compose.ui.graphics.layer.drawLayer
import androidx.compose.ui.graphics.rememberGraphicsLayer
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.unit.Density
import top.yukonga.glassui.kmp.blur.internal.InverseLayerScope
import top.yukonga.glassui.kmp.blur.internal.activeBackdropRecordings
import top.yukonga.glassui.kmp.material.internal.InternalGraphicsResourceApi
import top.yukonga.glassui.kmp.material.internal.rememberGraphicsResourceGeneration
import kotlin.math.abs

/**
 * Creates and remembers a [LayerBackdrop] over [graphicsLayer].
 *
 * Attach [Modifier.layerBackdrop][layerBackdrop] to the content to capture.
 *
 * @param graphicsLayer The capture layer. Graphics resource resets can replace the default layer
 *   and its associated [LayerBackdrop].
 * @param backgroundColor Optional opaque backdrop fill painted before the captured content.
 * @param onDrawUnderlay Draws behind the captured content in [graphicsLayer]. The underlay is only sampled.
 */
@Composable
@OptIn(InternalGraphicsResourceApi::class)
fun rememberLayerBackdrop(
    graphicsLayer: GraphicsLayer = key(rememberGraphicsResourceGeneration()) { rememberGraphicsLayer() },
    backgroundColor: Color = Color.Unspecified,
    onDrawUnderlay: (DrawScope.() -> Unit)? = null,
): LayerBackdrop {
    val currentBackgroundColor by rememberUpdatedState(backgroundColor)
    val currentOnDrawUnderlay by rememberUpdatedState(onDrawUnderlay)
    return remember(graphicsLayer) {
        LayerBackdrop(
            graphicsLayer = graphicsLayer,
            backgroundColor = { currentBackgroundColor },
            onDrawUnderlay = { currentOnDrawUnderlay },
        )
    }
}

/**
 * A [Backdrop] drawing from a captured [GraphicsLayer].
 *
 * @property graphicsLayer The [GraphicsLayer] holding the captured content drawn as the backdrop.
 */
@Stable
class LayerBackdrop internal constructor(
    val graphicsLayer: GraphicsLayer,
    internal val backgroundColor: () -> Color = { Color.Unspecified },
    internal val onDrawUnderlay: () -> (DrawScope.() -> Unit)? = { null },
) : Backdrop {

    override val isCoordinatesDependent: Boolean = true

    internal var layerCoordinates: LayoutCoordinates? by mutableStateOf(null)

    override val backdropCoordinates: LayoutCoordinates?
        get() = layerCoordinates?.takeIf { it.isAttached }

    override var offsetResidualX: Float = 0f
        internal set
    override var offsetResidualY: Float = 0f
        internal set

    private var inverseLayerScope: InverseLayerScope? = null
    private var inverseMatrix: Matrix? = null
    private var reportedSelfSampling = false
    private val invalidationListeners = mutableListOf<(Boolean) -> Unit>()

    override fun registerInvalidationListener(listener: (geometryChanged: Boolean) -> Unit): () -> Unit {
        invalidationListeners.add(listener)
        return { invalidationListeners.remove(listener) }
    }

    internal fun notifyInvalidation(geometryChanged: Boolean) {
        if (invalidationListeners.isEmpty()) return
        for (i in invalidationListeners.lastIndex downTo 0) {
            if (i < invalidationListeners.size) {
                invalidationListeners[i].invoke(geometryChanged)
            }
        }
    }

    /** Returns true while this backdrop's layer is actively being recorded (self-sampling hazard). */
    fun isCurrentlyRecording(): Boolean = isRecording()

    internal fun shouldSkipSampling(scope: BackdropEffectScopeImpl?): Boolean {
        if (!isRecording() && scope?.isCapturedByAncestor(this) != true) return false
        if (!reportedSelfSampling) {
            reportedSelfSampling = true
            println("GlassUI: Skipping backdrop self-sampling. Place consumers outside the layerBackdrop capture.")
        }
        return true
    }

    private fun isRecording(): Boolean {
        val recordings = activeBackdropRecordings
        for (index in recordings.lastIndex downTo 0) {
            if (recordings[index] === graphicsLayer) return true
        }
        return false
    }

    override fun DrawScope.drawBackdrop(
        density: Density,
        coordinates: LayoutCoordinates?,
        layerBlock: (GraphicsLayerScope.() -> Unit)?,
        downscaleFactor: Float,
    ) {
        val coordinates = coordinates?.takeIf { it.isAttached } ?: return
        val layerCoordinates = layerCoordinates?.takeIf { it.isAttached } ?: return
        if (shouldSkipSampling(density as? BackdropEffectScopeImpl)) return

        val rel = resolveBackdropTransform(layerCoordinates, coordinates) ?: return
        val offset = rel.origin
        val consumerSize = (density as? BackdropEffectScope)?.size ?: size

        offsetResidualX = 0f
        offsetResidualY = 0f

        withTransform({
            if (downscaleFactor > 1f) {
                val inv = 1f / downscaleFactor
                scale(inv, inv, Offset.Zero)
            }
            if (!rel.isIdentityLinear) {
                if (rel.isAxisAligned) {
                    val sx = rel.basisX.x
                    val sy = rel.basisY.y
                    if (abs(sx) > 1e-4f && abs(sy) > 1e-4f) {
                        scale(1f / sx, 1f / sy, Offset.Zero)
                    }
                } else {
                    val det = rel.basisX.x * rel.basisY.y - rel.basisY.x * rel.basisX.y
                    if (abs(det) > 1e-4f) {
                        val invDet = 1f / det
                        val m = (inverseMatrix ?: Matrix().also { inverseMatrix = it }).apply { reset() }
                        m[0, 0] = rel.basisY.y * invDet
                        m[0, 1] = -rel.basisX.y * invDet
                        m[1, 0] = -rel.basisY.x * invDet
                        m[1, 1] = rel.basisX.x * invDet
                        transform(m)
                    }
                }
            } else if (layerBlock != null) {
                with(obtainInverseLayerScope()) { inverseTransform(density, consumerSize, layerBlock) }
            }
            translate(-offset.x, -offset.y)
        }) {
            drawLayer(graphicsLayer)
        }
    }

    private fun obtainInverseLayerScope(): InverseLayerScope = inverseLayerScope?.apply { reset() }
        ?: InverseLayerScope().also { inverseLayerScope = it }
}
