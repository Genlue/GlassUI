// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@file:OptIn(ExperimentalScrollBarApi::class)

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.maxLengthReject
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import component.BackNavigationIcon
import component.CardItem
import component.groupedCardItems
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.CardDefaults
import top.yukonga.glassui.kmp.basic.GlassScrollBehavior
import top.yukonga.glassui.kmp.basic.Scaffold
import top.yukonga.glassui.kmp.basic.Slider
import top.yukonga.glassui.kmp.basic.SliderDefaults
import top.yukonga.glassui.kmp.basic.SmallTitle
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.basic.VerticalScrollBar
import top.yukonga.glassui.kmp.basic.rememberScrollBarAdapter
import top.yukonga.glassui.kmp.blur.LayerBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.glass.GlassDialog
import top.yukonga.glassui.kmp.glass.GlassDialogButton
import top.yukonga.glassui.kmp.glass.GlassDialogButtonRole
import top.yukonga.glassui.kmp.glass.GlassDropdownField
import top.yukonga.glassui.kmp.glass.GlassTextField
import top.yukonga.glassui.kmp.interfaces.ExperimentalScrollBarApi
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.preference.ArrowPreference
import top.yukonga.glassui.kmp.preference.SwitchPreference
import top.yukonga.glassui.kmp.squircle.squircleBorder
import top.yukonga.glassui.kmp.squircle.squircleClip
import top.yukonga.glassui.kmp.theme.ColorSchemeMode
import top.yukonga.glassui.kmp.theme.GlassTheme
import ui.isInDarkTheme
import ui.keyColorFor
import utils.AdaptiveTopAppBar
import utils.BlurredBar
import utils.pageContentPadding
import utils.pageScrollModifiers
import utils.rememberBlurBackdrop
import kotlin.math.roundToInt

private val NavTransitionStyleOptions = listOf("GlassUI", "AOSP", "展开")
private val PagerGestureModeOptions = listOf("默认", "交叉轴")
private val DensityScaleKeyPoints = listOf(80f, 90f, 100f, 110f)

