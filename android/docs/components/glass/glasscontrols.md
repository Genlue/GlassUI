# Controls & Actions

SwiftUI 27 controls rendered with AppleGlass. Interactive surfaces share the 105 ms minimum-hold press physics (`rememberGlassPressProgress` / `GlassMotion.PRESS_MIN_HOLD_MS`) and the neutral `LiquidGlass` descriptor.

## Buttons

```kotlin
GlassButton(
    onClick = { save() },
    style = GlassButtonStyle.GlassProminent,
    backdrop = backdrop,
    enabled = canSave,
    loading = saving,
    leadingIcon = { Icon(GlassIcons.Symbol.Ok.toImageVector(), contentDescription = null) },
) { Text("Save") }
```

| Style | Appearance |
| --- | --- |
| `Glass` | AppleGlass capsule over the page backdrop |
| `GlassProminent` | Solid accent capsule with light/dark adaptive ink |
| `Destructive` | System red capsule for irreversible actions |
| `Tinted` | Soft accent wash for secondary emphasis |
| `Bordered` | Neutral bordered capsule for secondary actions (`.bordered`) |
| `Plain` | Text-only accent action |

`GlassMenuButton`, `GlassLink` and `GlassControlGroup` cover SwiftUI `Menu`, `Link` and grouped capsule controls.

## Toggles, Sliders & Selection

```kotlin
ProvideGlassSwitch {
    Switch(checked = enabled, onCheckedChange = { enabled = it })
}
GlassToggle(checked = enabled, onCheckedChange = { enabled = it })
GlassSlider(value = volume, onValueChange = { volume = it }, accentColor = accent)
GlassSegmentedPicker(options = listOf("Day", "Week"), selectedIndex = mode, onSelect = { mode = it })
```

`GlassSlider` uses an 8 dp rail with a self-contained track backdrop lens; dragging scales the thumb and refracts the track. `ProvideGlassSwitch` routes every GlassUI `Switch`/`SwitchPreference` to `GlassToggle`.

## Form Layout

`GlassFormSection`, `GlassDivider`, `GlassLabel` / `GlassLabeledContent` and `GlassGroupBox` build clean settings groups. Content inside forms stays solid; only floating chrome uses glass.
