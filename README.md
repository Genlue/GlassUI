# GlassUI — Liquid Glass Cross-Platform Design System (v1.1.0)

Native **macOS SwiftUI 27 × Android GlassUI (KMP) × Windows D3D11/HLSL** Liquid Glass component specification and implementation.

> Canonical 3-platform contract: [SWIFTUI27_MAPPING.md](SWIFTUI27_MAPPING.md)  
> Windows usage & SwiftUI 27 mapping guide: [docs/WINDOWS_GLASSUI_SWIFTUI27.md](docs/WINDOWS_GLASSUI_SWIFTUI27.md)

![Overview Light](docs/images/overview-light.png)

| Dark Mode | Sidebar Top Pyramid Blur | ScrollEdge + macOS Overlay Scrollbar |
| :---: | :---: | :---: |
| ![Overview Dark](docs/images/overview-dark.png) | ![Sidebar Pyramid Dark](docs/images/sidebar-pyramid-dark.png) | ![Controls Scrollbar Dark](docs/images/controls-scrollbar-dark.png) |

---

## Repository Structure

| Path | Description |
| :--- | :--- |
| `glass-native/glass-core` | Zero-dependency pure Rust shared tokens, theme contract, spring physics (`SpringValue`), layout, and C ABI (`glass_core.dll`) |
| `glass-native/glass-win` | Native Windows D3D11 + Direct2D + DirectWrite + DirectComposition + 11 HLSL shaders (zero JVM, zero Skia, zero WebView2) |
| `glass-native/glass-ui` | Reusable SwiftUI 27 component library (`GlassButton`, `GlassToolbar`, `GlassEffectContainer` GPU `smin`, `GlassToggle`, `GlassSlider`, `GlassSegmentedPicker`, `GlassTextField`/`Search`/`Secure` + IMM32 CJK IME, `GlassStepper`, `GlassPicker`, `GlassColorPicker`, `GlassProgressView`, `GlassGauge`, `GlassPopover`, `GlassSheet`, `GlassAlert`, `GlassTooltip`, `GlassDisclosureGroup`, `GlassScrollbar`, `TrafficLights`, `HistoryNavCapsule`, `DockedSidebar`) |
| `glass-native/glass-demo` | Interactive 4-page showcase gallery (`概览 / 组件库 / 光学材质 / 三端映射`) with live inspector and headless `--shot` PNG capture |
| `android-overlay/` | Exported 1460 renamed/modified Kotlin files + full patch (6,312,961 bytes) from the Android/KMP source tree (`glassui/`; see [android-overlay/UPSTREAM.md](android-overlay/UPSTREAM.md)) |
| `SWIFTUI27_MAPPING.md` | Canonical 1:1 token, component, auto-contrast, and macOS SwiftUI 27 accent-override specification |

---

## Platform Readiness & Mapping Status (v1.1.0)

