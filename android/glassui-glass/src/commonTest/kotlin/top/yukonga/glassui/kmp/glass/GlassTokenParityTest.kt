// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.resolveForEnvironment
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

class GlassTokenParityTest {
    @Test
    fun canonicalTokensMatchWindowsSourceOfTruth() {
        assertEquals(4f, LiquidGlassTokens.DefaultBlurRadius.value, absoluteTolerance = 0.001f)
        assertEquals(8f, LiquidGlassTokens.OverlayBlurRadius.value, absoluteTolerance = 0.001f)
        assertEquals(2f, LiquidGlassTokens.ClearBlurRadius.value, absoluteTolerance = 0.001f)
        assertEquals(0.24f, LiquidGlassTokens.LightTint.alpha, absoluteTolerance = 0.001f)
        assertEquals(0.24f, LiquidGlassTokens.DarkTint.alpha, absoluteTolerance = 0.001f)
        assertEquals(0.129412f, LiquidGlassTokens.DarkTint.red, absoluteTolerance = 0.001f)
        assertEquals(0.121569f, LiquidGlassTokens.DarkTint.green, absoluteTolerance = 0.001f)
        assertEquals(0.149020f, LiquidGlassTokens.DarkTint.blue, absoluteTolerance = 0.001f)
        assertEquals(1.392857f, LiquidGlassTokens.PillPressScale, absoluteTolerance = 0.0001f)
        assertEquals(1.2f, LiquidGlassTokens.TabPressScale, absoluteTolerance = 0.0001f)
    }

    @Test
    fun allTwelveCanonicalRolesArePresent() {
        assertEquals(12, GlassSurfaceRole.entries.size)
        assertEquals(
            listOf("DesktopWidget", "Chrome", "Sidebar", "ContextMenu", "Popover", "Modal", "Toast", "ControlLens", "TabBar", "Toolbar", "Inspector", "InputGlass"),
            GlassSurfaceRole.entries.map { it.name },
        )
    }

    @Test
    fun roleResolutionMatchesCanonicalRanges() {
        val chrome = GlassSurfaceRole.Chrome
        assertEquals(0f, chrome.blurMinDp)
        assertEquals(5f, chrome.blurMaxDp)
        assertEquals(26f, chrome.cornerRadiusDp)
        assertEquals(0.80f, chrome.tintMinLight)
        val resolvedChrome = chrome.resolve(clarity = 1f, isDark = false)
        assertEquals(5f, resolvedChrome.blurDp, absoluteTolerance = 0.001f)
        assertEquals(0.80f, resolvedChrome.tintAlpha, absoluteTolerance = 0.001f)
        val modal = GlassSurfaceRole.Modal.resolve(clarity = 0.5f, isDark = false)
        assertEquals(23f, modal.blurDp, absoluteTolerance = 0.001f)
        assertEquals(0.875f, modal.tintAlpha, absoluteTolerance = 0.001f)
        assertEquals(1.425f, modal.saturation, absoluteTolerance = 0.001f)
        val inactive = GlassSurfaceRole.Modal.resolve(clarity = 0.5f, isDark = false, appearsActive = false)
        assertEquals(0.875f * 0.85f, inactive.tintAlpha, absoluteTolerance = 0.001f)
    }

    @Test
    fun floatingRolesShareOneNeutralGreyTintFamily() {
        val floating = listOf(
            GlassSurfaceRole.Chrome,
            GlassSurfaceRole.ContextMenu,
            GlassSurfaceRole.Popover,
            GlassSurfaceRole.Modal,
            GlassSurfaceRole.Toast,
            GlassSurfaceRole.ControlLens,
            GlassSurfaceRole.TabBar,
            GlassSurfaceRole.Toolbar,
        )
        for (role in floating) {
            assertEquals(0xF2F2F7L, role.lightRgb, "$role light tint must stay in the unified neutral grey family")
            assertEquals(0x262629L, role.darkRgb, "$role dark tint must stay in the unified deep charcoal family")
        }
    }

    @Test
    fun reduceTransparencyCollapsesToSolidMatteWithoutEdgeOrRefraction() {
        val glass = GlassSurfaceRole.ControlLens.toLiquidGlass(isDark = false)
        val resolved = glass.resolveForEnvironment(
            isDark = false,
            clarity = 0.5f,
            appearsActive = true,
            reduceTransparency = true,
        )
        assertTrue(resolved.isSolidFallback)
        assertEquals(0.dp, resolved.blurRadius)
        assertEquals(0.dp, resolved.refractionAmount)
        assertEquals(1f, resolved.saturation)
        assertFalse(resolved.strokeEnabled)
        assertEquals(1f, resolved.tintColor.alpha, absoluteTolerance = 0.005f)
    }

    @Test
    fun roleBackedGlassResolvesClarityExactlyOnce() {
        val base = LiquidGlass.Overlay.withRole(GlassSurfaceRole.Modal)
        val half = base.resolveForEnvironment(false, 0.5f, appearsActive = true, reduceTransparency = false)
        val full = base.resolveForEnvironment(false, 1f, appearsActive = true, reduceTransparency = false)
        assertEquals(23f, half.blurRadius.value, absoluteTolerance = 0.001f)
        assertEquals(30f, full.blurRadius.value, absoluteTolerance = 0.001f)
        assertEquals(0.875f, half.tintColor.alpha, absoluteTolerance = 0.005f)
        assertEquals(0.97f, full.tintColor.alpha, absoluteTolerance = 0.005f)
        assertNotNull(base.role)
    }

