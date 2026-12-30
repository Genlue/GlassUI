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
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.CardDefaults
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.IconButton
import top.yukonga.miuix.kmp.basic.MiuixScrollBehavior
import top.yukonga.miuix.kmp.basic.Scaffold
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.basic.TooltipBox
import top.yukonga.miuix.kmp.basic.VerticalScrollBar
import top.yukonga.miuix.kmp.basic.rememberScrollBarAdapter
import top.yukonga.miuix.kmp.blur.layerBackdrop
import top.yukonga.miuix.kmp.glass.GlassIconButton
import top.yukonga.miuix.kmp.glass.GlassIconMenu
import top.yukonga.miuix.kmp.glass.GlassMenuItem
import top.yukonga.miuix.kmp.glass.GlassMenuSection
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.More
import top.yukonga.miuix.kmp.icon.symbol.Tune
import top.yukonga.miuix.kmp.interfaces.ExperimentalScrollBarApi
import top.yukonga.miuix.kmp.material.isRuntimeShaderSupported
import top.yukonga.miuix.kmp.nav.transition.NavTransitionCorners
import top.yukonga.miuix.kmp.nav.transition.navTransitionSource
import top.yukonga.miuix.kmp.preference.ArrowPreference
import top.yukonga.miuix.kmp.symbol.rememberSymbolPainter
import top.yukonga.miuix.kmp.symbol.toImageVector
import top.yukonga.miuix.kmp.theme.MiuixTheme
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
    val barColor = if (blurActive) Color.Transparent else MiuixTheme.colorScheme.surface

    val topAppBarScrollBehavior = MiuixScrollBehavior()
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
                                                        containerColor = MiuixTheme.colorScheme.surfaceContainer,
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
                                                        containerColor = MiuixTheme.colorScheme.surfaceContainer,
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
                    item(key = "miuix-glass", contentType = "glass_section") {
                        SmallTitle(text = "液态玻璃组件库")
                        Card(modifier = Modifier.padding(horizontal = 12.dp).padding(bottom = 12.dp)) {
                            ArrowPreference(
                                title = "SwiftUI 27 · 液态玻璃目录",
                                summary = "全部组件 · AppleGlass-17 边缘 · GPU smin 融球 · 连续通透度",
                                modifier = Modifier.navTransitionSource(Route.LiquidCatalog, containerColor = MiuixTheme.colorScheme.surfaceContainer, sourceKey = "liquid_catalog"),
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
    pageBackdrop: top.yukonga.miuix.kmp.blur.Backdrop?,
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
                    imageVector = MiuixIcons.Symbol.Tune.toImageVector(),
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
                    imageVector = MiuixIcons.Symbol.More.toImageVector(),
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
