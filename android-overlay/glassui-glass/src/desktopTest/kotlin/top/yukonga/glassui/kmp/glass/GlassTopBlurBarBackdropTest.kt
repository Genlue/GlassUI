// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import kotlin.math.roundToInt
import kotlin.test.Test
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassTopBlurBarBackdropTest {

    @Test
    fun capsuleAboveBlurBarSamplesTheFrostedBarInsteadOfTheRawPage() = runComposeUiTest {
        setContent {
            DialogTestHost {
                GlassTheme(colors = lightColorScheme()) {
                    val page = rememberLayerBackdrop()
                    Box(Modifier.size(400.dp, 300.dp)) {
                        // Alternating red/blue stripes: the frosted bar blends them, raw page does not.
                        Column(Modifier.matchParentSize().layerBackdrop(page)) {
                            repeat(10) { index ->
                                Box(
                                    Modifier
                                        .fillMaxWidth()
                                        .height(20.dp)
                                        .background(if (index % 2 == 0) Color.Red else Color.Blue),
                                )
                            }
                        }
                        GlassTopBlurBar(
                            backdrop = page,
                            blurRadius = 24f,
                            showDivider = false,
                            modifier = Modifier.align(Alignment.TopCenter),
                        ) {
                            val chromeBackdrop = LocalGlassChromeBackdrop.current
                            Box(Modifier.fillMaxWidth().height(80.dp), contentAlignment = Alignment.Center) {
                                if (chromeBackdrop == null) {
                                    Box(Modifier.size(44.dp).testTag("top-capsule"))
                                } else {
                                    // Raw sample of the provided chrome backdrop, no blur/tint of its own.
                                    Box(
                                        Modifier
                                            .size(44.dp)
                                            .drawBackdrop(backdrop = chromeBackdrop, shape = { CircleShape }, effects = {})
                                            .testTag("top-capsule"),
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
        val image = onRoot().captureToImage().toPixelMap()
        val bounds = onNodeWithTag("top-capsule").fetchSemanticsNode().boundsInRoot
        val cx = bounds.center.x.roundToInt()
        val cy = bounds.center.y.roundToInt()
        val capsule = image[cx, cy]
        // Same row, far left of the capsule: what the frosted bar actually paints there.
        val bar = image[(bounds.left - 24f).roundToInt().coerceAtLeast(2), cy]
        assertTrue(bar.red > 0.08f && bar.blue > 0.08f, "Frosted bar must blend the stripes, got $bar")
        assertTrue(
            kotlin.math.abs(capsule.red - bar.red) < 0.05f &&
                kotlin.math.abs(capsule.green - bar.green) < 0.05f &&
                kotlin.math.abs(capsule.blue - bar.blue) < 0.05f,
            "Capsule above the blur bar must sample the frosted bar (bar=$bar, capsule=$capsule)",
        )
    }
}
