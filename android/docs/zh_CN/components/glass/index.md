# Glass 组件

`glassui-glass` 在统一的 AppleGlass 光学核心（`LiquidGlass` + `glassEffect`）上，实现对齐 SwiftUI 27 / iOS 27 的控件、导航、弹层与数据表面。

> **设计语言：** 嵌入内容面板一律纯色（`GlassFormSection`、`GlassGroupBox`、`GlassDisclosureGroup`、`GlassTable`、`GlassDatePicker`、`GlassSwipeRow`、`GlassReorderList`、`GlassEmptyState`、`GlassSplitView` 各面板、`GlassCard`）；玻璃只用于悬浮 chrome（`GlassTopBar`、`GlassNavigationBar`、`GlassNavigationRail`、`GlassTabRow`、图标/按钮）与浮层。字体大而粗（`GlassType`），图标 22–30 dp（`GlassIconSize`），`GlassTopBar` 标题居中。

## 组件

| 分类 | 组件 |
| --- | --- |
| [控件与操作](./glasscontrols) | `GlassButton`、`GlassMenuButton`、`GlassLink`、`GlassControlGroup`、`ProvideGlassSwitch`、`GlassToggle`、`GlassSlider`、`GlassSegmentedPicker`、`GlassDivider`、`GlassLabel`、`GlassLabeledContent`、`GlassFormSection`、`GlassGroupBox` |
| [输入与选择器](./glassinputsselectors) | `GlassSearchField`、`GlassSecureField`、`GlassTextEditor`、`GlassSearchScopeBar`、`GlassColorPicker`、`GlassStepper`、`GlassPicker`、`GlassInlinePicker`、`GlassWheelPicker`、`GlassNumberPicker`、`GlassDatePicker`、`GlassMultiDatePicker`、`GlassTimePicker`、`GlassGauge`、`GlassLinearGauge`、`GlassProgressView` |
| [弹层与菜单](./glassoverlays) | `GlassDropdownField`、`GlassIconMenu`、`GlassContextMenu`、`GlassToolbarOverflowMenu`、`GlassPopover`、`GlassSheet`、`GlassAlert`、`GlassConfirmationDialog`、`GlassDisclosureGroup`、`GlassFullScreenCover`、`GlassTooltipBox`、`GlassTooltip` |
| [数据与导航视图](./glassdataviews) | `GlassTable`、`GlassSplitView`、`GlassInspector`、`GlassTreeView`、`GlassTabView`、`GlassBadge`、`GlassEmptyState`、图表、`GlassDisclosureGroup`、`GlassSwipeRow`、`GlassReorderList`、`GlassDropZone`、`GlassImageFrame` |
| [外观与 Token](./glassappearance) | `GlassUITheme`、12 个标准 `GlassSurfaceRole` 表、降低透明度、失焦柔化与视觉回归入口 |
| [GlassIconButton](./glassiconbutton) | 圆形玻璃图标按钮 |
| [GlassTopBar](./glasstopappbar) | 标题居中的玻璃顶栏（下方内容纯色） |
| [GlassNavigationBar](./glassnavigationbar) | 悬浮玻璃导航栏 |
| [GlassNavigationRail](./glassnavigationrail) | 悬浮玻璃侧边栏 |
| [GlassSearchOverlay](./glasssearchoverlay) | 全屏液态玻璃搜索浮层 |
| [GlassTabRow](./glasstabrow) | 独立胶囊玻璃标签栏 |
| [GlassDialog](./glassdialog) | 遮罩之上的玻璃对话框 |
| [GlassBottomSheet](./glassbottomsheet) | 贴底玻璃抽屉 |
| [GlassCard](./glasscard) | 默认纯色内容卡片（传 `style = GlassSurfaceStyle.Glass` 才用玻璃） |

## 配置

依赖与背景采样配置见[玻璃表面](/zh_CN/guide/glass#配置)。图标统一来自 `glassui-icons-symbol` 的 `GlassIcons.Symbol`；`GlassSymbols` 只是这些符号的薄兼容门面。

## 外观根注入

```kotlin
GlassUITheme(
    clarity = 0.5f,
    reduceTransparency = false,
    appearsActive = true,
) { AppContent() }
```

背景采样不能包含玻璃表面自身，见[外观与 Token](./glassappearance) 与[背景采样](/zh_CN/guide/glass#background-sampling)。
