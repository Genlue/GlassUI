# Android 组件审计 — SwiftUI 27 对应、真实可用性、点击与动效

> 审计对象：`miuix/miuix-glass` 公共组件、`miuix-material` 形状/主题层、`miuix/example` 展示页。日期：2026-12-31。
> 目标：把展示页从「iOS 场景复刻」改为「可组合组件目录」，并逐个核对组件的 SwiftUI 27 对应物、真实交互入口与动效。

## 0. 结论摘要

| 项目 | 结果 |
| --- | --- |
| 组件清单 | 顶层 `Glass*` composable **115 个**（另有泛型 `GlassVirtualGrid`、`GlassActionButtons` 对象）逐个核对；合并重载后在本文件全部列出 |
| 展示页重写 | `LiquidGlassCatalogPage` 重写为按组件类别组织的目录；**已筛查的 iOS/风格化文案与场景全部清除**，可见文本统一为「选项 1」「按钮 1」「说明文字」等占位文案 |
| iOS 场景清理 | 移除 7 个场景组件与 1 个平台专属按钮（见 §1）；文档同步删除这些 API 的入口，并说明分享/照片/文件选择属于应用层流程，可用 `GlassSheet` + `GlassListRow` + 平台 API 组合 |
| 交互补齐 | `GlassDropZone` 新增可选 `onClick`；展示页所有按钮/菜单项都有真实回调；日期选择、热力图的选中反馈与编辑栏状态新增颜色过渡 |
| 动效审计 | 核心按钮/开关/滑块/弹层/标签都有共享弹簧、按压或内容过渡；纯展示型组件（分隔线、徽标、静态图表）明确标注为只读 |
| 验证 | `:miuix-glass:desktopTest` **161 项**、`:miuix-material:desktopTest` **4 项**全部通过；`:example:android:assembleDebug`、`:docs:demo:compileKotlinWasmJs` 成功；MuMu 8 状态基线刷新并复验 8/8 PASS |

## 1. 移除的 iOS 专属场景 / 非组件

| 移除项 | 原定位 | 为什么不属于组件库 | 替代方式 |
| --- | --- | --- | --- |
| `GlassDynamicIslandBanner` | iOS 27 灵动岛 / Live Activity 胶囊 | iOS 系统功能演示，不是可复用 UI 原语 | 用 `GlassCard` / `GlassGroupBox` + `GlassToggle`/`GlassButton` 自由组合；需要通知用 `GlassNotificationBanner` |
| `GlassNavigationStackDemo` | NavigationStack 演示卡片 | 库里自带的应用流程 Demo，带硬编码页面 | 直接用 `GlassTopAppBar`、`GlassTabRow`、`GlassSplitView` 等导航组件 |
| `GlassDesktopWidget` | 桌面小组件卡片 | Home-screen Widget 场景克隆 | 用 `GlassCard`、`GlassBadge`、`GlassSparkline` 组合 |
| `GlassTabBarAccessory` | iOS 27 TabView 迷你播放配件 | 硬编码媒体控制功能页 | 用 `GlassFloatingToolbar` + `GlassIconButton` + `GlassGroupBox` 组合 |
| `GlassShareSheet` | iOS 分享面板 | 硬编码 AirDrop/信息/备忘录/文件 + 固定图标 | 用 `GlassSheet` + `GlassListRow`/按钮 + 平台分享 API |
| `GlassPhotosPicker` | iOS PhotosPicker 复刻 | 仅渐变占位磁贴，既不是真实系统选择器也不是通用网格 | 用 `GlassSheet` + `GlassVirtualGrid`/`GlassImageFrame` + 平台媒体选择器 |
| `GlassFileImporter` | iOS .fileImporter 复刻 | 模拟文件浏览，没有平台文档访问能力 | 用 `GlassSheet` + `GlassListRow` + 平台文件选择器 |
| `GlassActionButtons.SignInButton` | Sign in with Apple 按钮 | Apple 平台专属登录入口，Android 不可用 | 用通用 `GlassButton` + 应用自身登录 SDK |

这些删除只影响 `miuix-glass` 的公共 API；`GlassActionButtons` 其余语义按钮（Copy/Paste/Share/Edit/Rename/Help/Close）保留，均可点击并有按压动效。

## 2. 展示页（演示 App）改造

