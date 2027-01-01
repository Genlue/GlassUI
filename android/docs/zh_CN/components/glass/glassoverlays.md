# 弹层与菜单

所有悬浮菜单都通过 `LiquidGlass.Overlay` 采样页面背景，并应用 `ContextMenu` / `Popover` / `Modal` 角色表。菜单实现已收口为一套：`GlassDropdownField`、`GlassIconMenu`、`GlassContextMenu`、`GlassPopover`。

## 下拉与图标菜单

```kotlin
GlassDropdownField(
    title = "蓝牙协议栈日志",
    summary = "选择日志输出级别",
    items = listOf("Info", "Debug", "Trace"),
    selectedIndex = logLevel,
    onSelectedIndexChange = { logLevel = it },
    backdrop = pageBackdrop,
)

GlassIconMenu(
    sections = listOf(
        GlassMenuSection(title = "排序", items = listOf(
            GlassMenuItem("最新", onClick = { sort = 0 }, selected = sort == 0),
            GlassMenuItem("最早", onClick = { sort = 1 }, selected = sort == 1),
        )),
    ),
    backdrop = pageBackdrop,
    contentDescription = "排序选项",
) { open ->
    IconButton(onClick = open) { Icon(GlassIcons.Symbol.More.toImageVector(), contentDescription = null) }
}
```

## 响应式工具栏溢出

`GlassToolbarOverflowMenu` 会按可用宽度测量，末尾 `pinnedTailCount` 个动作保持在尾部，前序动作自动折叠进 `...` 菜单；`items` 仍可作为始终位于菜单内的条目。

```kotlin
GlassToolbarOverflowMenu(
    items = emptyList(),
    actions = listOf(
        GlassContextMenuItem("分享", icon = shareIcon, onClick = { share() }),
        GlassContextMenuItem("导出", icon = exportIcon, onClick = { export() }),
        GlassContextMenuItem("收藏", icon = starIcon, onClick = { star() }),
    ),
    pinnedTailCount = 1,
    backdrop = chromeBackdrop,
    menuBackdrop = pageBackdrop,
)
```

## 上下文菜单、气泡、抽屉与警告框

| 组件 | 对应 SwiftUI 27 |
| --- | --- |
| `GlassContextMenu` | `.contextMenu`（右键 / 长按） |
| `GlassPopover` | `.popover` |
| `GlassSheet` | 带 `Auto` / `Medium` / `Large` 吸附档位的 `.sheet` |
| `GlassAlert` | 可带输入框的 `.alert` |
| `GlassConfirmationDialog` | `.confirmationDialog` |
| `GlassFullScreenCover` | `.fullScreenCover` |
| `GlassDisclosureGroup` | `DisclosureGroup` |

`GlassPopover` 会按内容固有宽度包裹（不再强制最小宽度），上限 `300 dp`，长文本自动换行；`GlassSheet` 的 `Large` 档位在矮屏上也会在顶部保留可点击的遮罩区域；`GlassSheet`、`GlassAlert` 与 `GlassConfirmationDialog` 共用 `GlassSurfaceRole.Modal` 的磨砂模糊/遮罩区间与 `LiquidGlassTokens.modalScrim`，底层页面文字会被充分压低。 所有悬浮类角色（`Modal`、`Popover`、`ContextMenu`、`Toast`、`Toolbar`、`Chrome`、`TabBar`、`ControlLens`）统一解析到同一中性灰 tint 族（亮 `#F2F2F7` / 暗 `#8E8E8E`）与唯一 AppleGlass-17 面色，弹窗、表单、气泡、菜单与 Toast 不再出现纯黑或纯白块。

抽屉、警告框与对话框文案均为参数（`doneLabel`、`confirmText`、`cancelText`、`inputPlaceholder` 等），默认英文。

## 轻提示与应用层流程

`GlassTooltipBox` 与 `GlassTooltip` 提供锚定式提示。

分享面板、照片选择器、文件导入器属于平台/应用层流程，不是组件库组件；请用 `GlassSheet`、`GlassListRow`、`GlassButton` 与平台自身的选择/分享 API 组合，数据与回调由应用提供。组件库有意不提供灵动岛、模拟桌面小组件等系统专属场景。
