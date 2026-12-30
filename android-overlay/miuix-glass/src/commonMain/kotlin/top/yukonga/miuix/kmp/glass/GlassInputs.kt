// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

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
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.material.GlassSurfaceRole
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.theme.MiuixTheme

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
    accentColor: Color = MiuixTheme.colorScheme.primary,
    floatingGlass: Boolean = false,
    showMicButton: Boolean = false,
    onMicClick: (() -> Unit)? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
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
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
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
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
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

/**
 * Editable combobox with filterable liquid glass dropdown menu (mirrors Windows `GlassComboBox`).
 */
@Composable
fun GlassComboBox(
    value: String,
    onValueChange: (String) -> Unit,
    suggestions: List<String>,
    modifier: Modifier = Modifier,
    placeholder: String = "Select or type...",
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    var expanded by remember { mutableStateOf(false) }
    val filtered = remember(value, suggestions) {
        if (value.isBlank()) suggestions else suggestions.filter { it.contains(value, ignoreCase = true) }
    }
    Column(modifier = modifier.fillMaxWidth()) {
        GlassSearchField(
            value = value,
            onValueChange = {
                onValueChange(it)
                expanded = true
            },
            placeholder = placeholder,
            backdrop = backdrop,
            onSearch = { expanded = !expanded },
        )
        AnimatedVisibility(
            visible = expanded && filtered.isNotEmpty(),
            enter = fadeIn(GlassMotion.smooth(0.16f)),
            exit = fadeOut(GlassMotion.smooth(0.12f)),
        ) {
            val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
            val shape = LiquidSquircleShape(CornerSize(16.dp), LiquidGlassTokens.CornerSmoothing)
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 6.dp)
                    .glassEffect(LiquidGlass.Overlay.withRole(GlassSurfaceRole.Popover), shape, backdrop)
                    .padding(vertical = 4.dp),
            ) {
                filtered.take(5).forEach { item ->
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .semantics { contentDescription = item }
                            .clickable {
                                onValueChange(item)
                                expanded = false
                            }
                            .padding(horizontal = 14.dp, vertical = 9.dp),
                    ) {
                        Text(
                            text = item,
                            fontSize = 13.sp,
                            color = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414),
                        )
                    }
                }
            }
        }
    }
}

/**
 * Token / tag chip input field with concentric capsule pills (mirrors Windows `GlassTokenField`).
 */
