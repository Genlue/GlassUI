// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import top.yukonga.glassui.kmp.theme.ColorSchemeMode
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.TextStyles
import top.yukonga.glassui.kmp.theme.ThemeController

val LocalColorMode = compositionLocalOf { 0 }
val LocalIsDarkTheme = compositionLocalOf<Boolean?> { null }

@Composable
fun AppTheme(
    colorMode: Int = 0,
    keyColor: Color? = null,
    isDark: Boolean? = null,
    textStyles: TextStyles = GlassTheme.textStyles,
    content: @Composable () -> Unit,
) {
    val parentIsDark = LocalIsDarkTheme.current
    val resolvedIsDark = isDark ?: parentIsDark
    val controller = remember(colorMode, keyColor, resolvedIsDark) {
        when (colorMode) {
            1 -> ThemeController(ColorSchemeMode.Light)
            2 -> ThemeController(ColorSchemeMode.Dark)
            else -> ThemeController(ColorSchemeMode.System, isDark = resolvedIsDark)
        }
    }
    val rawBaseColors = controller.currentColors()
    val effectiveColors = remember(rawBaseColors, keyColor, colorMode) {
        if (keyColor != null) {
            val isDarkScheme = rawBaseColors.background.let { (0.2126f * it.red + 0.7152f * it.green + 0.0722f * it.blue) < 0.5f }
            val onAccent = if ((0.2126f * keyColor.red + 0.7152f * keyColor.green + 0.0722f * keyColor.blue) > 0.58f) {
                Color(0xFF111111)
            } else {
                Color.White
            }
            val accentContainer = keyColor.copy(alpha = if (isDarkScheme) 0.28f else 0.16f)
            rawBaseColors.copy(
                primary = keyColor,
                onPrimary = onAccent,
                primaryVariant = keyColor.copy(alpha = if (isDarkScheme) 0.86f else 0.92f),
                onPrimaryVariant = onAccent,
                primaryContainer = accentContainer,
                onPrimaryContainer = if (isDarkScheme) Color.White else keyColor,
                disabledPrimary = keyColor.copy(alpha = 0.36f),
                disabledOnPrimary = onAccent.copy(alpha = 0.6f),
            )
        } else {
            rawBaseColors
        }
    }
    CompositionLocalProvider(
        LocalColorMode provides colorMode,
        LocalIsDarkTheme provides resolvedIsDark,
    ) {
        if (keyColor != null) {
            GlassTheme(
                colors = effectiveColors,
                textStyles = textStyles,
                content = content,
            )
        } else {
            GlassTheme(
                controller = controller,
                textStyles = textStyles,
                content = content,
            )
        }
    }
}

fun TextStyles.withFontFamily(fontFamily: FontFamily): TextStyles = copy(
    main = main.copy(fontFamily = fontFamily),
    paragraph = paragraph.copy(fontFamily = fontFamily),
    body1 = body1.copy(fontFamily = fontFamily),
    body2 = body2.copy(fontFamily = fontFamily),
    button = button.copy(fontFamily = fontFamily),
    footnote1 = footnote1.copy(fontFamily = fontFamily),
    footnote2 = footnote2.copy(fontFamily = fontFamily),
    headline1 = headline1.copy(fontFamily = fontFamily),
    headline2 = headline2.copy(fontFamily = fontFamily),
    subtitle = subtitle.copy(fontFamily = fontFamily),
    title1 = title1.copy(fontFamily = fontFamily),
    title2 = title2.copy(fontFamily = fontFamily),
    title3 = title3.copy(fontFamily = fontFamily),
    title4 = title4.copy(fontFamily = fontFamily),
)

@Composable
fun isInDarkTheme(): Boolean = when (LocalColorMode.current) {
    1 -> false
    2 -> true
    else -> LocalIsDarkTheme.current ?: isSystemInDarkTheme()
}

val KeyColors: List<Pair<String, Color>> = listOf(
    "Blue" to Color(0xFF3482FF),
    "Green" to Color(0xFF36D167),
    "Purple" to Color(0xFF7C4DFF),
    "Yellow" to Color(0xFFFFB21D),
    "Orange" to Color(0xFFFF5722),
    "Pink" to Color(0xFFE91E63),
    "Teal" to Color(0xFF00BCD4),
)

fun keyColorFor(index: Int): Color? = if (index <= 0) null else KeyColors.getOrNull(index - 1)?.second
