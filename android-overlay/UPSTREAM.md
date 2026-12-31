# Android / KMP (`miuix-glass` / `miuix-ui` / `miuix-material`) Overlay

This directory exports all **109 modified and newly added Kotlin source files** from the merged `compose-miuix-ui/miuix` Liquid Glass fork (GlassUI), without duplicating the complete upstream history.

- **Upstream repository**: `https://github.com/compose-miuix-ui/miuix.git`
- **Base branch**: `main`
- **Base commit**: `07186eb17090a5a4f8e49c4819cf0a4fd5039466`
- **Diff patch**: [glassui-modifications.patch](glassui-modifications.patch)
- **Maintained by**: `python tools/sync_android_overlay.py` (and `--check` in CI)

## Android 27 Parity Milestones (completed)

1. **Single AppleGlass core**: every surface resolves through `LiquidGlass` + `LiquidGlass.resolveForEnvironment`; the old `GlassMaterial` / three-layer blend model, `GlassMaterials`, and `GlassShape` are deleted. `LiquidSquircleShape` now implements true independent per-corner continuous curves.
2. **Mandatory single edge path**: the four-file legacy `EdgeStroke` stack and hand-drawn post strokes are removed; the `AppleGlass-17` highlight / side-darkening edge is always applied by `glassEffect` / `glass()` / `glassPanel()` and custom drawBackdrop paths. `strokeEnabled`, `.stroke(enabled)`, component `stroke: Boolean` parameters and `Defaults.stroke()` helpers are gone; only Reduce Transparency (accessibility) removes the edge.
3. **Canonical token single source**: `glass-native/glass-core/src/tokens.rs` generates `miuix-material/.../internal/GlassTokensGenerated.kt`; `LiquidGlassTokens` and all 12 `GlassSurfaceRole` endpoint tables consume it. The clarity tint floor was removed (low-end = base alpha × 0.45, `Color.Transparent` stays transparent), and Fusion now resolves through `resolveForEnvironment` once. `python tools/sync_glass_tokens.py --check` is the drift gate.
4. **Complete appearance wiring**: `GlassUITheme(clarity, reduceTransparency, appearsActive)` → `LocalGlassClarity` / `LocalReduceTransparency` / `LocalAppearsActive`. Real Android window focus (`onWindowFocusChanged`) drives `appearsActive`; Reduce Transparency collapses surfaces to matte; the settings pages expose both controls. `GlassScene(pageContent, overlayContent)` separates page from overlay so blur bars and popups never enter the page backdrop.
5. **One overlay/menu system**: legacy `GlassPopup*`, `GlassTransformPopup`, `GlassDropdownPopup`, `GlassDropdownPreference`, `GlassIconDropdownMenu` and `GlassSurface` layers are deleted. New `GlassDropdownField`, `GlassIconMenu`, `GlassPopover`, `GlassSheet`, `GlassAlert`, `GlassConfirmationDialog`, `GlassShareSheet`, `GlassPhotosPicker`, `GlassFileImporter`, `GlassContextMenu` and responsive `GlassToolbarOverflowMenu` replace them.
6. **SwiftUI 27 control depth**: `GlassTable` gains numeric-aware sorting + multi-select; `GlassColorPicker` gains HSV saturation/brightness, hue, alpha, editable #RGB/#RRGGBB/#RRGGBBAA hex, eyedropper preset sampling and localizable labels; `GlassSplitView`/`GlassInspector` gain draggable min/max-clamped side and inspector handles.
7. **Unified interaction physics**: shared `rememberGlassPressProgress` implements 105 ms minimum hold + elastic rebound, used by `glassEffect`, `GlassButton`, `GlassIconButton`, `GlassFloatingActionButton`, toolbar actions and `Modifier.glassPress`. `GlassToolbarOverflowMenu` measures width and auto-collapses leading actions while pinning tail items.
8. **Single icon source + productization**: hand-drawn `GlassIcons` deleted in favour of `MiuixIcons.Symbol` (via the thin `GlassSymbols` facade, with slots on key controls); all library Chinese defaults are removed/parameterized while the demo injects Chinese labels; date/time pickers expose localizable weekday/month/summary/hour/minute labels; accessibility semantics cover interactive inputs, data views, overlays, table headers, split handles, color sliders, and `GlassIconButton` exposes exactly one labeled clickable button node with `clearAndSetSemantics`. All top-bar buttons use `GlassIconButton` 44dp with 20dp glyphs and a horizontal overflow ellipsis; `GlassContextMenu` clamps to 12dp screen margins.
9. **Verification**: 161 glass + 5 material desktop tests (0 failed), Android debug build `GlassUI-v1.1.0(4)-debug.apk` (15,401,509 bytes), `:docs:demo:compileKotlinWasmJs` green, and MuMu Android 15 install; deterministic screenshot extras + 8-state MuMu visual baselines under `docs/android-baselines/mumu-5556/`, independently re-run 8/8 PASS with `mismatch_ratio = 0.0`; bilingual new component guides under `miuix/docs/components/glass/` and `miuix/docs/zh_CN/components/glass/`.
10. **Windows corner system on Android**: `LiquidSquircleShape` now traces the AppleGlass-17 rounded field (`nativeGlassRoundedField` / AGSL `agRoundedField`) with adaptive chord refinement; full-radius squares collapse to true circles and lens/dispersion optics use the same field. `glassConcentricShape` / `LiquidGlassTokens.concentricRadius` apply Windows `concentric_radius = outer - inset` to menu rows, command palette rows, picker highlights, menu-bar items, TabBar lenses and overlay buttons; role-radius defaults aligned for ContextMenu (21.8dp), Popover (25dp), Modal (20dp), Toolbar (17dp) and TabBar (26dp). Tests: 161 glass + 5 material.

