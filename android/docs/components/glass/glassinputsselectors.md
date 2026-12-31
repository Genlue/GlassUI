# Inputs & Selectors

## Text Inputs

```kotlin
GlassSearchField(value = query, onValueChange = { query = it }, placeholder = "Search...", showMicButton = true, onMicClick = { startDictation() })
GlassSecureField(value = password, onValueChange = { password = it }, placeholder = "Enter password")
GlassTextEditor(value = notes, onValueChange = { notes = it }, minHeight = 96.dp)
```

All placeholder defaults are English; pass localized strings from the app. Search clear / voice buttons expose accessibility descriptions.

## Steppers, Pickers & Gauges

| Component | Purpose |
| --- | --- |
| `GlassStepper` | Accessible minus/plus value stepper |
| `GlassPicker` | Compact menu picker |
| `GlassInlinePicker` / `GlassWheelPicker` | Inline check list / wheel selection |
| `GlassNumberPicker` | Numeric range wheel |
| `GlassDatePicker` / `GlassMultiDatePicker` / `GlassTimePicker` | Date and time selection |
| `GlassGauge` / `GlassLinearGauge` / `GlassProgressView` | Circular, linear and determinate/indeterminate progress |
| `GlassSearchScopeBar` | Search scope selector |

Date and time pickers are locale-neutral by default (English labels). Pass `weekdayLabels`, `monthTitle`, `previousMonthLabel` / `nextMonthLabel` to `GlassDatePicker`, `weekdayLabels` / `headerText` to `GlassMultiDatePicker`, and `hourLabel` / `minuteLabel` to `GlassTimePicker` to localize them; the catalog demo shows a Chinese configuration.

## Color Picker (HSV + Alpha + Hex + Eyedropper)

`GlassColorPicker` implements the SwiftUI color workflow:

- 8 preset swatches
- continuous HSV saturation/brightness field with drag and tap
- hue slider and checkerboard alpha slider
- editable `#RGB`, `#RRGGBB` and `#RRGGBBAA` hex field
- eyedropper mode that samples any preset swatch (Tap Eyedropper, then a swatch)
- localized labels via `GlassColorPickerLabels`

```kotlin
var color by remember { mutableStateOf(Color(0xFF3482FF)) }
GlassColorPicker(
    selectedColor = color,
    onColorSelected = { color = it },
    labels = GlassColorPickerLabels(
        title = "Color", presets = "Presets", hue = "Hue",
        saturation = "Saturation", brightness = "Brightness", alpha = "Opacity",
        hex = "Hex color", eyedropper = "Eyedropper", eyedropperHint = "Tap a swatch to sample its color",
    ),
    backdrop = backdrop,
)
```

`toGlassHsv`, `glassColorFromHsv`, `toGlassHex` and `parseGlassHexColor` are internal helpers covered by `GlassColorMathTest`.