@Composable
fun ThemeSettingsPage(
    padding: PaddingValues,
) {
    val appState = LocalAppState.current
    val updateAppState = LocalUpdateAppState.current
    val isWideScreen = LocalIsWideScreen.current
    val navigator = LocalNavigator.current
    val onPredictiveBackChange = LocalOnPredictiveBackChange.current
    val backdrop = rememberBlurBackdrop()
    val blurActive = backdrop != null
    val barColor = if (blurActive) Color.Transparent else GlassTheme.colorScheme.surface
    val topAppBarScrollBehavior = GlassScrollBehavior()
    val lazyListState = rememberLazyListState()

    val isSystem = appState.colorMode == 0
    val isDark = when (appState.colorMode) {
        2 -> true
        1 -> false
        else -> isInDarkTheme()
    }

    Scaffold(
        topBar = {
            BlurredBar(backdrop, blurActive) {
                AdaptiveTopAppBar(
                    title = "主题设置",
                    showTopAppBar = appState.showTopAppBar,
                    isWideScreen = isWideScreen,
                    scrollBehavior = topAppBarScrollBehavior,
                    color = barColor,
                    navigationIcon = {
                        BackNavigationIcon(onClick = { navigator.pop() })
                    },
                )
            }
        },
    ) { innerPadding ->
        Box(modifier = if (backdrop != null) Modifier.layerBackdrop(backdrop) else Modifier) {
            LazyColumn(
                state = lazyListState,
                modifier = Modifier.pageScrollModifiers(
                    appState.enableScrollEndHaptic,
                    appState.showTopAppBar,
                    topAppBarScrollBehavior,
                ),
                overscrollEffect = null,
                contentPadding = pageContentPadding(innerPadding, padding),
            ) {
                item(key = "themePreview") {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 12.dp, vertical = 12.dp)
                            .selectableGroup(),
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        ThemeModePreview(
                            title = "浅色模式",
                            dark = false,
                            wide = isWideScreen,
                            isSelected = !isDark,
                            onClick = {
                                updateAppState { state ->
                                    state.copy(colorMode = 1)
                                }
                            },
                            modifier = Modifier.weight(1f),
                        )
                        ThemeModePreview(
                            title = "深色模式",
                            dark = true,
                            wide = isWideScreen,
                            isSelected = isDark,
                            onClick = {
                                updateAppState { state ->
                                    state.copy(colorMode = 2)
                                }
                            },
                            modifier = Modifier.weight(1f),
                        )
                    }
                }

                item(key = "followSystem") {
                    Card(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 12.dp)
                            .padding(bottom = 12.dp),
                    ) {
                        SwitchPreference(
                            title = "跟随系统",
                            checked = isSystem,
                            onCheckedChange = { followSystem ->
                                updateAppState { state ->
                                    state.copy(
                                        colorMode = when {
                                            followSystem -> 0
                                            isDark -> 2
                                            else -> 1
                                        },
                                    )
                                }
                            },
                        )
                    }
                }

                item(key = "accentColorAlwaysVisible") {
                    Card(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 12.dp)
                            .padding(bottom = 12.dp),
                    ) {
                        component.AccentColorPreferenceRow(
                            selectedIndex = appState.seedIndex,
                            onSelectedIndexChange = { updateAppState { state -> state.copy(seedIndex = it) } },
                        )
                    }
                }

                item(key = "appearanceTitle") {
                    SmallTitle(text = "外观与交互")
                }

                groupedCardItems(
                    keyPrefix = "themeAppearance",
                    outerTopPadding = 0.dp,
                    outerBottomPadding = 12.dp,
                    items = buildList {
                        if (isRuntimeShaderSupported()) {
                            add(
                                CardItem("squircle") {
                                    SwitchPreference(
                                        title = "启用超椭圆圆角",
                                        checked = appState.enableSquircle,
                                        onCheckedChange = { updateAppState { state -> state.copy(enableSquircle = it) } },
                                    )
                                },
                            )
                            add(
                                CardItem("blur") {
                                    SwitchPreference(
                                        title = "启用模糊效果",
                                        checked = appState.enableBlur,
                                        onCheckedChange = { updateAppState { state -> state.copy(enableBlur = it) } },
                                    )
                                },
                            )
                            add(
                                CardItem("glassClarity") {
                                    GlassClarityPreference(
                                        clarity = appState.glassClarity,
                                        onClarityChange = { clarity ->
                                            updateAppState { state -> state.copy(glassClarity = clarity) }
                                        },
                                    )
                                },
                            )
                            add(
                                CardItem("glassReduceTransparency") {
                                    SwitchPreference(
                                        title = "降低透明度",
                                        summary = "将液态玻璃降级为高对比实体表面",
                                        checked = appState.glassReduceTransparency,
                                        onCheckedChange = { checked ->
                                            updateAppState { state -> state.copy(glassReduceTransparency = checked) }
                                        },
                                    )
                                },
                            )
                            add(
                                CardItem("glassSimulateInactive") {
                                    SwitchPreference(
                                        title = "失焦柔化预览",
                                        summary = "模拟窗口未激活，柔化高光与环境阴影",
                                        checked = appState.glassSimulateInactive,
                                        onCheckedChange = { checked ->
                                            updateAppState { state -> state.copy(glassSimulateInactive = checked) }
                                        },
                                    )
                                },
                            )
                        }
                        add(
                            CardItem("scrollEndHaptic") {
                                SwitchPreference(
                                    title = "滚动到尽头震动反馈",
                                    checked = appState.enableScrollEndHaptic,
                                    onCheckedChange = { updateAppState { state -> state.copy(enableScrollEndHaptic = it) } },
                                )
                            },
                        )
                        add(
                            CardItem("pageUserScroll") {
                                SwitchPreference(
                                    title = "允许页面滑动切换",
                                    checked = appState.enablePageUserScroll,
                                    onCheckedChange = { updateAppState { state -> state.copy(enablePageUserScroll = it) } },
                                )
                            },
                        )
                        add(
                            CardItem("pagerGestureMode", visible = appState.enablePageUserScroll) {
                                GlassDropdownField(
                                    backdrop = backdrop,
                                    title = "翻页手势模式",
                                    items = PagerGestureModeOptions,
                                    selectedIndex = appState.pagerInterceptionMode,
                                    onSelectedIndexChange = { updateAppState { state -> state.copy(pagerInterceptionMode = it) } },
                                )
                            },
                        )
                        add(
                            CardItem("densityScale") {
                                GlobalScalePreference(
                                    densityScale = appState.densityScale,
                                    backdrop = backdrop,
                                    onDensityScaleChange = { nextScale ->
                                        updateAppState { state -> state.copy(densityScale = nextScale) }
                                    },
                                )
                            },
                        )
                    },
                )

                item(key = "themeNavigationTitle") {
                    SmallTitle(text = "导航动画")
                }

                groupedCardItems(
                    keyPrefix = "themeNavigation",
                    outerTopPadding = 0.dp,
                    outerBottomPadding = 12.dp,
                    items = buildList {
                        add(
                            CardItem("transitionStyle") {
                                GlassDropdownField(
                                    backdrop = backdrop,
                                    title = "转场样式",
                                    items = NavTransitionStyleOptions,
                                    selectedIndex = appState.navTransitionStyle,
                                    onSelectedIndexChange = { updateAppState { state -> state.copy(navTransitionStyle = it) } },
                                )
                            },
                        )
                        add(
                            CardItem("cornerClip") {
                                SwitchPreference(
                                    title = "启用圆角裁剪",
                                    summary = "转场期间对顶层页面裁剪圆角",
                                    checked = appState.enableCornerClip,
                                    onCheckedChange = { updateAppState { state -> state.copy(enableCornerClip = it) } },
                                )
                            },
                        )
                        add(
                            CardItem("dim") {
                                SwitchPreference(
                                    title = "启用背景压暗",
                                    summary = "转场期间压暗底层页面",
                                    checked = appState.enableDim,
                                    onCheckedChange = { updateAppState { state -> state.copy(enableDim = it) } },
                                )
                            },
                        )
                        add(
                            CardItem("blockInput") {
                                SwitchPreference(
                                    title = "转场期间拦截点击",
                                    summary = "防止误触非目标页面",
                                    checked = appState.blockInputDuringTransition,
                                    onCheckedChange = { updateAppState { state -> state.copy(blockInputDuringTransition = it) } },
                                )
                            },
                        )
                        add(
                            CardItem("swipeBack") {
                                SwitchPreference(
                                    title = "启用侧滑返回",
                                    summary = "滑动页面返回上一级",
                                    checked = appState.enableSwipeBack,
                                    onCheckedChange = { updateAppState { state -> state.copy(enableSwipeBack = it) } },
                                )
                            },
                        )
                        add(
                            CardItem("predictiveBack", visible = onPredictiveBackChange != null) {
                                SwitchPreference(
                                    title = "预测性返回",
                                    summary = "启用预测性返回手势动画",
                                    checked = appState.enablePredictiveBack,
                                    onCheckedChange = { checked ->
                                        updateAppState { state -> state.copy(enablePredictiveBack = checked) }
                                        onPredictiveBackChange?.invoke(checked)
                                    },
                                )
                            },
                        )
                    },
                )

                item(key = "themeSettingsBottomSpacer") { Spacer(modifier = Modifier.height(12.dp)) }
            }
            VerticalScrollBar(
                adapter = rememberScrollBarAdapter(lazyListState),
                modifier = Modifier.align(Alignment.CenterEnd).fillMaxHeight(),
                trackPadding = pageContentPadding(innerPadding, padding),
                topAppBarScrollBehavior = topAppBarScrollBehavior.takeIf { appState.showTopAppBar },
            )
        }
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
    Card(
        modifier = modifier.semantics(mergeDescendants = true) {
            role = Role.RadioButton
            selected = isSelected
        },
        cornerRadius = 26.dp,
        insideMargin = PaddingValues(vertical = 6.dp),
        colors = CardDefaults.defaultColors(color = Color.Transparent),
        onClick = onClick,
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .squircleBorder(
                    width = 3.dp,
                    color = if (isSelected) GlassTheme.colorScheme.primary else Color.Transparent,
                    cornerRadius = 26.dp,
                )
                .padding(6.dp),
        ) {
            ThemeModeIllustration(dark = dark, wide = wide)
        }
        Text(
            text = title,
            modifier = Modifier.fillMaxWidth().padding(top = 8.dp),
            color = if (isSelected) GlassTheme.colorScheme.primary else GlassTheme.colorScheme.onSurfaceSecondary,
            style = GlassTheme.textStyles.body2,
            fontWeight = FontWeight.Medium,
            textAlign = TextAlign.Center,
        )
    }
}

