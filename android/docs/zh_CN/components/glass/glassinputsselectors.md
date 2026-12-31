# 输入与选择器

## 文本输入

```kotlin
GlassSearchField(value = query, onValueChange = { query = it }, placeholder = "搜索...", showMicButton = true, onMicClick = { startDictation() })
GlassSecureField(value = password, onValueChange = { password = it }, placeholder = "输入密码")
GlassTextEditor(value = notes, onValueChange = { notes = it }, minHeight = 96.dp)
```

库内所有默认占位符均为英文中性文案，App 应传入本地化字符串。搜索清除与语音输入均带无障碍描述。

## 步进器、选择器与仪表

| 组件 | 用途 |
| --- | --- |
| `GlassStepper` | 可访问的减/加步进器 |
| `GlassPicker` | 紧凑菜单选择器 |
| `GlassInlinePicker` / `GlassWheelPicker` | 内联勾选列表 / 滚轮选择 |
| `GlassNumberPicker` | 数值范围滚轮 |
| `GlassDatePicker` / `GlassMultiDatePicker` / `GlassTimePicker` | 日期与时间选择 |
| `GlassGauge` / `GlassLinearGauge` / `GlassProgressView` | 环形、线性与进度指示 |
| `GlassSearchScopeBar` | 搜索范围选择 |

日期与时间选择器默认保持语言中立（英文标签）。`GlassDatePicker` 支持 `weekdayLabels`、`monthTitle`、`previousMonthLabel` / `nextMonthLabel`，`GlassMultiDatePicker` 支持 `weekdayLabels` / `headerText`，`GlassTimePicker` 支持 `hourLabel` / `minuteLabel`；示例页中给出了完整的中文配置。

## 取色器（HSV + 透明度 + Hex + 吸管）

`GlassColorPicker` 实现完整的取色流程：

- 8 个预设色板
- 连续 HSV 饱和度/明度面板（支持点击与拖动）
- 色相滑杆与棋盘格透明度滑杆
- 可编辑 `#RGB`、`#RRGGBB`、`#RRGGBBAA` 十六进制输入
- 吸管模式：点击吸管后点选任意预设色板取色
- 通过 `GlassColorPickerLabels` 注入全部可见与无障碍文案

```kotlin
var color by remember { mutableStateOf(Color(0xFF3482FF)) }
GlassColorPicker(
    selectedColor = color,
    onColorSelected = { color = it },
    labels = GlassColorPickerLabels(
        title = "颜色", presets = "预设色板", hue = "色相",
        saturation = "饱和度", brightness = "明度", alpha = "透明度",
        hex = "十六进制颜色", eyedropper = "吸管", eyedropperHint = "点击色板取色",
    ),
    backdrop = backdrop,
)
```

`toGlassHsv`、`glassColorFromHsv`、`toGlassHex`、`parseGlassHexColor` 由 `GlassColorMathTest` 覆盖。
