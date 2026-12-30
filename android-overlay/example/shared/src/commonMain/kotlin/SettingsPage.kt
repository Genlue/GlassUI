// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@file:OptIn(ExperimentalScrollBarApi::class)

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import component.CardItem
import component.groupedCardItems
import misc.VersionInfo
import navigation.Route
import top.yukonga.miuix.kmp.basic.CardDefaults
import top.yukonga.miuix.kmp.basic.MiuixScrollBehavior
import top.yukonga.miuix.kmp.basic.Scaffold
import top.yukonga.miuix.kmp.basic.ScrollBehavior
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.basic.VerticalScrollBar
import top.yukonga.miuix.kmp.basic.rememberScrollBarAdapter
import top.yukonga.miuix.kmp.blur.LayerBackdrop
import top.yukonga.miuix.kmp.blur.layerBackdrop
import top.yukonga.miuix.kmp.glass.GlassDropdownField
import top.yukonga.miuix.kmp.interfaces.ExperimentalScrollBarApi
import top.yukonga.miuix.kmp.nav.transition.NavTransitionCorners
import top.yukonga.miuix.kmp.nav.transition.navTransitionSource
import top.yukonga.miuix.kmp.preference.ArrowPreference
import top.yukonga.miuix.kmp.preference.SwitchPreference
import top.yukonga.miuix.kmp.theme.MiuixTheme
import utils.AdaptiveTopAppBar
import utils.BlurredBar
import utils.pageContentPadding
import utils.pageScrollModifiers
import utils.rememberBlurBackdrop

private val NavigationBarDisplayModeOptions = listOf("图标和文字", "仅图标", "仅选中显示文字")
private val SidebarStyleOptions = listOf("原版", "玻璃")
private val FloatingNavigationBarStyleOptions = listOf("原版", "玻璃")
private val FloatingNavigationBarPositionOptions = listOf("居中", "靠左", "靠右")
private val FloatingToolbarPositionOptions =
    listOf("左上", "左中", "左下", "右上", "右中", "右下", "顶部居中", "底部居中")
private val FloatingToolbarOrientationOptions = listOf("水平", "垂直")
private val FabPositionOptions = listOf("左侧", "居中", "右侧", "右下叠加")
private val TopAppBarStyleOptions = listOf("原版", "玻璃")

@Composable
fun SettingsPage(
    padding: PaddingValues,
) {
    val appState = LocalAppState.current
    val isWideScreen = LocalIsWideScreen.current
    val backdrop = rememberBlurBackdrop()
    val blurActive = backdrop != null
    val barColor = if (blurActive) Color.Transparent else MiuixTheme.colorScheme.surface
    val topAppBarScrollBehavior = MiuixScrollBehavior()

    Scaffold(
        topBar = {
            BlurredBar(backdrop, blurActive) {
                AdaptiveTopAppBar(
                    title = "设置",
                    showTopAppBar = appState.showTopAppBar,
                    isWideScreen = isWideScreen,
                    scrollBehavior = topAppBarScrollBehavior,
                    color = barColor,
                    subtitle = "v${VersionInfo.VERSION_NAME} (${VersionInfo.VERSION_CODE})",
                )
            }
        },
    ) { innerPadding ->
        SettingsContent(
            contentPadding = pageContentPadding(innerPadding, padding),
            topAppBarScrollBehavior = topAppBarScrollBehavior,
            backdrop = backdrop,
        )
    }
}

