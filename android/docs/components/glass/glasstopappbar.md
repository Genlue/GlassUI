---
title: GlassTopBar
---

# GlassTopBar

`GlassTopBar` is the SwiftUI 27 top bar: frosted glass chrome floating above solid page content,
with a **horizontally centered, large, bold title** (`22 sp`, `FontWeight.Bold`) flanked by
symmetric leading / trailing slots. Only the bar itself is glass — embedded content panels below
stay solid. The leading slot is **navigation chrome** (the round glass back button on secondary
pages); root pages leave it empty so the centered title stands alone.

<div style="position: relative; height: 440px; border-radius: 10px; overflow: hidden; border: 1px solid #777;">
    <iframe id="demoIframe" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; border: none;" src="../../compose/index.html?id=glassTopAppBar" title="Demo" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin"></iframe>
</div>

::: warning Background Sampling
Record an opaque background without the glass surface itself. See [Glass Surfaces](/guide/glass#background-sampling).
:::

## Import

```kotlin
import top.yukonga.glassui.kmp.glass.GlassTopBar
import top.yukonga.glassui.kmp.glass.GlassTopBarTitleAlignment
import top.yukonga.glassui.kmp.glass.GlassType
```

## Basic Usage

```kotlin
GlassTopBar(
    title = "组件",
    backdrop = backdrop,
    showDivider = listState.canScrollBackward,
    titleAlpha = { if (scrolledPastTitle) 1f else 0f },
    applyDefaultInsets = false,
    contentPadding = PaddingValues(top = padding.calculateTopPadding() + 6.dp, bottom = 8.dp, start = 12.dp, end = 12.dp),
    // Secondary (pushed) page: canonical round glass back chrome in the leading slot.
    onBack = { navigator.pop() },
    trailing = {
        GlassIconButton(onClick = onAdd, contentDescription = "Add") {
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

## Slot Contract

- **Leading = back / navigation chrome.** Secondary (pushed) pages pass `onBack` (or place `GlassTopBarBackButton` in `leading`); the canonical back chrome is a round Liquid Glass `GlassIconButton` with the chevron-back glyph and `48 dp` touch target. Root pages omit `onBack` and leave `leading` empty.
- **Never place a theme switch or global settings in the top bar.** Theme mode (follow system / light / dark) belongs in the **Settings page content** — for example a `GlassSegmentedPicker` inside a `GlassFormSection`. Putting a light/dark toggle in the leading slot consumes the navigation slot that users expect to go back and is an anti-pattern.
- The leading slot holds navigation controls only (back button, sidebar/menu button); `trailing` holds page actions and overflow menus.
- The top bar does not clip its content: the back/action icon buttons' press swell and shadows stay complete at the bar edges.

## Properties

| Property Name | Type | Description | Default Value | Required |
| --- | --- | --- | --- | --- |
| title | String | Inline title text (may be empty while the page large title is visible) | - | Yes |
| modifier | Modifier | Modifier applied to the bar | Modifier | No |
| backdrop | Backdrop? | Backdrop sampled by the frosted bar | `LocalGlassSceneBackdrop.current` | No |
| showDivider | Boolean | Draw the hairline divider at the bar's bottom edge | true | No |
| blurRadius | Float | Frosted blur radius | 22f | No |
| titleAlignment | GlassTopBarTitleAlignment | `Center` (default, SwiftUI 27) or `Leading` | GlassTopBarTitleAlignment.Center | No |
| titleStyle | TextStyle | Title typography | `GlassType.TopBarTitle` (22 sp Bold) | No |
| titleColor | Color | Title color | `LiquidGlassTokens.primaryInk(isDark)` | No |
| titleAlpha | () -> Float | Per-frame title opacity (fade in after scrolling) | `{ 1f }` | No |
| applyDefaultInsets | Boolean | Add status-bar top inset; pass `false` when the host applies safe-area padding via `contentPadding` | true | No |
| contentPadding | PaddingValues | Padding inside the bar | `PaddingValues(horizontal = 12.dp, vertical = 8.dp)` | No |
| leading | (@Composable RowScope.() -> Unit)? | Leading navigation-chrome slot (back / menu button). Reserved for navigation only — never a theme switch or global settings. Prefer `onBack` for back chrome. | null | No |
| trailing | (@Composable RowScope.() -> Unit)? | Trailing slot (actions / overflow menu) | null | No |
| onBack | (() -> Unit)? | When non-null, renders the canonical round glass back button (`GlassTopBarBackButton`) in the leading slot before any extra `leading` content. Secondary pages pass their back handler; root pages leave it `null`. | null | No |
| backContentDescription | String | Accessibility label of the automatic back button | `GlassTopBarDefaults.BackContentDescription` ("Back") | No |

## Design Language

- Title is **centered by default** between symmetric leading/trailing slots and uses a large bold style.
- Leading slot is the back chrome on secondary pages; root pages show no leading control.
- Theme mode is set from the Settings page content (`GlassSegmentedPicker` / `GlassFormSection`), never from the top bar.
- `GlassTopBarBackButton` uses the bar's ink color, `GlassIconSize.Toolbar` glyph and `GlassIconSize.TouchTarget` hit area; RTL mirrors the chevron.
- The bar is glass chrome; page content below it stays solid (see [Glass Surfaces](/guide/glass#design-language-swiftui-27)).
- Toolbar glyphs use `GlassIconSize.Toolbar` (22 dp) inside `GlassIconSize.TouchTarget` (48 dp) buttons.
