// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * In-content iOS `.searchable` capsule search field (clean neutral gray fill matching iOS Fig. 2).
 * Set [floatingGlass] = `true` for bottom-anchored floating liquid glass search chrome (iOS Fig. 1 / Fig. 3).
 */
@Composable
fun GlassSearchField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String = "Search...",
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    onSearch: (() -> Unit)? = null,
    accentColor: Color = GlassTheme.colorScheme.primary,
    floatingGlass: Boolean = false,
    showMicButton: Boolean = false,
    onMicClick: (() -> Unit)? = null,
) {
    val isDark = GlassTheme.colorScheme.background.luminance() < 0.5f
    var focused by remember { mutableStateOf(false) }
    val ringColor by animateColorAsState(
        targetValue = if (focused) accentColor.copy(alpha = 0.72f) else Color.Transparent,
        animationSpec = GlassMotion.smooth(0.18f),
        label = "searchRing",
    )
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    val surfaceMod = if (floatingGlass) {
        Modifier.glassEffect(GlassSurfaceRole.InputGlass.toLiquidGlass(isDark), CircleShape, backdrop)
    } else {
        Modifier.clip(CircleShape).background(LiquidGlassTokens.inputFill(isDark))
    }

    Row(
        modifier = modifier
            .fillMaxWidth()
            .height(42.dp)
            .then(surfaceMod)
            .border(1.2.dp, ringColor, CircleShape)
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Canvas(Modifier.size(16.dp)) {
            val s = 1.6.dp.toPx()
            drawCircle(
                color = if (focused) accentColor else muted,
                radius = size.minDimension * 0.31f,
                center = Offset(size.width * 0.42f, size.height * 0.42f),
                style = Stroke(width = s),
            )
            drawLine(
                color = if (focused) accentColor else muted,
                start = Offset(size.width * 0.66f, size.height * 0.66f),
                end = Offset(size.width * 0.88f, size.height * 0.88f),
                strokeWidth = s,
                cap = StrokeCap.Round,
            )
        }
        Spacer(Modifier.width(10.dp))
        Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
            if (value.isEmpty()) {
                Text(placeholder, fontSize = 14.sp, color = muted)
            }
            BasicTextField(
                value = value,
                onValueChange = onValueChange,
                singleLine = true,
                textStyle = TextStyle(color = ink, fontSize = 14.sp),
                cursorBrush = SolidColor(accentColor),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { onSearch?.invoke() }),
                modifier = Modifier
                    .fillMaxWidth()
                    .semantics { contentDescription = placeholder }
                    .onFocusChanged { focused = it.isFocused },
            )
        }
        AnimatedVisibility(
            visible = value.isNotEmpty(),
            enter = fadeIn(GlassMotion.contentFadeIn()) + scaleIn(GlassMotion.menuEnter()),
            exit = fadeOut(GlassMotion.contentFadeOut()) + scaleOut(GlassMotion.menuExit()),
        ) {
            Box(
                modifier = Modifier
                    .size(20.dp)
                    .clip(CircleShape)
                    .background(if (isDark) Color.White.copy(alpha = 0.22f) else Color.Black.copy(alpha = 0.14f))
                    .semantics { contentDescription = "Clear search" }
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = { onValueChange("") },
                    ),
                contentAlignment = Alignment.Center,
            ) {
                GlassSymbols.Close(color = ink, size = 9.dp, strokeWidth = 1.6.dp)
            }
        }
        if (showMicButton && value.isEmpty()) {
            Spacer(Modifier.width(6.dp))
            Box(
                modifier = Modifier
                    .size(26.dp)
                    .clip(CircleShape)
                    .semantics { contentDescription = "Voice input" }
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = { onMicClick?.invoke() },
                    ),
                contentAlignment = Alignment.Center,
            ) {
                GlassSymbols.Mic(color = muted, size = 16.dp)
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `SecureField` with liquid glass capsule chrome and animated visibility toggle.
 */
@Composable
fun GlassSecureField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String = "Enter password",
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = GlassTheme.colorScheme.primary,
) {
    val isDark = GlassTheme.colorScheme.background.luminance() < 0.5f
    var revealed by remember { mutableStateOf(false) }
    var focused by remember { mutableStateOf(false) }
    val ringColor by animateColorAsState(
        targetValue = if (focused) accentColor.copy(alpha = 0.72f) else Color.Transparent,
        animationSpec = GlassMotion.smooth(0.18f),
        label = "secureRing",
    )
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)

    Row(
        modifier = modifier
            .fillMaxWidth()
            .height(42.dp)
            .clip(CircleShape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .border(1.2.dp, ringColor, CircleShape)
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
            if (value.isEmpty()) {
                Text(placeholder, fontSize = 14.sp, color = muted)
            }
            BasicTextField(
                value = value,
                onValueChange = onValueChange,
                singleLine = true,
                visualTransformation = if (revealed) VisualTransformation.None else PasswordVisualTransformation(),
                textStyle = TextStyle(color = ink, fontSize = 14.sp),
                cursorBrush = SolidColor(accentColor),
                modifier = Modifier
                    .fillMaxWidth()
                    .semantics { contentDescription = placeholder }
                    .onFocusChanged { focused = it.isFocused },
            )
        }
        Spacer(Modifier.width(8.dp))
        Box(
            modifier = Modifier
                .size(28.dp)
                .clip(CircleShape)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = { revealed = !revealed },
                ),
            contentAlignment = Alignment.Center,
        ) {
            Canvas(Modifier.size(16.dp)) {
                val stroke = Stroke(width = 1.4.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round)
                val eye = androidx.compose.ui.graphics.Path().apply {
                    moveTo(size.width * 0.08f, size.height * 0.5f)
                    quadraticTo(size.width * 0.5f, size.height * 0.14f, size.width * 0.92f, size.height * 0.5f)
                    quadraticTo(size.width * 0.5f, size.height * 0.86f, size.width * 0.08f, size.height * 0.5f)
                }
                val eyeColor = if (revealed) accentColor else muted
                drawPath(eye, eyeColor, style = stroke)
                drawCircle(eyeColor, radius = 2.4.dp.toPx(), center = center)
                if (!revealed) {
                    drawLine(eyeColor, Offset(size.width * 0.18f, size.height * 0.82f), Offset(size.width * 0.82f, size.height * 0.18f), 1.4.dp.toPx(), StrokeCap.Round)
                }
            }
        }
    }
}

