// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.CheckmarkWithCircleBottom
import top.yukonga.glassui.kmp.icon.symbol.ExpandMore1
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.utils.GlassIndication

/** One actionable row inside a [GlassMenuSection]. */
data class GlassMenuItem(
    val label: String,
    val onClick: () -> Unit,
    val selected: Boolean = false,
    val enabled: Boolean = true,
    val destructive: Boolean = false,
    val supportingText: String? = null,
    val leadingIcon: (@Composable () -> Unit)? = null,
)

/** A titled group of items rendered by [GlassIconMenu]. */
data class GlassMenuSection(
    val items: List<GlassMenuItem>,
    val title: String? = null,
)

/** An icon-triggered floating glass menu (the mobile counterpart of SwiftUI `Menu`). */
@Composable
fun GlassIconMenu(
    sections: List<GlassMenuSection>,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    enabled: Boolean = true,
    contentDescription: String? = null,
    content: @Composable (open: () -> Unit) -> Unit,
) {
    var expanded by remember { mutableStateOf(false) }
    var triggerBounds by remember { mutableStateOf<Rect?>(null) }
    val open = { if (enabled) expanded = true }
    val overlayHost = LocalGlassOverlayHost.current
    if (overlayHost != null) {
        val overlayKey = remember { Any() }
        GlassAnimatedOverlayRegistration(
            key = overlayKey,
            layer = GlassOverlayLayer.ContextMenu,
            visible = expanded,
            onDismissRequest = { expanded = false },
        ) { compositedBackdrop ->
            AnchoredOverlayContainer(
                anchorBoundsInWindow = triggerBounds,
                preferredEdge = GlassAnchorEdge.Bottom,
                dismissContentDescription = "Dismiss menu",
                onDismissRequest = { expanded = false },
            ) { transformOrigin ->
                GlassMenuPanel(
                    visible = expanded,
                    sections = sections,
                    backdrop = compositedBackdrop ?: backdrop,
                    onItemClick = { expanded = false },
                    transformOrigin = transformOrigin,
                )
            }
        }
    }
    Box(
        modifier = modifier
            .onGloballyPositioned { coords ->
                if (coords.isAttached) triggerBounds = coords.boundsInWindow()
            }
            .semantics {
                if (contentDescription != null) this.contentDescription = contentDescription
            },
    ) {
        content(open)
        if (overlayHost == null) {
            GlassMenuPopup(
                expanded = expanded,
                onDismissRequest = { expanded = false },
                sections = sections,
                backdrop = backdrop,
                onItemClick = { expanded = false },
            )
        }
    }
}

@Composable
private fun GlassMenuPopup(
    expanded: Boolean,
    onDismissRequest: () -> Unit,
    sections: List<GlassMenuSection>,
    backdrop: Backdrop?,
    onItemClick: () -> Unit,
) {
    val visibleState = remember { MutableTransitionState(false) }
    LaunchedEffect(expanded) { visibleState.targetState = expanded }
    if (!expanded && !visibleState.currentState) return
    val density = LocalDensity.current
    val edgePx = with(density) { 12.dp.roundToPx() }
    val gapPx = with(density) { 6.dp.roundToPx() }
    Popup(
        popupPositionProvider = remember(edgePx, gapPx) {
            object : PopupPositionProvider {
                override fun calculatePosition(
                    anchorBounds: IntRect,
                    windowSize: IntSize,
                    layoutDirection: LayoutDirection,
                    popupContentSize: IntSize,
                ): IntOffset {
                    val maxX = (windowSize.width - popupContentSize.width - edgePx).coerceAtLeast(edgePx)
                    val x = anchorBounds.right - popupContentSize.width
                    val clampedX = x.coerceIn(edgePx, maxX)
                    val below = anchorBounds.bottom + gapPx
                    val above = anchorBounds.top - popupContentSize.height - gapPx
                    val y = if (below + popupContentSize.height + edgePx <= windowSize.height) {
                        below
                    } else {
                        above.coerceAtLeast(edgePx)
                    }
                    return IntOffset(clampedX, y)
                }
            }
        },
        properties = PopupProperties(focusable = false, dismissOnClickOutside = true, dismissOnBackPress = true),
        onDismissRequest = onDismissRequest,
    ) {
        GlassMenuPanel(
            visible = expanded,
            sections = sections,
            backdrop = backdrop,
            onItemClick = onItemClick,
            visibleState = visibleState,
        )
    }
}

