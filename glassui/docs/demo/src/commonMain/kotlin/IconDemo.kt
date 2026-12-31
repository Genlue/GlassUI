// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Contacts
import top.yukonga.glassui.kmp.icon.symbol.Edit
import top.yukonga.glassui.kmp.icon.symbol.Rename
import top.yukonga.glassui.kmp.icon.symbol.Settings
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.theme.GlassTheme

@Composable
fun IconDemo() {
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
                insideMargin = PaddingValues(16.dp),
            ) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(32.dp),
                ) {
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.Contacts),
                        contentDescription = "Personal",
                        tint = GlassTheme.colorScheme.onBackground,
                    )
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.Settings),
                        contentDescription = "Settings",
                        tint = GlassTheme.colorScheme.onBackground,
                    )
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.Edit),
                        contentDescription = "Blue Edit",
                        tint = Color.Blue,
                    )
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.Rename),
                        contentDescription = "Green Rename",
                        tint = Color.Green,
                    )
                }
            }
        }
    }
}
