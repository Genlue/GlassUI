// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.glass.internal.ScrimBackdrop
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Close1
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.utils.GlassIndication
import kotlin.math.roundToInt

/**
 * Mirrors SwiftUI 27 `.popover` with fluid origin scale + fade transition over composited Liquid
 * Glass and automatic outside-tap dismissal calling [onDismissRequest].
 *
 * The surface wraps its content's intrinsic width (no forced minimum width), caps at `300 dp`,
 * and lets long content wrap naturally.
 */
@Composable
fun GlassPopover(
    visible: Boolean,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    cornerRadius: Dp = GlassSurfaceRole.Popover.cornerRadiusDp.dp,
    anchorBoundsInWindow: Rect? = null,
    preferredEdge: GlassAnchorEdge = GlassAnchorEdge.Bottom,
    content: @Composable ColumnScope.() -> Unit,
) {
    if (LocalGlassOverlayHost.current != null && !LocalInsideGlassOverlayHost.current) {
        val overlayKey = remember { Any() }
        GlassAnimatedOverlayRegistration(
            key = overlayKey,
            layer = GlassOverlayLayer.Popover,
            visible = visible,
            onDismissRequest = onDismissRequest,
        ) { hostBackdrop ->
            GlassPopover(
                visible = visible,
                onDismissRequest = onDismissRequest,
                modifier = modifier,
                backdrop = hostBackdrop ?: backdrop,
                cornerRadius = cornerRadius,
                anchorBoundsInWindow = anchorBoundsInWindow,
                preferredEdge = preferredEdge,
                content = content,
            )
        }
        return
    }
    val visibleState = LocalGlassOverlayVisibleState.current ?: remember { MutableTransitionState(false) }.also {
        it.targetState = visible
    }
    if (!visible && !visibleState.currentState && visibleState.isIdle) return
    if (!LocalInsideGlassOverlayHost.current) {
        GlassOverlayBackHandler(enabled = visible, onDismissRequest = onDismissRequest)
    }
    AnchoredOverlayContainer(
        anchorBoundsInWindow = anchorBoundsInWindow,
        preferredEdge = preferredEdge,
        dismissContentDescription = "Dismiss popover",
        onDismissRequest = onDismissRequest,
    ) { transformOrigin ->
        AnimatedVisibility(
            visibleState = visibleState,
            enter = fadeIn(GlassMotion.smooth(0.16f)) +
                scaleIn(GlassMotion.smooth(0.20f), initialScale = 0.88f, transformOrigin = transformOrigin),
            exit = fadeOut(GlassMotion.smooth(0.12f)) +
                scaleOut(GlassMotion.smooth(0.14f), targetScale = 0.92f, transformOrigin = transformOrigin),
        ) {
            val shape = remember(cornerRadius) {
                LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
            }
            GlassLayeredSurface(
                backdrop = backdrop,
                shape = shape,
                glass = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Popover),
                modifier = modifier.widthIn(max = 300.dp),
                contentModifier = Modifier
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = {},
                    )
                    .padding(12.dp),
            ) {
                Column(content = content)
            }
        }
    }
}

/** Sheet detent stops mirroring SwiftUI 27 `.presentationDetents([.medium, .large])`. */
enum class GlassSheetDetent { Auto, Medium, Large }

/**
 * Mirrors SwiftUI 27 `.sheet` (floating rounded inset sheet respecting [WindowInsets.safeDrawing],
 * optional `leadingAction` / `trailingAction` header slots, drag-to-resize detents,
 * drag-to-dismiss handle, and smooth critically damped springs — `SHEET_ENTER` / `SHEET_EXIT`).
 */