@Composable
private fun GlassMenuPanel(
    visible: Boolean,
    sections: List<GlassMenuSection>,
    backdrop: Backdrop?,
    onItemClick: () -> Unit,
    transformOrigin: TransformOrigin = TransformOrigin.Center,
    visibleState: MutableTransitionState<Boolean>? = null,
) {
    val resolvedVisibleState = visibleState
        ?: LocalGlassOverlayVisibleState.current
        ?: remember { MutableTransitionState(false) }.also { it.targetState = visible }
    if (visibleState != null) {
        LaunchedEffect(visible) { visibleState.targetState = visible }
    }
    val isDark = isGlassDarkTheme()
    val shape = remember { LiquidSquircleShape(GlassSurfaceRole.ContextMenu.cornerRadiusDp.dp) }
    val reduced = LocalReduceTransparency.current
    val active = LocalAppearsActive.current
    val menuGlass = remember(reduced, active, isDark) {
        LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.ContextMenu)
    }
    val chromeInk = glassOnChromeInk(isDark)
    val chromeSecondaryInk = glassOnChromeSecondaryInk(isDark)
    val destructiveInk = LiquidGlassTokens.DestructiveColor
    AnimatedVisibility(
        visibleState = resolvedVisibleState,
        enter = fadeIn(GlassMotion.contentFadeIn()) + scaleIn(GlassMotion.menuEnter(), initialScale = 0.92f, transformOrigin = transformOrigin),
        exit = fadeOut(GlassMotion.contentFadeOut()) + scaleOut(GlassMotion.menuExit(), targetScale = 0.95f, transformOrigin = transformOrigin),
    ) {
        GlassLayeredSurface(
            backdrop = backdrop,
            shape = shape,
            glass = menuGlass,
            modifier = Modifier
                .widthIn(min = 220.dp, max = 340.dp)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = {},
                ),
            contentModifier = Modifier
                .selectableGroup()
                .padding(vertical = 6.dp),
        ) {
            Column {
                sections.forEachIndexed { sectionIndex, section ->
                    if (sectionIndex > 0) {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 12.dp, vertical = 4.dp)
                                .background(LiquidGlassTokens.hairline(isDark))
                                .heightIn(max = 1.dp),
                        )
                    }
                    if (!section.title.isNullOrBlank()) {
                        Text(
                            text = section.title,
                            fontSize = 13.sp,
                            color = chromeSecondaryInk,
                            modifier = Modifier.padding(horizontal = 16.dp, vertical = 6.dp),
                        )
                    }
                    val rowPressColor = LiquidGlassTokens.pressVeil(isDark)
                    val rowShape = remember { LiquidSquircleShape(CornerSize(10.dp), LiquidGlassTokens.CornerSmoothing) }
                    val rowIndication = remember(rowPressColor, rowShape) {
                        GlassIndication(
                            color = rowPressColor.copy(alpha = 1f),
                            pressAlpha = rowPressColor.alpha,
                            shape = rowShape,
                        )
                    }
                    section.items.forEach { item ->
                        val ink = if (item.destructive) destructiveInk else chromeInk
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 6.dp)
                                .heightIn(min = 44.dp)
                                .selectable(
                                    selected = item.selected,
                                    enabled = item.enabled,
                                    role = Role.Button,
                                    interactionSource = remember { MutableInteractionSource() },
                                    indication = rowIndication,
                                    onClick = {
                                        onItemClick()
                                        item.onClick()
                                    },
                                )
                                .padding(horizontal = 10.dp, vertical = 9.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            if (item.leadingIcon != null) item.leadingIcon()
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = item.label,
                                    fontSize = 15.sp,
                                    color = if (item.enabled) ink else ink.copy(alpha = 0.4f),
                                )
                                if (!item.supportingText.isNullOrBlank()) {
                                    Text(
                                        text = item.supportingText,
                                        fontSize = 12.sp,
                                        color = chromeSecondaryInk,
                                    )
                                }
                            }
                            if (item.selected) {
                                Icon(
                                    painter = rememberSymbolPainter(GlassIcons.Symbol.CheckmarkWithCircleBottom),
                                    contentDescription = null,
                                    tint = GlassTheme.colorScheme.primary,
                                    modifier = Modifier.size(16.dp),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
