// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.PathMeasure
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import kotlin.math.hypot
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class GlassCornerGeometryTest {
    @Test
    fun fullRadiusLiquidSquircleOutlineIsACircle() = runComposeUiTest {
        val density = Density(3f)
        val outline = LiquidSquircleShape(22.dp).createOutline(Size(132f, 132f), LayoutDirection.Ltr, density)
        val path = (outline as? Outline.Generic)?.path
        assertTrue(path != null)
        val measure = PathMeasure()
        measure.setPath(path, false)
        assertTrue(measure.length > 0f)
        var minRadius = Float.MAX_VALUE
        var maxRadius = 0f
        val center = Offset(66f, 66f)
        for (i in 0 until 720) {
            val point = measure.getPosition(measure.length * i / 720f)
            val radius = hypot(point.x - center.x, point.y - center.y)
            minRadius = minOf(minRadius, radius)
            maxRadius = maxOf(maxRadius, radius)
        }
        assertEquals(66f, minRadius, 0.5f)
        assertEquals(66f, maxRadius, 0.5f)
    }

    @Test
    fun glassConcentricShapeFollowsContainerRadius() = runComposeUiTest {
        val outer = 22.dp
        val shape = top.yukonga.glassui.kmp.material.glassConcentricShape(outer, 6.dp)
        val expected = LiquidGlassTokens.concentricRadius(outer, 6.dp).value
        assertEquals(expected, shape.topStart.toPx(Size(132f, 132f), Density(3f)) / 3f, 0.001f)
    }
}
