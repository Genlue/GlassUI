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
import androidx.compose.foundation.text.input.rememberTextFieldState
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
import androidx.compose.ui.graphics.graphicsLayer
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
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.glass.GlassAreaChart
import top.yukonga.glassui.kmp.glass.GlassBannerSeverity
import top.yukonga.glassui.kmp.glass.GlassBarChart
import top.yukonga.glassui.kmp.glass.GlassButton
import top.yukonga.glassui.kmp.glass.GlassButtonStyle
import top.yukonga.glassui.kmp.glass.GlassColorPicker
import top.yukonga.glassui.kmp.glass.GlassColorPickerLabels
import top.yukonga.glassui.kmp.glass.GlassContextMenuItem
import top.yukonga.glassui.kmp.glass.GlassControlGroup
import top.yukonga.glassui.kmp.glass.GlassDatePicker
import top.yukonga.glassui.kmp.glass.GlassDialogAction
import top.yukonga.glassui.kmp.glass.GlassDisclosureGroup
import top.yukonga.glassui.kmp.glass.GlassDivider
import top.yukonga.glassui.kmp.glass.GlassDonutChart
import top.yukonga.glassui.kmp.glass.GlassDropZone
import top.yukonga.glassui.kmp.glass.GlassEffectContainer
import top.yukonga.glassui.kmp.glass.GlassEmptyState
import top.yukonga.glassui.kmp.glass.GlassFormSection
import top.yukonga.glassui.kmp.glass.GlassFusionContainer
import top.yukonga.glassui.kmp.glass.GlassGauge
import top.yukonga.glassui.kmp.glass.GlassGroupBox
import top.yukonga.glassui.kmp.glass.GlassHeatmapChart
import top.yukonga.glassui.kmp.glass.GlassIconButton
import top.yukonga.glassui.kmp.glass.GlassInlinePicker
import top.yukonga.glassui.kmp.glass.GlassLabeledContent
import top.yukonga.glassui.kmp.glass.GlassLinearGauge
import top.yukonga.glassui.kmp.glass.GlassLink
import top.yukonga.glassui.kmp.glass.GlassListRow
import top.yukonga.glassui.kmp.glass.GlassMenuButton
import top.yukonga.glassui.kmp.glass.GlassMultiDatePicker
import top.yukonga.glassui.kmp.glass.GlassNumberPicker
import top.yukonga.glassui.kmp.glass.GlassPicker
import top.yukonga.glassui.kmp.glass.GlassProgressView
import top.yukonga.glassui.kmp.glass.GlassPullToRefreshButton
import top.yukonga.glassui.kmp.glass.GlassReorderList
import top.yukonga.glassui.kmp.glass.GlassScene
import top.yukonga.glassui.kmp.glass.GlassScatterChart
import top.yukonga.glassui.kmp.glass.GlassSearchField
import top.yukonga.glassui.kmp.glass.GlassSearchScopeBar
import top.yukonga.glassui.kmp.glass.GlassSectionHeader
import top.yukonga.glassui.kmp.glass.GlassSecureField
import top.yukonga.glassui.kmp.glass.GlassSegmentedPicker
import top.yukonga.glassui.kmp.glass.GlassSegmentedTabRow
import top.yukonga.glassui.kmp.glass.GlassSheetDetent
import top.yukonga.glassui.kmp.glass.GlassSlider
import top.yukonga.glassui.kmp.glass.GlassSparkline
import top.yukonga.glassui.kmp.glass.GlassStatusState
import top.yukonga.glassui.kmp.glass.GlassStepper
import top.yukonga.glassui.kmp.glass.GlassSwipeRow
import top.yukonga.glassui.kmp.glass.GlassTabRow
import top.yukonga.glassui.kmp.glass.GlassTable
import top.yukonga.glassui.kmp.glass.GlassTextEditor
import top.yukonga.glassui.kmp.glass.GlassTextField
import top.yukonga.glassui.kmp.glass.GlassTimePicker
import top.yukonga.glassui.kmp.glass.GlassToggle
import top.yukonga.glassui.kmp.glass.GlassToolbarOverflowMenu
import top.yukonga.glassui.kmp.glass.GlassTooltipBox
import top.yukonga.glassui.kmp.glass.GlassIconSize
import top.yukonga.glassui.kmp.glass.GlassTopBar
import top.yukonga.glassui.kmp.glass.GlassType
import top.yukonga.glassui.kmp.glass.GlassTreeNode
import top.yukonga.glassui.kmp.glass.GlassTreeView
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Add
import top.yukonga.glassui.kmp.icon.symbol.Edit
import top.yukonga.glassui.kmp.icon.symbol.MagicWand
import top.yukonga.glassui.kmp.icon.symbol.More
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.glass.GlassWheelPicker
import top.yukonga.glassui.kmp.glass.glassAlert
import top.yukonga.glassui.kmp.glass.glassConfirmationDialog
import top.yukonga.glassui.kmp.glass.glassFullScreenCover
import top.yukonga.glassui.kmp.glass.glassFusionMember
import top.yukonga.glassui.kmp.glass.glassPopover
import top.yukonga.glassui.kmp.glass.glassSheet
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.theme.GlassTheme
import kotlin.math.roundToInt

