// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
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
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.ArrowDown
import top.yukonga.glassui.kmp.icon.symbol.More
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.utils.GlassIndication
import kotlin.math.roundToInt

/** Mirrors SwiftUI 27 badge pill. */
@Composable
fun GlassBadge(
    text: String,
    modifier: Modifier = Modifier,
    color: Color = GlassTheme.colorScheme.primary,
) {
    val isDark = isGlassDarkTheme()
    Box(
        modifier = modifier
            .clip(CircleShape)
            .background(LiquidGlassTokens.badgeBackground(color, isDark))
            .padding(horizontal = 9.dp, vertical = 3.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = text,
            fontSize = 12.sp,
            fontWeight = FontWeight.Bold,
            color = color,
        )
    }
}

/** Section header text used across catalog and settings panels. */
@Composable
fun GlassSectionHeader(
    title: String,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
) {
    val isDark = isGlassDarkTheme()
    Column(modifier = modifier.fillMaxWidth().padding(bottom = 8.dp)) {
        Text(
            text = title,
            style = GlassType.SectionHeader,
            color = LiquidGlassTokens.primaryInk(isDark),
        )
        if (!subtitle.isNullOrEmpty()) {
            Text(
                text = subtitle,
                style = GlassType.Footnote,
                color = LiquidGlassTokens.secondaryInk(isDark),
            )
        }
    }
}

enum class GlassBannerSeverity { Info, Success, Warning, Error }

/** Mirrors SwiftUI 27 `ContentUnavailableView`. */
@Composable
fun GlassEmptyState(
    title: String,
    description: String,
    modifier: Modifier = Modifier,
    actionText: String? = null,
    onAction: (() -> Unit)? = null,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
) {
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val shape = remember { LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing) }
    Column(
        modifier = modifier
            .fillMaxWidth()
            .glassBackgroundFill(shape, LiquidGlassTokens.cardBackground(isDark))
            .border(0.8.dp, LiquidGlassTokens.cardBorder(isDark), shape)
            .padding(24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(title, fontSize = 20.sp, fontWeight = FontWeight.Bold, color = ink, textAlign = TextAlign.Center)
        Spacer(Modifier.height(8.dp))
        Text(description, fontSize = 15.sp, fontWeight = FontWeight.Medium, color = LiquidGlassTokens.secondaryInk(isDark), textAlign = TextAlign.Center)
        if (actionText != null && onAction != null) {
            Spacer(Modifier.height(14.dp))
            GlassButton(text = actionText, onClick = onAction, style = GlassButtonStyle.GlassProminent, backdrop = backdrop)
        }
    }
}

/** Inline mini line chart (Swift Charts equivalent). */
@Composable
fun GlassSparkline(
    values: List<Float>,
    modifier: Modifier = Modifier,
    color: Color = GlassTheme.colorScheme.primary,
    height: Dp = 44.dp,
) {
    if (values.size < 2) return
    val minV = values.minOrNull() ?: 0f
    val maxV = values.maxOrNull() ?: 1f
    val span = (maxV - minV).coerceAtLeast(1e-4f)
    Canvas(modifier = modifier.fillMaxWidth().height(height)) {
        val path = Path()
        values.forEachIndexed { i, v ->
            val x = size.width * (i.toFloat() / (values.size - 1).toFloat())
            val y = size.height * (1f - (v - minV) / span)
            if (i == 0) path.moveTo(x, y) else path.lineTo(x, y)
        }
        drawPath(path, color, style = Stroke(width = 2.2.dp.toPx(), cap = StrokeCap.Round))
    }
}

