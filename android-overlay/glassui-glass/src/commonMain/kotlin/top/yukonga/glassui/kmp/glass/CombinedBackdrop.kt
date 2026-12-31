// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.GraphicsLayerScope
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.unit.Density
import top.yukonga.glassui.kmp.blur.Backdrop

/**
 * A [Backdrop] that composites [first] then [second] in order so floating liquid indicators
 * (such as the active pill in [GlassNavigationBar] or [GlassSegmentedTabRow]) refract both
 * the page backdrop and the bar's own labels/icons layer in a single pass.
 *
 * Mirrors LiquidTab's `ManagerCombinedBackdrop` / Kyant0's `CombinedBackdrop` (Apache 2.0).
 */
@Stable
class CombinedBackdrop(
    val first: Backdrop,
    val second: Backdrop,
) : Backdrop {
    override val isCoordinatesDependent: Boolean =
        first.isCoordinatesDependent || second.isCoordinatesDependent
    override val offsetResidualX: Float get() = first.offsetResidualX
    override val offsetResidualY: Float get() = first.offsetResidualY

    override fun DrawScope.drawBackdrop(
        density: Density,
        coordinates: LayoutCoordinates?,
        layerBlock: (GraphicsLayerScope.() -> Unit)?,
        downscaleFactor: Float,
    ) {
        with(first) { drawBackdrop(density, coordinates, layerBlock, downscaleFactor) }
        with(second) { drawBackdrop(density, coordinates, layerBlock, downscaleFactor) }
    }
}

/** Remembers a [CombinedBackdrop] layering [second] on top of [first]. */
@Composable
fun rememberCombinedBackdrop(
    first: Backdrop,
    second: Backdrop,
): Backdrop = remember(first, second) { CombinedBackdrop(first, second) }
