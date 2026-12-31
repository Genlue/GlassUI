# GlassUI

A UI library for Compose Multiplatform.

> This library is experimental. APIs may change without notice.

### Supported Platforms

![Android](https://img.shields.io/badge/Android-3DDC84?logo=android&logoColor=white)
![iOS](https://img.shields.io/badge/iOS-000000?logo=apple&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-000000?logo=apple&logoColor=white)
![Desktop](https://img.shields.io/badge/Desktop-007396?logo=openjdk&logoColor=white)
![Web](https://img.shields.io/badge/Web-4285F4?logo=googlechrome&logoColor=white)

### Modules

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

### Getting Started

This fork is built from this repository and exported to the parent GlassUI repository through `android-overlay/`; the renamed `glassui-*` modules are not published to Maven Central. Add the modules as included Gradle projects when consuming the library locally.

### Usage

- Provide a color scheme via `GlassTheme(colors = ...)`, e.g., `lightColorScheme()` or `darkColorScheme()`.

```kotlin
@Composable
fun AppTheme(
    content: @Composable () -> Unit
) {
    val colors = if (isSystemInDarkTheme()) darkColorScheme() else lightColorScheme()
    return GlassTheme(
        colors = colors,
        content = content
    )
}
```

- Use `ThemeController` to manage the System, Light and Dark color-scheme modes.

```kotlin
@Composable
fun AppTheme(
    content: @Composable () -> Unit
) {
    val controller = remember {
        ThemeController(ColorSchemeMode.System)
    }
    return GlassTheme(
        controller = controller,
        content = content
    )
}
```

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
