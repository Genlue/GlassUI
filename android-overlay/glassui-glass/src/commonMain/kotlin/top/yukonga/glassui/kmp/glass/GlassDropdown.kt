// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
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
import androidx.compose.ui.graphics.luminance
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

/** A titled group of items rendered by [GlassDropdownField] / [GlassIconMenu]. */
data class GlassMenuSection(
    val items: List<GlassMenuItem>,
    val title: String? = null,
)

/**
 * SwiftUI-style `Picker`/`Menu` row: a solid settings field that opens one floating AppleGlass
 * menu. The menu samples [backdrop] through [LiquidGlass.Overlay] + `ContextMenu` role.
 */
@Composable
fun GlassDropdownField(
    title: String,
    items: List<String>,
    selectedIndex: Int,
    onSelectedIndexChange: (Int) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    enabled: Boolean = true,
    summary: String? = null,
    leadingIcon: (@Composable () -> Unit)? = null,
) {
    val sections = remember(items) {
        listOf(
            GlassMenuSection(
                items = items.mapIndexed { index, label ->
                    GlassMenuItem(
                        label = label,
                        selected = index == selectedIndex,
                        onClick = { onSelectedIndexChange(index) },
                    )
                },
            ),
        )
    }
    GlassDropdownRow(
        title = title,
        summary = summary,
        value = items.getOrNull(selectedIndex).orEmpty(),
        sections = sections,
        modifier = modifier,
        backdrop = backdrop,
        enabled = enabled && items.isNotEmpty(),
        leadingIcon = leadingIcon,
    )
}

/** An icon-triggered floating glass menu (the mobile counterpart of SwiftUI `Menu`). */
@Composable
fun GlassIconMenu(
    sections: List<GlassMenuSection>,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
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
private fun GlassDropdownRow(
    title: String,
    summary: String?,
    value: String,
    sections: List<GlassMenuSection>,
    modifier: Modifier = Modifier,
    backdrop: Backdrop?,
    enabled: Boolean,
    leadingIcon: (@Composable () -> Unit)?,
) {
    val isDark = GlassTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    var expanded by remember { mutableStateOf(false) }
    Box(modifier = modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .semantics(mergeDescendants = true) {}
                .clickable(enabled = enabled, role = Role.Button) { expanded = !expanded }
                .padding(horizontal = 16.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (leadingIcon != null) leadingIcon()
            Column(modifier = Modifier.weight(1f)) {
                Text(title, fontSize = 16.sp, color = if (enabled) ink else muted.copy(alpha = 0.55f))
                if (!summary.isNullOrBlank()) {
                    Text(summary, fontSize = 12.sp, color = muted, lineHeight = 16.sp)
                }
            }
            if (value.isNotBlank()) {
                Text(value, fontSize = 15.sp, color = muted, maxLines = 1)
            }
            val chevronRotation by animateFloatAsState(
                targetValue = if (expanded) 180f else 0f,
                animationSpec = GlassMotion.smooth(0.22f),
                label = "glassDropdownChevron",
            )
            Icon(
                painter = rememberSymbolPainter(GlassIcons.Symbol.ExpandMore1),
                contentDescription = null,
                tint = muted,
                modifier = Modifier
                    .size(18.dp)
                    .graphicsLayer { rotationZ = chevronRotation },
            )
        }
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
    if (!expanded) return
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
        val isDark = GlassTheme.colorScheme.background.luminance() < 0.5f
        var appeared by remember { mutableStateOf(false) }
        LaunchedEffect(Unit) { appeared = true }
        val appearProgress by animateFloatAsState(
            targetValue = if (appeared) 1f else 0f,
            animationSpec = GlassMotion.menuEnter(),
            label = "glassMenuAppear",
        )
        val shape = remember { LiquidSquircleShape(GlassSurfaceRole.ContextMenu.cornerRadiusDp.dp) }
        val reduced = LocalReduceTransparency.current
        val active = LocalAppearsActive.current
        val menuGlass = remember(reduced, active, isDark) {
            LiquidGlass.Overlay.withRole(GlassSurfaceRole.ContextMenu)
        }
        Column(
            modifier = Modifier
                .widthIn(min = 220.dp, max = 340.dp)
                .graphicsLayer {
                    alpha = appearProgress
                    val scale = 0.96f + 0.04f * appearProgress
                    scaleX = scale
                    scaleY = scale
                }
                .glassEffect(
                    glass = menuGlass,
                    shape = shape,
                    backdrop = backdrop,
                    interactionSource = remember { MutableInteractionSource() },
                )
                .selectableGroup()
                .padding(vertical = 6.dp),
        ) {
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
                        fontSize = 12.sp,
                        color = LiquidGlassTokens.secondaryInk(isDark),
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 6.dp),
                    )
                }
                section.items.forEach { item ->
                    val ink = if (item.destructive) Color(0xFFFF453A) else LiquidGlassTokens.primaryInk(isDark)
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
                                    fontSize = 11.sp,
                                    color = LiquidGlassTokens.secondaryInk(isDark),
                                )
                            }
                        }
                        if (item.selected) {
                            Icon(
                                painter = rememberSymbolPainter(GlassIcons.Symbol.CheckmarkWithCircleBottom),
                                contentDescription = null,
                                tint = ink,
                                modifier = Modifier.size(16.dp),
                            )
                        }
                    }
                }
            }
        }
    }
}