/** Animated vertical bar chart (Swift Charts equivalent) with tap-to-inspect scrub tooltip. */
@Composable
fun GlassBarChart(
    values: List<Float>,
    labels: List<String> = emptyList(),
    modifier: Modifier = Modifier,
    barColor: Color = GlassTheme.colorScheme.primary,
    height: Dp = 120.dp,
    ruleMarkValue: Float? = null,
) {
    val maxV = (values.maxOrNull() ?: 1f).coerceAtLeast(ruleMarkValue ?: 0f).coerceAtLeast(1e-4f)
    val isDark = isGlassDarkTheme()
    var selectedIdx by remember { mutableIntStateOf(-1) }
    Column(modifier = modifier.fillMaxWidth()) {
        if (selectedIdx in values.indices) {
            val lbl = labels.getOrNull(selectedIdx) ?: "#${selectedIdx + 1}"
            GlassBadge("$lbl: ${values[selectedIdx].toInt()}", color = barColor, modifier = Modifier.padding(bottom = 6.dp))
        }
        Box(modifier = Modifier.fillMaxWidth().height(height)) {
            if (ruleMarkValue != null) {
                val frac = (ruleMarkValue / maxV).coerceIn(0f, 1f)
                Canvas(Modifier.matchParentSize()) {
                    val y = size.height * (1f - frac)
                    drawLine(
                        color = Color(0xFFFF9F0A).copy(alpha = 0.72f),
                        start = Offset(0f, y),
                        end = Offset(size.width, y),
                        strokeWidth = 1.4.dp.toPx(),
                        pathEffect = PathEffect.dashPathEffect(floatArrayOf(10f, 8f)),
                    )
                }
            }
            Row(
                modifier = Modifier.matchParentSize(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.Bottom,
            ) {
                values.forEachIndexed { i, v ->
                    val frac by animateFloatAsState((v / maxV).coerceIn(0.05f, 1f), GlassMotion.smooth(0.42f), label = "barFrac$i")
                    val active = i == selectedIdx
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(height * frac)
                            .clip(LiquidSquircleShape(CornerSize(7.dp), LiquidGlassTokens.CornerSmoothing))
                            .background(
                                Brush.verticalGradient(
                                    listOf(
                                        if (active) barColor else barColor.copy(alpha = if (selectedIdx >= 0) 0.55f else 1f),
                                        barColor.copy(alpha = if (active) 0.78f else 0.48f),
                                    ),
                                ),
                            )
                            .semantics {
                                contentDescription = "Bar ${i + 1}: ${v.toInt()}"
                                selected = active
                            }
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
                            ) { selectedIdx = if (selectedIdx == i) -1 else i },
                    )
                }
            }
        }
        if (labels.size == values.size) {
            Spacer(Modifier.height(6.dp))
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                labels.forEachIndexed { i, lbl ->
                    Text(
                        text = lbl,
                        fontSize = 10.sp,
                        fontWeight = if (i == selectedIdx) FontWeight.Bold else FontWeight.Normal,
                        color = if (i == selectedIdx) {
                            barColor
                        } else if (isDark) {
                            Color.White.copy(alpha = 0.56f)
                        } else {
                            Color.Black.copy(alpha = 0.50f)
                        },
                        textAlign = TextAlign.Center,
                        modifier = Modifier.weight(1f),
                    )
                }
            }
        }
    }
}

