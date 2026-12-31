// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import navigation.Route
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.layerBackdrop
import top.yukonga.miuix.kmp.blur.rememberLayerBackdrop
import top.yukonga.miuix.kmp.glass.GlassAccordion
import top.yukonga.miuix.kmp.glass.GlassActionButtons
import top.yukonga.miuix.kmp.glass.GlassAlert
import top.yukonga.miuix.kmp.glass.GlassAreaChart
import top.yukonga.miuix.kmp.glass.GlassAvatar
import top.yukonga.miuix.kmp.glass.GlassBadgeOverlay
import top.yukonga.miuix.kmp.glass.GlassBannerSeverity
import top.yukonga.miuix.kmp.glass.GlassBarChart
import top.yukonga.miuix.kmp.glass.GlassBreadcrumbBar
import top.yukonga.miuix.kmp.glass.GlassButton
import top.yukonga.miuix.kmp.glass.GlassButtonStyle
import top.yukonga.miuix.kmp.glass.GlassCarousel
import top.yukonga.miuix.kmp.glass.GlassCheckbox
import top.yukonga.miuix.kmp.glass.GlassColorPicker
import top.yukonga.miuix.kmp.glass.GlassColorPickerLabels
import top.yukonga.miuix.kmp.glass.GlassComboBox
import top.yukonga.miuix.kmp.glass.GlassCommandItem
import top.yukonga.miuix.kmp.glass.GlassCommandPalette
import top.yukonga.miuix.kmp.glass.GlassConfirmationDialog
import top.yukonga.miuix.kmp.glass.GlassContextMenuItem
import top.yukonga.miuix.kmp.glass.GlassControlGroup
import top.yukonga.miuix.kmp.glass.GlassDatePicker
import top.yukonga.miuix.kmp.glass.GlassDialogAction
import top.yukonga.miuix.kmp.glass.GlassDisclosureGroup
import top.yukonga.miuix.kmp.glass.GlassDivider
import top.yukonga.miuix.kmp.glass.GlassDonutChart
import top.yukonga.miuix.kmp.glass.GlassDropZone
import top.yukonga.miuix.kmp.glass.GlassEditModeBar
import top.yukonga.miuix.kmp.glass.GlassEffectContainer
import top.yukonga.miuix.kmp.glass.GlassEmptyState
import top.yukonga.miuix.kmp.glass.GlassFilterChips
import top.yukonga.miuix.kmp.glass.GlassFormSection
import top.yukonga.miuix.kmp.glass.GlassFullScreenCover
import top.yukonga.miuix.kmp.glass.GlassFusionContainer
import top.yukonga.miuix.kmp.glass.GlassGauge
import top.yukonga.miuix.kmp.glass.GlassGroupBox
import top.yukonga.miuix.kmp.glass.GlassHeatmapChart
import top.yukonga.miuix.kmp.glass.GlassIconButton
import top.yukonga.miuix.kmp.glass.GlassInlinePicker
import top.yukonga.miuix.kmp.glass.GlassKeyHint
import top.yukonga.miuix.kmp.glass.GlassLabeledContent
import top.yukonga.miuix.kmp.glass.GlassLabeledTextField
import top.yukonga.miuix.kmp.glass.GlassLinearGauge
import top.yukonga.miuix.kmp.glass.GlassLink
import top.yukonga.miuix.kmp.glass.GlassListRow
import top.yukonga.miuix.kmp.glass.GlassMenuBar
import top.yukonga.miuix.kmp.glass.GlassMenuButton
import top.yukonga.miuix.kmp.glass.GlassMultiDatePicker
import top.yukonga.miuix.kmp.glass.GlassNotificationBanner
import top.yukonga.miuix.kmp.glass.GlassNumberPicker
import top.yukonga.miuix.kmp.glass.GlassNumericText
import top.yukonga.miuix.kmp.glass.GlassPagination
import top.yukonga.miuix.kmp.glass.GlassPicker
import top.yukonga.miuix.kmp.glass.GlassPopover
import top.yukonga.miuix.kmp.glass.GlassProgressView
import top.yukonga.miuix.kmp.glass.GlassPullToRefreshButton
import top.yukonga.miuix.kmp.glass.GlassRadioGroup
import top.yukonga.miuix.kmp.glass.GlassRangeSlider
import top.yukonga.miuix.kmp.glass.GlassRating
import top.yukonga.miuix.kmp.glass.GlassReorderList
import top.yukonga.miuix.kmp.glass.GlassScatterChart
import top.yukonga.miuix.kmp.glass.GlassScrollbar
import top.yukonga.miuix.kmp.glass.GlassSearchField
import top.yukonga.miuix.kmp.glass.GlassSearchScopeBar
import top.yukonga.miuix.kmp.glass.GlassSectionHeader
import top.yukonga.miuix.kmp.glass.GlassSectionIndexBar
import top.yukonga.miuix.kmp.glass.GlassSecureField
import top.yukonga.miuix.kmp.glass.GlassSegmentedPicker
import top.yukonga.miuix.kmp.glass.GlassSegmentedTabRow
import top.yukonga.miuix.kmp.glass.GlassSheet
import top.yukonga.miuix.kmp.glass.GlassSheetDetent
import top.yukonga.miuix.kmp.glass.GlassSkeleton
import top.yukonga.miuix.kmp.glass.GlassSlider
import top.yukonga.miuix.kmp.glass.GlassSparkline
import top.yukonga.miuix.kmp.glass.GlassStatusBanner
import top.yukonga.miuix.kmp.glass.GlassStatusDot
import top.yukonga.miuix.kmp.glass.GlassStatusState
import top.yukonga.miuix.kmp.glass.GlassStepper
import top.yukonga.miuix.kmp.glass.GlassSwipeRow
import top.yukonga.miuix.kmp.glass.GlassSymbols
import top.yukonga.miuix.kmp.glass.GlassTabRow
import top.yukonga.miuix.kmp.glass.GlassTable
import top.yukonga.miuix.kmp.glass.GlassTextEditor
import top.yukonga.miuix.kmp.glass.GlassTickSlider
import top.yukonga.miuix.kmp.glass.GlassTimePicker
import top.yukonga.miuix.kmp.glass.GlassTipView
import top.yukonga.miuix.kmp.glass.GlassToastHost
import top.yukonga.miuix.kmp.glass.GlassToggle
import top.yukonga.miuix.kmp.glass.GlassToggleButton
import top.yukonga.miuix.kmp.glass.GlassTokenField
import top.yukonga.miuix.kmp.glass.GlassToolbarOverflowMenu
import top.yukonga.miuix.kmp.glass.GlassTooltipBox
import top.yukonga.miuix.kmp.glass.GlassTopBlurBar
import top.yukonga.miuix.kmp.glass.GlassTreeNode
import top.yukonga.miuix.kmp.glass.GlassTreeView
import top.yukonga.miuix.kmp.glass.GlassVerticalSlider
import top.yukonga.miuix.kmp.glass.GlassWheelPicker
import top.yukonga.miuix.kmp.glass.LocalGlassChromeBackdrop
import top.yukonga.miuix.kmp.glass.glassFusionMember
import top.yukonga.miuix.kmp.glass.rememberGlassToastState
import top.yukonga.miuix.kmp.material.GlassSurfaceRole
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.theme.MiuixTheme
import kotlin.math.roundToInt

