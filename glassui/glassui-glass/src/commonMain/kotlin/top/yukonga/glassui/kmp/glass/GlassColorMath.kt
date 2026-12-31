// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.ui.graphics.Color
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min

/** Localizable strings / accessibility labels for [GlassColorPicker] (English defaults keep the library locale-neutral). */
data class GlassColorPickerLabels(
    val title: String = "Color",
    val presets: String = "Presets",
    val hue: String = "Hue",
    val saturation: String = "Saturation",
    val brightness: String = "Brightness",
    val alpha: String = "Opacity",
    val hex: String = "Hex color",
    val eyedropper: String = "Eyedropper",
    val eyedropperHint: String = "Tap a swatch to sample its color",
    val red: String = "Red",
    val green: String = "Green",
    val blue: String = "Blue",
)

/** Hue in `0..360`, saturation / value / alpha in `0..1`. */
internal data class GlassHsvColor(
    val hue: Float,
    val saturation: Float,
    val value: Float,
    val alpha: Float,
)

internal fun Color.toGlassHsv(): GlassHsvColor {
    val r = red.coerceIn(0f, 1f)
    val g = green.coerceIn(0f, 1f)
    val b = blue.coerceIn(0f, 1f)
    val maxChannel = max(r, max(g, b))
    val minChannel = min(r, min(g, b))
    val delta = maxChannel - minChannel
    val hue = when {
        delta <= 0.00001f -> 0f
        maxChannel == r -> 60f * (((g - b) / delta) % 6f)
        maxChannel == g -> 60f * (((b - r) / delta) + 2f)
        else -> 60f * (((r - g) / delta) + 4f)
    }.let { if (it < 0f) it + 360f else it }
    return GlassHsvColor(
        hue = hue.coerceIn(0f, 360f),
        saturation = if (maxChannel <= 0.00001f) 0f else delta / maxChannel,
        value = maxChannel,
        alpha = alpha.coerceIn(0f, 1f),
    )
}

internal fun glassColorFromHsv(hue: Float, saturation: Float, value: Float, alpha: Float = 1f): Color {
    val h = ((hue % 360f) + 360f) % 360f
    val s = saturation.coerceIn(0f, 1f)
    val v = value.coerceIn(0f, 1f)
    val c = v * s
    val x = c * (1f - abs((h / 60f) % 2f - 1f))
    val m = v - c
    val (r1, g1, b1) = when {
        h < 60f -> Triple(c, x, 0f)
        h < 120f -> Triple(x, c, 0f)
        h < 180f -> Triple(0f, c, x)
        h < 240f -> Triple(0f, x, c)
        h < 300f -> Triple(x, 0f, c)
        else -> Triple(c, 0f, x)
    }
    return Color(
        red = (r1 + m).coerceIn(0f, 1f),
        green = (g1 + m).coerceIn(0f, 1f),
        blue = (b1 + m).coerceIn(0f, 1f),
        alpha = alpha.coerceIn(0f, 1f),
    )
}

internal fun Color.toGlassHex(includeAlpha: Boolean = alpha < 0.999f): String {
    fun channel(value: Float): String = (value * 255f).toInt().coerceIn(0, 255).toString(16).padStart(2, '0')
    val base = "#${channel(red)}${channel(green)}${channel(blue)}".uppercase()
    return if (includeAlpha) base + channel(alpha).uppercase() else base
}

/** Parses `#RGB`, `#RRGGBB` and `#RRGGBBAA` (leading `#` optional). Returns `null` while incomplete/invalid. */
internal fun parseGlassHexColor(input: String): Color? {
    var raw = input.trim().removePrefix("#")
    if (raw.any { it !in "0123456789abcdefABCDEF" }) return null
    if (raw.length == 3) raw = raw.map { "$it$it" }.joinToString("")
    if (raw.length == 6) raw += "FF"
    if (raw.length != 8) return null
    val value = raw.toLong(16)
    return Color(
        red = ((value shr 24) and 0xFF) / 255f,
        green = ((value shr 16) and 0xFF) / 255f,
        blue = ((value shr 8) and 0xFF) / 255f,
        alpha = (value and 0xFF) / 255f,
    )
}

internal fun glassChannel(value: Float): Int = (value.coerceIn(0f, 1f) * 255f).toInt()
