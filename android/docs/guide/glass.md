# Glass Surfaces

`glassui-glass` applies AppleGlass through one descriptor and one resolution path: `LiquidGlass` + `Modifier.glassEffect` (or the panel/glass wrappers used internally by controls).

## Setup

Add `glassui-glass` and `glassui-material`. Runtime shader glass requires Android 13+ (AGSL) or Skiko (SkSL); other targets automatically use a solid fallback.

## Basic Usage

```kotlin
val backdrop = rememberLayerBackdrop()
Box(Modifier.layerBackdrop(backdrop)) {
    PageContent()
    Box(
        Modifier.glassEffect(
            glass = LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome),
            shape = LiquidSquircleShape(24.dp),
            backdrop = backdrop,
        ).padding(16.dp),
    ) { Text("Liquid Glass") }
}
```

### Background Sampling {#background-sampling}

Record the page (and any chrome that sits underneath other glass) without the glass surface itself. `GlassScene` packages this pattern with `LocalGlassSceneBackdrop`:

```kotlin
GlassScene(
    pageContent = { PageContent() },
    overlayContent = { FloatingChrome() },
)
```

Glass surfaces inside a `GlassScene` inherit its backdrop through `GlassEffectContainer`/`GlassFusionContainer`; components that accept an explicit `backdrop` parameter can still receive one for composed scenes.

## Material Configuration

`LiquidGlass` carries blur, saturation, tint, SDF refraction, chromatic dispersion, interactive flag and optional semantic role; the AppleGlass-17 edge is always applied and has no toggle. The 12 canonical roles live in `GlassSurfaceRole` and are generated from `glass-native/glass-core/src/tokens.rs`.

`LiquidSquircleShape` uses the AppleGlass-17 continuous corner field by default (`nativeGlassRoundedField`, the same field as the Windows engine and the Android AGSL edge/lens shaders), so a full-radius square becomes a true circle and a wide capsule keeps continuous caps. Panel corners keep the continuous rounding. For a surface nested in a rounded container, build its shape with `glassConcentricShape(outerRadius, inset)` (backed by `LiquidGlassTokens.concentricRadius`), so the inner corner is `outerRadius - inset`, clamped to half the inner short side — the same rule as Windows `concentric_radius`.

```kotlin
GlassUITheme(
    clarity = 0.5f,
    reduceTransparency = false,
    appearsActive = true,
) { AppContent() }
```

Clarity scales every surface once. Role-backed glass uses the role endpoint curve at the current clarity; ad-hoc glass uses `resolveClarityBlur`/`resolveClarityTint`. Reduce Transparency collapses to matte without blur, refraction or edge. Inactive windows soften specular/tint without changing accent hue.

## Modifier API

### glassEffect

```kotlin
fun Modifier.glassEffect(
    glass: LiquidGlass = LiquidGlass.Regular,
    shape: Shape = CircleShape,
    backdrop: Backdrop? = null,
    isEnabled: Boolean = true,
    showShadow: Boolean = true,
    interactionSource: MutableInteractionSource? = null,
): Modifier
```

Applies blur/vibrancy, refraction, tint (drawn beneath content), AppleGlass-17 edge and an airy shadow. Interactive glass uses the shared 105 ms minimum-hold press physics.

### glassPanel / glass

`Modifier.glassPanel(backdrop, shape, glass, alpha, stroke, shadow, shading, fallback)` is the nullable-backdrop wrapper used by higher-level components (automatic solid fallback). `Modifier.glass(backdrop, shape, glass, alpha, stroke, ...)` is the raw draw pipeline.

### glassShadow

`Modifier.glassShadow(shape, shadow = GlassShadows.Regular, alpha = 1f)` draws the ambient drop shadow using Compose `dropShadow`.

### LiquidSquircleShape

The only continuous corner shape, with independent per-corner radii and `smoothing` (default `-1f`).

## Advanced Usage

### Custom Glass

```kotlin
val tinted = LiquidGlass.Regular.tint(Color(0xCC7C4DFF)).interactive()
val lens = LiquidGlass.PillLens.lens(refractionHeight = 12.dp, refractionAmount = 16.dp)
```

### Fallback Surface

Pass a custom `fallback` modifier to `glassPanel`, or let `glassEffect` draw its solid theme fill when no backdrop/runtime shader is available. Reduce Transparency always chooses the matte fallback.

## Related

- [Material](./material)
- [Appearance & Tokens](../components/glass/glassappearance)
- [Glass Components](../components/glass/)
