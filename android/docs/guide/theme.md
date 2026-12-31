# Theme System

GlassUI provides a complete theme system that allows you to easily maintain a consistent design style
throughout your application. The theme system consists of color schemes and text styles.

## Using GlassTheme

Use `ThemeController` to control the color scheme mode, then wrap your content with `GlassTheme`:

```kotlin
@Composable
fun App() {
    // Available modes: System, Light, Dark
    val controller = remember { ThemeController(ColorSchemeMode.System) }
    GlassTheme(controller = controller) { /* Content */ }
}
```

`ColorSchemeMode.System` automatically follows the system's dark mode.

### Specific Modes

- **Manual Dark Mode Control**

  Use the `isDark` parameter to explicitly control the dark state, overriding the system setting.

  ```kotlin
  val controller = remember {
      ThemeController(
          ColorSchemeMode.System,
          isDark = true // Force dark mode
      )
  }
  ```

- **Custom Color Schemes**

  You can provide custom `lightColors` and `darkColors` directly to the `ThemeController`.

  ```kotlin
  val controller = remember {
      ThemeController(
          ColorSchemeMode.System,
          lightColors = myLightColors,
          darkColors = myDarkColors
      )
  }
  ```

- **Direct Usage**

  Provide a color scheme directly to `GlassTheme(colors = ...)` for full customization without a controller:

  ```kotlin
  @Composable
  fun AppWithColors() {
      val colors = lightColorScheme() // or darkColorScheme()
      GlassTheme(colors = colors) { /* Content */ }
  }
  ```

## ThemeController

The `ThemeController` manages the current color scheme of the GlassUI theme.

### ThemeController Properties

| Property Name   | Type              | Description                                                                  | Default Value               |
| --------------- | ----------------- | ---------------------------------------------------------------------------- | --------------------------- |
| colorSchemeMode | ColorSchemeMode   | The color scheme mode                                                        | ColorSchemeMode.System      |
| lightColors     | Colors            | Light color scheme                                                           | lightColorScheme()          |
| darkColors      | Colors            | Dark color scheme                                                            | darkColorScheme()           |
| isDark          | Boolean?          | Override system dark mode. `null` follows system                             | null                        |

### ColorSchemeMode

| Value       | Description                               |
| ----------- | ----------------------------------------- |
| System      | Follows system light/dark setting         |
| Light       | Forces light mode                         |
| Dark        | Forces dark mode                          |

## GlassTheme Object

Access the current theme values through the `GlassTheme` object:

```kotlin
val colors = GlassTheme.colorScheme
val textStyles = GlassTheme.textStyles
val mode = GlassTheme.colorSchemeMode
```

| Property        | Type             | Description                                                        |
| --------------- | ---------------- | ------------------------------------------------------------------ |
| colorScheme     | Colors           | Current color scheme                                               |
| textStyles      | TextStyles       | Current text styles                                                |
| colorSchemeMode | ColorSchemeMode? | Current color scheme mode (null if using direct `colors` overload) |

## Customizing the Theme

You can customize the theme in the following ways:

- Select a color scheme mode via `ThemeController(ColorSchemeMode.*)`.
- Override text styles by passing `textStyles`:

```kotlin
val customTextStyles = defaultTextStyles(
    title1 = TextStyle(
        fontSize = 36.sp,
        fontWeight = FontWeight.Bold
    ),
    // Other text styles...
)

val controller = remember { ThemeController(ColorSchemeMode.Light) }
GlassTheme(
    controller = controller,
    textStyles = customTextStyles
) {
    // Your application content
}
```

## Follow System Dark Mode

Following the system's dark mode is built-in. Use `ColorSchemeMode.System`:

```kotlin
@Composable
fun MyApp() {
    val controller = remember { ThemeController(ColorSchemeMode.System) }
    GlassTheme(controller = controller) {
        // Application content
    }
}
```

### OriginOS Dark Mode Adaptation

OriginOS may apply additional color conversion to system apps in dark mode, causing their colors to differ from the selected GlassUI theme.

If your system app provides both light and dark themes, add the following metadata to `<application>` in `AndroidManifest.xml` to disable this conversion:

```xml
<meta-data
    android:name="android.vivo_nightmode_support"
    android:value="false" />
```

`ColorSchemeMode.System` still follows the system's dark mode.

## Display Cutout Adaptation (`ProvideDisplayCutoutFix`)

GlassUI automatically integrates `ProvideDisplayCutoutFix` into `GlassTheme`.

On certain Android devices (especially tablets in landscape orientation and foldable devices), the OEM system window insets dispatch mechanism may fail to report the display cutout to the View tree (`WindowInsets.displayCutout` evaluates to 0) even when the window extends into the cutout area.

`ProvideDisplayCutoutFix` queries the WindowManager's current window metrics (API 30+) and supplements the View tree's `WindowInsets` so that all Compose components (such as `NavigationRail`, `TopAppBar`, `Scaffold`, and `ListPopup`) properly avoid display cutouts.

For example, on Meizu devices running Flyme in landscape, a floating window may receive a left cutout inset of zero while `WindowManager.currentWindowMetrics` still reports a camera cutout outside the window. To avoid adding extra padding on the left, `ProvideDisplayCutoutFix` uses the cutout from window metrics only when the current window bounds match `WindowManager.maximumWindowMetrics.bounds`. Otherwise, it uses the `DisplayCutout` dispatched to the window to supplement missing insets in split-screen mode.

### Manual Usage

Normally this is handled automatically by `GlassTheme`. If you have a custom root window or overlay outside of `GlassTheme`, you can also invoke it directly:

```kotlin
ProvideDisplayCutoutFix()
```

### Disabling the Fix

If your application handles display cutouts manually or requires the default system behavior without supplementation, you can disable it via `LocalDisplayCutoutFixEnabled`:

```kotlin
CompositionLocalProvider(LocalDisplayCutoutFixEnabled provides false) {
    GlassTheme {
        // Content with automatic cutout fix disabled
    }
}
```
