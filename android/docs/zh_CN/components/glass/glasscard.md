---
title: GlassCard
---

# GlassCard

`GlassCard` 是放在页面内容流或模态表面（如 [GlassBottomSheet](./glassbottomsheet)）中的 [Card](../basic/card)。
默认采用**纯色内容面板**（`GlassSurfaceStyle.Solid`）：不透明主题卡片底（亮 `#FFFFFF` / 暗 `#1B1C20`）加细描边，
不做背景采样、模糊、折射或高光。

仅当卡片本身需要作为玻璃悬浮时才传 `style = GlassSurfaceStyle.Glass`（在下方玻璃之上叠加半透明遮罩）。
SwiftUI 27 设计语言：嵌入面板保持纯色，玻璃只留给悬浮 chrome 与浮层。

<div style="position: relative; height: 360px; border-radius: 10px; overflow: hidden; border: 1px solid #777;">
    <iframe id="demoIframe" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; border: none;" src="../../compose/index.html?id=glassCard" title="Demo" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin"></iframe>
</div>

::: tip 材质说明
`GlassCard` 自身从不采样或模糊背景。纯色卡片绘制 `LiquidGlassTokens.cardBackground` + `cardBorder`；玻璃卡片只在周围玻璃之上绘制半透明遮罩。

圆角轮廓只作用在卡片的**背景层**，内容不会被裁剪：卡片内的按钮、列表行和控件即使贴着卡片边缘，按压缩放、玻璃透镜与阴影也保持完整。
:::

## 导入

```kotlin
import top.yukonga.glassui.kmp.glass.GlassCard
import top.yukonga.glassui.kmp.glass.GlassCardDefaults
import top.yukonga.glassui.kmp.glass.GlassSurfaceStyle
```

## 基本用法

```kotlin
// 默认：纯色内容卡片
GlassCard(
    modifier = Modifier.fillMaxWidth(),
    insideMargin = PaddingValues(horizontal = 16.dp, vertical = 18.dp),
    onClick = { /* 处理点击 */ },
) {
    Text("从相册选择")
}

// 显式选择悬浮玻璃卡片
GlassCard(
    modifier = Modifier.fillMaxWidth(),
    style = GlassSurfaceStyle.Glass,
) {
    Text("玻璃卡片")
}
```

## 属性

### GlassCard 属性

| 属性名 | 类型 | 说明 | 默认值 | 必填 |
| --- | --- | --- | --- | --- |
| modifier | Modifier | 应用于卡片的 Modifier | Modifier | 否 |
| cornerRadius | Dp | 卡片圆角 | GlassCardDefaults.CornerRadius（24.dp） | 否 |
| insideMargin | PaddingValues | 卡片内边距 | GlassCardDefaults.InsideMargin | 否 |
| style | GlassSurfaceStyle | `Solid`（不透明卡片 + 细描边）或 `Glass`（半透明玻璃卡片） | GlassSurfaceStyle.Solid | 否 |
| colors | CardColors | 填充色与内容色 | `GlassCardDefaults.colors(style)` | 否 |
| pressFeedbackType | PressFeedbackType | 按压反馈类型（可交互重载） | PressFeedbackType.None | 否 |
| showIndication | Boolean | 是否显示交互指示（可交互重载） | false | 否 |
| holdDownState | Boolean | 是否处于按住状态（可交互重载） | false | 否 |
| onClick | (() -> Unit)? | 点击回调（可交互重载） | null | 否 |
| onLongPress | (() -> Unit)? | 长按回调（可交互重载） | null | 否 |
| content | @Composable ColumnScope.() -> Unit | 卡片内容 | - | 是 |

### GlassCardDefaults 对象

| 成员 | 类型 | 说明 | 值 |
| --- | --- | --- | --- |
| CornerRadius | Dp | 默认圆角 | 24.dp（`LiquidGlassTokens.CardCornerRadius`） |
| BorderWidth | Dp | 纯色卡片细描边宽度 | 0.6.dp |
| InsideMargin | PaddingValues | 默认内边距 | CardDefaults.InsideMargin |
| color(style) | Color | 指定样式的主题填充色 | Solid：`#FFFFFF` / `#1B1C20`；Glass：半透明遮罩 |
| colors(style) | CardColors | 指定样式的默认卡片颜色 | `GlassCardDefaults.colors(style)` |
