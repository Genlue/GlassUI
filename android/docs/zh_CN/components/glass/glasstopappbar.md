---
title: GlassTopBar
---

# GlassTopBar

`GlassTopBar` 是 SwiftUI 27 风格的顶栏：悬浮在纯色页面内容之上的毛玻璃 chrome，**标题水平居中、大号加粗**
（22 sp、`FontWeight.Bold`），左右两侧为对称的 leading / trailing 槽位。只有顶栏本身是玻璃，下方嵌入的内容面板保持纯色。
顶栏 leading 槽位是**导航铬层**（二级页的玻璃圆形返回按钮）；根页面留空，让居中标题独占。

<div style="position: relative; height: 440px; border-radius: 10px; overflow: hidden; border: 1px solid #777;">
    <iframe id="demoIframe" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; border: none;" src="../../compose/index.html?id=glassTopAppBar" title="Demo" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin"></iframe>
</div>

::: warning 背景采样
记录背景时必须是不含玻璃表面自身的不透明页面。见[玻璃表面](/zh_CN/guide/glass#background-sampling)。
:::

## 导入

```kotlin
import top.yukonga.glassui.kmp.glass.GlassTopBar
import top.yukonga.glassui.kmp.glass.GlassTopBarTitleAlignment
import top.yukonga.glassui.kmp.glass.GlassType
```

## 基本用法

```kotlin
GlassTopBar(
    title = "组件",
    backdrop = backdrop,
    showDivider = listState.canScrollBackward,
    titleAlpha = { if (scrolledPastTitle) 1f else 0f },
    applyDefaultInsets = false,
    contentPadding = PaddingValues(top = padding.calculateTopPadding() + 6.dp, bottom = 8.dp, start = 12.dp, end = 12.dp),
    // 二级页（被 push 的页面）：leading 自动渲染规范的玻璃圆形返回铬层。
    onBack = { navigator.pop() },
    trailing = {
        GlassIconButton(onClick = onAdd, contentDescription = "添加") {
            Icon(
                painter = rememberSymbolPainter(GlassIcons.Symbol.Add),
                contentDescription = null,
                tint = ink,
                modifier = Modifier.size(GlassIconSize.Toolbar),
            )
        }
    },
)
```

## 槽位规范

- **leading = 后退 / 导航铬层。** 二级页传入 `onBack`（或在 `leading` 中放置 `GlassTopBarBackButton`）：规范的返回铬层是圆形液态玻璃 `GlassIconButton`，内含返回箭头，触控区 `48 dp`。根页面不传 `onBack`，`leading` 留空。
- **顶栏禁止放主题切换或全局设置。** 主题模式（跟随系统 / 浅色 / 深色）只放在**设置页内容**里，例如 `GlassFormSection` 中的 `GlassSegmentedPicker`。把深浅模式切换塞进 leading 会占用用户预期的“返回”导航位，是反模式。
- leading 只放导航控件（返回、侧栏/菜单按钮）；`trailing` 放页面操作与更多菜单。
- 顶栏不裁剪内容：返回/操作图标按钮的按压缩放与阴影在顶栏边缘保持完整。

## 属性

| 属性名 | 类型 | 说明 | 默认值 | 必填 |
| --- | --- | --- | --- | --- |
| title | String | 顶栏内联标题（页面大标题可见时可留空） | - | 是 |
| modifier | Modifier | 应用于顶栏的 Modifier | Modifier | 否 |
| backdrop | Backdrop? | 顶栏毛玻璃采样的背景 | `LocalGlassSceneBackdrop.current` | 否 |
| showDivider | Boolean | 是否在底边绘制细分割线 | true | 否 |
| blurRadius | Float | 毛玻璃模糊半径 | 22f | 否 |
| titleAlignment | GlassTopBarTitleAlignment | `Center`（默认，SwiftUI 27）或 `Leading` | GlassTopBarTitleAlignment.Center | 否 |
| titleStyle | TextStyle | 标题字体样式 | `GlassType.TopBarTitle`（22 sp Bold） | 否 |
| titleColor | Color | 标题颜色 | `LiquidGlassTokens.primaryInk(isDark)` | 否 |
| titleAlpha | () -> Float | 每帧标题透明度（滚动后淡入） | `{ 1f }` | 否 |
| applyDefaultInsets | Boolean | 是否附加状态栏顶部 inset；宿主已通过 `contentPadding` 处理安全区时传 `false` | true | 否 |
| contentPadding | PaddingValues | 顶栏内部内边距 | `PaddingValues(horizontal = 12.dp, vertical = 8.dp)` | 否 |
| leading | (@Composable RowScope.() -> Unit)? | 左侧导航铬层槽位（返回 / 菜单按钮）；只用于导航，禁止放主题切换或全局设置；返回按钮优先用 `onBack` | null | 否 |
| trailing | (@Composable RowScope.() -> Unit)? | 右侧槽位（操作 / 更多菜单） | null | 否 |
| onBack | (() -> Unit)? | 非空时在左侧槽位自动渲染规范的玻璃圆形返回按钮（`GlassTopBarBackButton`），位于额外 `leading` 内容之前；二级页传返回回调，根页面传 `null` | null | 否 |
| backContentDescription | String | 自动返回按钮的无障碍描述 | `GlassTopBarDefaults.BackContentDescription`（"Back"） | 否 |

## 设计语言

- 标题**默认水平居中**于对称的 leading / trailing 槽位之间，并使用大号加粗样式。
- 二级页 leading 槽位是返回铬层；根页面左侧不放任何控件。
- 主题模式只在设置页内容中切换（`GlassSegmentedPicker` / `GlassFormSection`），禁止放进顶栏。
- `GlassTopBarBackButton` 使用顶栏墨水色、`GlassIconSize.Toolbar` 图标与 `GlassIconSize.TouchTarget` 触控区；RTL 下自动镜像箭头。
- 顶栏是悬浮玻璃 chrome；下方页面内容保持纯色（见[玻璃表面](/zh_CN/guide/glass#设计语言swiftui-27)）。
- 工具栏图标使用 `GlassIconSize.Toolbar`（22 dp），按钮触控区为 `GlassIconSize.TouchTarget`（48 dp）。
