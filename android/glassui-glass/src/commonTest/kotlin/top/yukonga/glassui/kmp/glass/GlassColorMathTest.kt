// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.ui.graphics.Color
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class GlassColorMathTest {
    @Test
    fun hsvRoundTripPreservesPrimaryColorsAndAlpha() {
        val colors = listOf(
            Color(0xFFFF0000),
            Color(0xFF00FF00),
            Color(0xFF0000FF),
            Color(0xFFFFB21D),
            Color(0x803482FF),
            Color(0xFF5A5A5E),
        )
        for (source in colors) {
            val hsv = source.toGlassHsv()
            val roundTrip = glassColorFromHsv(hsv.hue, hsv.saturation, hsv.value, hsv.alpha)
            assertTrue(abs(source.red - roundTrip.red) < 0.01f, "red $source -> $roundTrip")
            assertTrue(abs(source.green - roundTrip.green) < 0.01f, "green $source -> $roundTrip")
            assertTrue(abs(source.blue - roundTrip.blue) < 0.01f, "blue $source -> $roundTrip")
            assertTrue(abs(source.alpha - roundTrip.alpha) < 0.01f, "alpha $source -> $roundTrip")
        }
    }

    @Test
    fun hueOfAchromaticColorsDoesNotOverwriteChromaticHue() {
        assertEquals(0f, Color.Gray.toGlassHsv().hue)
        assertEquals(60f, Color.Yellow.toGlassHsv().hue, absoluteTolerance = 0.01f)
        assertEquals(240f, Color.Blue.toGlassHsv().hue, absoluteTolerance = 0.01f)
    }

    @Test
    fun hexFormattingAndParsingAcceptSixAndEightDigits() {
        assertEquals("#3482FF", Color(0xFF3482FF).toGlassHex())
        assertEquals("#3482FF80", Color(0x803482FF).toGlassHex(includeAlpha = true))
        assertEquals(Color(0xFF3482FF), parseGlassHexColor("#3482ff"))
        assertEquals(Color(0xFF3482FF), parseGlassHexColor("3482FF"))
        assertEquals(Color(0x803482FF), parseGlassHexColor("#3482FF80"))
        assertEquals(Color(0xFFFF0000), parseGlassHexColor("#F00"))
        assertNull(parseGlassHexColor("#12"))
        assertNull(parseGlassHexColor("#GGGGGG"))
        assertNotNull(parseGlassHexColor(" #AABBCC "))
    }

    @Test
    fun colorPickerLabelsDefaultToLocaleNeutralEnglish() {
        val labels = GlassColorPickerLabels()
        assertEquals("Color", labels.title)
        assertEquals("Eyedropper", labels.eyedropper)
        assertEquals("Hex color", labels.hex)
    }
}
