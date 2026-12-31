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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.BlurDefaults
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.blur.textureBlur
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * The scene actually visible behind a frosted top bar: the raw page backdrop **plus** the bar's
 * own blurred/tinted output composited on top of it.
 *
 * Provided by [GlassTopBlurBar] to its [GlassTopBlurBar] content. Floating capsules, buttons and
 * other glass chrome placed above the blur bar must sample this backdrop instead of the raw page
 * backdrop — otherwise the capsule refracts crisp, unblurred page content while visually sitting on
 * the frosted bar.
 */
val LocalGlassChromeBackdrop = compositionLocalOf<Backdrop?> { null }

/**
 * Clean uniform frosted top **blur bar** (replacing legacy pyramid/progressive blur).
 *
 * The blur bar is drawn **underneath** [content] so floating top capsules/buttons sit cleanly
 * **on top of** the bar (higher z-order), never underneath or blurred by it. The bar's rendered
 * output is composited with [backdrop] into [LocalGlassChromeBackdrop] so that chrome drawn inside
 * [content] samples the blurred bar rather than the raw page behind it.
 */
@Composable
fun GlassTopBlurBar(
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    blurRadius: Float = 20f,
    showDivider: Boolean = true,
    tintColor: Color = Color.Unspecified,
    content: @Composable BoxScope.() -> Unit,
) {
    val isDark = GlassTheme.colorScheme.background.luminance() < 0.5f
    val reduceTransparency = LocalReduceTransparency.current
    val baseTint = if (tintColor != Color.Unspecified) {
        tintColor
    } else if (isDark) {
        Color(0xFF000000).copy(alpha = if (reduceTransparency) 0.96f else 0.58f)
    } else {
        Color(0xFFF2F2F7).copy(alpha = if (reduceTransparency) 0.96f else 0.68f)
    }
    val hairline = LiquidGlassTokens.hairline(isDark)
    val blurActive = backdrop != null && !reduceTransparency

    // Composite the frosted bar (blur + veil + hairline) over the page backdrop so capsules inside
    // `content` can sample the scene they actually cover. Mirrors GlassTopAppBar's progressive band.
    var barCoordinates by remember { mutableStateOf<LayoutCoordinates?>(null) }
    val chromeBackdrop = if (blurActive) {
        rememberLayerBackdrop(
            onDrawUnderlay = {
                val coordinates = barCoordinates?.takeIf { it.isAttached } ?: return@rememberLayerBackdrop
                with(backdrop) { drawBackdrop(this@rememberLayerBackdrop, coordinates) }
            },
        )
    } else {
        null
    }

    Box(modifier = modifier.fillMaxWidth()) {
        // Layer 1 (underneath): uniform frosted blur bar + subtle translucent veil + bottom hairline
        Box(
            modifier = Modifier
                .matchParentSize()
                .then(
                    if (chromeBackdrop != null) {
                        Modifier
                            .onGloballyPositioned { barCoordinates = it }
                            .layerBackdrop(chromeBackdrop)
                    } else {
                        Modifier
                    },
                )
                .then(
                    if (blurActive) {
                        Modifier
                            .textureBlur(
                                backdrop = backdrop,
                                shape = RectangleShape,
                                blurRadius = blurRadius,
                                colors = BlurDefaults.blurColors(),
                            )
                            .background(baseTint)
                    } else {
                        Modifier.background(baseTint.copy(alpha = if (reduceTransparency) 0.98f else 0.88f))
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
        CompositionLocalProvider(LocalGlassChromeBackdrop provides (chromeBackdrop ?: backdrop)) {
            content()
        }
    }
}
