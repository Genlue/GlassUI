// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import kotlin.math.roundToInt
import kotlin.test.Test
import kotlin.test.assertTrue

/**
 * Guards the boundary rule: **clip only the glass / card background, never the content**.
 * A child whose press swell (or any scale/shadow) overflows the container silhouette must stay
 * visible outside the container's bounds instead of being truncated at the card edge.
 */
@OptIn(ExperimentalTestApi::class)
class GlassClipBoundaryTest {

    @Test
    fun glassCardDoesNotClipScaledChildAtCardEdge() = runComposeUiTest {
        setContent {
            GlassSurfaceHost {
                GlassCard(
                    modifier = Modifier.size(140.dp, 60.dp).testTag("card"),
                    insideMargin = PaddingValues(0.dp),
                ) {
                    Box(
                        Modifier
                            .fillMaxSize()
                            .graphicsLayer {
                                scaleX = 1.2f
                                scaleY = 1.2f
                            }
                            .background(Color.Green),
                    )
                }
            }
        }
        waitForIdle()
        val px = onNodeWithTag("root").captureToImage().toPixelMap()
        val card = onNodeWithTag("card").fetchSemanticsNode().boundsInRoot
        val outX = (card.left - 5f).roundToInt()
        val y = card.center.y.roundToInt()
        val sample = px[outX, y]
        assertTrue(
            sample.green > 0.5f && sample.red < 0.2f,
            "Scaled child of GlassCard must overflow the card silhouette; sample outside edge was $sample",
        )
        // Still red beyond the scaled child (scaled half-width = 14 dp beyond the card edge).
        val farSample = px[(card.left - 24f).roundToInt(), y]
        assertTrue(farSample.red > 0.8f && farSample.green < 0.2f, "Background outside the card must stay untouched: $farSample")
    }

    @Test
    fun formSectionDoesNotClipScaledChildAtSectionEdge() = runComposeUiTest {
        setContent {
            GlassSurfaceHost {
                GlassFormSection(
                    modifier = Modifier.fillMaxWidth().testTag("form"),
                ) {
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .height(48.dp)
                            .graphicsLayer {
                                scaleX = 1.25f
                                scaleY = 1.25f
                            }
                            .background(Color.Green),
                    )
                }
            }
        }
        waitForIdle()
        val px = onNodeWithTag("root").captureToImage().toPixelMap()
        val form = onNodeWithTag("form").fetchSemanticsNode().boundsInRoot
        val y = form.center.y.roundToInt()
        val sample = px[(form.left - 6f).roundToInt(), y]
        assertTrue(
            sample.green > 0.5f && sample.red < 0.2f,
            "Scaled child of GlassFormSection must overflow the section surrogate; sample outside edge was $sample",
        )
    }

    @Composable
    private fun GlassSurfaceHost(content: @Composable () -> Unit) {
        GlassTheme(colors = lightColorScheme()) {
            GlassUITheme(isDark = false) {
                Box(
                    modifier = Modifier.size(320.dp, 220.dp).background(Color.Red).testTag("root").padding(24.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    content()
                }
            }
        }
    }
}
