# 玻璃表面

`glassui-glass` 通过唯一材质描述符与统一解析路径实现 AppleGlass：`LiquidGlass` + `Modifier.glassEffect`（或组件内部使用的 panel/glass 包装）。

## 配置

添加 `glassui-glass` 与 `glassui-material`。运行时着色器玻璃需要 Android 13+（AGSL）或 Skiko（SkSL）；其他平台自动使用实体回退。

## 基本用法

```kotlin
val backdrop = rememberLayerBackdrop()
Box(Modifier.layerBackdrop(backdrop)) {
    PageContent()
    Box(
        Modifier.glassEffect(
            glass = LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome),
            shape = LiquidSquircleShape(24.dp),
            backdrop = backdrop,
        ).padding(16.dp),
    ) { Text("Liquid Glass") }
}
```

### 背景采样 {#background-sampling}

把页面（以及会压在其他玻璃下方的铬层）记录进 backdrop，但不要包含玻璃表面自身。`GlassScene` 通过 `LocalGlassSceneBackdrop` 封装了这一模式：

```kotlin
GlassScene(
    pageContent = { PageContent() },
    overlayContent = { FloatingChrome() },
)
```

`GlassScene` 内的玻璃表面会通过 `GlassEffectContainer` / `GlassFusionContainer` 自动继承 backdrop；需要显式 `backdrop` 的组件仍可自行传入以处理组合场景。

## 材质配置

`LiquidGlass` 包含模糊、饱和度、tint、SDF 折射、色散、interactive 与可选语义角色；AppleGlass-17 边缘始终强制应用，不提供开关。12 个标准角色位于 `GlassSurfaceRole`，由 `glass-native/glass-core/src/tokens.rs` 生成。

`LiquidSquircleShape` 默认使用 AppleGlass-17 连续圆角场（`nativeGlassRoundedField`，与 Windows 引擎及 Android AGSL 边线/折射 shader 同源），因此满半径方形会退化为真圆，宽胶囊保留连续端帽；面板圆角保留连续过渡。容器内的表面请用 `glassConcentricShape(outerRadius, inset)`（底层为 `LiquidGlassTokens.concentricRadius`）构造，内层圆角 = 外半径 − inset，并夹到内层短边的一半——与 Windows `concentric_radius` 完全同规则。

```kotlin
GlassUITheme(
    clarity = 0.5f,
    reduceTransparency = false,
    appearsActive = true,
) { AppContent() }
```

通透度只作用一次：角色玻璃按当前 clarity 的端点曲线解析，通用玻璃按 `resolveClarityBlur` / `resolveClarityTint` 缩放。降低透明度会折叠为无模糊、无折射、无边线的哑光表面；失焦仅柔化高光/遮罩，不改变强调色色相。

## 修饰符 API

### glassEffect

```kotlin
fun Modifier.glassEffect(
    glass: LiquidGlass = LiquidGlass.Regular,
    shape: Shape = CircleShape,
    backdrop: Backdrop? = null,
    isEnabled: Boolean = true,
    showShadow: Boolean = true,
    interactionSource: MutableInteractionSource? = null,
): Modifier
```

依次应用模糊/vibrancy、折射、内容下方 tint、AppleGlass-17 边缘与轻盈阴影；interactive 玻璃使用共享的 105ms 最短按压保持物理。

### glassPanel / glass

`Modifier.glassPanel(backdrop, shape, glass, alpha, stroke, shadow, shading, fallback)` 是可为空 backdrop 的包装（自动实体回退）；`Modifier.glass(backdrop, shape, glass, alpha, stroke, ...)` 是原始绘制管线。

### glassShadow

`Modifier.glassShadow(shape, shadow = GlassShadows.Regular, alpha = 1f)` 通过 Compose `dropShadow` 绘制环境阴影。

### LiquidSquircleShape

唯一连续圆角形状，支持四角独立半径与 `smoothing`（默认 `-1f`）。

## 进阶用法

### 自定义玻璃

```kotlin
val tinted = LiquidGlass.Regular.tint(Color(0xCC7C4DFF)).interactive()
val lens = LiquidGlass.PillLens.lens(refractionHeight = 12.dp, refractionAmount = 16.dp)
```

### 回退表面

可为 `glassPanel` 传入自定义 `fallback`；`glassEffect` 在无 backdrop/运行时着色器时使用实体主题填充，降低透明度时始终选择哑光回退。

## 相关页面

- [材质](./material)
- [外观与 Token](../components/glass/glassappearance)
- [Glass 组件](../components/glass/)