- `LiquidGlassCatalogPage` 重写：移除账户头、TipKit 场景卡、iOS 设置复刻（飞行模式/无线局域网等）、灵动岛、Control Center 文案、Swift Charts 文案、桌面组件、TabView 媒体配件、NavigationStack 演示、分享/照片/文件模拟流程、圆角/通透度/角色矩阵等风格参数演示。
- 组件内容按 **开关与滑块 / 按钮 / 输入框 / 选择器 / 标签与导航 / 提示与反馈 / 容器与列表 / 图表 / 菜单与弹层** 组织；所有示例文字为 `选项 1`、`按钮 1`、`说明文字`、`列表项 1` 等中性占位。
- 保留真实交互：每个开关、滑块、按钮、菜单、弹层、日期单元、标签页、树节点、表格行、折叠组、分页、拖拽、滑动操作、命令列表等都能操作；toast 统一显示「已点击 …」「已选择 …」等中性反馈。
- 顶栏仍展示返回/更多/命令入口，底栏展示搜索字段；仅用于演示通用组件，不再模拟 iOS 系统 chrome。
- `MainPage` 目录入口标题改为「组件目录」、摘要改为「按钮、输入、选择、弹层与导航」。设置页中描述真实功能的设置项（如“降低透明度”）保留，因为它们是功能标签而非占位文案。

## 3. 全量组件对应与交互审计

图例：**✅** 有真实点击/手势/输入回调；**◐** 由内容插槽或子项提供交互（容器/菜单）；**—** 展示型，无点击预期；**动效**列注明弹簧/过渡或“静态”。

### 3.1 按钮、输入与选择

| 组件 | SwiftUI 27 对应 | 交互 | 动效 / 本轮说明 |
| --- | --- | --- | --- |
| `GlassButton`, `GlassMenuButton`, `GlassLink`, `GlassControlGroup`, `GlassIconButton`, `GlassFloatingActionButton`, `GlassDialogButton` | `Button`（`.glass`/`.glassProminent`/`.bordered`/`.plain`）、`Menu`、`Link`、`ControlGroup` | ✅ `onClick`/菜单项/按压 | 按压弹簧、共享 press progress、菜单弹出/收起；`GlassButton`/`ControlGroup` 采用 Chrome 角色 AppleGlass 形状 |
| `GlassActionButtons`（Copy/Paste/Share/Edit/Rename/Help/Close） | 语义按钮预设（SF Symbols） | ✅ 每个按钮 `onClick` | 按压缩放 + 状态切换动画；移除 Apple 登录 |
| `GlassTextField`, `GlassLabeledTextField`, `GlassSecureField`, `GlassTextEditor` | `TextField`、`SecureField`、`TextEditor` | ✅ `onValueChange`、清空/显隐/焦点 | 焦点环、显隐切换、字符计数 |
| `GlassSearchField`, `GlassSearchScopeBar`, `GlassSearchOverlay` | `.searchable` / `searchScopes` / 搜索浮层 | ✅ 输入、清空、麦克风、范围选择、关闭 | 展开/收起、焦点、滚动材质阈值；范围栏复用分段选择器动效 |
| `GlassComboBox`, `GlassTokenField`, `GlassDropdownField` | ComboBox 类控件（SwiftUI 用 Picker 组合）、token 输入（自定义）、`Picker`/`Menu` | ✅ 输入、选项弹出、标签删除、选择回调 | 下拉展开淡入、标签更新、chevron 旋转 |
| `GlassToggle`, `GlassToggleButton`, `GlassSlider`, `GlassRangeSlider`, `GlassTickSlider`, `GlassVerticalSlider`, `GlassCheckbox`, `GlassRadioGroup`, `GlassSegmentedPicker`, `GlassStepper` | `Toggle`、`Slider`、`Stepper`、`Picker(.segmented)`、自定义复选/单选 | ✅ 所有值变化均有回调 | 共享按压/镜片/拖动弹簧、颜色与选中块过渡 |
| `GlassPicker`, `GlassInlinePicker`, `GlassWheelPicker`, `GlassNumberPicker`, `GlassDatePicker`, `GlassMultiDatePicker`, `GlassTimePicker`, `GlassColorPicker`, `GlassRating` | `Picker`、`DatePicker`、`MultiDatePicker`、`DatePicker(hourAndMinute)`、`ColorPicker`、`Rating`（自定义） | ✅ 选中、日期/时间、星级、HSV/Hex/吸管 | 箭头旋转、日期切换、数值高亮；**本轮新增日期单元选中颜色过渡**；日期前/后导航为同心圆角 |
| `GlassGauge`, `GlassLinearGauge`, `GlassProgressView`, `GlassProgressSpinner` | `Gauge`、`ProgressView`、`ProgressView()` | — | 数值动画/旋转（只读进度型） |

### 3.2 导航、标签与菜单

