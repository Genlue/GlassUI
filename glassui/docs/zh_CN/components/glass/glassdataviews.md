# 数据与导航视图

## 可排序、多选表格

`GlassTable` 对齐 SwiftUI `Table`：可排序表头、数值感知比较、多选复选框、列对齐与无障碍状态描述。

```kotlin
var selection by remember { mutableStateOf(emptySet<Int>()) }
GlassTable(
    headers = listOf("名称", "分数"),
    rows = listOf(listOf("B", "10"), listOf("A", "2"), listOf("C", "100")),
    sortable = true,
    selectable = true,
    selectedRowIndices = selection,
    onSelectionChange = { selection = it },
)
```

`compareGlassTableCells` 对数值按数值比较、文本按忽略大小写比较。点击未排序列升序排序，再次点击反转方向；排序后选择集合仍保存**原始行号**。

## 可拖拽分栏与检视面板

`GlassSplitView` 在实体主内容两侧悬浮 AppleGlass 侧栏与检视栏，两者均带可拖拽分隔条与最小/最大宽度约束，折叠动画与拖拽可同时存在。

```kotlin
var sidebarWidth by remember { mutableStateOf(LiquidGlassTokens.SidebarWidth) }
GlassSplitView(
    backdrop = pageBackdrop,
    sidebarWidth = sidebarWidth,
    minSidebarWidth = 180.dp, maxSidebarWidth = 380.dp,
    onSidebarWidthChange = { sidebarWidth = it },
    inspectorVisible = showInspector,
    sidebar = { SidebarContent() },
    inspector = { InspectorContent() },
) { MainContent() }
```

侧栏使用 `Sidebar` 角色，检视栏使用 `Inspector` 角色；`GlassSplitHandle` 提供本地化 `contentDescription` 和按压握持高亮。

## 导航与数据视图

| 组件 | 用途 |
| --- | --- |
| `GlassListRow` | 实体分组列表行 |
| `GlassTreeView` | 可展开层级树 |
| `GlassTabView` | 支持最小化胶囊的 TabView |
| `GlassBadge` | 徽标 |
| `GlassEmptyState` | 空状态呈现 |
| `GlassSparkline`、`GlassBarChart`、`GlassAreaChart`、`GlassDonutChart` | 图表 |
| `GlassDisclosureGroup` | 折叠组 |
| `GlassSwipeRow` / `GlassReorderList` | 侧滑操作与排序控件 |
| `GlassDropZone` / `GlassImageFrame` | 内容容器（`GlassDropZone` 支持可选 `onClick`） |

`GlassSwiftUIExtras` 另提供 `GlassGroupBox`、`GlassPullToRefreshButton`（`idleLabel` / `refreshingLabel`）、`GlassToolbarOverflowMenu`、`GlassHeatmapChart`、`GlassScatterChart`、`GlassScrollEdgeBar`。灵动岛、模拟桌面小组件等系统专属场景有意不作为组件提供。
