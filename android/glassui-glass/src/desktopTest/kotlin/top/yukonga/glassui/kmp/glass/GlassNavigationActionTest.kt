// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.InternalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalPlatformWindowInsets
import androidx.compose.ui.platform.PlatformInsets
import androidx.compose.ui.platform.PlatformWindowInsets
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.FloatingNavigationBar
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.NavigationBar
import top.yukonga.glassui.kmp.basic.NavigationBarDisplayMode
import top.yukonga.glassui.kmp.basic.NavigationBarItem
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Search
import top.yukonga.glassui.kmp.symbol.toImageVector
import kotlin.math.roundToInt
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassNavigationActionTest {

    @Test
    fun compactCapsuleKeepsNaturalWidthWhenTrailingActionToggles() = runComposeUiTest {
        val showSearch = mutableStateOf(true)
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                Box(Modifier.size(410.dp, 150.dp)) {
                    Box(Modifier.fillMaxSize().layerBackdrop(backdrop).background(Color.White))
                    GlassNavigationBar(
                        items = listOf(
                            GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Home"),
                            GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Gallery"),
                        ),
                        selectedIndex = 0,
                        onSelect = {},
                        backdrop = backdrop,
                        defaultWindowInsetsPadding = false,
                        trailingAction = if (showSearch.value) {
                            {
                                GlassIconButton(
                                    onClick = {},
                                    backdrop = backdrop,
                                    size = GlassNavigationBarDefaults.Height,
                                ) { Icon(GlassIcons.Symbol.Search.toImageVector(), contentDescription = "Search") }
                            }
                        } else {
                            null
                        },
                    )
                }
            }
        }
        fun barBounds() = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.SelectableGroup))
            .fetchSemanticsNode().boundsInRoot

        waitForIdle()
        val initial = barBounds()
        val naturalWidth = with(density) { (GlassNavigationBarDefaults.TabWidth * 2).toPx() }
        val margin = with(density) { GlassNavigationBarDefaults.HorizontalMargin.toPx() }
        val sceneWidth = with(density) { 410.dp.toPx() }
        assertEquals(naturalWidth, initial.width, 1f, "Two tabs must hug their natural width")
        assertEquals(margin, initial.left, 1f, "With a trailing action the capsule defaults to start/left alignment")

        runOnIdle { showSearch.value = false }
        waitForIdle()
        val after = barBounds()
        assertEquals(initial.width, after.width, 1f, "Removing a trailing action must not stretch the capsule")
        assertEquals(sceneWidth / 2f, after.center.x, 1f, "Without trailing chrome the capsule defaults to centered alignment")
    }

    @Test
    fun actionRemovalAnimatesReservedWidthAndCanReverse() = runComposeUiTest {
        val showAction = mutableStateOf(true)
        setContent {
            GlassNavigationBarLayout(
                modifier = Modifier.width(360.dp),
                trailingAction = if (showAction.value) {
                    { Box(Modifier.size(54.dp).testTag("animated-action")) }
                } else {
                    null
                },
            ) {
                Box(Modifier.size(360.dp, 54.dp).testTag("animated-capsule"))
            }
        }
        fun capsuleWidth() = onNodeWithTag("animated-capsule").fetchSemanticsNode().boundsInRoot.width
        val initial = capsuleWidth()
        mainClock.autoAdvance = false
        runOnIdle { showAction.value = false }
        mainClock.advanceTimeByFrame()
        mainClock.advanceTimeBy(80)
        val middle = capsuleWidth()
        assertTrue(middle > initial, "The capsule must expand during action exit")
        onNodeWithTag("animated-action").assertDoesNotExist()
        runOnIdle { showAction.value = true }
        mainClock.advanceTimeBy(1500)
        assertEquals(initial, capsuleWidth(), 1f)
        runOnIdle { showAction.value = false }
        mainClock.advanceTimeBy(1500)
        assertTrue(capsuleWidth() > middle, "The capsule must finish expanding after exit")
        onNodeWithTag("animated-action").assertDoesNotExist()
    }

    @Test
    fun windowInsetPaddingMovesTheWholeGroupWithoutStretchingItsSurfaces() = runComposeUiTest {
        val applyInsets = mutableStateOf(true)
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                Box(Modifier.size(410.dp, 180.dp).testTag("scene")) {
                    Box(Modifier.fillMaxSize().layerBackdrop(backdrop).background(Color.White))
                    GlassNavigationBar(
                        items = listOf(GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Home")),
                        selectedIndex = 0,
                        onSelect = {},
                        backdrop = backdrop,
                        modifier = Modifier.align(Alignment.BottomCenter),
                        defaultWindowInsetsPadding = applyInsets.value,
                        trailingAction = {
                            GlassIconButton(
                                onClick = {},
                                backdrop = backdrop,
                                size = GlassNavigationBarDefaults.Height,
                                modifier = Modifier.testTag("action"),
                            ) { Icon(GlassIcons.Symbol.Search.toImageVector(), contentDescription = "Search") }
                        },
                    )
                }
            }
        }
        val scene = onNodeWithTag("scene").fetchSemanticsNode().boundsInRoot
        val insetBar = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.SelectableGroup))
            .fetchSemanticsNode().boundsInRoot
        val insetAction = onNodeWithTag("action").fetchSemanticsNode().boundsInRoot
        assertEquals(insetBar.center.y, insetAction.center.y, 1f)

        runOnIdle { applyInsets.value = false }
        val bareBar = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.SelectableGroup))
            .fetchSemanticsNode().boundsInRoot
        val bareAction = onNodeWithTag("action").fetchSemanticsNode().boundsInRoot
        assertTrue(insetAction.bottom < bareAction.bottom, "Default padding must lift the group above the bottom edge")
        assertEquals(scene.bottom, bareAction.bottom, 1f)
        assertEquals(bareBar.center.y, bareAction.center.y, 1f)
        assertEquals(insetBar.size, bareBar.size)
        assertEquals(insetAction.size, bareAction.size)
    }

    @OptIn(InternalComposeUiApi::class)
    @Test
    fun navigationBarStylesApplySystemInsetAndFloatingMinimumGap() = runComposeUiTest {
        val navigationBottom = mutableIntStateOf(0)
        val cutoutBottom = mutableIntStateOf(0)
        val captionBottom = mutableIntStateOf(0)
        val applyInsets = mutableStateOf(true)
        val insets = object : PlatformWindowInsets {
            override val navigationBars = PlatformInsets(getBottom = { navigationBottom.intValue })
            override val displayCutout = PlatformInsets(getBottom = { cutoutBottom.intValue })
            override val captionBar = PlatformInsets(getBottom = { captionBottom.intValue })
        }
        setContent {
            CompositionLocalProvider(LocalPlatformWindowInsets provides insets) {
                DialogTestHost {
                    Column {
                        Box(Modifier.size(300.dp, 120.dp).testTag("docked-scene"), contentAlignment = Alignment.BottomCenter) {
                            NavigationBar(
                                defaultWindowInsetsPadding = applyInsets.value,
                                mode = NavigationBarDisplayMode.IconOnly,
                            ) {
                                NavigationBarItem(
                                    selected = true,
                                    onClick = {},
                                    icon = GlassIcons.Symbol.Search.toImageVector(),
                                    label = "Home",
                                    modifier = Modifier.testTag("docked-bar-content"),
                                )
                            }
                        }
                        Box(Modifier.size(300.dp, 120.dp).testTag("original-scene"), contentAlignment = Alignment.BottomCenter) {
                            FloatingNavigationBar(defaultWindowInsetsPadding = applyInsets.value) {
                                Box(Modifier.size(64.dp).testTag("original-bar"))
                            }
                        }
                        Box(Modifier.size(300.dp, 120.dp).testTag("glass-scene"), contentAlignment = Alignment.BottomCenter) {
                            GlassNavigationBar(
                                items = listOf(GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Home")),
                                selectedIndex = 0,
                                onSelect = {},
                                backdrop = null,
                                defaultWindowInsetsPadding = applyInsets.value,
                            )
                        }
                    }
                }
            }
        }

        fun assertGaps(expected: Int, itemHeight: Int, dockedExpected: Int = expected) {
            val dockedBounds = onNodeWithTag("docked-bar-content").fetchSemanticsNode().boundsInRoot
            assertEquals(itemHeight.toFloat(), dockedBounds.height, 0.5f, "Docked navigation item height")
            val dockedSceneBottom = onNodeWithTag("docked-scene").fetchSemanticsNode().boundsInRoot.bottom
            assertEquals(dockedExpected.toFloat(), dockedSceneBottom - dockedBounds.bottom, 0.5f, "Docked navigation bar gap")

            val originalBottom = onNodeWithTag("original-bar").fetchSemanticsNode().boundsInRoot.bottom
            val originalSceneBottom = onNodeWithTag("original-scene").fetchSemanticsNode().boundsInRoot.bottom
            assertEquals(expected.toFloat(), originalSceneBottom - originalBottom, 0.5f, "Original navigation bar gap")

            val glassBottom = onNode(
                SemanticsMatcher.keyIsDefined(SemanticsProperties.SelectableGroup) and
                    hasAnyAncestor(hasTestTag("glass-scene")),
            ).fetchSemanticsNode().boundsInRoot.bottom
            val glassSceneBottom = onNodeWithTag("glass-scene").fetchSemanticsNode().boundsInRoot.bottom
            assertEquals(expected.toFloat(), glassSceneBottom - glassBottom, 0.5f, "Glass navigation bar gap")
        }

        for ((systemBottom, expectedGap, itemHeight) in listOf(
            Triple(0.dp, 21.dp, 56.dp),
            Triple(20.dp, 21.dp, 56.dp),
            Triple(21.dp, 21.dp, 56.dp),
            Triple(24.dp, 24.dp, 53.dp),
            Triple(29.dp, 29.dp, 48.dp),
        )) {
            runOnIdle { navigationBottom.intValue = with(density) { systemBottom.roundToPx() } }
            // Docked bars have no minimum gap; floating bars fall back to 21 dp without a screen corner radius.
            with(density) { assertGaps(expectedGap.roundToPx(), itemHeight.roundToPx(), systemBottom.roundToPx()) }
        }

        val cutout = with(density) { 34.dp.roundToPx() }
        runOnIdle { cutoutBottom.intValue = cutout }
        assertGaps(cutout, with(density) { 48.dp.roundToPx() })

        val caption = with(density) { 40.dp.roundToPx() }
        runOnIdle { captionBottom.intValue = caption }
        assertGaps(caption, with(density) { 48.dp.roundToPx() })

        runOnIdle { applyInsets.value = false }
        assertGaps(0, with(density) { 56.dp.roundToPx() })
    }

    @Test
    fun glassBarIsLeftAlignedAndActionAnchoredToTrailingEdge() = assertGlassLayout(LayoutDirection.Ltr)

    @Test
    fun glassBarIsLeftAlignedAndActionAnchoredToTrailingEdgeInRtl() = assertGlassLayout(LayoutDirection.Rtl)

    private fun assertGlassLayout(direction: LayoutDirection) = runComposeUiTest {
        var searches = 0
        setContent {
            DialogTestHost {
                CompositionLocalProvider(LocalLayoutDirection provides direction) {
                    val backdrop = rememberLayerBackdrop()
                    Box(Modifier.size(800.dp, 180.dp).testTag("scene")) {
                        Box(Modifier.fillMaxSize().layerBackdrop(backdrop).background(Color.White))
                        GlassNavigationBar(
                            items = List(3) { GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Tab $it") },
                            selectedIndex = 0,
                            onSelect = {},
                            backdrop = backdrop,
                            modifier = Modifier.width(410.dp).align(Alignment.Center),
                            defaultWindowInsetsPadding = false,
                            trailingAction = {
                                GlassIconButton(
                                    onClick = { searches++ },
                                    backdrop = backdrop,
                                    size = GlassNavigationBarDefaults.Height,
                                    modifier = Modifier.testTag("action"),
                                ) { Icon(GlassIcons.Symbol.Search.toImageVector(), contentDescription = "Search") }
                            },
                        )
                    }
                }
            }
        }
        val scene = onNodeWithTag("scene").fetchSemanticsNode().boundsInRoot
        val bar = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.SelectableGroup))
            .fetchSemanticsNode().boundsInRoot
        val action = onNodeWithTag("action").fetchSemanticsNode().boundsInRoot
        val margin = with(density) { GlassNavigationBarDefaults.HorizontalMargin.toPx() }
        val rowLeft = scene.center.x - with(density) { 205.dp.toPx() }
        val rowRight = scene.center.x + with(density) { 205.dp.toPx() }
        val naturalWidth = with(density) { (GlassNavigationBarDefaults.TabWidth * 3).toPx() }
        assertEquals(naturalWidth, bar.width, 1f, "Three tabs hug their natural width")
        assertEquals(bar.center.y, action.center.y, 1f)
        if (direction == LayoutDirection.Ltr) {
            assertEquals(rowLeft + margin, bar.left, 1f, "Capsule hugs the leading margin")
            assertEquals(rowRight - margin, action.right, 1f, "Trailing action hugs the trailing margin")
            assertTrue(bar.right <= action.left, "Capsule and action must not overlap")
        } else {
            assertEquals(rowRight - margin, bar.right, 1f, "Capsule hugs the leading margin in RTL")
            assertEquals(rowLeft + margin, action.left, 1f, "Trailing action hugs the trailing margin in RTL")
            assertTrue(action.right <= bar.left, "Capsule and action must not overlap in RTL")
        }
        onNodeWithTag("action").performTouchInput { click() }
        assertEquals(1, searches)
    }

    @Test
    fun glassActionIsIndependentAndCanBeRemovedAtRuntime() = runComposeUiTest {
        val showAction = mutableStateOf(true)
        val selected = mutableIntStateOf(1)
        var searches = 0
        var selections = 0
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                Box(Modifier.size(410.dp, 150.dp).background(Color.White)) {
                    Box(Modifier.fillMaxSize().layerBackdrop(backdrop).background(Color.White))
                    GlassNavigationBar(
                        items = listOf(
                            GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Home"),
                            GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Files"),
                        ),
                        selectedIndex = selected.intValue,
                        onSelect = {
                            selected.intValue = it
                            selections++
                        },
                        backdrop = backdrop,
                        modifier = Modifier.testTag("group"),
                        defaultWindowInsetsPadding = false,
                        trailingAction = if (showAction.value) {
                            {
                                GlassIconButton(
                                    onClick = { searches++ },
                                    backdrop = backdrop,
                                    size = GlassNavigationBarDefaults.Height,
                                    modifier = Modifier.testTag("action"),
                                ) { Icon(GlassIcons.Symbol.Search.toImageVector(), contentDescription = "Search") }
                            }
                        } else {
                            null
                        },
                    )
                }
            }
        }
        waitForIdle()
        val before = onNodeWithContentDescription("Home").fetchSemanticsNode().boundsInRoot
        onNodeWithTag("action").performTouchInput { click() }
        assertEquals(1, searches)
        assertEquals(0, selections, "The action must be outside the destination gesture detector")
        onNodeWithContentDescription("Files").assertIsSelected()

        runOnIdle { showAction.value = false }
        onNodeWithTag("action").assertDoesNotExist()
        onNodeWithContentDescription("Files").assertIsSelected()
        val after = onNodeWithContentDescription("Home").fetchSemanticsNode().boundsInRoot
        assertEquals(before.width, after.width, 1f, "Removing the action must keep the compact capsule hugging its natural width")
        assertEquals(before.height, after.height, 1f, "Removing the action must preserve tab height")
        assertTrue(after.left > before.left, "Removing the trailing action must shift the capsule from start-aligned to centered")
        onNodeWithContentDescription("Home").performTouchInput { click() }
        assertEquals(0, selected.intValue)

        runOnIdle { showAction.value = true }
        onNodeWithContentDescription("Home").assertIsSelected()
        onNodeWithTag("action").performTouchInput { click() }
        assertEquals(2, searches)
    }

    @Test
    fun draggedIndicatorSettlesAfterProfileAddsAnAction() = assertDragResizes(LayoutDirection.Ltr, 0, 2)

    @Test
    fun draggedIndicatorSettlesAfterLeavingProfileRemovesAnAction() = assertDragResizes(LayoutDirection.Ltr, 2, 0)

    @Test
    fun draggedIndicatorSettlesAfterProfileAddsAnActionInRtl() = assertDragResizes(LayoutDirection.Rtl, 0, 2)

    @Test
    fun draggedIndicatorSettlesAfterLeavingProfileRemovesAnActionInRtl() = assertDragResizes(LayoutDirection.Rtl, 2, 0)

    private fun assertDragResizes(direction: LayoutDirection, from: Int, to: Int) = runComposeUiTest {
        val selected = mutableIntStateOf(from)
        val labels = listOf("Home", "Files", "Profile")
        setContent {
            DialogTestHost {
                CompositionLocalProvider(LocalLayoutDirection provides direction) {
                    Box(Modifier.size(410.dp, 150.dp).background(Color.White)) {
                        GlassNavigationBar(
                            items = labels.map { GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), it) },
                            selectedIndex = selected.intValue,
                            onSelect = { selected.intValue = it },
                            backdrop = null,
                            defaultWindowInsetsPadding = false,
                            indicatorColor = Color.Magenta,
                            indicatorPressedColor = Color.Magenta,
                            shadow = null,
                            trailingAction = if (selected.intValue == 2) {
                                { Box(Modifier.size(GlassNavigationBarDefaults.Height).background(Color.Green)) }
                            } else {
                                null
                            },
                        )
                    }
                }
            }
        }
        val start = onNodeWithContentDescription(labels[from]).fetchSemanticsNode().boundsInRoot.center
        val middle = onNodeWithContentDescription(labels[1]).fetchSemanticsNode().boundsInRoot.center
        val end = onNodeWithContentDescription(labels[to]).fetchSemanticsNode().boundsInRoot.center
        onRoot().performTouchInput {
            down(start)
            moveTo(middle)
            moveTo(end)
        }
        waitForIdle()
        assertEquals(from, selected.intValue, "Dragging must not navigate before release")
        // Release commits selection; the indicator must settle after the resulting resize.
        onRoot().performTouchInput { up() }
        waitForIdle()
        assertEquals(to, selected.intValue)
        val destination = onNodeWithContentDescription(labels[to]).fetchSemanticsNode().boundsInRoot
        val pixels = onRoot().captureToImage().toPixelMap()
        val row = destination.center.y.roundToInt()
        val indicatorPixels = (0 until pixels.width).filter {
            val color = pixels[it, row]
            color.red > 0.9f && color.blue > 0.9f && color.green < 0.1f
        }
        assertTrue(indicatorPixels.isNotEmpty(), "The selection indicator must remain visible")
        val center = (indicatorPixels.first() + indicatorPixels.last()) / 2f
        assertEquals(destination.center.x, center, 2f, "The released indicator must align with the resized destination")
    }

    @Test
    fun profileBoundaryStaysStableWhenDraggingFromHistory() = assertBoundaryStable(LayoutDirection.Ltr, 4, 3)

    @Test
    fun historyBoundaryStaysStableWhenDraggingFromProfile() = assertBoundaryStable(LayoutDirection.Ltr, 3, 4)

    @Test
    fun profileBoundaryStaysStableWhenDraggingFromHistoryInRtl() = assertBoundaryStable(LayoutDirection.Rtl, 4, 3)

    @Test
    fun historyBoundaryStaysStableWhenDraggingFromProfileInRtl() = assertBoundaryStable(LayoutDirection.Rtl, 3, 4)

    private fun assertBoundaryStable(direction: LayoutDirection, from: Int, to: Int) = runComposeUiTest {
        val selected = mutableIntStateOf(from)
        val selections = mutableListOf<Int>()
        val labels = listOf("Home", "Files", "Search", "Profile", "History")
        setContent {
            DialogTestHost {
                CompositionLocalProvider(LocalLayoutDirection provides direction) {
                    Box(Modifier.size(410.dp, 150.dp)) {
                        GlassNavigationBar(
                            items = labels.map { GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), it) },
                            selectedIndex = selected.intValue,
                            onSelect = {
                                selected.intValue = it
                                selections.add(it)
                            },
                            backdrop = null,
                            defaultWindowInsetsPadding = false,
                            trailingAction = if (selected.intValue == 3) {
                                { Box(Modifier.size(GlassNavigationBarDefaults.Height)) }
                            } else {
                                null
                            },
                        )
                    }
                }
            }
        }
        val bar = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.SelectableGroup)).fetchSemanticsNode().boundsInRoot
        val start = onNodeWithContentDescription(labels[from]).fetchSemanticsNode().boundsInRoot.center
        val inset = with(density) { GlassNavigationBarDefaults.ContentPaddingHorizontal.toPx() }
        val actionSpace = with(density) { (GlassNavigationBarDefaults.Height + GlassNavigationBarDefaults.ActionSpacing).toPx() }
        val wide = bar.width + if (from == 3) actionSpace else 0f
        val narrow = wide - actionSpace
        // Between the wide and narrow Profile/History boundaries: resizing alone used to
        // switch destinations on every subsequent pointer event, repeatedly toggling the action.
        val logicalX = inset + ((wide + narrow) / 2f - inset * 2f) * 4f / 5f
        val boundary = Offset(if (direction == LayoutDirection.Ltr) bar.left + logicalX else bar.right - logicalX, start.y)
        onRoot().performTouchInput {
            down(start)
            moveTo(boundary)
        }
        waitForIdle()
        assertEquals(from, selected.intValue)
        repeat(8) { step ->
            onRoot().performTouchInput { moveTo(boundary + Offset(if (step % 2 == 0) 0.5f else -0.5f, 0f)) }
            waitForIdle()
            assertEquals(from, selected.intValue, "Pointer movement must not commit selection")
        }
        assertTrue(selections.isEmpty(), "No destination callbacks are allowed while held")
        onRoot().performTouchInput { up() }
        assertEquals(listOf(to), selections, "Release must commit exactly one destination")
        onNodeWithContentDescription(labels[to]).assertIsSelected()
    }

    @Test
    fun cancelledDragDoesNotNavigate() = runComposeUiTest {
        val selections = mutableListOf<Int>()
        val cancelGesture = mutableStateOf(false)
        setContent {
            DialogTestHost {
                Box(
                    Modifier.size(400.dp, 100.dp).pointerInput(Unit) {
                        awaitPointerEventScope {
                            while (true) {
                                val event = awaitPointerEvent(PointerEventPass.Initial)
                                if (cancelGesture.value) event.changes.forEach { it.consume() }
                            }
                        }
                    },
                ) {
                    GlassNavigationBar(
                        items = listOf("Home", "Files", "Profile").map { GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), it) },
                        selectedIndex = 0,
                        onSelect = { selections.add(it) },
                        backdrop = null,
                        defaultWindowInsetsPadding = false,
                        indicatorColor = Color.Magenta,
                        indicatorPressedColor = Color.Magenta,
                        shadow = null,
                    )
                }
            }
        }
        val start = onNodeWithContentDescription("Home").fetchSemanticsNode().boundsInRoot.center
        val end = onNodeWithContentDescription("Profile").fetchSemanticsNode().boundsInRoot.center
        onRoot().performTouchInput {
            down(start)
            moveTo(end)
        }
        assertTrue(selections.isEmpty())
        runOnIdle { cancelGesture.value = true }
        onRoot().performTouchInput {
            moveBy(Offset(1f, 0f))
            up()
        }
        waitForIdle()
        assertTrue(selections.isEmpty(), "Cancelling must not commit the previewed destination")
        onNodeWithContentDescription("Home").assertIsSelected()
        val home = onNodeWithContentDescription("Home").fetchSemanticsNode().boundsInRoot
        val pixels = onRoot().captureToImage().toPixelMap()
        val row = home.center.y.roundToInt()
        val indicatorPixels = (0 until pixels.width).filter {
            val color = pixels[it, row]
            color.red > 0.9f && color.blue > 0.9f && color.green < 0.1f
        }
        assertTrue(indicatorPixels.isNotEmpty(), "The cancelled indicator must remain visible")
        assertEquals(home.center.x, (indicatorPixels.first() + indicatorPixels.last()) / 2f, 2f)
    }

    @Test
    fun sameDestinationDragReleaseSettlesIndicator() = runComposeUiTest {
        val selected = mutableIntStateOf(0)
        val selections = mutableListOf<Int>()
        setContent {
            DialogTestHost {
                Box(Modifier.size(400.dp, 100.dp)) {
                    GlassNavigationBar(
                        items = listOf("Home", "Files", "Profile").map {
                            GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), it)
                        },
                        selectedIndex = selected.intValue,
                        onSelect = {
                            selected.intValue = it
                            selections.add(it)
                        },
                        backdrop = null,
                        defaultWindowInsetsPadding = false,
                        indicatorColor = Color.Magenta,
                        indicatorPressedColor = Color.Magenta,
                    )
                }
            }
        }
        waitForIdle()
        val home = onNodeWithContentDescription("Home").fetchSemanticsNode().boundsInRoot
        onRoot().performTouchInput {
            down(home.center)
            moveTo(home.center + Offset(32f, 0f))
            up()
        }
        waitForIdle()
        assertEquals(listOf(0), selections)
        val pixels = onRoot().captureToImage().toPixelMap()
        val row = home.center.y.roundToInt()
        val indicatorPixels = (0 until pixels.width).filter {
            val color = pixels[it, row]
            color.red > 0.9f && color.blue > 0.9f && color.green < 0.1f
        }
        assertTrue(indicatorPixels.isNotEmpty(), "The released indicator must remain visible")
        assertEquals(home.center.x, (indicatorPixels.first() + indicatorPixels.last()) / 2f, 2f)
    }

    @Test
    fun releaseSettlesToSelectionCommittedByCallback() = runComposeUiTest {
        val selected = mutableIntStateOf(0)
        val selections = mutableListOf<Int>()
        val labels = listOf("Home", "Files", "Profile")
        setContent {
            DialogTestHost {
                Box(Modifier.size(400.dp, 100.dp)) {
                    GlassNavigationBar(
                        items = labels.map { GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), it) },
                        selectedIndex = selected.intValue,
                        onSelect = {
                            selected.intValue = it
                            selections.add(it)
                        },
                        backdrop = null,
                        defaultWindowInsetsPadding = false,
                        indicatorColor = Color.Magenta,
                        indicatorPressedColor = Color.Magenta,
                        shadow = null,
                    )
                }
            }
        }
        waitForIdle()
        val home = onNodeWithContentDescription(labels[0]).fetchSemanticsNode().boundsInRoot
        val profile = onNodeWithContentDescription(labels[2]).fetchSemanticsNode().boundsInRoot
        onRoot().performTouchInput {
            down(home.center)
            moveTo(profile.center)
        }
        waitForIdle()
        mainClock.autoAdvance = false
        onRoot().performTouchInput { up() }

        assertEquals(listOf(2), selections, "Release must invoke the callback exactly once")
        repeat(8) {
            mainClock.advanceTimeByFrame()
            onNodeWithContentDescription(labels[2]).assertIsSelected()
            val destination = onNodeWithContentDescription(labels[2]).fetchSemanticsNode().boundsInRoot
            val pixels = onRoot().captureToImage().toPixelMap()
            val row = destination.center.y.roundToInt()
            val indicatorPixels = (0 until pixels.width).filter {
                val color = pixels[it, row]
                color.red > 0.9f && color.blue > 0.9f && color.green < 0.1f
            }
            assertTrue(indicatorPixels.isNotEmpty(), "The released indicator must remain visible")
            assertEquals(
                destination.center.x,
                (indicatorPixels.first() + indicatorPixels.last()) / 2f,
                2f,
                "Release must not pull the indicator toward the old selection",
            )
        }
    }

    @Test
    fun resizingWhileDraggingDoesNotCommitOrOverrideCancelRestore() = runComposeUiTest {
        val showAction = mutableStateOf(false)
        val cancelGesture = mutableStateOf(false)
        val selected = mutableIntStateOf(0)
        val selections = mutableListOf<Int>()
        setContent {
            DialogTestHost {
                Box(
                    Modifier.size(410.dp, 150.dp).pointerInput(Unit) {
                        awaitPointerEventScope {
                            while (true) {
                                val event = awaitPointerEvent(PointerEventPass.Initial)
                                if (cancelGesture.value) event.changes.forEach { it.consume() }
                            }
                        }
                    },
                ) {
                    GlassNavigationBar(
                        items = listOf("Home", "Files", "Profile").map {
                            GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), it)
                        },
                        selectedIndex = selected.intValue,
                        onSelect = {
                            selected.intValue = it
                            selections.add(it)
                        },
                        backdrop = null,
                        defaultWindowInsetsPadding = false,
                        indicatorColor = Color.Magenta,
                        indicatorPressedColor = Color.Magenta,
                        trailingAction = if (showAction.value) {
                            { Box(Modifier.size(GlassNavigationBarDefaults.Height)) }
                        } else {
                            null
                        },
                    )
                }
            }
        }
        val start = onNodeWithContentDescription("Home").fetchSemanticsNode().boundsInRoot.center
        val end = onNodeWithContentDescription("Profile").fetchSemanticsNode().boundsInRoot.center
        onRoot().performTouchInput {
            down(start)
            moveTo(end)
        }
        assertEquals(0, selected.intValue)
        assertTrue(selections.isEmpty())

        runOnIdle { showAction.value = true }
        waitForIdle()
        assertEquals(0, selected.intValue, "Resizing must not commit the previewed destination")
        assertTrue(selections.isEmpty(), "Resizing must not invoke onSelect while held")

        // Cancel ownership by having an ancestor consume the ongoing gesture.
        runOnIdle { cancelGesture.value = true }
        onRoot().performTouchInput {
            moveTo(end + Offset(1f, 0f))
            up()
        }
        waitForIdle()
        assertEquals(0, selected.intValue)
        assertTrue(selections.isEmpty(), "Cancelling after a resize must not commit")
        val home = onNodeWithContentDescription("Home").fetchSemanticsNode().boundsInRoot
        val pixels = onRoot().captureToImage().toPixelMap()
        val row = home.center.y.roundToInt()
        val indicatorPixels = (0 until pixels.width).filter {
            val color = pixels[it, row]
            color.red > 0.9f && color.blue > 0.9f && color.green < 0.1f
        }
        assertTrue(indicatorPixels.isNotEmpty(), "The cancelled indicator must remain visible")
        assertEquals(home.center.x, (indicatorPixels.first() + indicatorPixels.last()) / 2f, 2f)
        onNodeWithContentDescription("Home").assertIsSelected()
    }

    @Test
    fun narrowGlassBarKeepsActionAndWrappedLabelsInsideTheGroup() = runComposeUiTest {
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                Box(Modifier.size(280.dp, 180.dp).background(Color.White)) {
                    Box(Modifier.fillMaxSize().layerBackdrop(backdrop).background(Color.White))
                    GlassNavigationBar(
                        items = List(4) { GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Long destination $it") },
                        selectedIndex = 0,
                        onSelect = {},
                        backdrop = backdrop,
                        modifier = Modifier.testTag("group"),
                        defaultWindowInsetsPadding = false,
                        trailingAction = {
                            GlassIconButton(
                                onClick = {},
                                backdrop = backdrop,
                                size = GlassNavigationBarDefaults.Height,
                                modifier = Modifier.testTag("action"),
                            ) { Icon(GlassIcons.Symbol.Search.toImageVector(), contentDescription = "Search") }
                        },
                    )
                }
            }
        }
        val group = onNodeWithTag("group").fetchSemanticsNode().boundsInRoot
        val action = onNodeWithTag("action").fetchSemanticsNode().boundsInRoot
        val lastTab = onNodeWithContentDescription("Long destination 3").fetchSemanticsNode().boundsInRoot
        assertTrue(lastTab.right <= action.left - with(density) { 12.dp.toPx() })
        assertTrue(action.right <= group.right)
        assertEquals(group.center.y, action.center.y, 1f)
    }

    @Test
    fun compactTabsStayLeftAlignedAndSearchCapsuleAnchorsToTrailingEdge() = runComposeUiTest {
        var searches = 0
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                Box(Modifier.size(360.dp, 160.dp).testTag("scene")) {
                    Box(Modifier.fillMaxSize().layerBackdrop(backdrop).background(Color.White))
                    GlassNavigationBar(
                        items = List(2) { GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Tab $it") },
                        selectedIndex = 0,
                        onSelect = {},
                        backdrop = backdrop,
                        defaultWindowInsetsPadding = false,
                        onSearch = { searches++ },
                        searchLabel = "搜索",
                    )
                }
            }
        }
        waitForIdle()
        val scene = onNodeWithTag("scene").fetchSemanticsNode().boundsInRoot
        val bar = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.SelectableGroup))
            .fetchSemanticsNode().boundsInRoot
        val search = onNodeWithContentDescription("搜索").fetchSemanticsNode().boundsInRoot
        val margin = with(density) { GlassNavigationBarDefaults.HorizontalMargin.toPx() }
        val twoTabs = with(density) { (GlassNavigationBarDefaults.TabWidth * 2).toPx() }
        val searchWidth = with(density) { GlassNavigationBarDefaults.SearchCapsuleWidth.toPx() }
        val height = with(density) { GlassNavigationBarDefaults.Height.toPx() }
        // Two tabs hug the leading margin; the search capsule hugs the trailing margin at bar height.
        assertEquals(twoTabs, bar.width, 1f)
        assertEquals(scene.left + margin, bar.left, 1f)
        assertEquals(scene.right - margin, search.right, 1f)
        assertEquals(searchWidth, search.width, 1f)
        assertEquals(height, search.height, 1f)
        assertEquals(bar.center.y, search.center.y, 1f)
        assertTrue(bar.right < search.left, "The unused middle of the row stays empty")
        onNodeWithContentDescription("搜索").performTouchInput { click() }
        assertEquals(1, searches)
    }

    @Test
    fun searchCapsuleAndCircularActionShareTheTrailingRegion() = runComposeUiTest {
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                Box(Modifier.size(360.dp, 160.dp).testTag("scene")) {
                    Box(Modifier.fillMaxSize().layerBackdrop(backdrop).background(Color.White))
                    GlassNavigationBar(
                        items = List(3) { GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Tab $it") },
                        selectedIndex = 0,
                        onSelect = {},
                        backdrop = backdrop,
                        defaultWindowInsetsPadding = false,
                        onSearch = {},
                        searchLabel = "Search",
                        trailingAction = {
                            GlassIconButton(
                                onClick = {},
                                backdrop = backdrop,
                                size = GlassNavigationBarDefaults.Height,
                                modifier = Modifier.testTag("action"),
                            ) { Icon(GlassIcons.Symbol.Search.toImageVector(), contentDescription = "Add") }
                        },
                    )
                }
            }
        }
        waitForIdle()
        val scene = onNodeWithTag("scene").fetchSemanticsNode().boundsInRoot
        val bar = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.SelectableGroup))
            .fetchSemanticsNode().boundsInRoot
        val search = onNodeWithContentDescription("Search").fetchSemanticsNode().boundsInRoot
        val action = onNodeWithTag("action").fetchSemanticsNode().boundsInRoot
        val margin = with(density) { GlassNavigationBarDefaults.HorizontalMargin.toPx() }
        val gap = with(density) { GlassNavigationBarDefaults.ActionSpacing.toPx() }
        val searchWidth = with(density) { GlassNavigationBarDefaults.SearchCapsuleWidth.toPx() }
        val actionWidth = with(density) { GlassNavigationBarDefaults.Height.toPx() }
        // 360 - 32 margins - 104 search - 12 gap - 56 action - 12 gap = 144 dp capsule, 3 tabs share it evenly.
        assertEquals(with(density) { 144.dp.toPx() }, bar.width, 1f)
        assertEquals(scene.left + margin, bar.left, 1f)
        assertEquals(scene.right - margin, action.right, 1f)
        assertEquals(action.left - gap, search.right, 1f)
        assertEquals(search.left - gap, bar.right, 1f)
        assertEquals(searchWidth, search.width, 1f)
        assertEquals(actionWidth, action.width, 1f)
        assertEquals(bar.center.y, search.center.y, 1f)
        assertEquals(search.center.y, action.center.y, 1f)
    }

    @Test
    fun defaultAlignmentCentersWithoutTrailingChromeAndSupportsExplicitOverrides() = runComposeUiTest {
        val tabCount = mutableIntStateOf(2)
        val explicitAlignment = mutableStateOf<GlassNavigationBarAlignment?>(null)
        val showAction = mutableStateOf(false)
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                Box(Modifier.size(410.dp, 160.dp).testTag("scene")) {
                    Box(Modifier.fillMaxSize().layerBackdrop(backdrop).background(Color.White))
                    val actionSlot: (@Composable () -> Unit)? = if (showAction.value) {
                        {
                            GlassIconButton(
                                onClick = {},
                                backdrop = backdrop,
                                size = GlassNavigationBarDefaults.Height,
                                modifier = Modifier.testTag("action"),
                            ) { Icon(GlassIcons.Symbol.Search.toImageVector(), contentDescription = "Search") }
                        }
                    } else {
                        null
                    }
                    val resolvedAlignment = explicitAlignment.value
                        ?: GlassNavigationBarDefaults.defaultAlignment(hasTrailingContent = actionSlot != null)
                    GlassNavigationBar(
                        items = List(tabCount.intValue) {
                            GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Tab $it")
                        },
                        selectedIndex = 0,
                        onSelect = {},
                        backdrop = backdrop,
                        defaultWindowInsetsPadding = false,
                        trailingAction = actionSlot,
                        alignment = resolvedAlignment,
                    )
                }
            }
        }
        fun barBounds() = onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.SelectableGroup))
            .fetchSemanticsNode().boundsInRoot

        val scene = onNodeWithTag("scene").fetchSemanticsNode().boundsInRoot
        val margin = with(density) { GlassNavigationBarDefaults.HorizontalMargin.toPx() }
        val gap = with(density) { GlassNavigationBarDefaults.ActionSpacing.toPx() }

        // 1) 2 tabs without trailing chrome -> centered by default, natural width preserved.
        waitForIdle()
        val twoCentered = barBounds()
        assertEquals(with(density) { (GlassNavigationBarDefaults.TabWidth * 2).toPx() }, twoCentered.width, 1f)
        assertEquals(scene.center.x, twoCentered.center.x, 1f, "2 tabs without trailing chrome must center by default")

        // 2) 4 tabs without trailing chrome -> centered by default.
        runOnIdle { tabCount.intValue = 4 }
        waitForIdle()
        val fourCentered = barBounds()
        assertEquals(with(density) { (GlassNavigationBarDefaults.TabWidth * 4).toPx() }, fourCentered.width, 1f)
        assertEquals(scene.center.x, fourCentered.center.x, 1f, "4 tabs without trailing chrome must center by default")

        // 3) Explicit Start override without trailing chrome -> left-aligned at leading margin.
        runOnIdle {
            tabCount.intValue = 2
            explicitAlignment.value = GlassNavigationBarAlignment.Start
        }
        waitForIdle()
        val twoStart = barBounds()
        assertEquals(scene.left + margin, twoStart.left, 1f, "Explicit Start alignment must hug the leading margin")

        // 4) Explicit Center override WITH trailing chrome -> whole group [capsule + gap + action] centered.
        runOnIdle {
            showAction.value = true
            explicitAlignment.value = GlassNavigationBarAlignment.Center
        }
        waitForIdle()
        val barWithAction = barBounds()
        val action = onNodeWithTag("action").fetchSemanticsNode().boundsInRoot
        assertEquals(barWithAction.right + gap, action.left, 1f)
        assertEquals(scene.center.x, (barWithAction.left + action.right) / 2f, 1f, "Explicit Center with trailing action centers the combined group")
    }
}
