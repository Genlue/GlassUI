// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.MutableTransitionState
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
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalDensity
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
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import kotlinx.coroutines.launch
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Add
import top.yukonga.glassui.kmp.icon.symbol.ArrowDown
import top.yukonga.glassui.kmp.icon.symbol.ChevronBackward
import top.yukonga.glassui.kmp.icon.symbol.ChevronForward
import top.yukonga.glassui.kmp.icon.symbol.ColorPicker
import top.yukonga.glassui.kmp.icon.symbol.ExpandMore1
import top.yukonga.glassui.kmp.icon.symbol.Ok
import top.yukonga.glassui.kmp.icon.symbol.Subtract
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.glassConcentricShape
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.theme.GlassTheme
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.roundToInt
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
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val minusInteraction = remember { MutableInteractionSource() }
    val plusInteraction = remember { MutableInteractionSource() }
    val minusPressed by minusInteraction.collectIsPressedAsState()
    val plusPressed by plusInteraction.collectIsPressedAsState()
    val canDec = value - step >= valueRange.first
    val canInc = value + step <= valueRange.last
    val anyPressed = (minusPressed && canDec) || (plusPressed && canInc)

    // SwiftUI 27 press swell: capsule expands slightly on press, active glyph swells,
    // and the counter rolls directionally before springing back to 1.0.
    val capsuleScale by animateFloatAsState(
        targetValue = if (anyPressed) 1.045f else 1f,
        animationSpec = if (anyPressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
        label = "stepperScale",
    )
    val minusIconScale by animateFloatAsState(
        targetValue = if (minusPressed && canDec) 1.16f else 1f,
        animationSpec = if (minusPressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
        label = "stepperMinusScale",
    )
    val plusIconScale by animateFloatAsState(
        targetValue = if (plusPressed && canInc) 1.16f else 1f,
        animationSpec = if (plusPressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
        label = "stepperPlusScale",
    )
    val minusBg by animateColorAsState(
        targetValue = if (minusPressed && canDec) LiquidGlassTokens.pressVeil(isDark) else Color.Transparent,
        animationSpec = if (minusPressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
        label = "stepperMinusBg",
    )
    val plusBg by animateColorAsState(
        targetValue = if (plusPressed && canInc) LiquidGlassTokens.pressVeil(isDark) else Color.Transparent,
        animationSpec = if (plusPressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
        label = "stepperPlusBg",
    )

    Row(
        modifier = modifier
            .graphicsLayer {
                scaleX = capsuleScale
                scaleY = capsuleScale
            }
            .height(36.dp)
            .clip(CircleShape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .border(0.75.dp, LiquidGlassTokens.cardBorder(isDark), CircleShape),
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
            Box(Modifier.graphicsLayer { scaleX = minusIconScale; scaleY = minusIconScale }) {
                Icon(
                    painter = rememberSymbolPainter(GlassIcons.Symbol.Subtract),
                    contentDescription = null,
                    tint = ink,
                    modifier = Modifier.size(14.dp),
                )
            }
        }
        Box(
            Modifier
                .width(0.6.dp)
                .height(18.dp)
                .background(LiquidGlassTokens.hairline(isDark)),
        )
        AnimatedContent(
            targetState = value,
            transitionSpec = {
                val up = targetState > initialState
                (slideInVertically(GlassMotion.snappy(0.28f)) { if (up) it / 2 else -it / 2 } + fadeIn(GlassMotion.contentFadeIn())) togetherWith
                    (slideOutVertically(GlassMotion.smooth(0.18f)) { if (up) -it / 2 else it / 2 } + fadeOut(GlassMotion.contentFadeOut()))
            },
            label = "stepperVal",
        ) { v ->
            Text(
                text = v.toString(),
                fontSize = 14.sp,
                fontWeight = FontWeight.SemiBold,
                color = ink,
                textAlign = TextAlign.Center,
                modifier = Modifier.width(34.dp),
            )
        }
        Box(
            Modifier
                .width(0.6.dp)
                .height(18.dp)
                .background(LiquidGlassTokens.hairline(isDark)),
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
            Box(Modifier.graphicsLayer { scaleX = plusIconScale; scaleY = plusIconScale }) {
                Icon(
                    painter = rememberSymbolPainter(GlassIcons.Symbol.Add),
                    contentDescription = null,
                    tint = ink,
                    modifier = Modifier.size(14.dp),
                )
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 / macOS / Windows `GlassPicker` (`.menu`) with **selected-row-anchored
 * popup positioning**: the currently selected option aligns directly over the trigger button,
 * expanding remaining options upward and downward around it with zero layout shift.
 */
@Composable
fun GlassPicker(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    accentColor: Color = GlassTheme.colorScheme.primary,
) {
    if (options.isEmpty()) return
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    var expanded by remember { mutableStateOf(false) }
    val safeIdx = selectedIndex.coerceIn(0, options.lastIndex)
    var anchoredIdx by remember { mutableIntStateOf(safeIdx) }
    var immediateDismiss by remember { mutableStateOf(false) }
    val triggerInteraction = remember { MutableInteractionSource() }
    val triggerPressed by triggerInteraction.collectIsPressedAsState()
    val triggerScale by animateFloatAsState(
        targetValue = if (triggerPressed) 1.045f else 1f,
        animationSpec = if (triggerPressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
        label = "pickerTriggerScale",
    )
    val triggerAlpha by animateFloatAsState(
        targetValue = if (expanded) 0f else 1f,
        animationSpec = if (immediateDismiss && !expanded) androidx.compose.animation.core.snap() else GlassMotion.smooth(0.14f),
        label = "pickerTriggerAlpha",
    )
    val chevronRot by animateFloatAsState(
        targetValue = if (expanded) 180f else 0f,
        animationSpec = GlassMotion.snappy(0.26f),
        label = "pickerChevronRot",
    )
    val menuVisibleState = remember { MutableTransitionState(false) }
    LaunchedEffect(expanded) { menuVisibleState.targetState = expanded }

    val density = LocalDensity.current
    val rowHeightDp = 38.dp
    val padDp = 6.dp
    val edgeMarginPx = with(density) { 12.dp.roundToPx() }
    val rowHeightPx = with(density) { rowHeightDp.toPx() }
    val padPx = with(density) { padDp.toPx() }
    // Freeze the menu's vertical anchor & pivot to the index latched at open time so selecting
    // a different option never repositions or flickers the popup mid-dismiss.
    val latchedIdx = anchoredIdx.coerceIn(0, options.lastIndex)
    val selCenterOffsetPx = padPx + latchedIdx * rowHeightPx + rowHeightPx * 0.5f
    val overlayHost = LocalGlassOverlayHost.current
    var triggerBounds by remember { mutableStateOf<Rect?>(null) }

    val menuRadius = GlassSurfaceRole.ContextMenu.cornerRadiusDp.dp
    val shape = remember(menuRadius) { LiquidSquircleShape(menuRadius) }
    val rowShape = remember(menuRadius, padDp) { glassConcentricShape(menuRadius, padDp) }
    val pivotFractionY = ((latchedIdx + 0.5f) / options.size.toFloat()).coerceIn(0f, 1f)
    val menuInk = glassOnChromeInk(isDark)

    @Composable
    fun PickerMenuSurface(surfaceBackdrop: Backdrop?) {
        if (!expanded && immediateDismiss) return
        val effectiveVisibleState = LocalGlassOverlayVisibleState.current ?: menuVisibleState
        AnimatedVisibility(
            visibleState = effectiveVisibleState,
            enter = fadeIn(GlassMotion.contentFadeIn()) +
                scaleIn(GlassMotion.menuEnter(), initialScale = 0.90f, transformOrigin = TransformOrigin(0.5f, pivotFractionY)),
            exit = fadeOut(GlassMotion.contentFadeOut()) +
                scaleOut(GlassMotion.menuExit(), targetScale = 0.94f, transformOrigin = TransformOrigin(0.5f, pivotFractionY)),
        ) {
            GlassLayeredSurface(
                backdrop = surfaceBackdrop,
                shape = shape,
                glass = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.ContextMenu),
                modifier = Modifier
                    .width(188.dp)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = {},
                    ),
                contentModifier = Modifier.padding(padDp),
            ) {
                Column {
                    options.forEachIndexed { idx, opt ->
                        val selected = idx == safeIdx
                        val rowInteraction = remember { MutableInteractionSource() }
                        val rowPressed by rowInteraction.collectIsPressedAsState()
                        val rowBg by animateColorAsState(
                            targetValue = when {
                                rowPressed -> LiquidGlassTokens.selectionBlock(accentColor)
                                selected -> LiquidGlassTokens.rowSelectedFill(accentColor, isDark)
                                else -> Color.Transparent
                            },
                            animationSpec = GlassMotion.smooth(0.14f),
                            label = "pickerRowBg$idx",
                        )
                        val rowFg = when {
                            rowPressed -> if (accentColor.luminance() > 0.58f) Color(0xFF111111) else Color.White
                            selected -> accentColor
                            else -> menuInk
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(rowHeightDp)
                                .glassBackgroundFill(rowShape, rowBg)
                                .clickable(
                                    interactionSource = rowInteraction,
                                    indication = null,
                                    onClick = {
                                        immediateDismiss = true
                                        expanded = false
                                        onSelect(idx)
                                    },
                                )
                                .padding(horizontal = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text(
                                text = opt,
                                fontSize = 16.sp,
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                                color = rowFg,
                            )
                            if (selected) {
                                Canvas(Modifier.size(12.dp)) {
                                    val p = Path().apply {
                                        moveTo(size.width * 0.12f, size.height * 0.52f)
                                        lineTo(size.width * 0.40f, size.height * 0.80f)
                                        lineTo(size.width * 0.88f, size.height * 0.22f)
                                    }
                                    drawPath(p, rowFg, style = Stroke(width = 1.9.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if (overlayHost != null) {
        val overlayKey = remember { Any() }
        GlassAnimatedOverlayRegistration(
            key = overlayKey,
            layer = GlassOverlayLayer.ContextMenu,
            visible = expanded,
            onDismissRequest = {
                immediateDismiss = false
                expanded = false
            },
            immediateExit = immediateDismiss,
        ) { compositedBackdrop ->
            if (!expanded && immediateDismiss) return@GlassAnimatedOverlayRegistration
            val safePadding = WindowInsets.safeDrawing.asPaddingValues()
            val topSafePx = with(density) { safePadding.calculateTopPadding().roundToPx() + edgeMarginPx }
            val bottomSafePx = with(density) { safePadding.calculateBottomPadding().roundToPx() + edgeMarginPx }
            var containerOrigin by remember { mutableStateOf(Offset.Zero) }
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .onGloballyPositioned { coords ->
                        if (coords.isAttached) containerOrigin = coords.positionInWindow()
                    },
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .semantics { contentDescription = "Dismiss picker menu" }
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                            onClick = {
                                immediateDismiss = false
                                expanded = false
                            },
                        ),
                )
                Layout(
                    modifier = Modifier.fillMaxSize(),
                    content = { PickerMenuSurface(compositedBackdrop ?: backdrop) },
                ) { measurables, constraints ->
                    val loose = Constraints(
                        minWidth = 0,
                        minHeight = 0,
                        maxWidth = constraints.maxWidth,
                        maxHeight = constraints.maxHeight,
                    )
                    val placeable = measurables.firstOrNull()?.measure(loose)
                    val w = constraints.maxWidth
                    val h = constraints.maxHeight
                    layout(w, h) {
                        if (placeable != null) {
                            val localAnchor = windowBoundsToLocal(triggerBounds, containerOrigin)
                            if (localAnchor != null) {
                                val anchorCenterY = localAnchor.top + localAnchor.height * 0.5f
                                val targetY = (anchorCenterY - selCenterOffsetPx).roundToInt()
                                val maxY = (h - placeable.height - bottomSafePx).coerceAtLeast(topSafePx)
                                val clampedY = targetY.coerceIn(topSafePx, maxY)
                                val maxX = (w - placeable.width - edgeMarginPx).coerceAtLeast(edgeMarginPx)
                                val preferredX = if (localAnchor.left + placeable.width <= w - edgeMarginPx) {
                                    localAnchor.left.roundToInt()
                                } else {
                                    (localAnchor.right - placeable.width).roundToInt()
                                }
                                val clampedX = preferredX.coerceIn(edgeMarginPx, maxX)
                                placeable.place(clampedX, clampedY)
                            } else {
                                placeable.place((w - placeable.width) / 2, (h - placeable.height) / 2)
                            }
                        }
                    }
                }
            }
        }
    }

    Box(
        modifier = modifier.onGloballyPositioned { coords ->
            if (coords.isAttached) triggerBounds = coords.boundsInWindow()
        },
    ) {
        Row(
            modifier = Modifier
                .graphicsLayer {
                    scaleX = triggerScale
                    scaleY = triggerScale
                    alpha = triggerAlpha
                }
                .height(38.dp)
                .clip(CircleShape)
                .background(LiquidGlassTokens.inputFill(isDark))
                .border(
                    width = if (expanded) 1.dp else 0.75.dp,
                    color = if (expanded) accentColor.copy(alpha = 0.75f) else LiquidGlassTokens.cardBorder(isDark),
                    shape = CircleShape,
                )
                .clickable(
                    interactionSource = triggerInteraction,
                    indication = null,
                    onClick = {
                        if (!expanded) {
                            anchoredIdx = safeIdx
                            immediateDismiss = false
                            expanded = true
                        } else {
                            immediateDismiss = false
                            expanded = false
                        }
                    },
                )
                .padding(horizontal = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            AnimatedContent(
                targetState = options[safeIdx],
                transitionSpec = { fadeIn(GlassMotion.contentFadeIn()) togetherWith fadeOut(GlassMotion.contentFadeOut()) },
                label = "pickerLabel",
            ) { label ->
                Text(label, fontSize = 16.sp, fontWeight = FontWeight.Medium, color = ink)
            }
            Canvas(Modifier.size(11.dp).graphicsLayer { rotationZ = chevronRot * 0.1f }) {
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
                val iconCol = if (expanded) accentColor else ink.copy(alpha = 0.72f)
                drawPath(up, iconCol, style = stroke)
                drawPath(down, iconCol, style = stroke)
            }
        }

        if (overlayHost == null && (expanded || (!immediateDismiss && menuVisibleState.currentState))) {
            val positionProvider = remember(edgeMarginPx, selCenterOffsetPx) {
                object : PopupPositionProvider {
                    override fun calculatePosition(
                        anchorBounds: IntRect,
                        windowSize: IntSize,
                        layoutDirection: LayoutDirection,
                        popupContentSize: IntSize,
                    ): IntOffset {
                        // Windows selectors.rs / SwiftUI 27 .menu positioning: glue the selected
                        // row's vertical center directly onto anchorBounds.center.y!
                        val anchorCenterY = anchorBounds.top + anchorBounds.height * 0.5f
                        val targetY = (anchorCenterY - selCenterOffsetPx).roundToInt()
                        val maxY = (windowSize.height - popupContentSize.height - edgeMarginPx).coerceAtLeast(edgeMarginPx)
                        val clampedY = targetY.coerceIn(edgeMarginPx, maxY)
                        val maxX = (windowSize.width - popupContentSize.width - edgeMarginPx).coerceAtLeast(edgeMarginPx)
                        val preferredX = if (anchorBounds.left + popupContentSize.width <= windowSize.width - edgeMarginPx) {
                            anchorBounds.left
                        } else {
                            anchorBounds.right - popupContentSize.width
                        }
                        val clampedX = preferredX.coerceIn(edgeMarginPx, maxX)
                        return IntOffset(clampedX, clampedY)
                    }
                }
            }

            Popup(
                popupPositionProvider = positionProvider,
                onDismissRequest = { expanded = false },
                properties = PopupProperties(focusable = false, dismissOnClickOutside = true, dismissOnBackPress = true),
            ) {
                PickerMenuSurface(backdrop)
            }
        }
    }
}

/**
 * Shared cylindrical 3D drum wheel powering [GlassNumberPicker], [GlassWheelPicker], and
 * [GlassTimePicker] with real vertical drag scrolling, velocity momentum fling, spring detent
 * snapping, perspective scale/rotation, and tap-to-scroll.
 */
@Composable
private fun GlassWheelColumn(
    items: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    label: String? = null,
    itemHeight: Dp = 32.dp,
    fontSize: Float = 15f,
    centerPillColor: Color? = null,
) {
    if (items.isEmpty()) return
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    val density = LocalDensity.current
    val itemHeightPx = with(density) { itemHeight.toPx() }.coerceAtLeast(1f)
    val safeIndex = selectedIndex.coerceIn(0, items.lastIndex)
    val maxIdx = items.lastIndex.toFloat()
    val scrollPos = remember { Animatable(safeIndex.toFloat()) }
    val scope = rememberCoroutineScope()
    val currentOnSelect by rememberUpdatedState(onSelect)
    var isDragging by remember { mutableStateOf(false) }

    LaunchedEffect(safeIndex, isDragging) {
        if (!isDragging && abs(scrollPos.value - safeIndex.toFloat()) > 0.001f) {
            scrollPos.animateTo(safeIndex.toFloat(), GlassMotion.snappy(0.32f))
        }
    }

    val shape = remember { LiquidSquircleShape(CornerSize(18.dp), LiquidGlassTokens.CornerSmoothing) }
    val pillShape = remember { glassConcentricShape(18.dp, 5.dp) }
    val pillBg = centerPillColor ?: LiquidGlassTokens.segmentedThumb(isDark)
    val pillScale by animateFloatAsState(
        targetValue = if (isDragging) 1.03f else 1f,
        animationSpec = GlassMotion.snappy(0.24f),
        label = "wheelPillScale",
    )
    val visibleSlots = 3 // center ± 1 (+ smooth entering edge items from ±2)
    val drumHeight = itemHeight * visibleSlots

    Column(
        modifier = modifier
            .clip(shape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .border(0.75.dp, LiquidGlassTokens.cardBorder(isDark), shape)
            .padding(vertical = 6.dp, horizontal = 5.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        if (label != null) {
            Text(label, fontSize = 12.sp, color = muted, modifier = Modifier.padding(bottom = 2.dp))
        }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(drumHeight)
                .clipToBounds()
                .pointerInput(items.size) {
                    val velocityTracker = VelocityTracker()
                    detectVerticalDragGestures(
                        onDragStart = {
                            isDragging = true
                            velocityTracker.resetTracking()
                        },
                        onDragCancel = {
                            isDragging = false
                            val target = scrollPos.value.roundToInt().coerceIn(0, items.lastIndex)
                            scope.launch { scrollPos.animateTo(target.toFloat(), GlassMotion.snappy(0.32f)) }
                            if (target != safeIndex) currentOnSelect(target)
                        },
                        onDragEnd = {
                            isDragging = false
                            val vy = velocityTracker.calculateVelocity().y
                            // Project brief momentum glide (in item slots) then spring-snap to detent
                            val projectedSlots = -(vy / itemHeightPx) * 0.16f
                            val target = (scrollPos.value + projectedSlots).roundToInt().coerceIn(0, items.lastIndex)
                            scope.launch {
                                scrollPos.animateTo(target.toFloat(), GlassMotion.snappy(0.36f))
                            }
                            if (target != safeIndex) currentOnSelect(target)
                        },
                        onVerticalDrag = { change, dragAmount ->
                            change.consume()
                            velocityTracker.addPosition(change.uptimeMillis, change.position)
                            val deltaSlots = -dragAmount / itemHeightPx
                            val raw = scrollPos.value + deltaSlots
                            // Rubber-band resistance past first/last item
                            val next = when {
                                raw < 0f -> (raw * 0.35f).coerceAtLeast(-0.45f)
                                raw > maxIdx -> (maxIdx + (raw - maxIdx) * 0.35f).coerceAtMost(maxIdx + 0.45f)
                                else -> raw
                            }
                            scope.launch { scrollPos.snapTo(next) }
                        },
                    )
                },
            contentAlignment = Alignment.Center,
        ) {
            // Center selection lens pill
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(itemHeight)
                    .graphicsLayer {
                        scaleX = pillScale
                        scaleY = pillScale
                    }
                    .clip(pillShape)
                    .background(pillBg)
                    .border(0.75.dp, LiquidGlassTokens.cardBorder(isDark), pillShape),
            )
            // Cylindrical drum items (only render slots within ±2 of current fractional position)
            val centerFloat = scrollPos.value
            val startIdx = (centerFloat - 2f).toInt().coerceAtLeast(0)
            val endIdx = (centerFloat + 2f).toInt().coerceAtMost(items.lastIndex)
            for (idx in startIdx..endIdx) {
                val rel = idx - centerFloat
                val dist = abs(rel).coerceAtMost(2f)
                val alpha = (1f - dist * 0.56f).coerceIn(0f, 1f)
                val scale = (1f - dist * 0.13f).coerceIn(0.72f, 1f)
                val rotX = (-rel * 28f).coerceIn(-56f, 56f)
                val isCenter = dist < 0.35f
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(itemHeight)
                        .graphicsLayer {
                            translationY = rel * itemHeightPx
                            this.alpha = alpha
                            scaleX = scale
                            scaleY = scale
                            rotationX = rotX
                            cameraDistance = 12f * density.density
                        }
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                            onClick = {
                                scope.launch { scrollPos.animateTo(idx.toFloat(), GlassMotion.snappy(0.32f)) }
                                if (idx != safeIndex) currentOnSelect(idx)
                            },
                        ),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = items[idx],
                        fontSize = fontSize.sp,
                        fontWeight = if (isCenter) FontWeight.SemiBold else FontWeight.Normal,
                        color = ink,
                        maxLines = 1,
                    )
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI `WheelPicker` for compact numeric selection with 3D cylindrical drag + fling
 * momentum + spring detent snapping.
 */
@Composable
fun GlassNumberPicker(
    value: Int,
    onValueChange: (Int) -> Unit,
    range: IntRange,
    modifier: Modifier = Modifier,
    label: String? = null,
) {
    val items = remember(range.first, range.last) { range.map { it.toString() } }
    val selectedIdx = (value - range.first).coerceIn(0, (items.size - 1).coerceAtLeast(0))
    GlassWheelColumn(
        items = items,
        selectedIndex = selectedIdx,
        onSelect = { idx -> onValueChange(range.first + idx) },
        modifier = modifier.width(66.dp),
        label = label,
        itemHeight = 32.dp,
        fontSize = 16f,
    )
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
) {
    var expanded by remember { mutableStateOf(false) }
    var eyedropperMode by remember { mutableStateOf(false) }
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    val accent = GlassTheme.colorScheme.primary
    val initialHsv = remember { selectedColor.toGlassHsv() }
    var hue by remember { mutableFloatStateOf(initialHsv.hue) }
    var saturation by remember { mutableFloatStateOf(initialHsv.saturation) }
    var value by remember { mutableFloatStateOf(initialHsv.value) }
    var alpha by remember { mutableFloatStateOf(selectedColor.alpha) }
    val hexInputState = rememberTextFieldState(selectedColor.toGlassHex())
    var hexFocused by remember { mutableStateOf(false) }

    LaunchedEffect(selectedColor) {
        val hsv = selectedColor.toGlassHsv()
        if (hsv.saturation > 0.001f) hue = hsv.hue
        saturation = hsv.saturation
        value = hsv.value
        alpha = selectedColor.alpha
        val formatted = selectedColor.toGlassHex()
        if (!hexFocused && hexInputState.text.toString() != formatted) {
            hexInputState.setTextAndPlaceCursorAtEnd(formatted)
        }
    }

    LaunchedEffect(hexInputState) {
        snapshotFlow { hexInputState.text.toString() }.collect { raw ->
            if (hexFocused) {
                parseGlassHexColor(raw)?.let(onColorSelected)
            }
        }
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
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    role = Role.Button,
                ) { expanded = !expanded }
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
            Text(text = labels.title, fontSize = 14.sp, fontWeight = FontWeight.Medium, color = ink, maxLines = 1)
            Text(text = selectedColor.toGlassHex(), fontSize = 13.sp, color = muted, maxLines = 1)
            val chevronRotation by animateFloatAsState(
                targetValue = if (expanded) 180f else 0f,
                animationSpec = GlassMotion.smooth(0.22f),
                label = "colorPickerChevron",
            )
            Box(Modifier.graphicsLayer { rotationZ = chevronRotation }) {
                Icon(
                    painter = rememberSymbolPainter(GlassIcons.Symbol.ArrowDown),
                    contentDescription = null,
                    tint = muted,
                    modifier = Modifier.size(14.dp),
                )
            }
        }
        AnimatedVisibility(
            visible = expanded,
            enter = fadeIn(GlassMotion.contentFadeIn()) + scaleIn(GlassMotion.menuEnter(), initialScale = 0.94f),
            exit = fadeOut(GlassMotion.contentFadeOut()) + scaleOut(GlassMotion.menuExit(), targetScale = 0.96f),
        ) {
            // Inline expanding panel: embedded in the content flow, so it stays solid (SwiftUI 27).
            val panelShape = remember { LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing) }
            Box(
                modifier = Modifier
                    .padding(top = 8.dp)
                    .width(292.dp)
                    .glassBackgroundFill(panelShape, LiquidGlassTokens.cardBackground(isDark))
                    .border(0.6.dp, LiquidGlassTokens.cardBorder(isDark), panelShape)
                    .padding(16.dp),
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(labels.presets, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = ink)
                    Box(
                        modifier = Modifier
                            .size(32.dp)
                            .clip(CircleShape)
                            .background(if (eyedropperMode) accent.copy(alpha = 0.22f) else Color.Transparent)
                            .semantics {
                                contentDescription = labels.eyedropper
                                selected = eyedropperMode
                            }
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
                                role = Role.Button,
                            ) { eyedropperMode = !eyedropperMode },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.ColorPicker),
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
                                .clickable(
                                    interactionSource = remember { MutableInteractionSource() },
                                    indication = null,
                                    role = Role.Button,
                                ) {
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
                    Text(labels.eyedropperHint, fontSize = 12.sp, color = accent)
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
                Text(labels.hue, fontSize = 12.sp, color = muted)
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
                Text(labels.alpha, fontSize = 12.sp, color = muted)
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
                        state = hexInputState,
                        lineLimits = TextFieldLineLimits.SingleLine,
                        inputTransformation = InputTransformation {
                            val raw = asCharSequence().toString()
                            val filtered = "#" + raw.removePrefix("#").filter { it in "0123456789abcdefABCDEF" }.take(8)
                            if (filtered != raw) {
                                replace(0, length, filtered)
                            }
                        },
                        textStyle = TextStyle(color = ink, fontSize = 14.sp, fontWeight = FontWeight.Medium),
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
                        Text("R ${glassChannel(selectedColor.red)}", fontSize = 12.sp, color = muted)
                        Text("G ${glassChannel(selectedColor.green)}", fontSize = 12.sp, color = muted)
                        Text("B ${glassChannel(selectedColor.blue)}", fontSize = 12.sp, color = muted)
                    }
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

/** Exact Gregorian calendar day-of-week for the 1st of `(year, month)` (`0 = Sun .. 6 = Sat`). */
internal fun gregorianFirstDayWeekday(year: Int, month: Int): Int {
    val t = intArrayOf(0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4)
    val y = if (month < 3) year - 1 else year
    val m = month.coerceIn(1, 12)
    return ((y + y / 4 - y / 100 + y / 400 + t[m - 1] + 1) % 7 + 7) % 7
}

/** Exact number of days in Gregorian `(year, month)`. */
internal fun gregorianDaysInMonth(year: Int, month: Int): Int = when (month) {
    4, 6, 9, 11 -> 30
    2 -> if ((year % 4 == 0 && year % 100 != 0) || year % 400 == 0) 29 else 28
    else -> 31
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
    daysInMonth: Int = gregorianDaysInMonth(year, month),
    firstDayWeekdayOffset: Int = gregorianFirstDayWeekday(year, month), // 0 = Sun
    accentColor: Color = GlassTheme.colorScheme.primary,
    weekdayLabels: List<String> = defaultWeekdayLabels,
    monthTitle: (year: Int, month: Int) -> String = { y, m -> "$y-$m" },
    previousMonthLabel: String = "Previous month",
    nextMonthLabel: String = "Next month",
    onDateSelected: ((year: Int, month: Int, day: Int) -> Unit)? = null,
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val shape = LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing)
    val controlShape = remember { glassConcentricShape(22.dp, 10.dp) }
    val weekdays = if (weekdayLabels.size == 7) weekdayLabels else defaultWeekdayLabels
    var curYear by remember(year) { mutableIntStateOf(year) }
    var curMonth by remember(month) { mutableIntStateOf(month) }
    val monthDays = remember(curYear, curMonth, year, month, daysInMonth) {
        if (curYear == year && curMonth == month) daysInMonth else gregorianDaysInMonth(curYear, curMonth)
    }
    val offset = remember(curYear, curMonth, year, month, firstDayWeekdayOffset) {
        if (curYear == year && curMonth == month) {
            ((firstDayWeekdayOffset % 7) + 7) % 7
        } else {
            val baseDelta = firstDayWeekdayOffset - gregorianFirstDayWeekday(year, month)
            ((gregorianFirstDayWeekday(curYear, curMonth) + baseDelta) % 7 + 7) % 7
        }
    }
    val totalCells = offset + monthDays
    val rows = (totalCells + 6) / 7

    Column(
        modifier = modifier
            .fillMaxWidth()
            .glassBackgroundFill(shape, LiquidGlassTokens.cardBackground(isDark))
            .border(0.6.dp, LiquidGlassTokens.cardBorder(isDark), shape)
            .padding(16.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(bottom = 12.dp, start = 4.dp, end = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                text = monthTitle(curYear, curMonth),
                fontSize = 18.sp,
                fontWeight = FontWeight.Bold,
                color = ink,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(controlShape)
                        .background(LiquidGlassTokens.inputFill(isDark))
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) {
                            if (curMonth == 1) {
                                curMonth = 12
                                curYear--
                            } else {
                                curMonth--
                            }
                        }
                        .semantics { contentDescription = previousMonthLabel },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.ChevronBackward),
                        contentDescription = null,
                        tint = accentColor,
                        modifier = Modifier.size(18.dp),
                    )
                }
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(controlShape)
                        .background(LiquidGlassTokens.inputFill(isDark))
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) {
                            if (curMonth == 12) {
                                curMonth = 1
                                curYear++
                            } else {
                                curMonth++
                            }
                        }
                        .semantics { contentDescription = nextMonthLabel },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.ChevronForward),
                        contentDescription = null,
                        tint = accentColor,
                        modifier = Modifier.size(18.dp),
                    )
                }
            }
        }
        Row(Modifier.fillMaxWidth()) {
            weekdays.forEach { wd ->
                Text(
                    text = wd,
                    fontSize = 13.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = ink.copy(alpha = 0.56f),
                    textAlign = TextAlign.Center,
                    modifier = Modifier.weight(1f),
                )
            }
        }
        Spacer(Modifier.height(6.dp))
        AnimatedContent(
            targetState = curYear * 12 + curMonth,
            transitionSpec = {
                val forward = targetState > initialState
                (slideInHorizontally(GlassMotion.snappy(0.32f)) { if (forward) it / 3 else -it / 3 } + fadeIn(GlassMotion.contentFadeIn())) togetherWith
                    (slideOutHorizontally(GlassMotion.smooth(0.22f)) { if (forward) -it / 3 else it / 3 } + fadeOut(GlassMotion.contentFadeOut()))
            },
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
                                        .clickable(
                                            interactionSource = remember { MutableInteractionSource() },
                                            indication = null,
                                        ) {
                                            onDaySelected(day)
                                            onDateSelected?.invoke(curYear, curMonth, day)
                                        },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Text(
                                        text = day.toString(),
                                        fontSize = 15.sp,
                                        fontWeight = if (isSel) FontWeight.Bold else FontWeight.Medium,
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
    accentColor: Color = GlassTheme.colorScheme.primary,
    weekdayLabels: List<String> = emptyList(),
    headerText: (year: Int, month: Int, selectedCount: Int) -> String = { y, m, count -> "$y-$m · $count selected" },
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val shape = LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing)
    val totalCells = firstDayWeekdayOffset + daysInMonth
    val rows = (totalCells + 6) / 7

    Column(
        modifier = modifier
            .fillMaxWidth()
            .glassBackgroundFill(shape, LiquidGlassTokens.cardBackground(isDark))
            .border(0.6.dp, LiquidGlassTokens.cardBorder(isDark), shape)
            .padding(16.dp),
    ) {
        Text(
            text = headerText(year, month, selectedDays.size),
            fontSize = 18.sp,
            fontWeight = FontWeight.Bold,
            color = ink,
            modifier = Modifier.padding(bottom = 10.dp),
        )
        if (weekdayLabels.size == 7) {
            Row(Modifier.fillMaxWidth()) {
                weekdayLabels.forEach { label ->
                    Text(
                        text = label,
                        fontSize = 13.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = ink.copy(alpha = 0.56f),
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
                                .clickable(
                                    interactionSource = remember { MutableInteractionSource() },
                                    indication = null,
                                ) { onToggleDay(day) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = day.toString(),
                                fontSize = 15.sp,
                                color = if (isSel) (if (accentColor.luminance() > 0.58f) Color(0xFF111111) else Color.White) else ink,
                                fontWeight = if (isSel) FontWeight.Bold else FontWeight.Medium,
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
    hourLabel: String = "Hour",
    minuteLabel: String = "Minute",
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    Row(
        modifier = modifier,
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        GlassNumberPicker(hour, { onTimeChange(it, minute) }, 0..23, label = hourLabel)
        Text(":", fontSize = 20.sp, fontWeight = FontWeight.Bold, color = ink)
        GlassNumberPicker(minute, { onTimeChange(hour, it) }, 0..59, label = minuteLabel)
    }
}

/** Default weekday labels for [GlassDatePicker] (Sunday-first). */
val defaultWeekdayLabels: List<String> = listOf("Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat")

/**
 * Circular indeterminate spinner used by [GlassButton] and [GlassProgressView].
 */
@Composable
fun GlassProgressSpinner(
    modifier: Modifier = Modifier,
    color: Color = GlassTheme.colorScheme.primary,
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
    accentColor: Color = GlassTheme.colorScheme.primary,
) {
    val isDark = isGlassDarkTheme()
    if (circular) {
        if (progress == null) {
            GlassProgressSpinner(modifier = modifier.size(28.dp), color = accentColor)
        } else {
            val anim by animateFloatAsState(progress.coerceIn(0f, 1f), GlassMotion.smooth(0.28f), label = "circProg")
            Canvas(modifier = modifier.size(32.dp)) {
                val sw = 3.2.dp.toPx()
                drawCircle(LiquidGlassTokens.progressTrack(isDark), style = Stroke(sw))
                drawArc(accentColor, -90f, anim * 360f, false, style = Stroke(sw, cap = StrokeCap.Round))
            }
        }
    } else {
        val trackColor = LiquidGlassTokens.progressTrack(isDark)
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
 *
 * @param value Current numeric value within [valueRange].
 * @param label Optional caption shown as a small subtitle beneath the value (e.g. `"进度"` or a
 *   unit). It is **not** the value text; if it happens to equal the formatted value it is hidden
 *   so the same string never renders twice.
 * @param valueFormatter Formats the primary center value text. Defaults to the truncated integer
 *   (`{ it.toInt().toString() }`); pass `{ "${it.toInt()}%" }` for percentage gauges.
 */
@Composable
fun GlassGauge(
    value: Float,
    modifier: Modifier = Modifier,
    valueRange: ClosedFloatingPointRange<Float> = 0f..100f,
    label: String = "",
    valueFormatter: (Float) -> String = { it.toInt().toString() },
    size: Dp = 84.dp,
    accentColor: Color = GlassTheme.colorScheme.primary,
) {
    val isDark = isGlassDarkTheme()
    val frac = ((value - valueRange.start) / (valueRange.endInclusive - valueRange.start).coerceAtLeast(1e-6f)).coerceIn(0f, 1f)
    val anim by animateFloatAsState(frac, GlassMotion.smooth(0.36f), label = "gaugeFrac")
    val valueText = valueFormatter(value)
    Box(
        modifier = modifier
            .size(size)
            .glassBackgroundFill(CircleShape, LiquidGlassTokens.cardBackground(isDark)),
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.size(size - 16.dp)) {
            val sw = 6.dp.toPx()
            val track = LiquidGlassTokens.progressTrack(isDark)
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
                text = valueText,
                fontSize = 18.sp,
                fontWeight = FontWeight.Bold,
                color = LiquidGlassTokens.primaryInk(isDark),
            )
            if (label.isNotEmpty() && label != valueText) {
                Text(
                    text = label,
                    fontSize = 12.sp,
                    color = LiquidGlassTokens.secondaryInk(isDark),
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
    accentColor: Color = GlassTheme.colorScheme.primary,
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    Column(modifier = modifier.fillMaxWidth()) {
        options.forEachIndexed { idx, opt ->
            val selected = idx == selectedIndex
            val rowInteraction = remember { MutableInteractionSource() }
            val pressed by rowInteraction.collectIsPressedAsState()
            val rowScale by animateFloatAsState(
                targetValue = if (pressed) 1.025f else 1f,
                animationSpec = if (pressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
                label = "inlinePickerScale$idx",
            )
            val rowBg by animateColorAsState(
                targetValue = if (pressed) LiquidGlassTokens.pressVeil(isDark) else Color.Transparent,
                animationSpec = GlassMotion.smooth(0.14f),
                label = "inlinePickerBg$idx",
            )
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .graphicsLayer { scaleX = rowScale; scaleY = rowScale }
                    .glassBackgroundFill(LiquidSquircleShape(CornerSize(12.dp), LiquidGlassTokens.CornerSmoothing), rowBg)
                    .clickable(interactionSource = rowInteraction, indication = null) { onSelect(idx) }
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
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.Ok),
                        contentDescription = null,
                        tint = accentColor,
                        modifier = Modifier.size(15.dp),
                    )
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
    GlassWheelColumn(
        items = options,
        selectedIndex = selectedIndex,
        onSelect = onSelect,
        modifier = modifier.fillMaxWidth(),
        itemHeight = 36.dp,
        fontSize = 15f,
    )
}

/** Mirrors SwiftUI 27 `Gauge(.linear)` with a clean solid label row and luminous progress bar. */
@Composable
fun GlassLinearGauge(
    value: Float,
    modifier: Modifier = Modifier,
    label: String = "",
    valueRange: ClosedFloatingPointRange<Float> = 0f..100f,
    accentColor: Color = GlassTheme.colorScheme.primary,
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val span = (valueRange.endInclusive - valueRange.start).takeIf { it > 0.0001f } ?: 1f
    val fraction = ((value - valueRange.start) / span).coerceIn(0f, 1f)
    val animated by animateFloatAsState(fraction, label = "linearGauge")
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        if (label.isNotEmpty()) {
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(label, fontSize = 13.sp, color = ink.copy(alpha = 0.68f))
                Text("${(animated * 100f).toInt()}%", fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = ink)
            }
        }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(10.dp)
                .clip(CircleShape)
                .background(LiquidGlassTokens.progressTrack(isDark)),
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
