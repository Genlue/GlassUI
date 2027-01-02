// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.LinearEasing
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
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.BlurDefaults
import top.yukonga.glassui.kmp.blur.frostedBackdropBlur
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.More
import top.yukonga.glassui.kmp.icon.symbol.Refresh
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme
import kotlin.math.roundToInt

/**
 * Mirrors SwiftUI 27 `GroupBox`: inset labeled card with optional leading icon & trailing action.
 */
@Composable
fun GlassGroupBox(
    label: String,
    modifier: Modifier = Modifier,
    icon: (@Composable (Color) -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val shape = remember { LiquidSquircleShape(CornerSize(20.dp), LiquidGlassTokens.CornerSmoothing) }
    Column(
        modifier = modifier
            .fillMaxWidth()
            .glassBackgroundFill(shape, LiquidGlassTokens.cardBackground(isDark))
            .border(0.6.dp, LiquidGlassTokens.cardBorder(isDark), shape)
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                if (icon != null) icon(GlassTheme.colorScheme.primary)
                Text(label, fontSize = 18.sp, fontWeight = FontWeight.Bold, color = ink)
            }
            trailing?.invoke()
        }
        content()
    }
}

enum class GlassStatusState { Online, Away, Busy, Offline }

/**
 * Mirrors SwiftUI 27 `.refreshable` interactive spring pull-to-refresh strip.
 */
@Composable
fun GlassPullToRefreshButton(
    refreshing: Boolean,
    onRefresh: () -> Unit,
    modifier: Modifier = Modifier,
    idleLabel: String = "Pull to refresh",
    refreshingLabel: String = "Refreshing...",
) {
    val accent = GlassTheme.colorScheme.primary
    GlassButton(
        text = if (refreshing) refreshingLabel else idleLabel,
        onClick = onRefresh,
        modifier = modifier,
        loading = refreshing,
        style = GlassButtonStyle.Tinted,
        leadingIcon = if (!refreshing) (
            {
                Icon(
                    painter = rememberSymbolPainter(GlassIcons.Symbol.Refresh),
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier.size(15.dp),
                )
            }
        ) else {
            null
        },
    )
}

/**
 * Mirrors SwiftUI 27's responsive toolbar overflow: [actions] that fit stay inline as compact
 * AppleGlass icon capsules, the last [pinnedTailCount] are kept at the tail whenever possible, and
 * earlier actions automatically fold into the `...` overflow menu as width shrinks.
 *
 * [items] are always overflow-only entries (backwards compatible with the simple toolbar menu).
 * @param pinnedTailCount Number of trailing [actions] pinned to the bar tail (Windows `draw_responsive`).
 */
@Composable
fun GlassToolbarOverflowMenu(
    items: List<GlassContextMenuItem>,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    modifier: Modifier = Modifier,
    menuBackdrop: Backdrop? = backdrop,
    actions: List<GlassContextMenuItem> = emptyList(),
    pinnedTailCount: Int = 0,
    actionSize: Dp = GlassIconSize.TouchTarget,
    actionSpacing: Dp = 6.dp,
    trigger: (@Composable (open: () -> Unit) -> Unit)? = null,
) {
    var expanded by remember { mutableStateOf(false) }
    var triggerBounds by remember { mutableStateOf<Rect?>(null) }
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    BoxWithConstraints(modifier = modifier) {
        val gapPx = with(LocalDensity.current) { actionSpacing.toPx() }
        val actionPx = with(LocalDensity.current) { actionSize.toPx() }
        val pinnedCount = pinnedTailCount.coerceIn(0, actions.size)
        val flexible = actions.dropLast(pinnedCount)
        val pinned = actions.takeLast(pinnedCount)
        val maxPx = constraints.maxWidth.toFloat()
        val flexibleFitNoOverflow = flexible.size * (actionPx + gapPx) <= maxPx - pinned.size * (actionPx + gapPx)
        val overflowNeeded: Boolean
        val visibleFlexibleCount: Int
        if (items.isEmpty() && flexibleFitNoOverflow) {
            overflowNeeded = false
            visibleFlexibleCount = flexible.size
        } else {
            overflowNeeded = items.isNotEmpty() || flexible.isNotEmpty()
            var used = actionPx + gapPx
            var fit = 0
            for (index in flexible.indices.reversed()) {
                if (used + actionPx + gapPx <= maxPx - pinned.size * (actionPx + gapPx)) {
                    used += actionPx + gapPx
                    fit++
                } else {
                    break
                }
            }
            visibleFlexibleCount = fit
        }
        val visibleFlexible = flexible.takeLast(visibleFlexibleCount)
        val collapsedFlexible = flexible.dropLast(visibleFlexibleCount)
        val overflowItems = remember(items, collapsedFlexible) { items + collapsedFlexible }
        val showOverflow = overflowNeeded && overflowItems.isNotEmpty()
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(actionSpacing),
        ) {
            (visibleFlexible + pinned).forEachIndexed { index, item ->
                val interactionSource = remember(item) { MutableInteractionSource() }
                Box(
                    modifier = Modifier
                        .size(actionSize)
                        .glassEffect(
                            effect = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Chrome).interactive(),
                            shape = CircleShape,
                            backdrop = backdrop,
                            interactionSource = interactionSource,
                        )
                        .clickable(
                            enabled = item.enabled,
                            role = Role.Button,
                            interactionSource = interactionSource,
                            indication = null,
                            onClick = item.onClick,
                        )
                        .semantics { contentDescription = item.label },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = item.icon ?: GlassIcons.Symbol.More.toImageVector(),
                        contentDescription = null,
                        tint = if (item.enabled) ink else ink.copy(alpha = 0.38f),
                        modifier = Modifier.size(GlassIconSize.Toolbar),
                    )
                }
            }
            if (showOverflow) {
                Box(
                    modifier = Modifier.onGloballyPositioned { coords ->
                        if (coords.isAttached) triggerBounds = coords.boundsInWindow()
                    },
                ) {
                    if (trigger != null) {
                        Box(modifier = Modifier.size(actionSize), contentAlignment = Alignment.Center) {
                            trigger { expanded = true }
                        }
                    } else {
                        GlassIconButton(
                            onClick = { expanded = !expanded },
                            backdrop = backdrop,
                            contentDescription = "More",
                            size = actionSize,
                        ) {
                            Icon(
                                painter = rememberSymbolPainter(GlassIcons.Symbol.More),
                                contentDescription = null,
                                tint = ink,
                                modifier = Modifier.size(GlassIconSize.Toolbar).graphicsLayer { rotationZ = 90f },
                            )
                        }
                    }
                }
            }
        }
        GlassContextMenu(
            expanded = expanded && showOverflow,
            items = overflowItems,
            onDismissRequest = { expanded = false },
            backdrop = menuBackdrop,
            anchorBoundsInWindow = triggerBounds,
        )
    }
}

