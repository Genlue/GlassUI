// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import androidx.navigationevent.compose.LocalNavigationEventDispatcherOwner
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import top.yukonga.glassui.kmp.utils.GlassIndication
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassOverlayHostAndIndicationTest {

    /**
     * Bug 1 regression: an overlay declared inside a nested page GlassScene (e.g. inside a tab
     * page) must hoist into the outermost root GlassScene's overlay host so it renders ABOVE the
     * persistent bottom floating navigation bar rather than being occluded by it.
     */
    @Test
    fun nestedSceneConfirmationDialogHoistsAboveOuterBottomChrome() = runComposeUiTest {
        val showConfirm = mutableStateOf(true)
        var actionClicked = 0
        var navClicked = 0

        setContent {
            GlassTheme(colors = lightColorScheme()) {
                // Outermost root GlassScene holding both page content and persistent bottom chrome
                GlassScene(
                    modifier = Modifier.size(360.dp, 640.dp).testTag("root-scene"),
                    pageContent = {
                        Box(Modifier.fillMaxSize()) {
                            // Inner page-level GlassScene (like LiquidGlassCatalogPage inside AppContent)
                            GlassScene(
                                modifier = Modifier.fillMaxSize(),
                                pageContent = {
                                    Box(Modifier.fillMaxSize().background(Color(0xFFF5F6FA)))
                                },
                                overlayContent = {
                                    GlassConfirmationDialog(
                                        visible = showConfirm.value,
                                        title = "选择操作",
                                        actions = listOf(
                                            GlassDialogAction("操作 1") { actionClicked++ },
                                            GlassDialogAction("操作 2") {},
                                        ),
                                        onDismissRequest = { showConfirm.value = false },
                                        cancelText = "取消",
                                    )
                                },
                            )
                            // Persistent bottom chrome painted in root pageContent after inner scene
                            Box(
                                modifier = Modifier
                                    .align(Alignment.BottomCenter)
                                    .fillMaxWidth()
                                    .height(72.dp)
                                    .background(Color(0xFF00FF00))
                                    .clickable { navClicked++ }
                                    .testTag("bottom-chrome"),
                            ) {
                                Text("底部导航")
                            }
                        }
                    },
                )
            }
        }

        waitForIdle()
        onNodeWithText("选择操作").assertIsDisplayed()
        onNodeWithText("取消").assertIsDisplayed()

        // The cancel pill sits near the bottom where the green bottom chrome lives; because the
        // confirmation dialog hoisted into the root GlassScene overlay host, tapping "取消" must
        // hit the dialog (dismissing it) and NOT the bottom chrome underneath.
        onNodeWithText("取消").performClick()
        waitForIdle()

        assertEquals(0, navClicked, "Bottom navigation bar must not intercept clicks through hoisted overlay")
        assertEquals(false, showConfirm.value, "Hoisted confirmation dialog should dismiss on cancel")
    }

    /**
     * Bug 2 regression: Tinted GlassButton (e.g. GlassPullToRefreshButton) when pressed without a
     * backdrop must clip its pressed overlay to the capsule/squircle shape — never drawing a
     * rectangular tinted box in the outer corners.
     */
    @Test
    fun tintedGlassButtonPressedDoesNotPaintRectangularMaskInCorners() = runComposeUiTest {
        val interactionSource = MutableInteractionSource()
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                LaunchedEffect(Unit) {
                    interactionSource.emit(PressInteraction.Press(Offset(40f, 20f)))
                }
                Box(
                    modifier = Modifier
                        .size(200.dp, 80.dp)
                        .background(Color.White)
                        .padding(16.dp)
                        .testTag("host"),
                    contentAlignment = Alignment.Center,
                ) {
                    GlassButton(
                        onClick = {},
                        style = GlassButtonStyle.Tinted,
                        backdrop = null,
                        interactionSource = interactionSource,
                        modifier = Modifier.testTag("tinted-btn"),
                    ) {
                        Text("下拉刷新")
                    }
                }
            }
        }

        waitForIdle()
        val pixels = onNodeWithTag("tinted-btn").captureToImage().toPixelMap()
        // Top-left corner (0, 0) lies outside the capsule/squircle radius and must remain pure white
        // background (no rectangular tinted overlay leaking into the corner).
        val topLeft = pixels[0, 0]
        assertTrue(
            topLeft.red > 0.96f && topLeft.green > 0.96f && topLeft.blue > 0.96f,
            "Expected pure white outside capsule corner, got $topLeft (rectangular press mask leaked)",
        )
    }

    /**
     * Bug 2 regression: shape-aware GlassIndication(shape = CircleShape) must not draw overlay
     * pixels outside the circle silhouette even without an outer .clip(CircleShape).
     */
    @Test
    fun shapeAwareGlassIndicationRespectsCircleOutlineWithoutOuterClip() = runComposeUiTest {
        val interactionSource = MutableInteractionSource()
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                LaunchedEffect(Unit) {
                    interactionSource.emit(PressInteraction.Press(Offset(32f, 32f)))
                }
                Box(
                    modifier = Modifier
                        .size(64.dp)
                        .background(Color.White)
                        .clickable(
                            interactionSource = interactionSource,
                            indication = remember {
                                GlassIndication(
                                    color = Color.Blue,
                                    pressAlpha = 0.5f,
                                    shape = CircleShape,
                                )
                            },
                            onClick = {},
                        )
                        .testTag("circle-indication"),
                )
            }
        }

        waitForIdle()
        val pixels = onNodeWithTag("circle-indication").captureToImage().toPixelMap()
        val corner = pixels[1, 1]
        val center = pixels[pixels.width / 2, pixels.height / 2]
        assertTrue(
            corner.red > 0.96f && corner.green > 0.96f && corner.blue > 0.96f,
            "Corner outside CircleShape indication must stay white, got $corner",
        )
        assertTrue(
            center.blue > center.red + 0.15f,
            "Center inside CircleShape indication should show blue press tint, got $center",
        )
    }

    /**
     * Regression: hoisted modal overlays (GlassConfirmationDialog / GlassSheet / GlassAlert)
     * must animate smoothly on enter (`false -> true`) AND stay mounted through their exit
     * transition (`true -> false`) before being removed from GlassOverlayHost.
     */
    @Test
    fun hoistedOverlayPlaysEnterAndExitAnimations() = runComposeUiTest {
        mainClock.autoAdvance = false
        val showConfirm = mutableStateOf(false)

        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassScene(
                    modifier = Modifier.size(360.dp, 640.dp),
                    pageContent = {
                        Box(Modifier.fillMaxSize().background(Color(0xFFF5F6FA)))
                        GlassConfirmationDialog(
                            visible = showConfirm.value,
                            title = "动画验证",
                            actions = listOf(GlassDialogAction("操作 1") {}),
                            onDismissRequest = { showConfirm.value = false },
                            cancelText = "取消",
                        )
                    },
                )
            }
        }

        mainClock.advanceTimeByFrame()
        waitForIdle()
        onNodeWithText("动画验证").assertDoesNotExist()

        // Open dialog: advance one frame — must be mid-enter (below its final settled Y position).
        showConfirm.value = true
        mainClock.advanceTimeBy(32L)
        val enteringTop = onNodeWithText("动画验证").fetchSemanticsNode().boundsInRoot.top

        // Advance to settled state — final Y must be higher than mid-enter Y (slideInVertically).
        mainClock.advanceTimeBy(600L)
        val settledTop = onNodeWithText("动画验证").fetchSemanticsNode().boundsInRoot.top
        assertTrue(
            enteringTop > settledTop + 10f,
            "Expected hoisted confirmation dialog to slide in from below: enteringTop=$enteringTop, settledTop=$settledTop",
        )

        // Dismiss dialog: advance 32ms — must still be mounted and sliding downward (exit animation).
        showConfirm.value = false
        mainClock.advanceTimeBy(32L)
        val exitingTop = onNodeWithText("动画验证").fetchSemanticsNode().boundsInRoot.top
        assertTrue(
            exitingTop > settledTop + 2f,
            "Expected hoisted confirmation dialog to slide down on exit: exitingTop=$exitingTop, settledTop=$settledTop",
        )

        // Advance past exit duration — must be cleanly removed from the overlay host.
        mainClock.advanceTimeBy(600L)
        onNodeWithText("动画验证").assertDoesNotExist()
    }

    /**
     * Regression: GlassTable header Row must round its top-start / top-end corners to match the
     * table's 18dp squircle border so no rectangular corner background pokes outside the border.
     */
    @Test
    fun glassTableHeaderDoesNotLeakOutsideTopCorners() = runComposeUiTest {
        setContent {
            GlassUITheme(isDark = true) {
                Box(
                    modifier = Modifier
                        .size(320.dp, 200.dp)
                        .background(Color.Black)
                        .padding(16.dp),
                ) {
                    GlassTable(
                        headers = listOf("列 1", "列 2", "列 3"),
                        rows = listOf(
                            listOf("内容 1", "内容 2", "内容 3"),
                            listOf("内容 4", "内容 5", "内容 6"),
                        ),
                        selectedRowIndex = 0,
                        modifier = Modifier.testTag("table"),
                    )
                }
            }
        }

        waitForIdle()
        val px = onNodeWithTag("table").captureToImage().toPixelMap()
        val tl = px[0, 0]
        val tr = px[px.width - 1, 0]
        assertTrue(
            tl.red < 0.02f && tl.green < 0.02f && tl.blue < 0.02f,
            "Top-left corner outside GlassTable squircle must stay pure black, got $tl",
        )
        assertTrue(
            tr.red < 0.02f && tr.green < 0.02f && tr.blue < 0.02f,
            "Top-right corner outside GlassTable squircle must stay pure black, got $tr",
        )
    }

    /**
     * Regression: System Back pressed inside a GlassScene must dismiss the topmost active
     * declarative overlay (Alert above Sheet) before leaking to the outer navigator/activity.
     */
    @Test
    fun systemBackDismissesTopmostHostedOverlayFirst() = runComposeUiTest {
        val navOwner = TestNavigationOwner()
        val sheetVisible = mutableStateOf(true)
        val alertVisible = mutableStateOf(true)

        setContent {
            CompositionLocalProvider(LocalNavigationEventDispatcherOwner provides navOwner) {
                GlassTheme(colors = lightColorScheme()) {
                    GlassUITheme(isDark = false) {
                        GlassScene(
                            modifier = Modifier.size(360.dp, 640.dp),
                            pageContent = {
                                Box(
                                    Modifier
                                        .fillMaxSize()
                                        .glassSheet(
                                            visible = sheetVisible.value,
                                            onDismissRequest = { sheetVisible.value = false },
                                            title = "Back Sheet",
                                        ) {
                                            Text("Sheet Body")
                                        }
                                        .glassAlert(
                                            visible = alertVisible.value,
                                            title = "Back Alert",
                                            message = "Confirm action",
                                            onConfirm = { alertVisible.value = false },
                                            onDismissRequest = { alertVisible.value = false },
                                        ),
                                )
                            },
                        )
                    }
                }
            }
        }

        waitForIdle()
        onNodeWithText("Back Alert").assertIsDisplayed()
        onNodeWithText("Back Sheet").assertIsDisplayed()

        // First Back dismisses the topmost Alert, leaving Sheet visible.
        runOnIdle { navOwner.input.backCompleted() }
        waitForIdle()
        assertEquals(false, alertVisible.value, "First Back must dismiss topmost Alert")
        assertEquals(true, sheetVisible.value, "Sheet beneath Alert must remain open after first Back")

        // Second Back dismisses the remaining Sheet.
        runOnIdle { navOwner.input.backCompleted() }
        waitForIdle()
        assertEquals(false, sheetVisible.value, "Second Back must dismiss remaining Sheet")
    }

    /**
     * Regression: Selecting an option in GlassPicker must dismiss the menu immediately on selection
     * without shifting/repositioning or flickering during an exit transition.
     */
    @Test
    fun glassPickerSelectionDismissesImmediatelyWithoutRepositioning() = runComposeUiTest {
        val selected = mutableStateOf(0)
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    GlassScene(
                        modifier = Modifier.size(320.dp, 420.dp),
                        pageContent = {
                            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                                GlassPicker(
                                    options = listOf("Alpha", "Beta", "Gamma"),
                                    selectedIndex = selected.value,
                                    onSelect = { selected.value = it },
                                )
                            }
                        },
                    )
                }
            }
        }

        waitForIdle()
        onNodeWithText("Alpha").performClick()
        waitForIdle()
        onNodeWithText("Gamma").assertIsDisplayed()

        // Pause clock to verify menu unmounts immediately on selection (no exit-shift frames).
        mainClock.autoAdvance = false
        onNodeWithText("Gamma").performClick()
        mainClock.advanceTimeByFrame()
        assertEquals(2, selected.value, "Selection must update to Gamma")
        onNodeWithText("Beta").assertDoesNotExist()
        mainClock.autoAdvance = true
        waitForIdle()
        onNodeWithText("Gamma").assertIsDisplayed()
    }
}
