# 图标系统

GlassUI 提供了一套内置可变符号图标系统（`glassui-icons-symbol`），通过 `GlassIcons.Symbol` 访问，支持 `150f..700f` 任意连续字重（`wght`）。

## 安装

```kotlin
// build.gradle.kts
commonMain.dependencies {
    implementation("top.yukonga.glassui.kmp:glassui-icons-symbol:<version>")
}
```

## 使用方法

从 `top.yukonga.glassui.kmp.icon.symbol` 导入图标，并通过 `Symbol`、`rememberSymbolPainter` 或 `toImageVector` 渲染：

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

// 直接以任意连续字重渲染
Symbol(
    symbol = GlassIcons.Symbol.Search,
    contentDescription = "Search",
    weight = SymbolWeights.Medium,
    tint = GlassTheme.colorScheme.onBackground,
    modifier = Modifier.size(24.dp),
)

// 通过 rememberSymbolPainter 接入 GlassUI Icon
Icon(
    painter = rememberSymbolPainter(GlassIcons.Symbol.Search, weight = 420f),
    contentDescription = "Search",
    modifier = Modifier.size(24.dp),
)

// 当 API 严格要求 ImageVector 时转为静态 ImageVector
val searchVector = GlassIcons.Symbol.Search.toImageVector(weight = SymbolWeights.Regular)
```

## 图标粗细

可变符号支持 `SymbolWeights.Min`（`150f`）到 `SymbolWeights.Max`（`700f`）的无级字重，并提供与 HyperOS Symbols 可变字体对应的五个命名预设：

- `SymbolWeights.Light`（`250f`）
- `SymbolWeights.Normal`（`305f`）
- `SymbolWeights.Regular`（`330f`）— 默认值
- `SymbolWeights.Medium`（`430f`）
- `SymbolWeights.Demibold`（`500f`）

## 可用图标

### Symbol（可变符号图标）

`glassui-icons-symbol` 提供可变符号图标，可通过 `GlassIcons.Symbol` 访问，支持 `150f..700f` 连续字重。

<IconExplorer />
