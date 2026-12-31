# Icon System

GlassUI provides a built-in variable symbol icon system (`glassui-icons-symbol`) exposed through `GlassIcons.Symbol`, supporting any continuous weight (`wght`) in `150f..700f`.

## Installation

```kotlin
// build.gradle.kts
commonMain.dependencies {
    implementation("top.yukonga.glassui.kmp:glassui-icons-symbol:<version>")
}
```

## Usage

Import symbols from `top.yukonga.glassui.kmp.icon.symbol` and render them with `Symbol`, `rememberSymbolPainter`, or `toImageVector`:

```kotlin
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Search
import top.yukonga.glassui.kmp.symbol.Symbol
import top.yukonga.glassui.kmp.symbol.SymbolWeights
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.symbol.toImageVector
import top.yukonga.glassui.kmp.theme.GlassTheme

// Render directly with any continuous weight
Symbol(
    symbol = GlassIcons.Symbol.Search,
    contentDescription = "Search",
    weight = SymbolWeights.Medium,
    tint = GlassTheme.colorScheme.onBackground,
    modifier = Modifier.size(24.dp),
)

// Pass into GlassUI Icon via rememberSymbolPainter
Icon(
    painter = rememberSymbolPainter(GlassIcons.Symbol.Search, weight = 420f),
    contentDescription = "Search",
    modifier = Modifier.size(24.dp),
)

// Materialize a static ImageVector when an API requires ImageVector
val searchVector = GlassIcons.Symbol.Search.toImageVector(weight = SymbolWeights.Regular)
```

## Icon Weights

Symbols support continuous weights from `SymbolWeights.Min` (`150f`) to `SymbolWeights.Max` (`700f`), with five named presets matching the HyperOS Symbols variable font:

- `SymbolWeights.Light` (`250f`)
- `SymbolWeights.Normal` (`305f`)
- `SymbolWeights.Regular` (`330f`) — default
- `SymbolWeights.Medium` (`430f`)
- `SymbolWeights.Demibold` (`500f`)

## Available Icons

### Symbol Icons

Variable symbol icons ship in `glassui-icons-symbol`, are exposed through `GlassIcons.Symbol`, and support continuous weights from `150f` to `700f`.

<IconExplorer />