/** Smooth area line chart (Swift Charts equivalent) with drag/tap scrub indicator. */
@Composable
fun GlassAreaChart(
    values: List<Float>,
    modifier: Modifier = Modifier,
    color: Color = GlassTheme.colorScheme.primary,
    height: Dp = 110.dp,
) {
    if (values.size < 2) return
    val minV = values.minOrNull() ?: 0f
    val maxV = values.maxOrNull() ?: 1f
    val span = (maxV - minV).coerceAtLeast(1e-4f)
    var activeIdx by remember { mutableIntStateOf(-1) }
    Column(modifier = modifier.fillMaxWidth()) {
        if (activeIdx in values.indices) {
            GlassBadge("Pt ${activeIdx + 1}: ${values[activeIdx].toInt()}", color = color, modifier = Modifier.padding(bottom = 4.dp))
        }
        Canvas(
            modifier = Modifier
                .fillMaxWidth()
                .height(height)
                .semantics { contentDescription = "Area chart" }
                .pointerInput(values) {
                    detectHorizontalDragGestures(
                        onDragEnd = { activeIdx = -1 },
                        onDragCancel = { activeIdx = -1 },
                        onHorizontalDrag = { change, _ ->
                            val frac = (change.position.x / size.width.toFloat()).coerceIn(0f, 1f)
                            activeIdx = (frac * (values.size - 1)).roundToInt().coerceIn(0, values.lastIndex)
                        },
                    )
                },
        ) {
            val line = Path()
            val fill = Path()
            var ptX = 0f
            var ptY = 0f
            values.forEachIndexed { i, v ->
                val x = size.width * (i.toFloat() / (values.size - 1).toFloat())
                val y = size.height * (0.12f + 0.80f * (1f - (v - minV) / span))
                if (i == activeIdx) {
                    ptX = x
                    ptY = y
                }
                if (i == 0) {
                    line.moveTo(x, y)
                    fill.moveTo(x, size.height)
                    fill.lineTo(x, y)
                } else {
                    line.lineTo(x, y)
                    fill.lineTo(x, y)
                }
            }
            fill.lineTo(size.width, size.height)
            fill.close()
            drawPath(fill, Brush.verticalGradient(listOf(color.copy(alpha = 0.36f), color.copy(alpha = 0.02f))))
            drawPath(line, color, style = Stroke(width = 2.4.dp.toPx(), cap = StrokeCap.Round))
            if (activeIdx in values.indices) {
                drawLine(color.copy(alpha = 0.45f), Offset(ptX, 0f), Offset(ptX, size.height), 1.4.dp.toPx())
                drawCircle(Color.White, 6.dp.toPx(), Offset(ptX, ptY))
                drawCircle(color, 4.dp.toPx(), Offset(ptX, ptY))
            }
        }
    }
}

/** Segmented donut chart (Swift Charts equivalent). */
@Composable
fun GlassDonutChart(
    segments: List<Pair<Float, Color>>,
    modifier: Modifier = Modifier,
    size: Dp = 104.dp,
    centerLabel: String = "",
) {
    val total = segments.sumOf { it.first.toDouble() }.toFloat().coerceAtLeast(1e-4f)
    val isDark = isGlassDarkTheme()
    Box(modifier = modifier.size(size), contentAlignment = Alignment.Center) {
        Canvas(Modifier.size(size - 10.dp)) {
            val sw = 12.dp.toPx()
            var start = -90f
            segments.forEach { (v, color) ->
                val sweep = (v / total) * 360f
                drawArc(color, start, (sweep - 3f).coerceAtLeast(0f), false, style = Stroke(sw, cap = StrokeCap.Butt))
                start += sweep
            }
        }
        if (centerLabel.isNotEmpty()) {
            Text(centerLabel, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = if (isDark) Color.White else Color(0xFF141414))
        }
    }
}

/**
 * Mirrors iOS 27 universal `.swipeActionsContainer()` row (swipe left to reveal action capsule).
 */
