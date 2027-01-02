// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.layout.LazyLayoutCacheWindow
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.node.Ref
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.glass.GlassDivider
import top.yukonga.glassui.kmp.glass.GlassFormSection
import top.yukonga.glassui.kmp.glass.GlassIconButton
import top.yukonga.glassui.kmp.glass.GlassListRow
import top.yukonga.glassui.kmp.glass.GlassScene
import top.yukonga.glassui.kmp.glass.GlassSearchOverlay
import top.yukonga.glassui.kmp.glass.GlassSearchOverlayDefaults
import top.yukonga.glassui.kmp.glass.GlassSectionHeader
import top.yukonga.glassui.kmp.glass.GlassSlider
import top.yukonga.glassui.kmp.glass.GlassIconSize
import top.yukonga.glassui.kmp.glass.GlassTopBar
import top.yukonga.glassui.kmp.glass.GlassType
import top.yukonga.glassui.kmp.glass.glassAlert
import top.yukonga.glassui.kmp.glass.isGlassDarkTheme
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Close1
import top.yukonga.glassui.kmp.icon.symbol.Search
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.symbol.Symbol
import top.yukonga.glassui.kmp.symbol.SymbolWeights
import top.yukonga.glassui.kmp.symbol.VariableSymbol
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.symbol.toImageVector
import utils.textClipEntry
import top.yukonga.glassui.kmp.theme.GlassTheme
import utils.AllVariableSymbols
import utils.LocalAppPageInsets
import utils.appPageHorizontalInsets
import utils.pageBottomPadding
import kotlin.concurrent.Volatile
import kotlin.math.roundToInt

private val SearchSuggestions = listOf("闹钟", "搜索", "设置")

private data class IconSection(
    val title: String,
    val indices: List<Int>,
)

private val SymbolPresetWeights = listOf(
    "极细" to SymbolWeights.Light,
    "纤细" to SymbolWeights.Normal,
    "常规" to SymbolWeights.Regular,
    "中等" to SymbolWeights.Medium,
    "半粗" to SymbolWeights.Demibold,
)

private val IconCellShape = LiquidSquircleShape(12.dp)

private class SymbolIconCatalog(
    val symbols: List<VariableSymbol>,
    val iconNames: List<String>,
    val sections: List<IconSection>,
) {
    @Volatile
    private var rowsCache: Pair<Int, List<Pair<String, List<List<Int>>>>>? = null

    fun sectionRowsFor(columns: Int): List<Pair<String, List<List<Int>>>> {
        val cached = rowsCache
        if (cached != null && cached.first == columns) return cached.second
        val built = sections.map { it.title to it.indices.chunked(columns) }
        rowsCache = columns to built
        return built
    }
}

private val VariableSymbolCatalog by lazy {
    val symbols = AllVariableSymbols
    val names = symbols.map { it.name }
    val sections = names.indices
        .groupBy { names[it].firstOrNull()?.uppercaseChar()?.toString() ?: "#" }
        .entries
        .sortedBy { it.key }
        .map { (title, indices) ->
            IconSection(title = title, indices = indices.sortedBy { names[it] })
        }
    SymbolIconCatalog(symbols = symbols, iconNames = names, sections = sections)
}

