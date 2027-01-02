// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass.internal

import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.glass.GlassChromeDefaults
import top.yukonga.glassui.kmp.material.GlassShadow
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidSquircleShape

@Stable
internal data class GlassHeaderContext(
    val backdrop: Backdrop?,
    val buttonBackdrop: Backdrop?,
    val material: LiquidGlassEffect,
    val floating: Boolean,
    val alpha: Float,
    val materialProgress: State<Float>,
    val keepMaterial: Boolean,
    val size: Dp,
    val shape: LiquidSquircleShape,
    val fill: Color,
    val shadow: GlassShadow?,
    val onButtonBackdropConsumerChange: ((Int) -> Unit)? = null,
    /**
     * Minimum blur floor inherited by every [GlassIconButton] / chrome control inside this header,
     * so `clarity = 0` never drops the floating chrome to a razor-sharp unblurred lens.
     */
    val minBlurRadius: Dp = GlassChromeDefaults.MinLegibilityBlur,
)

internal val LocalGlassHeaderContext = compositionLocalOf<GlassHeaderContext?> { null }
