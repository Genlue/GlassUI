// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import component.AccentColorPreferenceRow
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassAlert
import top.yukonga.glassui.kmp.glass.GlassDivider
import top.yukonga.glassui.kmp.glass.GlassFormSection
import top.yukonga.glassui.kmp.glass.GlassIconButton
import top.yukonga.glassui.kmp.glass.GlassPicker
import top.yukonga.glassui.kmp.glass.GlassScene
import top.yukonga.glassui.kmp.glass.GlassSectionHeader
import top.yukonga.glassui.kmp.glass.GlassSlider
import top.yukonga.glassui.kmp.glass.GlassSymbols
import top.yukonga.glassui.kmp.glass.GlassToggle
import top.yukonga.glassui.kmp.glass.GlassTopBlurBar
import top.yukonga.glassui.kmp.glass.LocalGlassChromeBackdrop
import top.yukonga.glassui.kmp.glass.isGlassDarkTheme
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.squircle.squircleBorder
import top.yukonga.glassui.kmp.squircle.squircleClip
import top.yukonga.glassui.kmp.theme.GlassTheme
import ui.isInDarkTheme
import kotlin.math.roundToInt

private val NavTransitionStyleOptions = listOf("GlassUI", "AOSP", "展开")
private val PagerGestureModeOptions = listOf("默认", "交叉轴")
private val ThemeIllustrationGradientColors = listOf(Color(0xFF406EFF), Color(0xFF55B9FA))
private val ThemeIllustrationLightPanelColor = Color.White.copy(alpha = 0.2f)
private val ThemeIllustrationDarkPanelColor = Color.Black.copy(alpha = 0.2f)
private val ThemeIllustrationLightLineColor = Color(0xFF285ABC).copy(alpha = 0.6f)
private val ThemeIllustrationDarkLineColor = Color.White.copy(alpha = 0.35f)
private val ThemeIllustrationRowTops = floatArrayOf(148f, 356f)
private val ThemeIllustrationLineOffsets = floatArrayOf(52f, 100f)
private val ThemeIllustrationLineWidths = floatArrayOf(460f, 312f)

