// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.ColorPicker
import top.yukonga.miuix.kmp.icon.symbol.ExpandMore1
import top.yukonga.miuix.kmp.material.GlassSurfaceRole
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.material.glassConcentricShape
import top.yukonga.miuix.kmp.symbol.rememberSymbolPainter
import top.yukonga.miuix.kmp.theme.MiuixTheme
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

/**
 * Mirrors SwiftUI 27 `Stepper` as a LiquidTab capsule (`− | +`) with independent press highlights.
 */
@Composable
fun GlassStepper(
    value: Int,
    onValueChange: (Int) -> Unit,
    modifier: Modifier = Modifier,
    valueRange: IntRange = 0..100,
    step: Int = 1,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val minusInteraction = remember { MutableInteractionSource() }
    val plusInteraction = remember { MutableInteractionSource() }
    val minusPressed by minusInteraction.collectIsPressedAsState()
    val plusPressed by plusInteraction.collectIsPressedAsState()
    val canDec = value - step >= valueRange.first
    val canInc = value + step <= valueRange.last
    val minusBg by animateColorAsState(
        targetValue = if (minusPressed && canDec) Color.White.copy(alpha = 0.20f) else Color.Transparent,
        animationSpec = GlassMotion.pressDown(),
        label = "stepperMinusBg",
    )
    val plusBg by animateColorAsState(
        targetValue = if (plusPressed && canInc) Color.White.copy(alpha = 0.20f) else Color.Transparent,
        animationSpec = GlassMotion.pressDown(),
        label = "stepperPlusBg",
    )

    Row(
        modifier = modifier
            .height(36.dp)
            .clip(CircleShape)
            .background(LiquidGlassTokens.inputFill(isDark)),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(width = 44.dp, height = 36.dp)
                .background(minusBg)
                .alpha(if (canDec) 1f else 0.35f)
                .clickable(
                    interactionSource = minusInteraction,
                    indication = null,
                    enabled = canDec,
                    onClick = { onValueChange((value - step).coerceIn(valueRange)) },
                ),
            contentAlignment = Alignment.Center,
        ) {
            GlassSymbols.Minus(color = ink, size = 14.dp, strokeWidth = 1.9.dp)
        }
        Box(
            Modifier
                .width(0.6.dp)
                .height(18.dp)
                .background(if (isDark) Color.White.copy(alpha = 0.16f) else Color.Black.copy(alpha = 0.12f)),
        )
        AnimatedContent(
            targetState = value,
            transitionSpec = { fadeIn(GlassMotion.smooth(0.14f)) togetherWith fadeOut(GlassMotion.smooth(0.10f)) },
            label = "stepperVal",
        ) { v ->
            Text(
                text = v.toString(),
                fontSize = 13.sp,
                fontWeight = FontWeight.SemiBold,
                color = ink,
                textAlign = TextAlign.Center,
                modifier = Modifier.width(32.dp),
            )
        }
        Box(
            Modifier
                .width(0.6.dp)
                .height(18.dp)
                .background(if (isDark) Color.White.copy(alpha = 0.16f) else Color.Black.copy(alpha = 0.12f)),
        )
        Box(
            modifier = Modifier
                .size(width = 44.dp, height = 36.dp)
                .background(plusBg)
                .alpha(if (canInc) 1f else 0.35f)
                .clickable(
                    interactionSource = plusInteraction,
                    indication = null,
                    enabled = canInc,
                    onClick = { onValueChange((value + step).coerceIn(valueRange)) },
                ),
            contentAlignment = Alignment.Center,
        ) {
            GlassSymbols.Plus(color = ink, size = 14.dp, strokeWidth = 1.9.dp)
        }
    }
}

/**
 * Mirrors SwiftUI 27 `Picker(.menu)` with liquid glass dropdown expansion.
 */
