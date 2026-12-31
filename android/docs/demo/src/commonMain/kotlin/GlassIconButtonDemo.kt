// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassIconButton
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.More
import top.yukonga.glassui.kmp.icon.symbol.Ok
import top.yukonga.glassui.kmp.icon.symbol.Search
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme

@Composable
fun GlassIconButtonDemo() {
    val backdrop = rememberLayerBackdrop()
    var confirmedCount by remember { mutableIntStateOf(0) }

    Box(
        modifier = Modifier.fillMaxSize(),
        contentAlignment = Alignment.Center,
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .layerBackdrop(backdrop)
                .background(demoBackground()),
        )
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(24.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                GlassIconButton(
                    onClick = { confirmedCount++ },
                    backdrop = backdrop,
                    contentDescription = "Confirm",
                ) {
                    Icon(
                        imageVector = GlassIcons.Symbol.Ok.toImageVector(),
                        contentDescription = null,
                        tint = GlassTheme.colorScheme.onBackground,
                    )
                }
                GlassIconButton(
                    onClick = { confirmedCount++ },
                    backdrop = backdrop,
                    contentDescription = "More",
                ) {
                    Icon(
                        imageVector = GlassIcons.Symbol.More.toImageVector(),
                        contentDescription = null,
                        tint = GlassTheme.colorScheme.onBackground,
                    )
                }
                GlassIconButton(
                    onClick = { confirmedCount++ },
                    backdrop = backdrop,
                    contentDescription = "Search",
                ) {
                    Icon(
                        imageVector = GlassIcons.Symbol.Search.toImageVector(),
                        contentDescription = null,
                        tint = GlassTheme.colorScheme.onBackground,
                    )
                }
            }
            Text(
                text = "Confirmed: $confirmedCount",
                color = GlassTheme.colorScheme.onBackground,
            )
        }
    }
}
