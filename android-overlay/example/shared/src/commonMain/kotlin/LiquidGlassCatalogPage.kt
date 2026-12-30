// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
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
import androidx.compose.foundation.shape.RoundedCornerShape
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
import top.yukonga.miuix.kmp.glass.GlassDesktopWidget
import top.yukonga.miuix.kmp.glass.GlassDialogAction
import top.yukonga.miuix.kmp.glass.GlassDisclosureGroup
import top.yukonga.miuix.kmp.glass.GlassDivider
import top.yukonga.miuix.kmp.glass.GlassDonutChart
import top.yukonga.miuix.kmp.glass.GlassDropZone
import top.yukonga.miuix.kmp.glass.GlassDynamicIslandBanner
import top.yukonga.miuix.kmp.glass.GlassEditModeBar
import top.yukonga.miuix.kmp.glass.GlassEmptyState
import top.yukonga.miuix.kmp.glass.GlassFileImporter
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
import top.yukonga.miuix.kmp.glass.GlassNavigationStackDemo
import top.yukonga.miuix.kmp.glass.GlassNotificationBanner
import top.yukonga.miuix.kmp.glass.GlassNumberPicker
import top.yukonga.miuix.kmp.glass.GlassNumericText
import top.yukonga.miuix.kmp.glass.GlassPagination
import top.yukonga.miuix.kmp.glass.GlassPhotosPicker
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
import top.yukonga.miuix.kmp.glass.GlassShareSheet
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
import top.yukonga.miuix.kmp.glass.GlassTabBarAccessory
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
import top.yukonga.miuix.kmp.glass.GlassVirtualGrid
import top.yukonga.miuix.kmp.glass.GlassWheelPicker
import top.yukonga.miuix.kmp.glass.LocalGlassChromeBackdrop
import top.yukonga.miuix.kmp.glass.glassEffect
import top.yukonga.miuix.kmp.glass.glassFusionMember
import top.yukonga.miuix.kmp.glass.rememberGlassToastState
import top.yukonga.miuix.kmp.material.GlassSurfaceRole
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.material.LocalAppearsActive
import top.yukonga.miuix.kmp.material.LocalReduceTransparency
import top.yukonga.miuix.kmp.theme.MiuixTheme
import ui.KeyColors
import kotlin.math.roundToInt

