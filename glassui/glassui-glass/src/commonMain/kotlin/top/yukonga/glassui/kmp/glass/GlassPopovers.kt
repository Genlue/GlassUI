// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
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
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.glass.internal.ScrimBackdrop
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.glassConcentricShape
import top.yukonga.glassui.kmp.theme.GlassTheme
import kotlin.math.roundToInt

/**
 * Mirrors SwiftUI 27 `.popover` with fluid origin scale + fade transition over LiquidTab glass.
 */
@Composable
fun GlassPopover(
    visible: Boolean,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    cornerRadius: Dp = GlassSurfaceRole.Popover.cornerRadiusDp.dp,
    content: @Composable ColumnScope.() -> Unit,
) {
    AnimatedVisibility(
        visible = visible,
        enter = fadeIn(GlassMotion.smooth(0.16f)) + scaleIn(GlassMotion.smooth(0.20f), initialScale = 0.92f),
        exit = fadeOut(GlassMotion.smooth(0.12f)) + scaleOut(GlassMotion.smooth(0.14f), targetScale = 0.94f),
    ) {
        val shape = remember(cornerRadius) {
            LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
        }
        GlassLayeredSurface(
            backdrop = backdrop,
            shape = shape,
            glass = LiquidGlass.Overlay.withRole(GlassSurfaceRole.Popover),
            modifier = modifier.widthIn(min = 180.dp, max = 300.dp),
            contentModifier = Modifier
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = {},
                )
                .padding(14.dp),
        ) {
            Column(content = content)
        }
    }
}

/** Sheet detent stops mirroring SwiftUI 27 `.presentationDetents([.medium, .large])`. */
enum class GlassSheetDetent { Auto, Medium, Large }

/**
 * Mirrors SwiftUI 27 `.sheet` (floating rounded inset sheet with drag-to-resize detents,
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
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    cornerRadius: Dp = GlassSurfaceRole.Modal.cornerRadiusDp.dp,
    doneLabel: String = "Done",
    content: @Composable ColumnScope.() -> Unit,
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val scrimColor = LiquidGlassTokens.modalScrim(isDark)
    var dragOffsetY by remember { mutableFloatStateOf(0f) }
    var currentDetent by remember(detent, visible) { mutableStateOf(detent) }
    val animOffsetY by animateFloatAsState(dragOffsetY, GlassMotion.sheetEnter(), label = "sheetDragY")

    Box(modifier = modifier.fillMaxSize()) {
        AnimatedVisibility(
            visible = visible,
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
            visible = visible,
            modifier = Modifier.align(Alignment.BottomCenter),
            enter = slideInVertically(GlassMotion.sheetEnter()) { it } + fadeIn(GlassMotion.contentFadeIn()),
            exit = slideOutVertically(GlassMotion.sheetExit()) { it } + fadeOut(GlassMotion.contentFadeOut()),
        ) {
            val shape = remember(cornerRadius) {
                LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
            }
            val heightMod = when (currentDetent) {
                GlassSheetDetent.Medium -> Modifier.height(360.dp)
                GlassSheetDetent.Large -> Modifier.height(620.dp)
                GlassSheetDetent.Auto -> Modifier
            }
            GlassLayeredSurface(
                backdrop = backdrop,
                shape = shape,
                glass = LiquidGlass.Overlay.withRole(GlassSurfaceRole.Modal),
                scrimColor = scrimColor,
                modifier = Modifier
                    .fillMaxWidth()
                    .then(heightMod)
                    .padding(horizontal = 12.dp, vertical = 12.dp)
                    .offset { IntOffset(0, animOffsetY.roundToInt().coerceAtLeast(0)) },
                contentModifier = Modifier
                    .fillMaxWidth()
                    .pointerInput(onDismissRequest, currentDetent) {
                        detectVerticalDragGestures(
                            onDragEnd = {
                                when {
                                    dragOffsetY > 150f -> onDismissRequest()
                                    dragOffsetY < -80f && currentDetent == GlassSheetDetent.Medium -> currentDetent = GlassSheetDetent.Large
                                    dragOffsetY > 70f && currentDetent == GlassSheetDetent.Large -> currentDetent = GlassSheetDetent.Medium
                                }
                                dragOffsetY = 0f
                            },
                            onDragCancel = { dragOffsetY = 0f },
                            onVerticalDrag = { _, delta ->
                                dragOffsetY = (dragOffsetY + delta).coerceAtLeast(-110f)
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
                            .clickable(enabled = showDetentToggle && detent != GlassSheetDetent.Auto) {
                                currentDetent = if (currentDetent == GlassSheetDetent.Medium) GlassSheetDetent.Large else GlassSheetDetent.Medium
                            },
                    )
                    if (!title.isNullOrEmpty()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(bottom = 12.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(title, fontSize = 18.sp, fontWeight = FontWeight.SemiBold, color = ink)
                            GlassButton(
                                text = doneLabel,
                                onClick = onDismissRequest,
                                style = GlassButtonStyle.GlassProminent,
                                backdrop = nestedBackdrop,
                            )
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
 * Mirrors SwiftUI 27 `.alert` (centered liquid glass modal with `ALERT_ENTER` / `ALERT_EXIT`).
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
    inputValue: String? = null,
    onInputValueChange: ((String) -> Unit)? = null,
    inputPlaceholder: String = "Enter text...",
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    content: (@Composable ColumnScope.() -> Unit)? = null,
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val secondaryInk = LiquidGlassTokens.secondaryInk(isDark)
    val scrimColor = LiquidGlassTokens.modalScrim(isDark)
    val shape = remember { LiquidSquircleShape(CornerSize(GlassSurfaceRole.Modal.cornerRadiusDp.dp), LiquidGlassTokens.CornerSmoothing) }

    Box(modifier = modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
        AnimatedVisibility(visible = visible, enter = fadeIn(GlassMotion.contentFadeIn()), exit = fadeOut(GlassMotion.contentFadeOut())) {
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
            visible = visible,
            enter = fadeIn(GlassMotion.contentFadeIn()) + scaleIn(GlassMotion.alertEnter(), initialScale = 0.92f),
            exit = fadeOut(GlassMotion.contentFadeOut()) + scaleOut(GlassMotion.alertExit(), targetScale = 0.95f),
        ) {
            GlassLayeredSurface(
                backdrop = backdrop,
                shape = shape,
                glass = LiquidGlass.Overlay.withRole(GlassSurfaceRole.Modal),
                scrimColor = scrimColor,
                modifier = Modifier
                    .widthIn(min = 276.dp, max = 330.dp)
                    .padding(horizontal = 20.dp),
                contentModifier = Modifier.padding(22.dp),
            ) { nestedBackdrop ->
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Text(title, fontSize = 17.sp, fontWeight = FontWeight.SemiBold, color = ink, textAlign = TextAlign.Center)
                    if (message.isNotEmpty()) {
                        Spacer(Modifier.height(8.dp))
                        Text(message, fontSize = 13.sp, color = secondaryInk, textAlign = TextAlign.Center)
                    }
                    if (content != null) {
                        Spacer(Modifier.height(12.dp))
                        content()
                    }
                    if (inputValue != null && onInputValueChange != null) {
                        Spacer(Modifier.height(12.dp))
                        GlassTextField(
                            value = inputValue,
                            onValueChange = onInputValueChange,
                            label = inputPlaceholder,
                            useLabelAsPlaceholder = true,
                            singleLine = true,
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
 */
