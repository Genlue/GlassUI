// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlin.test.Test
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassClarityBlurTest {

    @Test
    fun clarityDrivesBlurAndVeilThroughGlassEffect() = runComposeUiTest {
        val clarity = mutableFloatStateOf(0f)
        setContent {
            DialogTestHost {
                GlassTheme(colors = lightColorScheme()) {
                    val page = rememberLayerBackdrop()
                    Box(Modifier.size(300.dp, 140.dp)) {
                        Column(Modifier.matchParentSize().layerBackdrop(page)) {
                            repeat(7) { index ->
                                Box(
                                    Modifier
                                        .fillMaxWidth()
                                        .height(20.dp)
                                        .background(if (index % 2 == 0) Color(0xFF1E5BFF) else Color(0xFFFF3B30)),
                                )
                            }
                        }
                        GlassUITheme(clarity = clarity.floatValue) {
                            // Blur radius is scaled by clarity: 0 = crisp (0.55x), 1 = frosty (2.15x).
                            Box(
                                Modifier
                                    .padding(start = 60.dp, top = 50.dp)
                                    .size(160.dp, 40.dp)
                                    .glassEffect(
                                        effect = LiquidGlassEffect(
                                            blurRadius = 8.dp,
                                            saturation = 1f,
                                            refractionHeight = 0.dp,
                                            refractionAmount = 0.dp,
                                        ),
                                        shape = RectangleShape,
                                        backdrop = page,
                                        showShadow = false,
                                    )
                                    .testTag("clarity-lens"),
                            )
                        }
                    }
                }
            }
        }
        fun centerColor(): Color {
            val image = onRoot().captureToImage().toPixelMap()
            val bounds = onNodeWithTag("clarity-lens").fetchSemanticsNode().boundsInRoot
            return image[bounds.center.x.roundToInt(), bounds.center.y.roundToInt()]
        }

        val clearest = centerColor()
        runOnIdle { clarity.floatValue = 1f }
        waitForIdle()
        val tinted = centerColor()
        assertTrue(
            abs(tinted.green - clearest.green) > 0.2f && abs(tinted.blue - clearest.blue) > 0.15f,
            "Global clarity must drive blur + veil through glassEffect (clear=$clearest, tinted=$tinted)",
        )
        assertTrue(
            minOf(tinted.red, tinted.green, tinted.blue) > 0.70f,
            "Tinted clarity must bake in the AppleGlass-17 bright veil (clarity=1.0 -> fillA=0.5): $tinted",
        )
        assertTrue(
            minOf(clearest.red, clearest.green, clearest.blue) < 0.75f,
            "Clearest clarity must stay translucent instead of frosted white: $clearest",
        )
    }
}