@Composable
fun GlassTokenField(
    tokens: List<String>,
    onAddToken: (String) -> Unit,
    onRemoveToken: (String) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String = "Add token...",
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    var draft by remember { mutableStateOf("") }
    val outerRadius = 18.dp
    val inset = 6.dp
    val innerRadius = LiquidGlassTokens.concentricRadius(outerRadius, inset, 28.dp)
    val outerShape = LiquidSquircleShape(CornerSize(outerRadius), LiquidGlassTokens.CornerSmoothing)
    val chipShape = LiquidSquircleShape(CornerSize(innerRadius), LiquidGlassTokens.CornerSmoothing)

    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(outerShape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .padding(inset)
            .horizontalScroll(rememberScrollState()),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        tokens.forEach { token ->
            Row(
                modifier = Modifier
                    .height(28.dp)
                    .clip(chipShape)
                    .background(accentColor.copy(alpha = if (isDark) 0.30f else 0.16f))
                    .border(0.6.dp, accentColor.copy(alpha = 0.40f), chipShape)
                    .padding(horizontal = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = token,
                    fontSize = 12.sp,
                    fontWeight = FontWeight.Medium,
                    color = if (isDark) Color.White else accentColor,
                )
                Spacer(Modifier.width(6.dp))
                Box(
                    modifier = Modifier
                        .size(14.dp)
                        .semantics { contentDescription = "Remove $token" }
                        .clickable { onRemoveToken(token) },
                    contentAlignment = Alignment.Center,
                ) {
                    Canvas(Modifier.size(7.dp)) {
                        val c = if (isDark) Color.White.copy(alpha = 0.8f) else accentColor
                        val s = 1.4.dp.toPx()
                        drawLine(c, Offset(0f, 0f), Offset(size.width, size.height), s, StrokeCap.Round)
                        drawLine(c, Offset(size.width, 0f), Offset(0f, size.height), s, StrokeCap.Round)
                    }
                }
            }
        }
        Box(
            modifier = Modifier
                .height(28.dp)
                .width(120.dp)
                .padding(horizontal = 6.dp),
            contentAlignment = Alignment.CenterStart,
        ) {
            if (draft.isEmpty()) {
                Text(
                    text = placeholder,
                    fontSize = 13.sp,
                    color = if (isDark) Color.White.copy(alpha = 0.45f) else Color.Black.copy(alpha = 0.40f),
                )
            }
            BasicTextField(
                value = draft,
                onValueChange = { draft = it },
                singleLine = true,
                textStyle = TextStyle(color = if (isDark) Color.White else Color(0xFF141414), fontSize = 13.sp),
                cursorBrush = SolidColor(accentColor),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(
                    onDone = {
                        val trimmed = draft.trim()
                        if (trimmed.isNotEmpty() && trimmed !in tokens) {
                            onAddToken(trimmed)
                            draft = ""
                        }
                    },
                ),
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}

/**
 * Mirrors SwiftUI 27 single-line `TextField` with label, helper/error state, focus ring, and clear button.
 */
@Composable
fun GlassLabeledTextField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    label: String = "",
    placeholder: String = "Enter text...",
    helperText: String? = null,
    errorText: String? = null,
    maxLength: Int? = null,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    var focused by remember { mutableStateOf(false) }
    val hasError = !errorText.isNullOrEmpty()
    val ringColor by animateColorAsState(
        targetValue = when {
            hasError -> Color(0xFFFF3B30).copy(alpha = 0.78f)
            focused -> accentColor.copy(alpha = 0.72f)
            else -> Color.Transparent
        },
        animationSpec = GlassMotion.smooth(0.22f),
        label = "labeledFieldRing",
    )
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    val shape = LiquidSquircleShape(CornerSize(14.dp), LiquidGlassTokens.CornerSmoothing)

    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(5.dp)) {
        if (label.isNotEmpty() || maxLength != null) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(label, fontSize = 12.sp, fontWeight = FontWeight.Medium, color = muted)
                if (maxLength != null) {
                    Text("${value.length}/$maxLength", fontSize = 11.sp, color = if (value.length >= maxLength) Color(0xFFFF9F0A) else muted)
                }
            }
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(42.dp)
                .clip(shape)
                .background(LiquidGlassTokens.inputFill(isDark))
                .border(1.2.dp, ringColor, shape)
                .padding(horizontal = 13.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                if (value.isEmpty()) Text(placeholder, fontSize = 14.sp, color = muted)
                BasicTextField(
                    value = value,
                    onValueChange = { next ->
                        onValueChange(if (maxLength != null) next.take(maxLength) else next)
                    },
                    singleLine = true,
                    textStyle = TextStyle(color = ink, fontSize = 14.sp),
                    cursorBrush = SolidColor(if (hasError) Color(0xFFFF3B30) else accentColor),
                    modifier = Modifier.fillMaxWidth().onFocusChanged { focused = it.isFocused },
                )
            }
            if (value.isNotEmpty()) {
                Box(
                    modifier = Modifier
                        .size(20.dp)
                        .clip(CircleShape)
                        .background(if (isDark) Color.White.copy(alpha = 0.22f) else Color.Black.copy(alpha = 0.14f))
                        .clickable { onValueChange("") },
                    contentAlignment = Alignment.Center,
                ) {
                    GlassSymbols.Close(color = ink, size = 9.dp, strokeWidth = 1.6.dp)
                }
            }
        }
        if (hasError) {
            Text(errorText.orEmpty(), fontSize = 11.sp, color = Color(0xFFFF3B30))
        } else if (!helperText.isNullOrEmpty()) {
            Text(helperText, fontSize = 11.sp, color = muted)
        }
    }
}
