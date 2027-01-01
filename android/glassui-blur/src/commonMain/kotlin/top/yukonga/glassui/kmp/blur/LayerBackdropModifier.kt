// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.blur

import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.graphics.layer.GraphicsLayer
import androidx.compose.ui.graphics.layer.drawLayer
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.node.CompositionLocalConsumerModifierNode
import androidx.compose.ui.node.DrawModifierNode
import androidx.compose.ui.node.GlobalPositionAwareModifierNode
import androidx.compose.ui.node.ModifierNodeElement
import androidx.compose.ui.node.TraversableNode
import androidx.compose.ui.node.TraversableNode.Companion.TraverseDescendantsAction
import androidx.compose.ui.node.invalidateDraw
import androidx.compose.ui.node.requireGraphicsContext
import androidx.compose.ui.node.traverseDescendants
import androidx.compose.ui.platform.InspectorInfo
import androidx.compose.ui.unit.IntSize
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import top.yukonga.glassui.kmp.blur.internal.activeBackdropRecordings
import top.yukonga.glassui.kmp.blur.internal.recordContentLayer
import top.yukonga.glassui.kmp.material.internal.InternalGraphicsResourceApi
import top.yukonga.glassui.kmp.material.internal.awaitGraphicsResourceRefresh
import top.yukonga.glassui.kmp.material.internal.graphicsResourceLifecycle
import top.yukonga.glassui.kmp.material.internal.observeGraphicsResourceResets

/**
 * Captures the content of this composable into the given [LayerBackdrop]'s graphics layer.
 * Place this modifier on the container whose content should appear as the blurred background.
 *
 * @param backdrop The [LayerBackdrop] whose graphics layer records this composable's content.
 */
fun Modifier.layerBackdrop(backdrop: LayerBackdrop): Modifier = this then LayerBackdropElement(backdrop)

private class LayerBackdropElement(
    val backdrop: LayerBackdrop,
) : ModifierNodeElement<LayerBackdropNode>() {

    override fun create(): LayerBackdropNode = LayerBackdropNode(backdrop)

    override fun update(node: LayerBackdropNode) {
        node.updateBackdrop(backdrop)
    }

    override fun InspectorInfo.inspectableProperties() {
        name = "layerBackdrop"
        properties["backdrop"] = backdrop
    }

    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is LayerBackdropElement) return false
        return backdrop == other.backdrop
    }

    override fun hashCode(): Int = backdrop.hashCode()
}

internal interface BackdropCaptureObserver : TraversableNode {
    override val traverseKey: Any get() = Key

    fun invalidateBackdropAncestors()

    companion object {
        val Key = Any()
    }
}

