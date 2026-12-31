// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PixelMap
import androidx.compose.ui.graphics.luminance
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class LiquidAutoContrastTest {

    @Test
    fun lightModeHysteresisPreventsScrollOscillationFlicker() {
        val h = LiquidAutoContrastHysteresis(isDarkTheme = false, smoothingAlpha = 0.28f, minHoldMs = 240L)
        assertTrue(h.isLightBackground)

        // Rapid alternating light/dark content hovering around the threshold should never flip.
        var t = 0L
        repeat(20) { i ->
            val lum = if (i % 2 == 0) 0.12f else 0.30f
            val isLight = h.update(lum, t)
            assertTrue(isLight, "Oscillating luminance at step $i must stay latched to dark ink")
            t += 120L
        }
    }

    @Test
    fun lightModeFlipsOnSustainedDarkBackgroundAndRespectsHold() {
        val h = LiquidAutoContrastHysteresis(isDarkTheme = false, smoothingAlpha = 0.5f, minHoldMs = 240L)

        // Sustained dark pixels smoothly push EMA luminance below 0.14.
        var flipTime = -1L
        var t = 0L
        repeat(6) {
            if (flipTime < 0L && !h.update(0.05f, nowMs = t)) {
                flipTime = t
            }
            t += 60L
        }
        assertTrue(flipTime >= 0L, "Sustained dark background must flip to light ink")

        // Immediate bright spike inside minHoldMs (240ms) must be ignored.
        assertFalse(h.update(0.95f, nowMs = flipTime + 80L))
        assertFalse(h.update(0.95f, nowMs = flipTime + 160L))

        // Once hold expires and luminance stays bright above 0.28, flips back cleanly.
        assertTrue(h.update(0.95f, nowMs = flipTime + 260L))
    }

    @Test
    fun darkModeHysteresisStaysLightInkUnlessSustainedBrightGlare() {
        val h = LiquidAutoContrastHysteresis(isDarkTheme = true, smoothingAlpha = 0.35f, minHoldMs = 240L)
        assertFalse(h.isLightBackground)

        // Moderate gray (0.35) is inside dark mode hysteresis band -> stays light ink.
        var t = 0L
        repeat(8) {
            assertFalse(h.update(0.35f, t))
            t += 180L
        }

        // Sustained bright glare (> 0.42) eventually flips to dark ink.
        var flipped = false
        repeat(10) {
            if (h.update(0.90f, t)) flipped = true
            t += 180L
        }
        assertTrue(flipped, "Sustained bright glare in dark mode must flip to dark ink")

        // Reset restores theme default polarity immediately.
        h.reset(darkTheme = true)
        assertFalse(h.isLightBackground)
    }

    @Test
    fun sampleAverageLinearLuminanceReadsSubRectAndSkipsTransparentPixels() {
        val w = 10
        val h = 10
        // Left half dark, right half bright, all opaque except row 0 transparent.
        val buffer = IntArray(w * h) { idx ->
            val x = idx % w
            val y = idx / w
            if (y == 0) {
                0x00000000
            } else if (x < 5) {
                0xFF101010.toInt()
            } else {
                0xFFF0F0F0.toInt()
            }
        }
        val map = PixelMap(buffer = buffer, width = w, height = h, bufferOffset = 0, stride = w)

        val darkLum = sampleAverageLinearLuminance(map, 0f, 1f, 4f, 9f)
        val lightLum = sampleAverageLinearLuminance(map, 5f, 1f, 9f, 9f)
        val emptyLum = sampleAverageLinearLuminance(map, 0f, 0f, 9f, 0f)

        assertNotNull(darkLum)
        assertNotNull(lightLum)
        assertNull(emptyLum)
        assertTrue(darkLum < 0.05f, "Expected dark sub-rect luminance < 0.05, got $darkLum")
        assertTrue(lightLum > 0.80f, "Expected light sub-rect luminance > 0.80, got $lightLum")

        // Ensure Color helper matches expected linear luminance ballpark.
        assertEquals(Color.Black.luminance(), 0f, 0.001f)
    }
}
