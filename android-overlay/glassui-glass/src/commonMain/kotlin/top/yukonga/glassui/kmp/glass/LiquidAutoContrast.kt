// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@file:OptIn(InternalGraphicsResourceApi::class)

package top.yukonga.glassui.kmp.glass

import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.luminance
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.BackdropEffectScope
import top.yukonga.glassui.kmp.blur.backdropInputTextureSize
import top.yukonga.glassui.kmp.blur.backdropTextureOrigin
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.runtimeShaderEffect
import top.yukonga.glassui.kmp.material.internal.InternalGraphicsResourceApi
import top.yukonga.glassui.kmp.material.internal.LiquidTabShaders
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported

/**
 * Applies GPU per-element theme-aware automatic contrast inversion to non-accent foreground
 * content (text glyphs and monochrome icons) placed inside a liquid glass surface.
 *
 * - In **Light Mode** (white glass veil): prefers dark ink, flipping to crisp white only over
 *   genuinely dark elements (`L_linear < 0.14`).
 * - In **Dark Mode** (dark smoke veil): strongly prefers crisp white ink, flipping to dark ink
 *   only under extreme bright glare (`L_linear > 0.36`).
 *
 * Callers should render child glyphs/icons with full-opacity `Color.White` when [enabled] is
 * `true` so their alpha channel cleanly defines the `BlendMode.DstIn` mask. Accent-colored /
 * selected elements should keep [enabled] = `false`.
 */
fun Modifier.liquidAutoContrastContent(
    backdrop: Backdrop?,
    glassTint: Color,
    enabled: Boolean = true,
    alpha: Float = 0.92f,
    isDarkTheme: Boolean = glassTint.luminance() < 0.5f,
    perPixel: Boolean = false,
): Modifier = if (!enabled || backdrop == null || !isRuntimeShaderSupported()) {
    this
} else {
    this.drawBackdrop(
        backdrop = backdrop,
        shape = { RectangleShape },
        effects = {
            liquidAutoContrastEffect(
                glassTint = glassTint,
                contrastAlpha = alpha,
                isDarkTheme = isDarkTheme,
                perPixel = perPixel,
            )
        },
        contentBlendMode = BlendMode.DstIn,
        enabled = true,
    )
}

internal fun BackdropEffectScope.liquidAutoContrastEffect(
    glassTint: Color,
    contrastAlpha: Float = 0.92f,
    isDarkTheme: Boolean = glassTint.luminance() < 0.5f,
    perPixel: Boolean = false,
) {
    if (!isRuntimeShaderSupported() || size.width <= 0f || size.height <= 0f) return
    downscaleFactor = 1f
    val origin = backdropTextureOrigin
    val texSize = backdropInputTextureSize
    val maxW = (texSize.width - 0.5f).coerceAtLeast(0.5f)
    val maxH = (texSize.height - 0.5f).coerceAtLeast(0.5f)
    runtimeShaderEffect(
        key = LiquidTabShaders.AUTO_CONTRAST_SHADER_KEY,
        shaderString = LiquidTabShaders.AUTO_CONTRAST_SHADER,
        uniformShaderName = "content",
    ) {
        setFloatUniform("sampleOrigin", origin.x, origin.y)
        setFloatUniform("sampleSize", size.width, size.height)
        setFloatUniform("texMax", maxW, maxH)
        setFloatUniform("glassTint", glassTint.red, glassTint.green, glassTint.blue, glassTint.alpha)
        setFloatUniform("contrastAlpha", contrastAlpha.coerceIn(0f, 1f))
        setFloatUniform("isDarkMode", if (isDarkTheme) 1f else 0f)
        setFloatUniform("perPixel", if (perPixel) 1f else 0f)
    }
}