@Composable
fun GlassSwipeRow(
    title: String,
    actionLabel: String = "Delete",
    actionColor: Color = LiquidGlassTokens.DestructiveColor,
    onAction: () -> Unit,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    leadingActionLabel: String? = null,
    leadingActionColor: Color = GlassTheme.colorScheme.primary,
    onLeadingAction: (() -> Unit)? = null,
) {
    val isDark = isGlassDarkTheme()
    var offsetX by remember { mutableFloatStateOf(0f) }
    val shape = LiquidSquircleShape(CornerSize(16.dp), LiquidGlassTokens.CornerSmoothing)
    val animX by animateFloatAsState(offsetX, GlassMotion.snappy(0.32f), label = "swipeRowX")
    val hasLeading = leadingActionLabel != null && onLeadingAction != null

    Box(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(if (offsetX > 0f && hasLeading) leadingActionColor.copy(alpha = 0.90f) else actionColor.copy(alpha = 0.90f)),
    ) {
        if (hasLeading) {
            val leadingInk = if (leadingActionColor.luminance() > 0.58f) Color(0xFF111111) else Color.White
            Box(
                modifier = Modifier
                    .align(Alignment.CenterStart)
                    .semantics { contentDescription = leadingActionLabel }
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                    ) {
                        offsetX = 0f
                        onLeadingAction()
                    }
                    .padding(horizontal = 20.dp, vertical = 14.dp),
            ) {
                Text(leadingActionLabel, fontSize = 15.sp, fontWeight = FontWeight.Bold, color = leadingInk)
            }
        }
        val trailingInk = if (actionColor.luminance() > 0.58f) Color(0xFF111111) else Color.White
        Box(
            modifier = Modifier
                .align(Alignment.CenterEnd)
                .semantics { contentDescription = actionLabel }
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                ) {
                    offsetX = 0f
                    onAction()
                }
                .padding(horizontal = 20.dp, vertical = 14.dp),
        ) {
            Text(actionLabel, fontSize = 15.sp, fontWeight = FontWeight.Bold, color = trailingInk)
        }
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .offset { IntOffset(animX.roundToInt(), 0) }
                .glassBackgroundFill(shape, LiquidGlassTokens.cardBackground(isDark))
                .border(0.6.dp, LiquidGlassTokens.cardBorder(isDark), shape)
                .semantics { stateDescription = if (offsetX != 0f) "Revealed" else "Hidden" }
                .pointerInput(hasLeading) {
                    detectHorizontalDragGestures(
                        onDragEnd = {
                            offsetX = when {
                                offsetX < -90f -> -210f
                                hasLeading && offsetX > 90f -> 210f
                                else -> 0f
                            }
                        },
                        onHorizontalDrag = { _, drag ->
                            val minX = -240f
                            val maxX = if (hasLeading) 240f else 0f
                            offsetX = (offsetX + drag).coerceIn(minX, maxX)
                        },
                    )
                }
                .padding(horizontal = 14.dp, vertical = 12.dp),
        ) {
            Text(title, fontSize = 17.sp, fontWeight = FontWeight.SemiBold, color = LiquidGlassTokens.primaryInk(isDark))
            if (!subtitle.isNullOrEmpty()) {
                Text(subtitle, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = LiquidGlassTokens.secondaryInk(isDark))
            }
        }
    }
}

/**
 * Mirrors iOS 27 universal `.reorderContainer` / `.reorderable` list with tactile move controls.
 */
@Composable
fun GlassReorderList(
    items: List<String>,
    onMove: (from: Int, to: Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val isDark = isGlassDarkTheme()
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val shape = LiquidSquircleShape(CornerSize(14.dp), LiquidGlassTokens.CornerSmoothing)
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        items.forEachIndexed { idx, label ->
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .glassBackgroundFill(shape, LiquidGlassTokens.cardBackground(isDark))
                .border(0.6.dp, LiquidGlassTokens.cardBorder(isDark), shape)
                    .padding(horizontal = 14.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.More),
                        contentDescription = null,
                        tint = ink.copy(alpha = 0.42f),
                        modifier = Modifier.size(20.dp).graphicsLayer { rotationZ = 90f },
                    )
                    Spacer(Modifier.width(10.dp))
                    Text(label, fontSize = 16.sp, fontWeight = FontWeight.Medium, color = ink)
                }
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        modifier = Modifier
                            .size(36.dp)
                            .clip(CircleShape)
                            .semantics { contentDescription = "Move up" }
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = remember { GlassIndication(shape = CircleShape) },
                                enabled = idx > 0,
                            ) { onMove(idx, idx - 1) },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.ArrowDown),
                            contentDescription = null,
                            tint = if (idx > 0) GlassTheme.colorScheme.primary else ink.copy(alpha = 0.22f),
                            modifier = Modifier.size(18.dp).graphicsLayer { rotationZ = 180f },
                        )
                    }
                    Box(
                        modifier = Modifier
                            .size(36.dp)
                            .clip(CircleShape)
                            .semantics { contentDescription = "Move down" }
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = remember { GlassIndication(shape = CircleShape) },
                                enabled = idx < items.lastIndex,
                            ) { onMove(idx, idx + 1) },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.ArrowDown),
                            contentDescription = null,
                            tint = if (idx < items.lastIndex) GlassTheme.colorScheme.primary else ink.copy(alpha = 0.22f),
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
            }
        }
    }
}

