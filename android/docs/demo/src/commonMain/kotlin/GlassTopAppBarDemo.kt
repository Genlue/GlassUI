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
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.Scaffold
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassIconButton
import top.yukonga.glassui.kmp.glass.GlassIconSize
import top.yukonga.glassui.kmp.glass.GlassSymbols
import top.yukonga.glassui.kmp.glass.GlassTopBar
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * SwiftUI 27 top bar demo: a large bold title **centered** in the glass bar between symmetric
 * leading / trailing icon slots, with solid cards underneath.
 */
@Composable
fun GlassTopAppBarDemo() {
    val backdrop = rememberLayerBackdrop()
    val listState = rememberLazyListState()
    var showAlbums by remember { mutableStateOf(false) }
    var moreCount by remember { mutableIntStateOf(0) }
    val pageTitle = if (showAlbums) "Albums" else "Library"
    val isDark = GlassTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)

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
                        GlassTopBar(
                            title = pageTitle,
                            backdrop = backdrop,
                            showDivider = listState.canScrollBackward,
                            titleColor = ink,
                            titleAlpha = { 1f },
                            applyDefaultInsets = false,
                            contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp),
                            // Leading slot = navigation chrome: a back button on secondary pages,
                            // never a theme switch (theme mode lives in the Settings page content).
                            onBack = { showAlbums = !showAlbums },
                            trailing = {
                                GlassIconButton(
                                    onClick = { moreCount++ },
                                    backdrop = backdrop,
                                    contentDescription = "More actions",
                                    size = GlassIconSize.TouchTarget,
                                ) {
                                    GlassSymbols.More(color = ink, size = GlassIconSize.Toolbar)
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
                            modifier = Modifier.fillMaxSize(),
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
                                    text = "Centered bold title · More pressed: $moreCount",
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
                                            style = GlassTheme.textStyles.title4,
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
