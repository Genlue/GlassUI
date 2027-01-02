// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.BackdropEffectScope
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.material.DefaultRuntimeShaderCache
import top.yukonga.glassui.kmp.material.GlassDefaults
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.LocalRuntimeShaderCache
import top.yukonga.glassui.kmp.material.RuntimeShader
import top.yukonga.glassui.kmp.material.RuntimeShaderCache
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class BackdropShaderCacheTest {
    @Test
    fun replacingCacheKeepsEffectStateObserved() = runComposeUiTest {
        val firstCache = RecordingShaderCache()
        val replacement = RecordingShaderCache()
        val cache = mutableStateOf<RuntimeShaderCache>(firstCache)
        val effectValue = mutableIntStateOf(1)
        val effects: BackdropEffectScope.() -> Unit = {
            obtainRuntimeShader(
                "effect-${effectValue.intValue}",
                "half4 main(float2 coord) { return half4(1.0); }",
            )
        }

        setContent {
            CompositionLocalProvider(LocalRuntimeShaderCache provides cache.value) {
                Box(Modifier.size(96.dp).drawBackdrop(rememberLayerBackdrop(), { RectangleShape }, effects))
            }
        }

        onRoot().captureToImage()
        runOnIdle {
            assertEquals("effect-1", firstCache.lastKey)
            cache.value = replacement
        }
        onRoot().captureToImage()
        runOnIdle {
            assertEquals("effect-1", replacement.lastKey)
            effectValue.intValue = 2
        }
        onRoot().captureToImage()
        runOnIdle { assertEquals("effect-2", replacement.lastKey) }
    }

    @Test
    fun replacingCacheRebuildsGlassMaterialEffects() = runComposeUiTest {
        val firstCache = RecordingShaderCache()
        val replacement = RecordingShaderCache()
        val cache = mutableStateOf<RuntimeShaderCache>(firstCache)
        val material = LiquidGlassEffect(blurRadius = 0.dp, tint = Color.Red)

        setContent {
            val backdrop = rememberLayerBackdrop()
            CompositionLocalProvider(LocalRuntimeShaderCache provides cache.value) {
                Box(
                    Modifier.size(96.dp).glassEffect(
                        backdrop = backdrop,
                        shape = LiquidSquircleShape(16.dp),
                        effect = material,
                        alpha = 1f,
                    ),
                )
            }
        }

        // AppleGlass vibrancy is a `ColorControls` runtime shader (the legacy tint-blend shader
        // has been removed); rebuilding the effect must re-obtain it from the active cache.
        val vibrancyKey = "ColorControls"
        onRoot().captureToImage()
        runOnIdle {
            assertTrue(firstCache.keys.contains(vibrancyKey), "Expected vibrancy shader in ${firstCache.keys}")
            cache.value = replacement
        }
        onRoot().captureToImage()
        runOnIdle {
            assertTrue(replacement.keys.contains(vibrancyKey), "Replacement cache must rebuild effects: ${replacement.keys}")
        }
    }

    private class RecordingShaderCache : RuntimeShaderCache {
        private val cache = DefaultRuntimeShaderCache()
        val keys = mutableSetOf<String>()
        var lastKey: String? = null
            private set

        override fun obtainRuntimeShader(key: String, string: String): RuntimeShader {
            keys.add(key)
            lastKey = key
            return cache.obtainRuntimeShader(key, string)
        }
    }
}