/**
 * Full 1:1 SwiftUI 27 component showcase using authentic iOS 27 visual hierarchy:
 * - Clean `#F2F2F7` light / `#000000` dark system backdrop.
 * - Pure solid `#FFFFFF` / `#1C1C1E` continuous-rounded cards with hairline inset dividers.
 * - Liquid Glass (`AppleGlass-17` highlight + side dark lines) strictly on floating chrome,
 *   overlays, active press-to-glassify lenses, and the GPU `smin` fusion container.
 * - **SHOWCASE SAFETY**: Component previews never mutate global theme parameters; the single
 *   exception is the 「玻璃通透度（全局）」 slider, which drives the global clarity knob
 *   (`AppState.glassClarity` → `GlassUITheme`) just like Windows' 参数调节 page.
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
    val appState = LocalAppState.current
    val updateAppState = LocalUpdateAppState.current

    // Purely local showcase demo states (global appearance is wired through AppState below)
    var airplaneMode by remember { mutableStateOf(false) }
    var wifiOn by remember { mutableStateOf(true) }
    var demoDarkPreview by remember { mutableStateOf(isDark) }
    var demoAccentIdx by remember { mutableIntStateOf(0) }

    var sliderVal by remember { mutableFloatStateOf(0.62f) }
    var volLevel by remember { mutableFloatStateOf(0.70f) }
    var brightLevel by remember { mutableFloatStateOf(0.54f) }
    var tickVal by remember { mutableIntStateOf(2) }
    var rangeStart by remember { mutableFloatStateOf(0.22f) }
    var rangeEnd by remember { mutableFloatStateOf(0.76f) }
    var segIdx by remember { mutableIntStateOf(0) }
    var toggleBtnA by remember { mutableStateOf(true) }
    var toggleBtnB by remember { mutableStateOf(false) }
    var checkA by remember { mutableStateOf(true) }
    var checkB by remember { mutableStateOf(false) }
    var radioIdx by remember { mutableIntStateOf(0) }
    var copied by remember { mutableStateOf(false) }
    var pasted by remember { mutableStateOf(false) }
    var editing by remember { mutableStateOf(false) }
    var editSelectedCount by remember { mutableIntStateOf(2) }

    var search by remember { mutableStateOf("") }
    var bottomSearch by remember { mutableStateOf("") }
    var scopeIdx by remember { mutableIntStateOf(0) }
    var labeledInput by remember { mutableStateOf("GlassUI") }
    var password by remember { mutableStateOf("SwiftUI27") }
    var editor by remember { mutableStateOf("玻璃仅用于悬浮铬层，内容保持纯净实体高可读表面。") }
    var combo by remember { mutableStateOf("iOS 27") }
    var tokens by remember { mutableStateOf(listOf("AppleGlass-17", "纯实体卡片", "smin融球")) }

    var stepper by remember { mutableIntStateOf(3) }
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
    var treeSel by remember { mutableStateOf<String?>("optics") }
    var reorderItems by remember { mutableStateOf(listOf("AppleGlass-17 高光与黑线", "纯净实体卡片", "悬浮底栏折射")) }
    var swipeItems by remember { mutableStateOf(listOf("通知横幅 · 左滑删除 / 右滑置顶", "缓存文件 · 左滑清理 / 右滑归档")) }
    var refreshing by remember { mutableStateOf(false) }

    var showTip by remember { mutableStateOf(true) }
    var islandExpanded by remember { mutableStateOf(false) }
    var miniPlaying by remember { mutableStateOf(true) }
    var selectedPhotos by remember { mutableStateOf(setOf(0, 2)) }
    var renameDraft by remember { mutableStateOf("GlassUI-Component") }

    var fuseOffsetX by remember { mutableFloatStateOf(0f) }
    var fuseOffsetY by remember { mutableFloatStateOf(0f) }

    var showPopover by remember { mutableStateOf(false) }
    var showSheet by remember { mutableStateOf(false) }
    var showCover by remember { mutableStateOf(false) }
    var showShare by remember { mutableStateOf(false) }
    var showPhotos by remember { mutableStateOf(false) }
    var showFiles by remember { mutableStateOf(false) }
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
            delay(1100)
            refreshing = false
            toastState.show("示例刷新完成")
        }
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(pageBg),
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
                    Text("SwiftUI 27 组件库", fontSize = 32.sp, fontWeight = FontWeight.Bold, color = ink)
                    Text("组件示例仅本地演示；「玻璃通透度」滑杆作用于全局玻璃", fontSize = 12.sp, color = muted)
                }
            }

            // 1. Account header + TipKit
            item {
                val cardShape = LiquidSquircleShape(CornerSize(26.dp), LiquidGlassTokens.CornerSmoothing)
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(cardShape)
                        .background(LiquidGlassTokens.cardBackground(isDark))
                        .clickable { toastState.show("演示：打开账户详情") }
                        .padding(horizontal = 16.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    GlassAvatar("LG", size = 56.dp, tint = MiuixTheme.colorScheme.primary)
                    Spacer(Modifier.width(14.dp))
                    Column(Modifier.weight(1f)) {
                        Text("GlassUI · SwiftUI 27", fontSize = 18.sp, fontWeight = FontWeight.SemiBold, color = ink)
                        Text("AppleGlass-17 高光与两侧黑线 · 纯净实体层级", fontSize = 12.sp, color = muted)
                    }
                    GlassSymbols.ChevronRight(color = muted.copy(alpha = 0.6f), size = 16.dp)
                }
            }

            item {
                GlassTipView(
                    visible = showTip,
                    title = "交互提示 (TipKit)",
                    message = "按住开关或滑块可立即触发 AppleGlass-17 凸透镜折射放大效果。",
                    actionLabel = "知道了",
                    onAction = { showTip = false },
                    onDismiss = { showTip = false },
                )
            }

            // 2. Classic iOS Settings group (purely local showcase toggles — zero global mutation!)
            item {
                GlassFormSection(title = "基础表单（仅本地交互演示）", cornerRadius = 26.dp) {
                    IosSettingRow(Color(0xFFFF9500), "飞行模式", icon = { GlassSymbols.Airplane(Color.White) }) {
                        GlassToggle(airplaneMode, { airplaneMode = it })
                    }
                    InsetDivider(isDark)
                    IosSettingRow(Color(0xFF007AFF), "无线局域网", trailing = if (wifiOn) "已连接" else "关闭", icon = { GlassSymbols.Wifi(Color.White) }) {
                        GlassToggle(wifiOn, { wifiOn = it })
                    }
                    InsetDivider(isDark)
                    IosSettingRow(Color(0xFF34C759), "深色外观（演示）", icon = { GlassSymbols.Moon(Color.White) }) {
                        GlassToggle(
                            checked = demoDarkPreview,
                            onCheckedChange = {
                                demoDarkPreview = it
                                toastState.show("参数已锁定：展示页不改动全局外观")
                            },
                        )
                    }
                    InsetDivider(isDark)
                    IosSettingRow(Color(0xFF5856D6), "降低透明度（全局）", icon = { GlassSymbols.Contrast(Color.White) }) {
                        GlassToggle(
                            checked = appState.glassReduceTransparency,
                            onCheckedChange = { checked ->
                                updateAppState { it.copy(glassReduceTransparency = checked) }
                            },
                        )
                    }
                    InsetDivider(isDark)
                    IosSettingRow(Color(0xFF5A5A5E), "失焦柔化预览（全局）", icon = { GlassSymbols.Contrast(Color.White) }) {
                        GlassToggle(
                            checked = appState.glassSimulateInactive,
                            onCheckedChange = { checked ->
                                updateAppState { it.copy(glassSimulateInactive = checked) }
                            },
                        )
                    }
                    InsetDivider(isDark)
                    // Global clarity knob (same single knob as Windows `ThemeConfig.set_glass_clarity`):
                    // scales blur radius + veil alpha for every glass surface.
                    Column(Modifier.padding(vertical = 8.dp)) {
                        GlassLabeledContent("玻璃通透度（全局）", value = "${(appState.glassClarity * 100).roundToInt()}%")
                        GlassSlider(appState.glassClarity, { v -> updateAppState { it.copy(glassClarity = v) } })
                    }
                    InsetDivider(isDark)
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text("强调色（演示）", fontSize = 15.sp, color = ink)
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            KeyColors.take(6).forEachIndexed { idx, (_, c) ->
                                val sel = demoAccentIdx == idx
                                Box(
                                    modifier = Modifier
                                        .size(22.dp)
                                        .clip(CircleShape)
                                        .background(c)
                                        .border(if (sel) 2.dp else 0.dp, if (isDark) Color.White else Color.Black, CircleShape)
                                        .clickable {
                                            demoAccentIdx = idx
                                            toastState.show("参数已锁定：未改动全局强调色")
                                        },
                                )
                            }
                        }
                    }
                }
            }

            // 2b. Live 12-role transparency matrix (mirrors Windows optics page)
            item(key = "glassRoleMatrix") {
                val active = LocalAppearsActive.current
                val reduceTransparency = LocalReduceTransparency.current
                fun roleTitle(role: GlassSurfaceRole): String = when (role) {
                    GlassSurfaceRole.DesktopWidget -> "桌面组件"
                    GlassSurfaceRole.Chrome -> "铬层控件"
                    GlassSurfaceRole.Sidebar -> "侧边栏"
                    GlassSurfaceRole.ContextMenu -> "右键菜单"
                    GlassSurfaceRole.Popover -> "气泡面板"
                    GlassSurfaceRole.Modal -> "模态弹层"
                    GlassSurfaceRole.Toast -> "轻提示"
                    GlassSurfaceRole.ControlLens -> "按压透镜"
                    GlassSurfaceRole.TabBar -> "悬浮标签"
                    GlassSurfaceRole.Toolbar -> "工具栏"
                    GlassSurfaceRole.Inspector -> "检视面板"
                    GlassSurfaceRole.InputGlass -> "输入玻璃"
                }
                GlassFormSection(
                    title = "分角色通透度矩阵（统一滑杆驱动）",
                    cornerRadius = 24.dp,
                ) {
                    Text(
                        text = "当前统一通透度 ${(appState.glassClarity * 100).roundToInt()}% · 模糊区间与遮罩实时由同一真源解析",
                        fontSize = 11.sp,
                        color = muted,
                        modifier = Modifier.padding(bottom = 8.dp),
                    )
                    GlassSurfaceRole.entries.chunked(2).forEach { pair ->
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            pair.forEach { role ->
                                val resolved = role.resolve(
                                    clarity = appState.glassClarity,
                                    isDark = isDark,
                                    appearsActive = active,
                                    reduceTransparency = reduceTransparency,
                                )
                                val fraction = (resolved.blurDp / 22f).coerceIn(0f, 1f)
                                Column(
                                    modifier = Modifier
                                        .weight(1f)
                                        .clip(LiquidSquircleShape(12.dp))
                                        .background(LiquidGlassTokens.inputFill(isDark))
                                        .padding(horizontal = 10.dp, vertical = 8.dp),
                                    verticalArrangement = Arrangement.spacedBy(3.dp),
                                ) {
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.SpaceBetween,
                                    ) {
                                        Text(roleTitle(role), fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = ink)
                                        Text(
                                            text = "${(resolved.blurDp * 10f).roundToInt() / 10f} dp",
                                            fontSize = 11.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            color = MiuixTheme.colorScheme.primary,
                                        )
                                    }
                                    Box(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .height(3.dp)
                                            .clip(CircleShape)
                                            .background(if (isDark) Color.White.copy(alpha = 0.12f) else Color.Black.copy(alpha = 0.08f)),
                                    ) {
                                        Box(
                                            modifier = Modifier
                                                .fillMaxWidth(fraction.coerceAtLeast(0.02f))
                                                .fillMaxHeight()
                                                .clip(CircleShape)
                                                .background(MiuixTheme.colorScheme.primary),
                                        )
                                    }
                                    Text(
                                        text = "遮罩 ${(resolved.tintAlpha * 100f).roundToInt()}% · 折射 ${(resolved.refractionAmountDp * 10f).roundToInt() / 10f} dp",
                                        fontSize = 10.sp,
                                        color = muted,
                                    )
                                }
                            }
                            if (pair.size == 1) Spacer(Modifier.weight(1f))
                        }
                    }
                }
            }

            // 3. Dynamic Island / Live Activity & Status indicators
            item {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    GlassSectionHeader("灵动岛与实时状态", subtitle = "点击灵动岛胶囊展开或收起")
                    GlassDynamicIslandBanner(
                        expanded = islandExpanded,
                        onToggle = { islandExpanded = !islandExpanded },
                        title = "实时活动 · 构建中",
                        subtitle = "SwiftUI 27 全组件库正在流畅运行",
                        progress = sliderVal,
                    )
                    GlassFormSection(cornerRadius = 22.dp) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            GlassStatusDot(GlassStatusState.Online, "在线")
                            GlassStatusDot(GlassStatusState.Away, "离开")
                            GlassStatusDot(GlassStatusState.Busy, "忙碌")
                            GlassStatusDot(GlassStatusState.Offline, "离线")
                        }
                        GlassDivider()
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            GlassNumericText(stepper * 12, suffix = " FPS")
                            GlassStepper(stepper, { stepper = it }, valueRange = 0..20)
                        }
                    }
                }
            }

            // 4. GPU smin fusion playground
            item {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    GlassSectionHeader("GPU smin 融球容器", subtitle = "拖动右侧圆球靠近左侧胶囊 · AppleGlass-17 边缘与两侧黑线")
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
                                Text("悬浮胶囊", fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = ink)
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
                                Text("拖我", fontSize = 12.sp, fontWeight = FontWeight.Medium, color = ink)
                            }
                        }
                    }
                }
            }

            // 5. Buttons, ControlGroup & Semantic Actions
            item {
                GlassFormSection(title = "按钮、语义动作与 ControlGroup", cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            GlassButton("玻璃", onClick = { toastState.show("标准玻璃按钮") }, style = GlassButtonStyle.Glass, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("强调", onClick = { toastState.show("强调色主按钮") }, style = GlassButtonStyle.GlassProminent, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("着色", onClick = { toastState.show("着色按钮") }, style = GlassButtonStyle.Tinted, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("描边", onClick = { toastState.show("描边按钮") }, style = GlassButtonStyle.Bordered, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassButton("危险", onClick = { showAlert = true }, style = GlassButtonStyle.Destructive, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp))
                            GlassButton("加载", onClick = {}, loading = true, style = GlassButtonStyle.Glass, contentPadding = PaddingValues(horizontal = 13.dp, vertical = 9.dp))
                            GlassMenuButton(
                                label = "菜单",
                                items = listOf(
                                    GlassContextMenuItem("复制链接", shortcut = "Ctrl+C") { toastState.show("已复制") },
                                    GlassContextMenuItem("导出", shortcut = "Ctrl+E") { toastState.show("已导出") },
                                    GlassContextMenuItem("重置", destructive = true, dividerAbove = true) { toastState.show("已重置") },
                                ),
                            )
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassActionButtons.CopyButton(copied, { copied = !copied })
                            GlassActionButtons.PasteButton(pasted, { pasted = !pasted })
                            GlassActionButtons.ShareButton(onClick = { showShare = true })
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassActionButtons.EditButton(editing, { editing = !editing })
                            GlassActionButtons.RenameButton(onClick = { showAlert = true })
                            GlassTooltipBox("SwiftUI 27 提示气泡", null) {
                                GlassActionButtons.HelpButton(onClick = { toastState.show("长按 ? 查看提示") })
                            }
                            GlassActionButtons.CloseButton(onClick = { toastState.show("关闭按钮示例") })
                        }
                        GlassControlGroup(
                            actions = listOf(
                                "剪切" to { toastState.show("已剪切") },
                                "拷贝" to { toastState.show("已拷贝") },
                                "粘贴" to { toastState.show("已粘贴") },
                                "全选" to { toastState.show("已全选") },
                            ),
                        )
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassActionButtons.SignInButton(onClick = { toastState.show("演示：Apple 登录") })
                            GlassLink("了解更多", onClick = { toastState.show("iOS 27 HIG") })
                        }
                    }
                }
            }

            // 6. Controls + Control Center Vertical Sliders + ToggleButton
            item {
                GlassFormSection(title = "控件（静止态实体 · 按压态折射透镜）", cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        GlassSegmentedPicker(listOf("标准", "极清", "着色", "无障碍"), segIdx, { segIdx = it })
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            GlassToggleButton(toggleBtnA, { toggleBtnA = it }, "静音", icon = { c -> GlassSymbols.Volume(c, size = 15.dp) })
                            GlassToggleButton(toggleBtnB, { toggleBtnB = it }, "收藏", icon = { c -> GlassSymbols.Heart(c, filled = toggleBtnB, size = 15.dp) })
                        }
                        GlassLabeledContent("连续滑块", value = "${(sliderVal * 100).roundToInt()}%")
                        GlassSlider(sliderVal, { sliderVal = it })
                        GlassLabeledContent("刻度滑块", value = "$tickVal")
                        GlassTickSlider(tickVal, 5, { tickVal = it })
                        GlassLabeledContent("区间滑块", value = "${(rangeStart * 100).roundToInt()}% - ${(rangeEnd * 100).roundToInt()}%")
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
                                GlassCheckbox(checkA, { checkA = it }, label = "自动反色")
                                GlassCheckbox(checkB, { checkB = it }, label = "失焦柔化")
                                GlassRadioGroup(listOf("实体", "高对比", "默认"), radioIdx, { radioIdx = it })
                            }
                        }
                    }
                }
            }

            // 7. Inputs
            item {
                GlassFormSection(title = "输入框（内容层中性灰槽）", cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        GlassSearchField(search, { search = it }, placeholder = "游戏、App、故事等", showMicButton = true, onMicClick = { toastState.show("演示：语音听写") })
                        GlassSearchScopeBar(listOf("全部", "组件", "材质", "动效"), scopeIdx, { scopeIdx = it })
                        GlassLabeledTextField(
                            value = labeledInput,
                            onValueChange = { labeledInput = it },
                            label = "项目名称",
                            helperText = "支持实时字数统计与错误校验",
                            errorText = if (labeledInput.isBlank()) "名称不能为空" else null,
                            maxLength = 24,
                        )
                        GlassSecureField(password, { password = it })
                        GlassTextEditor(editor, { editor = it }, minHeight = 72.dp)
                        GlassComboBox(combo, { combo = it }, listOf("iOS 27", "macOS 27", "Android 15", "Windows 11"))
                        GlassTokenField(tokens, { tokens = tokens + it }, { t -> tokens = tokens - t })
                    }
                }
            }

            // 8. Pickers & Indicators
            item {
                GlassFormSection(title = "选择器与仪表盘", cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassPicker(listOf("标准", "极清", "浮层"), pickerIdx, { pickerIdx = it })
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
                        GlassInlinePicker(listOf("自动匹配系统", "强制浅色预览", "强制深色预览"), inlinePickerIdx, { inlinePickerIdx = it })
                        GlassWheelPicker(listOf("SwiftUI 26", "SwiftUI 27", "Liquid Glass", "AppleGlass-17"), wheelIdx, { wheelIdx = it })
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassNumberPicker(numPicker, { numPicker = it }, 1..31, label = "数值")
                            GlassTimePicker(hour, minute, { h, m ->
                                hour = h
                                minute = m
                            }, hourLabel = "时", minuteLabel = "分")
                            GlassGauge(sliderVal * 100f, label = "FPS", size = 76.dp)
                        }
                        GlassLinearGauge(sliderVal * 100f, label = "渲染容量 (Gauge Linear)")
                        Row(horizontalArrangement = Arrangement.spacedBy(14.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassProgressView(progress = null, circular = true)
                            GlassProgressView(progress = sliderVal, modifier = Modifier.weight(1f))
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            GlassButton("照片选择", onClick = { showPhotos = true }, style = GlassButtonStyle.Tinted, leadingIcon = { GlassSymbols.Photo(MiuixTheme.colorScheme.primary, size = 15.dp) }, contentPadding = PaddingValues(horizontal = 13.dp, vertical = 9.dp))
                            GlassButton("导入文件", onClick = { showFiles = true }, style = GlassButtonStyle.Tinted, leadingIcon = { GlassSymbols.Folder(MiuixTheme.colorScheme.primary, size = 15.dp) }, contentPadding = PaddingValues(horizontal = 13.dp, vertical = 9.dp))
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

            // 9. Overlays, Modals & Navigation
            item {
                GlassFormSection(title = "弹层、模态与导航（真正使用玻璃）", cornerRadius = 24.dp) {
                    Column(Modifier.padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            GlassButton("抽屉", onClick = { showSheet = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("全屏页", onClick = { showCover = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("弹窗", onClick = { showAlert = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("确认框", onClick = { showConfirm = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            GlassButton("气泡", onClick = { showPopover = !showPopover }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("通知横幅", onClick = { showNotifyBanner = true }, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassButton("命令面板", onClick = { showPalette = true }, style = GlassButtonStyle.Tinted, contentPadding = PaddingValues(horizontal = 12.dp, vertical = 9.dp))
                            GlassKeyHint("Ctrl+K")
                        }
                        GlassPopover(visible = showPopover, onDismissRequest = { showPopover = false }) {
                            Text("iOS 27 锚定气泡", fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = ink)
                            Spacer(Modifier.height(4.dp))
                            Text("使用 AppleGlass-17 高光与两侧黑线", fontSize = 12.sp, color = muted)
                        }
                        GlassMenuBar(
                            items = listOf(
                                "文件" to listOf(GlassContextMenuItem("新建") { toastState.show("演示：新建") }, GlassContextMenuItem("保存", shortcut = "Ctrl+S") { toastState.show("演示：保存") }),
                                "视图" to listOf(GlassContextMenuItem("锁定说明") { toastState.show("展示页不改动全局参数") }),
                                "窗口" to listOf(GlassContextMenuItem("收起") { toastState.show("演示：收起") }),
                            ),
                        )
                        GlassPullToRefreshButton(
                            refreshing = refreshing,
                            onRefresh = { refreshing = true },
                            idleLabel = "下拉刷新示例",
                            refreshingLabel = "正在刷新…",
                        )
                    }
                }
            }

            item {
                GlassNavigationStackDemo(
                    rootTitle = "NavigationStack 导航栈",
                    items = listOf(
                        "光学与高光" to "AppleGlass-17 逐字移植与两侧黑线",
                        "动效与弹簧" to "舒缓优雅的 SwiftUI 27 Spring 物理参数",
                        "层级规范" to "内容实体清晰，仅悬浮铬层使用液态玻璃",
                    ),
                )
            }

            item {
                GlassGroupBox(
                    label = "GroupBox 与轮播 (Carousel)",
                    icon = { c -> GlassSymbols.Sparkles(c, size = 15.dp) },
                ) {
                    GlassCarousel(
                        items = listOf(
                            "SwiftUI 27" to "点击卡片或圆点平滑切换分页",
                            "AppleGlass-17" to "0° 垂直高光与两侧黑线",
                            "优雅弹簧动效" to "告别生硬过快，恢复 iOS 阻尼韵律",
                        ),
                    )
                }
            }

            item {
                GlassDisclosureGroup("折叠分组 (DisclosureGroup)", discOpen, { discOpen = it }) {
                    GlassLabeledContent("光学边缘", value = "AppleGlass-17")
                    GlassDivider()
                    GlassLabeledContent("遮罩规范", value = "Windows 统一灰色")
                }
            }
            item {
                GlassAccordion(
                    panels = listOf(
                        "材质层次" to { Text("内容层保持纯白/纯黑实体，仅悬浮铬层使用液态玻璃。", fontSize = 12.sp, color = muted) },
                        "弹簧曲线" to { Text("SwiftUI 27 Spring(duration:bounce:) 柔和阻尼映射。", fontSize = 12.sp, color = muted) },
                    ),
                )
            }

            // 10. Data, Charts & Editing
            item {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    GlassTabBarAccessory(
                        title = "Liquid Glass Suite",
                        artist = "SwiftUI 27 · 底部迷你播放条",
                        playing = miniPlaying,
                        onTogglePlay = { miniPlaying = !miniPlaying },
                        onNext = { toastState.show("演示：下一首") },
                        backdrop = null,
                    )
                    GlassBreadcrumbBar(listOf("GlassUI", "iOS 27", "组件", "Catalog"), { toastState.show("导航到第 ${it + 1} 级") })
                    GlassSectionIndexBar(listOf("A", "B", "C", "D", "E", "F", "G", "H", "I"), sectionIdx, { sectionIdx = it })
                    GlassFilterChips(listOf("全部", "铬层", "实体", "图表", "动效"), chipSel, { i -> chipSel = if (i in chipSel) chipSel - i else chipSel + i })
                    GlassStatusBanner("已完整对齐 SwiftUI 27 组件体系与优雅动效", GlassBannerSeverity.Success)
                    GlassEditModeBar(
                        selectedCount = editSelectedCount,
                        selectedCountLabel = { "已选 $it 项" },
                        selectAllLabel = "全选",
                        deleteLabel = "删除",
                        onSelectAll = { editSelectedCount = 6 },
                        onDelete = {
                            editSelectedCount = 0
                            toastState.show("演示：已清空选中项")
                        },
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                        GlassBadgeOverlay(count = 7) { GlassAvatar("LG") }
                        GlassPagination(pageCount = 4, currentPage = pageIdx, onPageChange = { pageIdx = it })
                    }
                    GlassVirtualGrid(items = listOf("帧率" to "120", "圆角" to "26dp"), columns = 2) { (title, v) ->
                        GlassDesktopWidget(title = title, value = v, subtitle = "SwiftUI 27") {
                            GlassSparkline(listOf(0.4f, 0.7f, 0.55f, 0.9f, 0.85f, 1.0f), height = 28.dp)
                        }
                    }
                    GlassFormSection(title = "Swift Charts（点击柱子 / 拖动面积图查看数值）", cornerRadius = 24.dp) {
                        GlassListRow("光学边缘", subtitle = "AppleGlass-17 逐字移植", trailingText = "1:1", onClick = { toastState.show("1:1 光学对齐") })
                        GlassDivider()
                        Spacer(Modifier.height(8.dp))
                        GlassBarChart(listOf(32f, 58f, 44f, 82f, 70f, 94f), listOf("一", "二", "三", "四", "五", "六"), ruleMarkValue = 65f)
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
                    GlassTable(
                        headers = listOf("组件", "层级", "材质"),
                        rows = listOf(
                            listOf("Card / Form", "内容层", "纯实体"),
                            listOf("TabBar / 搜索", "悬浮铬层", "AppleGlass-17"),
                            listOf("Sheet / Alert", "模态层", "Modal 玻璃"),
                        ),
                        selectedRowIndex = tableRow,
                        onRowClick = { tableRow = it },
                    )
                    GlassFormSection(title = "树视图 (OutlineGroup)", cornerRadius = 24.dp) {
                        GlassTreeView(
                            nodes = listOf(
                                GlassTreeNode(
                                    "root",
                                    "SwiftUI 27",
                                    listOf(
                                        GlassTreeNode("optics", "AppleGlass-17 高光与黑线"),
                                        GlassTreeNode("solid", "实体内容层"),
                                        GlassTreeNode("chrome", "悬浮液态铬层"),
                                    ),
                                ),
                            ),
                            selectedId = treeSel,
                            onSelect = { treeSel = it.id },
                        )
                    }
                    swipeItems.forEach { item ->
                        GlassSwipeRow(
                            title = item,
                            subtitle = "支持左滑删除、右滑置顶",
                            leadingActionLabel = "置顶",
                            onLeadingAction = { toastState.show("演示：已置顶") },
                            onAction = {
                                swipeItems = swipeItems - item
                                toastState.show("已移除（仅演示）")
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
                    GlassDropZone("拖拽文件至此", "虚线占位容器")
                    GlassEmptyState(
                        "已对齐全部 SwiftUI 27 组件",
                        "内容保持纯净实体，仅悬浮铬层使用液态玻璃",
                        actionText = "返回顶部",
                        onAction = { scope.launch { listState.animateScrollToItem(0) } },
                    )
                }
            }
        }

        // TOP BLUR BAR — floating capsules sit strictly ON TOP of the bar
        GlassTopBlurBar(
            backdrop = backdrop,
            modifier = Modifier.align(Alignment.TopCenter),
            blurRadius = 22f,
            showDivider = listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 8,
        ) {
            // Capsules sit on top of the frosted bar, so they sample the bar-composited backdrop
            // (page + blurred bar) instead of the raw page backdrop they visually cover.
            val chromeBackdrop = LocalGlassChromeBackdrop.current ?: backdrop
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = padding.calculateTopPadding() + 8.dp, bottom = 10.dp, start = 16.dp, end = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                GlassIconButton(
                    onClick = { navigator.pop() },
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
                            GlassContextMenuItem("全屏演示") { showCover = true },
                            GlassContextMenuItem("分享面板") { showShare = true },
                            GlassContextMenuItem("通知横幅") { showNotifyBanner = true },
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
                        contentDescription = "打开命令面板",
                        size = 44.dp,
                    ) {
                        GlassSymbols.Plus(color = ink, size = 20.dp)
                    }
                }
            }
        }

        // Top floating notification banner
        GlassNotificationBanner(
            visible = showNotifyBanner,
            title = "GlassUI 通知",
            body = "向上滑动或点击即可收起，采用优雅的阻尼弹簧曲线。",
            onDismiss = { showNotifyBanner = false },
            timestamp = "刚刚",
            backdrop = backdrop,
            modifier = Modifier
                .align(Alignment.TopCenter)
                .padding(top = padding.calculateTopPadding() + 58.dp),
        )

        // Bottom floating chrome (exact iOS Fig. 1 / Fig. 3)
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
                onMicClick = { toastState.show("演示：语音搜索") },
                modifier = Modifier.weight(1f).height(48.dp),
            )
            Box(
                modifier = Modifier
                    .size(48.dp)
                    .glassEffect(GlassSurfaceRole.Chrome.toLiquidGlass(isDark), CircleShape, backdrop)
                    .clickable { showSheet = true },
                contentAlignment = Alignment.Center,
            ) {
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

        // True Liquid Glass Modals
        GlassSheet(
            visible = showSheet,
            onDismissRequest = { showSheet = false },
            title = "可吸附抽屉 (Detents)",
            detent = GlassSheetDetent.Medium,
            backdrop = backdrop,
            doneLabel = "完成",
        ) {
            Text(
                "轻点顶部横条或上下拖动，可在中等 / 大号高度之间平滑吸附切换，下滑可优雅关闭。",
                fontSize = 13.sp,
                color = muted,
            )
            Spacer(Modifier.height(14.dp))
            GlassSlider(sliderVal, { sliderVal = it }, backdrop = backdrop)
        }
        GlassFullScreenCover(
            visible = showCover,
            title = "全屏覆盖页 (FullScreenCover)",
            onDismissRequest = { showCover = false },
            backdrop = backdrop,
        ) {
            Text("平滑从底部滑入的全屏模态页面，右上角配备 AppleGlass-17 关闭胶囊。", fontSize = 14.sp, color = muted)
            Spacer(Modifier.height(16.dp))
            GlassButton("关闭全屏页", onClick = { showCover = false }, style = GlassButtonStyle.GlassProminent)
        }
        GlassShareSheet(
            visible = showShare,
            title = "GlassUI SwiftUI 27 组件库",
            onAction = { toastState.show("演示：分享至 $it") },
            onDismissRequest = { showShare = false },
            backdrop = backdrop,
            sheetTitle = "分享",
            targetLabels = listOf("隔空投送", "信息", "备忘录", "文件"),
            actionLabels = listOf("拷贝链接", "存储到文件", "添加至书签"),
        )
        GlassPhotosPicker(
            visible = showPhotos,
            selectedIds = selectedPhotos,
            onToggle = { id -> selectedPhotos = if (id in selectedPhotos) selectedPhotos - id else selectedPhotos + id },
            onDismissRequest = { showPhotos = false },
            backdrop = backdrop,
            title = { "选择照片 ($it)" },
        )
        GlassFileImporter(
            visible = showFiles,
            files = listOf("AppleGlass-17.metal", "LiquidSquircle.kt", "GlassMotion.kt", "SWIFTUI27_MAPPING.md"),
            onPick = { toastState.show("演示：已导入 $it") },
            onDismissRequest = { showFiles = false },
            backdrop = backdrop,
            sheetTitle = "浏览文件",
            importLabel = "导入",
        )
        GlassAlert(
            visible = showAlert,
            title = "SwiftUI 27 重命名",
            message = "带输入框的液态玻璃居中警告框：",
            confirmText = "保存",
            cancelText = "取消",
            inputValue = renameDraft,
            onInputValueChange = { renameDraft = it },
            inputPlaceholder = "输入新名称",
            onConfirm = { toastState.show("演示：已重命名为 $renameDraft") },
            onDismissRequest = { showAlert = false },
            backdrop = backdrop,
        )
        GlassConfirmationDialog(
            visible = showConfirm,
            title = "选择操作",
            actions = listOf(
                GlassDialogAction("保存快照") { toastState.show("演示：已保存") },
                GlassDialogAction("复制规范") { toastState.show("演示：已复制") },
                GlassDialogAction("清空示例", destructive = true) { toastState.show("演示：已清空") },
            ),
            onDismissRequest = { showConfirm = false },
            backdrop = backdrop,
            cancelText = "取消",
        )
        GlassCommandPalette(
            visible = showPalette,
            commands = listOf(
                GlassCommandItem("sheet", "打开可吸附抽屉", "GlassSheet (Detents)") { showSheet = true },
                GlassCommandItem("cover", "打开全屏覆盖页", "GlassFullScreenCover") { showCover = true },
                GlassCommandItem("share", "打开分享面板", "GlassShareSheet") { showShare = true },
                GlassCommandItem("photos", "打开照片选择器", "GlassPhotosPicker") { showPhotos = true },
                GlassCommandItem("alert", "打开输入警告框", "GlassAlert") { showAlert = true },
                GlassCommandItem("notify", "弹出顶部通知横幅", "GlassNotificationBanner") { showNotifyBanner = true },
            ),
            onDismissRequest = { showPalette = false },
            backdrop = backdrop,
            placeholder = "搜索命令…",
            emptyText = "未找到匹配命令",
        )
    }
}

@Composable
private fun IosSettingRow(
    iconBg: Color,
    title: String,
    trailing: String? = null,
    showChevron: Boolean = false,
    icon: (@Composable () -> Unit)? = null,
    control: (@Composable () -> Unit)? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(29.dp)
                .clip(RoundedCornerShape(8.dp))
                .background(iconBg),
            contentAlignment = Alignment.Center,
        ) {
            if (icon != null) {
                icon()
            } else {
                GlassSymbols.Gear(color = Color.White, size = 16.dp)
            }
        }
        Spacer(Modifier.width(12.dp))
        Text(title, fontSize = 15.sp, color = ink, modifier = Modifier.weight(1f))
        if (control != null) {
            control()
        } else {
            if (trailing != null) {
                Text(trailing, fontSize = 15.sp, color = muted)
            }
            if (showChevron) {
                if (trailing != null) Spacer(Modifier.width(6.dp))
                GlassSymbols.ChevronRight(color = muted.copy(alpha = 0.6f), size = 14.dp)
            }
        }
    }
}

@Composable
private fun InsetDivider(isDark: Boolean) {
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .padding(start = 41.dp)
            .height(0.6.dp)
            .background(LiquidGlassTokens.hairline(isDark)),
    )
}