@Composable
fun GlassSheet(
    visible: Boolean,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    title: String? = null,
    detent: GlassSheetDetent = GlassSheetDetent.Auto,
    showDetentToggle: Boolean = true,
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    cornerRadius: Dp = GlassSurfaceRole.Modal.cornerRadiusDp.dp,
    doneLabel: String = "Done",
    leadingAction: (@Composable () -> Unit)? = null,
    trailingAction: (@Composable () -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    if (LocalGlassOverlayHost.current != null && !LocalInsideGlassOverlayHost.current) {
        val overlayKey = remember { Any() }
        GlassAnimatedOverlayRegistration(
            key = overlayKey,
            layer = GlassOverlayLayer.Sheet,
            visible = visible,
            onDismissRequest = onDismissRequest,
        ) { hostBackdrop ->
            GlassSheet(
                visible = visible,
                onDismissRequest = onDismissRequest,
                modifier = modifier,
                title = title,
                detent = detent,
                showDetentToggle = showDetentToggle,
                backdrop = hostBackdrop ?: backdrop,
                cornerRadius = cornerRadius,
                doneLabel = doneLabel,
                leadingAction = leadingAction,
                trailingAction = trailingAction,
                content = content,
            )
        }
        return
    }
    val visibleState = LocalGlassOverlayVisibleState.current ?: remember { MutableTransitionState(false) }.also {
        it.targetState = visible
    }
    if (!visible && !visibleState.currentState && visibleState.isIdle) return
    if (!LocalInsideGlassOverlayHost.current) {
        GlassOverlayBackHandler(enabled = visible, onDismissRequest = onDismissRequest)
    }
    val isDark = isGlassDarkTheme()
    val ink = glassOnChromeInk(isDark)
    val scrimColor = LiquidGlassTokens.modalScrim(isDark)
    val density = LocalDensity.current
    var dragOffsetY by remember { mutableFloatStateOf(0f) }
    var isDragging by remember { mutableStateOf(false) }
    var currentDetent by remember(detent, visible) { mutableStateOf(detent) }

    BoxWithConstraints(modifier = modifier.fillMaxSize()) {
        val safeInsets = WindowInsets.safeDrawing.asPaddingValues()
        val availableHeight = maxOf(
            maxHeight - safeInsets.calculateTopPadding() - safeInsets.calculateBottomPadding(),
            0.dp,
        )
        // Keep a comfortable, tappable scrim strip above the Large sheet on every screen height.
        val minTopScrim = 72.dp
        val largeHeight = minOf(maxOf(availableHeight - minTopScrim, 280.dp), 620.dp)
        val mediumHeight = minOf(maxOf(availableHeight * 0.5f, 280.dp), 360.dp)

        // Live finger-tracking height & downward dismiss offset:
        // - Dragging up from Medium smoothly stretches the sheet toward Large (with rubber-band above Large).
        // - Dragging down from Large smoothly shrinks toward Medium, then slides down to dismiss.
        // - Releasing smoothly settles to the nearest detent with GlassMotion.sheetEnter().
        val dragDeltaDp = with(density) { dragOffsetY.toDp() }
        val baseHeightDp = when (currentDetent) {
            GlassSheetDetent.Large -> largeHeight
            GlassSheetDetent.Medium -> mediumHeight
            GlassSheetDetent.Auto -> mediumHeight
        }
        val rawHeightDp = baseHeightDp - dragDeltaDp
        val targetHeightDp = when {
            rawHeightDp > largeHeight -> largeHeight + (rawHeightDp - largeHeight) * 0.22f
            rawHeightDp < mediumHeight -> mediumHeight
            else -> rawHeightDp
        }.coerceAtMost(largeHeight + 28.dp)
        val animHeightDp by animateDpAsState(
            targetValue = targetHeightDp,
            animationSpec = GlassMotion.sheetEnter(),
            label = "sheetDetentHeight",
        )
        val effectiveHeightDp = if (isDragging) targetHeightDp else animHeightDp

        val targetDownOffsetPx = if (currentDetent == GlassSheetDetent.Auto) {
            dragOffsetY.coerceAtLeast(0f)
        } else {
            with(density) { (mediumHeight - rawHeightDp).toPx() }.coerceAtLeast(0f)
        }
        val animDownOffsetPx by animateFloatAsState(
            targetValue = targetDownOffsetPx,
            animationSpec = GlassMotion.sheetEnter(),
            label = "sheetDragY",
        )
        val effectiveDownOffsetPx = if (isDragging) targetDownOffsetPx else animDownOffsetPx

        AnimatedVisibility(
            visibleState = visibleState,
            enter = fadeIn(GlassMotion.contentFadeIn()),
            exit = fadeOut(GlassMotion.contentFadeOut()),
        ) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(scrimColor)
                    .semantics { contentDescription = "Dismiss dialog" }
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = onDismissRequest,
                    ),
            )
        }
        AnimatedVisibility(
            visibleState = visibleState,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .windowInsetsPadding(WindowInsets.safeDrawing),
            enter = slideInVertically(GlassMotion.sheetEnter()) { it } + fadeIn(GlassMotion.contentFadeIn()),
            exit = slideOutVertically(GlassMotion.sheetExit()) { it } + fadeOut(GlassMotion.contentFadeOut()),
        ) {
            val shape = remember(cornerRadius) {
                LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
            }
            val heightMod = if (currentDetent == GlassSheetDetent.Auto) {
                Modifier
            } else {
                Modifier.height(effectiveHeightDp)
            }
            val maxUpDragPx = with(density) { (largeHeight - mediumHeight + 128.dp).toPx() }
            val detentThresholdPx = with(density) { 56.dp.toPx() }
            val dismissThresholdPx = with(density) { 110.dp.toPx() }
            GlassLayeredSurface(
                backdrop = backdrop,
                shape = shape,
                glass = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Modal),
                scrimColor = scrimColor,
                modifier = Modifier
                    .fillMaxWidth()
                    .then(heightMod)
                    .padding(horizontal = 12.dp, vertical = 8.dp)
                    .offset { IntOffset(0, effectiveDownOffsetPx.roundToInt().coerceAtLeast(0)) },
                contentModifier = Modifier
                    .fillMaxWidth()
                    .pointerInput(onDismissRequest, currentDetent, showDetentToggle, maxUpDragPx) {
                        detectVerticalDragGestures(
                            onDragStart = { isDragging = true },
                            onDragEnd = {
                                val endDeltaDp = with(density) { dragOffsetY.toDp() }
                                val endRawHeight = baseHeightDp - endDeltaDp
                                val endDownPx = if (currentDetent == GlassSheetDetent.Auto) {
                                    dragOffsetY.coerceAtLeast(0f)
                                } else {
                                    with(density) { (mediumHeight - endRawHeight).toPx() }.coerceAtLeast(0f)
                                }
                                when {
                                    endDownPx > dismissThresholdPx -> onDismissRequest()
                                    showDetentToggle && dragOffsetY < -detentThresholdPx && currentDetent == GlassSheetDetent.Medium ->
                                        currentDetent = GlassSheetDetent.Large
                                    showDetentToggle && dragOffsetY > detentThresholdPx && currentDetent == GlassSheetDetent.Large ->
                                        currentDetent = GlassSheetDetent.Medium
                                }
                                isDragging = false
                                dragOffsetY = 0f
                            },
                            onDragCancel = {
                                isDragging = false
                                dragOffsetY = 0f
                            },
                            onVerticalDrag = { _, delta ->
                                dragOffsetY = (dragOffsetY + delta).coerceAtLeast(-maxUpDragPx)
                            },
                        )
                    }
                    .padding(horizontal = 18.dp, vertical = 12.dp),
            ) { nestedBackdrop ->
                Column(modifier = Modifier.fillMaxWidth()) {
                    // Grabber pill (tap to toggle Medium / Large when detents enabled)
                    Box(
                        modifier = Modifier
                            .align(Alignment.CenterHorizontally)
                            .padding(bottom = 12.dp)
                            .size(width = 40.dp, height = 5.dp)
                            .clip(CircleShape)
                            .background(if (isDark) Color.White.copy(alpha = 0.28f) else Color.Black.copy(alpha = 0.20f))
                            .semantics { contentDescription = "Toggle sheet size" }
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
                                enabled = showDetentToggle && detent != GlassSheetDetent.Auto,
                            ) {
                                currentDetent = if (currentDetent == GlassSheetDetent.Medium) GlassSheetDetent.Large else GlassSheetDetent.Medium
                            },
                    )
                    if (!title.isNullOrEmpty() || leadingAction != null || trailingAction != null) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(bottom = 12.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                                leadingAction?.invoke()
                            }
                            if (!title.isNullOrEmpty()) {
                                Text(
                                    title,
                                    fontSize = 20.sp,
                                    fontWeight = FontWeight.Bold,
                                    color = ink,
                                    textAlign = TextAlign.Center,
                                )
                            }
                            Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterEnd) {
                                if (trailingAction != null) {
                                    trailingAction()
                                } else {
                                    GlassButton(
                                        text = doneLabel,
                                        onClick = onDismissRequest,
                                        style = GlassButtonStyle.GlassProminent,
                                        backdrop = nestedBackdrop,
                                    )
                                }
                            }
                        }
                    }
                    content()
                    Spacer(Modifier.height(8.dp))
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `.alert` (centered composited liquid glass modal with `ALERT_ENTER` /
 * `ALERT_EXIT`). Supports an optional [inputState] ([TextFieldState]) or custom [content] slot.
 */
