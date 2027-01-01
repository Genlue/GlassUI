---
title: GlassCard
---

# GlassCard

`GlassCard` is a [Card](../basic/card) for content placed inside the page flow or on a modal
surface such as [GlassBottomSheet](./glassbottomsheet). It defaults to **solid content**
(`GlassSurfaceStyle.Solid`): an opaque theme card background (`#FFFFFF` light / `#1B1C20` dark)
with a hairline outline — no backdrop sampling, blur, refraction, or highlight.

Pass `style = GlassSurfaceStyle.Glass` only when the card itself should float as glass
(translucent veil over the glass underneath). SwiftUI 27 design language: embedded panels stay
solid, glass is reserved for floating chrome and overlays.

<div style="position: relative; height: 360px; border-radius: 10px; overflow: hidden; border: 1px solid #777;">
    <iframe id="demoIframe" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; border: none;" src="../../compose/index.html?id=glassCard" title="Demo" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin"></iframe>
</div>

::: tip Material
`GlassCard` never samples or blurs a backdrop itself. Solid cards paint `LiquidGlassTokens.cardBackground` + `cardBorder`; glass cards paint a translucent veil over the surrounding glass.

The rounded squircle silhouette is applied to the card's **background layer only**; content is never clipped. Buttons, list rows and controls inside the card keep their full press-swell scale, glass lenses and drop shadows even at the card's edges.
:::

## Import

```kotlin
import top.yukonga.glassui.kmp.glass.GlassCard
import top.yukonga.glassui.kmp.glass.GlassCardDefaults
import top.yukonga.glassui.kmp.glass.GlassSurfaceStyle
```

## Basic Usage

```kotlin
// Default: solid content card
GlassCard(
    modifier = Modifier.fillMaxWidth(),
    insideMargin = PaddingValues(horizontal = 16.dp, vertical = 18.dp),
    onClick = { /* Handle click */ },
) {
    Text("Choose from gallery")
}

// Opt-in floating glass card
GlassCard(
    modifier = Modifier.fillMaxWidth(),
    style = GlassSurfaceStyle.Glass,
) {
    Text("Glass card")
}
```

## Properties

### GlassCard Properties

| Property Name | Type | Description | Default Value | Required |
| --- | --- | --- | --- | --- |
| modifier | Modifier | Modifier applied to the card | Modifier | No |
| cornerRadius | Dp | Card corner radius | GlassCardDefaults.CornerRadius (24.dp) | No |
| insideMargin | PaddingValues | Card inner padding | GlassCardDefaults.InsideMargin | No |
| style | GlassSurfaceStyle | `Solid` (opaque card + hairline) or `Glass` (translucent glass card) | GlassSurfaceStyle.Solid | No |
| colors | CardColors | Fill and content colors | `GlassCardDefaults.colors(style)` | No |
| pressFeedbackType | PressFeedbackType | Press feedback type (interactive overload) | PressFeedbackType.None | No |
| showIndication | Boolean | Show indication on interaction (interactive overload) | false | No |
| holdDownState | Boolean | Whether the card is held down (interactive overload) | false | No |
| onClick | (() -> Unit)? | Click callback (interactive overload) | null | No |
| onLongPress | (() -> Unit)? | Long press callback (interactive overload) | null | No |
| content | @Composable ColumnScope.() -> Unit | Card content | - | Yes |

### GlassCardDefaults Object

| Member | Type | Description | Value |
| --- | --- | --- | --- |
| CornerRadius | Dp | Default corner radius | 24.dp (`LiquidGlassTokens.CardCornerRadius`) |
| BorderWidth | Dp | Hairline outline width of a solid card | 0.6.dp |
| InsideMargin | PaddingValues | Default inner padding | CardDefaults.InsideMargin |
| color(style) | Color | Theme fill for the selected style | Solid: `#FFFFFF` / `#1B1C20`; Glass: translucent veil |
| colors(style) | CardColors | Default card colors for the selected style | `GlassCardDefaults.colors(style)` |
