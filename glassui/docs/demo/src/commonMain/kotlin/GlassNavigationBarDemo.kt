// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Badge
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Scaffold
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassIconButton
import top.yukonga.glassui.kmp.glass.GlassNavigationBar
import top.yukonga.glassui.kmp.glass.GlassNavigationItem
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Contacts
import top.yukonga.glassui.kmp.icon.symbol.Search
import top.yukonga.glassui.kmp.icon.symbol.Settings
import top.yukonga.glassui.kmp.icon.symbol.VerticalSplit
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme

@Composable
fun GlassNavigationBarDemo() {
    val backdrop = rememberLayerBackdrop()
    val items = remember {
        listOf(
            GlassNavigationItem(GlassIcons.Symbol.VerticalSplit.toImageVector(), "Home", "Home"),
            GlassNavigationItem(GlassIcons.Symbol.Contacts.toImageVector(), "Contacts", "Contacts", badge = { Badge { Text("8") } }),
            GlassNavigationItem(GlassIcons.Symbol.Settings.toImageVector(), "Settings", "Settings", badge = { Badge() }),
        )
    }
    val descriptions = remember {
        listOf("Your latest updates", "Your favorite people", "Your personal preferences")
    }
    var selectedIndex by remember { mutableIntStateOf(0) }
    var searchCount by remember { mutableIntStateOf(0) }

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
                    .height(360.dp),
            ) {
                Scaffold(
                    bottomBar = {
                        GlassNavigationBar(
                            items = items,
                            selectedIndex = selectedIndex,
                            onSelect = { selectedIndex = it },
                            backdrop = backdrop,
                            defaultWindowInsetsPadding = false,
                            modifier = Modifier
                                .padding(16.dp)
                                .fillMaxWidth(),
                            trailingAction = if (selectedIndex != 2) {
                                {
                                    GlassIconButton(
                                        onClick = { searchCount++ },
                                        backdrop = backdrop,
                                        contentDescription = "Search current page",
                                    ) {
                                        Icon(
                                            imageVector = GlassIcons.Symbol.Search.toImageVector(),
                                            contentDescription = null,
                                            tint = GlassTheme.colorScheme.onBackground,
                                        )
                                    }
                                }
                            } else {
                                null
                            },
                        )
                    },
                ) { paddingValues ->
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .layerBackdrop(backdrop)
                            .background(GlassTheme.colorScheme.surface),
                        contentAlignment = Alignment.Center,
                    ) {
                        Column(
                            modifier = Modifier.padding(16.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            Text(
                                text = "Current: ${items[selectedIndex].label}",
                                style = GlassTheme.textStyles.title2,
                                color = GlassTheme.colorScheme.onBackground,
                            )
                            Text(descriptions[selectedIndex], color = GlassTheme.colorScheme.onBackground)
                            Text("Search pressed: $searchCount", color = GlassTheme.colorScheme.onBackground)
                        }
                    }
                }
            }
        }
    }
}