/**
 * Mirrors SwiftUI 27 Charts Heatmap matrix with tap-to-inspect cell intensity.
 */
@Composable
fun GlassHeatmapChart(
    matrix: List<List<Float>>,
    modifier: Modifier = Modifier,
    color: Color = GlassTheme.colorScheme.primary,
) {
    var picked by remember { mutableStateOf<Pair<Int, Int>?>(null) }
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(5.dp)) {
        if (picked != null) {
            val (r, c) = picked!!
            val v = matrix.getOrNull(r)?.getOrNull(c) ?: 0f
            GlassBadge("R${r + 1}C${c + 1}: ${(v * 100).roundToInt()}%", color = color)
        }
        matrix.forEachIndexed { r, row ->
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                row.forEachIndexed { c, v ->
                    val isSel = picked == (r to c)
                    val cellBg by animateColorAsState(
                        color.copy(alpha = (0.10f + v.coerceIn(0f, 1f) * 0.85f)),
                        GlassMotion.smooth(0.16f),
                        label = "heatmapCellBg",
                    )
                    val cellBorder by animateColorAsState(
                        if (isSel) Color.White else Color.Transparent,
                        GlassMotion.smooth(0.16f),
                        label = "heatmapCellBorder",
                    )
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(22.dp)
                            .clip(LiquidSquircleShape(CornerSize(6.dp), LiquidGlassTokens.CornerSmoothing))
                            .background(cellBg)
                            .border(if (isSel) 1.5.dp else 0.dp, cellBorder, LiquidSquircleShape(CornerSize(6.dp), LiquidGlassTokens.CornerSmoothing))
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
                            ) { picked = if (isSel) null else (r to c) },
                    )
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 Charts `PointMark` scatter plot.
 */
@Composable
fun GlassScatterChart(
    points: List<Pair<Float, Float>>,
    modifier: Modifier = Modifier,
    color: Color = GlassTheme.colorScheme.primary,
    height: Dp = 100.dp,
) {
    val isDark = isGlassDarkTheme()
    Canvas(modifier = modifier.fillMaxWidth().height(height)) {
        val grid = if (isDark) Color.White.copy(alpha = 0.08f) else Color.Black.copy(alpha = 0.06f)
        listOf(0.25f, 0.5f, 0.75f).forEach { f ->
            drawLine(grid, Offset(0f, size.height * f), Offset(size.width, size.height * f), 1.dp.toPx())
        }
        points.forEach { (x, y) ->
            val px = (x.coerceIn(0.05f, 0.95f)) * size.width
            val py = (1f - y.coerceIn(0.08f, 0.92f)) * size.height
            drawCircle(color.copy(alpha = 0.25f), 10.dp.toPx(), Offset(px, py))
            drawCircle(color, 5.dp.toPx(), Offset(px, py))
        }
    }
}

/**
 * Mirrors SwiftUI 27 `.scrollEdgeEffectStyle` uniform bottom blur bar.
 */
@Composable
fun GlassScrollEdgeBar(
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassSceneBackdrop.current,
    blurRadius: Float = 28f,
    content: @Composable () -> Unit,
) {
    val isDark = isGlassDarkTheme()
    val reduceTransparency = LocalReduceTransparency.current
    val tint = if (isDark) {
        LiquidGlassTokens.DarkPageBg.copy(alpha = if (reduceTransparency) 1f else 0.58f)
    } else {
        LiquidGlassTokens.LightPageBg.copy(alpha = if (reduceTransparency) 1f else 0.68f)
    }
    Box(
        modifier = modifier
            .fillMaxWidth()
            .then(
                if (backdrop != null && !reduceTransparency) {
                    Modifier.frostedBackdropBlur(backdrop = backdrop, shape = RectangleShape, blurRadius = blurRadius).background(tint)
                } else {
                    Modifier.background(tint)
                },
            ),
    ) {
        content()
    }
}
