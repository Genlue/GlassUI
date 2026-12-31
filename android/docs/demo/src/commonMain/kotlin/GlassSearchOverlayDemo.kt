// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.GlassScrollBehavior
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Scaffold
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassIconButton
import top.yukonga.glassui.kmp.glass.GlassSearchOverlay
import top.yukonga.glassui.kmp.glass.GlassSearchOverlayDefaults
import top.yukonga.glassui.kmp.glass.GlassTopAppBar
import top.yukonga.glassui.kmp.glass.glassSearchBarTransition
import top.yukonga.glassui.kmp.glass.rememberGlassSearchBarAlpha
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Close1
import top.yukonga.glassui.kmp.icon.symbol.Search
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme

@Composable
fun GlassSearchOverlayDemo() {
    val backdrop = rememberLayerBackdrop()
    val scrollBehavior = GlassScrollBehavior()
    val pageListState = rememberLazyListState()
    val searchListState = rememberLazyListState()
    var expanded by remember { mutableStateOf(false) }
    val queryState = rememberTextFieldState()
    val suggestions = remember { listOf("Camera", "Settings", "Alarm") }
    val searchBarAlpha = rememberGlassSearchBarAlpha(expanded)
    val topInset = 36.dp
    val topInsets = remember(topInset) { WindowInsets(top = topInset) }
    val searchResultTopPadding = 12.dp
    val searchBarPadding = GlassSearchOverlayDefaults.VerticalPadding
    val sampleItems = remember {
        listOf(
            "AccessControl",
            "Add",
            "AddBookmark",
            "AddCircle",
            "AddFolder",
            "Address",
            "Alarm",
            "Audio",
            "Back",
            "Backup",
            "Calendar",
            "Camera",
            "Contacts",
            "Settings",
        )
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(demoBackground()),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            Modifier
                .padding(16.dp)
                .widthIn(max = 600.dp)
                .fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(16.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Card(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(400.dp),
            ) {
                Box(modifier = Modifier.fillMaxSize()) {
                    Scaffold(
                        modifier = Modifier
                            .fillMaxSize()
                            .graphicsLayer { alpha = searchBarAlpha.value },
                        containerColor = GlassTheme.colorScheme.surface,
                        contentWindowInsets = WindowInsets(0, 0, 0, 0),
                        topBar = {
                            GlassTopAppBar(
                                title = "GlassSearchOverlay",
                                contentModifier = Modifier
                                    .glassSearchBarTransition(expanded) { 1f }
                                    .windowInsetsPadding(topInsets),
                                defaultWindowInsetsPadding = false,
                                isContentScrolled = pageListState.canScrollBackward,
                                backdrop = backdrop,
                                scrollBehavior = scrollBehavior,
                                progressiveBlur = true,
                                actions = {
                                    GlassIconButton(
                                        onClick = { expanded = true },
                                        contentDescription = "Search",
                                    ) {
                                        Icon(
                                            imageVector = GlassIcons.Symbol.Search.toImageVector(),
                                            contentDescription = null,
                                            modifier = Modifier.size(28.dp),
                                            tint = GlassTheme.colorScheme.onSurface,
                                        )
                                    }
                                },
                            )
                        },
                    ) { paddingValues ->
                        Box(
                            modifier = Modifier
                                .fillMaxSize()
                                .layerBackdrop(backdrop)
                                .background(GlassTheme.colorScheme.surface),
                        ) {
                            LazyColumn(
                                state = pageListState,
                                modifier = Modifier
                                    .fillMaxSize()
                                    .nestedScroll(scrollBehavior.nestedScrollConnection),
                                contentPadding = PaddingValues(
                                    start = 16.dp,
                                    top = paddingValues.calculateTopPadding() + 12.dp,
                                    end = 16.dp,
                                    bottom = 16.dp,
                                ),
                                verticalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                items(sampleItems) { item ->
                                    Card(modifier = Modifier.fillMaxWidth()) {
                                        Text(
                                            text = item,
                                            modifier = Modifier.padding(16.dp),
                                            color = GlassTheme.colorScheme.onSurface,
                                        )
                                    }
                                }
                            }
                        }
                    }

                    GlassSearchOverlay(
                        expanded = expanded,
                        onDismissRequest = { expanded = false },
                        scrollMaterialThreshold = searchBarPadding + searchResultTopPadding,
                        label = "Search items",
                        topInsets = topInsets,
                        searchIcon = GlassIcons.Symbol.Search.toImageVector(),
                        closeIcon = GlassIcons.Symbol.Close1.toImageVector(),
                        scrollOffset = {
                            when {
                                searchListState.layoutInfo.totalItemsCount == 0 -> 0f
                                searchListState.firstVisibleItemIndex > 0 -> Float.MAX_VALUE
                                else -> searchListState.firstVisibleItemScrollOffset.toFloat()
                            }
                        },
                        queryState = queryState,
                    ) { query ->
                        val filtered = remember(query) {
                            if (query.isBlank()) emptyList() else sampleItems.filter { it.contains(query, ignoreCase = true) }
                        }
                        val searchContentTop = topInset + GlassSearchOverlayDefaults.BarHeight + searchBarPadding * 2 + searchResultTopPadding
                        LazyColumn(
                            state = searchListState,
                            modifier = Modifier.fillMaxSize(),
                            contentPadding = PaddingValues(
                                start = 16.dp,
                                top = searchContentTop,
                                end = 16.dp,
                                bottom = 16.dp,
                            ),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            if (query.isBlank()) {
                                // The hoisted state lets a suggestion fill the input.
                                items(suggestions) { suggestion ->
                                    Card(
                                        modifier = Modifier.fillMaxWidth(),
                                        onClick = { queryState.setTextAndPlaceCursorAtEnd(suggestion) },
                                    ) {
                                        Text(
                                            text = suggestion,
                                            modifier = Modifier.padding(16.dp),
                                            color = GlassTheme.colorScheme.onSurfaceVariantSummary,
                                        )
                                    }
                                }
                            }
                            items(filtered) { item ->
                                Card(modifier = Modifier.fillMaxWidth()) {
                                    Text(
                                        text = item,
                                        modifier = Modifier.padding(16.dp),
                                        color = GlassTheme.colorScheme.onSurface,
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
