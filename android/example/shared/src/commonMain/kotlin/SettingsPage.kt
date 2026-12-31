// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import component.AccentColorPreferenceRow
import misc.VersionInfo
import navigation.Route
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassDivider
import top.yukonga.glassui.kmp.glass.GlassFormSection
import top.yukonga.glassui.kmp.glass.GlassListRow
import top.yukonga.glassui.kmp.glass.GlassScene
import top.yukonga.glassui.kmp.glass.GlassSectionHeader
import top.yukonga.glassui.kmp.glass.GlassToggle
import top.yukonga.glassui.kmp.glass.GlassTopBlurBar
import top.yukonga.glassui.kmp.glass.isGlassDarkTheme
import top.yukonga.glassui.kmp.material.LiquidGlassTokens

@Composable
fun SettingsPage(padding: PaddingValues) {
    val isDark = isGlassDarkTheme()
    val pageBg = LiquidGlassTokens.pageBackground(isDark)
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)

    val appState = LocalAppState.current
    val isWideScreen = LocalIsWideScreen.current
    val updateAppState = LocalUpdateAppState.current
    val navigator = LocalNavigator.current

    val backdrop = rememberLayerBackdrop()
    val listState = rememberLazyListState()
    val scrolled by remember {
        derivedStateOf { listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 8 }
    }
    val scrolledPastTitle by remember {
        derivedStateOf { listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 72 }
    }

    GlassScene(
        backdrop = backdrop,
        modifier = Modifier.fillMaxSize().background(pageBg),
        pageContent = {
            LazyColumn(
                state = listState,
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
                        Text("设置", fontSize = 32.sp, fontWeight = FontWeight.Bold, color = ink)
                        Text("v${VersionInfo.VERSION_NAME} (${VersionInfo.VERSION_CODE})", fontSize = 13.sp, color = muted)
                    }
                }

                item(key = "settings_ui") {
                    GlassFormSection(cornerRadius = 22.dp) {
                        Column {
                            SettingsToggleRow(
                                title = "显示帧率监视器",
                                checked = appState.showFPSMonitor,
                                onCheckedChange = { updateAppState { s -> s.copy(showFPSMonitor = it) } },
                                ink = ink,
                            )
                            GlassDivider()
                            GlassListRow(
                                title = "主题设置",
                                onClick = { navigator.push(Route.ThemeSettings) },
                            )
                            GlassDivider()
                            AccentColorPreferenceRow(
                                selectedIndex = appState.seedIndex,
                                onSelectedIndexChange = { updateAppState { s -> s.copy(seedIndex = it) } },
                            )
                        }
                    }
                }

                item(key = "layout_title") { GlassSectionHeader("布局") }
                item(key = "settings_layout") {
                    GlassFormSection(cornerRadius = 22.dp) {
                        Column {
                            SettingsToggleRow(
                                title = "显示顶栏",
                                checked = appState.showTopAppBar,
                                onCheckedChange = { updateAppState { s -> s.copy(showTopAppBar = it) } },
                                ink = ink,
                            )
                            GlassDivider()
                            SettingsToggleRow(
                                title = if (isWideScreen) "显示侧边栏" else "显示底部导航栏",
                                checked = appState.showNavigationBar,
                                onCheckedChange = { updateAppState { s -> s.copy(showNavigationBar = it) } },
                                ink = ink,
                            )
                            if (appState.showNavigationBar) {
                                GlassDivider()
                                SettingsToggleRow(
                                    title = "显示导航角标",
                                    checked = appState.showNavigationBarBadge,
                                    onCheckedChange = { updateAppState { s -> s.copy(showNavigationBarBadge = it) } },
                                    ink = ink,
                                )
                            }
                        }
                    }
                }

                item(key = "other_title") { GlassSectionHeader("其他") }
                item(key = "settings_about") {
                    GlassFormSection(cornerRadius = 22.dp) {
                        GlassListRow(
                            title = "关于",
                            subtitle = "关于此示例应用",
                            onClick = { navigator.push(Route.About) },
                        )
                    }
                }
            }
        },
        overlayContent = {
            GlassTopBlurBar(
                backdrop = backdrop,
                modifier = Modifier.align(Alignment.TopCenter),
                blurRadius = 22f,
                showDivider = scrolled,
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = padding.calculateTopPadding() + 14.dp, bottom = 14.dp, start = 20.dp, end = 20.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = if (scrolledPastTitle) "设置" else "",
                        fontSize = 17.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = ink,
                    )
                }
            }
        },
    )
}

@Composable
private fun SettingsToggleRow(
    title: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    ink: androidx.compose.ui.graphics.Color,
) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(title, fontSize = 15.sp, color = ink)
        GlassToggle(checked = checked, onCheckedChange = onCheckedChange)
    }
}
