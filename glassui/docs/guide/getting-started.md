# Getting Started

Supported platforms: **Android** / **Desktop (JVM)** / **iOS** / **WasmJs** / **Js** / **macOS (Native)**

::: warning
This library is experimental, and APIs may change in future versions without notice.
:::

## Adding Dependencies

To use GlassUI in your project, follow these steps to add dependencies:

### Gradle (Kotlin DSL)

1. Add the following to the root `settings.gradle.kts` file (usually already included):

```kotlin
repositories {
    mavenCentral()
}
```

2. Check the latest version on Maven Central:
   [![Maven Central](https://img.shields.io/maven-central/v/top.yukonga.miuix.kmp/miuix-ui)](https://search.maven.org/search?q=g:top.yukonga.miuix.kmp)

3. Add dependencies to your project's `build.gradle.kts`:

GlassUI is composed of several modules that can be used independently:

| Module              | Description                                                |
| ------------------- | ---------------------------------------------------------- |
| `glassui-ui`          | Core UI component library                                  |
| `glassui-preference`  | Preference components library, depends on `glassui-ui`       |
| `glassui-icons-symbol` | Built-in variable symbol icon library, can be used independently |
| `glassui-material`    | Render primitives and material definitions                 |
| `glassui-blur`        | Blur effect library, can be used independently             |
| `glassui-squircle`    | Squircle shapes library, can be used independently         |
| `glassui-glass`       | Glass surfaces and components library                      |
| `glassui-nav`         | Navigation library, can be used independently              |
| `glassui-window`      | Desktop window & caption bar styling library (Desktop JVM) |

`glassui-blur` requires `minSdk` 33 on Android; `glassui-glass` targets 24 and falls back to opaque surfaces below API 33.

- For Compose Multiplatform projects:

```kotlin
kotlin {
    sourceSets {
        commonMain.dependencies {
            implementation("top.yukonga.glassui.kmp:glassui-ui:<version>") // [!code ++]
            // Optional: Add glassui-preference for preference components
            implementation("top.yukonga.glassui.kmp:glassui-preference:<version>")
            // Optional: Add glassui-icons-symbol for the variable Symbol icon set
            implementation("top.yukonga.glassui.kmp:glassui-icons-symbol:<version>")
            // Optional: Add glassui-material for render primitives and material definitions
            implementation("top.yukonga.glassui.kmp:glassui-material:<version>")
            // Optional: Add glassui-blur for blur effects (requires minSdk 33 on Android)
            implementation("top.yukonga.glassui.kmp:glassui-blur:<version>")
            // Optional: Add glassui-squircle for squircle (smooth rounded corner) shapes
            implementation("top.yukonga.glassui.kmp:glassui-squircle:<version>")
            // Optional: Add glassui-glass for the glass surfaces and components
            implementation("top.yukonga.glassui.kmp:glassui-glass:<version>")
            // Optional: Add glassui-nav for navigation
            implementation("top.yukonga.glassui.kmp:glassui-nav:<version>")
        }
        // Optional: Add glassui-window for desktop window and caption bar styling (Desktop JVM)
        desktopMain.dependencies {
            implementation("top.yukonga.glassui.kmp:glassui-window:<version>")
        }
    }
}
```

- For Android Compose projects:

```kotlin
dependencies {
    implementation("top.yukonga.glassui.kmp:glassui-ui-android:<version>") // [!code ++]
    // Optional: Add glassui-preference for preference components
    implementation("top.yukonga.glassui.kmp:glassui-preference-android:<version>")
    // Optional: Add glassui-icons-symbol for the variable Symbol icon set
    implementation("top.yukonga.glassui.kmp:glassui-icons-symbol-android:<version>")
    // Optional: Add glassui-material for render primitives and material definitions
    implementation("top.yukonga.glassui.kmp:glassui-material-android:<version>")
    // Optional: Add glassui-blur for blur effects (requires minSdk 33)
    implementation("top.yukonga.glassui.kmp:glassui-blur-android:<version>")
    // Optional: Add glassui-squircle for squircle (smooth rounded corner) shapes
    implementation("top.yukonga.glassui.kmp:glassui-squircle-android:<version>")
    // Optional: Add glassui-glass for the glass surfaces and components
    implementation("top.yukonga.glassui.kmp:glassui-glass-android:<version>")
    // Optional: Add glassui-nav for navigation
    implementation("top.yukonga.glassui.kmp:glassui-nav-android:<version>")
}
```

- For standalone Kotlin/JVM desktop projects:

```kotlin
dependencies {
    implementation("top.yukonga.glassui.kmp:glassui-ui-desktop:<version>")
    // Optional: Add glassui-preference for preference components
    implementation("top.yukonga.glassui.kmp:glassui-preference-desktop:<version>")
    // Optional: Add glassui-icons-symbol for variable Symbol icons
    implementation("top.yukonga.glassui.kmp:glassui-icons-symbol-desktop:<version>")
    // Optional: Add glassui-material for render primitives and material definitions
    implementation("top.yukonga.glassui.kmp:glassui-material-desktop:<version>")
    // Optional: Add glassui-blur for blur effects
    implementation("top.yukonga.glassui.kmp:glassui-blur-desktop:<version>")
    // Optional: Add glassui-squircle for smooth rounded corner shapes
    implementation("top.yukonga.glassui.kmp:glassui-squircle-desktop:<version>")
    // Optional: Add glassui-glass for glass surfaces and components
    implementation("top.yukonga.glassui.kmp:glassui-glass-desktop:<version>")
    // Optional: Add glassui-nav for navigation
    implementation("top.yukonga.glassui.kmp:glassui-nav-desktop:<version>")
    // Optional: Add window and caption bar styling
    implementation("top.yukonga.glassui.kmp:glassui-window-desktop:<version>")
}
```

### Kotlin Archive publications

From `0.9.5`, each module bundles its iOS, macOS Native, JS, and Wasm JS artifacts into a [Kotlin Archive (`.kar.xz`)](https://kotlinlang.org/docs/whatsnew25.html#new-publication-format-for-kotlin-multiplatform-libraries). Android AARs and Desktop JVM JARs remain separate.

Use unsuffixed coordinates in KMP projects, such as `top.yukonga.glassui.kmp:glassui-ui:<version>`. Gradle selects the target variant. When upgrading, remove any `-iosarm64`, `-iossimulatorarm64`, `-macosarm64`, `-js`, or `-wasm-js` suffixes.

## Basic Usage

### Applying the GlassUI Theme

```kotlin
@Composable
fun AppTheme(
    content: @Composable () -> Unit
) {
    // Available modes: System, Light, Dark, 
    val controller = remember { ThemeController(ColorSchemeMode.System) }
    return GlassTheme(
        controller = controller,
        content = content
    )
}
```

### Using the GlassUI Scaffold

```kotlin
Scaffold(
    topBar = {
        // TopBar
    },
    bottomBar = {
        // BottomBar
    },
    floatingActionButton = {
        // FloatingActionButton
    },
    floatingToolbar = {
        // FloatingToolbar
    }
) {
    // Content...
}
```

::: warning
The Scaffold component provides a suitable container for cross-platform popup windows.
Components such as `OverlayDialog`, `OverlayDropdownPreference`, `OverlaySpinnerPreference`, and `OverlayListPopup` are
all implemented based on this and therefore need to be wrapped by this component.
:::

## API Documentation

- View the [API Documentation](/glassui/dokka/index.html){target="_blank"},
  generated using Dokka, which contains detailed information about all APIs.
