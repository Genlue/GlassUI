// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.v2.runComposeUiTest
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassSwiftUI27Round1Test {

    @Test
    fun pressScaleSwellsUpwardPerSwiftUI27() {
        assertTrue(GlassMotion.PRESS_SCALE_DEPTH > 0f, "Press scale depth must swell upward")
        assertTrue(GlassMotion.PRESS_SCALE_MAX > 1f, "Press scale ceiling must exceed 1.0")
        assertTrue(glassPressScale(120f, 3f) > 1f, "Pressed surface must scale UP (> 1.0)")
        assertTrue(glassPressScale(40f, 3f) <= GlassMotion.PRESS_SCALE_MAX, "Press scale must obey ceiling")
        assertEquals(1f, glassPressScale(0f, 3f))
    }

    @Test
    fun popoverDismissesOnOutsideTap() = runComposeUiTest {
        var visible by mutableStateOf(true)
        var dismissed = 0
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    GlassPopover(
                        visible = visible,
                        onDismissRequest = {
                            dismissed++
                            visible = false
                        },
                        backdrop = null,
                    ) {
                        Text("Popover body")
                    }
                }
            }
        }
        waitForIdle()
        onNodeWithText("Popover body").assertIsDisplayed()
        onNodeWithText("Popover body").performClick()
        waitForIdle()
        assertEquals(0, dismissed, "Tapping inside popover must not dismiss")
        onNodeWithContentDescription("Dismiss popover").performTouchInput { click(Offset(8f, 8f)) }
        waitForIdle()
        assertEquals(1, dismissed)
        assertFalse(visible)
    }

    @Test
    fun darkPreviewIslandOverridesLightRootPolarity() = runComposeUiTest {
        var rootDark = true
        var islandDark = false
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    rootDark = isGlassDarkTheme()
                    GlassUITheme(isDark = true) {
                        islandDark = isGlassDarkTheme()
                        GlassFormSection(title = "Dark Section") {
                            GlassLabeledContent(label = "Nested", value = "Value")
                        }
                    }
                }
            }
        }
        waitForIdle()
        assertFalse(rootDark)
        assertTrue(islandDark)
        onNodeWithText("Dark Section").assertIsDisplayed()
    }

    @Test
    fun checkboxAndRadioGroupToggleState() = runComposeUiTest {
        var checked by mutableStateOf(false)
        var selected by mutableIntStateOf(0)
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    Box(Modifier.fillMaxSize()) {
                        androidx.compose.foundation.layout.Column {
                            GlassCheckbox(
                                checked = checked,
                                onCheckedChange = { checked = it },
                                label = "Accept terms",
                            )
                            GlassRadioGroup(
                                options = listOf("Low", "Medium", "High"),
                                selectedIndex = selected,
                                onSelect = { selected = it },
                            )
                        }
                    }
                }
            }
        }
        waitForIdle()
        onNodeWithText("Accept terms").performClick()
        onNodeWithText("High").performClick()
        waitForIdle()
        assertTrue(checked)
        assertEquals(2, selected)
    }

    @Test
    fun toastStateAndSceneDeclarativeModifiersRenderInOrder() = runComposeUiTest {
        val toastState = GlassToastState()
        var alertVisible by mutableStateOf(true)
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    GlassScene(
                        modifier = Modifier
                            .fillMaxSize()
                            .glassAlert(
                                visible = alertVisible,
                                title = "Declarative Alert",
                                onConfirm = {
                                    toastState.show("Saved!", GlassToastKind.Success)
                                },
                                onDismissRequest = { alertVisible = false },
                            ),
                        toastState = toastState,
                        pageContent = { Text("Base Page") },
                    )
                }
            }
        }
        waitForIdle()
        onNodeWithText("Declarative Alert").assertIsDisplayed()
        onNodeWithText("OK").performClick()
        waitForIdle()
        assertFalse(alertVisible)
        onNodeWithText("Saved!").assertIsDisplayed()
    }
}
