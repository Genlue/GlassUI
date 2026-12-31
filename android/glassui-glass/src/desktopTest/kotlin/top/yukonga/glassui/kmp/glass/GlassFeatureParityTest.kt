// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipe
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.More
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalGlassClarity
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.symbol.toImageVector
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassFeatureParityTest {
    @Test
    fun tableSortsNumericallyAndSelectsOriginalRows() = runComposeUiTest {
        var selection by mutableStateOf(emptySet<Int>())
        setContent {
            DialogTestHost {
                GlassTable(
                    headers = listOf("Name", "Score"),
                    rows = listOf(
                        listOf("B", "10"),
                        listOf("A", "2"),
                        listOf("C", "100"),
                    ),
                    modifier = Modifier.width(420.dp),
                    sortable = true,
                    selectable = true,
                    selectedRowIndices = selection,
                    onSelectionChange = { selection = it },
                )
            }
        }
        waitForIdle()
        fun rowTop(label: String): Float = onNodeWithText(label).fetchSemanticsNode().boundsInRoot.top
        onNodeWithText("Score").performClick()
        waitForIdle()
        assertTrue(rowTop("A") < rowTop("B") && rowTop("B") < rowTop("C"), "Score ascending must be numeric 2, 10, 100")
        onNodeWithText("Score").performClick()
        waitForIdle()
        assertTrue(rowTop("C") < rowTop("B") && rowTop("B") < rowTop("A"), "Second tap must reverse the sort")
        onNodeWithText("B").performClick()
        waitForIdle()
        assertEquals(setOf(0), selection)
        onNodeWithText("A").performClick()
        waitForIdle()
        assertEquals(setOf(0, 1), selection)
        onNodeWithText("B").performClick()
        waitForIdle()
        assertEquals(setOf(1), selection)
    }

    @Test
    fun splitViewResizesSidebarWithinBounds() = runComposeUiTest {
        var sidebarWidth by mutableStateOf(220.dp)
        setContent {
            DialogTestHost {
                GlassSplitView(
                    backdrop = null,
                    sidebarVisible = true,
                    sidebarWidth = 220.dp,
                    layout = GlassSplitLayout(
                        minSidebarWidth = 160.dp,
                        maxSidebarWidth = 300.dp,
                    ),
                    inspectorVisible = false,
                    onSidebarWidthChange = { sidebarWidth = it },
                    sidebar = { Text("Sidebar") },
                    content = { Text("Main") },
                )
            }
        }
        waitForIdle()
        onNodeWithContentDescription("Resize sidebar").performTouchInput {
            swipe(start = center, end = center + Offset(60f, 0f), durationMillis = 200)
        }
        waitForIdle()
        assertTrue(sidebarWidth > 220.dp, "Drag right should grow the sidebar, got $sidebarWidth")
        assertTrue(sidebarWidth <= 300.dp)
        onNodeWithContentDescription("Resize sidebar").performTouchInput {
            swipe(start = center, end = center - Offset(400f, 0f), durationMillis = 200)
        }
        waitForIdle()
        assertEquals(160.dp, sidebarWidth)
    }

    @Test
    fun toolbarFoldsLeadingActionsIntoOverflowAndPinsTail() = runComposeUiTest {
        val icon = GlassIcons.Symbol.More.toImageVector()
        val actions = listOf("A", "B", "C", "D", "E").map { label ->
            GlassContextMenuItem(label = label, icon = icon, onClick = {})
        }
        setContent {
            DialogTestHost {
                Box(Modifier.width(170.dp)) {
                    GlassToolbarOverflowMenu(
                        items = emptyList(),
                        actions = actions,
                        pinnedTailCount = 1,
                    )
                }
            }
        }
        waitForIdle()
        onNodeWithContentDescription("E").assertExists()
        onNodeWithContentDescription("A").assertDoesNotExist()
        onNodeWithContentDescription("More").performClick()
        waitForIdle()
        onNodeWithText("A").assertExists()
        onNodeWithText("B").assertExists()
    }

    @Test
    fun colorPickerSupportsHexAndEyedropperPresetSampling() = runComposeUiTest {
        var color by mutableStateOf(Color(0xFF3482FF))
        setContent {
            DialogTestHost {
                Box(Modifier.width(340.dp)) {
                    GlassColorPicker(selectedColor = color, onColorSelected = { color = it })
                }
            }
        }
        waitForIdle()
        onNodeWithText("Color").performClick()
        waitForIdle()
        onNodeWithContentDescription("Hue").assertExists()
        onNodeWithContentDescription("Opacity").assertExists()
        onNodeWithContentDescription("Eyedropper").performClick()
        onNodeWithContentDescription("Presets #7C4DFF").performClick()
        waitForIdle()
        runOnIdle { assertColorNearRgb(Color(0xFF7C4DFF), color) }
        onNodeWithContentDescription("Hex color").performTextReplacement("#36D167")
        waitForIdle()
        runOnIdle { assertColorNearRgb(Color(0xFF36D167), color) }
    }

    @Test
    fun glassThemeProvidesAllAppearanceStatesAtRoot() = runComposeUiTest {
        var clarity = 0f
        var reduced = false
        var active = true
        setContent {
            GlassUITheme(clarity = 0.8f, reduceTransparency = true, appearsActive = false) {
                clarity = LocalGlassClarity.current
                reduced = LocalReduceTransparency.current
                active = LocalAppearsActive.current
            }
        }
        runOnIdle {
            assertEquals(0.8f, clarity, absoluteTolerance = 0.001f)
            assertTrue(reduced)
            assertFalse(active)
        }
    }

    private fun assertColorNearRgb(expected: Color, actual: Color) {
        assertTrue(abs(expected.red - actual.red) < 0.01f, "red ${expected.red} vs ${actual.red}")
        assertTrue(abs(expected.green - actual.green) < 0.01f, "green ${expected.green} vs ${actual.green}")
        assertTrue(abs(expected.blue - actual.blue) < 0.01f, "blue ${expected.blue} vs ${actual.blue}")
        assertTrue(abs(expected.alpha - actual.alpha) < 0.01f)
    }

    @Test
    fun glassScenePreventsSelfSamplingInPageAndSharesBackdropWithOverlay() = runComposeUiTest {
        var pageBackdrop: Backdrop? = null
        var overlayBackdrop: Backdrop? = null
        var containerBackdrop: Backdrop? = null
        setContent {
            GlassScene(
                modifier = Modifier.width(240.dp),
                pageContent = { pageBackdrop = LocalGlassSceneBackdrop.current },
                overlayContent = {
                    overlayBackdrop = LocalGlassSceneBackdrop.current
                    GlassEffectContainer(spacing = 8.dp) {
                        containerBackdrop = LocalGlassEffectContainer.current?.backdrop
                    }
                },
            )
        }
        runOnIdle {
            assertEquals(null, pageBackdrop)
            assertTrue(overlayBackdrop != null)
            assertTrue(overlayBackdrop === containerBackdrop)
        }
    }
}
