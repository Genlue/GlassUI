// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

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
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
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
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.theme.MiuixTheme
import kotlin.math.roundToInt

/** Mirrors SwiftUI 27 badge pill. */
@Composable
fun GlassBadge(
    text: String,
    modifier: Modifier = Modifier,
    color: Color = MiuixTheme.colorScheme.primary,
) {
    Box(
        modifier = modifier
            .clip(CircleShape)
            .background(color)
            .padding(horizontal = 8.dp, vertical = 2.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = text,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold,
            color = if (color.luminance() > 0.58f) Color(0xFF111111) else Color.White,
        )
    }
}

/** Positions a corner badge over arbitrary content. */
@Composable
fun GlassBadgeOverlay(
    count: Int,
    modifier: Modifier = Modifier,
    badgeColor: Color = Color(0xFFFF3B30),
    content: @Composable BoxScope.() -> Unit,
) {
    Box(modifier = modifier) {
        content()
        if (count > 0) {
            GlassBadge(
                text = if (count > 99) "99+" else count.toString(),
                color = badgeColor,
                modifier = Modifier.align(Alignment.TopEnd).offset(x = 6.dp, y = (-5).dp),
            )
        }
    }
}

/** Section header text used across catalog and settings panels. */
@Composable
fun GlassSectionHeader(
    title: String,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    Column(modifier = modifier.fillMaxWidth().padding(bottom = 8.dp)) {
        Text(
            text = title,
            fontSize = 16.sp,
            fontWeight = FontWeight.SemiBold,
            color = if (isDark) Color.White else Color(0xFF111111),
        )
        if (!subtitle.isNullOrEmpty()) {
            Text(
                text = subtitle,
                fontSize = 12.sp,
                color = if (isDark) Color.White.copy(alpha = 0.56f) else Color.Black.copy(alpha = 0.52f),
            )
        }
    }
}

/** Circular glass-rimmed avatar with initials fallback. */
@Composable
fun GlassAvatar(
    initials: String,
    modifier: Modifier = Modifier,
    size: Dp = 44.dp,
    tint: Color = MiuixTheme.colorScheme.primary,
) {
    Box(
        modifier = modifier
            .size(size)
            .clip(CircleShape)
            .background(
                Brush.linearGradient(
                    listOf(tint.copy(alpha = 0.92f), tint.copy(alpha = 0.60f)),
                ),
            )
            .border(1.2.dp, Color.White.copy(alpha = 0.55f), CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = initials.take(2).uppercase(),
            fontSize = (size.value * 0.36f).sp,
            fontWeight = FontWeight.Bold,
            color = if (tint.luminance() > 0.58f) Color(0xFF111111) else Color.White,
        )
    }
}

/** Toggleable capsule filter chip strip (mirrors Windows `GlassFilterChips`). */
@Composable
fun GlassFilterChips(
    chips: List<String>,
    selectedIndices: Set<Int>,
    onToggle: (Int) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    Row(
        modifier = modifier
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        chips.forEachIndexed { idx, label ->
            val selected = idx in selectedIndices
            val bg by animateColorAsState(
                targetValue = if (selected) accentColor else LiquidGlassTokens.inputFill(isDark),
                animationSpec = GlassMotion.smooth(0.22f),
                label = "filterChipBg$idx",
            )
            val chipScale by animateFloatAsState(
                targetValue = if (selected) 1.04f else 1f,
                animationSpec = GlassMotion.snappy(0.24f),
                label = "filterChipScale$idx",
            )
            Box(
                modifier = Modifier
                    .height(34.dp)
                    .graphicsLayer {
                        scaleX = chipScale
                        scaleY = chipScale
                    }
                    .clip(CircleShape)
                    .background(bg)
                    .semantics {
                        contentDescription = label
                        this.selected = selected
                    }
                    .clickable { onToggle(idx) }
                    .padding(horizontal = 14.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = label,
                    fontSize = 13.sp,
                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                    color = if (selected) {
                        if (accentColor.luminance() > 0.58f) Color(0xFF111111) else Color.White
                    } else {
                        if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
                    },
                )
            }
        }
    }
}

enum class GlassBannerSeverity { Info, Success, Warning, Error }

/** Liquid glass status banner (info / success / warning / error). */
@Composable
fun GlassStatusBanner(
    message: String,
    severity: GlassBannerSeverity = GlassBannerSeverity.Info,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    val accent = when (severity) {
        GlassBannerSeverity.Info -> MiuixTheme.colorScheme.primary
        GlassBannerSeverity.Success -> Color(0xFF34C759)
        GlassBannerSeverity.Warning -> Color(0xFFFF9F0A)
        GlassBannerSeverity.Error -> Color(0xFFFF3B30)
    }
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val shape = LiquidSquircleShape(CornerSize(18.dp), LiquidGlassTokens.CornerSmoothing)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(accent.copy(alpha = if (isDark) 0.18f else 0.11f))
            .padding(horizontal = 14.dp, vertical = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(8.dp).clip(CircleShape).background(accent))
        Spacer(Modifier.width(10.dp))
        Text(message, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = if (isDark) Color.White else Color(0xFF141414))
    }
}

