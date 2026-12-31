# Android 组件审计 — 与 SwiftUI 27 的当前保留清单

> 验收日期：2026-12-31，版本 code 6。此文件替代此前列出 115 个组件、包含 FAB / 悬浮工具栏 / 命令面板 / Toast / Monet 等已删 API 的旧清单。

## 0. 摘要

- 当前 `glassui-glass` 公共玻璃 API：**81 个唯一顶层 `Glass*` 函数**（87 个声明，含重载）。另有 `GlassSymbols`、`GlassMotion`、各 `*Defaults` 对象、枚举、`GlassSurfaceRole` 与 `LiquidGlass` 等类型。
- 没有 `GlassFloatingActionButton`、`GlassFloatingToolbar`、`GlassCommandPalette`、`GlassToast`、Monet 动态取色、`GlassCheckbox` 等非 SwiftUI 27 组件。
- 目录页、设置页、主题设置页和文档均已移除这些入口；组件目录重写为仅使用当前保留 API。
- 验证：159 个 glass 测试 + 4 个 material 测试全绿；Android v6 APK 与 docs Wasm 编译通过；MuMu 8 状态视觉基线 8/8 PASS。

## 1. 本轮删除的非 SwiftUI 27 内容

| 类别 | 删除的 API / 能力 | 删除理由 |
| :--- | :--- | :--- |
| Android/Material 专属主题能力 | Monet 动态取色、`ColorSchemeMode.Monet*`、`isDynamicColor`、系统壁纸调色板、`ThemeColorSpec`、`ThemePaletteStyle`、MaterialKolor 依赖 | SwiftUI 主题由浅色/深色与 `.tint` / `.preferredColorScheme` 表达，不读取 Android 动态取色规范 |
| 悬浮动作 | `GlassFloatingActionButton`、`GlassFloatingToolbar` | SwiftUI 使用 `Button` 样式与 `.toolbar` 语义，没有这两种独立玻璃组件；同时删除示例插槽、设置项和 AppState 字段 |
| 应用级反馈 | `GlassCommandPalette`、`GlassToast` / `GlassToastHost`、`GlassTipView`、`GlassNotificationBanner` | Spotlight / Toast / 通知浮层不是 SwiftUI 公共组件；应用可用 `GlassSheet`、`GlassAlert` 或自有流程表达 |
| 自定义数据展示 | `GlassCarousel`、`GlassSkeleton`、`GlassAvatar`、`GlassStatusBanner`、`GlassStatusDot`、`GlassNumericText`、`GlassFilterChips`、`GlassPagination`、`GlassAccordion` | 无 SwiftUI 27 一一对应的独立玻璃组件；保留 SwiftUI 近似的 `GlassTabView`、`GlassTable`、`GlassDisclosureGroup`、`GlassEmptyState` 等 |
| 非 SwiftUI 控件变体 | `GlassCheckbox`、`GlassRadioGroup`、`GlassRangeSlider`、`GlassTickSlider`、`GlassVerticalSlider`、`GlassToggleButton`、`GlassRating`、`GlassComboBox`、`GlassTokenField`、`GlassLabeledTextField`、`GlassActionButtons` | SwiftUI 用 `Toggle`、`Picker`、`Slider`、`TextField`、`Button` 样式组合；不提供多选题库变体 |
| 桌面/导航自定义件 | `GlassMenuBar`、`GlassSubmenu`、`GlassScrollbar`、`GlassBreadcrumbBar`、`GlassBadgeOverlay`、`GlassEditModeBar`、`GlassSectionIndexBar`、`GlassKeyHint` | 没有对应的 SwiftUI 27 玻璃组件；不保留自定义菜单栏、覆盖滚动条、面包屑等 |

整文件删除：`GlassFloatingActionButton.kt`、`GlassFloatingToolbar.kt`、`GlassCommandPalette.kt`、`GlassToast.kt`。其余从现有文件删除顶层函数，保留组件内部改用 `GlassTextField` / `GlassIconButton`。

此前各轮已删除的灵动岛、导航栈演示、桌面小组件、TabBar 配件、共享/照片/文件选择器和 Apple 登录按钮继续保持删除；平台流程不属于组件库。

## 2. 当前保留组件（81 个唯一顶层函数）

### 2.1 外观、容器与交互基础（4）

| 组件 | SwiftUI 27 对应 |
| :--- | :--- |
| `GlassUITheme` | 全局外观 / Reduce Transparency / appearsActive 环境 |
| `GlassEffectContainer` | `GlassEffectContainer(spacing:)` |
| `GlassFusionContainer` | `GlassEffectContainer` 的 GPU 融合容器变体 |
| `GlassScene` | 页面与 overlay 的 backdrop 分离宿主 |

### 2.2 按钮、控件与表单（15）

| 组件 | SwiftUI 27 对应 |
| :--- | :--- |
| `GlassButton`, `GlassMenuButton`, `GlassLink`, `GlassControlGroup`, `GlassDialogButton` | `Button` 样式（`.glass`, `.glassProminent`, `.bordered`, `.plain`）、`Menu`、`Link`、分组控件 |
| `GlassIconButton` | `.buttonStyle(.glass)` 圆形图标按钮 |
| `GlassToggle`, `GlassSlider`, `GlassSegmentedPicker`, `GlassStepper` | `Toggle`, `Slider`, `Picker(.segmented)`, `Stepper` |
| `GlassFormSection`, `GlassDivider`, `GlassLabel`, `GlassLabeledContent`, `GlassGroupBox` | `Form` / `Section`、`Divider`、`Label`、`LabeledContent`、`GroupBox` |

