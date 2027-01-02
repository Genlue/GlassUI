# Material

`glassui-material` owns the single AppleGlass optical model shared by `glassui-glass`, GlassUI components and the Android demo.

## Setup

Add `glassui-material` (and `glassui-glass` for components). Runtime shaders require Android 13+ / AGSL or Skiko SkSL; unsupported targets fall back to a solid matte.

## Render Primitives

- `RuntimeShader` / `RenderEffect` — expect/actual shader abstractions for Android AGSL and Skiko SkSL.
- `RuntimeShaderCache` / `LocalRuntimeShaderCache` / `DefaultRuntimeShaderCache` — compile-once shader cache, automatically invalidated on graphics resource resets.
- `MaterialAgsl` — shared AGSL source fragments.
- `LiquidTabShaders` — internal shader sources used by the AppleGlass pipeline (vibrancy blur, SDF lens, 7-band dispersion, AppleGlass-17 face + edge, metal fusion, auto contrast). Every glass surface renders through the single `agGlassFaceToneTinted` face: role tint (rgb + alpha) is folded into the clarity-driven AppleGlass veil instead of a separate tint overlay pass.

## Optical Definitions

### LiquidGlass

`LiquidGlass` is the only material descriptor: `blurRadius`, `saturation`, `tintColor`, SDF refraction (`refractionHeight` / `refractionAmount`), `depthEffect`, `chromaticAberration`, `interactive` and `role` (the AppleGlass-17 edge is always applied). Fluent modifiers mirror SwiftUI: `tint`, `interactive`, `blur`, `lens`, `strokeRotation`, `stroke`, `withRole`.

Presets: `LiquidGlass.Regular`, `Clear`, `Overlay`, `PillLens`, `Identity`, `prominent(tint)`.

### GlassSurfaceRole

12 canonical roles: `DesktopWidget`, `Chrome`, `Sidebar`, `ContextMenu`, `Popover`, `Modal`, `Toast`, `ControlLens`, `TabBar`, `Toolbar`, `Inspector`, `InputGlass`.

Each role exposes generated endpoints (`blurMinDp..blurMaxDp`, light/dark tint ranges, RGB, refraction, saturation, corner radius). `resolve(clarity, isDark, appearsActive, reduceTransparency)` returns a `ResolvedGlassSurface` and mirrors Windows `GlassSurfaceRole::resolve` 1:1.

### LiquidSquircleShape

The only glass shape. It supports independent per-corner radii and continuous smoothing (`smoothing = -1f` inward curve). Constructors accept `CornerSize` or `Dp`:

```kotlin
LiquidSquircleShape(24.dp)
LiquidSquircleShape(topStart = 20.dp, topEnd = 20.dp, bottomEnd = 0.dp, bottomStart = 0.dp)
```

### GlassShadow / GlassDefaults

`GlassShadows.Regular` / `Float` use the canonical 7.5 dp airy ambient shadow. `GlassDefaults` keeps shared geometry and overspill constants (`CornerRadius`, `Smoothing = 1f`, `SourceDensity`, `NoiseCoefficient = 0f`, `Overspill`).

## Canonical Tokens

`glass-native/glass-core/src/tokens.rs` is the single source. Android reads generated Kotlin:

```powershell
python tools/sync_design_contract.py
python tools/sync_design_contract.py --check
```

Generated file: `glassui-material/src/commonMain/kotlin/top/yukonga/glassui/kmp/material/internal/GlassTokensGenerated.kt`. `LiquidGlassTokens` and `GlassSurfaceRole` reference it directly.

## Removed Legacy API

`GlassStyle(s)`, `GlassMaterial(s)`, `GlassColorLayer`, `GlassColorBlendMode`, `GlassShape`, `EdgeStroke(s)`, `GlassEdgeStrokes`, `Modifier.edgeStroke`, `TiltLight` and the old silhouette shader uniforms are deleted. Use `LiquidGlass`, `LiquidSquircleShape`, `GlassSurfaceRole` and `Modifier.glassEffect` instead. Edge highlight/side-darkening is controlled by `LiquidGlass.strokeEnabled` / `stroke = Boolean`.

## Related

- [Glass Surfaces](./glass)
- [Appearance & Tokens](../components/glass/glassappearance)
