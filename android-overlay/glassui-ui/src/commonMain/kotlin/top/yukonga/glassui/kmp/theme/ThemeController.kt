// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.staticCompositionLocalOf

@Stable
enum class ColorSchemeMode {
    System,
    Light,
    Dark,
}

/**
 * A controller for managing the current color scheme of the GlassUI theme.
 *
 * @param colorSchemeMode The mode of the color scheme, which can be [ColorSchemeMode.System],
 *   [ColorSchemeMode.Light], or [ColorSchemeMode.Dark].
 * @param lightColors The color scheme to use when the light appearance is active. This is used when
 *   the [colorSchemeMode] is [ColorSchemeMode.Light] or when it is [ColorSchemeMode.System] and a
 *   light theme is selected.
 * @param darkColors The color scheme to use when the dark appearance is active. This is used when
 *   the [colorSchemeMode] is [ColorSchemeMode.Dark] or when it is [ColorSchemeMode.System] and a
 *   dark theme is selected.
 * @param isDark Whether the system is in dark mode. This is used when the [colorSchemeMode] is
 *   set to [ColorSchemeMode.System] and the dark mode is not explicitly specified.
 */
@Stable
class ThemeController(
    colorSchemeMode: ColorSchemeMode = ColorSchemeMode.System,
    lightColors: Colors = lightColorScheme(),
    darkColors: Colors = darkColorScheme(),
    isDark: Boolean? = null,
) {
    val colorSchemeMode: ColorSchemeMode by mutableStateOf(colorSchemeMode)
    val lightColors: Colors by mutableStateOf(lightColors)
    val darkColors: Colors by mutableStateOf(darkColors)
    val isDark: Boolean? by mutableStateOf(isDark)

    @Composable
    fun currentColors(): Colors = when (colorSchemeMode) {
        ColorSchemeMode.System -> {
            val dark = isDark ?: isSystemInDarkTheme()
            if (dark) darkColors else lightColors
        }

        ColorSchemeMode.Light -> lightColors

        ColorSchemeMode.Dark -> darkColors
    }
}

internal val LocalColorSchemeMode: ProvidableCompositionLocal<ColorSchemeMode?> = staticCompositionLocalOf { null }
