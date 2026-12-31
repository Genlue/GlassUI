// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.core.spring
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
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.style.TextOverflow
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
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.glassConcentricShape
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * One entry in a [GlassContextMenu] (mirrors SwiftUI `.contextMenu` items).
 *
 * @property label Entry display text.
 * @property icon Optional leading monochrome icon.
 * @property shortcut Optional trailing shortcut hint (e.g. `"Ctrl+C"` / `"⌘C"`).
 * @property destructive Uses the theme error color and bypasses auto-contrast inversion.
 * @property dividerAbove Draws a subtle hairline divider immediately above this item.
 * @property enabled Whether the item is clickable.
 * @property onClick Action invoked when selected.
 */
@Immutable
data class GlassContextMenuItem(
    val label: String,
    val icon: ImageVector? = null,
    val shortcut: String? = null,
    val destructive: Boolean = false,
    val dividerAbove: Boolean = false,
    val enabled: Boolean = true,
    val onClick: () -> Unit,
)

/**
 * A floating LiquidTab glass context menu for desktop right-click and mobile long-press actions
 * (mirrors SwiftUI 27 `.contextMenu`).
 */
@Composable
fun GlassContextMenu(
    expanded: Boolean,
    items: List<GlassContextMenuItem>,
    onDismissRequest: () -> Unit,
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    offset: IntOffset = IntOffset.Zero,
    minWidth: Dp = 196.dp,
    maxWidth: Dp = 280.dp,
    cornerRadius: Dp = GlassSurfaceRole.ContextMenu.cornerRadiusDp.dp,
    glass: LiquidGlass = LiquidGlass.Overlay.withRole(GlassSurfaceRole.ContextMenu),
) {
    // A Popup is composed only while it is visible; AnimatedVisibility(visible = true) therefore has no
    // first-frame transition. Drive it from a MutableTransitionState so opening gets the menuEnter
    // fade/scale, and keep the popup composed until the exit transition finishes.
    val visibleState = remember { MutableTransitionState(false) }
    LaunchedEffect(expanded, items.isNotEmpty()) {
        visibleState.targetState = expanded && items.isNotEmpty()
    }
    if (!expanded && !visibleState.currentState) return
    if (items.isEmpty()) return
    val isDark = isGlassDarkTheme()
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    val primary = GlassTheme.colorScheme.primary
    val primaryInk = LiquidGlassTokens.primaryInk(isDark)
    val secondaryInk = LiquidGlassTokens.secondaryInk(isDark)
    val hoverBg = LiquidGlassTokens.selectionBlock(primary)
    val dividerColor = LiquidGlassTokens.hairline(isDark)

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
        properties = PopupProperties(focusable = true),
    ) {
        AnimatedVisibility(
            visibleState = visibleState,
            enter = fadeIn(GlassMotion.contentFadeIn()) +
                scaleIn(GlassMotion.menuEnter(), initialScale = 0.92f),
            exit = fadeOut(GlassMotion.contentFadeOut()) +
                scaleOut(GlassMotion.menuExit(), targetScale = 0.94f),
        ) {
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
                            item.destructive -> LiquidGlassTokens.DestructiveColor.copy(alpha = contentAlpha)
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
                            if (item.icon != null) {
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
    }
}
