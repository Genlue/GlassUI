// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.AnimatedVisibility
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
import androidx.compose.ui.graphics.luminance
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
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.material.GlassSurfaceRole
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.material.glassConcentricShape
import top.yukonga.miuix.kmp.theme.MiuixTheme
import kotlin.math.roundToInt

/**
 * Mirrors SwiftUI 27 `.popover` with fluid origin scale + fade transition over LiquidTab glass.
 */
@Composable
fun GlassPopover(
    visible: Boolean,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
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
        Column(
            modifier = modifier
                .widthIn(min = 180.dp, max = 300.dp)
                .glassEffect(LiquidGlass.Overlay.withRole(GlassSurfaceRole.Popover), shape, backdrop)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = {},
                )
                .padding(14.dp),
            content = content,
        )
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
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    cornerRadius: Dp = GlassSurfaceRole.Modal.cornerRadiusDp.dp,
    doneLabel: String = "Done",
    content: @Composable ColumnScope.() -> Unit,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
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
                    .background(Color.Black.copy(alpha = if (isDark) 0.44f else 0.24f))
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
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .then(heightMod)
                    .padding(horizontal = 12.dp, vertical = 12.dp)
                    .offset { IntOffset(0, animOffsetY.roundToInt().coerceAtLeast(0)) }
                    .glassEffect(LiquidGlass.Overlay.withRole(GlassSurfaceRole.Modal), shape, backdrop)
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
            ) {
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
                            backdrop = backdrop,
                        )
                    }
                }
                content()
                Spacer(Modifier.height(8.dp))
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
    message: String,
    confirmText: String = "OK",
    onConfirm: () -> Unit,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    cancelText: String? = "Cancel",
    destructive: Boolean = false,
    inputValue: String? = null,
    onInputValueChange: ((String) -> Unit)? = null,
    inputPlaceholder: String = "Enter text...",
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val shape = LiquidSquircleShape(CornerSize(GlassSurfaceRole.Modal.cornerRadiusDp.dp), LiquidGlassTokens.CornerSmoothing)

    Box(modifier = modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
        AnimatedVisibility(visible = visible, enter = fadeIn(GlassMotion.contentFadeIn()), exit = fadeOut(GlassMotion.contentFadeOut())) {
            Box(
                Modifier
                    .fillMaxSize()
                    .background(Color.Black.copy(alpha = if (isDark) 0.44f else 0.24f))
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
            Column(
                modifier = Modifier
                    .widthIn(min = 276.dp, max = 330.dp)
                    .padding(horizontal = 20.dp)
                    .glassEffect(LiquidGlass.Overlay.withRole(GlassSurfaceRole.Modal), shape, backdrop)
                    .padding(22.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Text(title, fontSize = 17.sp, fontWeight = FontWeight.SemiBold, color = ink, textAlign = TextAlign.Center)
                Spacer(Modifier.height(8.dp))
                Text(message, fontSize = 13.sp, color = ink.copy(alpha = 0.72f), textAlign = TextAlign.Center)
                if (inputValue != null && onInputValueChange != null) {
                    Spacer(Modifier.height(12.dp))
                    GlassLabeledTextField(
                        value = inputValue,
                        onValueChange = onInputValueChange,
                        placeholder = inputPlaceholder,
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
                            onClick = onDismissRequest,
                            style = GlassButtonStyle.Glass,
                            backdrop = backdrop,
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
                        backdrop = backdrop,
                        modifier = Modifier.weight(1f),
                    )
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
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val shape = LiquidSquircleShape(CornerSize(GlassSurfaceRole.Modal.cornerRadiusDp.dp), LiquidGlassTokens.CornerSmoothing)

    Box(modifier = modifier.fillMaxSize()) {
        AnimatedVisibility(visible = visible, enter = fadeIn(GlassMotion.smooth(0.18f)), exit = fadeOut(GlassMotion.smooth(0.14f))) {
            Box(
                Modifier
                    .fillMaxSize()
                    .background(Color.Black.copy(alpha = if (isDark) 0.44f else 0.24f))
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
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .glassEffect(LiquidGlass.Overlay.withRole(GlassSurfaceRole.Modal), shape, backdrop)
                        .padding(vertical = 8.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        text = title,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium,
                        color = ink.copy(alpha = 0.56f),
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
                                color = if (action.destructive) Color(0xFFFF3B30) else MiuixTheme.colorScheme.primary,
                            )
                        }
                    }
                }
                GlassButton(
                    text = cancelText,
                    onClick = onDismissRequest,
                    style = GlassButtonStyle.Glass,
                    backdrop = backdrop,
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
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    content: @Composable ColumnScope.() -> Unit,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val chevronRot by animateFloatAsState(if (expanded) 90f else 0f, GlassMotion.disclosure(), label = "disclosureRot")
    val shape = LiquidSquircleShape(CornerSize(18.dp), LiquidGlassTokens.CornerSmoothing)

    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(LiquidGlassTokens.cardBackground(isDark))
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
                drawPath(p, ink.copy(alpha = 0.64f), style = Stroke(width = 1.6.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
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
 * Compact horizontal glass menu bar mirroring Windows `GlassMenuBar`.
 */
@Composable
fun GlassMenuBar(
    items: List<Pair<String, List<GlassContextMenuItem>>>,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    var openIndex by remember { mutableStateOf(-1) }
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)

    val barRadius = GlassSurfaceRole.Toolbar.cornerRadiusDp.dp
    val barShape = remember(barRadius) { LiquidSquircleShape(barRadius) }
    val itemShape = remember(barRadius) { glassConcentricShape(barRadius, 3.dp) }
    Row(
        modifier = modifier
            .glassEffect(LiquidGlass.Regular.withRole(GlassSurfaceRole.Toolbar), barShape, backdrop)
            .padding(3.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        items.forEachIndexed { idx, (label, menuItems) ->
            Box {
                val active = openIndex == idx
                Box(
                    modifier = Modifier
                        .clip(itemShape)
                        .background(if (active) Color.White.copy(alpha = if (isDark) 0.22f else 0.72f) else Color.Transparent)
                        .semantics {
                            contentDescription = label
                            stateDescription = if (active) "Expanded" else "Collapsed"
                        }
                        .clickable { openIndex = if (active) -1 else idx }
                        .padding(horizontal = 12.dp, vertical = 6.dp),
                ) {
                    Text(label, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = ink)
                }
                GlassContextMenu(
                    expanded = active,
                    onDismissRequest = { openIndex = -1 },
                    items = menuItems,
                    backdrop = backdrop,
                )
            }
        }
    }
}

/**
 * Nested submenu container mirroring Windows `GlassSubmenu`.
 */
@Composable
fun GlassSubmenu(
    title: String,
    items: List<GlassContextMenuItem>,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    GlassMenuButton(label = title, items = items, modifier = modifier, backdrop = backdrop)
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
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    content: @Composable ColumnScope.() -> Unit,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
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
                GlassActionButtons.CloseButton(onClick = onDismissRequest, backdrop = backdrop)
            }
            GlassDivider()
            Column(
                modifier = Modifier.fillMaxSize().padding(16.dp),
                content = content,
            )
        }
    }
}

/**
 * Mirrors iOS 27 `ShareLink` interactive Share Sheet modal (AirDrop + Apps + Actions).
 */
@Composable
fun GlassShareSheet(
    visible: Boolean,
    title: String,
    onAction: (String) -> Unit,
    onDismissRequest: () -> Unit,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    sheetTitle: String = "Share",
    targetLabels: List<String> = listOf("AirDrop", "Messages", "Notes", "Files"),
    actionLabels: List<String> = listOf("Copy Link", "Save to Files", "Add Bookmark"),
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    GlassSheet(visible = visible, onDismissRequest = onDismissRequest, title = sheetTitle, backdrop = backdrop) {
        Text(title, fontSize = 13.sp, color = muted, modifier = Modifier.padding(bottom = 12.dp))
        Row(
            modifier = Modifier.fillMaxWidth().padding(bottom = 14.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            val colors = listOf(Color(0xFF007AFF), Color(0xFF34C759), Color(0xFFFFB21D), Color(0xFF5856D6))
            val targets: List<Triple<String, Color, @Composable () -> Unit>> = colors.mapIndexed { index, color ->
                val label = targetLabels.getOrElse(index) { "" }
                val icon: @Composable () -> Unit = when (index) {
                    0 -> {
                        { GlassSymbols.AirDrop(Color.White, size = 22.dp) }
                    }

                    1 -> {
                        { GlassSymbols.ShareArrow(Color.White, size = 20.dp) }
                    }

                    2 -> {
                        { GlassSymbols.EditSquare(Color.White, size = 20.dp) }
                    }

                    else -> {
                        { GlassSymbols.Folder(Color.White, size = 20.dp) }
                    }
                }
                Triple(label, color, icon)
            }
            targets.forEach { (name, bg, icon) ->
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    modifier = Modifier
                        .semantics { contentDescription = name }
                        .clickable {
                            onAction(name)
                            onDismissRequest()
                        },
                ) {
                    Box(
                        modifier = Modifier.size(52.dp).clip(LiquidSquircleShape(CornerSize(14.dp), LiquidGlassTokens.CornerSmoothing)).background(bg),
                        contentAlignment = Alignment.Center,
                    ) { icon() }
                    Spacer(Modifier.height(6.dp))
                    Text(name, fontSize = 11.sp, color = ink)
                }
            }
        }
        GlassFormSection(cornerRadius = 18.dp) {
            actionLabels.take(3).forEachIndexed { idx, act ->
                GlassListRow(act, showChevron = false, onClick = {
                    onAction(act)
                    onDismissRequest()
                })
                if (idx < 2) GlassDivider()
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `PhotosPicker` interactive sheet with multi-selectable gradient media tiles.
 */
@Composable
fun GlassPhotosPicker(
    visible: Boolean,
    selectedIds: Set<Int>,
    onToggle: (Int) -> Unit,
    onDismissRequest: () -> Unit,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    title: (Int) -> String = { "Select photos ($it)" },
) {
    val accent = MiuixTheme.colorScheme.primary
    val swatches = listOf(
        Color(0xFF3482FF) to Color(0xFF64C8FF),
        Color(0xFF36D167) to Color(0xFF00BCD4),
        Color(0xFFFF9500) to Color(0xFFFF5722),
        Color(0xFF7C4DFF) to Color(0xFFE91E63),
        Color(0xFF5856D6) to Color(0xFF3482FF),
        Color(0xFF1C1C1E) to Color(0xFF636366),
    )
    GlassSheet(visible = visible, onDismissRequest = onDismissRequest, title = title(selectedIds.size), backdrop = backdrop) {
        GlassVirtualGrid(items = swatches.indices.toList(), columns = 3, spacing = 8.dp) { idx ->
            val (c1, c2) = swatches[idx]
            val sel = idx in selectedIds
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(86.dp)
                    .clip(LiquidSquircleShape(CornerSize(14.dp), LiquidGlassTokens.CornerSmoothing))
                    .background(androidx.compose.ui.graphics.Brush.linearGradient(listOf(c1, c2)))
                    .border(if (sel) 2.5.dp else 0.dp, if (sel) Color.White else Color.Transparent, LiquidSquircleShape(CornerSize(14.dp), LiquidGlassTokens.CornerSmoothing))
                    .semantics {
                        contentDescription = "Photo ${idx + 1}"
                        selected = sel
                    }
                    .clickable { onToggle(idx) },
            ) {
                Box(
                    modifier = Modifier
                        .align(Alignment.TopEnd)
                        .padding(6.dp)
                        .size(22.dp)
                        .clip(CircleShape)
                        .background(if (sel) accent else Color.Black.copy(alpha = 0.28f))
                        .border(1.4.dp, Color.White, CircleShape),
                    contentAlignment = Alignment.Center,
                ) {
                    if (sel) GlassSymbols.Check(color = Color.White, size = 12.dp)
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `.fileImporter` document browser modal sheet.
 */
@Composable
fun GlassFileImporter(
    visible: Boolean,
    files: List<String>,
    onPick: (String) -> Unit,
    onDismissRequest: () -> Unit,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    sheetTitle: String = "Browse files",
    importLabel: String = "Import",
) {
    val accent = MiuixTheme.colorScheme.primary
    GlassSheet(visible = visible, onDismissRequest = onDismissRequest, title = sheetTitle, backdrop = backdrop) {
        GlassFormSection(cornerRadius = 18.dp) {
            files.forEachIndexed { idx, f ->
                GlassListRow(
                    title = f,
                    leading = { GlassSymbols.FileDoc(color = accent, size = 18.dp) },
                    trailingText = importLabel,
                    onClick = {
                        onPick(f)
                        onDismissRequest()
                    },
                )
                if (idx < files.lastIndex) GlassDivider()
            }
        }
    }
}
