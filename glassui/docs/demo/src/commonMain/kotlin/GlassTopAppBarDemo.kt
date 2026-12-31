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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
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
import top.yukonga.glassui.kmp.glass.GlassTopAppBar
import top.yukonga.glassui.kmp.glass.GlassTopAppBarDefaults
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.ChevronBackward
import top.yukonga.glassui.kmp.icon.symbol.More
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme

@Composable
fun GlassTopAppBarDemo() {
    val backdrop = rememberLayerBackdrop()
    val scrollBehavior = GlassScrollBehavior()
    val listState = rememberLazyListState()
    var showAlbums by remember { mutableStateOf(false) }
    var moreCount by remember { mutableIntStateOf(0) }
    val pageTitle = if (showAlbums) "Albums" else "Library"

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
                Scaffold(
                    containerColor = GlassTheme.colorScheme.surface,
                    contentWindowInsets = WindowInsets(0, 0, 0, 0),
                    topBar = {
                        GlassTopAppBar(
                            title = pageTitle,
                            largeTitle = "Your $pageTitle",
                            subtitle = "More pressed: $moreCount",
                            backdrop = backdrop,
                            isContentScrolled = listState.canScrollBackward,
                            scrollBehavior = scrollBehavior,
                            bandBrush = GlassTopAppBarDefaults.bandBrush(GlassTheme.colorScheme.surface),
                            navigationIcon = {
                                GlassIconButton(onClick = { showAlbums = !showAlbums }, contentDescription = "Switch library view") {
                                    Icon(
                                        imageVector = GlassIcons.Symbol.ChevronBackward.toImageVector(),
                                        contentDescription = null,
                                        tint = GlassTheme.colorScheme.onSurface,
                                    )
                                }
                            },
                            actions = {
                                GlassIconButton(onClick = { moreCount++ }, contentDescription = "More actions") {
                                    Icon(
                                        imageVector = GlassIcons.Symbol.More.toImageVector(),
                                        contentDescription = null,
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
                            modifier = Modifier.fillMaxSize().nestedScroll(scrollBehavior.nestedScrollConnection),
                            state = listState,
                            contentPadding = PaddingValues(
                                start = 16.dp,
                                top = paddingValues.calculateTopPadding() + 12.dp,
                                end = 16.dp,
                                bottom = 16.dp,
                            ),
                            verticalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            item {
                                Text(
                                    text = "Scroll to collapse the title. Use the arrows to switch views.",
                                    color = GlassTheme.colorScheme.onSurface,
                                )
                            }
                            items(20) { index ->
                                Card(modifier = Modifier.fillMaxWidth()) {
                                    Column(
                                        modifier = Modifier.padding(20.dp),
                                        verticalArrangement = Arrangement.spacedBy(8.dp),
                                    ) {
                                        Text(
                                            text = "$pageTitle item ${index + 1}",
                                            style = GlassTheme.textStyles.title3,
                                        )
                                        Text(
                                            text = if (showAlbums) "A collection of favorite moments" else "Photos from your recent days",
                                            color = GlassTheme.colorScheme.onSurfaceVariantSummary,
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
}
