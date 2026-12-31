# 控件与操作

`glassui-glass` 的交互表面共享统一的 105ms 最短按压保持与弹性回弹物理（`rememberGlassPressProgress` / `GlassMotion.PRESS_MIN_HOLD_MS`），并全部读取中性 `LiquidGlass` 描述符。

## 按钮

```kotlin
GlassButton(
    onClick = { save() },
    style = GlassButtonStyle.GlassProminent,
    backdrop = backdrop,
    enabled = canSave,
    loading = saving,
    leadingIcon = { Icon(GlassIcons.Symbol.Ok.toImageVector(), contentDescription = null) },
) { Text("保存") }
```

| 样式 | 外观 |
| --- | --- |
| `Glass` | 页面背景之上的 AppleGlass 胶囊 |
| `GlassProminent` | 实心强调色胶囊 |
| `Destructive` | 系统红色破坏性操作 |
| `Tinted` | 柔和强调染色 |
| `Bordered` | 中性描边胶囊按钮（`.bordered`） |
| `Plain` | 纯文字强调操作 |

`GlassMenuButton`、`GlassLink`、`GlassControlGroup` 分别对应 SwiftUI `Menu`、`Link` 与分组胶囊控件。

## 开关、滑块与选择

```kotlin
ProvideGlassSwitch {
    Switch(checked = enabled, onCheckedChange = { enabled = it })
}
GlassToggle(checked = enabled, onCheckedChange = { enabled = it })
GlassSlider(value = volume, onValueChange = { volume = it }, accentColor = accent)
GlassSegmentedPicker(options = listOf("日", "周"), selectedIndex = mode, onSelect = { mode = it })
```

`GlassSlider` 使用 8dp 轨道与自包含 `trackBackdrop` 折射透镜，拖动时滑块放大并折射轨道。`ProvideGlassSwitch` 将全局 GlassUI `Switch` / `SwitchPreference` 接管为 `GlassToggle`。

## 表单布局

`GlassFormSection`、`GlassDivider`、`GlassLabel` / `GlassLabeledContent`、`GlassGroupBox` 用于构建纯净实体表单；液态玻璃只用于悬浮铬层。
