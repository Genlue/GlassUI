// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Scaffold
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassBottomSheet
import top.yukonga.glassui.kmp.glass.GlassCard
import top.yukonga.glassui.kmp.glass.GlassIconButton
import top.yukonga.glassui.kmp.glass.glass
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Ok
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.preference.SwitchPreference
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme

@Composable
fun GlassBottomSheetDemo() {
    val backdrop = rememberLayerBackdrop()
    var showSheet by remember { mutableStateOf(false) }
    var notificationsEnabled by remember { mutableStateOf(true) }
    var soundEnabled by remember { mutableStateOf(false) }
    var previewsEnabled by remember { mutableStateOf(true) }

    Scaffold(
        containerColor = Color.Transparent,
    ) { _ ->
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
            Box(
                modifier = Modifier
                    .glass(backdrop = backdrop, shape = LiquidSquircleShape(24.dp))
                    .clip(CircleShape)
                    .clickable { showSheet = true },
            ) {
                Text(
                    text = "Show a GlassBottomSheet",
                    style = GlassTheme.textStyles.button,
                    color = GlassTheme.colorScheme.onBackground,
                    modifier = Modifier.padding(horizontal = 20.dp, vertical = 12.dp),
                )
            }
            GlassBottomSheet(
                show = showSheet,
                backdrop = backdrop,
                title = "Notifications",
                onDismissRequest = { showSheet = false },
                endAction = {
                    GlassIconButton(onClick = { showSheet = false }, contentDescription = "Confirm") {
                        Icon(
                            imageVector = GlassIcons.Symbol.Ok.toImageVector(),
                            contentDescription = null,
                            tint = GlassTheme.colorScheme.onBackground,
                        )
                    }
                },
            ) { innerPadding ->
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(max = 260.dp)
                        .verticalScroll(rememberScrollState())
                        .padding(innerPadding)
                        .padding(bottom = 24.dp),
                ) {
                    GlassCard(modifier = Modifier.fillMaxWidth()) {
                        SwitchPreference(
                            title = "Allow notifications",
                            checked = notificationsEnabled,
                            onCheckedChange = { notificationsEnabled = it },
                        )
                        SwitchPreference(
                            title = "Play sound",
                            checked = soundEnabled,
                            onCheckedChange = { soundEnabled = it },
                        )
                        SwitchPreference(
                            title = "Show previews",
                            checked = previewsEnabled,
                            onCheckedChange = { previewsEnabled = it },
                        )
                    }
                }
            }
        }
    }
}