## Layout

| Overlay path | Purpose |
| --- | --- |
| `miuix-material/` | `LiquidGlass`, canonical `GlassSurfaceRole`, generated tokens, `LiquidSquircleShape`, shaders, deletion of legacy material/edge classes |
| `miuix-glass/` | SwiftUI 27 components, overlays, controls, data/navigation views, appearance providers, press physics, a11y semantics |
| `miuix-ui/` | Root `Switch` integration through `ProvideGlassSwitch` |
| `example/` | Chinese-localized demo app with deterministic screenshot intent extras and single LiquidGlassCatalog surface |

The two generator scripts (`tools/sync_glass_tokens.py`, `tools/sync_android_overlay.py`) and visual regression runner (`tools/android_visual_regression.py`) live at the repository root and are intentionally outside this overlay.

## Naming policy

GlassUI-owned identity is generic: application id `com.glassui.gallery`, label `GlassUI`, Gradle `rootProject.name = GlassUI`, entry point `com.glassui.gallery.MainActivity`, theme `GlassUITheme`, patch [glassui-modifications.patch](glassui-modifications.patch). The vendored upstream substrate intentionally retains `miuix-*` modules, `top.yukonga.miuix.*` packages, `MiuixTheme`, `MiuixIcons.Symbol` and the nested `miuix/` checkout directory so this overlay remains patch-compatible with `compose-miuix-ui/miuix`.
11. **Component availability audit**: the neutral showcase is now a reusable component gallery instead of iOS scene clones. Removed `GlassDynamicIslandBanner`, `GlassNavigationStackDemo`, `GlassDesktopWidget`, `GlassTabBarAccessory`, `GlassShareSheet`, `GlassPhotosPicker`, `GlassFileImporter` and `GlassActionButtons.SignInButton`; share/photo/file selection is documented as an app-level flow. The full mapping of 115 public components to SwiftUI 27 counterparts, interactions, motion and read-only status is in `docs/ANDROID_COMPONENT_AUDIT.md`. Added optional `GlassDropZone.onClick` and selection/menu transition animations; refreshed 8/8 MuMu baselines.