### 2.3 输入、选择器与取色（17）

| 组件 | SwiftUI 27 对应 |
| :--- | :--- |
| `GlassTextField`, `GlassSearchField`, `GlassSecureField`, `GlassTextEditor`, `GlassSearchScopeBar` | `TextField`, 搜索栏、`SecureField`, `TextEditor`, 搜索范围 |
| `GlassPicker`, `GlassInlinePicker`, `GlassWheelPicker`, `GlassNumberPicker`, `GlassDatePicker`, `GlassMultiDatePicker`, `GlassTimePicker`, `GlassColorPicker` | `Picker`、滚轮/日期/时间与 `ColorPicker` |
| `GlassGauge`, `GlassLinearGauge`, `GlassProgressView`, `GlassProgressSpinner` | `Gauge`, 线性仪表、`ProgressView` |

### 2.4 导航、搜索与分屏（13）

| 组件 | SwiftUI 27 对应 |
| :--- | :--- |
| `GlassTopAppBar`, `GlassTopBlurBar`, `GlassScrollEdgeBar` | 顶栏、滚动边缘模糊与栏背景 |
| `GlassNavigationBar`, `GlassNavigationRail` | `TabView` 悬浮底栏、`NavigationSplitView` 侧栏 |
| `GlassTabRow`, `GlassScrollableTabRow`, `GlassSegmentedTabRow`, `GlassTabView` | 胶囊标签选择与 `TabView` |
| `GlassSearchOverlay` | 全屏搜索模式 |
| `GlassSplitView`, `GlassInspector`, `GlassSplitHandle` | `NavigationSplitView` + `.inspector` 与可拖拽分隔柄 |

### 2.5 弹层与菜单（14）

| 组件 | SwiftUI 27 对应 |
| :--- | :--- |
| `GlassPopover`, `GlassSheet`, `GlassAlert`, `GlassConfirmationDialog`, `GlassFullScreenCover`, `GlassDisclosureGroup` | `.popover`, `.sheet`, `.alert`, `.confirmationDialog`, `.fullScreenCover`, `DisclosureGroup` |
| `GlassDropdownField`, `GlassIconMenu`, `GlassContextMenu`, `GlassToolbarOverflowMenu` | `Picker` / `Menu`, `.contextMenu`, `.toolbar` 溢出菜单 |
| `GlassDialog`, `GlassBottomSheet`（`GlassDialogButton` 见 2.2） | 模态对话框与贴底 sheet 的玻璃版本 |
| `GlassTooltip`, `GlassTooltipBox` | `.help` / 气泡提示 |

### 2.6 数据视图与容器（18）

| 组件 | SwiftUI 27 对应 |
| :--- | :--- |
| `GlassTable`, `GlassTreeView`, `GlassListRow` | `Table`、`OutlineGroup`/层级树、`List` 行 |
| `GlassCard`, `GlassSectionHeader`, `GlassImageFrame`, `GlassDropZone`, `GlassSwipeRow`, `GlassReorderList`（`GlassGroupBox` 见 2.2） | 卡片、区块标题、内容框、拖放、滑动操作与排序 |
| `GlassBadge`, `GlassEmptyState`, `GlassPullToRefreshButton` | 徽标、`ContentUnavailableView`、`refreshable` 触发按钮 |
| `GlassSparkline`, `GlassBarChart`, `GlassAreaChart`, `GlassDonutChart`, `GlassHeatmapChart`, `GlassScatterChart` | SwiftUI Charts 对应图表 |

总计 4 + 15 + 17 + 13 + 14 + 18 = **81** 个唯一顶层函数（含 `GlassUITheme` 外观根、`GlassScene` 与图表）。六个分组互不重复。

## 3. 交互与动效审计结论

- 所有保留的交互玻璃组件共享 `rememberGlassPressProgress`：105 ms 最短保持、0.085 压缩深度与 `pressUp` 回弹；按压缩放、焦点/选中态与禁用态均有真实点击语义或明确禁用状态。
- `GlassContextMenu` 使用 `MutableTransitionState` 驱动弹出 enter/exit；`GlassDropdown` 菜单首次弹出带 0→1 展开进度；`GlassToolbarOverflowMenu` 默认触发器统一使用 `GlassIconButton`。
- 目录页由 `GlassEffectContainer(backdrop = pageBackdrop)` 提供页面 backdrop；没有 backdrop 的弹层走 fallback 路径，并通过 `glassFallbackEdge` 保留 AppleGlass 边缘 overlay。
- 返回按钮在 `backStackSize > 1` 时 `pop()`，只有一项时 `replace(Route.Main)`；直接 `shot_page=catalog` 启动也可返回首页。

## 4. 验证

- `:glassui-glass:desktopTest`：**159 项通过**，0 失败、0 跳过；`desktopTest` 中与动态取色绑定的两项测试随该能力删除，其余导航颜色与底部面板测试改为标准浅/深色断言。
- `:glassui-material:desktopTest`：**4 项通过**，0 失败。
- `:example:android:assembleDebug` 与 `:docs:demo:compileKotlinWasmJs` 成功；APK `GlassUI-v1.1.0(6)-debug.apk`（14,958,439 bytes）。
- MuMu Android 15（`emulator-5556`）安装 v6 APK；刷新 8 张基线后独立复验 8/8 PASS，`mismatch_ratio = 0.0`。
- 文档与示例不再引用已删 API；`spotlessCheck` 仍有既有非自动修复项（公开 API 参数顺序、`Modifier.composed`、属性命名），不属于本轮删除组件或命名迁移引入的编译/测试失败。
