// Copyright 2027, GlassUI contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.material

import androidx.compose.ui.graphics.Color
import top.yukonga.glassui.kmp.material.internal.DesignContractGenerated
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

class AppearanceContractTest {
    @Test
    fun defaultAccentPolicyPreservesFollowSystemFalse() {
        val env = ColorEnvironment()
        assertFalse(DesignContractGenerated.DEFAULT_FOLLOW_SYSTEM_ACCENT)
        assertEquals(DesignContractGenerated.DEFAULT_ACCENT, env.resolvedAccent())
    }

    @Test
    fun localTintOverridesProminentButNeverDestructive() {
        val customTint = Color(0xFF36D167L)
        val env = ColorEnvironment().withTint(customTint)

        val prominent = ComponentStyleResolver.resolve(
            ComponentSemantic.Prominent,
            ComponentInteractionState.Normal,
            env,
        )
        assertTrue(prominent.usesTint)
        assertEquals(customTint, prominent.background)

        val destructive = ComponentStyleResolver.resolve(
            ComponentSemantic.Destructive,
            ComponentInteractionState.Normal,
            env,
        )
        assertFalse(destructive.usesTint)
        assertEquals(env.status(StatusRole.Danger), destructive.background)
        assertNotEquals(customTint, destructive.background)
    }

    @Test
    fun foregroundHierarchyIsStrictlyDecreasing() {
        val env = ColorEnvironment()
        val a1 = env.foreground(ForegroundRole.Primary).alpha
        val a2 = env.foreground(ForegroundRole.Secondary).alpha
        val a3 = env.foreground(ForegroundRole.Tertiary).alpha
        val a4 = env.foreground(ForegroundRole.Quaternary).alpha
        val a5 = env.foreground(ForegroundRole.Quinary).alpha
        assertTrue(a1 > a2 && a2 > a3 && a3 > a4 && a4 > a5)
    }

    @Test
    fun reducedTransparencyOverridesClarityForStandardAndLiquidGlass() {
        val env = ColorEnvironment(transparency = TransparencyPreference.Reduced)

        val stdMat = StandardMaterial.UltraThin.resolve(env)
        assertTrue(stdMat.isReducedTransparencyFallback)
        assertEquals(0f, stdMat.blurDp)
        assertEquals(1f, stdMat.tintColor.alpha)

        val lg = LiquidGlassEffect.Clear
            .interactive(true)
            .tint(Color(0xFF3482FFL))
            .resolveSurface(GlassSurfaceRole.Chrome, clarity = 0f, env = env)
        assertEquals(0f, lg.blurDp)
        assertEquals(1f, lg.tintAlpha)
    }

    @Test
    fun increasedContrastForcesBorderAndFocusRing() {
        val env = ColorEnvironment(contrast = ContrastPreference.Increased)
        val style = ComponentStyleResolver.resolve(
            ComponentSemantic.Plain,
            ComponentInteractionState.Focused,
            env,
        )
        assertNotNull(style.border)
        assertNotNull(style.focusRing)
        assertTrue(style.contrastRatio >= DesignContractGenerated.HIGH_CONTRAST_MIN_CONTRAST)
    }

    @Test
    fun defaultGlassClarityMatchesDesignContract() {
        assertEquals(DesignContractGenerated.DEFAULT_GLASS_CLARITY, DefaultGlassClarity, 1e-4f)
        assertEquals(0.35f, DefaultGlassClarity, 1e-4f)
    }
}
