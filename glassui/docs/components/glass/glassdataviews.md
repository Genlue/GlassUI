# Data & Navigation Views

## Sortable, Multi-select Table

`GlassTable` mirrors SwiftUI `Table`: sortable headers, numeric-aware comparison, multi-row selection checkboxes, column alignment and accessibility state descriptions.

```kotlin
var selection by remember { mutableStateOf(emptySet<Int>()) }
GlassTable(
    headers = listOf("Name", "Score"),
    rows = listOf(listOf("B", "10"), listOf("A", "2"), listOf("C", "100")),
    sortable = true,
    selectable = true,
    selectedRowIndices = selection,
    onSelectionChange = { selection = it },
)
```

`compareGlassTableCells` compares numeric cells numerically and text cells case-insensitively. Tapping an unsorted header sorts ascending; tapping again reverses direction. Selected sets always store **original row indices**, even while rows are re-ordered by sort.

## Resizable Split View & Inspector

`GlassSplitView` floats an AppleGlass sidebar and inspector around a solid content canvas. Both panes have draggable handles with min/max width clamps; collapse animations and drag-resizing coexist.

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

`GlassInspector` uses the `Inspector` role, the sidebar uses `Sidebar`; `GlassSplitHandle` exposes a localized `contentDescription` for accessibility and a pressed grip state.

## Navigation & Data Views

| Component | Purpose |
| --- | --- |
| `GlassListRow` | Solid grouped list row with optional chevron/icon |
| `GlassTreeView` | Hierarchical expandable tree |
| `GlassTabView` | TabView with minimized pill |
| `GlassBadge` | Badge label |
| `GlassEmptyState` | Empty-state presentation |
| `GlassSparkline`, `GlassBarChart`, `GlassAreaChart`, `GlassDonutChart` | Charts |
| `GlassDisclosureGroup` | Expandable group |
| `GlassSwipeRow` / `GlassReorderList` | Edge actions and reorder controls |
| `GlassDropZone` / `GlassImageFrame` | Content containers (`GlassDropZone` accepts an optional `onClick`) |

`GlassSwiftUIExtras` also provides `GlassGroupBox`, `GlassPullToRefreshButton` (`idleLabel` / `refreshingLabel`), `GlassToolbarOverflowMenu`, `GlassHeatmapChart`, `GlassScatterChart` and `GlassScrollEdgeBar`. OS-only scenes such as Dynamic Island or mock desktop widgets are intentionally not components.
