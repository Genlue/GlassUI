// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipe
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.basic.TextButton
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.layout.BottomSheetSurfaceScope
import top.yukonga.glassui.kmp.layout.SheetMotion
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.overlay.OverlayBottomSheet
import top.yukonga.glassui.kmp.theme.ColorSchemeMode
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.ThemeController
import top.yukonga.glassui.kmp.theme.darkColorScheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassBottomSheetSurfaceTest {

    @Test
    fun fallbackSeparatesTheSheetFromItsDefaultCards() = runComposeUiTest {
        val progressiveBlur = mutableStateOf(false)
        val theme = mutableStateOf(ThemeController(ColorSchemeMode.Light))
        setContent {
            GlassTheme(controller = theme.value) {
                DialogTestHost {
                    GlassBottomSheet(
                        onDismissRequest = {},
                        show = true,
                        backdrop = null,
                        progressiveBlur = progressiveBlur.value,
                        modifier = Modifier.testTag("sheet"),
                    ) { padding ->
                        Box(Modifier.fillMaxWidth().padding(padding).padding(24.dp)) {
                            GlassCard(Modifier.fillMaxWidth().testTag("card")) {
                                Box(Modifier.height(80.dp))
                            }
                        }
                    }
                }
            }
        }
        for (progressive in listOf(false, true)) {
            runOnIdle { progressiveBlur.value = progressive }
            val sheet = onNodeWithTag("sheet").captureToImage().toPixelMap()
            val card = onNodeWithTag("card").captureToImage().toPixelMap()
            assertColorNear(Color(0xFFF7F7F7), sheet[8, sheet.height - 8])
            assertColorNear(Color.White, card[card.width / 2, card.height / 2])
        }
        runOnIdle { theme.value = ThemeController(ColorSchemeMode.Dark) }
        val sheet = onNodeWithTag("sheet").captureToImage().toPixelMap()
        val card = onNodeWithTag("card").captureToImage().toPixelMap()
        val sheetColor = sheet[8, sheet.height - 8]
        val cardColor = card[card.width / 2, card.height / 2]
        assertColorNear(darkColorScheme().background, sheetColor)
        assertTrue(cardColor.luminance() > sheetColor.luminance(), "Expected a lighter dark-theme card, got card=$cardColor, sheet=$sheetColor")
    }

    @Test
    fun fallbackReplacesTheFillRoundsOnlyTheTopAndRetainsDismissal() = runComposeUiTest {
        val show = mutableStateOf(true)
        val allowDismiss = mutableStateOf(false)
        val owner = TestNavigationOwner()
        var finished = 0
        var scope: BottomSheetSurfaceScope? = null
        val fill = Color(0xFF326498)
        setContent {
            DialogTestHost(owner) {
                val surface = glassBottomSheetSurface(null, containerColor = fill)
                OverlayBottomSheet(
                    show = show.value,
                    modifier = Modifier.testTag("sheet"),
                    sheetMaxWidth = 340.dp,
                    outsideMargin = DpSize(0.dp, 0.dp),
                    insideMargin = DpSize(24.dp, 0.dp),
                    cornerRadius = 44.dp,
                    backgroundColor = Color.Red,
                    allowDismiss = allowDismiss.value,
                    onDismissRequest = { show.value = false },
                    onDismissFinished = { finished++ },
                    surface = {
                        if (!isOverscroll) scope = this
                        surface(this)
                    },
                ) {
                    Box(Modifier.height(80.dp))
                    TextButton("Close", onClick = { show.value = false })
                }
            }
        }
        waitForIdle()
        val pixels = onNodeWithTag("sheet").captureToImage().toPixelMap()
        assertEquals(44.dp, scope?.cornerRadius)
        // The AppleGlass-17 edge is now mandatory on the fallback surface too, so sample a little
        // further inside the sheet instead of the rim highlight band.
        assertColorNear(fill, pixels[60, pixels.height / 2])
        assertTrue(pixels[1, 1] != fill)
        // The rim now carries the AppleGlass edge on the bottom as well; check the flat interior.
        assertColorNear(fill, pixels[60, pixels.height - 60])
        runOnIdle { owner.input.backCompleted() }
        waitForIdle()
        onNodeWithText("Close").assertExists()
        assertEquals(0, finished)
        onNodeWithText("Close").performClick()
        waitForIdle()
        assertEquals(1, finished)
        runOnIdle {
            allowDismiss.value = true
            show.value = true
        }
        waitForIdle()
        runOnIdle { owner.input.backCompleted() }
        waitForIdle()
        onNodeWithText("Close").assertDoesNotExist()
        assertEquals(2, finished)
    }

    @Test
    fun lightSheetUsesTheSharedDialogMaterial() = assertMaterial(isDark = false)

    @Test
    fun darkSheetUsesTheSharedDialogMaterial() = assertMaterial(isDark = true)

    private fun assertMaterial(isDark: Boolean) = runComposeUiTest {
        val dim = mutableStateOf(true)
        var scope: BottomSheetSurfaceScope? = null
        setContent {
            DialogTestHost {
                GlassTheme(colors = if (isDark) darkColorScheme() else lightColorScheme()) {
                    val backdrop = rememberLayerBackdrop()
                    Box(Modifier.fillMaxSize().layerBackdrop(backdrop).drawBehind { drawRect(Color(0xFF808080)) })
                    val surface = glassBottomSheetSurface(backdrop)
                    OverlayBottomSheet(
                        show = true,
                        modifier = Modifier.testTag("sheet"),
                        title = "Glass Bottom Sheet",
                        sheetMaxWidth = 340.dp,
                        outsideMargin = DpSize(0.dp, 0.dp),
                        enableWindowDim = dim.value,
                        dimColor = GlassBottomSheetDefaults.ScrimColor,
                        surface = {
                            scope = this
                            surface(this)
                        },
                    ) {
                        Box(Modifier.fillMaxWidth().height(160.dp))
                        GlassDialogButton(onClick = {}, modifier = Modifier.fillMaxWidth(), role = GlassDialogButtonRole.Primary) {
                            Text("Done", style = GlassTheme.textStyles.button)
                        }
                    }
                }
            }
        }
        waitForIdle()
        val pixels = onNodeWithTag("sheet").captureToImage().toPixelMap()
        val dimmed = GlassBottomSheetDefaults.ScrimColor.compositeOver(Color(0xFF808080))
        val center = pixels[pixels.width / 2, pixels.height / 2]
        assertTrue(center.alpha > 0.8f, "Sheet material must be visible over the dimmed scene")
        // Neutral grey AppleGlass face (#F2F2F7) shifts the blue lens fringe a few LSB vs. the old white veil.
        assertColorNear(center, pixels[8, pixels.height / 2], tolerance = 8f / 255f)
        assertEquals(GlassBottomSheetDefaults.ScrimColor, scope?.scrimColor?.value)
        runOnIdle { dim.value = false }
        waitForIdle()
        val undimmed = onNodeWithTag("sheet").captureToImage().toPixelMap()
        // AppleGlass face + role veil attenuate the scrim further than the old flat tint, yet the
        // dimmer must still visibly darken the surface.
        assertTrue(undimmed[undimmed.width / 2, undimmed.height / 2].red > center.red + 0.004f)
        assertEquals(Color.Transparent, scope?.scrimColor?.value)
    }

    @Test
    fun sceneStaysScreenAlignedAsTheSheetSlidesIn() = runComposeUiTest {
        mainClock.autoAdvance = false
        val show = mutableStateOf(false)
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                Box(
                    Modifier.fillMaxSize().layerBackdrop(backdrop).drawBehind {
                        drawRect(Brush.verticalGradient(listOf(Color.Red, Color.Blue)))
                    },
                )
                OverlayBottomSheet(
                    show = show.value,
                    modifier = Modifier.testTag("sheet"),
                    sheetMaxWidth = 340.dp,
                    outsideMargin = DpSize(0.dp, 0.dp),
                    enableWindowDim = false,
                    motion = SheetMotion.Glass,
                    surface = glassBottomSheetSurface(
                        backdrop,
                        material = LiquidGlassEffect(blurRadius = 0.dp, tint = Color.Transparent, refractionHeight = 0.dp, refractionAmount = 0.dp),
                    ),
                ) {
                    Box(Modifier.height(280.dp))
                }
            }
        }
        waitForIdle()
        val clean = onRoot().captureToImage().toPixelMap()
        val x = clean.width / 2
        val y = clean.height - 40
        runOnIdle { show.value = true }
        mainClock.advanceTimeBy(96)
        waitForIdle()
        val openingTop = onNodeWithTag("sheet").fetchSemanticsNode().boundsInRoot.top
        val opening = onRoot().captureToImage().toPixelMap()
        mainClock.advanceTimeBy(1000)
        waitForIdle()
        val restingTop = onNodeWithTag("sheet").fetchSemanticsNode().boundsInRoot.top
        assertTrue(openingTop > restingTop + 10f, "Sample the moving sheet, not its resting frame")
        val resting = onRoot().captureToImage().toPixelMap()
        // The glass samples the backdrop in screen coordinates: the same pixel stays locked in place
        // while the sheet slides over it (a local-space backdrop would shift with the sheet).
        assertColorNear(opening[x, y], resting[x, y], tolerance = 4f / 255f)
        assertTrue(
            kotlin.math.abs(resting[x, y].blue - clean[x, y].blue) > 0.02f ||
                kotlin.math.abs(resting[x, y].red - clean[x, y].red) > 0.02f,
            "The sheet must cover the sample point and apply its vibrancy material",
        )
    }

    @Test
    fun upwardOverscrollUsesTheMaterialAndDownwardDragStillDismisses() = runComposeUiTest {
        val show = mutableStateOf(true)
        var finished = 0
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                Box(Modifier.fillMaxSize().layerBackdrop(backdrop).drawBehind { drawRect(Color(0xFF808080)) })
                val surface = glassBottomSheetSurface(backdrop)
                OverlayBottomSheet(
                    show = show.value,
                    modifier = Modifier.testTag("sheet"),
                    sheetMaxWidth = 340.dp,
                    outsideMargin = DpSize(0.dp, 0.dp),
                    backgroundColor = Color.Red,
                    dimColor = GlassBottomSheetDefaults.ScrimColor,
                    onDismissRequest = { show.value = false },
                    onDismissFinished = { finished++ },
                    surface = surface,
                ) {
                    Box(Modifier.height(240.dp))
                }
            }
        }
        waitForIdle()
        val sheet = onNodeWithTag("sheet")
        // Exercise the actual drag/elastic-fill pipeline, rather than an interaction indication.
        sheet.performTouchInput {
            down(Offset(centerX, 12f))
            moveBy(Offset(0f, -180f), delayMillis = 120)
        }
        waitForIdle()
        val pixels = onRoot().captureToImage().toPixelMap()
        val dimmed = GlassBottomSheetDefaults.ScrimColor.compositeOver(Color(0xFF808080))
        assertTrue(pixels[pixels.width / 2, pixels.height - 2].alpha > 0.8f)
        sheet.performTouchInput { up() }
        waitForIdle()
        assertEquals(0, finished)
        sheet.performTouchInput {
            swipe(start = Offset(centerX, 12f), end = Offset(centerX, height - 2f), durationMillis = 300)
        }
        waitForIdle()
        sheet.assertDoesNotExist()
        assertEquals(1, finished)
    }

    @Test
    fun upwardOverscrollBlursNonUniformBackdropSeamlessly() = runComposeUiTest {
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                Box(
                    Modifier.fillMaxSize().layerBackdrop(backdrop).drawBehind {
                        drawRect(Color(0xFF808080))
                        drawRect(Color.Red, topLeft = Offset(0f, size.height - 20f), size = androidx.compose.ui.geometry.Size(size.width, 20f))
                    },
                )
                OverlayBottomSheet(
                    show = true,
                    modifier = Modifier.testTag("sheet"),
                    sheetMaxWidth = 340.dp,
                    outsideMargin = DpSize(0.dp, 0.dp),
                    dimColor = GlassBottomSheetDefaults.ScrimColor,
                    surface = glassBottomSheetSurface(backdrop),
                ) {
                    Box(Modifier.height(240.dp))
                }
            }
        }
        waitForIdle()
        val sheet = onNodeWithTag("sheet")
        sheet.performTouchInput {
            down(Offset(centerX, 12f))
            moveBy(Offset(0f, -200f), delayMillis = 120)
        }
        waitForIdle()
        val pixels = onRoot().captureToImage().toPixelMap()
        val x = pixels.width / 2
        // Sample just below the red strip's top edge so the 8 dp AppleGlass blur mixes the grey
        // backdrop above into the overscroll strip (the strip is only 20 px tall).
        val overscrollPixel = pixels[x, pixels.height - 18]
        assertTrue(
            overscrollPixel.green > 0.42f,
            "Expected overscroll strip to blur with backdrop above, got $overscrollPixel",
        )
    }
}
