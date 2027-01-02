# GlassNavigationBar

`GlassNavigationBar` 是用于主要页面切换的悬浮玻璃导航栏。胶囊按目的地数量取**自然宽度**（`items.size × 76 dp`，上限 `380 dp` 且受可用行宽约束），并通过 `alignment` 支持**居中（`Center`）**与**左/起始对齐（`Start`）**：无右侧附加按钮时**默认居中对齐**；当右侧存在额外操作（`onSearch` 搜索胶囊或 `trailingAction` 圆形按钮）时自动切换为**左/起始对齐**（锚定起始 `16 dp` 安全区，尾部操作锚定右侧安全区）。调用方也可显式传入 `alignment` 覆盖默认行为。选中状态和页面导航由调用方管理。

<div style="position: relative; height: 320px; border-radius: 10px; overflow: hidden; border: 1px solid #777;">
    <iframe id="demoIframe" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; border: none;" src="../../../compose/index.html?id=glassNavigationBar" title="Demo" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin"></iframe>
</div>

::: warning 背景采样
采样区域应包含不透明背景，并排除玻璃表面自身。见[玻璃表面](/zh_CN/guide/glass#background-sampling)。
:::

## 引入

```kotlin
import top.yukonga.glassui.kmp.glass.GlassNavigationBar
import top.yukonga.glassui.kmp.glass.GlassNavigationBarAlignment
import top.yukonga.glassui.kmp.glass.GlassNavigationBarDefaults
import top.yukonga.glassui.kmp.glass.GlassNavigationItem
```

## 基本用法

将导航栏及尾部操作放在背景采样范围之外。传入 `backdrop = null` 时使用主题的 `surfaceContainer` 填充色。导航栏自带 `16 dp` 水平外边距、自然宽度胶囊、与尾部内容 `12 dp` 间距以及等宽导航项；没有右侧附加按钮时默认**居中对齐**，传入 `onSearch` 或 `trailingAction` 时自动**左对齐**在起始边（也可通过 `alignment = GlassNavigationBarAlignment.Center` 或 `GlassNavigationBarAlignment.Start` 手动指定）。

`homeIcon` 和 `libraryIcon` 是页面提供的 `ImageVector` 图标：

```kotlin
var selectedIndex by remember { mutableIntStateOf(0) }
val items = listOf(
    GlassNavigationItem(homeIcon, label = "首页"),
    GlassNavigationItem(libraryIcon, label = "资料库"),
)

GlassNavigationBar(
    items = items,
    selectedIndex = selectedIndex,
    onSelect = { selectedIndex = it },
    backdrop = backdrop,
    modifier = Modifier.padding(horizontal = 24.dp),
)
```

胶囊不会为了撑满整行而拉伸 2–3 个目的地：它按 `items.size × 76 dp`（受可用宽度约束）保持紧凑，无尾部操作时居中显示，有尾部操作或显式指定 `GlassNavigationBarAlignment.Start` 时贴齐起始边；导航项在胶囊内等宽排列，标签单行省略。按下和拖动时只预览指示器位置，松手后才通过 `onSelect` 提交一次最终目的地。指示器会跟随调用方已提交的 `selectedIndex` 归位，外部选中项变化也会更新。取消手势恢复当前选择，不触发回调。键盘和无障碍激活仍立即选中。纯图标项目应提供 `contentDescription`。

## 组件状态

### 显示与隐藏

```kotlin
GlassNavigationBar(
    items = items,
    selectedIndex = selectedIndex,
    onSelect = { selectedIndex = it },
    backdrop = backdrop,
    visible = showNavigation,
)
```

通过 `visible` 显示或隐藏导航栏，`alpha` 用于控制材质透明度。

## 属性

### GlassNavigationBar 属性

| 属性名 | 类型 | 说明 | 默认值 | 是否必须 |
| --- | --- | --- | --- | --- |
| items | List\<GlassNavigationItem> | 按顺序排列的目的地 | - | 是 |
| selectedIndex | Int | 当前目的地索引 | - | 是 |
| onSelect | (Int) -> Unit | 指针、键盘和无障碍选择的回调 | - | 是 |
| backdrop | Backdrop? | 背景采样源；null 时使用主题纯色填充 | - | 是 |
| modifier | Modifier | 应用于胶囊和尾部操作组合的修饰符 | Modifier | 否 |
| defaultWindowInsetsPadding | Boolean | 是否应用窗口嵌入边距及基于屏幕圆角的底部间距，见[窗口边距](#窗口边距) | true | 否 |
| shape | LiquidSquircleShape | 胶囊形状 | LiquidSquircleShape(CornerSize(50), CornerSize(50), CornerSize(50), CornerSize(50)) | 否 |
| alpha | Float | 胶囊材质透明度乘数 | 1f | 否 |
| visible | Boolean | 整个组合的目标可见状态 | true | 否 |
| shadow | GlassShadow? | 胶囊阴影，null 表示不绘制 | GlassShadows.Float | 否 |
| height | Dp | 胶囊最小高度 | GlassNavigationBarDefaults.Height | 否 |
| material | LiquidGlass? | 胶囊主体，null 表示不使用显式材质色层 | GlassNavigationBarDefaults.material() | 否 |
| indicatorColor | Color | 静止时的指示器填充色 | GlassNavigationBarDefaults.indicatorColor() | 否 |
| indicatorPressedColor | Color | 按下时的指示器填充色 | GlassNavigationBarDefaults.indicatorPressedColor() | 否 |
| selectedColor | Color | 选中图标和标签颜色 | GlassTheme.colorScheme.onBackground | 否 |
| unselectedColor | Color | 未选中图标和标签颜色 | GlassTheme.colorScheme.onBackground | 否 |
| trailingAction | (@Composable () -> Unit)? | 胶囊外的独立圆形操作，锚定右侧安全区（与搜索胶囊同时存在时排在其后）；添加或移除时平滑调整缩放、透明度、间距和可用胶囊宽度 | null | 否 |
| onSearch | (() -> Unit)? | 非空时在右侧显示玻璃搜索胶囊（与胶囊等高、宽 `SearchCapsuleWidth`），点击触发该回调；不传则右侧留空 | null | 否 |
| searchLabel | String | 搜索胶囊内的文字 | `GlassNavigationBarDefaults.SearchLabel` ("Search") | 否 |
| searchContentDescription | String? | 搜索胶囊的无障碍描述；未指定时回退到 `searchLabel` | null | 否 |
| alignment | GlassNavigationBarAlignment | 水平对齐方式（`Center` 居中 / `Start` 左对齐）；无右侧附加按钮时默认 `Center`，有 `onSearch` 或 `trailingAction` 时默认 `Start` | `GlassNavigationBarDefaults.defaultAlignment(trailingAction != null \|\| onSearch != null)` | 否 |

### GlassNavigationItem 属性 {#glassnavigationitem}

| 属性名 | 类型 | 说明 | 默认值 | 是否必须 |
| --- | --- | --- | --- | --- |
| icon | ImageVector | 目的地图标 | - | 是 |
| label | String? | 图标下方的标签 | null | 否 |
| contentDescription | String? | 无障碍描述，未指定时使用 label | null | 否 |
| badge | (@Composable () -> Unit)? | 显示在该项图标上的可选徽章，通常是一个 `Badge` | null | 否 |

### GlassNavigationBarDefaults 对象 {#glassnavigationbardefaults}

#### 常量

| 常量名 | 类型 | 说明 | 默认值 |
| --- | --- | --- | --- |
| Height | Dp | 胶囊最小高度 | 56.dp |
| TabWidth | Dp | 单个目的地的自然宽度 | 76.dp |
| MaxBarWidth | Dp | 胶囊最大宽度 | 380.dp |
| MinTabWidth | Dp | 空间紧张时单个 Tab 的最小宽度 | 64.dp |
| MaxTabWidth | Dp | 单个 Tab 的最大宽度 | 92.dp |
| HorizontalMargin | Dp | 左右外边距 | 16.dp |
| ActionSpacing | Dp | 胶囊、搜索胶囊与圆形操作之间的间距 | 12.dp |
| SearchCapsuleWidth | Dp | 右侧玻璃搜索胶囊宽度 | 104.dp |
| SearchIconSize | Dp | 搜索胶囊内图标尺寸 | 20.dp |
| SearchLabel | String | 搜索胶囊默认文字（`const`） | "Search" |
| IconSize | Dp | 目的地图标尺寸 | 24.dp |
| LabelSize | Dp | 按当前密度转换为 sp 的标签字号 | 11.dp |
| LargeLabelSize | Dp | 字体缩放至少为 1.6 时的标签字号 | 15.dp |
| ContentPaddingVertical | Dp | 图标与标签组合的垂直内边距 | 4.dp |
| LabelSpacing | Dp | 图标与标签间距 | 1.dp |
| IndicatorPaddingVertical | Dp | 指示器上下内缩 | 4.dp |
| ContentPaddingHorizontal | Dp | 目的地的水平内缩 | 4.dp |
| IndicatorOverhang | Dp | 指示器在目的地两侧各延伸的距离 | 0.dp |
| PressedAlpha | Float | 按下时的目的地内容透明度 | 0.6f |

#### 方法

| 方法名 | 返回类型 | 说明 |
| --- | --- | --- |
| material() | LiquidGlass | 随主题选择的 `LiquidGlass.Regular.withRole(GlassSurfaceRole.TabBar)` |
| indicatorColor() | Color | 浅色模式为透明度 0.06 的黑色，深色模式为透明度 0.12 的白色 |
| indicatorPressedColor() | Color | 浅色模式为透明度 0.16 的黑色，深色模式为透明度 0.26 的白色 |

## 进阶用法

### 窗口边距

`defaultWindowInsetsPadding = true`（默认）时，整组底栏的底部间距取系统底部嵌入边距与最小间距 `(R × 0.38).coerceIn(12.dp, 28.dp)` 中的较大值，其中 `R` 为屏幕圆角半径，规则与 `FloatingNavigationBar` 相同。`R` 未知或为 0 时（除 Android 外的所有平台）最小间距为 21.dp。iOS 上底栏会向主屏幕指示条区域下沉 13.dp，并与底边保持至少 21.dp，以对齐原生标签栏。

设置 `defaultWindowInsetsPadding = false` 可自行处理窗口边距。

### 右侧玻璃搜索胶囊

传入 `onSearch` 会在尾部显示一个玻璃搜索胶囊：锚定右侧安全区、与导航胶囊等高（`GlassNavigationBarDefaults.SearchCapsuleWidth` = `104 dp`），沿用导航栏解析后的玻璃材质、`MinLegibilityBlur` 模糊下限和阴影，带按压缩放反馈，按压透镜绘制在搜索图标/文字之下：

```kotlin
GlassNavigationBar(
    items = items,
    selectedIndex = selectedIndex,
    onSelect = { selectedIndex = it },
    backdrop = backdrop,
    onSearch = { openSearch() },
    searchLabel = "搜索",
)
```

`onSearch` 与 `trailingAction` 都不传时，右侧完全留空。两者同时提供时，搜索胶囊紧随 Tab 胶囊之后，圆形操作锚定最右，相邻元素间距统一 `12 dp`。尾部内容占用空间时胶囊会等宽收缩，不溢出、不截断。

### 独立尾部操作

在 `trailingAction` 中传入 `GlassIconButton`，并指定背景采样源和尺寸；它锚定右侧安全区，直径与胶囊高度一致（`== barHeight`）：

```kotlin
import top.yukonga.glassui.kmp.glass.GlassIconButton

GlassNavigationBar(
    items = items,
    selectedIndex = selectedIndex,
    onSelect = { selectedIndex = it },
    backdrop = backdrop,
    trailingAction = {
        GlassIconButton(
            onClick = openSearch,
            backdrop = backdrop,
            size = GlassNavigationBarDefaults.Height,
        ) {
            Icon(searchIcon, contentDescription = "搜索")
        }
    },
)
```
