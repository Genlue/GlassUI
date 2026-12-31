// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@file:OptIn(ExperimentalScrollBarApi::class)

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.computedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.dp
import component.CardItem
import component.badgeSection
import component.basicComponentSection
import component.breadcrumbBarSection
import component.buttonSection
import component.cardSection
import component.checkboxSection
import component.groupedCardItems
import component.otherPageSection
import component.progressIndicatorSection
import component.searchBarSection
import component.switchSection
import component.tabRowSection
import component.textFieldSection
import component.tooltipSection
import navigation.ComponentDemo
import navigation.ComponentDemoGroup
import navigation.Route
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.CardDefaults
import top.yukonga.glassui.kmp.basic.GlassScrollBehavior
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.IconButton
import top.yukonga.glassui.kmp.basic.Scaffold
import top.yukonga.glassui.kmp.basic.SmallTitle
import top.yukonga.glassui.kmp.basic.TooltipBox
import top.yukonga.glassui.kmp.basic.VerticalScrollBar
import top.yukonga.glassui.kmp.basic.rememberScrollBarAdapter
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.glass.GlassIconButton
import top.yukonga.glassui.kmp.glass.GlassIconMenu
import top.yukonga.glassui.kmp.glass.GlassMenuItem
import top.yukonga.glassui.kmp.glass.GlassMenuSection
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.More
import top.yukonga.glassui.kmp.icon.symbol.Tune
import top.yukonga.glassui.kmp.interfaces.ExperimentalScrollBarApi
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.nav.transition.NavTransitionCorners
import top.yukonga.glassui.kmp.nav.transition.navTransitionSource
import top.yukonga.glassui.kmp.preference.ArrowPreference
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme
import utils.AdaptiveTopAppBar
import utils.BlurredBar
import utils.TopLayer
import utils.pageContentPadding
import utils.pageScrollModifiers
import utils.rememberBlurBackdrop

private val DemoGroups by lazy { ComponentDemo.entries.groupBy { it.group } }

