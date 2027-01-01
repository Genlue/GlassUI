// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.KeyboardActionHandler
import androidx.compose.foundation.text.input.OutputTransformation
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import top.yukonga.glassui.kmp.basic.TextField
import top.yukonga.glassui.kmp.basic.TextFieldColors
import top.yukonga.glassui.kmp.basic.TextFieldDefaults
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * State-based SwiftUI 27 `TextField` styled for translucent glass surfaces such as [GlassAlert]
 * and [GlassSheet]. Shares exact border, fill, and corner-radius tokens with [GlassTextEditor].
 *
 * Uses the same `placeholder` convention as [GlassSearchField], [GlassSecureField] and
 * [GlassTextEditor]: the prompt is shown while [state] is empty and disappears once typing starts
 * (mirrors SwiftUI `TextField("Prompt", text:)`).
 *
 * @param placeholder Prompt rendered while [state] is empty.
 */
@Composable
fun GlassTextField(
    state: TextFieldState,
    modifier: Modifier = Modifier,
    placeholder: String = "",
    insideMargin: DpSize = GlassTextFieldDefaults.InsideMargin,
    colors: TextFieldColors = GlassTextFieldDefaults.textFieldColors(),
    cornerRadius: Dp = GlassTextFieldDefaults.CornerRadius,
    enabled: Boolean = true,
    readOnly: Boolean = false,
    inputTransformation: InputTransformation? = null,
    textStyle: TextStyle = GlassTheme.textStyles.main,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    onKeyboardAction: KeyboardActionHandler? = null,
    lineLimits: TextFieldLineLimits = TextFieldLineLimits.Default,
    leadingIcon: @Composable (() -> Unit)? = null,
    trailingIcon: @Composable (() -> Unit)? = null,
    onTextLayout: (Density.(getResult: () -> TextLayoutResult?) -> Unit)? = null,
    interactionSource: MutableInteractionSource? = null,
    cursorBrush: Brush = SolidColor(colors.borderColor),
    outputTransformation: OutputTransformation? = null,
    scrollState: ScrollState = rememberScrollState(),
) {
    TextField(
        state = state,
        modifier = modifier,
        insideMargin = insideMargin,
        colors = colors,
        cornerRadius = cornerRadius,
        label = placeholder,
        useLabelAsPlaceholder = placeholder.isNotEmpty(),
        enabled = enabled,
        readOnly = readOnly,
        inputTransformation = inputTransformation,
        textStyle = textStyle,
        keyboardOptions = keyboardOptions,
        onKeyboardAction = onKeyboardAction,
        lineLimits = lineLimits,
        leadingIcon = leadingIcon,
        trailingIcon = trailingIcon,
        onTextLayout = onTextLayout,
        interactionSource = interactionSource,
        cursorBrush = cursorBrush,
        outputTransformation = outputTransformation,
        scrollState = scrollState,
    )
}

/** Contains default values shared by [GlassTextField] and [GlassTextEditor]. */
object GlassTextFieldDefaults {
    /** The default corner radius of [GlassTextField] and [GlassTextEditor]. */
    val CornerRadius = TextFieldDefaults.CornerRadius

    /** The default inside margin of [GlassTextField]. */
    val InsideMargin = TextFieldDefaults.InsideMargin

    /**
     * Default colors used by [GlassTextField] over translucent glass surfaces.
     */
    @Composable
    fun textFieldColors(
        backgroundColor: Color = defaultBackgroundColor(),
        labelColor: Color = defaultLabelColor(),
        borderColor: Color = GlassTheme.colorScheme.primary,
    ): TextFieldColors = remember(backgroundColor, labelColor, borderColor) {
        TextFieldColors(
            backgroundColor = backgroundColor,
            labelColor = labelColor,
            borderColor = borderColor,
        )
    }

    @Composable
    @ReadOnlyComposable
    private fun defaultBackgroundColor(): Color {
        val isDark = isGlassDarkTheme()
        return LiquidGlassTokens.textFieldBackground(isDark, focused = false)
    }

    @Composable
    @ReadOnlyComposable
    private fun defaultLabelColor(): Color {
        val isDark = isGlassDarkTheme()
        return LiquidGlassTokens.secondaryInk(isDark)
    }
}
