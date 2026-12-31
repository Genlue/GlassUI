# Android / KMP GlassUI Overlay

This directory exports all **1460 Kotlin files** that differ from the pinned upstream base of the GlassUI Compose Multiplatform source tree (`glassui/`) after the SwiftUI 27 cleanup and the complete GlassUI namespace migration. The full diff is in [glassui-modifications.patch](glassui-modifications.patch).

- **Base commit**: `07186eb17090a5a4f8e49c4819cf0a4fd5039466`
- **Patch**: [glassui-modifications.patch](glassui-modifications.patch) (6,312,961 bytes)
- **Regenerator**: `python tools/sync_android_overlay.py` (`--check` for parity)
- **License**: Apache-2.0; copyright and upstream attribution notices are preserved in the source headers and repository license

## Current Parity Milestones

1. **Single AppleGlass core**: surfaces resolve through `LiquidGlass` + `LiquidGlass.resolveForEnvironment`; `LiquidSquircleShape` implements independent per-corner continuous curves. The AppleGlass-17 highlight and side-darkening edge are mandatory rather than a component toggle.
2. **Edge fallback**: surfaces with a sampled backdrop use the full AppleGlass-17 shader. No-backdrop fallbacks (menus/popovers whose host provides no backdrop) draw the overlay edge through `glassFallbackEdge`; without runtime shader support this degrades to a directional highlight gradient, which is a platform limitation. Reduce Transparency removes the edge for accessibility.
3. **Canonical tokens**: `glass-native/glass-core/src/tokens.rs` generates `glassui-material/src/commonMain/kotlin/top/yukonga/glassui/kmp/material/internal/GlassTokensGenerated.kt`. `GlassTokensGenerated` feeds `LiquidGlassTokens` and the 12 `GlassSurfaceRole` endpoint tables; `tools/sync_glass_tokens.py --check` is the drift gate.
4. **Appearance wiring**: `GlassUITheme(clarity, reduceTransparency, appearsActive)` provides the single appearance root. Android window focus drives `appearsActive`; `GlassScene(pageContent, overlayContent)` keeps overlays out of the page backdrop.
5. **SwiftUI 27 component set**: the retained `glassui-glass` API has 81 unique top-level `Glass*` functions (87 declarations including overloads). Removed Material/Android-only and custom components include dynamic color (Monet and its system palette engine, color-spec/palette-style enums and MaterialKolor dependency), floating action button, floating toolbar, command palette, Toast/ToastHost, TipView, notification banner, carousel, skeleton, avatar, filter chips, pagination, accordion, checkbox/radio variants, alternate sliders, rating, combo/token fields, labeled text field, action-button presets, menu bar/submenu, scrollbar, breadcrumb bar and badge overlay.
6. **Demo and settings cleanup**: the neutral showcase (`LiquidGlassCatalogPage`) uses only retained APIs. Settings no longer expose floating toolbar, floating action button or Monet controls; the theme settings page and Color page no longer compute or display dynamic palettes. The component catalog, family docs and theme guides were updated to match.
7. **GlassUI naming**: Gradle modules are `glassui-*` (`glassui-core`, `glassui-ui`, `glassui-preference`, `glassui-material`, `glassui-blur`, `glassui-glass`, `glassui-squircle`, `glassui-icons-symbol`, `glassui-nav`, `glassui-window`); packages are `top.yukonga.glassui.kmp.*`; theme and icon APIs are `GlassTheme` and `GlassIcons.Symbol`; the nested source tree is `glassui/`. Only Apache-2.0 copyright text and the upstream attribution URL retain the original project name.
8. **Interaction fixes**: back returns to the root when the back stack has only one entry (including direct `shot_page=catalog` launches); `GlassContextMenu` uses `MutableTransitionState` for enter/exit; `GlassDropdown` animates menu opening from 0 to 1; `GlassToolbarOverflowMenu` defaults to a `GlassIconButton` trigger; the catalog provides a page backdrop through `GlassEffectContainer`.
9. **Verification**: 159 glass + 4 material desktop tests (0 failed, 0 skipped); `:example:android:assembleDebug` produces `GlassUI-v1.1.0(6)-debug.apk` (14,958,439 bytes); `:docs:demo:compileKotlinWasmJs` succeeds; MuMu Android 15 `emulator-5556` installs the APK and passes 8/8 refreshed visual baselines at `mismatch_ratio = 0.0`.

## Layout

| Overlay path | Purpose |
| --- | --- |
| `glassui-material/` | `LiquidGlass`, canonical `GlassSurfaceRole`, generated tokens, `LiquidSquircleShape`, AppleGlass-17 shaders (includes header package path `top/yukonga/glassui/kmp/material`) |
| `glassui-glass/` | Retained SwiftUI-aligned glass controls, navigation, overlays, data views, appearance providers, press physics and accessibility semantics |
| `glassui-ui/` | Core theme/UI substrate and `ProvideGlassSwitch` integration (includes header package path `top/yukonga/glassui/kmp`) |
| `glassui-icons-symbol/` | Variable symbol set exposed through `GlassIcons.Symbol` |
| `glassui-core/`, `glassui-blur/`, `glassui-squircle/`, `glassui-preference/`, `glassui-nav/`, `glassui-window/` | Supporting core, sampling, shape, preference, navigation and desktop window APIs |
| `example/` | Neutral Chinese-localized demo gallery with deterministic screenshot extras |

Generator and regression scripts (`tools/sync_glass_tokens.py`, `tools/sync_android_overlay.py`, `tools/android_visual_regression.py`) live at the repository root and are outside this overlay. The overlay generator uses Git pathspecs instead of expanded file lists so full namespace renames do not exceed Windows command-line limits.

## Naming and scope

All GlassUI Android/KMP modules, packages, directories, theme/icon APIs and demo copy use GlassUI / Glass naming. The independent `LiquidTab/` application is not part of this Android overlay and still depends on its published upstream coordinates.

## Known limitations

- Without runtime shader support, fallback glass edges degrade to directional highlights instead of the exact AppleGlass-17 side-darkening; this is a platform limitation.
- Some retained components are SwiftUI-semantics adapters rather than literal one-to-one SwiftUI types (for example `GlassTabRow`, `GlassNavigationRail`, `GlassSplitView`/`GlassInspector`, `GlassToolbarOverflowMenu`). The complete inventory and removals are recorded in `docs/ANDROID_COMPONENT_AUDIT.md`.
- `spotlessCheck` still reports pre-existing non-auto-correctable rules (public API parameter order, `Modifier.composed`, property naming). They are unrelated to the component removals, build, tests or visual acceptance.
