// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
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
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.ArrowDown
import top.yukonga.miuix.kmp.icon.symbol.CheckmarkWithCircleBottom
import top.yukonga.miuix.kmp.material.GlassSurfaceRole
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.symbol.rememberSymbolPainter
import top.yukonga.miuix.kmp.theme.MiuixTheme

/**
 * Overlay capsule scrollbar mirroring iOS / macOS `NSScroller.Style.overlay`.
 */
@Composable
fun GlassScrollbar(
    scrollFraction: Float,
    thumbFraction: Float,
    visible: Boolean,
    modifier: Modifier = Modifier,
    height: Dp = 180.dp,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val alpha by animateFloatAsState(if (visible) 1f else 0f, GlassMotion.smooth(0.22f), label = "scrollbarAlpha")
    val clampedThumb = thumbFraction.coerceIn(0.14f, 1f)
    val thumbH = height * clampedThumb
    val travel = height - thumbH
    Box(
        modifier = modifier
            .width(6.dp)
            .height(height)
            .alpha(alpha),
    ) {
        Box(
            modifier = Modifier
                .offset(y = travel * scrollFraction.coerceIn(0f, 1f))
                .fillMaxWidth()
                .height(thumbH)
                .clip(CircleShape)
                .background(if (isDark) Color.White.copy(alpha = 0.42f) else Color.Black.copy(alpha = 0.32f)),
        )
    }
}

/**
 * Mirrors SwiftUI 27 `NavigationPath` breadcrumb capsule bar.
 */
