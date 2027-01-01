// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.frostedBackdropBlur
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LocalReduceTransparency

/**
 * The scene actually visible behind a frosted top bar: the bar's own blurred/tinted output.
 *
 * Provided by [GlassTopBlurBar] to its content. Floating capsules, buttons and other glass chrome
 * placed above the blur bar sample this backdrop instead of the raw page backdrop — otherwise
 * capsules refract crisp, unblurred page content while visually sitting on the frosted bar.
 */
val LocalGlassChromeBackdrop = compositionLocalOf<Backdrop?> { null }

/**
 * Clean uniform frosted top **blur bar** aligned with SwiftUI 27 `.scrollEdgeEffectStyle`.
 *
 * Drawn **underneath** [content] so floating top capsules/buttons sit cleanly **on top of** the
 * bar (higher z-order), never underneath or blurred by it. Its blurred + tinted output is recorded
 * into [LocalGlassChromeBackdrop] so chrome inside [content] samples the frosted surface directly.
 */
@Composable
fun GlassTopBlurBar(
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassSceneBackdrop.current,
    blurRadius: Float = 36f,
    showDivider: Boolean = true,
    tintColor: Color = Color.Unspecified,
    content: @Composable BoxScope.() -> Unit,
) {
    val isDark = isGlassDarkTheme()
    val reduceTransparency = LocalReduceTransparency.current
    val baseTint = if (tintColor != Color.Unspecified) {
        tintColor
    } else if (isDark) {
        LiquidGlassTokens.DarkPageBg.copy(alpha = if (reduceTransparency) 1f else 0.72f)
    } else {
        LiquidGlassTokens.LightPageBg.copy(alpha = if (reduceTransparency) 1f else 0.74f)
    }
    val hairline = LiquidGlassTokens.hairline(isDark)
    val blurActive = backdrop != null && !reduceTransparency
    val chromeBackdrop = if (blurActive) rememberLayerBackdrop() else null

    Box(modifier = modifier.fillMaxWidth()) {
        // Layer 1 (underneath): full-resolution frosted blur + balanced translucent veil + hairline
        Box(
            modifier = Modifier
                .matchParentSize()
                .clipToBounds()
                .then(
                    if (chromeBackdrop != null) {
                        Modifier.layerBackdrop(chromeBackdrop)
                    } else {
                        Modifier
                    },
                )
                .then(
                    if (blurActive) {
                        Modifier
                            .frostedBackdropBlur(
                                backdrop = backdrop,
                                shape = RectangleShape,
                                blurRadius = blurRadius,
                            )
                            .background(baseTint)
                    } else {
                        Modifier.background(baseTint.copy(alpha = if (reduceTransparency) 1f else 0.88f))
                    },
                )
                .then(
                    if (showDivider) {
                        Modifier.drawBehind {
                            val stroke = 0.6.dp.toPx()
                            drawLine(
                                color = hairline,
                                start = Offset(0f, size.height - stroke * 0.5f),
                                end = Offset(size.width, size.height - stroke * 0.5f),
                                strokeWidth = stroke,
                            )
                        }
                    } else {
                        Modifier
                    },
                ),
        )
        // Layer 2 (on top): floating capsules / buttons / titles stay crisp above the blur bar
        CompositionLocalProvider(
            LocalGlassChromeBackdrop provides (chromeBackdrop ?: backdrop),
            LocalGlassEffectContainer provides GlassEffectContainerState(chromeBackdrop ?: backdrop, 12.dp),
        ) {
            content()
        }
    }
}