@Composable
fun MainPage(
    padding: PaddingValues,
) {
    val appState = LocalAppState.current
    val isWideScreen = LocalIsWideScreen.current
    val navigator = LocalNavigator.current
    val runtimeShaderSupported = isRuntimeShaderSupported()
    val menuState = rememberMainPageMenuState()
    val backdrop = rememberBlurBackdrop()
    val pageBackdrop = rememberBlurBackdrop()
    val blurActive = backdrop != null
    val barColor = if (blurActive) Color.Transparent else GlassTheme.colorScheme.surface

    val topAppBarScrollBehavior = GlassScrollBehavior()
    val lazyListState = rememberLazyListState()
    val contentUnderTopBar by remember(lazyListState) {
        computedStateOf { lazyListState.canScrollBackward }
    }
    Box(Modifier.fillMaxSize()) {
        Scaffold(
            modifier = if (pageBackdrop != null) Modifier.layerBackdrop(pageBackdrop) else Modifier,
            topBar = {
                BlurredBar(backdrop, blurActive) {
                    AdaptiveTopAppBar(
                        title = "首页",
                        showTopAppBar = appState.showTopAppBar,
                        isWideScreen = isWideScreen,
                        scrollBehavior = topAppBarScrollBehavior,
                        isContentScrolled = contentUnderTopBar,
                        color = barColor,
                        actions = {
                            MainPageTopBarActions(
                                menuState = menuState,
                                pageBackdrop = pageBackdrop,
                            )
                        },
                    )
                }
            },
        ) { innerPadding ->
            val contentPadding = pageContentPadding(innerPadding, padding)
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
                    DemoGroups.forEach { (group, demos) ->
                        if (!group.requiresRuntimeShader || runtimeShaderSupported) {
                            if (group != ComponentDemoGroup.Ui) {
                                item(key = group.title, contentType = "section_title") {
                                    SmallTitle(text = group.title)
                                }
                            }
                            if (group == ComponentDemoGroup.Ui) {
                                searchBarSection()
                                basicComponentSection()
                                switchSection()
                                checkboxSection()
                                buttonSection()
                                tabRowSection()
                                breadcrumbBarSection()
                                textFieldSection()
                                progressIndicatorSection()
                                cardSection(backdrop = pageBackdrop)
                                tooltipSection()
                                badgeSection()
                            }
                            groupedCardItems(
                                keyPrefix = "${group.title}-pages",
                                outerTopPadding = 0.dp,
                                outerBottomPadding = 12.dp,
                                items = buildList {
                                    if (group == ComponentDemoGroup.Ui) {
                                        add(
                                            CardItem("PullToRefresh") {
                                                ArrowPreference(
                                                    title = "下拉刷新",
                                                    modifier = Modifier.navTransitionSource(
                                                        Route.PullToRefresh,
                                                        containerColor = GlassTheme.colorScheme.surfaceContainer,
                                                        corners = NavTransitionCorners(CardDefaults.CornerRadius, CardDefaults.CornerRadius, 0.dp, 0.dp),
                                                        sourceKey = "pullToRefresh",
                                                    ),
                                                    onClick = { navigator.push(Route.PullToRefresh) },
                                                )
                                            },
                                        )
                                    }
                                    demos.forEachIndexed { index, demo ->
                                        val top = if (index == 0 && group != ComponentDemoGroup.Ui) CardDefaults.CornerRadius else 0.dp
                                        val bottom = if (index == demos.lastIndex) CardDefaults.CornerRadius else 0.dp
                                        add(
                                            CardItem(demo.name) {
                                                val destination = Route.Component(demo)
                                                ArrowPreference(
                                                    title = demo.title,
                                                    modifier = Modifier.navTransitionSource(
                                                        destination,
                                                        containerColor = GlassTheme.colorScheme.surfaceContainer,
                                                        corners = NavTransitionCorners(top, top, bottom, bottom),
                                                        sourceKey = demo.name,
                                                    ),
                                                    onClick = { navigator.push(destination) },
                                                )
                                            },
                                        )
                                    }
                                },
                            )
                        }
                    }
                    item(key = "glassui-glass", contentType = "glass_section") {
                        SmallTitle(text = "组件目录")
                        Card(modifier = Modifier.padding(horizontal = 12.dp).padding(bottom = 12.dp)) {
                            ArrowPreference(
                                title = "组件目录",
                                summary = "按钮、输入、选择、弹层与导航",
                                modifier = Modifier.navTransitionSource(Route.LiquidCatalog, containerColor = GlassTheme.colorScheme.surfaceContainer, sourceKey = "liquid_catalog"),
                                onClick = { navigator.push(Route.LiquidCatalog) },
                            )
                        }
                    }
                    otherPageSection()
                    item(key = "bottom_spacer", contentType = "spacer") { Spacer(modifier = Modifier.height(12.dp)) }
                }
                VerticalScrollBar(
                    adapter = rememberScrollBarAdapter(lazyListState),
                    modifier = Modifier.align(Alignment.CenterEnd).fillMaxHeight(),
                    trackPadding = contentPadding,
                    topAppBarScrollBehavior = topAppBarScrollBehavior.takeIf { appState.showTopAppBar },
                )
            }
        }
    }
}

@Stable
private class MainPageMenuState {
    var selectedIndex1 by mutableIntStateOf(0)
    var cascadingSortIndex by mutableIntStateOf(0)
    var cascadingViewIndex by mutableIntStateOf(0)
    var cascadingFilterIndex by mutableIntStateOf(0)
    var cascadingCollapseOnSelection by mutableStateOf(true)
    var selectedMultiOptions by mutableStateOf(setOf("多选 2", "多选 3"))
}

@Composable
private fun rememberMainPageMenuState(): MainPageMenuState = remember { MainPageMenuState() }