@Composable
fun GlassPicker(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    if (options.isEmpty()) return
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    var expanded by remember { mutableStateOf(false) }
    val safeIdx = selectedIndex.coerceIn(0, options.lastIndex)

    Column(modifier = modifier) {
        Row(
            modifier = Modifier
                .height(38.dp)
                .clip(CircleShape)
                .background(LiquidGlassTokens.inputFill(isDark))
                .clickable { expanded = !expanded }
                .padding(horizontal = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(options[safeIdx], fontSize = 14.sp, fontWeight = FontWeight.Medium, color = ink)
            Canvas(Modifier.size(11.dp)) {
                val stroke = Stroke(width = 1.5.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round)
                val up = Path().apply {
                    moveTo(size.width * 0.2f, size.height * 0.38f)
                    lineTo(size.width * 0.5f, size.height * 0.12f)
                    lineTo(size.width * 0.8f, size.height * 0.38f)
                }
                val down = Path().apply {
                    moveTo(size.width * 0.2f, size.height * 0.62f)
                    lineTo(size.width * 0.5f, size.height * 0.88f)
                    lineTo(size.width * 0.8f, size.height * 0.62f)
                }
                drawPath(up, ink.copy(alpha = 0.72f), style = stroke)
                drawPath(down, ink.copy(alpha = 0.72f), style = stroke)
            }
        }
        AnimatedVisibility(
            visible = expanded,
            enter = fadeIn(GlassMotion.smooth(0.16f)) + scaleIn(GlassMotion.snappy(0.22f), initialScale = 0.92f),
            exit = fadeOut(GlassMotion.smooth(0.12f)) + scaleOut(GlassMotion.smooth(0.14f), targetScale = 0.94f),
        ) {
            val menuRadius = GlassSurfaceRole.ContextMenu.cornerRadiusDp.dp
            val shape = remember(menuRadius) { LiquidSquircleShape(menuRadius) }
            val rowShape = remember(menuRadius) { glassConcentricShape(menuRadius, 6.dp) }
            Column(
                modifier = Modifier
                    .padding(top = 6.dp)
                    .width(184.dp)
                    .glassEffect(LiquidGlass.Overlay.withRole(GlassSurfaceRole.ContextMenu), shape, backdrop)
                    .padding(6.dp),
            ) {
                options.forEachIndexed { idx, opt ->
                    val selected = idx == safeIdx
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(rowShape)
                            .background(if (selected) accentColor.copy(alpha = if (isDark) 0.26f else 0.14f) else Color.Transparent)
                            .clickable {
                                onSelect(idx)
                                expanded = false
                            }
                            .padding(horizontal = 12.dp, vertical = 9.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(
                            text = opt,
                            fontSize = 13.sp,
                            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                            color = if (selected) accentColor else ink,
                        )
                        if (selected) {
                            Canvas(Modifier.size(12.dp)) {
                                val p = Path().apply {
                                    moveTo(size.width * 0.12f, size.height * 0.52f)
                                    lineTo(size.width * 0.40f, size.height * 0.80f)
                                    lineTo(size.width * 0.88f, size.height * 0.22f)
                                }
                                drawPath(p, accentColor, style = Stroke(width = 1.9.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
                            }
                        }
                    }
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI `WheelPicker` for compact numeric selection (mirrors Windows `GlassNumberPicker`).
 */
@Composable
fun GlassNumberPicker(
    value: Int,
    onValueChange: (Int) -> Unit,
    range: IntRange,
    modifier: Modifier = Modifier,
    label: String? = null,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val shape = LiquidSquircleShape(CornerSize(18.dp), LiquidGlassTokens.CornerSmoothing)
    Column(
        modifier = modifier
            .width(64.dp)
            .clip(shape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .padding(vertical = 6.dp, horizontal = 5.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        if (label != null) {
            Text(label, fontSize = 10.sp, color = ink.copy(alpha = 0.52f), modifier = Modifier.padding(bottom = 2.dp))
        }
        Text(
            text = if (value - 1 >= range.first) (value - 1).toString() else " ",
            fontSize = 13.sp,
            color = ink.copy(alpha = 0.36f),
            modifier = Modifier
                .clip(CircleShape)
                .clickable(enabled = value - 1 >= range.first) { onValueChange(value - 1) }
                .padding(vertical = 2.dp, horizontal = 10.dp),
        )
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .clip(glassConcentricShape(18.dp, 5.dp))
                .background(if (isDark) Color.White.copy(alpha = 0.14f) else Color.White.copy(alpha = 0.72f))
                .padding(vertical = 4.dp),
            contentAlignment = Alignment.Center,
        ) {
            Text(value.toString(), fontSize = 16.sp, fontWeight = FontWeight.SemiBold, color = ink)
        }
        Text(
            text = if (value + 1 <= range.last) (value + 1).toString() else " ",
            fontSize = 13.sp,
            color = ink.copy(alpha = 0.36f),
            modifier = Modifier
                .clip(CircleShape)
                .clickable(enabled = value + 1 <= range.last) { onValueChange(value + 1) }
                .padding(vertical = 2.dp, horizontal = 10.dp),
        )
    }
}

/**
 * Mirrors SwiftUI 27 `ColorPicker`: 8 preset swatches, HSV saturation/brightness field, hue and
 * alpha sliders, editable hex field, and an eyedropper that samples any preset swatch.
 * Every visible/accessibility string comes from [labels] so the library stays locale-neutral.
 */
@Composable
fun GlassColorPicker(
    selectedColor: Color,
    onColorSelected: (Color) -> Unit,
    modifier: Modifier = Modifier,
    presets: List<Color> = listOf(
        Color(0xFF3482FF),
        Color(0xFF36D167),
        Color(0xFF7C4DFF),
        Color(0xFFFFB21D),
        Color(0xFFFF5722),
        Color(0xFFE91E63),
        Color(0xFF00BCD4),
        Color(0xFF8E8E93),
    ),
    labels: GlassColorPickerLabels = GlassColorPickerLabels(),
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    var expanded by remember { mutableStateOf(false) }
    var eyedropperMode by remember { mutableStateOf(false) }
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    val accent = MiuixTheme.colorScheme.primary
    val initialHsv = remember { selectedColor.toGlassHsv() }
    var hue by remember { mutableFloatStateOf(initialHsv.hue) }
    var saturation by remember { mutableFloatStateOf(initialHsv.saturation) }
    var value by remember { mutableFloatStateOf(initialHsv.value) }
    var alpha by remember { mutableFloatStateOf(selectedColor.alpha) }
    var hexInput by remember { mutableStateOf(selectedColor.toGlassHex()) }
    var hexFocused by remember { mutableStateOf(false) }

    LaunchedEffect(selectedColor) {
        val hsv = selectedColor.toGlassHsv()
        if (hsv.saturation > 0.001f) hue = hsv.hue
        saturation = hsv.saturation
        value = hsv.value
        alpha = selectedColor.alpha
        if (!hexFocused) hexInput = selectedColor.toGlassHex()
    }

    fun emit(h: Float = hue, s: Float = saturation, v: Float = value, a: Float = alpha) {
        onColorSelected(glassColorFromHsv(h, s, v, a))
    }

    Column(modifier = modifier) {
        Row(
            modifier = Modifier
                .heightIn(min = 44.dp)
                .clip(CircleShape)
                .background(LiquidGlassTokens.inputFill(isDark))
                .clickable(role = Role.Button) { expanded = !expanded }
                .semantics(mergeDescendants = true) {}
                .padding(horizontal = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(20.dp)
                    .clip(CircleShape)
                    .background(selectedColor)
                    .border(1.5.dp, Color.White.copy(alpha = 0.85f), CircleShape),
            )
            Text(text = labels.title, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = ink)
            Text(text = selectedColor.toGlassHex(), fontSize = 12.sp, color = muted, modifier = Modifier.weight(1f))
            val chevronRotation by animateFloatAsState(
                targetValue = if (expanded) 180f else 0f,
                animationSpec = GlassMotion.smooth(0.22f),
                label = "colorPickerChevron",
            )
            Icon(
                painter = rememberSymbolPainter(MiuixIcons.Symbol.ExpandMore1),
                contentDescription = null,
                tint = muted,
                modifier = Modifier.size(16.dp).graphicsLayer { rotationZ = chevronRotation },
            )
        }
        AnimatedVisibility(
            visible = expanded,
            enter = fadeIn(GlassMotion.contentFadeIn()) + scaleIn(GlassMotion.menuEnter(), initialScale = 0.94f),
            exit = fadeOut(GlassMotion.contentFadeOut()) + scaleOut(GlassMotion.menuExit(), targetScale = 0.96f),
        ) {
            val panelShape = LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing)
            Column(
                modifier = Modifier
                    .padding(top = 8.dp)
                    .width(292.dp)
                    .glassEffect(LiquidGlass.Overlay.withRole(GlassSurfaceRole.Popover), panelShape, backdrop)
                    .padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(labels.presets, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = ink)
                    Box(
                        modifier = Modifier
                            .size(32.dp)
                            .clip(CircleShape)
                            .background(if (eyedropperMode) accent.copy(alpha = 0.22f) else Color.Transparent)
                            .semantics {
                                contentDescription = labels.eyedropper
                                selected = eyedropperMode
                            }
                            .clickable(role = Role.Button) { eyedropperMode = !eyedropperMode },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            painter = rememberSymbolPainter(MiuixIcons.Symbol.ColorPicker),
                            contentDescription = null,
                            tint = if (eyedropperMode) accent else muted,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    presets.forEach { preset ->
                        val active = preset == selectedColor
                        val swatchScale by animateFloatAsState(if (active) 1.16f else 1f, GlassMotion.snappy(0.28f), label = "swatchScale")
                        Box(
                            modifier = Modifier
                                .size(28.dp)
                                .clip(CircleShape)
                                .semantics(mergeDescendants = true) {
                                    contentDescription = "${labels.presets} ${preset.toGlassHex()}"
                                    selected = active
                                }
                                .clickable(role = Role.Button) {
                                    onColorSelected(preset)
                                    if (eyedropperMode) eyedropperMode = false
                                },
                            contentAlignment = Alignment.Center,
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(22.dp)
                                    .graphicsLayer {
                                        scaleX = swatchScale
                                        scaleY = swatchScale
                                    }
                                    .clip(CircleShape)
                                    .background(preset)
                                    .border(
                                        width = if (active || eyedropperMode) 2.dp else 0.8.dp,
                                        color = if (active) Color.White else Color.White.copy(alpha = 0.45f),
                                        shape = CircleShape,
                                    ),
                            )
                        }
                    }
                }
                if (eyedropperMode) {
                    Text(labels.eyedropperHint, fontSize = 11.sp, color = accent)
                }
                val hueColor = glassColorFromHsv(hue, 1f, 1f, 1f)
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(148.dp)
                        .clip(LiquidSquircleShape(14.dp))
                        .background(hueColor)
                        .pointerInput(Unit) {
                            detectTapGestures { position ->
                                saturation = (position.x / size.width.coerceAtLeast(1)).coerceIn(0f, 1f)
                                value = (1f - position.y / size.height.coerceAtLeast(1)).coerceIn(0f, 1f)
                                emit()
                            }
                        }
                        .pointerInput(Unit) {
                            detectDragGestures(
                                onDragStart = { position ->
                                    saturation = (position.x / size.width.coerceAtLeast(1)).coerceIn(0f, 1f)
                                    value = (1f - position.y / size.height.coerceAtLeast(1)).coerceIn(0f, 1f)
                                    emit()
                                },
                                onDrag = { change, _ ->
                                    change.consume()
                                    saturation = (change.position.x / size.width.coerceAtLeast(1)).coerceIn(0f, 1f)
                                    value = (1f - change.position.y / size.height.coerceAtLeast(1)).coerceIn(0f, 1f)
                                    emit()
                                },
                            )
                        }
                        .semantics {
                            contentDescription = "${labels.saturation}, ${labels.brightness}"
                            stateDescription = "${(saturation * 100).toInt()}%, ${(value * 100).toInt()}%"
                        },
                ) {
                    Canvas(Modifier.matchParentSize()) {
                        drawRect(Brush.horizontalGradient(listOf(Color.White, hueColor)))
                        drawRect(Brush.verticalGradient(listOf(Color.Transparent, Color.Black)))
                        val center = Offset(saturation * size.width, (1f - value) * size.height)
                        drawCircle(Color.White, radius = 8.dp.toPx(), center = center, style = Stroke(2.dp.toPx()))
                        drawCircle(Color.Black.copy(alpha = 0.35f), radius = 9.5.dp.toPx(), center = center, style = Stroke(1.dp.toPx()))
                    }
                }
                Text(labels.hue, fontSize = 11.sp, color = muted)
                GlassGradientSlider(
                    value = hue / 360f,
                    stops = listOf(
                        Color.Red,
                        Color.Yellow,
                        Color.Green,
                        Color.Cyan,
                        Color.Blue,
                        Color.Magenta,
                        Color.Red,
                    ),
                    label = labels.hue,
                    onChange = { fraction ->
                        hue = fraction.coerceIn(0f, 1f) * 360f
                        emit()
                    },
                )
                Text(labels.alpha, fontSize = 11.sp, color = muted)
                GlassGradientSlider(
                    value = alpha,
                    stops = listOf(
                        glassColorFromHsv(hue, saturation, value, 0f),
                        glassColorFromHsv(hue, saturation, value, 1f),
                    ),
                    label = labels.alpha,
                    checkerboard = true,
                    onChange = { fraction ->
                        alpha = fraction.coerceIn(0f, 1f)
                        emit()
                    },
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(30.dp)
                            .clip(LiquidSquircleShape(8.dp))
                            .background(selectedColor)
                            .border(1.dp, Color.White.copy(alpha = 0.4f), LiquidSquircleShape(8.dp)),
                    )
                    BasicTextField(
                        value = hexInput,
                        onValueChange = { raw ->
                            val filtered = "#" + raw.removePrefix("#").filter { it in "0123456789abcdefABCDEF" }.take(8)
                            hexInput = filtered
                            parseGlassHexColor(filtered)?.let(onColorSelected)
                        },
                        singleLine = true,
                        textStyle = TextStyle(color = ink, fontSize = 13.sp, fontWeight = FontWeight.Medium),
                        cursorBrush = SolidColor(accent),
                        modifier = Modifier
                            .weight(1f)
                            .clip(LiquidSquircleShape(9.dp))
                            .background(LiquidGlassTokens.inputFill(isDark))
                            .onFocusChanged { hexFocused = it.isFocused }
                            .semantics { contentDescription = labels.hex }
                            .padding(horizontal = 10.dp, vertical = 8.dp),
                    )
                    Column(horizontalAlignment = Alignment.End) {
                        Text("R ${glassChannel(selectedColor.red)}", fontSize = 10.sp, color = muted)
                        Text("G ${glassChannel(selectedColor.green)}", fontSize = 10.sp, color = muted)
                        Text("B ${glassChannel(selectedColor.blue)}", fontSize = 10.sp, color = muted)
                    }
                }
            }
        }
    }
}

@Composable
private fun GlassGradientSlider(
    value: Float,
    stops: List<Color>,
    label: String,
    modifier: Modifier = Modifier,
    checkerboard: Boolean = false,
    onChange: (Float) -> Unit,
) {
    val clamped = value.coerceIn(0f, 1f)
    fun update(positionX: Float, width: Int) {
        if (width > 0) onChange((positionX / width).coerceIn(0f, 1f))
    }
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(28.dp)
            .pointerInput(Unit) {
                detectTapGestures { position -> update(position.x, size.width) }
            }
            .pointerInput(Unit) {
                detectDragGestures(
                    onDragStart = { position -> update(position.x, size.width) },
                    onDrag = { change, _ ->
                        change.consume()
                        update(change.position.x, size.width)
                    },
                )
            }
            .semantics {
                contentDescription = label
                progressBarRangeInfo = ProgressBarRangeInfo(clamped, 0f..1f)
            },
        contentAlignment = Alignment.CenterStart,
    ) {
        Canvas(Modifier.fillMaxWidth().height(12.dp).clip(CircleShape)) {
            if (checkerboard) {
                val cell = 6.dp.toPx()
                var y = 0f
                var row = 0
                while (y < size.height) {
                    var x = 0f
                    var col = row
                    while (x < size.width) {
                        drawRect(if (col % 2 == 0) Color.White else Color(0xFFD1D1D6), Offset(x, y), Size(cell, cell))
                        x += cell
                        col++
                    }
                    y += cell
                    row++
                }
            }
            drawRect(Brush.horizontalGradient(stops))
        }
        Box(
            modifier = Modifier
                .graphicsLayer { translationX = (clamped * (size.width - 22.dp.toPx())).coerceAtLeast(0f) }
                .size(22.dp)
                .clip(CircleShape)
                .background(Color.White)
                .border(1.dp, Color.Black.copy(alpha = 0.16f), CircleShape),
        )
    }
}

/**
 * Mirrors SwiftUI 27 `DatePicker` (compact month grid inside liquid glass surface).
 */
@Composable
fun GlassDatePicker(
    selectedDay: Int,
    onDaySelected: (Int) -> Unit,
    modifier: Modifier = Modifier,
    year: Int = 2026,
    month: Int = 12,
    daysInMonth: Int = 31,
    firstDayWeekdayOffset: Int = 2, // 0 = Sun
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = MiuixTheme.colorScheme.primary,
    weekdayLabels: List<String> = defaultWeekdayLabels,
    monthTitle: (year: Int, month: Int) -> String = { y, m -> "$y-$m" },
    previousMonthLabel: String = "Previous month",
    nextMonthLabel: String = "Next month",
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val shape = LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing)
    val controlShape = remember { glassConcentricShape(22.dp, 10.dp) }
    val weekdays = if (weekdayLabels.size == 7) weekdayLabels else defaultWeekdayLabels
    var curYear by remember(year) { mutableIntStateOf(year) }
    var curMonth by remember(month) { mutableIntStateOf(month) }
    val monthDays = remember(curYear, curMonth) {
        when (curMonth) {
            4, 6, 9, 11 -> 30
            2 -> if ((curYear % 4 == 0 && curYear % 100 != 0) || curYear % 400 == 0) 29 else 28
            else -> 31
        }
    }
    val offset = remember(curYear, curMonth) {
        ((firstDayWeekdayOffset + (curMonth - month) * 3 + (curYear - year) * 365) % 7 + 7) % 7
    }
    val totalCells = offset + monthDays
    val rows = (totalCells + 6) / 7

    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(LiquidGlassTokens.cardBackground(isDark))
            .padding(14.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(bottom = 10.dp, start = 4.dp, end = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                text = monthTitle(curYear, curMonth),
                fontSize = 15.sp,
                fontWeight = FontWeight.SemiBold,
                color = ink,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(
                    modifier = Modifier
                        .size(28.dp)
                        .clip(controlShape)
                        .background(LiquidGlassTokens.inputFill(isDark))
                        .clickable {
                            if (curMonth == 1) {
                                curMonth = 12
                                curYear--
                            } else {
                                curMonth--
                            }
                        }
                        .semantics { contentDescription = previousMonthLabel },
                    contentAlignment = Alignment.Center,
                ) { GlassSymbols.ChevronLeft(color = accentColor, size = 13.dp) }
                Box(
                    modifier = Modifier
                        .size(28.dp)
                        .clip(controlShape)
                        .background(LiquidGlassTokens.inputFill(isDark))
                        .clickable {
                            if (curMonth == 12) {
                                curMonth = 1
                                curYear++
                            } else {
                                curMonth++
                            }
                        }
                        .semantics { contentDescription = nextMonthLabel },
                    contentAlignment = Alignment.Center,
                ) { GlassSymbols.ChevronRight(color = accentColor, size = 13.dp) }
            }
        }
        Row(Modifier.fillMaxWidth()) {
            weekdays.forEach { wd ->
                Text(
                    text = wd,
                    fontSize = 11.sp,
                    color = ink.copy(alpha = 0.50f),
                    textAlign = TextAlign.Center,
                    modifier = Modifier.weight(1f),
                )
            }
        }
        Spacer(Modifier.height(6.dp))
        AnimatedContent(
            targetState = curYear * 12 + curMonth,
            transitionSpec = { fadeIn(GlassMotion.contentFadeIn()) togetherWith fadeOut(GlassMotion.contentFadeOut()) },
            label = "dateMonthSwap",
        ) { _ ->
            Column {
                for (r in 0 until rows) {
                    Row(Modifier.fillMaxWidth()) {
                        for (c in 0 until 7) {
                            val day = r * 7 + c - offset + 1
                            if (day in 1..monthDays) {
                                val isSel = day == selectedDay
                                val dayBg by animateColorAsState(
                                    if (isSel) accentColor else Color.Transparent,
                                    GlassMotion.smooth(0.16f),
                                    label = "dateDayBg",
                                )
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .aspectRatio(1f)
                                        .padding(2.dp)
                                        .clip(CircleShape)
                                        .background(dayBg)
                                        .clickable { onDaySelected(day) },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Text(
                                        text = day.toString(),
                                        fontSize = 12.sp,
                                        fontWeight = if (isSel) FontWeight.SemiBold else FontWeight.Normal,
                                        color = if (isSel) (if (accentColor.luminance() > 0.58f) Color(0xFF111111) else Color.White) else ink,
                                    )
                                }
                            } else {
                                Spacer(Modifier.weight(1f))
                            }
                        }
                    }
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `MultiDatePicker` supporting selecting multiple days in a month grid.
 */
@Composable
fun GlassMultiDatePicker(
    selectedDays: Set<Int>,
    onToggleDay: (Int) -> Unit,
    modifier: Modifier = Modifier,
    year: Int = 2026,
    month: Int = 12,
    daysInMonth: Int = 31,
    firstDayWeekdayOffset: Int = 2,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = MiuixTheme.colorScheme.primary,
    weekdayLabels: List<String> = emptyList(),
    headerText: (year: Int, month: Int, selectedCount: Int) -> String = { y, m, count -> "$y-$m · $count selected" },
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val shape = LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing)
    val totalCells = firstDayWeekdayOffset + daysInMonth
    val rows = (totalCells + 6) / 7

    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(LiquidGlassTokens.cardBackground(isDark))
            .padding(14.dp),
    ) {
        Text(
            text = headerText(year, month, selectedDays.size),
            fontSize = 14.sp,
            fontWeight = FontWeight.SemiBold,
            color = ink,
            modifier = Modifier.padding(bottom = 8.dp),
        )
        if (weekdayLabels.size == 7) {
            Row(Modifier.fillMaxWidth()) {
                weekdayLabels.forEach { label ->
                    Text(
                        text = label,
                        fontSize = 11.sp,
                        color = ink.copy(alpha = 0.50f),
                        textAlign = TextAlign.Center,
                        modifier = Modifier.weight(1f),
                    )
                }
            }
            Spacer(Modifier.height(6.dp))
        }
        for (r in 0 until rows) {
            Row(Modifier.fillMaxWidth()) {
                for (c in 0 until 7) {
                    val day = r * 7 + c - firstDayWeekdayOffset + 1
                    if (day in 1..daysInMonth) {
                        val isSel = day in selectedDays
                        val dayBg by animateColorAsState(
                            if (isSel) accentColor.copy(alpha = 0.88f) else Color.Transparent,
                            GlassMotion.smooth(0.16f),
                            label = "multiDateDayBg",
                        )
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .aspectRatio(1f)
                                .padding(2.dp)
                                .clip(CircleShape)
                                .background(dayBg)
                                .clickable { onToggleDay(day) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = day.toString(),
                                fontSize = 12.sp,
                                color = if (isSel) Color.White else ink,
                                fontWeight = if (isSel) FontWeight.SemiBold else FontWeight.Normal,
                            )
                        }
                    } else {
                        Spacer(Modifier.weight(1f))
                    }
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `DatePicker(.hourAndMinute)` using dual liquid number wheels.
 */
@Composable
fun GlassTimePicker(
    hour: Int,
    minute: Int,
    onTimeChange: (Int, Int) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    hourLabel: String = "Hour",
    minuteLabel: String = "Minute",
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    Row(
        modifier = modifier,
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        GlassNumberPicker(hour, { onTimeChange(it, minute) }, 0..23, label = hourLabel, backdrop = backdrop)
        Text(":", fontSize = 20.sp, fontWeight = FontWeight.Bold, color = if (isDark) Color.White else Color(0xFF141414))
        GlassNumberPicker(minute, { onTimeChange(hour, it) }, 0..59, label = minuteLabel, backdrop = backdrop)
    }
}

/** Default weekday labels for [GlassDatePicker] (Sunday-first). */
val defaultWeekdayLabels: List<String> = listOf("Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat")

/**
 * Interactive 5-star rating control with spring pop feedback (mirrors Windows `GlassRating`).
 */
@Composable
fun GlassRating(
    rating: Int,
    onRatingChange: (Int) -> Unit,
    modifier: Modifier = Modifier,
    maxStars: Int = 5,
    starSize: Dp = 26.dp,
    activeColor: Color = Color(0xFFFFB21D),
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val inactiveColor = if (isDark) Color.White.copy(alpha = 0.24f) else Color.Black.copy(alpha = 0.16f)
    Row(modifier = modifier, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        for (i in 1..maxStars) {
            val filled = i <= rating
            val scale by animateFloatAsState(
                targetValue = if (filled) 1.08f else 0.94f,
                animationSpec = GlassMotion.bouncy(0.32f),
                label = "starScale$i",
            )
            val color by animateColorAsState(
                targetValue = if (filled) activeColor else inactiveColor,
                animationSpec = GlassMotion.smooth(0.18f),
                label = "starColor$i",
            )
            Canvas(
                modifier = Modifier
                    .size(starSize)
                    .graphicsLayer {
                        scaleX = scale
                        scaleY = scale
                    }
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = { onRatingChange(i) },
                    ),
            ) {
                val cx = size.width * 0.5f
                val cy = size.height * 0.5f
                val outerR = size.minDimension * 0.46f
                val innerR = outerR * 0.44f
                val p = Path()
                for (k in 0 until 10) {
                    val r = if (k % 2 == 0) outerR else innerR
                    val ang = (-90.0 + k * 36.0) * PI / 180.0
                    val px = cx + (cos(ang) * r).toFloat()
                    val py = cy + (sin(ang) * r).toFloat()
                    if (k == 0) p.moveTo(px, py) else p.lineTo(px, py)
                }
                p.close()
                drawPath(p, color)
            }
        }
    }
}

/**
 * Circular indeterminate spinner used by [GlassButton] and [GlassProgressView].
 */
@Composable
fun GlassProgressSpinner(
    modifier: Modifier = Modifier,
    color: Color = MiuixTheme.colorScheme.primary,
    strokeWidth: Dp = 2.6.dp,
) {
    val inf = rememberInfiniteTransition(label = "spinner")
    val angle by inf.animateFloat(
        initialValue = 0f,
        targetValue = 360f,
        animationSpec = infiniteRepeatable(tween(900, easing = LinearEasing), RepeatMode.Restart),
        label = "spinnerAngle",
    )
    Canvas(modifier = modifier.graphicsLayer { rotationZ = angle }) {
        val sw = strokeWidth.toPx()
        drawCircle(color.copy(alpha = 0.22f), style = Stroke(width = sw))
        drawArc(
            color = color,
            startAngle = -90f,
            sweepAngle = 110f,
            useCenter = false,
            style = Stroke(width = sw, cap = StrokeCap.Round),
        )
    }
}

/**
 * Mirrors SwiftUI 27 `ProgressView` (linear bar or circular spinner).
 */
@Composable
fun GlassProgressView(
    progress: Float? = null,
    modifier: Modifier = Modifier,
    circular: Boolean = false,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    if (circular) {
        if (progress == null) {
            GlassProgressSpinner(modifier = modifier.size(28.dp), color = accentColor)
        } else {
            val anim by animateFloatAsState(progress.coerceIn(0f, 1f), GlassMotion.smooth(0.28f), label = "circProg")
            Canvas(modifier = modifier.size(32.dp)) {
                val sw = 3.2.dp.toPx()
                drawCircle(if (isDark) Color.White.copy(alpha = 0.16f) else Color.Black.copy(alpha = 0.10f), style = Stroke(sw))
                drawArc(accentColor, -90f, anim * 360f, false, style = Stroke(sw, cap = StrokeCap.Round))
            }
        }
    } else {
        val trackColor = if (isDark) Color.White.copy(alpha = 0.16f) else Color.Black.copy(alpha = 0.10f)
        if (progress == null) {
            val inf = rememberInfiniteTransition(label = "linProg")
            val pos by inf.animateFloat(-0.35f, 1.0f, infiniteRepeatable(tween(1200, easing = LinearEasing)), label = "linProgPos")
            Canvas(modifier = modifier.fillMaxWidth().height(6.dp)) {
                val r = CornerRadius(size.height * 0.5f)
                drawRoundRect(trackColor, cornerRadius = r)
                val segW = size.width * 0.35f
                val left = (size.width * pos).coerceIn(0f, size.width)
                val right = (size.width * pos + segW).coerceIn(0f, size.width)
                if (right > left) {
                    drawRoundRect(accentColor, Offset(left, 0f), Size(right - left, size.height), cornerRadius = r)
                }
            }
        } else {
            val anim by animateFloatAsState(progress.coerceIn(0f, 1f), GlassMotion.smooth(0.28f), label = "detProg")
            Canvas(modifier = modifier.fillMaxWidth().height(6.dp)) {
                val r = CornerRadius(size.height * 0.5f)
                drawRoundRect(trackColor, cornerRadius = r)
                drawRoundRect(accentColor, size = Size(size.width * anim, size.height), cornerRadius = r)
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `Gauge` open-arc dial with animated needle sweep.
 */
@Composable
fun GlassGauge(
    value: Float,
    modifier: Modifier = Modifier,
    valueRange: ClosedFloatingPointRange<Float> = 0f..100f,
    label: String = "",
    size: Dp = 84.dp,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val frac = ((value - valueRange.start) / (valueRange.endInclusive - valueRange.start).coerceAtLeast(1e-6f)).coerceIn(0f, 1f)
    val anim by animateFloatAsState(frac, GlassMotion.smooth(0.36f), label = "gaugeFrac")
    Box(
        modifier = modifier
            .size(size)
            .clip(CircleShape)
            .background(LiquidGlassTokens.cardBackground(isDark)),
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.size(size - 16.dp)) {
            val sw = 6.dp.toPx()
            val track = if (isDark) Color.White.copy(alpha = 0.16f) else Color.Black.copy(alpha = 0.10f)
            drawArc(track, startAngle = 135f, sweepAngle = 270f, useCenter = false, style = Stroke(sw, cap = StrokeCap.Round))
            drawArc(
                brush = Brush.sweepGradient(listOf(accentColor.copy(alpha = 0.65f), accentColor)),
                startAngle = 135f,
                sweepAngle = 270f * anim,
                useCenter = false,
                style = Stroke(sw, cap = StrokeCap.Round),
            )
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                text = "${(value).toInt()}",
                fontSize = 18.sp,
                fontWeight = FontWeight.Bold,
                color = if (isDark) Color.White else Color(0xFF141414),
            )
            if (label.isNotEmpty()) {
                Text(
                    text = label,
                    fontSize = 10.sp,
                    color = if (isDark) Color.White.copy(alpha = 0.56f) else Color.Black.copy(alpha = 0.50f),
                )
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `Picker(.inline)` checkmark selection list inside a `Form` section.
 */
@Composable
fun GlassInlinePicker(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    Column(modifier = modifier.fillMaxWidth()) {
        options.forEachIndexed { idx, opt ->
            val selected = idx == selectedIndex
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(LiquidSquircleShape(CornerSize(12.dp), LiquidGlassTokens.CornerSmoothing))
                    .clickable { onSelect(idx) }
                    .padding(horizontal = 4.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(
                    text = opt,
                    fontSize = 15.sp,
                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                    color = if (selected) accentColor else ink,
                )
                AnimatedVisibility(
                    visible = selected,
                    enter = fadeIn(GlassMotion.contentFadeIn()) + scaleIn(GlassMotion.snappy(0.28f), initialScale = 0.6f),
                    exit = fadeOut(GlassMotion.contentFadeOut()),
                ) {
                    GlassSymbols.Check(color = accentColor, size = 15.dp)
                }
            }
            if (idx < options.lastIndex) GlassDivider()
        }
    }
}

/**
 * Mirrors SwiftUI 27 generic string `WheelPicker` with tap selection and center lens highlight.
 */
@Composable
fun GlassWheelPicker(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    if (options.isEmpty()) return
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val safe = selectedIndex.coerceIn(0, options.lastIndex)
    val shape = LiquidSquircleShape(CornerSize(18.dp), LiquidGlassTokens.CornerSmoothing)

    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .padding(vertical = 8.dp, horizontal = 8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        val prev = options.getOrNull(safe - 1)
        val curr = options[safe]
        val next = options.getOrNull(safe + 1)
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(28.dp)
                .clip(CircleShape)
                .clickable(enabled = prev != null) { onSelect(safe - 1) },
            contentAlignment = Alignment.Center,
        ) {
            Text(prev ?: "", fontSize = 13.sp, color = ink.copy(alpha = 0.36f))
        }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(34.dp)
                .clip(glassConcentricShape(18.dp, 8.dp))
                .background(if (isDark) Color.White.copy(alpha = 0.14f) else Color.White.copy(alpha = 0.85f)),
            contentAlignment = Alignment.Center,
        ) {
            AnimatedContent(
                targetState = curr,
                transitionSpec = { fadeIn(GlassMotion.contentFadeIn()) togetherWith fadeOut(GlassMotion.contentFadeOut()) },
                label = "wheelText",
            ) { label ->
                Text(label, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = ink)
            }
        }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(28.dp)
                .clip(CircleShape)
                .clickable(enabled = next != null) { onSelect(safe + 1) },
            contentAlignment = Alignment.Center,
        ) {
            Text(next ?: "", fontSize = 13.sp, color = ink.copy(alpha = 0.36f))
        }
    }
}

/** Mirrors SwiftUI 27 `Gauge(.linear)` with a clean solid label row and luminous progress bar. */
@Composable
fun GlassLinearGauge(
    value: Float,
    modifier: Modifier = Modifier,
    label: String = "",
    valueRange: ClosedFloatingPointRange<Float> = 0f..100f,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val span = (valueRange.endInclusive - valueRange.start).takeIf { it > 0.0001f } ?: 1f
    val fraction = ((value - valueRange.start) / span).coerceIn(0f, 1f)
    val animated by animateFloatAsState(fraction, label = "linearGauge")
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        if (label.isNotEmpty()) {
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(label, fontSize = 12.sp, color = ink.copy(alpha = 0.68f))
                Text("${(animated * 100f).toInt()}%", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = ink)
            }
        }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(10.dp)
                .clip(CircleShape)
                .background(LiquidGlassTokens.inputFill(isDark)),
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(animated.coerceAtLeast(0.02f))
                    .fillMaxHeight()
                    .clip(CircleShape)
                    .background(Brush.horizontalGradient(listOf(accentColor.copy(alpha = 0.72f), accentColor))),
            )
        }
    }
}
