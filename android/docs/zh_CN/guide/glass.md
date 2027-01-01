# 玻璃表面

`glassui-glass` 通过唯一材质描述符与统一解析路径实现 AppleGlass：`LiquidGlass` + `Modifier.glassEffect`（或组件内部使用的 panel/glass 包装）。

## 设计语言（SwiftUI 27）

**嵌入内容面板一律纯色；玻璃只用于悬浮 chrome 与浮层。**

| 层级 | 材质 | 组件 |
| --- | --- | --- |
| 内容流里的面板 | **纯色**：不透明卡片底（`LiquidGlassTokens.cardBackground`：亮 `#FFFFFF` / 暗 `#1B1C20`）+ 细描边（`cardBorder`），不做背景模糊、折射与高光 | `GlassFormSection`、`GlassGroupBox`、`GlassDisclosureGroup`、`GlassTable`、`GlassDatePicker`、`GlassMultiDatePicker`、`GlassSwipeRow`、`GlassReorderList`、`GlassEmptyState`、`GlassCard`（默认 `GlassSurfaceStyle.Solid`）、`GlassSplitView` 侧栏、`GlassInspector` |
| 悬浮 chrome | 液态玻璃（`AppleGlass-17`） | `GlassTopBar`、`GlassNavigationBar`、`GlassNavigationRail`、`GlassTabRow`、`GlassIconButton`、`GlassButton`、`GlassControlGroup` |
| 浮层 | 液态玻璃（`AppleGlass-17`） | `GlassSheet`、`GlassBottomSheet`、`GlassAlert`、`GlassConfirmationDialog`、`GlassPopover`、`GlassContextMenu`、`GlassToast`、`GlassTooltip`、选择器/菜单弹层 |

```kotlin
// 纯色内容面板（默认）——不透明卡片 + 细描边，不采样背景
GlassCard(Modifier.fillMaxWidth()) { Text("纯色内容") }

// 仅在确实需要悬浮玻璃时才显式选择
GlassCard(Modifier.fillMaxWidth(), style = GlassSurfaceStyle.Glass) { Text("玻璃表面") }
```

字体与图标尺度统一由 `GlassDesign.kt` 中的 token 提供：

| Token | 值 | 用途 |
| --- | --- | --- |
| `GlassType.LargeTitle` | 34 sp ExtraBold | 页面大标题 |
| `GlassType.SectionHeader` | 20 sp Bold | 分组标题 |
| `GlassType.ControlLabel` | 17 sp SemiBold | 列表行 / 表单标签 |
| `GlassType.Body` | 17 sp Medium | 正文 |
| `GlassType.Caption` | 12 sp Medium | 说明文字、Tab 标签 |
| `GlassType.TopBarTitle` | 22 sp Bold | 顶部居中标题 |
| `GlassIconSize.Toolbar` | 22 dp | 顶栏 / 工具栏图标 |
| `GlassIconSize.ListRow` | 24 dp | 列表行前置图标 |
| `GlassIconSize.Large` | 30 dp | 大图标按钮、空状态 |
| `GlassIconSize.TouchTarget` | 48 dp | 最小触控尺寸 |

`GlassTopBar` 为顶栏默认**水平居中**标题（`GlassTopBarTitleAlignment.Center`），字重加粗；其 leading 槽位保留给导航铬层：二级页渲染规范的玻璃圆形返回按钮（传 `onBack`，底层为 `GlassTopBarBackButton`），根页面留空。顶栏禁止放置深浅模式切换或全局设置入口——主题模式只放在设置页内容里（例如 `GlassFormSection` 中的 `GlassSegmentedPicker`）。`GlassNavigationBar` 的胶囊按 Tab 自然宽度取宽并贴齐起始边距：2–3 个 Tab 左对齐紧凑、右侧留空（可选 `onSearch` 玻璃搜索胶囊），4–5 个 Tab 等宽铺满整行。

**只裁剪背景，不裁剪内容。** 圆角轮廓只画在背景层（`Modifier.glassBackgroundFill` 或同级的背景层，例如 `GlassCard`、`GlassFormSection`、`GlassControlGroup`、`GlassTabRow` 与弹层表面）。内容不按容器裁剪，因此贴在卡片、分组、Tab 行、弹层或顶栏边缘的子项，其按压缩放（最高约 1.08×）、玻璃透镜与阴影都保持完整。不要把承载内容的容器包进 `Modifier.clip(shape)`、`clipToBounds()` 或离屏遮罩；唯一被裁剪的层应只是空的背景填充本身。
浮层玻璃上的标题/说明文字使用 `glassOnChromeInk()` / `glassOnChromeSecondaryInk()`：暗色灰玻璃
（`#8E8E8E`，近白文字仅约 3:1）上改用近黑墨水，对比度 ≥ 4.5:1；
`GlassTheme.textStyles` 默认值（`title1` 34 sp ExtraBold、`headline1` 20 sp Bold、`main` 17 sp
SemiBold、`button` 17 sp Bold）同步采用同一尺度。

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
    accent = null,   // 可选：全 App 覆盖 primary
    isDark = isDark, // 同步 GlassTheme 极性且不重置子树状态
) { AppContent() }
```

通透度只作用一次：角色玻璃按当前 clarity 的端点曲线解析，通用玻璃按 `resolveClarityBlur` / `resolveClarityTint` 缩放。降低透明度会折叠为无模糊、无折射、无边线的哑光表面；失焦仅柔化高光/遮罩，不改变强调色色相。切换 `isDark` 或 `accent` 时组合结构保持不变，子树的 `remember` / 滚动 / 输入状态不会丢失。Android 系统栏图标深浅不由 `GlassUITheme` 修改，请由宿主 `Activity` 使用 `androidx.activity.SystemBarStyle` 同步（见[外观与 Token](../components/glass/glassappearance)）。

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

依次应用模糊/vibrancy、折射、唯一的 AppleGlass-17 面色（角色 tint 并入 clarity 驱动的 veil）、AppleGlass-17 边缘与轻盈阴影；interactive 玻璃使用共享的 105ms 最短按压保持物理。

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