@Composable
fun ThemeSettingsPage(padding: PaddingValues) {
    val isDarkTheme = isGlassDarkTheme()
    val pageBg = LiquidGlassTokens.pageBackground(isDarkTheme)
    val ink = LiquidGlassTokens.primaryInk(isDarkTheme)
    val muted = LiquidGlassTokens.secondaryInk(isDarkTheme)

    val appState = LocalAppState.current
    val updateAppState = LocalUpdateAppState.current
    val isWideScreen = LocalIsWideScreen.current
    val navigator = LocalNavigator.current
    val onPredictiveBackChange = LocalOnPredictiveBackChange.current

    val backdrop = rememberLayerBackdrop()
    val listState = rememberLazyListState()
    var showScaleAlert by remember { mutableStateOf(false) }
    var scaleDraft by remember { mutableStateOf("") }

    val scrolled by remember {
        derivedStateOf { listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 8 }
    }
    val scrolledPastTitle by remember {
        derivedStateOf { listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 72 }
    }

    val isSystem = appState.colorMode == 0
    val isDark = when (appState.colorMode) {
        2 -> true
        1 -> false
        else -> isInDarkTheme()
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
                    Text(
                        text = "主题设置",
                        fontSize = 32.sp,
                        fontWeight = FontWeight.Bold,
                        color = ink,
                        modifier = Modifier.padding(horizontal = 4.dp, vertical = 4.dp),
                    )
                }

                item(key = "themePreview") {
                    Row(
                        modifier = Modifier.fillMaxWidth().selectableGroup(),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        ThemeModePreview(
                            title = "浅色模式",
                            dark = false,
                            wide = isWideScreen,
                            isSelected = !isDark,
                            onClick = { updateAppState { s -> s.copy(colorMode = 1) } },
                            modifier = Modifier.weight(1f),
                        )
                        ThemeModePreview(
                            title = "深色模式",
                            dark = true,
                            wide = isWideScreen,
                            isSelected = isDark,
                            onClick = { updateAppState { s -> s.copy(colorMode = 2) } },
                            modifier = Modifier.weight(1f),
                        )
                    }
                }

                item(key = "themeBase") {
                    GlassFormSection(cornerRadius = 22.dp) {
                        Column {
                            ToggleSettingRow(
                                title = "跟随系统",
                                checked = isSystem,
                                onCheckedChange = { follow ->
                                    updateAppState { s ->
                                        s.copy(
                                            colorMode = when {
                                                follow -> 0
                                                isDark -> 2
                                                else -> 1
                                            },
                                        )
                                    }
                                },
                                ink = ink,
                            )
                            GlassDivider()
                            AccentColorPreferenceRow(
                                selectedIndex = appState.seedIndex,
                                onSelectedIndexChange = { updateAppState { s -> s.copy(seedIndex = it) } },
                            )
                        }
                    }
                }

                item(key = "appearanceTitle") { GlassSectionHeader("外观与交互") }
                item(key = "appearance") {
                    GlassFormSection(cornerRadius = 22.dp) {
                        Column {
                            if (isRuntimeShaderSupported()) {
                                val clarityFraction = appState.glassClarity.coerceIn(MIN_GLASS_CLARITY, MAX_GLASS_CLARITY)
                                val clarityPercent = (clarityFraction * 100f).roundToInt()
                                Column(
                                    modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
                                    verticalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.SpaceBetween,
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        Text("玻璃通透度", fontSize = 15.sp, color = ink)
                                        Text("$clarityPercent%", fontSize = 13.sp, color = muted)
                                    }
                                    GlassSlider(
                                        value = clarityFraction,
                                        onValueChange = { c ->
                                            updateAppState { s -> s.copy(glassClarity = c.coerceIn(MIN_GLASS_CLARITY, MAX_GLASS_CLARITY)) }
                                        },
                                    )
                                }
                                GlassDivider()
                                ToggleSettingRow(
                                    title = "降低透明度",
                                    subtitle = "降级为高对比实体表面",
                                    checked = appState.glassReduceTransparency,
                                    onCheckedChange = { updateAppState { s -> s.copy(glassReduceTransparency = it) } },
                                    ink = ink,
                                    muted = muted,
                                )
                                GlassDivider()
                            }

                            var scaleDraftFraction by remember(appState.densityScale) {
                                mutableFloatStateOf(
                                    ((appState.densityScale - MIN_DENSITY_SCALE) / (MAX_DENSITY_SCALE - MIN_DENSITY_SCALE)).coerceIn(0f, 1f),
                                )
                            }
                            val displayScalePct = (
                                (MIN_DENSITY_SCALE + scaleDraftFraction * (MAX_DENSITY_SCALE - MIN_DENSITY_SCALE)) * 100f
                                ).roundToInt()
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clickable {
                                        scaleDraft = displayScalePct.toString()
                                        showScaleAlert = true
                                    }
                                    .padding(vertical = 8.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Text("全局缩放", fontSize = 15.sp, color = ink)
                                    Text("$displayScalePct%", fontSize = 13.sp, color = muted)
                                }
                                GlassSlider(
                                    value = scaleDraftFraction,
                                    onValueChange = { f ->
                                        scaleDraftFraction = f
                                        val next = normalizeDensityScale(
                                            MIN_DENSITY_SCALE + f * (MAX_DENSITY_SCALE - MIN_DENSITY_SCALE),
                                        )
                                        updateAppState { s -> s.copy(densityScale = next) }
                                    },
                                )
                            }
                            GlassDivider()
                            ToggleSettingRow(
                                title = "滚动到尽头震动反馈",
                                checked = appState.enableScrollEndHaptic,
                                onCheckedChange = { updateAppState { s -> s.copy(enableScrollEndHaptic = it) } },
                                ink = ink,
                            )
                            GlassDivider()
                            ToggleSettingRow(
                                title = "允许页面滑动切换",
                                checked = appState.enablePageUserScroll,
                                onCheckedChange = { updateAppState { s -> s.copy(enablePageUserScroll = it) } },
                                ink = ink,
                            )
                            if (appState.enablePageUserScroll) {
                                GlassDivider()
                                PickerSettingRow(
                                    title = "翻页手势模式",
                                    options = PagerGestureModeOptions,
                                    selectedIndex = appState.pagerInterceptionMode.coerceIn(0, PagerGestureModeOptions.lastIndex),
                                    onSelect = { updateAppState { s -> s.copy(pagerInterceptionMode = it) } },
                                    backdrop = backdrop,
                                    ink = ink,
                                )
                            }
                        }
                    }
                }

                item(key = "navigationTitle") { GlassSectionHeader("导航动画") }
                item(key = "navigation") {
                    GlassFormSection(cornerRadius = 22.dp) {
                        Column {
                            PickerSettingRow(
                                title = "转场样式",
                                options = NavTransitionStyleOptions,
                                selectedIndex = appState.navTransitionStyle.coerceIn(0, NavTransitionStyleOptions.lastIndex),
                                onSelect = { updateAppState { s -> s.copy(navTransitionStyle = it) } },
                                backdrop = backdrop,
                                ink = ink,
                            )
                            GlassDivider()
                            ToggleSettingRow(
                                title = "启用背景压暗",
                                subtitle = "转场期间压暗底层页面",
                                checked = appState.enableDim,
                                onCheckedChange = { updateAppState { s -> s.copy(enableDim = it) } },
                                ink = ink,
                                muted = muted,
                            )
                            GlassDivider()
                            ToggleSettingRow(
                                title = "转场期间拦截点击",
                                checked = appState.blockInputDuringTransition,
                                onCheckedChange = { updateAppState { s -> s.copy(blockInputDuringTransition = it) } },
                                ink = ink,
                            )
                            GlassDivider()
                            ToggleSettingRow(
                                title = "启用侧滑返回",
                                checked = appState.enableSwipeBack,
                                onCheckedChange = { updateAppState { s -> s.copy(enableSwipeBack = it) } },
                                ink = ink,
                            )
                            if (onPredictiveBackChange != null) {
                                GlassDivider()
                                ToggleSettingRow(
                                    title = "预测性返回",
                                    checked = appState.enablePredictiveBack,
                                    onCheckedChange = { checked ->
                                        updateAppState { s -> s.copy(enablePredictiveBack = checked) }
                                        onPredictiveBackChange(checked)
                                    },
                                    ink = ink,
                                )
                            }
                        }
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
                val chromeBackdrop = LocalGlassChromeBackdrop.current ?: backdrop
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = padding.calculateTopPadding() + 8.dp, bottom = 10.dp, start = 16.dp, end = 16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    GlassIconButton(
                        onClick = { navigator.pop() },
                        backdrop = chromeBackdrop,
                        contentDescription = "返回",
                        size = 44.dp,
                    ) {
                        GlassSymbols.ChevronLeft(color = ink, size = 20.dp)
                    }
                    Text(
                        text = if (scrolledPastTitle) "主题设置" else "",
                        fontSize = 17.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = ink,
                    )
                }
            }

            GlassAlert(
                visible = showScaleAlert,
                title = "全局缩放",
                message = "输入 80–110 之间的缩放百分比",
                confirmText = "确定",
                cancelText = "取消",
                inputValue = scaleDraft,
                onInputValueChange = { scaleDraft = it.filter(Char::isDigit).take(3) },
                inputPlaceholder = "100",
                onConfirm = {
                    scaleDraft.toIntOrNull()?.let { pct ->
                        val next = normalizeDensityScale(pct / 100f)
                        updateAppState { s -> s.copy(densityScale = next) }
                    }
                },
                onDismissRequest = { showScaleAlert = false },
                backdrop = backdrop,
            )
        },
    )
}

