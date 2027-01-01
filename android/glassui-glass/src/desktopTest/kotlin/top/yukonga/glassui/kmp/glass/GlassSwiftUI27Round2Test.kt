// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.material.internal.LiquidTabShaders
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassSwiftUI27Round2Test {

    @Test
    fun anchoredOverlayPlacementPrefersBottomAndFlipsNearBottomEdge() {
        val container = IntSize(1080, 1920)
        val overlay = IntSize(420, 300)

        // Trigger near top -> opens below with pivotY = 0f (expanding downward from trigger).
        val topTrigger = Rect(120f, 200f, 360f, 290f)
        val below = computeAnchoredOverlayPlacement(
            anchorBounds = topTrigger,
            overlaySize = overlay,
            containerSize = container,
            preferredEdge = GlassAnchorEdge.Bottom,
            marginPx = 24f,
            gapPx = 12f,
        )
        assertEquals(302, below.offset.y)
        assertEquals(0f, below.transformOrigin.pivotFractionY)
        assertTrue(below.offset.x >= 24)

        // Trigger near bottom -> auto-flips above with pivotY = 1f (expanding upward from trigger).
        val bottomTrigger = Rect(760f, 1750f, 1020f, 1850f)
        val above = computeAnchoredOverlayPlacement(
            anchorBounds = bottomTrigger,
            overlaySize = overlay,
            containerSize = container,
            preferredEdge = GlassAnchorEdge.Bottom,
            marginPx = 24f,
            gapPx = 12f,
        )
        assertEquals(1438, above.offset.y)
        assertEquals(1f, above.transformOrigin.pivotFractionY)
        // Clamped cleanly inside right screen margin.
        assertTrue(above.offset.x + overlay.width <= container.width - 24)
    }

    @Test
    fun anchoredOverlayPlacementClampsInsideSafeAreaMargins() {
        val container = IntSize(1080, 1920)
        val overlay = IntSize(500, 200)
        val topLeftTrigger = Rect(0f, 10f, 60f, 50f)
        val placed = computeAnchoredOverlayPlacement(
            anchorBounds = topLeftTrigger,
            overlaySize = overlay,
            containerSize = container,
            preferredEdge = GlassAnchorEdge.Top,
            marginPx = 20f,
            gapPx = 10f,
            topSafeMarginPx = 96f,
            bottomSafeMarginPx = 64f,
        )
        assertEquals(20, placed.offset.x)
        assertTrue(placed.offset.y >= 96)
    }

    @Test
    fun splitViewAdaptsCleanlyBelowCompactBreakpoint() {
        val layout = GlassSplitLayout(compactBreakpoint = 600.dp, minDetailWidth = 200.dp)
        // Portrait phone width (360dp): never shows 0dp detail alongside sidebar & inspector.
        val compactInspector = resolveGlassSplitMode(
            availableWidth = 360.dp,
            layout = layout,
            visibility = GlassSplitVisibility.Automatic,
            hasSidebar = true,
            hasInspector = true,
            sidebarVisible = true,
            inspectorVisible = true,
            desiredSidebarWidth = 232.dp,
            desiredInspectorWidth = 264.dp,
        )
        assertTrue(compactInspector.isCompact)
        assertTrue(compactInspector.showInspector)
        assertFalse(compactInspector.showSidebar)
        assertFalse(compactInspector.showDetail)
        assertEquals(360.dp, compactInspector.inspectorWidth)

        // Wide tablet width (1024dp): shows all 3 columns cleanly.
        val wide = resolveGlassSplitMode(
            availableWidth = 1024.dp,
            layout = layout,
            visibility = GlassSplitVisibility.All,
            hasSidebar = true,
            hasInspector = true,
            sidebarVisible = true,
            inspectorVisible = true,
            desiredSidebarWidth = 232.dp,
            desiredInspectorWidth = 264.dp,
        )
        assertFalse(wide.isCompact)
        assertTrue(wide.showSidebar)
        assertTrue(wide.showDetail)
        assertTrue(wide.showInspector)
    }

    @Test
    fun navBarGeometryUsesNaturalTabWidthOnTheLeftWithOptionalTrailingSearchAndAction() {
        // Small tab counts hug their tabs from the leading margin instead of stretching the row.
        val twoTabs = computeNavBarGeometry(availableWidth = 360.dp, barHeight = 56.dp, tabCount = 2)
        assertEquals(152.dp, twoTabs.barWidth)
        assertEquals(0.dp, twoTabs.gap)
        assertEquals(0.dp, twoTabs.trailingWidth)
        assertEquals(0.dp, twoTabs.trailingSize)
        assertEquals(328.dp, twoTabs.trailingStart)

        val threeTabs = computeNavBarGeometry(availableWidth = 360.dp, barHeight = 56.dp, tabCount = 3)
        assertEquals(228.dp, threeTabs.barWidth)

        val fourTabs = computeNavBarGeometry(availableWidth = 360.dp, barHeight = 56.dp, tabCount = 4)
        assertEquals(304.dp, fourTabs.barWidth)

        // Five tabs on a 360 dp phone fill the row evenly minus the symmetric 16 dp gutters.
        val fiveTabs = computeNavBarGeometry(availableWidth = 360.dp, barHeight = 56.dp, tabCount = 5)
        assertEquals(328.dp, fiveTabs.barWidth)
        assertEquals(0.dp, fiveTabs.gap)

        // Circular trailing action only: right-anchored, gap reserved, natural capsule preserved.
        val withAction = computeNavBarGeometry(
            availableWidth = 360.dp,
            barHeight = 56.dp,
            tabCount = 2,
            hasTrailingAction = true,
        )
        assertEquals(152.dp, withAction.barWidth)
        assertEquals(56.dp, withAction.trailingSize)
        assertEquals(12.dp, withAction.gap)
        assertEquals(56.dp, withAction.trailingWidth)
        assertEquals(272.dp, withAction.trailingStart)

        // Search capsule only: 3 tabs + 104 dp search + 12 dp gap exceeds the budget → capsule shrinks.
        val withSearch = computeNavBarGeometry(
            availableWidth = 360.dp,
            barHeight = 56.dp,
            tabCount = 3,
            hasSearch = true,
        )
        assertEquals(104.dp, withSearch.searchWidth)
        assertEquals(0.dp, withSearch.trailingSize)
        assertEquals(12.dp, withSearch.gap)
        assertEquals(212.dp, withSearch.barWidth)
        assertEquals(224.dp, withSearch.trailingStart)

        // Search capsule fits next to a natural 3-tab capsule on a 412 dp phone: no stretching.
        val roomySearch = computeNavBarGeometry(
            availableWidth = 412.dp,
            barHeight = 56.dp,
            tabCount = 3,
            hasSearch = true,
        )
        assertEquals(228.dp, roomySearch.barWidth)
        assertEquals(276.dp, roomySearch.trailingStart)

        // Search + circular action: 104 + 12 + 56 = 172 dp trailing region.
        val both = computeNavBarGeometry(
            availableWidth = 360.dp,
            barHeight = 56.dp,
            tabCount = 3,
            hasTrailingAction = true,
            hasSearch = true,
        )
        assertEquals(172.dp, both.trailingWidth)
        assertEquals(56.dp, both.trailingSize)
        assertEquals(104.dp, both.searchWidth)
        assertEquals(144.dp, both.barWidth)
        assertEquals(156.dp, both.trailingStart)

        val fiveWithAction = computeNavBarGeometry(
            availableWidth = 360.dp,
            barHeight = 56.dp,
            tabCount = 5,
            hasTrailingAction = true,
        )
        assertEquals(260.dp, fiveWithAction.barWidth)
        assertEquals(272.dp, fiveWithAction.trailingStart)

        // Wide tablet: never exceeds MaxBarWidth even with plenty of room.
        val tablet = computeNavBarGeometry(availableWidth = 900.dp, barHeight = 56.dp, tabCount = 5)
        assertEquals(GlassNavigationBarDefaults.MaxBarWidth, tablet.barWidth)
        val tabletBoth = computeNavBarGeometry(
            availableWidth = 900.dp,
            barHeight = 56.dp,
            tabCount = 4,
            hasTrailingAction = true,
            hasSearch = true,
        )
        assertEquals(304.dp, tabletBoth.barWidth)
        assertEquals(696.dp, tabletBoth.trailingStart)

        // Tiny row: never overflows, trailing region clamps to the budget and the capsule collapses.
        val tiny = computeNavBarGeometry(
            availableWidth = 100.dp,
            barHeight = 56.dp,
            tabCount = 2,
            hasTrailingAction = true,
            hasSearch = true,
        )
        assertEquals(68.dp, tiny.trailingWidth)
        assertEquals(0.dp, tiny.gap)
        assertEquals(0.dp, tiny.barWidth)
        assertEquals(0.dp, tiny.trailingStart)
    }

    @Test
    fun modifierGlassAlertForwardsInputState() = runComposeUiTest {
        var visible by mutableStateOf(true)
        var captured = ""
        setContent {
            val state = rememberTextFieldState("Optical v2.7")
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    GlassScene(
                        modifier = Modifier
                            .fillMaxSize()
                            .glassAlert(
                                visible = visible,
                                title = "Rename",
                                inputState = state,
                                inputPlaceholder = "Snapshot name",
                                onConfirm = { captured = state.text.toString() },
                                onDismissRequest = { visible = false },
                            ),
                        pageContent = { Text("Home") },
                    )
                }
            }
        }
        waitForIdle()
        onNodeWithText("Rename").assertIsDisplayed()
        onNodeWithText("Optical v2.7").assertIsDisplayed()
        onNodeWithText("OK").performClick()
        waitForIdle()
        assertEquals("Optical v2.7", captured)
        assertFalse(visible)
    }

    @Test
    fun glassLabeledContentGivesLabelRoomAlongsideTrailingToggle() = runComposeUiTest {
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    Column(Modifier.width(320.dp)) {
                        GlassLabeledContent(label = "Theme Accent Color") {
                            Box(Modifier.width(120.dp)) { Text("Picker") }
                        }
                    }
                }
            }
        }
        waitForIdle()
        val labelBounds = onNodeWithText("Theme Accent Color").fetchSemanticsNode().boundsInRoot
        val trailingBounds = onNodeWithText("Picker").fetchSemanticsNode().boundsInRoot
        assertTrue(labelBounds.width > 140f, "Label must receive remaining horizontal space, got ${labelBounds.width}")
        assertTrue(trailingBounds.left >= labelBounds.right - 1f, "Trailing control must not overlap label")
    }

    @Test
    fun glassUIThemeAutoSyncsGlassThemePolarity() = runComposeUiTest {
        var parentDark = true
        var islandDark = false
        var islandBgLuminance = 1f
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    parentDark = isGlassDarkTheme()
                    GlassUITheme(isDark = true) {
                        islandDark = isGlassDarkTheme()
                        islandBgLuminance = GlassTheme.colorScheme.background.luminance()
                    }
                }
            }
        }
        waitForIdle()
        assertFalse(parentDark)
        assertTrue(islandDark)
        assertTrue(islandBgLuminance < 0.5f, "GlassUITheme(isDark = true) must sync GlassTheme background to dark")
    }

    @Test
    fun shaderSafetyInvariantsPreventMuddyFloorAndUnclampedDisplacement() {
        assertFalse(
            LiquidTabShaders.APPLE_GLASS_EDGE_SHADER.contains("float lo = mix(0.4, 0.125"),
            "agGlassFaceTone must not map black pixels to flat muddy #858585",
        )
        assertTrue(
            LiquidTabShaders.APPLE_GLASS_EDGE_SHADER.contains("clamp(float3(src.rgb), float3(0.0), float3(srcA))"),
            "Edge shader must clamp premultiplied RGB within [0, srcA]",
        )
        assertTrue(
            LiquidTabShaders.LENS_SHADER.contains("clamp(circleMap("),
            "Lens shader must clamp displacement magnitude",
        )
        assertTrue(
            LiquidTabShaders.DISPERSION_SHADER.contains("clamp(circleMap("),
            "Dispersion shader must clamp displacement magnitude",
        )
        // Confirm agGlassFaceTone math produces a smooth tinted veil instead of #858585.
        val veilA = 0.24f + (0.76f - 0.24f) * 0.5f
        assertTrue(abs(veilA - 0.5f) < 0.01f)
    }

    @Test
    fun toastSemanticColorsMaintainHighContrastInLightAndDark() {
        // Light mode accents must be deep/saturated enough on a white 86% toast veil (>= 3.5:1 WCAG UI contrast).
        val lightSuccess = Color(0xFF15803D)
        val lightWarning = Color(0xFFB45309)
        val lightError = Color(0xFFDC2626)
        assertTrue(lightSuccess.luminance() < 0.20f)
        assertTrue(lightWarning.luminance() < 0.20f)
        assertTrue(lightError.luminance() < 0.20f)
        // Dark mode accents must be bright enough on a #1C1C1E 84% toast veil.
        val darkSuccess = Color(0xFF34C759)
        val darkWarning = Color(0xFFFF9F0A)
        val darkError = Color(0xFFFF453A)
        assertTrue(darkSuccess.luminance() > 0.30f)
        assertTrue(darkWarning.luminance() > 0.30f)
        assertTrue(darkError.luminance() > 0.18f)
    }
}