/** Dashed drop target area mirroring SwiftUI `.onDrop`. */
@Composable
fun GlassDropZone(
    title: String,
    subtitle: String = "Drop files here",
    modifier: Modifier = Modifier,
    highlighted: Boolean = false,
    onClick: (() -> Unit)? = null,
) {
    val isDark = isGlassDarkTheme()
    val accent = GlassTheme.colorScheme.primary
    val borderColor = if (highlighted) {
        accent
    } else if (isDark) {
        Color.White.copy(alpha = 0.28f)
    } else {
        Color.Black.copy(alpha = 0.20f)
    }
    val dropShape = remember { RoundedCornerShape(18.dp) }
    val dropPressColor = LiquidGlassTokens.pressVeil(isDark)
    val dropIndication = remember(dropPressColor, dropShape) {
        GlassIndication(
            color = dropPressColor.copy(alpha = 1f),
            pressAlpha = dropPressColor.alpha,
            shape = dropShape,
        )
    }
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(92.dp)
            .then(
                if (onClick != null) {
                    Modifier.clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = dropIndication,
                        onClick = onClick,
                    )
                } else {
                    Modifier
                },
            ),
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.matchParentSize()) {
            drawRoundRect(
                color = borderColor,
                cornerRadius = CornerRadius(18.dp.toPx()),
                style = Stroke(width = 1.4.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(12f, 8f))),
            )
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                title,
                fontSize = 17.sp,
                fontWeight = FontWeight.SemiBold,
                color = if (highlighted) {
                    accent
                } else if (isDark) {
                    Color.White
                } else {
                    Color(0xFF141414)
                },
            )
            Text(subtitle, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = if (isDark) Color.White.copy(alpha = 0.52f) else Color.Black.copy(alpha = 0.48f))
        }
    }
}

/** Continuous squircle image frame mirroring `AsyncImage` + rounded glass rim. */
@Composable
fun GlassImageFrame(
    modifier: Modifier = Modifier,
    cornerRadius: Dp = 20.dp,
    content: @Composable BoxScope.() -> Unit,
) {
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    Box(
        modifier = modifier
            .clip(shape)
            .border(0.8.dp, Color.White.copy(alpha = 0.28f), shape),
        content = content,
    )
}

/**
 * Adaptive multi-column virtualized grid container (mirrors SwiftUI `LazyVGrid`).
 *
 * When measured with a bounded height (e.g. `Modifier.fillMaxSize()` or fixed height), backs onto
 * Compose's `LazyVerticalGrid` for true viewport virtualization. When nested inside an unbounded
 * outer scroll container (such as a `LazyColumn` item), falls back cleanly to a non-scrollable
 * chunked grid without throwing infinite-height constraint exceptions.
 */
@Composable
fun <T> GlassVirtualGrid(
    items: List<T>,
    columns: Int = 2,
    spacing: Dp = 10.dp,
    modifier: Modifier = Modifier,
    contentPadding: PaddingValues = PaddingValues(0.dp),
    key: ((item: T) -> Any)? = null,
    itemContent: @Composable (T) -> Unit,
) {
    val cols = columns.coerceAtLeast(1)
    BoxWithConstraints(modifier = modifier.fillMaxWidth()) {
        if (constraints.hasBoundedHeight) {
            LazyVerticalGrid(
                columns = GridCells.Fixed(cols),
                modifier = Modifier.fillMaxSize(),
                contentPadding = contentPadding,
                horizontalArrangement = Arrangement.spacedBy(spacing),
                verticalArrangement = Arrangement.spacedBy(spacing),
            ) {
                items(items = items, key = key) { item ->
                    itemContent(item)
                }
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(contentPadding),
                verticalArrangement = Arrangement.spacedBy(spacing),
            ) {
                items.chunked(cols).forEach { rowItems ->
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(spacing),
                    ) {
                        rowItems.forEach { item ->
                            Box(Modifier.weight(1f)) { itemContent(item) }
                        }
                        repeat(cols - rowItems.size) {
                            Spacer(Modifier.weight(1f))
                        }
                    }
                }
            }
        }
    }
}