@OptIn(InternalGraphicsResourceApi::class)
internal class LayerBackdropNode(
    backdrop: LayerBackdrop,
) : Modifier.Node(),
    DrawModifierNode,
    GlobalPositionAwareModifierNode,
    CompositionLocalConsumerModifierNode,
    TraversableNode {

    override val traverseKey: Any get() = Key

    private var backdrop: LayerBackdrop = backdrop
    val graphicsLayer: GraphicsLayer get() = backdrop.graphicsLayer
    internal var isDetaching: Boolean = false
        private set

    private var stopObservingResets: (() -> Unit)? = null
    private var resumeJob: Job? = null
    private var coordinates: LayoutCoordinates? = null
    private var lastScreenPosition: Offset = Offset.Unspecified
    private var lastSize: IntSize = IntSize.Zero

    fun updateBackdrop(backdrop: LayerBackdrop) {
        if (this.backdrop === backdrop) return
        val oldBackdrop = this.backdrop
        val layerChanged = graphicsLayer !== backdrop.graphicsLayer
        oldBackdrop.layerCoordinates = null
        oldBackdrop.notifyInvalidation(geometryChanged = true)
        this.backdrop = backdrop
        backdrop.layerCoordinates = coordinates
        backdrop.notifyInvalidation(geometryChanged = true)
        if (layerChanged) invalidateBackdropDescendants()
        invalidateDraw()
    }

    private var contentLayer: GraphicsLayer? = null
    private var activeUnderlay: (DrawScope.() -> Unit)? = null

    private val contentOnlyRecordBlock: ContentDrawScope.() -> Unit = { drawContent() }

    private val underlayCompositeRecordBlock: ContentDrawScope.() -> Unit = {
        val bg = backdrop.backgroundColor()
        if (bg.isSpecified) {
            drawRect(bg)
        }
        activeUnderlay?.invoke(this)
        contentLayer?.let { drawLayer(it) }
    }

    private val defaultRecordBlock: ContentDrawScope.() -> Unit = {
        val bg = backdrop.backgroundColor()
        if (bg.isSpecified) {
            drawRect(bg)
        }
        drawContent()
    }

    override fun onAttach() {
        isDetaching = false
        sideEffect { invalidateBackdropDescendants() }
        val ownerLifecycle = graphicsResourceLifecycle() ?: return
        stopObservingResets = observeGraphicsResourceResets(ownerLifecycle) { generation ->
            resumeJob?.cancel()
            recreateGraphicsResources()
            resumeJob = coroutineScope.launch {
                if (awaitGraphicsResourceRefresh(ownerLifecycle, generation) != null) recreateGraphicsResources()
            }
        }
    }

    private fun recreateGraphicsResources() {
        releaseContentLayer()
        invalidateDraw()
    }

    private fun ContentDrawScope.recordBackdropLayer(layer: GraphicsLayer, block: ContentDrawScope.() -> Unit) {
        val recordings = activeBackdropRecordings
        recordings.add(graphicsLayer)
        try {
            recordContentLayer(layer, block)
        } finally {
            recordings.removeAt(recordings.lastIndex)
        }
    }

    override fun ContentDrawScope.draw() {
        val isTopLevel = activeBackdropRecordings.isEmpty()
        val underlay = backdrop.onDrawUnderlay()
        if (underlay == null) {
            recordBackdropLayer(graphicsLayer, defaultRecordBlock)
            drawLayer(graphicsLayer)
        } else {
            val layer = contentLayer ?: requireGraphicsContext().createGraphicsLayer().also { contentLayer = it }
            recordBackdropLayer(layer, contentOnlyRecordBlock)
            drawLayer(layer)
            activeUnderlay = underlay
            try {
                recordBackdropLayer(graphicsLayer, underlayCompositeRecordBlock)
            } finally {
                activeUnderlay = null
            }
        }
        if (isTopLevel) {
            backdrop.notifyInvalidation(geometryChanged = false)
        }
    }

    override fun onGloballyPositioned(coordinates: LayoutCoordinates) {
        if (coordinates.isAttached) {
            this.coordinates = coordinates
            backdrop.layerCoordinates = coordinates
            val screenPos = coordinates.safeScreenPosition()
            val newSize = coordinates.size
            if (screenPos != lastScreenPosition || newSize != lastSize) {
                lastScreenPosition = screenPos
                lastSize = newSize
                backdrop.notifyInvalidation(geometryChanged = true)
            }
        }
    }

    override fun onDetach() {
        isDetaching = true
        invalidateBackdropDescendants()
        resumeJob?.cancel()
        resumeJob = null
        stopObservingResets?.invoke()
        stopObservingResets = null
        coordinates = null
        lastScreenPosition = Offset.Unspecified
        lastSize = IntSize.Zero
        backdrop.layerCoordinates = null
        backdrop.notifyInvalidation(geometryChanged = true)
        releaseContentLayer()
        activeUnderlay = null
    }

    private fun invalidateBackdropDescendants() {
        if (!isAttached) return

        traverseDescendants(BackdropCaptureObserver.Key) { descendant ->
            (descendant as BackdropCaptureObserver).invalidateBackdropAncestors()
            TraverseDescendantsAction.ContinueTraversal
        }
    }

    private fun releaseContentLayer() {
        contentLayer?.let { requireGraphicsContext().releaseGraphicsLayer(it) }
        contentLayer = null
    }

    companion object {
        val Key = Any()
    }
}
