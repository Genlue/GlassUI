# GlassUI — Liquid Glass Cross-Platform Design System (v1.0.0)

Native **macOS SwiftUI 27 × Android Miuix × Windows D3D11/HLSL** Liquid Glass component specification and implementation.

> Canonical 3-platform contract: [SWIFTUI27_MAPPING.md](SWIFTUI27_MAPPING.md)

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
| `android-overlay/` | Exported 38 modified/new Kotlin files + patch from the `miuix-glass` Android/KMP fork (see [android-overlay/UPSTREAM.md](android-overlay/UPSTREAM.md)) |
| `SWIFTUI27_MAPPING.md` | Canonical 1:1 token, component, auto-contrast, and macOS SwiftUI 27 accent-override specification |

---

## Platform Readiness & Mapping Status (v1.0.0)

| Platform | Status | Mapping Alignment | Notes |
| :--- | :--- | :--- | :--- |
| **Windows Native (`glass-native`)** | **Ready** (Release build clean, zero warnings) | **1:1 Aligned** | Pure vertical `0°` SDF highlights, `followSystemAccent = false`, pure circle capsules, `7.5 dp` airy shadows, press-to-glassify thumbs, macOS 27 Liquid Glass traffic lights, ScrollEdge blur bar + gray-tinted `< \| >` capsule, sidebar 5-level progressive pyramid blur, `NSScroller.Style.overlay` scrollbar, IMM32 CJK IME |
| **Android / KMP (`android-overlay/`)** | **Overlay Exported** (base `compose-miuix-ui/miuix`) | **~80% Aligned** | Has `GlassEffectContainer`, `liquidAutoContrastContent`, `GlassSplitView`, `GlassContextMenu`, `GlassCommandPalette`, `GlassToast`, `GlassTooltip`, `LiquidTopBlur`, `GlassTextField`; token sync pending for `0°` highlight rotation, airy shadow values, and GPU `smin` fusion |
| **macOS Native (SwiftUI 27)** | **Spec Only** | **1:1 Spec Defined** | Complete contract, 8 preset accent colors, JSON schema, and 5 macOS accent-color traps documented in [SWIFTUI27_MAPPING.md](SWIFTUI27_MAPPING.md); standalone `Package.swift` / Xcode project not yet created |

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

Apache-2.0. Android/KMP overlay derives from [compose-miuix-ui/miuix](https://github.com/compose-miuix-ui/miuix) (Apache-2.0); optical reference inspired by [LiquidTab](https://github.com/big-dictator/LiquidTab).
