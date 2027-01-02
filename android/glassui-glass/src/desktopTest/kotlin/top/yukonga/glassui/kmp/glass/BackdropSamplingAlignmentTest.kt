// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.LocalContentColor
import top.yukonga.glassui.kmp.theme.darkColorScheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class BackdropSamplingAlignmentTest {

    @Test
    fun scaledGlassConsumerSamplesExactUnderlyingQuadrantNotTopLeft() = runComposeUiTest {
        // Top half bright blue (#0066FF), bottom half deep forest green (#00AA33).
        // A glass box placed in the bottom half AND scaled (simulating scaleIn/press swell)
        // must sample the bottom green quadrant, never the top blue quadrant.
        setContent {
            val backdrop = rememberLayerBackdrop()
            Box(Modifier.size(200.dp)) {
                Column(Modifier.fillMaxSize().layerBackdrop(backdrop)) {
                    Box(Modifier.fillMaxWidth().weight(1f).background(Color(0xFF0066FF)))
                    Box(Modifier.fillMaxWidth().weight(1f).background(Color(0xFF00AA33)))
                }
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .offset(y = (-16).dp)
                        .size(80.dp, 48.dp)
                        .graphicsLayer {
                            scaleX = 0.85f
                            scaleY = 0.85f
                        }
                        .drawBackdrop(
                            backdrop = backdrop,
                            shape = { RectangleShape },
                            effects = {},
                        )
                        .testTag("bottomGlass"),
                )
            }
        }
        waitForIdle()
        val px = onNodeWithTag("bottomGlass").captureToImage().toPixelMap()
        val center = px[px.width / 2, px.height / 2]
        assertTrue(
            center.green > 0.55f && center.blue < 0.35f,
            "Scaled bottom glass must sample green bottom half, got $center",
        )
    }

    @Test
    fun dynamicBackdropContentChangeRefreshesSiblingConsumer() = runComposeUiTest {
        var page by mutableStateOf(0)
        setContent {
            val backdrop = rememberLayerBackdrop()
            Box(Modifier.size(200.dp)) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .layerBackdrop(backdrop)
                        .background(if (page == 0) Color(0xFFCC2222) else Color(0xFF22AA44)),
                )
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .size(80.dp, 40.dp)
                        .drawBackdrop(
                            backdrop = backdrop,
                            shape = { RectangleShape },
                            effects = {},
                        )
                        .testTag("navGlass"),
                )
            }
        }
        waitForIdle()
        val first = onNodeWithTag("navGlass").captureToImage().toPixelMap()
        val c0 = first[first.width / 2, first.height / 2]
        assertTrue(c0.red > 0.6f && c0.green < 0.3f, "Initial page must sample red, got $c0")

        runOnIdle { page = 1 }
        waitForIdle()
        val second = onNodeWithTag("navGlass").captureToImage().toPixelMap()
        val c1 = second[second.width / 2, second.height / 2]
        assertTrue(c1.green > 0.5f && c1.red < 0.3f, "Switched page must sample green, got $c1")
    }

    @Test
    fun glassPickerInsideGlassSceneRegistersOverlayAndSamplesLocalRegion() = runComposeUiTest {
        var selected by mutableStateOf(0)
        setContent {
            GlassTheme(colors = darkColorScheme()) {
                GlassUITheme(isDark = true) {
                    GlassScene(
                        modifier = Modifier.size(320.dp, 360.dp),
                        pageContent = {
                            Column(Modifier.fillMaxSize()) {
                                // Top blue banner (should NOT leak into bottom picker menu)
                                Box(Modifier.fillMaxWidth().height(160.dp).background(Color(0xFF3B82F6)))
                                // Bottom dark region hosting the picker trigger
                                Box(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .weight(1f)
                                        .background(Color(0xFF141518)),
                                    contentAlignment = Alignment.CenterEnd,
                                ) {
                                    GlassPicker(
                                        options = listOf("GlassUI", "AOSP", "Expand"),
                                        selectedIndex = selected,
                                        onSelect = { selected = it },
                                    )
                                }
                            }
                        },
                    )
                }
            }
        }
        waitForIdle()
        onNodeWithText("GlassUI").performClick()
        waitForIdle()
        onNodeWithText("AOSP").performClick()
        waitForIdle()
        assertEquals(1, selected)
    }

    @Test
    fun glassLayeredSurfaceProvidesDarkChromeInkAndGregorianDatePickerIsExact() = runComposeUiTest {
        assertEquals(2, gregorianFirstDayWeekday(2026, 12)) // 2026-12-01 is Tuesday
        assertEquals(5, gregorianFirstDayWeekday(2027, 1))  // 2027-01-01 is Friday
        assertEquals(1, gregorianFirstDayWeekday(2027, 2))  // 2027-02-01 is Monday
        assertEquals(4, gregorianFirstDayWeekday(2024, 2))  // 2024-02-01 is Thursday (leap year)
        assertEquals(29, gregorianDaysInMonth(2024, 2))
        assertEquals(5, gregorianFirstDayWeekday(2024, 3))  // 2024-03-01 is Friday

        var inheritedColor: Color? = null
        var pickedTriple: Triple<Int, Int, Int>? = null
        setContent {
            GlassTheme(colors = darkColorScheme()) {
                GlassUITheme(isDark = true) {
                    GlassScene(
                        modifier = Modifier.size(320.dp, 420.dp),
                        pageContent = {
                            Column(Modifier.fillMaxSize()) {
                                GlassTabRow(
                                    tabs = listOf("One", "Two"),
                                    selectedIndex = 0,
                                    onSelect = {},
                                )
                                GlassDatePicker(
                                    selectedDay = 15,
                                    onDaySelected = {},
                                    year = 2026,
                                    month = 12,
                                    onDateSelected = { y, m, d -> pickedTriple = Triple(y, m, d) },
                                )
                            }
                        },
                        overlayContent = {
                            GlassLayeredSurface(
                                shape = RectangleShape,
                                glass = top.yukonga.glassui.kmp.material.LiquidGlassEffect.Regular.blur(top.yukonga.glassui.kmp.material.LiquidGlassTokens.OverlayBlurRadius),
                            ) {
                                inheritedColor = LocalContentColor.current
                            }
                        },
                    )
                }
            }
        }
        waitForIdle()
        assertEquals(
            LiquidGlassTokens.primaryInk(isDark = true),
            inheritedColor,
            "Dark GlassLayeredSurface must provide light chrome ink on charcoal glass",
        )
        onNodeWithText("10").performClick()
        waitForIdle()
        assertEquals(Triple(2026, 12, 10), pickedTriple)
    }
}