@Composable
fun GlassAlert(
    visible: Boolean,
    title: String,
    message: String = "",
    confirmText: String = "OK",
    onConfirm: () -> Unit,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    cancelText: String? = "Cancel",
    onCancel: (() -> Unit)? = null,
    destructive: Boolean = false,
    inputState: TextFieldState? = null,
    inputValue: String? = null,
    onInputValueChange: ((String) -> Unit)? = null,
    inputPlaceholder: String = "Enter text...",
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    content: (@Composable ColumnScope.() -> Unit)? = null,
) {
    if (LocalGlassOverlayHost.current != null && !LocalInsideGlassOverlayHost.current) {
        val overlayKey = remember { Any() }
        GlassAnimatedOverlayRegistration(
            key = overlayKey,
            layer = GlassOverlayLayer.Alert,
            visible = visible,
            onDismissRequest = onDismissRequest,
        ) { hostBackdrop ->
            GlassAlert(
                visible = visible,
                title = title,
                message = message,
                confirmText = confirmText,
                onConfirm = onConfirm,
                onDismissRequest = onDismissRequest,
                modifier = modifier,
                cancelText = cancelText,
                onCancel = onCancel,
                destructive = destructive,
                inputState = inputState,
                inputValue = inputValue,
                onInputValueChange = onInputValueChange,
                inputPlaceholder = inputPlaceholder,
                backdrop = hostBackdrop ?: backdrop,
                content = content,
            )
        }
        return
    }
    val visibleState = LocalGlassOverlayVisibleState.current ?: remember { MutableTransitionState(false) }.also {
        it.targetState = visible
    }
    if (!visible && !visibleState.currentState && visibleState.isIdle) return
    if (!LocalInsideGlassOverlayHost.current) {
        GlassOverlayBackHandler(enabled = visible, onDismissRequest = onDismissRequest)
    }
    val isDark = isGlassDarkTheme()
    val ink = glassOnChromeInk(isDark)
    val secondaryInk = glassOnChromeSecondaryInk(isDark)
    val scrimColor = LiquidGlassTokens.modalScrim(isDark)
    val shape = remember { LiquidSquircleShape(CornerSize(GlassSurfaceRole.Modal.cornerRadiusDp.dp), LiquidGlassTokens.CornerSmoothing) }

    Box(modifier = modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
        AnimatedVisibility(visibleState = visibleState, enter = fadeIn(GlassMotion.contentFadeIn()), exit = fadeOut(GlassMotion.contentFadeOut())) {
            Box(
                Modifier
                    .fillMaxSize()
                    .background(scrimColor)
                    .semantics { contentDescription = "Dismiss dialog" }
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = onDismissRequest,
                    ),
            )
        }
        AnimatedVisibility(
            visibleState = visibleState,
            enter = fadeIn(GlassMotion.contentFadeIn()) + scaleIn(GlassMotion.alertEnter(), initialScale = 0.92f),
            exit = fadeOut(GlassMotion.contentFadeOut()) + scaleOut(GlassMotion.alertExit(), targetScale = 0.95f),
        ) {
            GlassLayeredSurface(
                backdrop = backdrop,
                shape = shape,
                glass = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Modal),
                scrimColor = scrimColor,
                modifier = Modifier
                    .widthIn(min = 276.dp, max = 330.dp)
                    .padding(horizontal = 20.dp),
                contentModifier = Modifier.padding(22.dp),
            ) { nestedBackdrop ->
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Text(title, fontSize = 20.sp, fontWeight = FontWeight.Bold, color = ink, textAlign = TextAlign.Center)
                    if (message.isNotEmpty()) {
                        Spacer(Modifier.height(8.dp))
                        Text(message, fontSize = 15.sp, fontWeight = FontWeight.Medium, color = secondaryInk, textAlign = TextAlign.Center)
                    }
                    if (content != null) {
                        Spacer(Modifier.height(12.dp))
                        content()
                    }
                    val activeInputState = if (inputState != null) {
                        inputState
                    } else if (inputValue != null && onInputValueChange != null) {
                        val bridged = rememberTextFieldState(inputValue)
                        LaunchedEffect(inputValue) {
                            if (bridged.text.toString() != inputValue) bridged.setTextAndPlaceCursorAtEnd(inputValue)
                        }
                        LaunchedEffect(bridged) {
                            snapshotFlow { bridged.text.toString() }.collect(onInputValueChange)
                        }
                        bridged
                    } else {
                        null
                    }
                    if (activeInputState != null) {
                        Spacer(Modifier.height(12.dp))
                        GlassTextField(
                            state = activeInputState,
                            placeholder = inputPlaceholder,
                            lineLimits = TextFieldLineLimits.SingleLine,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                    Spacer(Modifier.height(18.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        if (cancelText != null) {
                            GlassButton(
                                text = cancelText,
                                onClick = { (onCancel ?: onDismissRequest)() },
                                style = GlassButtonStyle.Glass,
                                backdrop = nestedBackdrop,
                                modifier = Modifier.weight(1f),
                            )
                        }
                        GlassButton(
                            text = confirmText,
                            onClick = {
                                onConfirm()
                                onDismissRequest()
                            },
                            style = if (destructive) GlassButtonStyle.Destructive else GlassButtonStyle.GlassProminent,
                            backdrop = nestedBackdrop,
                            modifier = Modifier.weight(1f),
                        )
                    }
                }
            }
        }
    }
}