@Composable
private fun ThemeModeIllustration(
    dark: Boolean,
    wide: Boolean,
    modifier: Modifier = Modifier,
) {
    Spacer(
        modifier = modifier
            .fillMaxWidth()
            .aspectRatio(if (wide) 2f else 1f)
            .squircleClip(20.dp)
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
                    for (i in ThemeIllustrationRowTops.indices) {
                        val top = ThemeIllustrationRowTops[i]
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

private val ThemeIllustrationGradientColors = listOf(Color(0xFF406EFF), Color(0xFF55B9FA))
private val ThemeIllustrationLightPanelColor = Color.White.copy(alpha = 0.2f)
private val ThemeIllustrationDarkPanelColor = Color.Black.copy(alpha = 0.2f)
private val ThemeIllustrationLightLineColor = Color(0xFF285ABC).copy(alpha = 0.6f)
private val ThemeIllustrationDarkLineColor = Color.White.copy(alpha = 0.35f)
private val ThemeIllustrationRowTops = floatArrayOf(148f, 356f)
private val ThemeIllustrationLineOffsets = floatArrayOf(52f, 100f)
private val ThemeIllustrationLineWidths = floatArrayOf(460f, 312f)

private val GlassClarityKeyPoints = listOf(MIN_GLASS_CLARITY, DEFAULT_GLASS_CLARITY, MAX_GLASS_CLARITY)

/**
 * Global Liquid Glass clarity slider (blur + veil knob) — the KMP counterpart of Windows'
 * `ThemeConfig.set_glass_clarity` on the 参数调节 page. Follows the single-global-knob contract:
 * `0%` 最通透 · `50%` Regular · `100%` 最浓色.
 */
@Composable
private fun GlassClarityPreference(
    clarity: Float,
    onClarityChange: (Float) -> Unit,
) {
    val percent = (clarity.coerceIn(MIN_GLASS_CLARITY, MAX_GLASS_CLARITY) * 100f).roundToInt()
    ArrowPreference(
        title = "玻璃通透度",
        endActions = {
            Text(
                text = "$percent%",
                fontSize = GlassTheme.textStyles.body2.fontSize,
                color = GlassTheme.colorScheme.onSurfaceVariantActions,
            )
        },
        bottomAction = {
            Slider(
                value = clarity.coerceIn(MIN_GLASS_CLARITY, MAX_GLASS_CLARITY),
                onValueChange = onClarityChange,
                modifier = Modifier.fillMaxWidth(),
                valueRange = MIN_GLASS_CLARITY..MAX_GLASS_CLARITY,
                showKeyPoints = true,
                keyPoints = GlassClarityKeyPoints,
                magnetThreshold = 0.02f,
            )
        },
    )
}

@Composable
private fun GlobalScalePreference(
    densityScale: Float,
    backdrop: LayerBackdrop?,
    onDensityScaleChange: (Float) -> Unit,
) {
    var densityScaleDraft by remember { mutableFloatStateOf((densityScale * 100f).roundToInt().toFloat()) }
    var showDensityScaleDialog by remember { mutableStateOf(false) }
    val densityScaleTextState = rememberTextFieldState()

    LaunchedEffect(densityScale) {
        densityScaleDraft = (densityScale * 100f).roundToInt().toFloat()
    }

    fun updateDensityScale(percent: Float) {
        val nextPercent = percent.roundToInt().coerceIn(
            (MIN_DENSITY_SCALE * 100f).roundToInt(),
            (MAX_DENSITY_SCALE * 100f).roundToInt(),
        )
        val nextScale = normalizeDensityScale(nextPercent / 100f)
        densityScaleDraft = nextScale * 100f
        onDensityScaleChange(nextScale)
    }

    ArrowPreference(
        title = "全局缩放",
        endActions = {
            Text(
                text = formatDensityScalePercent(densityScaleDraft),
                fontSize = GlassTheme.textStyles.body2.fontSize,
                color = GlassTheme.colorScheme.onSurfaceVariantActions,
            )
        },
        bottomAction = {
            Slider(
                value = densityScaleDraft.coerceIn(
                    MIN_DENSITY_SCALE * 100f,
                    MAX_DENSITY_SCALE * 100f,
                ),
                onValueChange = { value ->
                    densityScaleDraft = value
                },
                modifier = Modifier.fillMaxWidth(),
                valueRange = (MIN_DENSITY_SCALE * 100f)..(MAX_DENSITY_SCALE * 100f),
                onValueChangeFinished = {
                    updateDensityScale(densityScaleDraft)
                },
                showKeyPoints = true,
                keyPoints = DensityScaleKeyPoints,
                magnetThreshold = 0.01f,
                hapticEffect = SliderDefaults.SliderHapticEffect.Step,
            )
        },
        onClick = {
            densityScaleTextState.setTextAndPlaceCursorAtEnd(densityScaleDraft.roundToInt().toString())
            showDensityScaleDialog = true
        },
        holdDownState = showDensityScaleDialog,
    )
    DensityScaleDialog(
        show = showDensityScaleDialog,
        backdrop = backdrop,
        textState = densityScaleTextState,
        currentPercent = { densityScaleDraft },
        onDismiss = { showDensityScaleDialog = false },
        onConfirm = { percent ->
            updateDensityScale(percent)
            showDensityScaleDialog = false
        },
    )
}

@Composable
private fun DensityScaleDialog(
    show: Boolean,
    backdrop: LayerBackdrop?,
    textState: TextFieldState,
    currentPercent: () -> Float,
    onDismiss: () -> Unit,
    onConfirm: (Float) -> Unit,
) {
    GlassDialog(
        show = show,
        backdrop = backdrop,
        title = "全局缩放",
        summary = "调整界面整体密度缩放比例",
        onDismissRequest = onDismiss,
    ) {
        val focusRequester = remember { FocusRequester() }
        val keyboardController = LocalSoftwareKeyboardController.current
        LaunchedEffect(show) {
            if (show) {
                focusRequester.requestFocus()
                keyboardController?.show()
            }
        }
        GlassTextField(
            state = textState,
            modifier = Modifier
                .fillMaxWidth()
                .focusRequester(focusRequester),
            inputTransformation = DigitsOnlyTransformation.maxLengthReject(3),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            trailingIcon = {
                Text(
                    text = "%",
                    modifier = Modifier.padding(horizontal = 16.dp),
                    color = GlassTheme.colorScheme.onSurfaceVariantActions,
                )
            },
        )
        Spacer(Modifier.height(12.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            GlassDialogButton(
                onClick = onDismiss,
                modifier = Modifier.weight(1f),
            ) {
                Text(text = "取消", style = GlassTheme.textStyles.button)
            }
            GlassDialogButton(
                onClick = {
                    val percent = textState.text.toString().toIntOrNull()?.toFloat() ?: currentPercent()
                    onConfirm(percent)
                },
                modifier = Modifier.weight(1f),
                role = GlassDialogButtonRole.Primary,
            ) {
                Text(text = "确定", style = GlassTheme.textStyles.button)
            }
        }
    }
}

private val DigitsOnlyTransformation = InputTransformation {
    if (!asCharSequence().all { it.isDigit() }) revertAllChanges()
}

private fun formatDensityScalePercent(value: Float): String = "${value.roundToInt()}%"