| Platform | Status | Mapping Alignment | Notes |
| :--- | :--- | :--- | :--- |
| **Windows Native (`glass-native`)** | **Ready** (Release build clean, zero warnings) | **1:1 Aligned** | Pure vertical `0°` SDF highlights, `followSystemAccent = false`, pure circle capsules, `7.5 dp` airy shadows, press-to-glassify thumbs, macOS 27 Liquid Glass traffic lights, ScrollEdge blur bar + gray-tinted `< \| >` capsule, sidebar 5-level progressive pyramid blur, `NSScroller.Style.overlay` scrollbar, IMM32 CJK IME |
| **Android / KMP (`android-overlay/`)** | **Ready** (MuMu Android 15 `emulator-5556`, 1080×1920 @ 480 dpi; package `com.glassui.gallery.debug`) | **1:1 Aligned** | Single `LiquidGlass` AppleGlass-17 core: **mandatory highlight + side-darkening edge**, and one **AppleGlass-17 rounded corner field** (`nativeGlassRoundedField` / `agRoundedField`) shared by the KMP clip path, AGSL refraction and edge optics — full-radius capsule icons collapse to true circles. Container children use Windows-style concentric corners (`glassConcentricShape` / `LiquidGlassTokens.concentricRadius`, inner = outer − inset) for menus, pickers and TabBar lenses. Roles from `glass-core/src/tokens.rs`; clarity 0–1 continuous/monotonic; `GlassScene(pageContent, overlayContent)` anti-self-sampling; 44dp top-bar buttons with 20dp glyphs; sortable multi-select table; HSV(A)+hex+palette-eyedropper color picker; draggable split view; responsive toolbar overflow; shared press physics; single `GlassIcons.Symbol` icon source; neutral Chinese-localized component gallery (no iOS-only scenes or style-jargon placeholder copy); bilingual component docs; **159 glass tests + 4 material tests**, `:docs:demo:compileKotlinWasmJs` green, 8/8 refreshed MuMu visual baselines at `mismatch_ratio = 0.0`, and APK `GlassUI-v1.1.0(6)-debug.apk` (14,958,439 bytes) |
| **macOS Native (SwiftUI 27)** | **Spec Only** | **1:1 Spec Defined** | Complete contract, 8 preset accent colors, JSON schema, and 5 macOS accent-color traps documented in [SWIFTUI27_MAPPING.md](SWIFTUI27_MAPPING.md); standalone `Package.swift` / Xcode project not yet created |

---

## Quick Start (Android / MuMu)

```powershell
# Unit/UI regression tests + debug APK
cd glassui
.\gradlew.bat :glassui-glass:desktopTest :example:android:assembleDebug

# Install on a connected MuMu instance (e.g. emulator-5556)
.\gradlew.bat :example:android:installDebug

# Token parity, overlay parity, visual regression
cd ..
python tools/sync_glass_tokens.py --check
python tools/sync_android_overlay.py --check
python tools/android_visual_regression.py --serial emulator-5556
```

See [docs/ANDROID_GLASS_AUDIT.md](docs/ANDROID_GLASS_AUDIT.md) for the completed audit and corner-system port, [docs/ANDROID_COMPONENT_AUDIT.md](docs/ANDROID_COMPONENT_AUDIT.md) for the component-by-component SwiftUI 27 mapping, interactions and motion review, and [glassui/docs/components/glass/index.md](glassui/docs/components/glass/index.md) for the component documentation.

### Naming

GlassUI naming is used throughout the Android/KMP deliverable: application id `com.glassui.gallery`, label `GlassUI`, `rootProject.name = GlassUI`, entry point `com.glassui.gallery.MainActivity`, Gradle modules `glassui-*`, package `top.yukonga.glassui.*`, theme `GlassTheme`, icon API `GlassIcons.Symbol`, nested checkout `glassui/`, and patch `android-overlay/glassui-modifications.patch`. Only Apache-2.0 copyright notices and the upstream attribution URL (see the license note below) retain the original project name.

---

## Quick Start (Windows)

```powershell
cd glass-native
cargo build --release

# Launch interactive demo
.\target\release\glass-demo.exe

# Headless screenshot verification
.\target\release\glass-demo.exe --page 1 --dark --scroll 420 --sidebar-scroll 110 --hover-scrollbar --shot check.png
```

Supported CLI flags: `--dark`, `--accent 0..7`, `--page 0..3`, `--collapsed`, `--hover-lights`, `--inactive`, `--grab-slider`, `--unfused`, `--scroll <dp>`, `--sidebar-scroll <dp>`, `--show-scrollbar`, `--hover-scrollbar`, `--popover`, `--sheet`, `--alert`, `--picker`, `--focus-input`, `--palette`, `--context-menu`, `--toast`, `--shot <path>`.

---

## License

Apache-2.0. Android/KMP overlay derives from [compose-miuix-ui/glassui](https://github.com/compose-miuix-ui/miuix) (Apache-2.0); optical reference inspired by [LiquidTab](https://github.com/big-dictator/LiquidTab).
