// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.RenderEffect

/**
 * LiquidTab's crisp native Gaussian pyramid top veil (`ManagerGradientTopBar.kt`).
 *
 * Descending radii `[32, 18, 8, 2, 0] dp` blended as a smoothstep partition of unity with
 * `BlendMode.PLUS` and `MIRROR` edges — keeping scrolling content crisp at the clear end while
 * smoothly blurring behind the floating top bar. Bottom progressive blur remains globally disabled.
 */
@Composable
internal expect fun rememberLiquidTopBlurPyramid(
    enabled: Boolean,
    veilHeightPx: Float,
    density: Float,
): RenderEffect?
