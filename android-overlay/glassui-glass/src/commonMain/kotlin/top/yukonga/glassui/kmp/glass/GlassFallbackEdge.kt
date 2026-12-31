// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.Shape
import top.yukonga.glassui.kmp.material.drawLiquidBloomStroke

/**
 * AppleGlass-17 highlight / side-darkening overlay for fallback glass surfaces that have no
 * sampled backdrop (solid fallback, a popup without a backdrop, or a missing runtime shader on
 * the effect path). The real shader draws the exact edge; without runtime shader support
 * [drawLiquidBloomStroke] falls back to its directional specular gradient.
 */
internal fun Modifier.glassFallbackEdge(shape: Shape, isDark: Boolean, alpha: Float): Modifier {
    if (alpha <= 0.001f) return this
    val edgeAlpha = alpha.coerceIn(0f, 1f)
    return drawWithContent {
        drawContent()
        drawLiquidBloomStroke(shape = shape, alpha = edgeAlpha, isDark = isDark)
    }
}
