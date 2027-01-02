// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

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
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.ArrowDown
import top.yukonga.glassui.kmp.icon.symbol.CheckmarkWithCircleBottom
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.utils.GlassIndication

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
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val secondaryInk = LiquidGlassTokens.secondaryInk(isDark)
    val accent = GlassTheme.colorScheme.primary
    val interactionSource = remember { MutableInteractionSource() }
    val pressed by interactionSource.collectIsPressedAsState()
    val pressProgress by rememberGlassPressProgress(interactionSource)
    val rowScale = 1f + 0.02f * pressProgress
    val shape = remember { LiquidSquircleShape(CornerSize(12.dp), LiquidGlassTokens.CornerSmoothing) }
    val rowBackground by animateColorAsState(
        targetValue = when {
            selected -> LiquidGlassTokens.rowSelectedFill(accent, isDark)
            pressed -> LiquidGlassTokens.inputFill(isDark)
            else -> Color.Transparent
        },
        animationSpec = GlassMotion.smooth(0.16f),
        label = "glassListRowBg",
    )

    Row(
        modifier = modifier
            .fillMaxWidth()
            .graphicsLayer {
                scaleX = rowScale
                scaleY = rowScale
            }
            .glassBackgroundFill(shape, rowBackground)
            .clickable(interactionSource = interactionSource, indication = null, onClick = onClick)
            .padding(vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (leading != null) {
            leading()
            Spacer(Modifier.width(12.dp))
        }
        Column(Modifier.weight(1f)) {
            Text(
                text = title,
                fontSize = 17.sp,
                fontWeight = if (selected) FontWeight.Bold else FontWeight.SemiBold,
                color = if (selected) accent else ink,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (!subtitle.isNullOrEmpty()) {
                Text(subtitle, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = secondaryInk, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
        if (trailingText != null) {
            Text(trailingText, fontSize = 15.sp, fontWeight = FontWeight.Medium, color = secondaryInk)
            if (showChevron) Spacer(Modifier.width(8.dp))
        }
        if (showChevron) {
            Canvas(Modifier.size(13.dp)) {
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
    val isDark = isGlassDarkTheme()
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val accent = GlassTheme.colorScheme.primary
    val hasChildren = node.children.isNotEmpty()
    val isExpanded = expandedIds[node.id] ?: (depth == 0)
    val isSelected = node.id == selectedId
    val rot by animateFloatAsState(if (isExpanded) 90f else 0f, GlassMotion.disclosure(), label = "treeRot${node.id}")

    val treeRowShape = remember { LiquidSquircleShape(CornerSize(10.dp), LiquidGlassTokens.CornerSmoothing) }
    val treePressColor = LiquidGlassTokens.pressVeil(isDark)
    val treeIndication = remember(treePressColor, treeRowShape) {
        GlassIndication(
            color = treePressColor.copy(alpha = 1f),
            pressAlpha = treePressColor.alpha,
            shape = treeRowShape,
        )
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(treeRowShape)
            .background(if (isSelected) accent.copy(alpha = if (isDark) 0.24f else 0.14f) else Color.Transparent)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = treeIndication,
            ) {
                if (hasChildren) expandedIds[node.id] = !isExpanded
                onSelect(node)
            }
            .padding(start = (10 + depth * 18).dp, end = 10.dp, top = 7.dp, bottom = 7.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (hasChildren) {
            Canvas(Modifier.size(12.dp).graphicsLayer { rotationZ = rot }) {
                val p = Path().apply {
                    moveTo(size.width * 0.3f, size.height * 0.15f)
                    lineTo(size.width * 0.72f, size.height * 0.5f)
                    lineTo(size.width * 0.3f, size.height * 0.85f)
                }
                drawPath(p, ink.copy(alpha = 0.6f), style = Stroke(1.4.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
            }
        } else {
            Spacer(Modifier.size(12.dp))
        }
        Spacer(Modifier.width(10.dp))
        Text(
            text = node.label,
            fontSize = 15.sp,
            fontWeight = if (isSelected) FontWeight.Bold else FontWeight.Medium,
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
    val isDark = isGlassDarkTheme()
    val ink = if (isDark) Color(0xFFF5F5F7) else Color(0xFF141414)
    val accent = GlassTheme.colorScheme.primary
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
            .glassBackgroundFill(shape, LiquidGlassTokens.cardBackground(isDark))
            .border(0.6.dp, LiquidGlassTokens.cardBorder(isDark), shape),
    ) {
        val headerShape = remember(displayedRows.isEmpty()) {
            if (displayedRows.isEmpty()) {
                shape
            } else {
                LiquidSquircleShape(
                    topStart = 18.dp,
                    topEnd = 18.dp,
                    bottomEnd = 0.dp,
                    bottomStart = 0.dp,
                    smoothing = LiquidGlassTokens.CornerSmoothing,
                )
            }
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(
                    color = if (isDark) Color.White.copy(alpha = 0.06f) else Color.Black.copy(alpha = 0.04f),
                    shape = headerShape,
                )
                .padding(horizontal = 12.dp, vertical = 9.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (selectable) {
                val allSelected = rows.isNotEmpty() && rows.indices.all { it in selection }
                Box(
                    modifier = Modifier
                        .size(28.dp)
                        .clip(CircleShape)
                        .toggleable(
                            value = allSelected,
                            role = Role.Checkbox,
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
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
                                .clickable(
                                    interactionSource = remember { MutableInteractionSource() },
                                    indication = null,
                                    role = Role.Button,
                                ) {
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
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Bold,
                        color = headerColor,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false),
                    )
                    if (sortable && sortActive) {
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.ArrowDown),
                            contentDescription = null,
                            tint = accent,
                            modifier = Modifier.size(12.dp).graphicsLayer { rotationZ = sortRotation },
                        )
                    }
                }
            }
        }
        val tablePressColor = LiquidGlassTokens.pressVeil(isDark)
        displayedRows.forEachIndexed { displayIdx, rowIndex ->
            val row = rows.getOrNull(rowIndex).orEmpty()
            val isRowSelected = rowIndex in selection || rowIndex == selectedRowIndex
            val isLastRow = displayIdx == displayedRows.lastIndex
            val rowShape = remember(isLastRow) {
                if (isLastRow) {
                    LiquidSquircleShape(
                        topStart = 0.dp,
                        topEnd = 0.dp,
                        bottomEnd = 18.dp,
                        bottomStart = 18.dp,
                        smoothing = LiquidGlassTokens.CornerSmoothing,
                    )
                } else {
                    LiquidSquircleShape(0.dp)
                }
            }
            val rowIndication = remember(tablePressColor, rowShape) {
                GlassIndication(
                    color = tablePressColor.copy(alpha = 1f),
                    pressAlpha = tablePressColor.alpha,
                    shape = rowShape,
                )
            }
            val rowBackground by animateColorAsState(
                targetValue = if (isRowSelected) accent.copy(alpha = if (isDark) 0.22f else 0.12f) else Color.Transparent,
                animationSpec = GlassMotion.smooth(0.2f),
                label = "tableRowBackground$rowIndex",
            )
            GlassDivider()
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(rowBackground, rowShape)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = rowIndication,
                    ) {
                        onRowClick(rowIndex)
                        if (selectable) {
                            updateSelection(if (rowIndex in selection) selection - rowIndex else selection + rowIndex)
                        }
                    }
                    .semantics(mergeDescendants = true) { stateDescription = if (isRowSelected) "Selected" else "Not selected" }
                    .padding(horizontal = 12.dp, vertical = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (selectable) {
                    val checked = rowIndex in selection
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(CircleShape)
                            .toggleable(
                                value = checked,
                                role = Role.Checkbox,
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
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
                        fontSize = 15.sp,
                        fontWeight = if (isRowSelected) FontWeight.SemiBold else FontWeight.Medium,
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
            painter = rememberSymbolPainter(GlassIcons.Symbol.CheckmarkWithCircleBottom),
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
    val isDark = isGlassDarkTheme()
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
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    minimized: Boolean = false,
    alignment: GlassNavigationBarAlignment = GlassNavigationBarAlignment.Center,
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
                    .glassEffect(LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.TabBar), CircleShape, backdrop)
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
            alignment = alignment,
            modifier = Modifier.graphicsLayer {
                scaleX = scale
                scaleY = scale
            },
        )
    }
}