/** Mirrors SwiftUI 27 `ContentUnavailableView`. */
@Composable
fun GlassEmptyState(
    title: String,
    description: String,
    modifier: Modifier = Modifier,
    actionText: String? = null,
    onAction: (() -> Unit)? = null,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val shape = LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing)
    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(LiquidGlassTokens.cardBackground(isDark))
            .padding(24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(title, fontSize = 16.sp, fontWeight = FontWeight.SemiBold, color = ink, textAlign = TextAlign.Center)
        Spacer(Modifier.height(6.dp))
        Text(description, fontSize = 13.sp, color = ink.copy(alpha = 0.62f), textAlign = TextAlign.Center)
        if (actionText != null && onAction != null) {
            Spacer(Modifier.height(14.dp))
            GlassButton(text = actionText, onClick = onAction, style = GlassButtonStyle.GlassProminent, backdrop = backdrop)
        }
    }
}

/** Shimmering loading placeholder skeleton. */
@Composable
fun GlassSkeleton(
    modifier: Modifier = Modifier,
    height: Dp = 16.dp,
    cornerRadius: Dp = 8.dp,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val inf = rememberInfiniteTransition(label = "skeleton")
    val shift by inf.animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(tween(1300, easing = LinearEasing), RepeatMode.Restart),
        label = "skeletonShift",
    )
    val base = if (isDark) Color.White.copy(alpha = 0.08f) else Color.Black.copy(alpha = 0.06f)
    val highlight = if (isDark) Color.White.copy(alpha = 0.20f) else Color.White.copy(alpha = 0.62f)
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(height)
            .clip(LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing))
            .background(
                Brush.linearGradient(
                    colors = listOf(base, highlight, base),
                    start = Offset(-300f + shift * 1100f, 0f),
                    end = Offset(shift * 1100f, 0f),
                ),
            ),
    )
}