| 组件 | SwiftUI 27 对应 | 交互 | 动效 / 本轮说明 |
| --- | --- | --- | --- |
| `GlassNavigationBar`, `GlassNavigationRail`, `GlassTabView` | `TabView`、`NavigationSplitView` Sidebar | ✅ `onSelect`、拖拽/折叠、选中 | 选中指示条弹簧、拖拽跟随、TabBar/ControlLens 同心圆角 |
| `GlassTabRow`, `GlassScrollableTabRow`, `GlassSegmentedTabRow` | `Picker(.segmented)` / 自定义标签栏 | ✅ `onSelect`、分段拖动 | 指示块弹簧与拉伸、内容颜色过渡；分段 thumb 保持同心 |
| `GlassBreadcrumbBar`, `GlassSectionIndexBar`, `GlassFilterChips`, `GlassPagination` | `NavigationPath` 面包屑（自定义）、索引条（自定义）、筛选 chips（自定义）、`PageTabViewStyle` 近似 | ✅ 点击选择/翻页 | 选中块/缩放/滑动；均为真实回调 |
| `GlassPullToRefreshButton` | `.refreshable` | ✅ `onRefresh` | 按压缩放与刷新状态过渡 |
| `GlassToolbarOverflowMenu`, `GlassFloatingToolbar`, `GlassTopAppBar`, `GlassTopBlurBar`, `GlassScrollEdgeBar`, `GlassScrollbar` | `.toolbar`、`.scrollEdgeEffectStyle`、`ScrollView` 指示条 | ◐ 顶栏/工具栏由插槽及菜单项提供点击；`Scrollbar`/`ScrollEdgeBar` 只读 | Toolbar overflow 自动折叠、滑动菜单、模糊栏淡入、滚动指示；本轮顶栏按钮与菜单已验证可点击 |
| `GlassMenuBar`, `GlassSubmenu`, `GlassContextMenu`, `GlassIconMenu`, `GlassCommandPalette` | `MenuBarExtra`（macOS）、`Menu`、`.contextMenu`、菜单按钮、Spotlight/`.commands` 近似 | ✅ 触发器、菜单项、键盘上下/回车/Esc | 菜单弹出/缩放/淡入、选中行过渡；**本轮新增菜单栏激活项背景过渡**；选择行圆角跟随容器 |
| `GlassMenuBar` 的激活项 / `GlassContextMenu` 行 | 菜单高亮 | ✅ | 绑定容器圆角的同心高亮；命令面板选中行 `cornerRadius − 10dp` |

### 3.3 弹层与反馈

| 组件 | SwiftUI 27 对应 | 交互 | 动效 / 本轮说明 |
| --- | --- | --- | --- |
| `GlassPopover`, `GlassSheet`, `GlassBottomSheet`, `GlassAlert`, `GlassDialog`, `GlassConfirmationDialog`, `GlassFullScreenCover` | `.popover`、`.sheet`、自定义 detent sheet、`.alert`、`.confirmationDialog`、`.fullScreenCover` | ✅ 确认/取消/关闭/拖动/输入 | 缩放淡入、Spring detent、拖拽 dismiss、关闭按钮；本轮对齐 Popover/Modal 角色圆角 |
| `GlassDisclosureGroup`, `GlassAccordion` | `DisclosureGroup`、分组折叠 | ✅ 展开/收起 | 内容高度/淡入过渡、chevron 旋转 |
| `GlassTooltip`, `GlassTooltipBox`, `GlassToast`, `GlassToastHost`, `GlassNotificationBanner`, `GlassTipView` | `.help`/popover hint、自定义 Toast/Banner/提示 | ✅ 触发、关闭、操作按钮、长按/悬停 | 淡入淡出、滑动关闭、按压 |
| `GlassDivider`, `GlassLabeledContent`, `GlassSectionHeader` | `Divider`、`LabeledContent`、`Section` 标题 | — | 只读排版 |
| `GlassEmptyState`, `GlassStatusBanner`, `GlassStatusDot`, `GlassBadge`, `GlassBadgeOverlay`, `GlassAvatar`, `GlassSkeleton`, `GlassNumericText`, `GlassKeyHint` | `ContentUnavailableView`、自定义状态/徽标/头像/骨架、`.contentTransition(.numericText())`、键盘快捷键提示 | `GlassEmptyState` ✅ 操作按钮；其余 —（`GlassStatusDot` 展示脉动） | 空状态按钮按压、数字滚动、微光脉动、骨架微光；其余纯展示 |

### 3.4 列表、数据与容器

