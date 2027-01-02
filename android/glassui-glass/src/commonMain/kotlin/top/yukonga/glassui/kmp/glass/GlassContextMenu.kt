// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.material.glassConcentricShape
import top.yukonga.glassui.kmp.symbol.VariableSymbol
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * One entry in a [GlassContextMenu] (mirrors SwiftUI 27 `.contextMenu` items).
 *
 * Accepts either a [VariableSymbol] via [symbol] or an [ImageVector] via [icon].
 */
@Immutable
data class GlassContextMenuItem(
    val label: String,
    val icon: ImageVector? = null,
    val symbol: VariableSymbol? = null,
    val shortcut: String? = null,
    val destructive: Boolean = false,
    val dividerAbove: Boolean = false,
    val enabled: Boolean = true,
    val onClick: () -> Unit,
)

/**
 * A floating Liquid Glass context menu mirroring SwiftUI 27 `.contextMenu`.
 *
 * Inside a [GlassScene], renders **in-scene** via [GlassOverlayLayer.ContextMenu] so it:
 * 1. Samples **live blurred glass** of ALL layers directly underneath it (including bars).
 * 2. **Never** steals window focus or triggers `appearsActive = false` dimming of the app!
 * 3. Dismisses cleanly on outside tap.
 *
 * When used standalone outside a [GlassScene], falls back to a **non-focusable** [Popup]
 * (`focusable = false`) with zero window dimming.
 */
@Composable
fun GlassContextMenu(
    expanded: Boolean,
    items: List<GlassContextMenuItem>,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    offset: IntOffset = IntOffset.Zero,
    minWidth: Dp = 196.dp,
    maxWidth: Dp = 280.dp,
    cornerRadius: Dp = GlassSurfaceRole.ContextMenu.cornerRadiusDp.dp,
    glass: LiquidGlassEffect = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.ContextMenu),
    anchorBoundsInWindow: Rect? = null,
    preferredEdge: GlassAnchorEdge = GlassAnchorEdge.Bottom,
) {
    if (items.isEmpty()) return
    val overlayHost = LocalGlassOverlayHost.current
    if (overlayHost != null && !LocalInsideGlassOverlayHost.current) {
        val key = remember { Any() }
        GlassAnimatedOverlayRegistration(
            key = key,
            layer = GlassOverlayLayer.ContextMenu,
            visible = expanded,
            onDismissRequest = onDismissRequest,
        ) { compositedBackdrop ->
            AnchoredOverlayContainer(
                anchorBoundsInWindow = anchorBoundsInWindow,
                preferredEdge = preferredEdge,
                offset = offset,
                dismissContentDescription = "Dismiss context menu",
                onDismissRequest = onDismissRequest,
            ) { transformOrigin ->
                AnimatedContextMenuPanel(
                    visible = expanded,
                    items = items,
                    onDismissRequest = onDismissRequest,
                    backdrop = compositedBackdrop ?: backdrop,
                    modifier = modifier,
                    minWidth = minWidth,
                    maxWidth = maxWidth,
                    cornerRadius = cornerRadius,
                    glass = glass,
                    transformOrigin = transformOrigin,
                )
            }
        }
        return
    }
    if (LocalInsideGlassOverlayHost.current) {
        AnchoredOverlayContainer(
            anchorBoundsInWindow = anchorBoundsInWindow,
            preferredEdge = preferredEdge,
            offset = offset,
            dismissContentDescription = "Dismiss context menu",
            onDismissRequest = onDismissRequest,
        ) { transformOrigin ->
            AnimatedContextMenuPanel(
                visible = expanded,
                items = items,
                onDismissRequest = onDismissRequest,
                backdrop = backdrop,
                modifier = modifier,
                minWidth = minWidth,
                maxWidth = maxWidth,
                cornerRadius = cornerRadius,
                glass = glass,
                transformOrigin = transformOrigin,
            )
        }
        return
    }

    // Standalone fallback: non-focusable Popup prevents appearsActive = false dimming of host window.
    val visibleState = remember { MutableTransitionState(false) }
    LaunchedEffect(expanded, items.isNotEmpty()) {
        visibleState.targetState = expanded && items.isNotEmpty()
    }
    if (!expanded && !visibleState.currentState) return

    val edgePx = with(LocalDensity.current) { 12.dp.roundToPx() }
    val positionProvider = remember(edgePx, offset) {
        object : PopupPositionProvider {
            override fun calculatePosition(
                anchorBounds: IntRect,
                windowSize: IntSize,
                layoutDirection: LayoutDirection,
                popupContentSize: IntSize,
            ): IntOffset {
                val maxX = (windowSize.width - popupContentSize.width - edgePx).coerceAtLeast(edgePx)
                val preferredX = if (layoutDirection == LayoutDirection.Ltr) {
                    anchorBounds.right - popupContentSize.width
                } else {
                    anchorBounds.left
                }
                val x = (preferredX + offset.x).coerceIn(edgePx, maxX)
                val below = anchorBounds.bottom + edgePx + offset.y
                val y = if (below + popupContentSize.height <= windowSize.height - edgePx) {
                    below
                } else {
                    (anchorBounds.top - popupContentSize.height - edgePx + offset.y).coerceAtLeast(edgePx)
                }
                return IntOffset(x, y)
            }
        }
    }
    Popup(
        popupPositionProvider = positionProvider,
        onDismissRequest = onDismissRequest,
        properties = PopupProperties(focusable = false, dismissOnClickOutside = true, dismissOnBackPress = true),
    ) {
        AnimatedVisibility(
            visibleState = visibleState,
            enter = fadeIn(GlassMotion.contentFadeIn()) +
                scaleIn(GlassMotion.menuEnter(), initialScale = 0.92f),
            exit = fadeOut(GlassMotion.contentFadeOut()) +
                scaleOut(GlassMotion.menuExit(), targetScale = 0.94f),
        ) {
            ContextMenuSurface(
                items = items,
                onDismissRequest = onDismissRequest,
                backdrop = backdrop,
                modifier = modifier,
                minWidth = minWidth,
                maxWidth = maxWidth,
                cornerRadius = cornerRadius,
                glass = glass,
            )
        }
    }
}

