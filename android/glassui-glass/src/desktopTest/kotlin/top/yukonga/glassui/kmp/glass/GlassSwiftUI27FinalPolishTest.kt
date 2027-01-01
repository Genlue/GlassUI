// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.glass.internal.LocalGlassHeaderContext
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Search
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertSame
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassSwiftUI27FinalPolishTest {

    @Test
    fun togglingDarkAndAccentKeepsChildStateAndUpdatesThemeInPlace() = runComposeUiTest {
        val dark = mutableStateOf(false)
        var remembered: Any? = null
        var creations = 0
        var isDarkObserved = false
        var backgroundLuminance = 1f
        var primary = Color.Unspecified
        val accent = Color(0xFF34C759)
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = dark.value, accent = accent) {
                    val holder = remember {
                        creations++
                        Any()
                    }
                    remembered = holder
                    isDarkObserved = isGlassDarkTheme()
                    backgroundLuminance = GlassTheme.colorScheme.background.luminance()
                    primary = GlassTheme.colorScheme.primary
                    Text("Stable child")
                }
            }
        }
        waitForIdle()
        val firstHolder = remembered
        assertEquals(1, creations)
        assertFalse(isDarkObserved)
        assertEquals(accent, primary)

        runOnIdle { dark.value = true }
        waitForIdle()
        assertEquals(1, creations, "Toggling isDark must not recreate child remember state")
        assertSame(firstHolder, remembered)
        assertTrue(isDarkObserved)
        assertTrue(backgroundLuminance < 0.5f, "Dark island must flip GlassTheme background")
        assertEquals(accent, primary, "Accent must survive dark-mode flips")

        runOnIdle { dark.value = false }
        waitForIdle()
        assertEquals(1, creations)
        assertSame(firstHolder, remembered)
        assertFalse(isDarkObserved)
        assertEquals(accent, primary)
    }

    @Test
    fun modalRoleUsesStrongFrostedBlurAndVeilFloors() {
        val modal = GlassSurfaceRole.Modal
        assertTrue(modal.blurMinDp >= 16f, "Modal clarity=0 blur floor must stay frosted: ${modal.blurMinDp}")
        assertTrue(modal.blurMaxDp >= 30f, "Modal clarity=1 blur must stay heavy: ${modal.blurMaxDp}")
        assertTrue(modal.tintMinLight >= 0.76f, "Light modal veil floor too weak: ${modal.tintMinLight}")
        assertTrue(modal.tintMinDark >= 0.60f, "Dark modal veil floor too weak: ${modal.tintMinDark}")
        assertTrue(modal.tintMaxLight >= 0.95f && modal.tintMaxDark >= 0.80f)
        val lightScrim = LiquidGlassTokens.modalScrim(isDark = false)
        val darkScrim = LiquidGlassTokens.modalScrim(isDark = true)
        assertTrue(lightScrim.alpha >= 0.26f, "Light modal scrim too weak: ${lightScrim.alpha}")
        assertTrue(darkScrim.alpha >= 0.48f, "Dark modal scrim too weak: ${darkScrim.alpha}")
        assertTrue(
            modal.resolve(clarity = 0f, isDark = true).tintAlpha >= 0.60f,
            "Dark modal clarity=0 must keep legible charcoal frost",
        )
    }

    @Test
    fun largeSheetLeavesComfortableTopScrimOnShortScreens() = runComposeUiTest {
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    Box(Modifier.size(360.dp, 640.dp).testTag("sheet-host")) {
                        GlassSheet(
                            visible = true,
                            onDismissRequest = {},
                            title = "Editor",
                            detent = GlassSheetDetent.Large,
                            backdrop = null,
                        ) {
                            Text("Content")
                        }
                    }
                }
            }
        }
        waitForIdle()
        val grabber = onNodeWithContentDescription("Toggle sheet size").fetchSemanticsNode().boundsInRoot
        assertTrue(
            grabber.top >= with(density) { 80.dp.toPx() },
            "Large sheet must leave a tappable top scrim strip (grabber top=${grabber.top}px)",
        )
        onNodeWithText("Editor").assertIsDisplayed()
    }

    @Test
    fun navigationBarTrailingActionInheritsMinLegibilityBlurFloor() = runComposeUiTest {
        var trailingFloor: androidx.compose.ui.unit.Dp? = null
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    Box(Modifier.size(360.dp, 120.dp)) {
                        GlassNavigationBar(
                            items = listOf(
                                GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Home"),
                                GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Docs"),
                            ),
                            selectedIndex = 0,
                            onSelect = {},
                            backdrop = null,
                            defaultWindowInsetsPadding = false,
                            trailingAction = {
                                trailingFloor = LocalGlassHeaderContext.current?.minBlurRadius
                                Text("+")
                            },
                        )
                    }
                }
            }
        }
        waitForIdle()
        assertEquals(GlassChromeDefaults.MinLegibilityBlur, GlassNavigationBarDefaults.MinLegibilityBlur)
        assertEquals(GlassNavigationBarDefaults.MinLegibilityBlur, trailingFloor)
        assertTrue((trailingFloor?.value ?: 0f) >= 4f, "Trailing action must inherit the 4dp blur floor")
    }

    @Test
    fun compactPopoverWrapsContentInsteadOfForcingMinimumWidth() = runComposeUiTest {
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    Box(Modifier.fillMaxSize()) {
                        GlassPopover(
                            visible = true,
                            onDismissRequest = {},
                            backdrop = null,
                        ) {
                            Text("Hi")
                        }
                    }
                }
            }
        }
        waitForIdle()
        val clickableWidths = onAllNodes(hasClickAction())
            .fetchSemanticsNodes()
            .map { it.boundsInRoot.width }
            .filter { it > 0f }
        val surfaceWidth = clickableWidths.minOrNull()
        assertTrue(surfaceWidth != null, "Popover content node must exist")
        assertTrue(
            surfaceWidth < with(density) { 150.dp.toPx() },
            "Compact popover must wrap its content instead of forcing a 180dp minimum (width=$surfaceWidth)",
        )
        onNodeWithText("Hi").assertIsDisplayed()
    }

    @Test
    fun toastShowAcceptsTrailingLambdaAsOnAction() {
        val state = GlassToastState()
        var actionInvoked = 0
        state.show("Export queued", actionLabel = "Undo") { actionInvoked++ }
        val toast = state.currentToast
        assertEquals("Export queued", toast?.message)
        assertEquals("Undo", toast?.actionLabel)
        assertEquals(3_000L, toast?.durationMillis)
        toast?.onAction?.invoke()
        assertEquals(1, actionInvoked)

        state.show("Short lived", GlassToastKind.Warning, durationMillis = 1_500L)
        assertEquals(1_500L, state.currentToast?.durationMillis)
    }

    @Test
    fun glassTextFieldUsesSwiftUIPlaceholderParameter() = runComposeUiTest {
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    GlassTextField(
                        state = rememberTextFieldState(),
                        placeholder = "Document title",
                    )
                }
            }
        }
        waitForIdle()
        onNodeWithText("Document title").assertIsDisplayed()
    }

    @Test
    fun gaugeValueFormatterAvoidsDuplicateLabelText() = runComposeUiTest {
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    Column(Modifier.size(360.dp, 400.dp)) {
                        GlassGauge(
                            value = 88f,
                            label = "88%",
                            valueFormatter = { "${it.toInt()}%" },
                        )
                        GlassGauge(
                            value = 42f,
                            label = "Progress",
                            valueFormatter = { "${it.toInt()}%" },
                        )
                    }
                }
            }
        }
        waitForIdle()
        assertEquals(
            1,
            onAllNodesWithText("88%").fetchSemanticsNodes().size,
            "Label equal to formatted value must not render a duplicate caption",
        )
        onNodeWithText("42%").assertIsDisplayed()
        onNodeWithText("Progress").assertIsDisplayed()
    }
}