/**
 * Action item for [GlassConfirmationDialog].
 */
data class GlassDialogAction(
    val title: String,
    val destructive: Boolean = false,
    val onClick: () -> Unit,
)

/**
 * Mirrors SwiftUI 27 `.confirmationDialog` (stacked glass action buttons + separate cancel pill).
 * Automatically samples [LocalGlassCompositedBackdrop] so `GlassNavigationBar` underneath blurs
 * smoothly instead of peeking through unblurred.
 */
@Composable
fun GlassConfirmationDialog(
    visible: Boolean,
    title: String,
    actions: List<GlassDialogAction>,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    cancelText: String = "Cancel",
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
) {
    if (LocalGlassOverlayHost.current != null && !LocalInsideGlassOverlayHost.current) {
        val overlayKey = remember { Any() }
        GlassAnimatedOverlayRegistration(
            key = overlayKey,
            layer = GlassOverlayLayer.ConfirmationDialog,
            visible = visible,
            onDismissRequest = onDismissRequest,
        ) { hostBackdrop ->
            GlassConfirmationDialog(
                visible = visible,
                title = title,
                actions = actions,
                onDismissRequest = onDismissRequest,
                modifier = modifier,
                cancelText = cancelText,
                backdrop = hostBackdrop ?: backdrop,
            )
        }
        return
    }
    val visibleState = LocalGlassOverlayVisibleState.current ?: remember { MutableTransitionState(false) }.also {
        it.targetState = visible
    }
    if (!visible && !visibleState.currentState && visibleState.isIdle) return
    if (!LocalInsideGlassOverlayHost.current) {
        GlassOverlayBackHandler(enabled = visible, onDismissRequest = onDismissRequest)
    }
    val isDark = isGlassDarkTheme()
    val secondaryInk = glassOnChromeSecondaryInk(isDark)
    val scrimColor = LiquidGlassTokens.modalScrim(isDark)
    val currentScrimState = rememberUpdatedState(scrimColor)
    val scrimBackdrop = remember(backdrop, isDark) {
        backdrop?.let { ScrimBackdrop(it, currentScrimState) }
    }
    val shape = remember { LiquidSquircleShape(CornerSize(GlassSurfaceRole.Modal.cornerRadiusDp.dp), LiquidGlassTokens.CornerSmoothing) }

    Box(modifier = modifier.fillMaxSize()) {
        AnimatedVisibility(visibleState = visibleState, enter = fadeIn(GlassMotion.smooth(0.18f)), exit = fadeOut(GlassMotion.smooth(0.14f))) {
            Box(
                Modifier
                    .fillMaxSize()
                    .background(scrimColor)
                    .semantics { contentDescription = "Dismiss dialog" }
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = onDismissRequest,
                    ),
            )
        }
        AnimatedVisibility(
            visibleState = visibleState,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .windowInsetsPadding(WindowInsets.safeDrawing),
            enter = slideInVertically(GlassMotion.sheetEnter()) { it } + fadeIn(GlassMotion.smooth(0.18f)),
            exit = slideOutVertically(GlassMotion.sheetExit()) { it } + fadeOut(GlassMotion.smooth(0.14f)),
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                GlassLayeredSurface(
                    backdrop = backdrop,
                    shape = shape,
                    glass = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Modal),
                    scrimColor = scrimColor,
                    modifier = Modifier.fillMaxWidth(),
                    contentModifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
                ) {
                    Column(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Text(
                            text = title,
                            fontSize = 15.sp,
                            fontWeight = FontWeight.Bold,
                            color = secondaryInk,
                            modifier = Modifier.padding(vertical = 10.dp),
                        )
                        val rowPressColor = LiquidGlassTokens.pressVeil(isDark)
                        val modalCorner = GlassSurfaceRole.Modal.cornerRadiusDp.dp
                        actions.forEachIndexed { idx, action ->
                            GlassDivider()
                            val isLast = idx == actions.lastIndex
                            val rowShape = remember(isLast, modalCorner) {
                                if (isLast) {
                                    LiquidSquircleShape(
                                        topStart = 0.dp,
                                        topEnd = 0.dp,
                                        bottomEnd = modalCorner,
                                        bottomStart = modalCorner,
                                        smoothing = LiquidGlassTokens.CornerSmoothing,
                                    )
                                } else {
                                    LiquidSquircleShape(0.dp)
                                }
                            }
                            val rowIndication = remember(rowPressColor, rowShape) {
                                GlassIndication(
                                    color = rowPressColor.copy(alpha = 1f),
                                    pressAlpha = rowPressColor.alpha,
                                    shape = rowShape,
                                )
                            }
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .semantics { contentDescription = action.title }
                                    .clickable(
                                        interactionSource = remember { MutableInteractionSource() },
                                        indication = rowIndication,
                                    ) {
                                        action.onClick()
                                        onDismissRequest()
                                    }
                                    .padding(vertical = 13.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    text = action.title,
                                    fontSize = 18.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = if (action.destructive) LiquidGlassTokens.DestructiveColor else GlassTheme.colorScheme.primary,
                                )
                            }
                        }
                    }
                }
                GlassButton(
                    text = cancelText,
                    onClick = onDismissRequest,
                    style = GlassButtonStyle.Glass,
                    backdrop = scrimBackdrop ?: backdrop,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `DisclosureGroup` with rotating chevron and smooth spring expansion.
 */
@Composable
fun GlassDisclosureGroup(
    title: String,
    expanded: Boolean,
    onExpandedChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val secondaryInk = LiquidGlassTokens.secondaryInk(isDark)
    val chevronRot by animateFloatAsState(if (expanded) 90f else 0f, GlassMotion.disclosure(), label = "disclosureRot")
    val shape = remember { LiquidSquircleShape(CornerSize(18.dp), LiquidGlassTokens.CornerSmoothing) }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .glassBackgroundFill(shape, LiquidGlassTokens.cardBackground(isDark))
            .border(0.8.dp, LiquidGlassTokens.cardBorder(isDark), shape)
            .padding(horizontal = 16.dp, vertical = 12.dp),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = { onExpandedChange(!expanded) },
                )
                .padding(vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(title, fontSize = 17.sp, fontWeight = FontWeight.Bold, color = ink)
            Canvas(Modifier.size(14.dp).graphicsLayer { rotationZ = chevronRot }) {
                val p = Path().apply {
                    moveTo(size.width * 0.34f, size.height * 0.16f)
                    lineTo(size.width * 0.72f, size.height * 0.5f)
                    lineTo(size.width * 0.34f, size.height * 0.84f)
                }
                drawPath(p, secondaryInk, style = Stroke(width = 1.6.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
            }
        }
        AnimatedVisibility(
            visible = expanded,
            enter = expandVertically(GlassMotion.disclosure()) + fadeIn(GlassMotion.smooth(0.18f)),
            exit = shrinkVertically(GlassMotion.disclosure()) + fadeOut(GlassMotion.smooth(0.12f)),
        ) {
            Column(modifier = Modifier.padding(top = 8.dp), content = content)
        }
    }
}

/**
 * Mirrors SwiftUI 27 `.fullScreenCover` smooth slide-up fullscreen modal respecting safe-area insets.
 */
@Composable
fun GlassFullScreenCover(
    visible: Boolean,
    title: String,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    content: @Composable ColumnScope.() -> Unit,
) {
    if (LocalGlassOverlayHost.current != null && !LocalInsideGlassOverlayHost.current) {
        val overlayKey = remember { Any() }
        GlassAnimatedOverlayRegistration(
            key = overlayKey,
            layer = GlassOverlayLayer.FullScreenCover,
            visible = visible,
            onDismissRequest = onDismissRequest,
        ) { hostBackdrop ->
            GlassFullScreenCover(
                visible = visible,
                title = title,
                onDismissRequest = onDismissRequest,
                modifier = modifier,
                backdrop = hostBackdrop ?: backdrop,
                content = content,
            )
        }
        return
    }
    val visibleState = LocalGlassOverlayVisibleState.current ?: remember { MutableTransitionState(false) }.also {
        it.targetState = visible
    }
    if (!visible && !visibleState.currentState && visibleState.isIdle) return
    if (!LocalInsideGlassOverlayHost.current) {
        GlassOverlayBackHandler(enabled = visible, onDismissRequest = onDismissRequest)
    }
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    AnimatedVisibility(
        visibleState = visibleState,
        modifier = modifier.fillMaxSize(),
        enter = slideInVertically(GlassMotion.sheetEnter()) { it } + fadeIn(GlassMotion.contentFadeIn()),
        exit = slideOutVertically(GlassMotion.sheetExit()) { it } + fadeOut(GlassMotion.contentFadeOut()),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .background(LiquidGlassTokens.pageBackground(isDark))
                .windowInsetsPadding(WindowInsets.safeDrawing),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(title, fontSize = 24.sp, fontWeight = FontWeight.Bold, color = ink)
                GlassIconButton(onClick = onDismissRequest, backdrop = backdrop, contentDescription = "Close") {
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.Close1),
                        contentDescription = null,
                        tint = ink,
                        modifier = Modifier.size(15.dp),
                    )
                }
            }
            GlassDivider()
            Column(
                modifier = Modifier.fillMaxSize().padding(16.dp),
                content = content,
            )
        }
    }
}
