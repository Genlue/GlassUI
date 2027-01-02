# Appearance & Tokens

## Single Root Entry

`GlassUITheme` is the only application-level appearance entry, matching Windows `ThemeConfig`:

```kotlin
GlassUITheme(
    clarity = appState.glassClarity,                 // 0f ultra-clear .. 0.5f regular .. 1f tinted
    reduceTransparency = appState.glassReduceTransparency,
    appearsActive = windowFocused && !appState.glassSimulateInactive,
    accent = appState.accentColor,                   // optional: overrides GlassTheme primary app-wide
    isDark = isDark,                                 // flips GlassTheme polarity without resetting state
) { AppContent() }
```

- `clarity` scales blur and veil through `LiquidGlass.resolveForEnvironment`.
- `reduceTransparency` collapses every surface to a solid matte and removes blur/refraction/edge (the only accessibility exception to the mandatory AppleGlass edge).
- `appearsActive = false` softens specular highlights (`0.45x`) and veil (`0.85x`) without changing accent hue.
- `accent` (nullable) sets the color scheme `primary` for the whole subtree; the `GlassTheme` wrapper is always present, so toggling `isDark` or `accent` updates colors in place and never recreates child `remember` / `ScrollState` / `TextFieldState`.
- Android `MainActivity` updates `appearsActive` from real `onWindowFocusChanged`; the settings pages expose Reduce Transparency and an inactive-window preview.

### Android System Bars (`SystemBarStyle`)

`GlassUITheme` only drives in-app Liquid Glass polarity. The Android status bar / navigation bar icon tint (dark icons vs light icons) is **not** changed automatically; the host `Activity` must mirror its dark-mode decision through `androidx.activity.SystemBarStyle`:

```kotlin
// MainActivity.onCreate
setContent {
    var isDark by remember { mutableStateOf(systemDark) }
    LaunchedEffect(isDark) {
        enableEdgeToEdge(
            statusBarStyle = if (isDark) {
                SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)
            } else {
                SystemBarStyle.light(
                    android.graphics.Color.TRANSPARENT,
                    android.graphics.Color.TRANSPARENT,
                )
            },
            navigationBarStyle = /* same style */,
        )
    }
    GlassUITheme(isDark = isDark) { AppContent() }
}
```

`SystemBarStyle.auto(lightScrim, darkScrim, detectDarkMode)` can be used when the app follows the system theme. See `example/android/src/main/kotlin/com/glassui/gallery/MainActivity.kt` (`systemBarStyle(colorMode)`).

## Canonical Token Single Source

`design-contract/contract.v1.json` is the single canonical optical token table. It generates both Rust and Android code via:

```powershell
python tools/sync_design_contract.py          # regenerate contract & GlassTokensGenerated.kt
python tools/sync_design_contract.py --check  # fail on drift (CI gate)
```

Generated Kotlin lives at `glassui/glassui-material/src/commonMain/kotlin/top/yukonga/glassui/kmp/material/internal/GlassTokensGenerated.kt`. `LiquidGlassTokens` and the 12-role `GlassSurfaceRole` enum consume it directly; there is no second handwritten Android role table.

### 12 Semantic Roles

`DesktopWidget`, `Chrome`, `Sidebar`, `ContextMenu`, `Popover`, `Modal`, `Toast`, `ControlLens`, `TabBar`, `Toolbar`, `Inspector`, `InputGlass`.

Each role stores `blurMinDp..blurMaxDp`, light/dark tint ranges, RGB tints, refraction endpoints, saturation endpoints and corner radius. `GlassSurfaceRole.resolve(clarity, isDark, appearsActive, reduceTransparency)` mirrors Windows `GlassSurfaceRole::resolve` exactly.

## Corners

`LiquidSquircleShape` (default `smoothing = -1f`) traces the AppleGlass-17 rounded field — the same math as Windows `nativeGlassRoundedField` and AGSL `agRoundedField`. Full-radius squares/capsules collapse to true circles; partial-radius panels keep continuous Apple corners. AGSL lens/dispersion and the AppleGlass-17 edge use the same field for silhouette and normals, so clipping and optics cannot drift apart.

Surfaces inside a rounded container use `glassConcentricShape(outerRadius, inset)`: the inner corner is `outerRadius - inset`, clamped to half the inner short side (`LiquidGlassTokens.concentricRadius`, identical to Windows `concentric_radius`). Context-menu rows, command-palette rows, picker highlights, menu-bar items and TabBar lenses follow this rule; the inner shape re-evaluates whenever the outer radius or inset changes.

## Press Physics

All non-identity glass surfaces render through **one** AppleGlass-17 optical path: Gaussian blur → SDF lens refraction → `agGlassFaceToneTinted` face (the role tint rgb/alpha is folded into the clarity-driven veil, so role color and occlusion are decided together with clarity and dark mode — there is no second flat-tint / pass-through path). Bare `LiquidGlass.Regular` keeps the default `agGlassFaceTone` face. Floating roles (`Modal`, `Popover`, `ContextMenu`, `Toast`, `Toolbar`, `Chrome`, `TabBar`, `ControlLens`) share one neutral grey tint family (`#F2F2F7` light / `#8E8E8E` dark) so dialogs, sheets, popovers, menus and toasts all look like the grey capsule beneath them — never pure black or pure white slabs.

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
