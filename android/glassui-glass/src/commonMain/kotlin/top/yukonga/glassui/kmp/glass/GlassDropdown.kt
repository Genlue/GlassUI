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
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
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
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.theme.GlassTheme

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
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    enabled: Boolean = true,
    contentDescription: String? = null,
    content: @Composable (open: () -> Unit) -> Unit,
) {
    var expanded by remember { mutableStateOf(false) }
    val open = { if (enabled) expanded = true }
    Box(
        modifier = modifier.semantics {
            if (contentDescription != null) this.contentDescription = contentDescription
        },
    ) {
        content(open)
        GlassMenuPopup(
            expanded = expanded,
            onDismissRequest = { expanded = false },
            sections = sections,
            backdrop = backdrop,
            onItemClick = { expanded = false },
        )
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
        properties = PopupProperties(focusable = true),
        onDismissRequest = onDismissRequest,
    ) {
        val isDark = isGlassDarkTheme()
        val shape = remember { LiquidSquircleShape(GlassSurfaceRole.ContextMenu.cornerRadiusDp.dp) }
        val reduced = LocalReduceTransparency.current
        val active = LocalAppearsActive.current
        val menuGlass = remember(reduced, active, isDark) {
            LiquidGlass.Overlay.withRole(GlassSurfaceRole.ContextMenu)
        }
        AnimatedVisibility(
            visibleState = visibleState,
            enter = fadeIn(GlassMotion.contentFadeIn()) + scaleIn(GlassMotion.menuEnter(), initialScale = 0.92f),
            exit = fadeOut(GlassMotion.contentFadeOut()) + scaleOut(GlassMotion.menuExit(), targetScale = 0.95f),
        ) {
            GlassLayeredSurface(
                backdrop = backdrop,
                shape = shape,
                glass = menuGlass,
                modifier = Modifier.widthIn(min = 220.dp, max = 340.dp),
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
                            color = LiquidGlassTokens.secondaryInk(isDark),
                            modifier = Modifier.padding(horizontal = 16.dp, vertical = 6.dp),
                        )
                    }
                    section.items.forEach { item ->
                        val ink = if (item.destructive) LiquidGlassTokens.DestructiveColor else LiquidGlassTokens.primaryInk(isDark)
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .heightIn(min = 44.dp)
                                .selectable(
                                    selected = item.selected,
                                    enabled = item.enabled,
                                    role = Role.Button,
                                    onClick = {
                                        onItemClick()
                                        item.onClick()
                                    },
                                )
                                .padding(horizontal = 14.dp, vertical = 9.dp),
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
                                        color = LiquidGlassTokens.secondaryInk(isDark),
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
}
