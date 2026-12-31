// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.AnimatedVisibility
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
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.material.GlassSurfaceRole
import top.yukonga.miuix.kmp.material.glassConcentricShape
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.theme.MiuixTheme

/**
 * One searchable action inside a [GlassCommandPalette] (`Cmd+K` / `Ctrl+K`).
 */
@Immutable
data class GlassCommandItem(
    val id: String,
    val title: String,
    val subtitle: String? = null,
    val icon: ImageVector? = null,
    val shortcut: String? = null,
    val keywords: List<String> = emptyList(),
    val onExecute: () -> Unit,
)

/**
 * A floating LiquidTab glass command launcher / Spotlight overlay for cross-platform apps
 * (mirrors macOS Spotlight / `Cmd+K` command palettes).
 *
 * Supports live text filtering, keyboard navigation (`Up` / `Down` / `Enter` / `Escape`),
 * hover highlight on Desktop/Windows, and explicit accent color on the active selection.
 */
@Composable
fun GlassCommandPalette(
    visible: Boolean,
    commands: List<GlassCommandItem>,
    onDismissRequest: () -> Unit,
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    placeholder: String = "Search commands...",
    emptyText: String = "No matching commands",
    maxWidth: Dp = 560.dp,
    maxHeight: Dp = 380.dp,
    cornerRadius: Dp = GlassSurfaceRole.Popover.cornerRadiusDp.dp,
    glass: LiquidGlass = LiquidGlass.Overlay.withRole(GlassSurfaceRole.Popover),
) {
    var query by remember { mutableStateOf("") }
    var highlightedIndex by remember { mutableIntStateOf(0) }
    val focusRequester = remember { FocusRequester() }

    LaunchedEffect(visible) {
        if (visible) {
            query = ""
            highlightedIndex = 0
            focusRequester.requestFocus()
        }
    }

    val filtered = remember(commands, query) {
        val q = query.trim().lowercase()
        if (q.isEmpty()) {
            commands
        } else {
            commands.filter { item ->
                item.title.lowercase().contains(q) ||
                    (item.subtitle?.lowercase()?.contains(q) == true) ||
                    item.keywords.any { it.lowercase().contains(q) }
            }
        }
    }
    LaunchedEffect(filtered.size) {
        if (highlightedIndex >= filtered.size) {
            highlightedIndex = (filtered.size - 1).coerceAtLeast(0)
        }
    }

    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    val rowShape = remember(cornerRadius) { glassConcentricShape(cornerRadius, 10.dp) }
    val accent = MiuixTheme.colorScheme.primary
    val onAccent = MiuixTheme.colorScheme.onPrimary
    val dividerColor = if (isDark) Color.White.copy(alpha = 0.12f) else Color.Black.copy(alpha = 0.10f)
    val textColor = if (isDark) Color(0xFFFAFAFA) else Color(0xFF111111)

    AnimatedVisibility(
        visible = visible,
        enter = fadeIn(GlassMotion.contentFadeIn()) + scaleIn(GlassMotion.paletteEnter(), initialScale = 0.96f),
        exit = fadeOut(GlassMotion.contentFadeOut()) + scaleOut(GlassMotion.paletteExit(), targetScale = 0.97f),
    ) {
        Box(
            modifier = modifier
                .fillMaxSize()
                .background(Color.Black.copy(alpha = if (isDark) 0.36f else 0.18f))
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onDismissRequest,
                )
                .padding(horizontal = 20.dp, vertical = 72.dp),
            contentAlignment = Alignment.TopCenter,
        ) {
            Column(
                modifier = Modifier
                    .widthIn(max = maxWidth)
                    .fillMaxWidth()
                    .heightIn(max = maxHeight)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = {},
                    )
                    .glassEffect(
                        glass = glass,
                        shape = shape,
                        backdrop = backdrop,
                    )
                    .onPreviewKeyEvent { event ->
                        if (event.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
                        when (event.key) {
                            Key.Escape -> {
                                onDismissRequest()
                                true
                            }

                            Key.DirectionDown -> {
                                if (filtered.isNotEmpty()) {
                                    highlightedIndex = (highlightedIndex + 1) % filtered.size
                                }
                                true
                            }

                            Key.DirectionUp -> {
                                if (filtered.isNotEmpty()) {
                                    highlightedIndex = if (highlightedIndex <= 0) filtered.lastIndex else highlightedIndex - 1
                                }
                                true
                            }

                            Key.Enter -> {
                                filtered.getOrNull(highlightedIndex)?.let {
                                    onDismissRequest()
                                    it.onExecute()
                                }
                                true
                            }

                            else -> false
                        }
                    }
                    .padding(10.dp),
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 10.dp, vertical = 10.dp),
                    contentAlignment = Alignment.CenterStart,
                ) {
                    if (query.isEmpty()) {
                        Text(
                            text = placeholder,
                            style = MiuixTheme.textStyles.title4,
                            color = textColor.copy(alpha = 0.45f),
                        )
                    }
                    BasicTextField(
                        value = query,
                        onValueChange = {
                            query = it
                            highlightedIndex = 0
                        },
                        singleLine = true,
                        textStyle = MiuixTheme.textStyles.title4.copy(color = textColor),
                        cursorBrush = SolidColor(accent),
                        modifier = Modifier
                            .fillMaxWidth()
                            .focusRequester(focusRequester),
                    )
                }
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(0.75.dp)
                        .background(dividerColor),
                )
                Spacer(Modifier.height(6.dp))
                if (filtered.isEmpty()) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 28.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            text = emptyText,
                            style = MiuixTheme.textStyles.body2,
                            color = textColor.copy(alpha = 0.55f),
                        )
                    }
                } else {
                    LazyColumn(
                        verticalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        itemsIndexed(filtered, key = { _, item -> item.id }) { idx, item ->
                            val isSelected = idx == highlightedIndex
                            val interactionSource = remember { MutableInteractionSource() }
                            val hovered by interactionSource.collectIsHoveredAsState()
                            LaunchedEffect(hovered) {
                                if (hovered) highlightedIndex = idx
                            }
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(rowShape)
                                    .background(if (isSelected) accent else Color.Transparent)
                                    .hoverable(interactionSource)
                                    .clickable(
                                        interactionSource = interactionSource,
                                        indication = null,
                                    ) {
                                        onDismissRequest()
                                        item.onExecute()
                                    }
                                    .padding(horizontal = 12.dp, vertical = 10.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                val rowFg = if (isSelected) onAccent else textColor
                                if (item.icon != null) {
                                    Icon(
                                        imageVector = item.icon,
                                        contentDescription = null,
                                        tint = rowFg,
                                        modifier = Modifier.size(18.dp),
                                    )
                                }
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = item.title,
                                        style = MiuixTheme.textStyles.body1.copy(
                                            fontWeight = if (isSelected) FontWeight.Medium else FontWeight.Normal,
                                        ),
                                        color = rowFg,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    if (item.subtitle != null) {
                                        Text(
                                            text = item.subtitle,
                                            style = MiuixTheme.textStyles.footnote2,
                                            color = rowFg.copy(alpha = 0.68f),
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                }
                                if (item.shortcut != null) {
                                    Text(
                                        text = item.shortcut,
                                        style = MiuixTheme.textStyles.footnote2,
                                        color = rowFg.copy(alpha = 0.72f),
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