@Composable
private fun ToggleSettingRow(
    title: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    ink: Color,
    subtitle: String? = null,
    muted: Color = ink.copy(alpha = 0.6f),
) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(modifier = Modifier.weight(1f).padding(end = 12.dp)) {
            Text(title, fontSize = 15.sp, color = ink)
            if (subtitle != null) {
                Text(subtitle, fontSize = 12.sp, color = muted)
            }
        }
        GlassToggle(checked = checked, onCheckedChange = onCheckedChange)
    }
}

@Composable
private fun PickerSettingRow(
    title: String,
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    backdrop: top.yukonga.glassui.kmp.blur.Backdrop?,
    ink: Color,
) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(title, fontSize = 15.sp, color = ink)
        GlassPicker(
            options = options,
            selectedIndex = selectedIndex,
            onSelect = onSelect,
            backdrop = backdrop,
        )
    }
}

@Composable
private fun ThemeModePreview(
    title: String,
    dark: Boolean,
    wide: Boolean,
    isSelected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val accent = GlassTheme.colorScheme.primary
    Column(
        modifier = modifier
            .clip(LiquidSquircleShape(22.dp))
            .clickable(onClick = onClick)
            .semantics(mergeDescendants = true) {
                role = Role.RadioButton
                selected = isSelected
            }
            .padding(vertical = 4.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .squircleBorder(
                    width = 2.5.dp,
                    color = if (isSelected) accent else Color.Transparent,
                    cornerRadius = 24.dp,
                )
                .padding(5.dp),
        ) {
            Spacer(
                modifier = Modifier
                    .fillMaxWidth()
                    .aspectRatio(if (wide) 2f else 1f)
                    .squircleClip(19.dp)
                    .drawWithCache {
                        val panelColor = if (dark) ThemeIllustrationDarkPanelColor else ThemeIllustrationLightPanelColor
                        val lineColor = if (dark) ThemeIllustrationDarkLineColor else ThemeIllustrationLightLineColor
                        onDrawBehind {
                            drawRect(brush = Brush.verticalGradient(ThemeIllustrationGradientColors))
                            val illustrationWidth = size.width * if (wide) 0.7f else 1f
                            val start = (size.width - illustrationWidth) / 2f
                            val unitX = illustrationWidth / 680f
                            val unitY = size.height / 680f
                            val cornerUnit = minOf(unitX, unitY)
                            val panelSize = Size(584f * unitX, 176f * unitY)
                            val panelCorner = CornerRadius(44f * cornerUnit)
                            val lineCorner = CornerRadius(12f * cornerUnit)
                            val lineX = start + 112f * unitX
                            val lineH = 24f * unitY
                            for (top in ThemeIllustrationRowTops) {
                                drawRoundRect(
                                    color = panelColor,
                                    topLeft = Offset(start + 48f * unitX, top * unitY),
                                    size = panelSize,
                                    cornerRadius = panelCorner,
                                )
                                for (j in ThemeIllustrationLineOffsets.indices) {
                                    drawRoundRect(
                                        color = lineColor,
                                        topLeft = Offset(lineX, (top + ThemeIllustrationLineOffsets[j]) * unitY),
                                        size = Size(ThemeIllustrationLineWidths[j] * unitX, lineH),
                                        cornerRadius = lineCorner,
                                    )
                                }
                            }
                        }
                    },
            )
        }
        Spacer(Modifier.height(6.dp))
        Text(
            text = title,
            color = if (isSelected) accent else GlassTheme.colorScheme.onSurfaceSecondary,
            style = GlassTheme.textStyles.body2,
            fontWeight = FontWeight.Medium,
            textAlign = TextAlign.Center,
        )
    }
}
