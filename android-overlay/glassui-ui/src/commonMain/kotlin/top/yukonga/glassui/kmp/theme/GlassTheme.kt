// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.theme

import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.LocalOverscrollFactory
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.remember
import top.yukonga.glassui.kmp.utils.GlassOverscrollFactory
import top.yukonga.glassui.kmp.utils.rememberGlassIndication

/**
 * The GlassUI theme that provides color and text styles for the GlassUI components.
 * This theme supports dynamic color schemes through the [ThemeController].
 *
 * @param controller The [ThemeController] that controls the current color scheme.
 * @param textStyles The text styles for the GlassUI components.
 * @param content The content of the GlassUI theme.
 */
@Composable
fun GlassTheme(
    controller: ThemeController,
    textStyles: TextStyles = GlassTheme.textStyles,
    content: @Composable () -> Unit,
) {
    ProvideDisplayCutoutFix()
    val rawColors = controller.currentColors()
    val glassuiColors = remember { rawColors.copy() }.apply { updateColorsFrom(rawColors) }
    val glassuiTextStyles = remember { textStyles.copy() }.apply { updateTextStylesFrom(textStyles) }
    val glassuiIndication = rememberGlassIndication(glassuiColors.onBackground, glassuiColors.background)
    CompositionLocalProvider(
        LocalColors provides glassuiColors,
        LocalTextStyles provides glassuiTextStyles,
        LocalIndication provides glassuiIndication,
        LocalContentColor provides glassuiColors.onBackground,
        LocalColorSchemeMode provides controller.colorSchemeMode,
        LocalOverscrollFactory provides GlassOverscrollFactory,
    ) {
        content()
    }
}

/**
 * The GlassUI theme that provides color and text styles for the GlassUI components.
 * This theme uses the provided [colors] and [textStyles].
 *
 * @param colors The color scheme for the GlassUI components.
 * @param textStyles The text styles for the GlassUI components.
 * @param content The content of the GlassUI theme.
 */
@Composable
fun GlassTheme(
    colors: Colors = GlassTheme.colorScheme,
    textStyles: TextStyles = GlassTheme.textStyles,
    content: @Composable () -> Unit,
) {
    ProvideDisplayCutoutFix()
    val glassuiColors = remember { colors.copy() }.apply { updateColorsFrom(colors) }
    val glassuiTextStyles = remember { textStyles.copy() }.apply { updateTextStylesFrom(textStyles) }
    val glassuiIndication = rememberGlassIndication(glassuiColors.onBackground, glassuiColors.background)
    CompositionLocalProvider(
        LocalColors provides glassuiColors,
        LocalTextStyles provides glassuiTextStyles,
        LocalIndication provides glassuiIndication,
        LocalOverscrollFactory provides GlassOverscrollFactory,
    ) {
        content()
    }
}

object GlassTheme {
    val colorScheme: Colors
        @Composable @ReadOnlyComposable
        get() = LocalColors.current

    val textStyles: TextStyles
        @Composable @ReadOnlyComposable
        get() = LocalTextStyles.current

    val colorSchemeMode: ColorSchemeMode?
        @Composable @ReadOnlyComposable
        get() = LocalColorSchemeMode.current
}
