// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.material

import androidx.compose.ui.unit.dp
import kotlin.math.cos
import kotlin.math.sin
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class LiquidSquircleCornerTest {
    @Test
    fun fullRadiusAppleGlassFieldBoundaryIsACircle() {
        val radius = 22f
        for (degrees in 0..90 step 15) {
            val angle = degrees * kotlin.math.PI.toFloat() / 180f
            val x = radius * cos(angle)
            val y = radius * sin(angle)
            assertEquals(
                0f,
                appleGlassRoundedField(x, y, radius, radius, radius),
                0.05f,
                "full-radius corner field must collapse to |pt| = r at $degrees deg",
            )
            assertTrue(appleGlassRoundedField(x * 1.1f, y * 1.1f, radius, radius, radius) > 0.5f)
            assertTrue(appleGlassRoundedField(x * 0.9f, y * 0.9f, radius, radius, radius) < -0.5f)
        }
    }

    @Test
    fun concentricRadiusFollowsContainerAndClampsToInnerSize() {
        assertEquals(15.8f, LiquidGlassTokens.concentricRadius(21.8.dp, 6.dp, 36.dp).value, 0.001f)
        assertEquals(15f, LiquidGlassTokens.concentricRadius(25.dp, 10.dp).value, 0.001f)
        assertEquals(0f, LiquidGlassTokens.concentricRadius(10.dp, 14.dp).value, 0.001f)
        assertEquals(8.dp, LiquidGlassTokens.concentricRadius(22.dp, 14.dp, 28.dp))
    }
}
