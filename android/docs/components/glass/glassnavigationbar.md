# GlassNavigationBar

`GlassNavigationBar` is a floating glass navigation bar for top-level destinations. The capsule sizes itself to its destinations at their natural width (`items.size × 76 dp`, capped at `380 dp` and by the available row width). Alignment is configurable via `alignment` (`GlassNavigationBarAlignment.Center` or `GlassNavigationBarAlignment.Start`): **centered by default** when there is no extra trailing control, and automatically **start/left-aligned** at the leading `16 dp` gutter when `onSearch` or `trailingAction` is provided on the trailing side. The caller owns selection state and page navigation.

<div style="position: relative; height: 320px; border-radius: 10px; overflow: hidden; border: 1px solid #777;">
    <iframe id="demoIframe" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; border: none;" src="../../compose/index.html?id=glassNavigationBar" title="Demo" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin"></iframe>
</div>

::: warning Background Sampling
Record an opaque background without the glass surface itself. See [Glass Surfaces](/guide/glass#background-sampling).
:::

## Import

```kotlin
import top.yukonga.glassui.kmp.glass.GlassNavigationBar
import top.yukonga.glassui.kmp.glass.GlassNavigationBarAlignment
import top.yukonga.glassui.kmp.glass.GlassNavigationBarDefaults
import top.yukonga.glassui.kmp.glass.GlassNavigationItem
```

## Basic Usage

Inside a `GlassScene`, `GlassNavigationBar` automatically inherits `LocalGlassSceneBackdrop` and owns its canonical SwiftUI 27 outer horizontal margin (`16.dp`), natural-width capsule geometry, `12.dp` spacing to trailing content, equal-width single-line tab slots, and exact trailing circle diameter (`== barHeight`). Without trailing controls the capsule is **centered** by default; when `onSearch` or `trailingAction` is present it automatically **left/start-aligns** so the trailing chrome anchors cleanly to the trailing edge. Pass `alignment = GlassNavigationBarAlignment.Start` or `GlassNavigationBarAlignment.Center` to override explicitly.

```kotlin
var selectedIndex by remember { mutableIntStateOf(0) }
val items = listOf(
    GlassNavigationItem(symbol = GlassIcons.Symbol.GridView, label = "Home"),
    GlassNavigationItem(symbol = GlassIcons.Symbol.Folder, label = "Library"),
)

GlassNavigationBar(
    items = items,
    selectedIndex = selectedIndex,
    onSelect = { selectedIndex = it },
)
```

The capsule never stretches to fill the row just to pad 2–3 destinations apart: it hugs `items.size × 76 dp` (bounded by the available width), centered by default or anchored to the leading edge when trailing chrome is present (or `alignment = GlassNavigationBarAlignment.Start` is passed). Destinations share equal width inside the capsule with single-line ellipsis protection. Pressing and dragging only preview the indicator; `onSelect` fires once with the final destination on release. The indicator settles to the `selectedIndex` committed by the caller, including after an external selection change. Cancellation restores the current selection without a callback. Keyboard and accessibility activation still select immediately. Provide `contentDescription` for icon-only items.

## Component States

### Visibility

```kotlin
GlassNavigationBar(
    items = items,
    selectedIndex = selectedIndex,
    onSelect = { selectedIndex = it },
    visible = showNavigation,
)
```

Use `visible` to show or hide the group. `alpha` controls material opacity.

## Properties

### GlassNavigationBar Properties

| Property Name | Type | Description | Default Value | Required |
| --- | --- | --- | --- | --- |
| items | List\<GlassNavigationItem> | Ordered destinations | - | Yes |
| selectedIndex | Int | Current destination index | - | Yes |
| onSelect | (Int) -> Unit | Callback for pointer, keyboard and accessibility selection | - | Yes |
| backdrop | Backdrop? | Background sampling source (auto-inherited inside `GlassScene` / `GlassEffectContainer`) | LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current | No |
| modifier | Modifier | Modifier applied to the capsule and action group | Modifier | No |
| defaultWindowInsetsPadding | Boolean | Apply window insets and a corner-based bottom gap, see [Window Insets](#window-insets) | true | No |
| shape | LiquidSquircleShape | Capsule shape | LiquidSquircleShape(CornerSize(50), CornerSize(50), CornerSize(50), CornerSize(50)) | No |
| alpha | Float | Capsule material opacity multiplier | 1f | No |
| visible | Boolean | Target visibility of the whole group | true | No |
| shadow | GlassShadow? | Capsule shadow; null removes it | GlassShadows.Float | No |
| height | Dp | Minimum capsule height | GlassNavigationBarDefaults.Height | No |
| material | LiquidGlass? | Capsule body; null omits explicit material layers | GlassNavigationBarDefaults.material() | No |
| indicatorColor | Color | Resting indicator fill | GlassNavigationBarDefaults.indicatorColor() | No |
| indicatorPressedColor | Color | Pressed indicator fill | GlassNavigationBarDefaults.indicatorPressedColor() | No |
| selectedColor | Color | Selected icon and label tint | GlassTheme.colorScheme.onBackground | No |
| unselectedColor | Color | Unselected icon and label tint | GlassTheme.colorScheme.onBackground | No |
| trailingAction | (@Composable () -> Unit)? | Independent circular action outside the capsule, anchored to the trailing margin (after the search capsule when both are present); adding or removing it animates scale, opacity, spacing and available capsule width | null | No |
| onSearch | (() -> Unit)? | When non-null, shows a trailing glass search capsule (bar height, `SearchCapsuleWidth`) that invokes this callback; omit to leave the right side empty | null | No |
| searchLabel | String | Label shown inside the search capsule | `GlassNavigationBarDefaults.SearchLabel` ("Search") | No |
| searchContentDescription | String? | Accessibility label for the search capsule; falls back to `searchLabel` | null | No |
| alignment | GlassNavigationBarAlignment | Horizontal alignment (`Center` or `Start`); defaults to `Start` when `onSearch` or `trailingAction` is set, `Center` otherwise | `GlassNavigationBarDefaults.defaultAlignment(trailingAction != null \|\| onSearch != null)` | No |

### GlassNavigationItem Properties {#glassnavigationitem}

| Property Name | Type | Description | Default Value | Required |
| --- | --- | --- | --- | --- |
| icon | ImageVector | Destination icon | - | Yes |
| label | String? | Caption below the icon | null | No |
| contentDescription | String? | Accessibility description; falls back to label | null | No |
| badge | (@Composable () -> Unit)? | Optional badge shown on the item's icon, e.g. a `Badge` | null | No |

### GlassNavigationBarDefaults Object {#glassnavigationbardefaults}

#### Constants

| Constant Name | Type | Description | Default Value |
| --- | --- | --- | --- |
| Height | Dp | Minimum capsule height | 56.dp |
| TabWidth | Dp | Natural width of one destination slot | 76.dp |
| MaxBarWidth | Dp | Maximum capsule width | 380.dp |
| MinTabWidth | Dp | Minimum width allotted to one tab slot when squeezed | 64.dp |
| MaxTabWidth | Dp | Maximum width allotted to one tab slot | 92.dp |
| HorizontalMargin | Dp | Outer horizontal screen margin (leading and trailing) | 16.dp |
| ActionSpacing | Dp | Spacing between capsule, search capsule and circular action | 12.dp |
| SearchCapsuleWidth | Dp | Width of the optional trailing glass search capsule | 104.dp |
| SearchIconSize | Dp | Glyph size inside the search capsule | 20.dp |
| SearchLabel | String | Default label of the search capsule (`const`) | "Search" |
| IconSize | Dp | Destination icon size | 24.dp |
| LabelSize | Dp | Caption size converted to sp using current density | 11.dp |
| LargeLabelSize | Dp | Caption size when font scale is at least 1.6 | 15.dp |
| ContentPaddingVertical | Dp | Vertical padding around icon and caption | 4.dp |
| LabelSpacing | Dp | Icon-to-caption gap | 1.dp |
| IndicatorPaddingVertical | Dp | Indicator vertical inset | 4.dp |
| ContentPaddingHorizontal | Dp | Horizontal destination inset | 4.dp |
| IndicatorOverhang | Dp | Indicator extension on each side of a destination | 0.dp |
| PressedAlpha | Float | Pressed destination content opacity | 0.6f |

#### Methods

| Method Name | Return Type | Description |
| --- | --- | --- |
| material() | LiquidGlass | Theme-selected `LiquidGlass.Regular.withRole(GlassSurfaceRole.TabBar)` |
| indicatorColor() | Color | Black at 0.06 alpha in light mode; white at 0.12 alpha in dark mode |
| indicatorPressedColor() | Color | Black at 0.16 alpha in light mode; white at 0.26 alpha in dark mode |

## Advanced Usage

### Window Insets

With `defaultWindowInsetsPadding = true` (the default), the bar group keeps a bottom gap equal to the larger of the system bottom inset and a minimum gap of `(R × 0.38).coerceIn(12.dp, 28.dp)`, where `R` is the screen corner radius, the same rule as `FloatingNavigationBar`. When `R` is unknown or 0 (all platforms except Android), the minimum gap is 21.dp. On iOS the bar instead extends 13.dp into the home-indicator inset, keeping at least 21.dp from the bottom edge to match native tab bars.

Set `defaultWindowInsetsPadding = false` to handle insets yourself.

### Trailing Search Capsule

Pass `onSearch` to show a glass search capsule on the trailing side, anchored to the trailing margin and equal in height to the navigation capsule (`GlassNavigationBarDefaults.SearchCapsuleWidth` = `104 dp`). It shares the bar's resolved glass material, `MinLegibilityBlur` floor and shadow, with press-scale feedback and the pressed refraction lens drawn below the search glyph/label:

```kotlin
GlassNavigationBar(
    items = items,
    selectedIndex = selectedIndex,
    onSelect = { selectedIndex = it },
    backdrop = backdrop,
    onSearch = { openSearch() },
    searchLabel = "Search",
)
```

Omit both `onSearch` and `trailingAction` to leave the right side empty. When both are provided, the search capsule sits first (immediately to the right of the tabs capsule) and the circular action is anchored to the trailing margin, `12 dp` apart. The capsule shrinks evenly when trailing content needs space, so nothing overflows.

### Independent Trailing Action

Pass a `GlassIconButton` to `trailingAction`, specifying its backdrop and size. It is anchored to the trailing margin and shares the same `barHeight` diameter as the capsule:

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
            Icon(searchIcon, contentDescription = "Search")
        }
    },
)
```
