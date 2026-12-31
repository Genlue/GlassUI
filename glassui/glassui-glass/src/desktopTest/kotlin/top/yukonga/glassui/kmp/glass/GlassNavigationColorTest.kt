// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Search
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.darkColorScheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlin.test.Test
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassNavigationColorTest {
    @Test
    fun lightNavigationUsesAccentIndependentIndicator() = assertAccentChanges(dark = false)

    @Test
    fun darkNavigationUsesAccentIndependentIndicator() = assertAccentChanges(dark = true)

    @Test
    fun explicitNavigationColoursSurviveRuntimeAccentChanges() = assertAccentChanges(dark = false, override = true)

    private fun assertAccentChanges(dark: Boolean, override: Boolean = false) = runComposeUiTest {
        val accent = mutableStateOf(Color.Red)
        val colours = if (dark) darkColorScheme() else lightColorScheme()
        setContent {
            DialogTestHost {
                GlassTheme(colors = colours.copy(primary = accent.value)) {
                    Box(Modifier.size(360.dp, 120.dp)) {
                        if (override) {
                            GlassNavigationBar(
                                items = listOf(
                                    GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Home"),
                                    GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "History"),
                                ),
                                selectedIndex = 0,
                                onSelect = {},
                                backdrop = null,
                                defaultWindowInsetsPadding = false,
                                shadow = null,
                                selectedColor = Color.Magenta,
                                indicatorColor = Color.Green,
                                indicatorPressedColor = Color.Blue,
                            )
                        } else {
                            GlassNavigationBar(
                                items = listOf(
                                    GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Home"),
                                    GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "History"),
                                ),
                                selectedIndex = 0,
                                onSelect = {},
                                backdrop = null,
                                defaultWindowInsetsPadding = false,
                                shadow = null,
                            )
                        }
                    }
                }
            }
        }
        fun assertAppearance(pressed: Boolean) {
            val fill = if (override) {
                if (pressed) Color.Blue else Color.Green
            } else {
                if (pressed) {
                    val tint = if (dark) Color.White else Color.Black
                    tint.copy(alpha = if (dark) 0.26f else 0.16f)
                } else {
                    LiquidGlassTokens.tabRestingPill(dark)
                }
            }
            val background = fill.compositeOver(colours.surfaceContainer)
            val expectedTint = (if (override) Color.Magenta else accent.value).compositeOver(background)
            val icon = onNodeWithContentDescription("Home").captureToImage().toPixelMap()
            val hasAccent = (0 until icon.height).any { y ->
                (0 until icon.width).any { x ->
                    val actual = icon[x, y]
                    abs(actual.red - expectedTint.red) < 0.02f &&
                        abs(actual.green - expectedTint.green) < 0.02f &&
                        abs(actual.blue - expectedTint.blue) < 0.02f
                }
            }
            if (!pressed) assertTrue(hasAccent, "Selected content must preserve the active accent colour (or explicit override)")
            val bounds = onNodeWithContentDescription("Home").fetchSemanticsNode().boundsInRoot
            val pixels = onRoot().captureToImage().toPixelMap()
            assertColorNear(
                background,
                pixels[(bounds.center.x + bounds.width * 0.25f).roundToInt(), with(density) { 12.dp.roundToPx() }],
            )
            onNodeWithContentDescription("Home").assertIsSelected()
        }
        assertAppearance(pressed = false)
        runOnIdle { accent.value = Color.Green }
        assertAppearance(pressed = false)
        onNodeWithContentDescription("Home").performTouchInput { down(center) }
        assertAppearance(pressed = true)
        onRoot().performTouchInput { up() }
    }
}