@Composable
fun GlassConfirmationDialog(
    visible: Boolean,
    title: String,
    actions: List<GlassDialogAction>,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    cancelText: String = "Cancel",
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
) {
    val isDark = isGlassDarkTheme()
    val secondaryInk = LiquidGlassTokens.secondaryInk(isDark)
    val scrimColor = LiquidGlassTokens.modalScrim(isDark)
    val currentScrimState = rememberUpdatedState(scrimColor)
    val scrimBackdrop = remember(backdrop, isDark) {
        backdrop?.let { ScrimBackdrop(it, currentScrimState) }
    }
    val shape = remember { LiquidSquircleShape(CornerSize(GlassSurfaceRole.Modal.cornerRadiusDp.dp), LiquidGlassTokens.CornerSmoothing) }

    Box(modifier = modifier.fillMaxSize()) {
        AnimatedVisibility(visible = visible, enter = fadeIn(GlassMotion.smooth(0.18f)), exit = fadeOut(GlassMotion.smooth(0.14f))) {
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
            visible = visible,
            modifier = Modifier.align(Alignment.BottomCenter),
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
                    glass = LiquidGlass.Overlay.withRole(GlassSurfaceRole.Modal),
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
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Medium,
                            color = secondaryInk,
                            modifier = Modifier.padding(vertical = 8.dp),
                        )
                        actions.forEach { action ->
                            GlassDivider()
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .semantics { contentDescription = action.title }
                                    .clickable {
                                        action.onClick()
                                        onDismissRequest()
                                    }
                                    .padding(vertical = 13.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    text = action.title,
                                    fontSize = 16.sp,
                                    fontWeight = FontWeight.Medium,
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
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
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
            .clip(shape)
            .background(LiquidGlassTokens.cardBackground(isDark))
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
            Text(title, fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = ink)
            Canvas(Modifier.size(12.dp).graphicsLayer { rotationZ = chevronRot }) {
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
 * Mirrors SwiftUI 27 `.fullScreenCover` smooth slide-up fullscreen modal with uniform top blur bar.
 */
@Composable
fun GlassFullScreenCover(
    visible: Boolean,
    title: String,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    content: @Composable ColumnScope.() -> Unit,
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    AnimatedVisibility(
        visible = visible,
        modifier = modifier.fillMaxSize(),
        enter = slideInVertically(GlassMotion.sheetEnter()) { it } + fadeIn(GlassMotion.contentFadeIn()),
        exit = slideOutVertically(GlassMotion.sheetExit()) { it } + fadeOut(GlassMotion.contentFadeOut()),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .background(LiquidGlassTokens.pageBackground(isDark)),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(title, fontSize = 18.sp, fontWeight = FontWeight.Bold, color = ink)
                GlassIconButton(onClick = onDismissRequest, backdrop = backdrop, contentDescription = "Close") {
                    GlassSymbols.Close(color = ink, size = 15.dp)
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
