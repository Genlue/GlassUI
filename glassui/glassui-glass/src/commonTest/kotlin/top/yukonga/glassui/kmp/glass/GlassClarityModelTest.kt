// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import kotlin.test.Test
import kotlin.test.assertEquals

/**
 * Locks the global clarity model: clarity is a blur + veil knob (mirrors Windows
 * `ThemeConfig.set_glass_clarity`), `0.5f` is the canonical neutral point.
 */
class GlassClarityModelTest {

    @Test
    fun clarityScalesBlurRadiusAroundNeutralPoint() {
        assertEquals(4f * 0.55f, LiquidGlassTokens.resolveClarityBlur(4.dp, 0f).value, 0.01f)
        assertEquals(4f, LiquidGlassTokens.resolveClarityBlur(4.dp, 0.5f).value, 0.01f)
        assertEquals(4f * 2.15f, LiquidGlassTokens.resolveClarityBlur(4.dp, 1f).value, 0.01f)
        // Zero blur stays crisp regardless of clarity.
        assertEquals(0f, LiquidGlassTokens.resolveClarityBlur(0.dp, 0f).value, 0f)
        assertEquals(0f, LiquidGlassTokens.resolveClarityBlur(0.dp, 1f).value, 0f)
        // Clamped outside 0..1.
        assertEquals(
            LiquidGlassTokens.resolveClarityBlur(4.dp, 1f).value,
            LiquidGlassTokens.resolveClarityBlur(4.dp, 3f).value,
            1e-4f,
        )
    }

    @Test
    fun clarityScalesVeilAlphaAroundNeutralPoint() {
        val base = Color.White.copy(alpha = 0.78f)
        val low = LiquidGlassTokens.resolveClarityTint(base, 0f, isDark = false)
        val neutral = LiquidGlassTokens.resolveClarityTint(base, 0.5f, isDark = false)
        val lightHigh = LiquidGlassTokens.resolveClarityTint(base, 1f, isDark = false)
        val darkHigh = LiquidGlassTokens.resolveClarityTint(base, 1f, isDark = true)
        assertEquals((0.78f * 0.45f), low.alpha, 3e-3f)
        assertEquals(base.alpha, neutral.alpha, 2e-3f)
        assertEquals(0.92f, lightHigh.alpha, 2e-3f)
        assertEquals(0.90f, darkHigh.alpha, 2e-3f)
    }
}