/**
 * Neutral component gallery: every visible text is placeholder copy ("选项 1", "按钮 1", …).
 * No iOS-only scenes are provided here; each section exposes a reusable, interactive component.
 */
@Composable
fun LiquidGlassCatalogPage(
    padding: PaddingValues,
) {
    val navigator = LocalNavigator.current
    val scope = rememberCoroutineScope()
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val pageBg = LiquidGlassTokens.pageBackground(isDark)
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    val backdrop = rememberLayerBackdrop()
    val toastState = rememberGlassToastState()
    val listState = rememberLazyListState()

    var toggleA by remember { mutableStateOf(false) }
    var toggleB by remember { mutableStateOf(true) }
    var toggleBtnA by remember { mutableStateOf(true) }
    var toggleBtnB by remember { mutableStateOf(false) }
    var checkA by remember { mutableStateOf(true) }
    var checkB by remember { mutableStateOf(false) }
    var radioIdx by remember { mutableIntStateOf(0) }
    var segIdx by remember { mutableIntStateOf(0) }
    var tabIdx by remember { mutableIntStateOf(0) }
    var segTabIdx by remember { mutableIntStateOf(0) }
    var copied by remember { mutableStateOf(false) }
    var pasted by remember { mutableStateOf(false) }
    var editing by remember { mutableStateOf(false) }
    var sliderVal by remember { mutableFloatStateOf(0.62f) }
    var volLevel by remember { mutableFloatStateOf(0.70f) }
    var brightLevel by remember { mutableFloatStateOf(0.54f) }
    var tickVal by remember { mutableIntStateOf(2) }
    var rangeStart by remember { mutableFloatStateOf(0.22f) }
    var rangeEnd by remember { mutableFloatStateOf(0.76f) }
    var stepper by remember { mutableIntStateOf(3) }

    var search by remember { mutableStateOf("") }
    var bottomSearch by remember { mutableStateOf("") }
    var scopeIdx by remember { mutableIntStateOf(0) }
    var labeledInput by remember { mutableStateOf("输入内容 1") }
    var password by remember { mutableStateOf("123456") }
    var editor by remember { mutableStateOf("输入内容") }
    var combo by remember { mutableStateOf("选项 1") }
    var tokens by remember { mutableStateOf(listOf("选项 1", "选项 2", "选项 3")) }

    var pickerIdx by remember { mutableIntStateOf(0) }
    var inlinePickerIdx by remember { mutableIntStateOf(1) }
    var wheelIdx by remember { mutableIntStateOf(1) }
    var numPicker by remember { mutableIntStateOf(12) }
    var pickedColor by remember { mutableStateOf(Color(0xFF3482FF)) }
    var selDay by remember { mutableIntStateOf(30) }
    var multiDays by remember { mutableStateOf(setOf(12, 18, 24, 30)) }
    var hour by remember { mutableIntStateOf(22) }
    var minute by remember { mutableIntStateOf(10) }
    var rating by remember { mutableIntStateOf(4) }
    var chipSel by remember { mutableStateOf(setOf(0)) }
    var pageIdx by remember { mutableIntStateOf(1) }
    var sectionIdx by remember { mutableIntStateOf(0) }
    var discOpen by remember { mutableStateOf(true) }
    var tableRow by remember { mutableIntStateOf(0) }
    var treeSel by remember { mutableStateOf<String?>("节点 2") }
    var reorderItems by remember { mutableStateOf(listOf("项目 1", "项目 2", "项目 3")) }
    var swipeItems by remember { mutableStateOf(listOf("项目 4", "项目 5")) }
    var refreshing by remember { mutableStateOf(false) }
    var editSelectedCount by remember { mutableIntStateOf(2) }
    var showTip by remember { mutableStateOf(true) }
    var renameDraft by remember { mutableStateOf("输入内容") }
    var fuseOffsetX by remember { mutableFloatStateOf(0f) }
    var fuseOffsetY by remember { mutableFloatStateOf(0f) }

    var showPopover by remember { mutableStateOf(false) }
    var showSheet by remember { mutableStateOf(false) }
    var showCover by remember { mutableStateOf(false) }
    var showAlert by remember { mutableStateOf(false) }
    var showConfirm by remember { mutableStateOf(false) }
    var showPalette by remember { mutableStateOf(false) }
    var showNotifyBanner by remember { mutableStateOf(false) }

    val scrollFraction by remember {
        derivedStateOf {
            val total = (listState.layoutInfo.totalItemsCount - 1).coerceAtLeast(1)
            (listState.firstVisibleItemIndex.toFloat() / total.toFloat()).coerceIn(0f, 1f)
        }
    }

    LaunchedEffect(refreshing) {
        if (refreshing) {
            delay(900)
            refreshing = false
            toastState.show("已刷新")
        }
    }

    // Every floating surface inside this page (popovers, menus, pickers) defaults to the page
    // backdrop through GlassEffectContainer; without this provider they fell back to opaque panels.
    GlassEffectContainer(
        modifier = Modifier
            .fillMaxSize()
            .background(pageBg),
        backdrop = backdrop,
    ) {
        LazyColumn(
            state = listState,
            modifier = Modifier
                .fillMaxSize()
                .layerBackdrop(backdrop)
                .background(pageBg),
            contentPadding = PaddingValues(
                start = 16.dp,
                end = 16.dp,
                top = padding.calculateTopPadding() + 62.dp,
                bottom = padding.calculateBottomPadding() + 92.dp,
            ),
            verticalArrangement = Arrangement.spacedBy(18.dp),
        ) {
            item {
                Column(Modifier.padding(start = 4.dp, top = 4.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text("组件库", fontSize = 32.sp, fontWeight = FontWeight.Bold, color = ink)
                    Text("此处文字均为占位内容", fontSize = 12.sp, color = muted)
                }
            }

            // 开关、滑块与选择控件
            item { GlassSectionHeader("开关与滑块") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text("选项 1", fontSize = 15.sp, color = ink)
                            GlassToggle(toggleA, { toggleA = it })
                        }
                        GlassDivider()
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text("选项 2", fontSize = 15.sp, color = ink)
                            GlassToggle(toggleB, { toggleB = it })
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            GlassToggleButton(toggleBtnA, { toggleBtnA = it }, "选项 3", icon = { c -> GlassSymbols.Volume(c, size = 15.dp) })
                            GlassToggleButton(toggleBtnB, { toggleBtnB = it }, "选项 4", icon = { c -> GlassSymbols.Heart(c, filled = toggleBtnB, size = 15.dp) })
                        }
                        GlassSegmentedPicker(listOf("选项 1", "选项 2", "选项 3"), segIdx, { segIdx = it })
                        GlassLabeledContent("滑块 1", value = "${(sliderVal * 100).roundToInt()}%")
                        GlassSlider(sliderVal, { sliderVal = it })
                        GlassLabeledContent("滑块 2", value = "$tickVal")
                        GlassTickSlider(tickVal, 5, { tickVal = it })
                        GlassLabeledContent("滑块 3", value = "${(rangeStart * 100).roundToInt()}% - ${(rangeEnd * 100).roundToInt()}%")
                        GlassRangeSlider(rangeStart, rangeEnd, { s, e ->
                            rangeStart = s
                            rangeEnd = e
                        })
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
                            horizontalArrangement = Arrangement.spacedBy(20.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            GlassVerticalSlider(brightLevel, { brightLevel = it }, icon = { c -> GlassSymbols.Sun(c, size = 20.dp) })
                            GlassVerticalSlider(volLevel, { volLevel = it }, icon = { c -> GlassSymbols.Volume(c, size = 20.dp) })
                            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                GlassCheckbox(checkA, { checkA = it }, label = "选项 5")
                                GlassCheckbox(checkB, { checkB = it }, label = "选项 6")
                                GlassRadioGroup(listOf("选项 1", "选项 2", "选项 3"), radioIdx, { radioIdx = it })
                            }
                        }
                    }
                }
            }

            // 按钮与操作
            item { GlassSectionHeader("按钮") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            GlassButton("按钮 1", onClick = { toastState.show("已点击 按钮 1") }, style = GlassButtonStyle.Glass, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("按钮 2", onClick = { toastState.show("已点击 按钮 2") }, style = GlassButtonStyle.GlassProminent, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("按钮 3", onClick = { toastState.show("已点击 按钮 3") }, style = GlassButtonStyle.Tinted, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("按钮 4", onClick = { toastState.show("已点击 按钮 4") }, style = GlassButtonStyle.Bordered, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassButton("按钮 5", onClick = { showAlert = true }, style = GlassButtonStyle.Destructive, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("按钮 6", onClick = {}, loading = true, style = GlassButtonStyle.Glass, contentPadding = PaddingValues(horizontal = 13.dp, vertical = 9.dp))
                            GlassMenuButton(
                                label = "菜单 1",
                                items = listOf(
                                    GlassContextMenuItem("菜单项 1", shortcut = "Ctrl+1") { toastState.show("已选择 菜单项 1") },
                                    GlassContextMenuItem("菜单项 2", shortcut = "Ctrl+2") { toastState.show("已选择 菜单项 2") },
                                    GlassContextMenuItem("菜单项 3", destructive = true, dividerAbove = true) { toastState.show("已选择 菜单项 3") },
                                ),
                            )
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassActionButtons.CopyButton(copied, { copied = !copied })
                            GlassActionButtons.PasteButton(pasted, { pasted = !pasted })
                            GlassActionButtons.ShareButton(onClick = { toastState.show("已点击按钮") })
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassActionButtons.EditButton(editing, { editing = !editing })
                            GlassActionButtons.RenameButton(onClick = { showAlert = true })
                            GlassTooltipBox("提示文字", null) {
                                GlassActionButtons.HelpButton(onClick = { toastState.show("已点击提示按钮") })
                            }
                            GlassActionButtons.CloseButton(onClick = { toastState.show("已点击关闭按钮") })
                        }
                        GlassControlGroup(
                            actions = listOf(
                                "按钮 7" to { toastState.show("已点击 按钮 7") },
                                "按钮 8" to { toastState.show("已点击 按钮 8") },
                                "按钮 9" to { toastState.show("已点击 按钮 9") },
                            ),
                        )
                        GlassLink("链接 1", onClick = { toastState.show("已点击 链接 1") })
                    }
                }
            }

            // 输入
            item { GlassSectionHeader("输入框") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        GlassSearchField(search, { search = it }, placeholder = "输入文字", showMicButton = true, onMicClick = { toastState.show("已点击按钮") })
                        GlassSearchScopeBar(listOf("选项 1", "选项 2", "选项 3"), scopeIdx, { scopeIdx = it })
                        GlassLabeledTextField(
                            value = labeledInput,
                            onValueChange = { labeledInput = it },
                            label = "标题 1",
                            helperText = "说明文字",
                            errorText = if (labeledInput.isBlank()) "请输入内容" else null,
                            maxLength = 24,
                        )
                        GlassSecureField(password, { password = it })
                        GlassTextEditor(editor, { editor = it }, minHeight = 72.dp, placeholder = "输入内容")
                        GlassComboBox(combo, { combo = it }, listOf("选项 1", "选项 2", "选项 3"))
                        GlassTokenField(tokens, { tokens = tokens + it }, { t -> tokens = tokens - t })
                    }
                }
            }

            // 选择器、进度与日期
            item { GlassSectionHeader("选择器") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassPicker(listOf("选项 1", "选项 2", "选项 3"), pickerIdx, { pickerIdx = it })
                            GlassRating(rating, { rating = it })
                        }
                        GlassColorPicker(
                            pickedColor,
                            { pickedColor = it },
                            labels = GlassColorPickerLabels(
                                title = "颜色",
                                presets = "预设色板",
                                hue = "色相",
                                saturation = "饱和度",
                                brightness = "明度",
                                alpha = "透明度",
                                hex = "十六进制颜色",
                                eyedropper = "吸管",
                                eyedropperHint = "点击色板取色",
                                red = "红",
                                green = "绿",
                                blue = "蓝",
                            ),
                        )
                        GlassInlinePicker(listOf("选项 1", "选项 2", "选项 3"), inlinePickerIdx, { inlinePickerIdx = it })
                        GlassWheelPicker(listOf("选项 1", "选项 2", "选项 3", "选项 4"), wheelIdx, { wheelIdx = it })
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassNumberPicker(numPicker, { numPicker = it }, 1..31, label = "数值")
                            GlassTimePicker(hour, minute, { h, m ->
                                hour = h
                                minute = m
                            }, hourLabel = "时", minuteLabel = "分")
                            GlassGauge(sliderVal * 100f, label = "进度", size = 76.dp)
                        }
                        GlassLinearGauge(sliderVal * 100f, label = "进度 2")
                        Row(horizontalArrangement = Arrangement.spacedBy(14.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassProgressView(progress = null, circular = true)
                            GlassProgressView(progress = sliderVal, modifier = Modifier.weight(1f))
                        }
                    }
                }
            }
            item {
                GlassDatePicker(
                    selDay,
                    { selDay = it },
                    weekdayLabels = listOf("日", "一", "二", "三", "四", "五", "六"),
                    monthTitle = { y, m -> "${y}年${m}月" },
                    previousMonthLabel = "上个月",
                    nextMonthLabel = "下个月",
                )
            }
            item {
                GlassMultiDatePicker(
                    multiDays,
                    { d -> multiDays = if (d in multiDays) multiDays - d else multiDays + d },
                    weekdayLabels = listOf("日", "一", "二", "三", "四", "五", "六"),
                    headerText = { y, m, count -> "${y}年${m}月 · 已选 $count 天" },
                )
            }

            // 容器合并
            item {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    GlassSectionHeader("容器合并", subtitle = "拖动方块靠近左侧按钮")
                    val fusionBackdrop = rememberLayerBackdrop()
                    val containerShape = LiquidSquircleShape(CornerSize(24.dp), LiquidGlassTokens.CornerSmoothing)
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(104.dp)
                            .clip(containerShape),
                    ) {
                        Box(
                            modifier = Modifier
                                .matchParentSize()
                                .layerBackdrop(fusionBackdrop)
                                .background(if (isDark) Color(0xFF1C1C1E) else Color(0xFFE8EAF0)),
                        ) {
                            Canvas(Modifier.fillMaxSize()) {
                                drawCircle(
                                    color = Color(0xFF3482FF).copy(alpha = 0.32f),
                                    radius = size.height * 0.72f,
                                    center = Offset(size.width * 0.28f, size.height * 0.50f),
                                )
                                drawCircle(
                                    color = Color(0xFF00BCD4).copy(alpha = 0.28f),
                                    radius = size.height * 0.68f,
                                    center = Offset(size.width * 0.66f, size.height * 0.54f),
                                )
                            }
                        }
                        GlassFusionContainer(
                            modifier = Modifier.matchParentSize(),
                            spacing = 30.dp,
                            backdrop = fusionBackdrop,
                            glass = GlassSurfaceRole.Chrome.toLiquidGlass(isDark).tint(
                                if (isDark) Color(0xFF717171).copy(alpha = 0.42f) else Color.White.copy(alpha = 0.52f),
                            ),
                        ) {
                            Box(
                                modifier = Modifier
                                    .align(Alignment.CenterStart)
                                    .offset(x = 32.dp)
                                    .size(width = 136.dp, height = 56.dp)
                                    .glassFusionMember(id = "left", cornerRadius = 28.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text("按钮 2", fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = ink)
                            }
                            Box(
                                modifier = Modifier
                                    .align(Alignment.CenterStart)
                                    .offset(x = 186.dp)
                                    .offset { IntOffset(fuseOffsetX.roundToInt(), fuseOffsetY.roundToInt()) }
                                    .size(60.dp)
                                    .glassFusionMember(id = "right", cornerRadius = 30.dp)
                                    .pointerInput(Unit) {
                                        detectDragGestures { change, dragAmount ->
                                            change.consume()
                                            fuseOffsetX = (fuseOffsetX + dragAmount.x).coerceIn(-120f, 240f)
                                            fuseOffsetY = (fuseOffsetY + dragAmount.y).coerceIn(-22f, 22f)
                                        }
                                    },
                                contentAlignment = Alignment.Center,
                            ) {
                                Text("拖动", fontSize = 12.sp, fontWeight = FontWeight.Medium, color = ink)
                            }
                        }
                    }
                }
            }

            // 标签、面包屑与索引
            item { GlassSectionHeader("标签与导航") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        GlassSegmentedTabRow(
                            tabs = listOf("选项 1", "选项 2", "选项 3"),
                            selectedIndex = segTabIdx,
                            onSelect = { segTabIdx = it },
                            backdrop = backdrop,
                        )
                        GlassTabRow(
                            tabs = listOf("选项 1", "选项 2", "选项 3"),
                            selectedIndex = tabIdx,
                            onSelect = { tabIdx = it },
                            backdrop = backdrop,
                        )
                        GlassBreadcrumbBar(listOf("一级", "二级", "三级"), { toastState.show("已点击 第 ${it + 1} 项") })
                        GlassSectionIndexBar(listOf("A", "B", "C", "D", "E", "F", "G", "H", "I"), sectionIdx, { sectionIdx = it })
                        GlassFilterChips(listOf("选项 1", "选项 2", "选项 3", "选项 4", "选项 5"), chipSel, { i -> chipSel = if (i in chipSel) chipSel - i else chipSel + i })
                        GlassEditModeBar(
                            selectedCount = editSelectedCount,
                            selectedCountLabel = { "已选 $it 项" },
                            selectAllLabel = "全选",
                            deleteLabel = "删除",
                            onSelectAll = { editSelectedCount = 6 },
                            onDelete = {
                                editSelectedCount = 0
                                toastState.show("已清空")
                            },
                        )
                    }
                }
            }

            // 提示与反馈
            item { GlassSectionHeader("提示与反馈") }
            item {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    GlassTipView(
                        visible = showTip,
                        title = "提示标题",
                        message = "说明文字",
                        actionLabel = "确定",
                        onAction = { showTip = false },
                        onDismiss = { showTip = false },
                    )
                    GlassStatusBanner("操作成功", GlassBannerSeverity.Success)
                    GlassFormSection(cornerRadius = 22.dp) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            GlassStatusDot(GlassStatusState.Online, "状态 1")
                            GlassStatusDot(GlassStatusState.Away, "状态 2")
                            GlassStatusDot(GlassStatusState.Busy, "状态 3")
                            GlassStatusDot(GlassStatusState.Offline, "状态 4")
                        }
                        GlassDivider()
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            GlassNumericText(stepper * 12, suffix = " 项")
                            GlassStepper(stepper, { stepper = it }, valueRange = 0..20)
                        }
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                        GlassBadgeOverlay(count = 7) { GlassAvatar("1") }
                        GlassPagination(pageCount = 4, currentPage = pageIdx, onPageChange = { pageIdx = it })
                    }
                }
            }

            // 容器、列表与图表
            item { GlassSectionHeader("容器与列表") }
            item {
                GlassGroupBox(
                    label = "分组 1",
                    icon = { c -> GlassSymbols.Sparkles(c, size = 15.dp) },
                ) {
                    GlassCarousel(
                        items = listOf(
                            "卡片 1" to "说明文字 1",
                            "卡片 2" to "说明文字 2",
                            "卡片 3" to "说明文字 3",
                        ),
                    )
                }
            }
            item {
                GlassDisclosureGroup("折叠分组 1", discOpen, { discOpen = it }) {
                    GlassLabeledContent("字段 1", value = "内容 1")
                    GlassDivider()
                    GlassLabeledContent("字段 2", value = "内容 2")
                }
            }
            item {
                GlassAccordion(
                    panels = listOf(
                        "标题 1" to { Text("说明文字 1", fontSize = 12.sp, color = muted) },
                        "标题 2" to { Text("说明文字 2", fontSize = 12.sp, color = muted) },
                    ),
                )
            }
            item {
                GlassFormSection(title = "图表", cornerRadius = 24.dp) {
                    GlassListRow("列表项 1", subtitle = "说明文字", trailingText = "内容 1", onClick = { toastState.show("已点击 列表项 1") })
                    GlassDivider()
                    Spacer(Modifier.height(8.dp))
                    GlassSparkline(listOf(0.4f, 0.7f, 0.55f, 0.9f, 0.85f, 1.0f), height = 32.dp)
                    Spacer(Modifier.height(10.dp))
                    GlassBarChart(listOf(32f, 58f, 44f, 82f, 70f, 94f), listOf("1", "2", "3", "4", "5", "6"), ruleMarkValue = 65f)
                    Spacer(Modifier.height(10.dp))
                    GlassAreaChart(listOf(18f, 42f, 36f, 65f, 58f, 88f, 76f))
                    Spacer(Modifier.height(10.dp))
                    GlassHeatmapChart(
                        listOf(
                            listOf(0.2f, 0.5f, 0.8f, 0.4f, 0.9f),
                            listOf(0.6f, 0.3f, 0.7f, 1.0f, 0.5f),
                            listOf(0.1f, 0.85f, 0.45f, 0.6f, 0.3f),
                        ),
                    )
                    Spacer(Modifier.height(10.dp))
                    GlassScatterChart(listOf(0.12f to 0.35f, 0.28f to 0.62f, 0.44f to 0.48f, 0.66f to 0.84f, 0.82f to 0.56f, 0.90f to 0.76f))
                    Spacer(Modifier.height(10.dp))
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                        GlassDonutChart(
                            listOf(42f to MiuixTheme.colorScheme.primary, 28f to Color(0xFF34C759), 30f to Color(0xFFFF9F0A)),
                            centerLabel = "100%",
                        )
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            GlassSkeleton(height = 12.dp)
                            GlassSkeleton(height = 12.dp, modifier = Modifier.fillMaxWidth(0.7f))
                        }
                    }
                }
            }
            item {
                GlassTable(
                    headers = listOf("列 1", "列 2", "列 3"),
                    rows = listOf(
                        listOf("内容 1", "内容 2", "内容 3"),
                        listOf("内容 4", "内容 5", "内容 6"),
                        listOf("内容 7", "内容 8", "内容 9"),
                    ),
                    selectedRowIndex = tableRow,
                    onRowClick = { tableRow = it },
                )
            }
            item {
                GlassFormSection(title = "树形结构", cornerRadius = 24.dp) {
                    GlassTreeView(
                        nodes = listOf(
                            GlassTreeNode(
                                "root",
                                "节点 1",
                                listOf(
                                    GlassTreeNode("optics", "节点 2"),
                                    GlassTreeNode("solid", "节点 3"),
                                    GlassTreeNode("chrome", "节点 4"),
                                ),
                            ),
                        ),
                        selectedId = treeSel,
                        onSelect = { treeSel = it.id },
                    )
                }
            }
            item {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    swipeItems.forEach { item ->
                        GlassSwipeRow(
                            title = item,
                            subtitle = "说明文字",
                            leadingActionLabel = "操作 1",
                            onLeadingAction = { toastState.show("已点击 操作 1") },
                            onAction = {
                                swipeItems = swipeItems - item
                                toastState.show("已点击 操作 2")
                            },
                        )
                    }
                    GlassReorderList(
                        items = reorderItems,
                        onMove = { from, to ->
                            val mutable = reorderItems.toMutableList()
                            val moved = mutable.removeAt(from)
                            mutable.add(to, moved)
                            reorderItems = mutable
                        },
                    )
                    GlassDropZone("拖放区域", "说明文字", onClick = { toastState.show("已点击 拖放区域") })
                    GlassEmptyState(
                        "暂无内容",
                        "说明文字",
                        actionText = "返回顶部",
                        onAction = { scope.launch { listState.animateScrollToItem(0) } },
                    )
                }
            }

            // 菜单与弹层
            item { GlassSectionHeader("菜单与弹层") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            GlassButton("按钮 10", onClick = { showSheet = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("按钮 11", onClick = { showCover = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("按钮 12", onClick = { showAlert = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("按钮 13", onClick = { showConfirm = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassButton("按钮 14", onClick = { showPopover = !showPopover }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("按钮 15", onClick = { showNotifyBanner = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("按钮 16", onClick = { showPalette = true }, style = GlassButtonStyle.Tinted, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassKeyHint("Ctrl+K")
                        }
                        GlassPopover(visible = showPopover, onDismissRequest = { showPopover = false }) {
                            Text("气泡标题", fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = ink)
                            Spacer(Modifier.height(4.dp))
                            Text("说明文字", fontSize = 12.sp, color = muted)
                        }
                        GlassMenuBar(
                            items = listOf(
                                "菜单 1" to listOf(GlassContextMenuItem("菜单项 1") { toastState.show("已选择 菜单项 1") }, GlassContextMenuItem("菜单项 2", shortcut = "Ctrl+S") { toastState.show("已选择 菜单项 2") }),
                                "菜单 2" to listOf(GlassContextMenuItem("菜单项 3") { toastState.show("已选择 菜单项 3") }),
                                "菜单 3" to listOf(GlassContextMenuItem("菜单项 4") { toastState.show("已选择 菜单项 4") }),
                            ),
                        )
                        GlassPullToRefreshButton(
                            refreshing = refreshing,
                            onRefresh = { refreshing = true },
                            idleLabel = "下拉刷新",
                            refreshingLabel = "正在刷新",
                        )
                    }
                }
            }
        }

        // 顶栏：返回、更多与命令入口
        GlassTopBlurBar(
            backdrop = backdrop,
            modifier = Modifier.align(Alignment.TopCenter),
            blurRadius = 22f,
            showDivider = listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 8,
        ) {
            val chromeBackdrop = LocalGlassChromeBackdrop.current ?: backdrop
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = padding.calculateTopPadding() + 8.dp, bottom = 10.dp, start = 16.dp, end = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                GlassIconButton(
                    onClick = {
                        // A direct catalog launch (e.g. shot_page) has a single-entry back stack;
                        // never leave the top-left back control as a no-op.
                        if (navigator.backStackSize() > 1) navigator.pop() else navigator.replace(Route.Main)
                    },
                    backdrop = chromeBackdrop,
                    contentDescription = "返回",
                    size = 44.dp,
                ) {
                    GlassSymbols.ChevronLeft(color = ink, size = 20.dp)
                }
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                    GlassToolbarOverflowMenu(
                        backdrop = chromeBackdrop,
                        menuBackdrop = backdrop,
                        actionSize = 44.dp,
                        items = listOf(
                            GlassContextMenuItem("菜单项 1") { showSheet = true },
                            GlassContextMenuItem("菜单项 2") { showCover = true },
                            GlassContextMenuItem("菜单项 3") { showNotifyBanner = true },
                        ),
                        trigger = { open ->
                            GlassIconButton(
                                onClick = open,
                                backdrop = chromeBackdrop,
                                contentDescription = "更多操作",
                                size = 44.dp,
                            ) {
                                GlassSymbols.More(color = ink, size = 20.dp)
                            }
                        },
                    )
                    GlassIconButton(
                        onClick = { showPalette = true },
                        backdrop = chromeBackdrop,
                        contentDescription = "打开命令列表",
                        size = 44.dp,
                    ) {
                        GlassSymbols.Plus(color = ink, size = 20.dp)
                    }
                }
            }
        }

        GlassNotificationBanner(
            visible = showNotifyBanner,
            title = "通知标题",
            body = "通知内容",
            onDismiss = { showNotifyBanner = false },
            timestamp = "刚刚",
            backdrop = backdrop,
            modifier = Modifier
                .align(Alignment.TopCenter)
                .padding(top = padding.calculateTopPadding() + 58.dp),
        )

        // 底部搜索栏
        Row(
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .fillMaxWidth()
                .padding(start = 18.dp, end = 18.dp, bottom = padding.calculateBottomPadding() + 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            GlassSearchField(
                value = bottomSearch,
                onValueChange = { bottomSearch = it },
                placeholder = "搜索",
                backdrop = backdrop,
                floatingGlass = true,
                showMicButton = true,
                onMicClick = { toastState.show("已点击按钮") },
                modifier = Modifier.weight(1f).height(48.dp),
            )
            GlassIconButton(onClick = { showSheet = true }, backdrop = backdrop, contentDescription = "打开面板 1", size = 48.dp) {
                GlassSymbols.EditSquare(color = ink, size = 18.dp)
            }
        }

        GlassScrollbar(
            scrollFraction = scrollFraction,
            thumbFraction = 0.20f,
            visible = listState.isScrollInProgress,
            height = 240.dp,
            modifier = Modifier.align(Alignment.CenterEnd).padding(end = 3.dp),
        )

        GlassToastHost(
            state = toastState,
            backdrop = backdrop,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .padding(bottom = padding.calculateBottomPadding() + 72.dp, start = 16.dp, end = 16.dp),
        )

        GlassSheet(
            visible = showSheet,
            onDismissRequest = { showSheet = false },
            title = "选择项",
            detent = GlassSheetDetent.Medium,
            backdrop = backdrop,
            doneLabel = "完成",
        ) {
            Text("内容区域", fontSize = 13.sp, color = muted)
            Spacer(Modifier.height(14.dp))
            GlassSlider(sliderVal, { sliderVal = it }, backdrop = backdrop)
        }
        GlassFullScreenCover(
            visible = showCover,
            title = "页面 1",
            onDismissRequest = { showCover = false },
            backdrop = backdrop,
        ) {
            Text("内容区域", fontSize = 14.sp, color = muted)
            Spacer(Modifier.height(16.dp))
            GlassButton("关闭", onClick = { showCover = false }, style = GlassButtonStyle.GlassProminent)
        }
        GlassAlert(
            visible = showAlert,
            title = "对话框 1",
            message = "说明文字",
            confirmText = "确定",
            cancelText = "取消",
            inputValue = renameDraft,
            onInputValueChange = { renameDraft = it },
            inputPlaceholder = "请输入内容",
            onConfirm = { toastState.show("已确定") },
            onDismissRequest = { showAlert = false },
            backdrop = backdrop,
        )
        GlassConfirmationDialog(
            visible = showConfirm,
            title = "选择操作",
            actions = listOf(
                GlassDialogAction("操作 1") { toastState.show("已点击 操作 1") },
                GlassDialogAction("操作 2") { toastState.show("已点击 操作 2") },
                GlassDialogAction("操作 3", destructive = true) { toastState.show("已点击 操作 3") },
            ),
            onDismissRequest = { showConfirm = false },
            backdrop = backdrop,
            cancelText = "取消",
        )
        GlassCommandPalette(
            visible = showPalette,
            commands = listOf(
                GlassCommandItem("sheet", "打开面板 1", "操作 1") { showSheet = true },
                GlassCommandItem("cover", "打开页面 1", "操作 2") { showCover = true },
                GlassCommandItem("alert", "打开对话框 1", "操作 3") { showAlert = true },
                GlassCommandItem("notify", "显示通知", "操作 4") { showNotifyBanner = true },
            ),
            onDismissRequest = { showPalette = false },
            backdrop = backdrop,
            placeholder = "搜索命令",
            emptyText = "未找到匹配项",
        )
    }
}
