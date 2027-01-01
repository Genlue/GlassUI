// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Search
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassNavigationBlurTest {
    @Test
    fun disablingSamplingUsesSolidThemeFillAndKeepsSelection() = runComposeUiTest {
        val blurEnabled = mutableStateOf(true)
        val selected = mutableIntStateOf(0)
        var fallback = Color.Unspecified
        setContent {
            DialogTestHost {
                val backdrop = rememberLayerBackdrop()
                fallback = GlassTheme.colorScheme.surfaceContainer
                Box(Modifier.size(360.dp, 120.dp)) {
                    Box(Modifier.fillMaxSize().layerBackdrop(backdrop).background(Color.Red))
                    GlassNavigationBar(
                        items = listOf(
                            GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Home"),
                            GlassNavigationItem(GlassIcons.Symbol.Search.toImageVector(), "Settings"),
                        ),
                        selectedIndex = selected.intValue,
                        onSelect = { selected.intValue = it },
                        backdrop = if (blurEnabled.value) backdrop else null,
                        modifier = Modifier.testTag("bar"),
                        defaultWindowInsetsPadding = false,
                        shadow = null,
                        material = null,
                        indicatorColor = Color.Transparent,
                        indicatorPressedColor = Color.Transparent,
                    )
                }
            }
        }
        // The capsule hugs its two tabs on the leading edge; capture the capsule itself.
        val capsule = SemanticsMatcher.keyIsDefined(SemanticsProperties.SelectableGroup)
        val before = onNode(capsule).fetchSemanticsNode().boundsInRoot
        val sampled = onNode(capsule).captureToImage().toPixelMap()
        val sampledCenter = sampled[sampled.width / 2, sampled.height / 2]
        assertTrue(sampledCenter.red > sampledCenter.blue + 0.05f, "Chrome glass must sample the red backdrop: $sampledCenter")
        runOnIdle { blurEnabled.value = false }
        val solid = onNode(capsule).captureToImage().toPixelMap()
        assertColorNear(fallback, solid[solid.width / 2, solid.height / 2])
        assertEquals(before, onNode(capsule).fetchSemanticsNode().boundsInRoot)
        onNodeWithContentDescription("Settings").performTouchInput { click() }
        onNodeWithContentDescription("Settings").assertIsSelected()
        runOnIdle { blurEnabled.value = true }
        onNodeWithContentDescription("Settings").assertIsSelected()
        val restored = onNode(capsule).captureToImage().toPixelMap()
        val restoredCenter = restored[restored.width / 2, restored.height / 2]
        assertColorNear(sampledCenter, restoredCenter)
        assertEquals(1, selected.intValue)
    }
}
