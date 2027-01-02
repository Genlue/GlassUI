# GlassUI Android / KMP

A 100% declarative, SwiftUI 27-aligned Liquid Glass component library primarily targeting **Android** (Compose Multiplatform architecture; Desktop JVM / Skiko target is maintained for fast local unit tests and preview).

> **Optical source:** `AppleGlass-17` only (separable AGSL Gaussian blur via `glassui-blur`'s `RuntimeShader` pipeline with adaptive downsampling for wide blur radii — zero HWUI `RenderEffect.createBlurEffect` calls — SDF rim refraction, single `agGlassFaceToneTinted` face for every glass surface, specular highlight & side darkening). Floating roles share one neutral grey tint family (`#F2F2F7` light / `#262629` dark charcoal).  
> **Design token source:** Windows `windows/glass-core/src/tokens.rs` (synced via `python tools/sync_glass_tokens.py`).

## Design Language (SwiftUI 27)

> **Embedded content panels are solid; glass is only for floating chrome and overlays.**
> Normal pages read as *solid page background + solid content cards + a little glass* — never a
> full page of grey glass.

- **Solid content surfaces** — `GlassFormSection`, `GlassGroupBox`, `GlassDisclosureGroup`,
  `GlassTable`, `GlassDatePicker`/`GlassMultiDatePicker`, `GlassSwipeRow`, `GlassReorderList`,
  `GlassEmptyState`, `GlassSplitView` sidebar/inspector (`GlassInspector`) and `GlassCard`
  (default `GlassSurfaceStyle.Solid`) draw the theme card background (`#FFFFFF` light /
  `#1B1C20` dark) with a hairline outline and **no backdrop blur / refraction / highlight**.
  `GlassCard(style = GlassSurfaceStyle.Glass)` opts a card back into glass when needed.
- **Glass chrome & overlays** — `GlassTopBar`, `GlassNavigationBar`, `GlassNavigationRail`,
  `GlassTabRow`, `GlassIconButton`, `GlassButton`, `GlassSheet`/`GlassBottomSheet`,
  `GlassAlert`, `GlassConfirmationDialog`, `GlassPopover`, `GlassContextMenu`, `GlassMenuButton`,
  `GlassToast`, `GlassTooltip`, `GlassPicker` menu and `GlassColorPicker` popups keep Liquid Glass
  with the single `AppleGlass-17` optical path.
- **Large, bold typography** — `GlassType.LargeTitle` 34 sp ExtraBold, `GlassType.SectionHeader`
  20 sp Bold, `GlassType.ControlLabel` 17 sp SemiBold, `GlassType.Body` 17 sp Medium,
  `GlassType.Caption` 12 sp; `GlassTheme.textStyles` defaults follow the same scale and weights.
- **Bigger icons** — `GlassIconSize.Toolbar` 22 dp, `GlassIconSize.ListRow` 24 dp,
  `GlassIconSize.Large` 30 dp, `GlassIconSize.TouchTarget` 48 dp (44–48 dp hit areas).
- **Centered top-bar title** — `GlassTopBar` centers the inline title
  (`GlassTopBarTitleAlignment.Center` default, `GlassType.TopBarTitle` 22 sp Bold) between
  symmetric leading/trailing slots.
- **Contrast** — dark floating glass (`#8E8E8E`) uses `glassOnChromeInk()`/`glassOnChromeSecondaryInk()`
  (near-black, ≥ 4.5:1) for alert/sheet/confirmation-dialog chrome text; solid cards use
  `primaryInk`/`secondaryInk` (both ≥ 4.5:1 on `#FFFFFF` and `#1B1C20`).

## Toolchain Requirements

| Component | Version |
| --- | --- |
| JDK | 21 |
| `compileSdk` | 37 (minor 2) |
| `targetSdk` | 37 |
| `minSdk` | 24 (API 31+ for native `RenderEffect` blur, API 33+ for full AGSL Liquid Glass shaders; clean solid/frosted fallback below) |
| Build Tools | 37.0.0 |

## Modules

| Module | Description |
| --- | --- |
| `glassui-glass` | **Primary entry point:** SwiftUI 27 `Glass*` declarative components, `GlassScene` ordered composited layer stack, presentation modifiers, `GlassUITheme`, `GlassMotion`, `GlassToastHost` |
| `glassui-material` | `LiquidGlass`, `GlassSurfaceRole`, generated design tokens, `LiquidSquircleShape`, AGSL/SkSL shaders |
| `glassui-blur` | `Backdrop`, `LayerBackdrop`, `drawBackdrop`, `liquidVibrancyBlur`, `frostedBackdropBlur` |
| `glassui-squircle` | Continuous superellipse / concentric corner geometry |
| `glassui-icons-symbol` | Built-in variable symbol icon library (`GlassIcons.Symbol.*`) |
| `glassui-ui` | Core UI primitives (`GlassTheme`, `Text`, `Icon`, `TextField`) |
| `glassui-preference` | Preference components built on `glassui-ui` |
| `glassui-nav` | Navigation primitives |
| `glassui-window` | Desktop JVM window & caption bar styling |

## Getting Started (Gradle `includeBuild`)

In your consumer project's `settings.gradle.kts`:

```kotlin
includeBuild("../GlassUI/android") {
    dependencySubstitution {
        substitute(module("top.yukonga.glassui.kmp:glassui-glass")).using(project(":glassui-glass"))
        substitute(module("top.yukonga.glassui.kmp:glassui-material")).using(project(":glassui-material"))
        substitute(module("top.yukonga.glassui.kmp:glassui-blur")).using(project(":glassui-blur"))
        substitute(module("top.yukonga.glassui.kmp:glassui-icons-symbol")).using(project(":glassui-icons-symbol"))
        substitute(module("top.yukonga.glassui.kmp:glassui-ui")).using(project(":glassui-ui"))
        substitute(module("top.yukonga.glassui.kmp:glassui-squircle")).using(project(":glassui-squircle"))
    }
}
```

In your app module's `build.gradle.kts`:

```kotlin
dependencies {
    implementation("top.yukonga.glassui.kmp:glassui-glass")
    implementation("top.yukonga.glassui.kmp:glassui-material")
    implementation("top.yukonga.glassui.kmp:glassui-blur")
    implementation("top.yukonga.glassui.kmp:glassui-icons-symbol")
    implementation("top.yukonga.glassui.kmp:glassui-ui")
}
```

## Minimal Declarative Example

```kotlin
@Composable
fun App(clarity: Float = 0.5f, isDark: Boolean = isSystemInDarkTheme(), appearsActive: Boolean = true) {
    GlassUITheme(
        clarity = clarity,
        isDark = isDark,
        appearsActive = appearsActive,
    ) {
        val toastState = rememberGlassToastState()
        var showAlert by remember { mutableStateOf(false) }

        GlassScene(
            modifier = Modifier
                .fillMaxSize()
                .background(LiquidGlassTokens.pageBackground(isGlassDarkTheme()))
                .glassAlert(
                    visible = showAlert,
                    title = "Hello Liquid Glass",
                    message = "Automatically layered over navigation bars & top bars.",
                    onConfirm = { toastState.show("Confirmed!", GlassToastKind.Success) },
                    onDismissRequest = { showAlert = false },
                ),
            toastState = toastState,
            pageContent = {
                // Solid, legible content inside pageContent
            },
            overlayContent = {
                GlassTopBlurBar(modifier = Modifier.align(Alignment.TopCenter)) {
                    GlassButton(
                        text = "Open Alert",
                        style = GlassButtonStyle.GlassProminent,
                        onClick = { showAlert = true },
                    )
                }
            },
        )
    }
}
```

> `GlassUITheme(isDark = ...)` automatically synchronizes the nested `GlassTheme` color scheme polarity while preserving the active `primary` accent color — no duplicate root wrapper required. Pass `accent = ...` to override the app-wide primary color, and note that toggling `isDark` / `accent` updates the theme in place without recreating child state.
>
> **Android system bars:** `GlassUITheme` only controls in-app Liquid Glass polarity; status bar / navigation bar icon tint must be mirrored by the host `Activity` with `androidx.activity.SystemBarStyle` (for example via `enableEdgeToEdge(statusBarStyle = ..., navigationBarStyle = ...)`). The library never calls `enableEdgeToEdge` itself. See `example/android/src/main/kotlin/com/glassui/gallery/MainActivity.kt` (`systemBarStyle(colorMode)`) for a reference implementation.

### Screenshots

<p>
  <a href="assets/light/001.webp"><img src="assets/light/001.webp" width="14.2%" alt="Home (Light)"/></a><!--
--><a href="assets/light/002.webp"><img src="assets/light/002.webp" width="14.2%" alt="Icons (Light)"/></a><!--
--><a href="assets/light/003.webp"><img src="assets/light/003.webp" width="14.2%" alt="Colors (Light)"/></a><!--
--><a href="assets/light/004.webp"><img src="assets/light/004.webp" width="14.2%" alt="Text Styles (Light)"/></a><!--
--><a href="assets/light/005.webp"><img src="assets/light/005.webp" width="14.2%" alt="Settings (Light)"/></a><!--
--><a href="assets/light/006.webp"><img src="assets/light/006.webp" width="14.2%" alt="Theme Settings (Light)"/></a><!--
--><a href="assets/light/007.webp"><img src="assets/light/007.webp" width="14.2%" alt="About (Light)"/></a><br><!--
--><a href="assets/dark/001.webp"><img src="assets/dark/001.webp" width="14.2%" alt="Home (Dark)"/></a><!--
--><a href="assets/dark/002.webp"><img src="assets/dark/002.webp" width="14.2%" alt="Icons (Dark)"/></a><!--
--><a href="assets/dark/003.webp"><img src="assets/dark/003.webp" width="14.2%" alt="Colors (Dark)"/></a><!--
--><a href="assets/dark/004.webp"><img src="assets/dark/004.webp" width="14.2%" alt="Text Styles (Dark)"/></a><!--
--><a href="assets/dark/005.webp"><img src="assets/dark/005.webp" width="14.2%" alt="Settings (Dark)"/></a><!--
--><a href="assets/dark/006.webp"><img src="assets/dark/006.webp" width="14.2%" alt="Theme Settings (Dark)"/></a><!--
--><a href="assets/dark/007.webp"><img src="assets/dark/007.webp" width="14.2%" alt="About (Dark)"/></a>
</p>