| 组件 | SwiftUI 27 对应 | 交互 | 动效 / 本轮说明 |
| --- | --- | --- | --- |
| `GlassListRow`, `GlassTable`, `GlassTreeView` | `List`、`Table`、`OutlineGroup` | ✅ 行点击、表格排序/选择、树选择/展开 | 行按压高亮、排序/选择背景过渡、树动画；点击入口齐全 |
| `GlassSwipeRow`, `GlassReorderList`, `GlassEditModeBar` | `.swipeActionsContainer()`、`.reorderable`、`EditMode` 选择栏 | ✅ 左右滑操作、拖拽排序、全选/删除 | 滑动揭示、拖动过渡、**本轮编辑栏删除按钮颜色过渡** |
| `GlassCarousel`, `GlassDropZone`, `GlassHeatmapChart`, `GlassBarChart`, `GlassAreaChart` | `.scrollTargetBehavior(.paging)`、`.onDrop`、Charts `RectangleMark`/`BarMark`/`AreaMark` | `GlassCarousel` ✅ 拖动/点击翻页；`GlassDropZone` ✅ **本轮新增可选 `onClick`**；图表 ✅ 柱形点击、面积拖动、热力图点击（**本轮新增选中过渡**） | 分页弹簧、柱形/热力图选中颜色过渡、拖动更新 |
| `GlassSparkline`, `GlassDonutChart`, `GlassScatterChart` | Swift Charts `LineMark`/`SectorMark`/`PointMark` | —（只读数据展示） | 没有伪造点击；若需交互由应用层包裹 |
| `GlassCard`（静态重载）、`GlassFormSection`, `GlassGroupBox`, `GlassImageFrame`, `GlassVirtualGrid`, `GlassInspector`, `GlassEffectContainer`, `GlassFusionContainer`, `GlassScene` | `GroupBox`、`Form`/`Section`、`AsyncImage` 容器、`LazyVGrid`、`.inspector`、`GlassEffectContainer` | `GlassCard`（点击重载）✅ `onClick`/`onLongPress`；插件容器 ◐ 由内容提供；其余 — 容器 | 卡片按压反馈由底层 Card 提供；容器内可选玻璃命中目标由子组件处理；融合容器支持拖拽实测 |
| `GlassSplitView`, `GlassSplitHandle` | `NavigationSplitView` + `.inspector` / 可拖拽分隔条 | ✅ 拖拽手柄调整侧栏/检视栏宽度 | 拖拽弹簧、宽度约束、折叠动画 |
| `GlassUITheme` | 主题环境（`glassEffect` 风格环境） | — | 提供全局外观状态（通透度、失焦、降低透明度）；不属于点击控件 |

### 3.5 本轮未改变但已核对的可读性/可用性结论

- 所有公开交互组件都通过参数接收回调（`onClick`/`onValueChange`/`onSelect`/`onDismissRequest` 等）或接受带回调的条目模型（`GlassContextMenuItem`、`GlassAction` 等）；没有把业务功能写死在组件内部。
- 展示页的所有按钮、开关、滑块、选择器、日期单元、菜单项、弹层、图表柱形等都已实际绑定状态或回调；占位文字不再暗示不存在的 iOS 系统能力。
- 纯展示组件（进度、徽标、头像、静态图表、分割线、标签、滚动条等）不强行添加点击手势；任何需要点击的场景由 `clickable` 容器或按钮组合实现。
- 之前被错误当作组件展示的 iOS 专属场景已统一清除；它们需要的能力都可由通用组件组合，不再让库看起来“只能拼 iOS”。

## 4. 验证

- `:miuix-glass:desktopTest` → 161 项全绿；`:miuix-material:desktopTest` → 4 项全绿。
- `:example:shared:compileKotlinDesktop`、`:example:android:assembleDebug`、`:docs:demo:compileKotlinWasmJs` 成功。
- `:example:android:assembleDebug` 产物 `GlassUI-v1.1.0(5)-debug.apk`（15,401,513 bytes）；MuMu `emulator-5556` 安装后刷新 8 张视觉基线，再独立复跑 8/8 PASS（`mismatch_ratio = 0.0`）。
- 展示页静态清理：可见文本中不再出现 SwiftUI / iOS / AppleGlass / 液态玻璃 / TipKit / smin / Swift Charts 等风格或平台词汇；保留的设置页中“降低透明度”等是功能标签。
- 用户反馈后的追加修复：目录返回按钮在 `backStackSize() <= 1` 时 `replace(Route.Main)`；`GlassContextMenu`/`GlassDropdown` 补首帧进入动画；`GlassToolbarOverflowMenu` 默认触发器统一为 `GlassIconButton`；无 backdrop 的玻璃 fallback 通过 `glassFallbackEdge` 保留 AppleGlass-17 边缘，目录页由 `GlassEffectContainer` 提供页面 backdrop。诚实更正：此前“所有玻璃强制高光、仅 Reduce Transparency 例外”的说法不适用于当时无 backdrop 的 fallback 路径。
