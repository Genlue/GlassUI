# Glass Surfaces

`glassui-glass` applies AppleGlass through one descriptor and one resolution path: `LiquidGlass` + `Modifier.glassEffect` (or the panel/glass wrappers used internally by controls).

## Design Language (SwiftUI 27)

**Embedded content panels are solid; glass is only for floating chrome and overlays.**

| Layer | Treatment | Components |
| --- | --- | --- |
| Embedded content panels | **Solid**: opaque card background (`LiquidGlassTokens.cardBackground`: `#FFFFFF` light / `#1B1C20` dark) + hairline border (`cardBorder`). No blur, refraction, or highlight. | `GlassFormSection`, `GlassGroupBox`, `GlassDisclosureGroup`, `GlassTable`, `GlassDatePicker`, `GlassMultiDatePicker`, `GlassSwipeRow`, `GlassReorderList`, `GlassEmptyState`, `GlassCard` (default `GlassSurfaceStyle.Solid`), `GlassSplitView` sidebar, `GlassInspector` |
| Floating chrome | Liquid Glass (`AppleGlass-17`) | `GlassTopBar`, `GlassNavigationBar`, `GlassNavigationRail`, `GlassTabRow`, `GlassIconButton`, `GlassButton`, `GlassControlGroup` |
| Overlays | Liquid Glass (`AppleGlass-17`) | `GlassSheet`, `GlassBottomSheet`, `GlassAlert`, `GlassConfirmationDialog`, `GlassPopover`, `GlassContextMenu`, `GlassToast`, `GlassTooltip`, picker/menu popups |

```kotlin
// Solid content panel (default) — opaque card + hairline, never samples the backdrop
GlassCard(Modifier.fillMaxWidth()) { Text("Solid content") }

// Opt-in glass card — only for genuinely floating surfaces
GlassCard(Modifier.fillMaxWidth(), style = GlassSurfaceStyle.Glass) { Text("Glass surface") }
```

Typography and icon metrics are shared tokens in `GlassDesign.kt`:

| Token | Value | Use |
| --- | --- | --- |
| `GlassType.LargeTitle` | 34 sp ExtraBold | Page large title |
| `GlassType.SectionHeader` | 20 sp Bold | Grouped section header |
| `GlassType.ControlLabel` | 17 sp SemiBold | List row / form label |
| `GlassType.Body` | 17 sp Medium | Body copy |
| `GlassType.Caption` | 12 sp Medium | Captions, tab labels |
| `GlassType.TopBarTitle` | 22 sp Bold | Centered inline top-bar title |
| `GlassIconSize.Toolbar` | 22 dp | Top bar / toolbar glyphs |
| `GlassIconSize.ListRow` | 24 dp | Leading icon of a row |
| `GlassIconSize.Large` | 30 dp | Large icon buttons, empty states |
| `GlassIconSize.TouchTarget` | 48 dp | Minimum hit target |

`GlassTopBar` is the centered-title top bar (`GlassTopBarTitleAlignment.Center` by default). Its leading slot is reserved for navigation chrome: secondary pages render the canonical round glass back button (pass `onBack`, backed by `GlassTopBarBackButton`), root pages leave it empty. Never place a light/dark theme switch or global settings trigger in the top bar — theme mode lives in the Settings page content (for example a `GlassSegmentedPicker` in a `GlassFormSection`). `GlassNavigationBar` sizes its capsule to the tabs' natural width and hugs the leading margin: 2–3 tabs stay compact with the remaining space empty (or an optional glass search capsule via `onSearch`), while 4–5 tabs fill the row evenly.

**Clip only the background, never the content.** Rounded silhouettes are painted on the background layer (`Modifier.glassBackgroundFill` / a sibling background layer, as in `GlassCard`, `GlassFormSection`, `GlassControlGroup`, `GlassTabRow` and sheet/dialog surfaces). Content is not clipped to the container, so press-swell scales (up to ~1.08×), glass lenses and drop shadows of children sitting at a card, group, tab-row, sheet or top-bar edge stay complete. Avoid wrapping a content-hosting container in `Modifier.clip(shape)`, `clipToBounds()`, or an offscreen mask; the only clipped layer should be the empty background fill itself.
Modal chrome text on floating glass uses `glassOnChromeInk()` / `glassOnChromeSecondaryInk()` so
near-black ink stays ≥ 4.5:1 over the dark grey glass (`#8E8E8E`, where near-white ink is only ~3:1).
`GlassTheme.textStyles` defaults (`title1` 34 sp ExtraBold, `headline1` 20 sp Bold, `main` 17 sp
SemiBold, `button` 17 sp Bold) mirror the same scale.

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
    accent = null,   // optional app-wide primary override
    isDark = isDark, // syncs GlassTheme polarity without resetting subtree state
) { AppContent() }
```

Clarity scales every surface once. Role-backed glass uses the role endpoint curve at the current clarity; ad-hoc glass uses `resolveClarityBlur`/`resolveClarityTint`. Reduce Transparency collapses to matte without blur, refraction or edge. Inactive windows soften specular/tint without changing accent hue. Toggling `isDark` or `accent` keeps the same composition structure so child `remember` / scroll / text-field state survives. Android system bar icon tint is not changed by `GlassUITheme`; mirror the dark/light decision from the host `Activity` with `androidx.activity.SystemBarStyle` (see [Appearance & Tokens](../components/glass/glassappearance#android-system-bars-systembarstyle)).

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

Applies blur/vibrancy, refraction, the single AppleGlass-17 face (role tint folded into the clarity-driven veil), AppleGlass-17 edge and an airy shadow. Interactive glass uses the shared 105 ms minimum-hold press physics.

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