/** Inline mini line chart (Swift Charts equivalent). */
@Composable
fun GlassSparkline(
    values: List<Float>,
    modifier: Modifier = Modifier,
    color: Color = MiuixTheme.colorScheme.primary,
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
    barColor: Color = MiuixTheme.colorScheme.primary,
    height: Dp = 120.dp,
    ruleMarkValue: Float? = null,
) {
    val maxV = (values.maxOrNull() ?: 1f).coerceAtLeast(ruleMarkValue ?: 0f).coerceAtLeast(1e-4f)
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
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
                            .clickable { selectedIdx = if (selectedIdx == i) -1 else i },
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
    color: Color = MiuixTheme.colorScheme.primary,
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
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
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

/** Capsule pagination dots & controls. */
@Composable
fun GlassPagination(
    pageCount: Int,
    currentPage: Int,
    onPageChange: (Int) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    Row(
        modifier = modifier
            .clip(CircleShape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .padding(horizontal = 12.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        for (i in 0 until pageCount) {
            val active = i == currentPage
            val dotWidth by animateDpAsState(
                targetValue = if (active) 22.dp else 8.dp,
                animationSpec = GlassMotion.smooth(0.24f),
                label = "paginationWidth$i",
            )
            val dotColor by animateColorAsState(
                targetValue = if (active) {
                    accentColor
                } else if (isDark) {
                    Color.White.copy(alpha = 0.28f)
                } else {
                    Color.Black.copy(alpha = 0.20f)
                },
                animationSpec = GlassMotion.smooth(0.22f),
                label = "paginationColor$i",
            )
            Box(
                modifier = Modifier
                    .height(8.dp)
                    .width(dotWidth)
                    .clip(CircleShape)
                    .background(dotColor)
                    .semantics {
                        contentDescription = "Page ${i + 1}"
                        selected = active
                    }
                    .clickable { onPageChange(i) },
            )
        }
    }
}

/** Multi-panel accordion group where one section expands at a time. */
@Composable
fun GlassAccordion(
    panels: List<Pair<String, @Composable ColumnScope.() -> Unit>>,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    var openIndex by remember { mutableIntStateOf(0) }
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        panels.forEachIndexed { idx, (title, body) ->
            GlassDisclosureGroup(
                title = title,
                expanded = openIndex == idx,
                onExpandedChange = { openIndex = if (it) idx else -1 },
                backdrop = backdrop,
                content = body,
            )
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
    actionColor: Color = Color(0xFFFF3B30),
    onAction: () -> Unit,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    leadingActionLabel: String? = null,
    leadingActionColor: Color = Color(0xFF007AFF),
    onLeadingAction: (() -> Unit)? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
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
            Box(
                modifier = Modifier
                    .align(Alignment.CenterStart)
                    .semantics { contentDescription = leadingActionLabel ?: actionLabel }
                    .clickable {
                        offsetX = 0f
                        onLeadingAction()
                    }
                    .padding(horizontal = 20.dp, vertical = 14.dp),
            ) {
                Text(leadingActionLabel, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = Color.White)
            }
        }
        Box(
            modifier = Modifier
                .align(Alignment.CenterEnd)
                .semantics { contentDescription = actionLabel }
                .clickable {
                    offsetX = 0f
                    onAction()
                }
                .padding(horizontal = 20.dp, vertical = 14.dp),
        ) {
            Text(actionLabel, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = Color.White)
        }
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .offset { IntOffset(animX.roundToInt(), 0) }
                .clip(shape)
                .background(if (isDark) Color(0xFF232326) else Color.White)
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
            Text(title, fontSize = 14.sp, fontWeight = FontWeight.Medium, color = if (isDark) Color.White else Color(0xFF141414))
            if (!subtitle.isNullOrEmpty()) {
                Text(subtitle, fontSize = 12.sp, color = if (isDark) Color.White.copy(alpha = 0.56f) else Color.Black.copy(alpha = 0.50f))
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
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val shape = LiquidSquircleShape(CornerSize(14.dp), LiquidGlassTokens.CornerSmoothing)
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        items.forEachIndexed { idx, label ->
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(shape)
                    .background(if (isDark) Color(0xFF232326) else Color.White)
                    .padding(horizontal = 14.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    GlassSymbols.DragHandle(color = ink.copy(alpha = 0.42f))
                    Spacer(Modifier.width(10.dp))
                    Text(label, fontSize = 14.sp, color = ink)
                }
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(CircleShape)
                            .semantics { contentDescription = "Move up" }
                            .clickable(enabled = idx > 0) { onMove(idx, idx - 1) },
                        contentAlignment = Alignment.Center,
                    ) {
                        GlassSymbols.ArrowUp(
                            color = if (idx > 0) MiuixTheme.colorScheme.primary else ink.copy(alpha = 0.22f),
                        )
                    }
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(CircleShape)
                            .semantics { contentDescription = "Move down" }
                            .clickable(enabled = idx < items.lastIndex) { onMove(idx, idx + 1) },
                        contentAlignment = Alignment.Center,
                    ) {
                        GlassSymbols.ArrowDown(
                            color = if (idx < items.lastIndex) MiuixTheme.colorScheme.primary else ink.copy(alpha = 0.22f),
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
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val accent = MiuixTheme.colorScheme.primary
    val borderColor = if (highlighted) {
        accent
    } else if (isDark) {
        Color.White.copy(alpha = 0.28f)
    } else {
        Color.Black.copy(alpha = 0.20f)
    }
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(92.dp),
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
                fontSize = 14.sp,
                fontWeight = FontWeight.Medium,
                color = if (highlighted) {
                    accent
                } else if (isDark) {
                    Color.White
                } else {
                    Color(0xFF141414)
                },
            )
            Text(subtitle, fontSize = 11.sp, color = if (isDark) Color.White.copy(alpha = 0.52f) else Color.Black.copy(alpha = 0.48f))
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

/** Adaptive multi-column grid container (mirrors SwiftUI `LazyVGrid`). */
@Composable
fun <T> GlassVirtualGrid(
    items: List<T>,
    columns: Int = 2,
    spacing: Dp = 10.dp,
    modifier: Modifier = Modifier,
    itemContent: @Composable (T) -> Unit,
) {
    val cols = columns.coerceAtLeast(1)
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(spacing)) {
        items.chunked(cols).forEach { rowItems ->
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(spacing)) {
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

/** Liquid glass home-screen style widget card. */
@Composable
fun GlassDesktopWidget(
    title: String,
    value: String,
    subtitle: String = "",
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    cornerRadius: Dp = 24.dp,
    footer: (@Composable () -> Unit)? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(LiquidGlassTokens.cardBackground(isDark))
            .padding(16.dp),
    ) {
        Text(title, fontSize = 12.sp, fontWeight = FontWeight.Medium, color = ink.copy(alpha = 0.65f))
        Spacer(Modifier.height(4.dp))
        Text(value, fontSize = 26.sp, fontWeight = FontWeight.Bold, color = ink)
        if (subtitle.isNotEmpty()) {
            Text(subtitle, fontSize = 11.sp, color = ink.copy(alpha = 0.55f))
        }
        if (footer != null) {
            Spacer(Modifier.height(10.dp))
            footer()
        }
    }
}