    @Test
    fun inactiveWindowSoftensSpecularAndTintWithoutChangingHue() {
        val glass = LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome)
        val active = glass.resolveForEnvironment(isDark = false, clarity = 0.5f, appearsActive = true, reduceTransparency = false)
        val inactive = glass.resolveForEnvironment(isDark = false, clarity = 0.5f, appearsActive = false, reduceTransparency = false)
        assertEquals(1f, active.highlightFactor, absoluteTolerance = 0.001f)
        assertEquals(0.45f, inactive.highlightFactor, absoluteTolerance = 0.001f)
        assertEquals(active.tintColor.red, inactive.tintColor.red, absoluteTolerance = 0.001f)
        assertEquals(active.tintColor.hueLessAlpha(), inactive.tintColor.hueLessAlpha(), absoluteTolerance = 0.001f)
        assertTrue(inactive.tintColor.alpha < active.tintColor.alpha)
    }

    @Test
    fun everyRoleUsesCanonicalBlurEndpointsWithoutClaritySteps() {
        val expectedBlurAtHalf = mapOf(
            GlassSurfaceRole.DesktopWidget to 7f,
            GlassSurfaceRole.Chrome to 2.5f,
            GlassSurfaceRole.Sidebar to 14f,
            GlassSurfaceRole.ContextMenu to 12.75f,
            GlassSurfaceRole.Popover to 11.5f,
            GlassSurfaceRole.Modal to 23f,
            GlassSurfaceRole.Toast to 10f,
            GlassSurfaceRole.ControlLens to 0f,
            GlassSurfaceRole.TabBar to 5f,
            GlassSurfaceRole.Toolbar to 3f,
            GlassSurfaceRole.Inspector to 14f,
            GlassSurfaceRole.InputGlass to 3f,
        )
        assertEquals(GlassSurfaceRole.entries.toSet(), expectedBlurAtHalf.keys)
        for (role in GlassSurfaceRole.entries) {
            val mid = role.resolve(clarity = 0.5f, isDark = false)
            assertEquals(expectedBlurAtHalf.getValue(role), mid.blurDp, absoluteTolerance = 0.002f, "mid blur for $role")
            val start = role.resolve(clarity = 0f, isDark = false)
            val end = role.resolve(clarity = 1f, isDark = true)
            assertEquals(role.blurMinDp, start.blurDp, absoluteTolerance = 0.002f)
            assertEquals(role.blurMaxDp, end.blurDp, absoluteTolerance = 0.002f)
        }
    }

    @Test
    fun claritySweepIsContinuousForAllTwelveRoles() {
        val steps = 1000
        for (role in GlassSurfaceRole.entries) {
            for (isDark in listOf(false, true)) {
                var previousBlur = role.resolve(0f, isDark).blurDp
                var previousAlpha = role.resolve(0f, isDark).tintAlpha
                var previousRefraction = role.resolve(0f, isDark).refractionAmountDp
                var previousSaturation = role.resolve(0f, isDark).saturation
                for (step in 1..steps) {
                    val current = role.resolve(step / steps.toFloat(), isDark)
                    assertTrue(abs(current.blurDp - previousBlur) < 0.05f, "$role blur jumped at step $step")
                    assertTrue(abs(current.tintAlpha - previousAlpha) < 0.003f, "$role tint jumped at step $step")
                    assertTrue(abs(current.refractionAmountDp - previousRefraction) < 0.025f, "$role refraction jumped at step $step")
                    assertTrue(abs(current.saturation - previousSaturation) < 0.003f, "$role saturation jumped at step $step")
                    assertTrue(current.blurDp >= previousBlur - 0.0001f, "$role blur must be monotonic")
                    assertTrue(current.tintAlpha >= previousAlpha - 0.0001f, "$role tint must be monotonic")
                    previousBlur = current.blurDp
                    previousAlpha = current.tintAlpha
                    previousRefraction = current.refractionAmountDp
                    previousSaturation = current.saturation
                }
            }
        }
    }

    @Test
    fun adHocClarityTintNeverIncreasesOpacityAtLowClarity() {
        val tints = listOf(Color.Transparent, Color.White.copy(alpha = 0.12f), Color.White.copy(alpha = 0.24f), Color.White.copy(alpha = 0.78f))
        for (base in tints) {
            for (isDark in listOf(false, true)) {
                var previous = 0f
                for (step in 0..1000) {
                    val alpha = LiquidGlassTokens.resolveClarityTint(base, step / 1000f, isDark).alpha
                    assertTrue(alpha >= previous - 0.0001f, "tint $base jumped backwards at clarity ${step / 1000f}: $previous -> $alpha")
                    if (base.alpha == 0f) assertEquals(0f, alpha, absoluteTolerance = 0.005f)
                    previous = alpha
                }
            }
        }
        assertEquals(0.054f, LiquidGlassTokens.resolveClarityTint(Color.White.copy(alpha = 0.12f), 0f, false).alpha, absoluteTolerance = 0.002f)
    }

    @Test
    fun adHocClarityBlurIsMonotonicAndContinuous() {
        var previous = LiquidGlassTokens.resolveClarityBlur(4.dp, 0f).value
        assertEquals(2.2f, previous, absoluteTolerance = 0.001f)
        for (step in 1..1000) {
            val current = LiquidGlassTokens.resolveClarityBlur(4.dp, step / 1000f).value
            assertTrue(current >= previous - 0.0001f, "blur jumped backwards at step $step")
            assertTrue(current - previous < 0.012f, "blur step too large at step $step: $previous -> $current")
            previous = current
        }
        assertEquals(8.6f, previous, absoluteTolerance = 0.001f)
    }
}

private fun androidx.compose.ui.graphics.Color.hueLessAlpha(): Float = red + green * 0.01f + blue * 0.0001f