@Composable
internal fun AnchoredOverlayContainer(
    anchorBoundsInWindow: Rect?,
    preferredEdge: GlassAnchorEdge,
    dismissContentDescription: String,
    onDismissRequest: () -> Unit,
    offset: IntOffset = IntOffset.Zero,
    content: @Composable (transformOrigin: TransformOrigin) -> Unit,
) {
    val density = LocalDensity.current
    val safePadding = WindowInsets.safeDrawing.asPaddingValues()
    val marginPx = with(density) { 14.dp.toPx() }
    val gapPx = with(density) { 8.dp.toPx() }
    val topSafePx = with(density) { safePadding.calculateTopPadding().toPx() + 8.dp.toPx() }
    val bottomSafePx = with(density) { safePadding.calculateBottomPadding().toPx() + 8.dp.toPx() }
    var containerOrigin by remember { mutableStateOf(Offset.Zero) }
    var resolvedOrigin by remember { mutableStateOf(TransformOrigin.Center) }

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
                .semantics { contentDescription = dismissContentDescription }
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onDismissRequest,
                ),
        )
        Layout(
            modifier = Modifier.fillMaxSize(),
            content = { content(resolvedOrigin) },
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
                    val containerSize = IntSize(w, h)
                    val localAnchor = windowBoundsToLocal(anchorBoundsInWindow, containerOrigin)
                    if (isTriggerSizedAnchor(localAnchor, containerSize)) {
                        val placement = computeAnchoredOverlayPlacement(
                            anchorBounds = localAnchor!!,
                            overlaySize = IntSize(placeable.width, placeable.height),
                            containerSize = containerSize,
                            preferredEdge = preferredEdge,
                            marginPx = marginPx,
                            gapPx = gapPx,
                            topSafeMarginPx = topSafePx,
                            bottomSafeMarginPx = bottomSafePx,
                        )
                        if (resolvedOrigin != placement.transformOrigin) {
                            resolvedOrigin = placement.transformOrigin
                        }
                        placeable.place(placement.offset.x + offset.x, placement.offset.y + offset.y)
                    } else {
                        if (resolvedOrigin != TransformOrigin.Center) {
                            resolvedOrigin = TransformOrigin.Center
                        }
                        val cx = ((w - placeable.width) / 2) + offset.x
                        val cy = ((h - placeable.height) / 2) + offset.y
                        placeable.place(cx, cy)
                    }
                }
            }
        }
    }
}