@Composable
private fun MainPageTopBarActions(
    menuState: MainPageMenuState,
    pageBackdrop: top.yukonga.glassui.kmp.blur.Backdrop?,
) {
    val optionSections = rememberMainPageOptionSections(menuState)
    val moreSections = rememberMainPageMoreSections(menuState)
    TooltipBox(text = "选项") {
        GlassIconMenu(
            sections = optionSections,
            backdrop = pageBackdrop,
            contentDescription = "选项",
        ) { open ->
            GlassIconButton(onClick = open, contentDescription = "选项") {
                Icon(
                    imageVector = GlassIcons.Symbol.Tune.toImageVector(),
                    contentDescription = null,
                    modifier = Modifier.size(20.dp),
                )
            }
        }
    }
    Spacer(Modifier.width(8.dp))
    TooltipBox(text = "更多") {
        GlassIconMenu(
            sections = moreSections,
            backdrop = pageBackdrop,
            contentDescription = "更多",
        ) { open ->
            GlassIconButton(onClick = open, contentDescription = "更多") {
                Icon(
                    imageVector = GlassIcons.Symbol.More.toImageVector(),
                    contentDescription = null,
                    modifier = Modifier.size(20.dp).graphicsLayer { rotationZ = 90f },
                )
            }
        }
    }
}

@Composable
private fun rememberMainPageOptionSections(menuState: MainPageMenuState): List<GlassMenuSection> = remember(
    menuState.cascadingSortIndex,
    menuState.cascadingViewIndex,
    menuState.cascadingFilterIndex,
    menuState.cascadingCollapseOnSelection,
) {
    val sortLabels = listOf("按拍摄时间排序", "按添加时间排序")
    val viewLabels = listOf("按日期分组", "紧凑视图")
    val filterLabels = listOf("全部项目", "相机相册")
    listOf(
        GlassMenuSection(
            title = "排序",
            items = sortLabels.mapIndexed { idx, label ->
                GlassMenuItem(
                    label = label,
                    selected = menuState.cascadingSortIndex == idx,
                    onClick = { menuState.cascadingSortIndex = idx },
                )
            },
        ),
        GlassMenuSection(
            title = "视图",
            items = viewLabels.mapIndexed { idx, label ->
                GlassMenuItem(
                    label = label,
                    selected = menuState.cascadingViewIndex == idx,
                    onClick = { menuState.cascadingViewIndex = idx },
                )
            },
        ),
        GlassMenuSection(
            title = "筛选",
            items = filterLabels.mapIndexed { idx, label ->
                GlassMenuItem(
                    label = label,
                    selected = menuState.cascadingFilterIndex == idx,
                    onClick = { menuState.cascadingFilterIndex = idx },
                )
            },
        ),
        GlassMenuSection(
            items = listOf(
                GlassMenuItem(
                    label = "选择后收起",
                    supportingText = if (menuState.cascadingCollapseOnSelection) "开" else "关",
                    selected = menuState.cascadingCollapseOnSelection,
                    onClick = {
                        menuState.cascadingCollapseOnSelection = !menuState.cascadingCollapseOnSelection
                    },
                ),
            ),
        ),
    )
}

@Composable
private fun rememberMainPageMoreSections(menuState: MainPageMenuState): List<GlassMenuSection> = remember(
    menuState.selectedIndex1,
    menuState.selectedMultiOptions,
) {
    val optionItems = listOf("选项 1", "选项 2").mapIndexed { index, text ->
        GlassMenuItem(
            label = text,
            selected = menuState.selectedIndex1 == index,
            onClick = { menuState.selectedIndex1 = index },
        )
    }
    val multiSelectItems = MainPageMultiSelectOptions.map { option ->
        GlassMenuItem(
            label = option,
            selected = option in menuState.selectedMultiOptions,
            onClick = {
                menuState.selectedMultiOptions = if (option in menuState.selectedMultiOptions) {
                    menuState.selectedMultiOptions - option
                } else {
                    menuState.selectedMultiOptions + option
                }
            },
        )
    }
    listOf(
        GlassMenuSection(title = "单选", items = optionItems),
        GlassMenuSection(title = "多选", items = multiSelectItems),
    )
}

private val MainPageMultiSelectOptions = listOf("多选 1", "多选 2", "多选 3")