@Composable
fun IconsPage(padding: PaddingValues) {
    val isDark = isGlassDarkTheme()
    val pageBg = LiquidGlassTokens.pageBackground(isDark)
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)

    val appState = LocalAppState.current
    val listState = rememberLazyListState()
    val gridColumns = remember { Ref<Int>().apply { value = 4 } }
    val scope = rememberCoroutineScope()

    val iconNames = VariableSymbolCatalog.iconNames
    val sections = VariableSymbolCatalog.sections

    var symbolWeight by remember { mutableFloatStateOf(SymbolWeights.Regular) }
    var searchExpanded by remember { mutableStateOf(false) }
    var showWeightAlert by remember { mutableStateOf(false) }
    var selectedIconIndex by remember { mutableIntStateOf(0) }
    var toastMessage by remember { mutableStateOf<String?>(null) }

    val scrolled by remember {
        derivedStateOf { listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 8 }
    }
    val scrolledPastTitle by remember {
        derivedStateOf { listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 72 }
    }

    val clipboard = LocalClipboard.current
    val hapticFeedback = LocalHapticFeedback.current
    val copyIconName: (String) -> Unit = { name ->
        hapticFeedback.performHapticFeedback(HapticFeedbackType.LongPress)
        scope.launch { clipboard.setClipEntry(textClipEntry(name)) }
        toastMessage = "已复制 \"$name\""
    }

    LaunchedEffect(toastMessage) {
        if (toastMessage != null) {
            delay(1800L)
            toastMessage = null
        }
    }

    val safeIconIndex = selectedIconIndex.coerceIn(0, (iconNames.size - 1).coerceAtLeast(0))
    val selectedSymbol = VariableSymbolCatalog.symbols.getOrNull(safeIconIndex)
    val weightFraction = remember(symbolWeight) {
        ((symbolWeight - SymbolWeights.Min) / (SymbolWeights.Max - SymbolWeights.Min)).coerceIn(0f, 1f)
    }

    val pageInsets = LocalAppPageInsets.current
    val searchResultPadding = pageBottomPadding(padding)

    GlassScene(
        modifier = Modifier.fillMaxSize().background(pageBg),
        pageContent = {
            BoxWithConstraints(
                modifier = Modifier
                    .fillMaxSize()
                    .glassAlert(
                        visible = showWeightAlert && selectedSymbol != null,
                        title = selectedSymbol?.name.orEmpty(),
                        confirmText = "关闭",
                        cancelText = "复制",
                        onConfirm = { showWeightAlert = false },
                        onCancel = {
                            selectedSymbol?.name?.let(copyIconName)
                            showWeightAlert = false
                        },
                        onDismissRequest = { showWeightAlert = false },
                    ) {
                        if (selectedSymbol != null) {
                            var dialogWeight by remember(safeIconIndex, showWeightAlert) { mutableFloatStateOf(symbolWeight) }
                            val dialogFraction = ((dialogWeight - SymbolWeights.Min) / (SymbolWeights.Max - SymbolWeights.Min)).coerceIn(0f, 1f)
                            Column(
                                modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Symbol(
                                    symbol = selectedSymbol,
                                    contentDescription = selectedSymbol.name,
                                    weight = { dialogWeight },
                                    tint = { if (selectedSymbol.defaultColor != Color.Unspecified) Color.Unspecified else ink },
                                    modifier = Modifier.size(56.dp),
                                )
                                Text(
                                    text = "字重 ${dialogWeight.roundToInt()}",
                                    fontSize = 12.sp,
                                    color = muted,
                                )
                                GlassSlider(
                                    value = dialogFraction,
                                    onValueChange = { f ->
                                        dialogWeight = SymbolWeights.Min + f * (SymbolWeights.Max - SymbolWeights.Min)
                                    },
                                )
                                Row(modifier = Modifier.fillMaxWidth()) {
                                    SymbolPresetWeights.forEach { (label, preset) ->
                                        Column(
                                            modifier = Modifier
                                                .weight(1f)
                                                .clip(IconCellShape)
                                                .clickable(
                                                    interactionSource = remember { MutableInteractionSource() },
                                                    indication = null,
                                                    onClick = { dialogWeight = preset },
                                                )
                                                .padding(vertical = 6.dp),
                                            horizontalAlignment = Alignment.CenterHorizontally,
                                            verticalArrangement = Arrangement.spacedBy(4.dp),
                                        ) {
                                            Symbol(
                                                symbol = selectedSymbol,
                                                contentDescription = "${selectedSymbol.name} ($label)",
                                                weight = preset,
                                                tint = if (selectedSymbol.defaultColor != Color.Unspecified) Color.Unspecified else ink,
                                                modifier = Modifier.size(24.dp),
                                            )
                                            Text(label, fontSize = 11.sp, color = muted, maxLines = 1)
                                        }
                                    }
                                }
                            }
                        }
                    },
            ) {
                val columns = remember(maxWidth) { ((maxWidth - 48.dp) / 80.dp).toInt().coerceIn(3, 8) }
                gridColumns.value = columns
                val sectionRows = remember(columns) { VariableSymbolCatalog.sectionRowsFor(columns) }

                LazyColumn(
                    state = listState,
                    cacheWindow = remember { LazyLayoutCacheWindow(aheadFraction = 0.5f, behindFraction = 0.25f) },
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(
                        top = padding.calculateTopPadding() + 64.dp,
                        bottom = padding.calculateBottomPadding() + 28.dp,
                        start = 16.dp,
                        end = 16.dp,
                    ),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    item(key = "large_title") {
                        Column(modifier = Modifier.padding(horizontal = 4.dp, vertical = 4.dp)) {
                            Text("图标", style = GlassType.LargeTitle, color = ink)
                            Text("共 ${iconNames.size} 个可变字重图标，长按复制名称", fontSize = 13.sp, color = muted)
                        }
                    }

                    item(key = "symbol_weight_controls") {
                        GlassFormSection(cornerRadius = 22.dp) {
                            Column(
                                modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text("可变字重", fontSize = 15.sp, fontWeight = FontWeight.Medium, color = ink)
                                    Text("${symbolWeight.roundToInt()}", fontSize = 13.sp, color = muted)
                                }
                                GlassSlider(
                                    value = weightFraction,
                                    onValueChange = { f ->
                                        symbolWeight = SymbolWeights.Min + f * (SymbolWeights.Max - SymbolWeights.Min)
                                    },
                                )
                            }
                        }
                    }

                    sectionRows.forEach { (title, rows) ->
                        item(key = "section_title_$title", contentType = "section_title") {
                            GlassSectionHeader(title)
                        }
                        item(key = "section_card_$title", contentType = "icon_section") {
                            GlassFormSection(cornerRadius = 22.dp) {
                                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                    rows.forEach { rowIndices ->
                                        Row(modifier = Modifier.fillMaxWidth()) {
                                            for (col in 0 until columns) {
                                                if (col < rowIndices.size) {
                                                    val iconIndex = rowIndices[col]
                                                    val symbol = VariableSymbolCatalog.symbols[iconIndex]
                                                    Column(
                                                        modifier = Modifier
                                                            .weight(1f)
                                                            .clip(IconCellShape)
                                                            .combinedClickable(
                                                                interactionSource = remember { MutableInteractionSource() },
                                                                indication = null,
                                                                onClick = {
                                                                    selectedIconIndex = iconIndex
                                                                    showWeightAlert = true
                                                                },
                                                                onLongClick = { copyIconName(iconNames[iconIndex]) },
                                                            )
                                                            .padding(horizontal = 4.dp, vertical = 10.dp),
                                                        horizontalAlignment = Alignment.CenterHorizontally,
                                                    ) {
                                                        Symbol(
                                                            symbol = symbol,
                                                            contentDescription = iconNames[iconIndex],
                                                            weight = { symbolWeight },
                                                            tint = {
                                                                if (symbol.defaultColor != Color.Unspecified) {
                                                                    Color.Unspecified
                                                                } else {
                                                                    ink
                                                                }
                                                            },
                                                            modifier = Modifier.size(28.dp),
                                                        )
                                                        Spacer(Modifier.height(6.dp))
                                                        Text(
                                                            text = iconNames[iconIndex],
                                                            style = GlassTheme.textStyles.footnote2,
                                                            color = muted,
                                                            textAlign = TextAlign.Center,
                                                            maxLines = 1,
                                                            overflow = TextOverflow.Ellipsis,
                                                        )
                                                    }
                                                } else {
                                                    Spacer(Modifier.weight(1f))
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        overlayContent = {
            GlassTopBar(
                title = "图标",
                modifier = Modifier.align(Alignment.TopCenter),
                blurRadius = 22f,
                showDivider = scrolled,
                titleAlpha = { if (scrolledPastTitle) 1f else 0f },
                applyDefaultInsets = false,
                contentPadding = PaddingValues(
                    start = 12.dp,
                    end = 12.dp,
                    top = padding.calculateTopPadding() + 6.dp,
                    bottom = 8.dp,
                ),
                trailing = {
                    GlassIconButton(
                        onClick = { searchExpanded = true },
                        contentDescription = "搜索图标",
                        size = GlassIconSize.TouchTarget,
                    ) {
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.Search),
                            contentDescription = null,
                            tint = ink,
                            modifier = Modifier.size(GlassIconSize.Toolbar),
                        )
                    }
                },
            )

            AnimatedVisibility(
                visible = toastMessage != null,
                enter = fadeIn() + slideInVertically { it / 2 },
                exit = fadeOut() + slideOutVertically { it / 2 },
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .padding(bottom = padding.calculateBottomPadding() + 18.dp),
            ) {
                Box(
                    modifier = Modifier
                        .clip(LiquidSquircleShape(18.dp))
                        .background(if (isDark) Color(0xE62C2C2E) else Color(0xE61C1C1E))
                        .padding(horizontal = 16.dp, vertical = 10.dp),
                ) {
                    Text(toastMessage.orEmpty(), fontSize = 13.sp, color = Color.White)
                }
            }

            val searchListState = rememberLazyListState()
            val queryState = rememberTextFieldState()
            val searchBarSpace = GlassSearchOverlayDefaults.BarHeight + GlassSearchOverlayDefaults.VerticalPadding * 2
            GlassSearchOverlay(
                onDismissRequest = { searchExpanded = false },
                expanded = searchExpanded,
                scrollMaterialThreshold = GlassSearchOverlayDefaults.VerticalPadding + 4.dp,
                label = "搜索图标",
                scrollOffset = {
                    when {
                        searchListState.layoutInfo.totalItemsCount == 0 -> 0f
                        searchListState.firstVisibleItemIndex > 0 -> Float.MAX_VALUE
                        else -> searchListState.firstVisibleItemScrollOffset.toFloat()
                    }
                },
                topInsets = pageInsets.safeInsets.only(WindowInsetsSides.Top),
                searchTopPadding = pageInsets.searchTop,
                blurEnabled = appState.enableBlur,
                horizontalInsetsModifier = Modifier.appPageHorizontalInsets(),
                searchIcon = GlassIcons.Symbol.Search.toImageVector(),
                closeIcon = GlassIcons.Symbol.Close1.toImageVector(),
                queryState = queryState,
            ) { query ->
                LaunchedEffect(query) {
                    if (searchListState.firstVisibleItemIndex != 0 || searchListState.firstVisibleItemScrollOffset != 0) {
                        searchListState.scrollToItem(0)
                    }
                }
                val filteredIndices = remember(query, iconNames) { filterIconIndices(iconNames, query) }
                val safeInsetsPadding = pageInsets.safeInsets.asPaddingValues()
                val searchContentPadding = remember(safeInsetsPadding, pageInsets, searchBarSpace, searchResultPadding) {
                    object : PaddingValues {
                        override fun calculateLeftPadding(layoutDirection: LayoutDirection) = 16.dp
                        override fun calculateRightPadding(layoutDirection: LayoutDirection) = 16.dp
                        override fun calculateTopPadding() = safeInsetsPadding.calculateTopPadding() + pageInsets.searchTop() + searchBarSpace + 8.dp
                        override fun calculateBottomPadding() = searchResultPadding.calculateBottomPadding() + 16.dp
                    }
                }
                LazyColumn(
                    state = searchListState,
                    cacheWindow = remember { LazyLayoutCacheWindow(aheadFraction = 0.5f, behindFraction = 0.25f) },
                    modifier = Modifier.fillMaxSize().appPageHorizontalInsets(),
                    contentPadding = searchContentPadding,
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    if (query.isBlank()) {
                        item(key = "suggestions") {
                            GlassFormSection(cornerRadius = 20.dp) {
                                Column {
                                    SearchSuggestions.forEachIndexed { idx, suggestion ->
                                        if (idx > 0) GlassDivider()
                                        GlassListRow(
                                            title = suggestion,
                                            showChevron = false,
                                            onClick = { queryState.setTextAndPlaceCursorAtEnd(suggestion) },
                                        )
                                    }
                                }
                            }
                        }
                    } else if (filteredIndices.isEmpty()) {
                        item(key = "empty") {
                            Text(
                                text = "无匹配图标",
                                fontSize = 14.sp,
                                color = muted,
                                textAlign = TextAlign.Center,
                                modifier = Modifier.fillMaxWidth().padding(vertical = 24.dp),
                            )
                        }
                    } else {
                        item(key = "results") {
                            GlassFormSection(cornerRadius = 20.dp) {
                                Column {
                                    filteredIndices.forEachIndexed { i, iconIndex ->
                                        if (i > 0) GlassDivider()
                                        val symbol = VariableSymbolCatalog.symbols[iconIndex]
                                        GlassListRow(
                                            title = iconNames[iconIndex],
                                            showChevron = false,
                                            leading = {
                                                Symbol(
                                                    symbol = symbol,
                                                    contentDescription = iconNames[iconIndex],
                                                    weight = symbolWeight,
                                                    tint = if (symbol.defaultColor != Color.Unspecified) Color.Unspecified else ink,
                                                    modifier = Modifier.size(22.dp),
                                                )
                                            },
                                            onClick = {
                                                searchExpanded = false
                                                val target = 2 + findIconSectionIndex(sections, iconIndex) * 2
                                                scope.launch {
                                                    delay(280L)
                                                    listState.animateScrollToItem(target)
                                                }
                                            },
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
}

private fun findIconSectionIndex(
    sections: List<IconSection>,
    targetIconIndex: Int,
): Int {
    sections.forEachIndexed { idx, section ->
        if (targetIconIndex in section.indices) return idx
    }
    return 0
}

private fun filterIconIndices(
    iconNames: List<String>,
    query: String,
): List<Int> {
    val trimmed = query.trim()
    if (trimmed.isEmpty()) return emptyList()
    val exact = mutableListOf<Int>()
    val prefix = mutableListOf<Int>()
    val word = mutableListOf<Int>()
    val sub = mutableListOf<Int>()
    for (i in iconNames.indices) {
        val name = iconNames[i]
        val matchIndex = name.indexOf(trimmed, ignoreCase = true)
        if (matchIndex < 0) continue
        when {
            name.length == trimmed.length -> exact.add(i)
            matchIndex == 0 -> prefix.add(i)
            isWordBoundaryMatch(name, trimmed, matchIndex) -> word.add(i)
            else -> sub.add(i)
        }
    }
    return exact + prefix + word + sub
}

private fun isWordBoundaryMatch(
    name: String,
    query: String,
    firstMatchIndex: Int,
): Boolean {
    var idx = firstMatchIndex
    while (idx > 0) {
        if (name[idx].isUpperCase() || !name[idx - 1].isLetterOrDigit()) return true
        idx = name.indexOf(query, startIndex = idx + 1, ignoreCase = true)
    }
    return false
}