@Composable
fun GlassBreadcrumbBar(
    segments: List<String>,
    onSegmentClick: (Int) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    Row(
        modifier = modifier
            .clip(CircleShape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .horizontalScroll(rememberScrollState())
            .padding(horizontal = 8.dp, vertical = 5.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        segments.forEachIndexed { idx, seg ->
            val isLast = idx == segments.lastIndex
            val interactionSource = remember { MutableInteractionSource() }
            val pressed by interactionSource.collectIsPressedAsState()
            val segmentScale by animateFloatAsState(
                targetValue = if (pressed && !isLast) 0.94f else 1f,
                animationSpec = GlassMotion.pressDown(),
                label = "breadcrumbScale$idx",
            )
            Box(
                modifier = Modifier
                    .graphicsLayer {
                        scaleX = segmentScale
                        scaleY = segmentScale
                    }
                    .clip(CircleShape)
                    .semantics { contentDescription = seg }
                    .clickable(
                        interactionSource = interactionSource,
                        indication = null,
                        enabled = !isLast,
                        role = Role.Button,
                    ) { onSegmentClick(idx) }
                    .padding(horizontal = 8.dp, vertical = 4.dp),
            ) {
                Text(
                    text = seg,
                    fontSize = 12.sp,
                    fontWeight = if (isLast) FontWeight.SemiBold else FontWeight.Medium,
                    color = if (isLast) accentColor else ink.copy(alpha = 0.68f),
                )
            }
            if (!isLast) {
                GlassSymbols.ChevronRight(color = ink.copy(alpha = 0.36f), size = 12.dp, strokeWidth = 1.6.dp)
            }
        }
    }
}

/**
 * Standard iOS-style list row with press highlight, optional badge icon, trailing value, and chevron.
 */
@Composable
fun GlassListRow(
    title: String,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    trailingText: String? = null,
    selected: Boolean = false,
    showChevron: Boolean = true,
    leading: (@Composable () -> Unit)? = null,
    onClick: () -> Unit = {},
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val accent = MiuixTheme.colorScheme.primary
    val interactionSource = remember { MutableInteractionSource() }
    val pressed by interactionSource.collectIsPressedAsState()
    val shape = LiquidSquircleShape(CornerSize(12.dp), LiquidGlassTokens.CornerSmoothing)
    val rowBackground by animateColorAsState(
        targetValue = when {
            selected -> accent.copy(alpha = if (isDark) 0.24f else 0.14f)
            pressed -> if (isDark) Color.White.copy(alpha = 0.08f) else Color.Black.copy(alpha = 0.05f)
            else -> Color.Transparent
        },
        animationSpec = GlassMotion.smooth(0.16f),
        label = "glassListRowBg",
    )

    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(rowBackground)
            .clickable(interactionSource = interactionSource, indication = null, onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (leading != null) {
            leading()
            Spacer(Modifier.width(10.dp))
        }
        Column(Modifier.weight(1f)) {
            Text(
                text = title,
                fontSize = 14.sp,
                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                color = if (selected) accent else ink,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (!subtitle.isNullOrEmpty()) {
                Text(subtitle, fontSize = 12.sp, color = ink.copy(alpha = 0.56f), maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
        if (trailingText != null) {
            Text(trailingText, fontSize = 13.sp, color = ink.copy(alpha = 0.52f))
            if (showChevron) Spacer(Modifier.width(6.dp))
        }
        if (showChevron) {
            Canvas(Modifier.size(11.dp)) {
                val p = Path().apply {
                    moveTo(size.width * 0.34f, size.height * 0.16f)
                    lineTo(size.width * 0.72f, size.height * 0.5f)
                    lineTo(size.width * 0.34f, size.height * 0.84f)
                }
                drawPath(p, ink.copy(alpha = 0.38f), style = Stroke(1.5.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
            }
        }
    }
}

/**
 * Node model for [GlassTreeView] (`OutlineGroup` equivalent).
 */
data class GlassTreeNode(
    val id: String,
    val label: String,
    val children: List<GlassTreeNode> = emptyList(),
)

/**
 * Mirrors SwiftUI 27 `OutlineGroup` hierarchical tree view.
 */
@Composable
fun GlassTreeView(
    nodes: List<GlassTreeNode>,
    modifier: Modifier = Modifier,
    selectedId: String? = null,
    onSelect: (GlassTreeNode) -> Unit = {},
) {
    val expandedIds = remember { mutableStateMapOf<String, Boolean>() }
    Column(modifier = modifier.fillMaxWidth()) {
        nodes.forEach { node ->
            GlassTreeNodeRow(node, 0, expandedIds, selectedId, onSelect)
        }
    }
}

@Composable
private fun GlassTreeNodeRow(
    node: GlassTreeNode,
    depth: Int,
    expandedIds: MutableMap<String, Boolean>,
    selectedId: String?,
    onSelect: (GlassTreeNode) -> Unit,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val accent = MiuixTheme.colorScheme.primary
    val hasChildren = node.children.isNotEmpty()
    val isExpanded = expandedIds[node.id] ?: (depth == 0)
    val isSelected = node.id == selectedId
    val rot by animateFloatAsState(if (isExpanded) 90f else 0f, GlassMotion.disclosure(), label = "treeRot${node.id}")

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(LiquidSquircleShape(CornerSize(10.dp), LiquidGlassTokens.CornerSmoothing))
            .background(if (isSelected) accent.copy(alpha = if (isDark) 0.24f else 0.14f) else Color.Transparent)
            .clickable {
                if (hasChildren) expandedIds[node.id] = !isExpanded
                onSelect(node)
            }
            .padding(start = (10 + depth * 18).dp, end = 10.dp, top = 7.dp, bottom = 7.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (hasChildren) {
            Canvas(Modifier.size(10.dp).graphicsLayer { rotationZ = rot }) {
                val p = Path().apply {
                    moveTo(size.width * 0.3f, size.height * 0.15f)
                    lineTo(size.width * 0.72f, size.height * 0.5f)
                    lineTo(size.width * 0.3f, size.height * 0.85f)
                }
                drawPath(p, ink.copy(alpha = 0.6f), style = Stroke(1.4.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
            }
        } else {
            Spacer(Modifier.size(10.dp))
        }
        Spacer(Modifier.width(8.dp))
        Text(
            text = node.label,
            fontSize = 13.sp,
            fontWeight = if (isSelected) FontWeight.SemiBold else FontWeight.Normal,
            color = if (isSelected) accent else ink,
        )
    }
    if (hasChildren) {
        AnimatedVisibility(
            visible = isExpanded,
            enter = expandVertically(GlassMotion.disclosure()) + fadeIn(GlassMotion.smooth(0.16f)),
            exit = shrinkVertically(GlassMotion.disclosure()) + fadeOut(GlassMotion.smooth(0.10f)),
        ) {
            Column {
                node.children.forEach { child ->
                    GlassTreeNodeRow(child, depth + 1, expandedIds, selectedId, onSelect)
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `Table` with header row and selectable rows.
 */

/** Numeric-aware, locale-stable comparison used by the native sortable table header. */
internal fun compareGlassTableCells(a: String, b: String): Int {
    val left = a.trim()
    val right = b.trim()
    val leftNumber = left.toDoubleOrNull()
    val rightNumber = right.toDoubleOrNull()
    return if (leftNumber != null && rightNumber != null) {
        leftNumber.compareTo(rightNumber)
    } else {
        left.compareTo(right, ignoreCase = true)
    }
}

/**
 * Mirrors SwiftUI 27 `Table`: optional sortable headers (click to cycle ascending / descending),
 * single or multi-row selection checkboxes, column separators, and numeric-aware sorting.
 *
 * @param sortable When true, tapping a header sorts rows by that column.
 * @param sortColumn Initial sorted column (original index), or -1 for source order.
 * @param sortAscending Initial direction of [sortColumn].
 * @param selectable When true, a checkbox column and multi-row selection are enabled.
 * @param selectedRowIndices Controlled selection set (original row indices); `null` uses internal state.
 * @param onSelectionChange Reports the next selection set for controlled state.
 */
@Composable
fun GlassTable(
    headers: List<String>,
    rows: List<List<String>>,
    modifier: Modifier = Modifier,
    selectedRowIndex: Int = -1,
    onRowClick: (Int) -> Unit = {},
    sortable: Boolean = false,
    sortColumn: Int = -1,
    sortAscending: Boolean = true,
    selectable: Boolean = false,
    selectedRowIndices: Set<Int>? = null,
    onSelectionChange: ((Set<Int>) -> Unit)? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val accent = MiuixTheme.colorScheme.primary
    val shape = LiquidSquircleShape(CornerSize(18.dp), LiquidGlassTokens.CornerSmoothing)
    var activeSortColumn by remember { mutableIntStateOf(sortColumn) }
    var ascending by remember { mutableStateOf(sortAscending) }
    var internalSelection by remember { mutableStateOf(selectedRowIndices ?: emptySet()) }
    val selection = selectedRowIndices ?: internalSelection
    val displayedRows = remember(rows, activeSortColumn, ascending) {
        val indices = rows.indices.toList()
        if (!sortable || activeSortColumn !in headers.indices) {
            indices
        } else {
            indices.sortedWith { left, right ->
                val comparison = compareGlassTableCells(
                    rows[left].getOrNull(activeSortColumn).orEmpty(),
                    rows[right].getOrNull(activeSortColumn).orEmpty(),
                )
                if (ascending) comparison else -comparison
            }
        }
    }

    fun updateSelection(next: Set<Int>) {
        if (selectedRowIndices == null) internalSelection = next
        onSelectionChange?.invoke(next)
    }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(if (isDark) Color(0xFF1C1C1E).copy(alpha = 0.86f) else Color.White.copy(alpha = 0.90f)),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(if (isDark) Color.White.copy(alpha = 0.06f) else Color.Black.copy(alpha = 0.04f))
                .padding(horizontal = 12.dp, vertical = 9.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (selectable) {
                val allSelected = rows.isNotEmpty() && rows.indices.all { it in selection }
                Box(
                    modifier = Modifier
                        .size(28.dp)
                        .toggleable(
                            value = allSelected,
                            role = Role.Checkbox,
                            onValueChange = { checked ->
                                updateSelection(if (checked) rows.indices.toSet() else emptySet())
                            },
                        )
                        .semantics { stateDescription = if (allSelected) "Selected" else "Not selected" },
                    contentAlignment = Alignment.Center,
                ) {
                    TableCheckGlyph(checked = allSelected, ink = ink, accent = accent, isDark = isDark)
                }
            }
            headers.forEachIndexed { column, h ->
                val sortActive = activeSortColumn == column
                val headerColor by animateColorAsState(
                    targetValue = if (sortActive) accent else ink.copy(alpha = 0.62f),
                    animationSpec = GlassMotion.smooth(0.2f),
                    label = "tableHeaderColor$column",
                )
                val sortRotation by animateFloatAsState(
                    targetValue = if (sortActive && !ascending) 180f else 0f,
                    animationSpec = GlassMotion.snappy(0.26f),
                    label = "tableSortRotation$column",
                )
                val headerModifier = Modifier
                    .weight(1f)
                    .then(
                        if (sortable) {
                            Modifier
                                .semantics(mergeDescendants = true) {
                                    stateDescription = when {
                                        !sortActive -> "Not sorted"
                                        ascending -> "Ascending"
                                        else -> "Descending"
                                    }
                                }
                                .clickable(role = Role.Button) {
                                    if (sortActive) {
                                        ascending = !ascending
                                    } else {
                                        activeSortColumn = column
                                        ascending = true
                                    }
                                }
                        } else {
                            Modifier
                        },
                    )
                    .padding(vertical = 2.dp)
                Row(
                    modifier = headerModifier,
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text(
                        text = h,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = headerColor,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false),
                    )
                    if (sortable && sortActive) {
                        Icon(
                            painter = rememberSymbolPainter(MiuixIcons.Symbol.ArrowDown),
                            contentDescription = null,
                            tint = accent,
                            modifier = Modifier.size(12.dp).graphicsLayer { rotationZ = sortRotation },
                        )
                    }
                }
            }
        }
        displayedRows.forEach { rowIndex ->
            val row = rows.getOrNull(rowIndex).orEmpty()
            val isRowSelected = rowIndex in selection || rowIndex == selectedRowIndex
            val rowBackground by animateColorAsState(
                targetValue = if (isRowSelected) accent.copy(alpha = if (isDark) 0.22f else 0.12f) else Color.Transparent,
                animationSpec = GlassMotion.smooth(0.2f),
                label = "tableRowBackground$rowIndex",
            )
            GlassDivider()
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(rowBackground)
                    .clickable {
                        onRowClick(rowIndex)
                        if (selectable) {
                            updateSelection(if (rowIndex in selection) selection - rowIndex else selection + rowIndex)
                        }
                    }
                    .semantics(mergeDescendants = true) { stateDescription = if (isRowSelected) "Selected" else "Not selected" }
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (selectable) {
                    val checked = rowIndex in selection
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .toggleable(
                                value = checked,
                                role = Role.Checkbox,
                                onValueChange = { next ->
                                    updateSelection(if (next) selection + rowIndex else selection - rowIndex)
                                },
                            ),
                        contentAlignment = Alignment.Center,
                    ) {
                        TableCheckGlyph(checked = checked, ink = ink, accent = accent, isDark = isDark)
                    }
                }
                headers.forEachIndexed { column, _ ->
                    Text(
                        text = row.getOrNull(column).orEmpty(),
                        fontSize = 13.sp,
                        color = if (isRowSelected) accent else ink,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                }
            }
        }
    }
}

@Composable
private fun TableCheckGlyph(checked: Boolean, ink: Color, accent: Color, isDark: Boolean) {
    if (checked) {
        Icon(
            painter = rememberSymbolPainter(MiuixIcons.Symbol.CheckmarkWithCircleBottom),
            contentDescription = null,
            tint = accent,
            modifier = Modifier.size(20.dp),
        )
    } else {
        Box(
            modifier = Modifier
                .size(18.dp)
                .clip(LiquidSquircleShape(5.dp))
                .border(1.2.dp, ink.copy(alpha = if (isDark) 0.46f else 0.34f), LiquidSquircleShape(5.dp)),
        )
    }
}

/**
 * Interactive draggable split handle mirroring macOS/iPadOS `HSplitView` divider.
 */
@Composable
fun GlassSplitHandle(
    onDragDelta: (Float) -> Unit,
    modifier: Modifier = Modifier,
    contentDescription: String? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val interactionSource = remember { MutableInteractionSource() }
    val pressed by interactionSource.collectIsPressedAsState()
    val gripAlpha by animateFloatAsState(if (pressed) 1f else 0f, label = "splitGripPress")
    val lineColor = if (isDark) Color.White.copy(alpha = 0.22f) else Color.Black.copy(alpha = 0.16f)
    Box(
        modifier = modifier
            .width(12.dp)
            .fillMaxHeight()
            .semantics {
                if (!contentDescription.isNullOrBlank()) this.contentDescription = contentDescription
            }
            .pointerInput(onDragDelta) {
                detectHorizontalDragGestures { _, dragAmount -> onDragDelta(dragAmount) }
            },
        contentAlignment = Alignment.Center,
    ) {
        Box(
            modifier = Modifier
                .fillMaxHeight()
                .width(1.dp)
                .background(lineColor.copy(alpha = lineColor.alpha * (0.5f + 0.5f * gripAlpha)), CircleShape),
        )
        Box(
            modifier = Modifier
                .width(4.dp)
                .height(36.dp)
                .clip(CircleShape)
                .background(lineColor.copy(alpha = (lineColor.alpha + 0.30f * gripAlpha).coerceIn(0f, 1f))),
        )
    }
}

/**
 * iOS 27 `TabView` wrapper supporting `minimize` mode (collapses label strip into compact pill)
 * and optional persistent floating `bottomAccessory` (like Apple Music mini-player).
 */
@Composable
fun GlassTabView(
    items: List<GlassNavigationItem>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    minimized: Boolean = false,
    bottomAccessory: (@Composable (inline: Boolean) -> Unit)? = null,
) {
    Column(
        modifier = modifier.fillMaxWidth(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        if (bottomAccessory != null) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 20.dp)
                    .glassEffect(LiquidGlass.Regular.withRole(GlassSurfaceRole.TabBar), CircleShape, backdrop)
                    .padding(horizontal = 14.dp, vertical = if (minimized) 6.dp else 10.dp),
            ) {
                bottomAccessory(minimized)
            }
        }
        val scale by animateFloatAsState(if (minimized) 0.88f else 1f, GlassMotion.smooth(0.28f), label = "tabMinimize")
        GlassNavigationBar(
            items = items,
            selectedIndex = selectedIndex,
            onSelect = onSelect,
            backdrop = backdrop,
            modifier = Modifier.graphicsLayer {
                scaleX = scale
                scaleY = scale
            },
        )
    }
}