/** Neutral SwiftUI-aligned component gallery. All visible strings are placeholder copy. */
@Composable
fun LiquidGlassCatalogPage(
    padding: PaddingValues,
    isTabRoot: Boolean = false,
) {
    val navigator = LocalNavigator.current
    val scope = rememberCoroutineScope()
    val isDark = GlassTheme.colorScheme.background.luminance() < 0.5f
    val pageBg = LiquidGlassTokens.pageBackground(isDark)
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    val listState = rememberLazyListState()

    var lastAction by remember { mutableStateOf("暂无操作") }
    var toggleA by remember { mutableStateOf(false) }
    var toggleB by remember { mutableStateOf(true) }
    var sliderVal by remember { mutableFloatStateOf(0.62f) }
    var stepper by remember { mutableIntStateOf(3) }
    var segIdx by remember { mutableIntStateOf(0) }
    val search = rememberTextFieldState("")
    val bottomSearch = rememberTextFieldState("")
    var scopeIdx by remember { mutableIntStateOf(0) }
    val labeledInputState = rememberTextFieldState("输入内容 1")
    val password = rememberTextFieldState("123456")
    val editor = rememberTextFieldState("输入内容")
    var pickerIdx by remember { mutableIntStateOf(0) }
    var inlinePickerIdx by remember { mutableIntStateOf(1) }
    var wheelIdx by remember { mutableIntStateOf(1) }
    var numPicker by remember { mutableIntStateOf(12) }
    var pickedColor by remember { mutableStateOf(Color(0xFF3482FF)) }
    var selDay by remember { mutableIntStateOf(30) }
    var multiDays by remember { mutableStateOf(setOf(12, 18, 24, 30)) }
    var hour by remember { mutableIntStateOf(22) }
    var minute by remember { mutableIntStateOf(10) }
    var segTabIdx by remember { mutableIntStateOf(0) }
    var tabIdx by remember { mutableIntStateOf(0) }
    var discOpen by remember { mutableStateOf(true) }
    var tableRow by remember { mutableIntStateOf(0) }
    var treeSel by remember { mutableStateOf<String?>("节点 2") }
    var reorderItems by remember { mutableStateOf(listOf("项目 1", "项目 2", "项目 3")) }
    var swipeItems by remember { mutableStateOf(listOf("项目 4", "项目 5")) }
    var refreshing by remember { mutableStateOf(false) }
    var renameDraft by remember { mutableStateOf("输入内容") }
    var fuseOffsetX by remember { mutableFloatStateOf(0f) }
    var fuseOffsetY by remember { mutableFloatStateOf(0f) }
    var showPopover by remember { mutableStateOf(false) }
    var showSheet by remember { mutableStateOf(false) }
    var showCover by remember { mutableStateOf(false) }
    var showAlert by remember { mutableStateOf(false) }
    var showConfirm by remember { mutableStateOf(false) }

    LaunchedEffect(refreshing) {
        if (refreshing) {
            delay(900)
            refreshing = false
            lastAction = "已刷新"
        }
    }

    GlassScene(
        modifier = Modifier.fillMaxSize().background(pageBg),
        pageContent = {
        LazyColumn(
            state = listState,
            modifier = Modifier
                .fillMaxSize()
                .background(pageBg)
                .glassSheet(
                    visible = showSheet,
                    onDismissRequest = { showSheet = false },
                    title = "选择项",
                    detent = GlassSheetDetent.Medium,
                    doneLabel = "完成",
                ) {
                    Text("内容区域", fontSize = 13.sp, color = muted)
                    Spacer(Modifier.height(14.dp))
                    GlassSlider(sliderVal, { sliderVal = it })
                }
                .glassFullScreenCover(
                    visible = showCover,
                    title = "页面 1",
                    onDismissRequest = { showCover = false },
                ) {
                    Text("内容区域", fontSize = 14.sp, color = muted)
                    Spacer(Modifier.height(16.dp))
                    GlassButton("关闭", onClick = { showCover = false }, style = GlassButtonStyle.GlassProminent)
                }
                .glassAlert(
                    visible = showAlert,
                    title = "对话框 1",
                    message = "说明文字",
                    confirmText = "确定",
                    cancelText = "取消",
                    inputValue = renameDraft,
                    onInputValueChange = { renameDraft = it },
                    inputPlaceholder = "请输入内容",
                    onConfirm = { lastAction = "已确定" },
                    onDismissRequest = { showAlert = false },
                )
                .glassConfirmationDialog(
                    visible = showConfirm,
                    title = "选择操作",
                    actions = listOf(
                        GlassDialogAction("操作 1") { lastAction = "已点击 操作 1" },
                        GlassDialogAction("操作 2") { lastAction = "已点击 操作 2" },
                        GlassDialogAction("操作 3", destructive = true) { lastAction = "已点击 操作 3" },
                    ),
                    onDismissRequest = { showConfirm = false },
                    cancelText = "取消",
                ),
            contentPadding = PaddingValues(
                start = 16.dp,
                end = 16.dp,
                top = padding.calculateTopPadding() + 62.dp,
                bottom = padding.calculateBottomPadding() + if (isTabRoot) 24.dp else 92.dp,
            ),
            verticalArrangement = Arrangement.spacedBy(18.dp),
        ) {
            item {
                Column(Modifier.padding(start = 4.dp, top = 4.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(if (isTabRoot) "组件" else "组件库", style = GlassType.LargeTitle, color = ink)
                    Text("此处文字均为占位内容", style = GlassType.Footnote, color = muted)
                    Text("操作反馈：$lastAction", style = GlassType.Footnote, color = muted)
                }
            }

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
                        GlassSegmentedPicker(listOf("选项 1", "选项 2", "选项 3"), segIdx, { segIdx = it })
                        GlassLabeledContent("滑块 1", value = "${(sliderVal * 100).roundToInt()}%")
                        GlassSlider(sliderVal, { sliderVal = it })
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text("数值 1", fontSize = 15.sp, color = ink)
                            GlassStepper(stepper, { stepper = it }, valueRange = 0..20)
                        }
                    }
                }
            }

            item { GlassSectionHeader("按钮") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            GlassButton("按钮 1", onClick = { lastAction = "已点击 按钮 1" }, style = GlassButtonStyle.Glass, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("按钮 2", onClick = { lastAction = "已点击 按钮 2" }, style = GlassButtonStyle.GlassProminent, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("按钮 3", onClick = { lastAction = "已点击 按钮 3" }, style = GlassButtonStyle.Tinted, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("按钮 4", onClick = { lastAction = "已点击 按钮 4" }, style = GlassButtonStyle.Bordered, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassButton("按钮 5", onClick = { showAlert = true }, style = GlassButtonStyle.Destructive, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("按钮 6", onClick = {}, loading = true, style = GlassButtonStyle.Glass, contentPadding = PaddingValues(horizontal = 13.dp, vertical = 9.dp))
                            GlassMenuButton(
                                label = "菜单 1",
                                items = listOf(
                                    GlassContextMenuItem("菜单项 1") { lastAction = "已选择 菜单项 1" },
                                    GlassContextMenuItem("菜单项 2") { lastAction = "已选择 菜单项 2" },
                                    GlassContextMenuItem("菜单项 3", destructive = true, dividerAbove = true) { lastAction = "已选择 菜单项 3" },
                                ),
                            )
                        }
                        GlassControlGroup(
                            actions = listOf(
                                "按钮 7" to { lastAction = "已点击 按钮 7" },
                                "按钮 8" to { lastAction = "已点击 按钮 8" },
                                "按钮 9" to { lastAction = "已点击 按钮 9" },
                            ),
                        )
                        GlassLink("链接 1", onClick = { lastAction = "已点击 链接 1" })
                    }
                }
            }

            item { GlassSectionHeader("输入框") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        GlassSearchField(state = search, placeholder = "输入文字", showMicButton = true, onMicClick = { lastAction = "已点击按钮" })
                        GlassSearchScopeBar(listOf("选项 1", "选项 2", "选项 3"), scopeIdx, { scopeIdx = it })
                        GlassTextField(
                            state = labeledInputState,
                            placeholder = "标题 1",
                        )
                        GlassSecureField(state = password)
                        GlassTextEditor(state = editor, minHeight = 72.dp, placeholder = "输入内容")
                    }
                }
            }

            item { GlassSectionHeader("选择器") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        GlassPicker(listOf("选项 1", "选项 2", "选项 3"), pickerIdx, { pickerIdx = it })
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

            item {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    GlassSectionHeader("容器合并", subtitle = "拖动方块靠近左侧按钮")
                    val containerShape = LiquidSquircleShape(CornerSize(24.dp), LiquidGlassTokens.CornerSmoothing)
                    GlassScene(
                        modifier = Modifier.fillMaxWidth().height(104.dp).clip(containerShape),
                        pageContent = {
                            Box(
                                modifier = Modifier
                                    .matchParentSize()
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
                        },
                        overlayContent = {
                            GlassFusionContainer(
                                modifier = Modifier.matchParentSize(),
                                spacing = 30.dp,
                                glass = GlassSurfaceRole.Chrome.toGlassEffect().tint(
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
                        },
                    )
                }
            }

            item { GlassSectionHeader("标签") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        GlassSegmentedTabRow(
                            tabs = listOf("选项 1", "选项 2", "选项 3"),
                            selectedIndex = segTabIdx,
                            onSelect = {
                                segTabIdx = it
                                lastAction = "已选择 选项 ${it + 1}"
                            },
                        )
                        GlassTabRow(
                            tabs = listOf("选项 1", "选项 2", "选项 3"),
                            selectedIndex = tabIdx,
                            onSelect = {
                                tabIdx = it
                                lastAction = "已选择 选项 ${it + 1}"
                            },
                        )
                    }
                }
            }

            item { GlassSectionHeader("容器与列表") }
            item {
                GlassGroupBox(
                    label = "分组 1",
                    icon = { c ->
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.MagicWand),
                            contentDescription = null,
                            tint = c,
                            modifier = Modifier.size(GlassIconSize.ListRow),
                        )
                    },
                ) {
                    GlassLabeledContent("字段 1", value = "内容 1")
                    GlassDivider()
                    GlassLabeledContent("字段 2", value = "内容 2")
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
                GlassFormSection(title = "图表", cornerRadius = 24.dp) {
                    GlassListRow("列表项 1", subtitle = "说明文字", trailingText = "内容 1", onClick = { lastAction = "已点击 列表项 1" })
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
                    GlassDonutChart(
                        listOf(42f to GlassTheme.colorScheme.primary, 28f to Color(0xFF34C759), 30f to Color(0xFFFF9F0A)),
                        centerLabel = "100%",
                    )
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
                            onLeadingAction = { lastAction = "已点击 操作 1" },
                            onAction = {
                                swipeItems = swipeItems - item
                                lastAction = "已点击 操作 2"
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
                    GlassPullToRefreshButton(
                        refreshing = refreshing,
                        onRefresh = { refreshing = true },
                        idleLabel = "下拉刷新",
                        refreshingLabel = "正在刷新",
                    )
                    GlassDropZone("拖放区域", "说明文字", onClick = { lastAction = "已点击 拖放区域" })
                    GlassEmptyState(
                        "暂无内容",
                        "说明文字",
                        actionText = "返回顶部",
                        onAction = { scope.launch { listState.animateScrollToItem(0) } },
                    )
                }
            }

            item { GlassSectionHeader("菜单与弹层") }
            item {
                GlassFormSection(cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            GlassButton("按钮 10", onClick = { showSheet = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("按钮 11", onClick = { showCover = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("按钮 12", onClick = { showAlert = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            GlassButton("按钮 13", onClick = { showConfirm = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton(
                                text = "气泡",
                                onClick = { showPopover = !showPopover },
                                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp),
                                modifier = Modifier.glassPopover(
                                    visible = showPopover,
                                    onDismissRequest = { showPopover = false },
                                ) {
                                    Text("气泡标题", fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = ink)
                                    Spacer(Modifier.height(4.dp))
                                    Text("说明文字", fontSize = 12.sp, color = muted)
                                },
                            )
                        }
                    }
                }
            }
        }
        },
        overlayContent = {
        GlassEffectContainer(
            modifier = Modifier.fillMaxSize(),
        ) {
        val scrolledPastTitle by remember {
            derivedStateOf { listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 72 }
        }
        GlassTopBar(
            title = if (isTabRoot) "组件" else "组件库",
            modifier = Modifier.align(Alignment.TopCenter),
            blurRadius = 22f,
            showDivider = listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 8,
            titleAlpha = { if (isTabRoot) (if (scrolledPastTitle) 1f else 0f) else 1f },
            applyDefaultInsets = false,
            contentPadding = PaddingValues(
                start = 12.dp,
                end = 12.dp,
                top = padding.calculateTopPadding() + 6.dp,
                bottom = 8.dp,
            ),
            onBack = if (!isTabRoot) {
                {
                    if (navigator.backStackSize() > 1) navigator.pop() else navigator.replace(Route.Main)
                }
            } else {
                null
            },
            trailing = {
                Box {
                    GlassToolbarOverflowMenu(
                        actionSize = GlassIconSize.TouchTarget,
                        items = listOf(
                            GlassContextMenuItem("菜单项 1") { showSheet = true },
                            GlassContextMenuItem("菜单项 2") { showCover = true },
                            GlassContextMenuItem("菜单项 3") { showAlert = true },
                        ),
                        trigger = { open ->
                            GlassIconButton(
                                onClick = open,
                                contentDescription = "更多操作",
                                size = GlassIconSize.TouchTarget,
                            ) {
                                Icon(
                                    painter = rememberSymbolPainter(GlassIcons.Symbol.More),
                                    contentDescription = null,
                                    tint = ink,
                                    modifier = Modifier.size(GlassIconSize.Toolbar).graphicsLayer { rotationZ = 90f },
                                )
                            }
                        },
                    )
                }
                GlassIconButton(
                    onClick = { showSheet = true },
                    contentDescription = "打开面板 1",
                    size = GlassIconSize.TouchTarget,
                ) {
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.Add),
                        contentDescription = null,
                        tint = ink,
                        modifier = Modifier.size(GlassIconSize.Toolbar),
                    )
                }
            },
        )

        if (!isTabRoot) {
            Row(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .fillMaxWidth()
                    .padding(start = 18.dp, end = 18.dp, bottom = padding.calculateBottomPadding() + 14.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                GlassSearchField(
                    state = bottomSearch,
                    placeholder = "搜索",
                    floatingGlass = true,
                    showMicButton = true,
                    onMicClick = { lastAction = "已点击按钮" },
                    modifier = Modifier.weight(1f).height(48.dp),
                )
                GlassIconButton(onClick = { showSheet = true }, contentDescription = "打开面板 1", size = 48.dp) {
                    Icon(
                        painter = rememberSymbolPainter(GlassIcons.Symbol.Edit),
                        contentDescription = null,
                        tint = ink,
                        modifier = Modifier.size(GlassIconSize.Toolbar),
                    )
                }
            }
        }
        }
        },
    )
}
