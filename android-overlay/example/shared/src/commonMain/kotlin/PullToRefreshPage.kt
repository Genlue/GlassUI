// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@file:OptIn(ExperimentalScrollBarApi::class)

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.computedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import component.BackNavigationIcon
import kotlinx.coroutines.delay
import top.yukonga.glassui.kmp.basic.BasicComponent
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.GlassScrollBehavior
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.IconButton
import top.yukonga.glassui.kmp.basic.PullToRefresh
import top.yukonga.glassui.kmp.basic.Scaffold
import top.yukonga.glassui.kmp.basic.SmallTitle
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.basic.VerticalScrollBar
import top.yukonga.glassui.kmp.basic.rememberPullToRefreshState
import top.yukonga.glassui.kmp.basic.rememberScrollBarAdapter
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassIconButton
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Refresh
import top.yukonga.glassui.kmp.interfaces.ExperimentalScrollBarApi
import top.yukonga.glassui.kmp.preference.OverlayDropdownPreference
import top.yukonga.glassui.kmp.preference.SliderPreference
import top.yukonga.glassui.kmp.preference.WindowDropdownPreference
import top.yukonga.glassui.kmp.squircle.squircleClip
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme
import utils.AdaptiveTopAppBar
import utils.BlurredBar
import utils.pageContentPadding
import utils.pageScrollModifiers
import utils.rememberBlurBackdrop
import kotlin.math.roundToInt
import kotlin.time.Duration.Companion.milliseconds

@Composable
fun PullToRefreshPage(
    padding: PaddingValues,
) {
    val navigator = LocalNavigator.current
    val appState = LocalAppState.current
    val isWideScreen = LocalIsWideScreen.current
    var isRefreshing by rememberSaveable { mutableStateOf(false) }
    var thresholdValue by remember { mutableFloatStateOf(0.25f) }
    var currentPullProgress by remember { mutableFloatStateOf(0f) }
    val pullToRefreshState = rememberPullToRefreshState(
        refreshThreshold = thresholdValue,
    )
    val topAppBarScrollBehavior = GlassScrollBehavior()

    val backdrop = rememberBlurBackdrop()
    val barBackdrop = if (backdrop != null) rememberLayerBackdrop() else null
    val blurActive = backdrop != null
    val barColor = if (blurActive) Color.Transparent else GlassTheme.colorScheme.surface

    val dropdownOptions = remember { listOf("Option 1", "Option 2", "Option 3", "Option 4") }
    var dropdownSelectedOption by remember { mutableIntStateOf(0) }
    var dropdownCount by remember { mutableIntStateOf(6) }

    LaunchedEffect(isRefreshing) {
        if (isRefreshing) {
            delay(100.milliseconds)
            dropdownCount += 6
            isRefreshing = false
        }
    }

    Scaffold(
        topBar = {
            Box(modifier = if (barBackdrop != null) Modifier.layerBackdrop(barBackdrop) else Modifier) {
                BlurredBar(backdrop, blurActive) {
                    AdaptiveTopAppBar(
                        title = "PullToRefresh",
                        showTopAppBar = appState.showTopAppBar,
                        isWideScreen = isWideScreen,
                        scrollBehavior = topAppBarScrollBehavior,
                        color = barColor,
                        navigationIcon = {
                            BackNavigationIcon(
                                onClick = { navigator.pop() },
                            )
                        },
                        actions = {
                            GlassIconButton(onClick = { isRefreshing = true }, contentDescription = "Refresh") {
                                Icon(
                                    imageVector = GlassIcons.Symbol.Refresh.toImageVector(),
                                    contentDescription = null,
                                    modifier = Modifier.size(20.dp),
                                    tint = GlassTheme.colorScheme.onBackground,
                                )
                            }
                        },
                    )
                }
            }
        },
    ) { innerPadding ->
        val contentPadding = pageContentPadding(
            innerPadding,
            padding,
            extraTop = 12.dp,
            extraBottom = 12.dp,
        )
        Box(modifier = if (backdrop != null) Modifier.layerBackdrop(backdrop) else Modifier) {
            PullToRefresh(
                isRefreshing = isRefreshing,
                onRefresh = { isRefreshing = true },
                pullToRefreshState = pullToRefreshState,
                // pageScrollModifiers owns the app bar connection; do not feed it twice.
                contentPadding = contentPadding,
                onPullProgress = { currentPullProgress = it },
            ) {
                val lazyListState = rememberLazyListState()
                Box {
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
                        item(key = "progress_card", contentType = "progress_card") {
                            Card(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 12.dp)
                                    .padding(bottom = 12.dp),
                            ) {
                                BasicComponent(
                                    title = "Pull Progress",
                                    endActions = { PullProgressText(progressProvider = { currentPullProgress }) },
                                )
                            }
                        }
                        item(key = "settings") {
                            SmallTitle(text = "Settings")
                            Card(modifier = Modifier.padding(horizontal = 12.dp).padding(bottom = 12.dp)) {
                                SliderPreference(
                                    title = "Refresh Threshold",
                                    valueText = "${(thresholdValue * 100).roundToInt()}%",
                                    value = thresholdValue,
                                    onValueChange = { thresholdValue = it },
                                    valueRange = 0f..1f,
                                    steps = 99,
                                    showKeyPoints = true,
                                    keyPoints = ThresholdKeyPoints,
                                )
                            }
                            SmallTitle(text = "Dropdown Demos")
                        }
                        items(
                            count = dropdownCount,
                            key = { it },
                            contentType = { if (it % 2 == 0) "overlay_dropdown" else "window_dropdown" },
                        ) { i ->
                            val isFirst = i == 0
                            val isLast = i == dropdownCount - 1
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 12.dp)
                                    .squircleClip(
                                        topStart = if (isFirst) 16.dp else 0.dp,
                                        topEnd = if (isFirst) 16.dp else 0.dp,
                                        bottomEnd = if (isLast) 16.dp else 0.dp,
                                        bottomStart = if (isLast) 16.dp else 0.dp,
                                    )
                                    .background(GlassTheme.colorScheme.surfaceContainer),
                            ) {
                                if (i % 2 == 0) {
                                    OverlayDropdownPreference(
                                        title = "OverlayDropdownPref ${i + 1}",
                                        items = dropdownOptions,
                                        selectedIndex = dropdownSelectedOption,
                                        onSelectedIndexChange = { newOption ->
                                            dropdownSelectedOption = newOption
                                        },
                                    )
                                } else {
                                    WindowDropdownPreference(
                                        title = "WindowDropdownPref ${i + 1}",
                                        items = dropdownOptions,
                                        selectedIndex = dropdownSelectedOption,
                                        onSelectedIndexChange = { newOption ->
                                            dropdownSelectedOption = newOption
                                        },
                                    )
                                }
                            }
                        }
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
}

@Composable
private fun PullProgressText(
    progressProvider: () -> Float,
) {
    val percent by remember(progressProvider) {
        computedStateOf { (progressProvider() * 100).toInt() }
    }
    Text(
        text = "$percent%",
        style = GlassTheme.textStyles.body2,
        color = GlassTheme.colorScheme.onSurfaceVariantActions,
    )
}

private val ThresholdKeyPoints = listOf(0f, 0.25f, 0.5f, 0.75f, 1f)
