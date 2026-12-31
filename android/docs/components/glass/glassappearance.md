# Appearance & Tokens

## Single Root Entry

`GlassUITheme` is the only application-level appearance entry, matching Windows `ThemeConfig`:

```kotlin
GlassUITheme(
    clarity = appState.glassClarity,                 // 0f ultra-clear .. 0.5f regular .. 1f tinted
    reduceTransparency = appState.glassReduceTransparency,
    appearsActive = windowFocused && !appState.glassSimulateInactive,
) { AppContent() }
```

- `clarity` scales blur and veil through `LiquidGlass.resolveForEnvironment`.
- `reduceTransparency` collapses every surface to a solid matte and removes blur/refraction/edge (the only accessibility exception to the mandatory AppleGlass edge).
- `appearsActive = false` softens specular highlights (`0.45x`) and veil (`0.85x`) without changing accent hue.
- Android `MainActivity` updates `appearsActive` from real `onWindowFocusChanged`; the settings pages expose Reduce Transparency and an inactive-window preview.

## Canonical Token Single Source

`glass-native/glass-core/src/tokens.rs` is the only optical token table. It is mirrored into Android by:

```powershell
python tools/sync_glass_tokens.py          # regenerate GlassTokensGenerated.kt
python tools/sync_glass_tokens.py --check  # fail on drift (CI gate)
```

Generated Kotlin lives at `glassui/glassui-material/src/commonMain/kotlin/top/yukonga/glassui/kmp/material/internal/GlassTokensGenerated.kt`. `LiquidGlassTokens` and the 12-role `GlassSurfaceRole` enum consume it directly; there is no second handwritten Android role table.

### 12 Semantic Roles

`DesktopWidget`, `Chrome`, `Sidebar`, `ContextMenu`, `Popover`, `Modal`, `Toast`, `ControlLens`, `TabBar`, `Toolbar`, `Inspector`, `InputGlass`.

Each role stores `blurMinDp..blurMaxDp`, light/dark tint ranges, RGB tints, refraction endpoints, saturation endpoints and corner radius. `GlassSurfaceRole.resolve(clarity, isDark, appearsActive, reduceTransparency)` mirrors Windows `GlassSurfaceRole::resolve` exactly.

## Corners

`LiquidSquircleShape` (default `smoothing = -1f`) traces the AppleGlass-17 rounded field — the same math as Windows `nativeGlassRoundedField` and AGSL `agRoundedField`. Full-radius squares/capsules collapse to true circles; partial-radius panels keep continuous Apple corners. AGSL lens/dispersion and the AppleGlass-17 edge use the same field for silhouette and normals, so clipping and optics cannot drift apart.

Surfaces inside a rounded container use `glassConcentricShape(outerRadius, inset)`: the inner corner is `outerRadius - inset`, clamped to half the inner short side (`LiquidGlassTokens.concentricRadius`, identical to Windows `concentric_radius`). Context-menu rows, command-palette rows, picker highlights, menu-bar items and TabBar lenses follow this rule; the inner shape re-evaluates whenever the outer radius or inset changes.

## Press Physics

All non-identity glass surfaces keep the AppleGlass-17 highlight/side-darkening edge (`strokeEnabled` is no longer exposed as a toggle). The backdrop-sampling effect path runs the full AppleGlass-17 shader; a surface without a sampled backdrop (for example a popup whose host did not provide one) still receives the AppleGlass overlay edge through `glassFallbackEdge`. Only Reduce Transparency removes the edge. If runtime shader support is unavailable, the fallback edge degrades to its directional specular gradient (highlight only, not the exact AGSL side-darkening); this is a platform limitation, not a component toggle. All interactive glass uses the shared `rememberGlassPressProgress` state machine: 105 ms minimum hold, 0.085 default depression depth and elastic `pressUp` rebound. It drives `glassEffect`, `GlassButton`, `GlassIconButton`, `GlassToolbarOverflowMenu`, `Modifier.glassPress` and control lenses.

## Visual Regression on MuMu

The Android demo accepts deterministic launch extras (`shot_page`, `shot_dark`, `shot_clarity`, `shot_reduce`, `shot_inactive`). Capture or verify 8 states:

```powershell
python tools/android_visual_regression.py --serial emulator-5556 --update   # refresh baselines
python tools/android_visual_regression.py --serial emulator-5556          # compare
```

Baselines live under `docs/android-baselines/mumu-5556/`; latest metrics are written to `docs/android-audit/latest-visual-regression.json`. Comparison crops the status bar, tolerates small anti-aliasing/clock deltas and writes red-channel diff overlays on failure.

## Accessibility

Interactive controls expose `Role`, `selected` / `stateDescription` and localized `contentDescription` values. `GlassTooltipBox` announces its tooltip text, table headers/cells expose sort and selection state, split handles expose resize descriptions and color-picker sliders expose `ProgressBarRangeInfo`.