@Composable
private fun AnimatedContextMenuPanel(
    visible: Boolean,
    items: List<GlassContextMenuItem>,
    onDismissRequest: () -> Unit,
    backdrop: Backdrop?,
    modifier: Modifier,
    minWidth: Dp,
    maxWidth: Dp,
    cornerRadius: Dp,
    glass: LiquidGlassEffect,
    transformOrigin: TransformOrigin = TransformOrigin.Center,
) {
    val visibleState = LocalGlassOverlayVisibleState.current ?: remember { MutableTransitionState(false) }.also {
        it.targetState = visible
    }
    AnimatedVisibility(
        visibleState = visibleState,
        enter = fadeIn(GlassMotion.contentFadeIn()) +
            scaleIn(GlassMotion.menuEnter(), initialScale = 0.88f, transformOrigin = transformOrigin),
        exit = fadeOut(GlassMotion.contentFadeOut()) +
            scaleOut(GlassMotion.menuExit(), targetScale = 0.92f, transformOrigin = transformOrigin),
    ) {
        ContextMenuSurface(
            items = items,
            onDismissRequest = onDismissRequest,
            backdrop = backdrop,
            modifier = modifier.clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = {},
            ),
            minWidth = minWidth,
            maxWidth = maxWidth,
            cornerRadius = cornerRadius,
            glass = glass,
        )
    }
}

@Composable
private fun ContextMenuSurface(
    items: List<GlassContextMenuItem>,
    onDismissRequest: () -> Unit,
    backdrop: Backdrop?,
    modifier: Modifier,
    minWidth: Dp,
    maxWidth: Dp,
    cornerRadius: Dp,
    glass: LiquidGlassEffect,
) {
    val isDark = isGlassDarkTheme()
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    val primary = GlassTheme.colorScheme.primary
    val primaryInk = glassOnChromeInk(isDark)
    val secondaryInk = glassOnChromeSecondaryInk(isDark)
    val destructiveInk = LiquidGlassTokens.DestructiveColor
    val hoverBg = LiquidGlassTokens.selectionBlock(primary)
    val dividerColor = LiquidGlassTokens.hairline(isDark)

    GlassLayeredSurface(
        backdrop = backdrop,
        shape = shape,
        glass = glass,
        modifier = modifier.widthIn(min = minWidth, max = maxWidth),
        contentModifier = Modifier.padding(6.dp),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
            items.forEach { item ->
                if (item.dividerAbove) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 8.dp, vertical = 4.dp)
                            .height(0.75.dp)
                            .background(dividerColor),
                    )
                }
                val interactionSource = remember { MutableInteractionSource() }
                val hovered by interactionSource.collectIsHoveredAsState()
                val highlighted = hovered && item.enabled
                val rowShape = remember(cornerRadius) { glassConcentricShape(cornerRadius, 6.dp) }
                val contentAlpha = if (item.enabled) 1f else 0.38f
                val highlightedInk = if (hoverBg.luminance() > 0.58f) Color(0xFF111111) else Color.White
                val rowFg = when {
                    highlighted -> highlightedInk
                    item.destructive -> destructiveInk.copy(alpha = contentAlpha)
                    else -> primaryInk.copy(alpha = contentAlpha)
                }

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(rowShape)
                        .background(if (highlighted) hoverBg else Color.Transparent)
                        .hoverable(interactionSource)
                        .clickable(
                            interactionSource = interactionSource,
                            indication = null,
                            enabled = item.enabled,
                        ) {
                            onDismissRequest()
                            item.onClick()
                        }
                        .padding(horizontal = 12.dp, vertical = 9.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    if (item.symbol != null) {
                        Icon(
                            painter = rememberSymbolPainter(item.symbol),
                            contentDescription = null,
                            tint = rowFg,
                            modifier = Modifier.size(17.dp),
                        )
                    } else if (item.icon != null) {
                        Icon(
                            imageVector = item.icon,
                            contentDescription = null,
                            tint = rowFg,
                            modifier = Modifier.size(17.dp),
                        )
                    }
                    Text(
                        text = item.label,
                        style = GlassTheme.textStyles.body2,
                        color = rowFg,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    if (item.shortcut != null) {
                        Text(
                            text = item.shortcut,
                            style = GlassTheme.textStyles.footnote2,
                            color = if (highlighted) highlightedInk.copy(alpha = 0.85f) else secondaryInk.copy(alpha = contentAlpha),
                        )
                    }
                }
            }
        }
    }
}