@Composable
private fun SettingsContent(
    contentPadding: PaddingValues,
    topAppBarScrollBehavior: ScrollBehavior,
    backdrop: LayerBackdrop?,
) {
    val appState = LocalAppState.current
    val isWideScreen = LocalIsWideScreen.current
    val updateAppState = LocalUpdateAppState.current
    val navigator = LocalNavigator.current
    val lazyListState = rememberLazyListState()
    Box(modifier = if (backdrop != null) Modifier.layerBackdrop(backdrop) else Modifier) {
        LazyColumn(
            state = lazyListState,
            modifier = Modifier.pageScrollModifiers(
                appState.enableScrollEndHaptic,
                appState.showTopAppBar,
                topAppBarScrollBehavior,
            ),
            overscrollEffect = null,
            contentPadding = contentPadding,
        ) {
            groupedCardItems(
                keyPrefix = "settingsUi",
                outerTopPadding = 12.dp,
                outerBottomPadding = 12.dp,
                items = buildList {
                    add(
                        CardItem("fpsMonitor") {
                            SwitchPreference(
                                title = "显示帧率监视器",
                                checked = appState.showFPSMonitor,
                                onCheckedChange = { updateAppState { state -> state.copy(showFPSMonitor = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("themeSettings") {
                            ArrowPreference(
                                title = "主题设置",
                                modifier = Modifier.navTransitionSource(
                                    Route.ThemeSettings,
                                    containerColor = MiuixTheme.colorScheme.surfaceContainer,
                                    corners = NavTransitionCorners(0.dp, 0.dp, 0.dp, 0.dp),
                                    sourceKey = "themeSettings",
                                ),
                                onClick = { navigator.push(Route.ThemeSettings) },
                            )
                        },
                    )
                    add(
                        CardItem("accentColorQuick") {
                            component.AccentColorPreferenceRow(
                                selectedIndex = appState.seedIndex,
                                onSelectedIndexChange = { updateAppState { state -> state.copy(seedIndex = it) } },
                            )
                        },
                    )
                },
            )
            item(key = "settingsLayoutTitle") { SmallTitle("布局") }
            groupedCardItems(
                keyPrefix = "settingsLayout",
                outerTopPadding = 0.dp,
                outerBottomPadding = 12.dp,
                items = buildList {
                    val showNavigationBarOptions = appState.showNavigationBar && !isWideScreen
                    val showFloatingNavigationBarOptions = showNavigationBarOptions && appState.useFloatingNavigationBar
                    add(
                        CardItem("showTopAppBar") {
                            SwitchPreference(
                                title = "显示顶栏",
                                checked = appState.showTopAppBar,
                                onCheckedChange = { updateAppState { state -> state.copy(showTopAppBar = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("showNavigationBar") {
                            SwitchPreference(
                                title = if (isWideScreen) "显示侧边栏" else "显示底部导航栏",
                                checked = appState.showNavigationBar,
                                onCheckedChange = { updateAppState { state -> state.copy(showNavigationBar = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("sidebarStyle", visible = appState.showNavigationBar && isWideScreen) {
                            GlassDropdownField(
                                backdrop = backdrop,
                                title = "侧边栏样式",
                                items = SidebarStyleOptions,
                                selectedIndex = appState.navigationRailStyle,
                                onSelectedIndexChange = { updateAppState { state -> state.copy(navigationRailStyle = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("navigationBadge", visible = appState.showNavigationBar) {
                            SwitchPreference(
                                title = "显示导航角标",
                                checked = appState.showNavigationBarBadge,
                                onCheckedChange = { updateAppState { state -> state.copy(showNavigationBarBadge = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("navigationBarMode", visible = showNavigationBarOptions && !appState.useFloatingNavigationBar) {
                            GlassDropdownField(
                                backdrop = backdrop,
                                title = "导航栏显示模式",
                                items = NavigationBarDisplayModeOptions,
                                selectedIndex = appState.navigationBarMode,
                                onSelectedIndexChange = { updateAppState { state -> state.copy(navigationBarMode = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("useFloatingNavigationBar", visible = showNavigationBarOptions) {
                            SwitchPreference(
                                title = "使用悬浮导航栏",
                                checked = appState.useFloatingNavigationBar,
                                onCheckedChange = { updateAppState { state -> state.copy(useFloatingNavigationBar = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("floatingNavigationBarStyle", visible = showFloatingNavigationBarOptions) {
                            GlassDropdownField(
                                backdrop = backdrop,
                                title = "悬浮导航栏样式",
                                items = FloatingNavigationBarStyleOptions,
                                selectedIndex = appState.floatingNavigationBarStyle,
                                onSelectedIndexChange = {
                                    updateAppState { state -> state.copy(floatingNavigationBarStyle = it) }
                                },
                            )
                        },
                    )
                    add(
                        CardItem("floatingNavigationBarPosition", visible = showFloatingNavigationBarOptions && appState.floatingNavigationBarStyle == 0) {
                            GlassDropdownField(
                                backdrop = backdrop,
                                title = "悬浮导航栏位置",
                                items = FloatingNavigationBarPositionOptions,
                                selectedIndex = appState.floatingNavigationBarPosition,
                                onSelectedIndexChange = {
                                    updateAppState { state -> state.copy(floatingNavigationBarPosition = it) }
                                },
                            )
                        },
                    )
                    add(
                        CardItem("showFloatingToolbar") {
                            SwitchPreference(
                                title = "显示悬浮工具栏",
                                checked = appState.showFloatingToolbar,
                                onCheckedChange = { updateAppState { state -> state.copy(showFloatingToolbar = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("floatingToolbarPosition", visible = appState.showFloatingToolbar) {
                            GlassDropdownField(
                                backdrop = backdrop,
                                title = "悬浮工具栏位置",
                                items = FloatingToolbarPositionOptions,
                                selectedIndex = appState.floatingToolbarPosition,
                                onSelectedIndexChange = { updateAppState { state -> state.copy(floatingToolbarPosition = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("floatingToolbarOrientation", visible = appState.showFloatingToolbar) {
                            GlassDropdownField(
                                backdrop = backdrop,
                                title = "悬浮工具栏方向",
                                items = FloatingToolbarOrientationOptions,
                                selectedIndex = appState.floatingToolbarOrientation,
                                onSelectedIndexChange = { updateAppState { state -> state.copy(floatingToolbarOrientation = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("floatingToolbarStyle", visible = appState.showFloatingToolbar) {
                            GlassDropdownField(
                                backdrop = backdrop,
                                title = "悬浮工具栏样式",
                                items = TopAppBarStyleOptions,
                                selectedIndex = appState.floatingToolbarStyle,
                                onSelectedIndexChange = { updateAppState { state -> state.copy(floatingToolbarStyle = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("showFloatingActionButton") {
                            SwitchPreference(
                                title = "显示悬浮操作按钮",
                                checked = appState.showFloatingActionButton,
                                onCheckedChange = { updateAppState { state -> state.copy(showFloatingActionButton = it) } },
                            )
                        },
                    )
                    add(
                        CardItem("floatingActionButtonPosition", visible = appState.showFloatingActionButton) {
                            GlassDropdownField(
                                backdrop = backdrop,
                                title = "悬浮操作按钮位置",
                                items = FabPositionOptions,
                                selectedIndex = appState.floatingActionButtonPosition,
                                onSelectedIndexChange = {
                                    updateAppState { state -> state.copy(floatingActionButtonPosition = it) }
                                },
                            )
                        },
                    )
                    add(
                        CardItem("floatingActionButtonStyle", visible = appState.showFloatingActionButton) {
                            GlassDropdownField(
                                backdrop = backdrop,
                                title = "悬浮操作按钮样式",
                                items = TopAppBarStyleOptions,
                                selectedIndex = appState.floatingActionButtonStyle,
                                onSelectedIndexChange = { updateAppState { state -> state.copy(floatingActionButtonStyle = it) } },
                            )
                        },
                    )
                },
            )
            item(key = "settingsAboutTitle") { SmallTitle("其他") }
            groupedCardItems(
                keyPrefix = "settingsAbout",
                animateItems = false,
                outerTopPadding = 0.dp,
                outerBottomPadding = 0.dp,
                items = listOf(
                    CardItem("about") {
                        ArrowPreference(
                            title = "关于",
                            summary = "关于此示例应用",
                            modifier = Modifier.navTransitionSource(Route.About, containerColor = MiuixTheme.colorScheme.surfaceContainer, sourceKey = "about"),
                            onClick = { navigator.push(Route.About) },
                        )
                    },
                ),
            )
            item(key = "settingsBottomSpacer") { Spacer(modifier = Modifier.height(12.dp)) }
        }
        VerticalScrollBar(
            adapter = rememberScrollBarAdapter(lazyListState),
            modifier = Modifier.align(Alignment.CenterEnd).fillMaxHeight(),
            trackPadding = contentPadding,
            topAppBarScrollBehavior = topAppBarScrollBehavior.takeIf { appState.showTopAppBar },
        )
    }
}