/**
 * Multi-line liquid glass text editor mirroring SwiftUI 27 `TextEditor`.
 */
@Composable
fun GlassTextEditor(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String = "Enter text...",
    minHeight: Dp = 96.dp,
    cornerRadius: Dp = 18.dp,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = GlassTheme.colorScheme.primary,
) {
    val isDark = GlassTheme.colorScheme.background.luminance() < 0.5f
    var focused by remember { mutableStateOf(false) }
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    val ringColor by animateColorAsState(
        targetValue = if (focused) accentColor.copy(alpha = 0.65f) else Color.Transparent,
        animationSpec = GlassMotion.smooth(0.18f),
        label = "editorRing",
    )
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val muted = if (isDark) Color.White.copy(alpha = 0.48f) else Color.Black.copy(alpha = 0.42f)

    Box(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = minHeight)
            .clip(shape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .border(1.2.dp, ringColor, shape)
            .padding(14.dp),
    ) {
        if (value.isEmpty()) {
            Text(placeholder, fontSize = 14.sp, color = muted)
        }
        BasicTextField(
            value = value,
            onValueChange = onValueChange,
            textStyle = TextStyle(color = ink, fontSize = 14.sp, lineHeight = 20.sp),
            cursorBrush = SolidColor(accentColor),
            modifier = Modifier
                .fillMaxWidth()
                .onFocusChanged { focused = it.isFocused },
        )
    }
}

/**
 * Search scope selector bar mirroring SwiftUI `.searchScopes(_:)`.
 */
@Composable
fun GlassSearchScopeBar(
    scopes: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    GlassSegmentedPicker(
        options = scopes,
        selectedIndex = selectedIndex,
        onSelect = onSelect,
        modifier = modifier,
        backdrop = backdrop,
        height = 32.dp,
    )
}
