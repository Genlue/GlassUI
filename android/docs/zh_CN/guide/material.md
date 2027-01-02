# 材质

`glassui-material` 提供 `glassui-glass`、GlassUI 组件与 Android 示例共享的唯一 AppleGlass 光学模型。

## 配置

添加 `glassui-material`（组件再加 `glassui-glass`）。运行时着色器需要 Android 13+ / AGSL 或 Skiko SkSL；不支持时回退到实体哑光表面。

## 渲染原语

- `RuntimeShader` / `RenderEffect`：Android AGSL 与 Skiko SkSL 的 expect/actual 抽象。
- `RuntimeShaderCache` / `LocalRuntimeShaderCache` / `DefaultRuntimeShaderCache`：编译一次缓存，图形资源重置时自动失效。
- `MaterialAgsl`：共享 AGSL 片段。
- `LiquidTabShaders`：内部 AppleGlass 着色器源码（vibrancy blur、SDF lens、7 频段色散、AppleGlass-17 面色与边缘、金属融合、auto contrast）。所有玻璃表面都走唯一的 `agGlassFaceToneTinted` 面色：角色 tint（rgb + alpha）并入由 clarity 驱动的 AppleGlass veil，不再有独立的 tint overlay 通道。

## 光学定义

### LiquidGlass

`LiquidGlass` 是唯一材质描述符：`blurRadius`、`saturation`、`tintColor`、SDF 折射（`refractionHeight` / `refractionAmount`）、`depthEffect`、`chromaticAberration`、`interactive` 与 `role`（AppleGlass-17 边缘始终强制启用）。流式修饰符对应 SwiftUI：`tint`、`interactive`、`blur`、`lens`、`strokeRotation`、`stroke`、`withRole`。

预设：`LiquidGlass.Regular`、`Clear`、`Overlay`、`PillLens`、`Identity`、`prominent(tint)`。

### GlassSurfaceRole

12 个标准角色：`DesktopWidget`、`Chrome`、`Sidebar`、`ContextMenu`、`Popover`、`Modal`、`Toast`、`ControlLens`、`TabBar`、`Toolbar`、`Inspector`、`InputGlass`。

每个角色包含生成端点（模糊区间、浅/深遮罩区间、RGB、折射、饱和度、圆角）。`resolve(clarity, isDark, appearsActive, reduceTransparency)` 返回 `ResolvedGlassSurface`，与 Windows `GlassSurfaceRole::resolve` 1:1 对齐。

### LiquidSquircleShape

唯一玻璃形状，支持四角独立半径与连续平滑（`smoothing = -1f` 内凹曲线）。构造器接受 `CornerSize` 或 `Dp`：

```kotlin
LiquidSquircleShape(24.dp)
LiquidSquircleShape(topStart = 20.dp, topEnd = 20.dp, bottomEnd = 0.dp, bottomStart = 0.dp)
```

### GlassShadow / GlassDefaults

`GlassShadows.Regular` / `Float` 使用标准 7.5dp 轻盈环境阴影。`GlassDefaults` 保留几何与 overspill 常量（`CornerRadius`、`Smoothing = 1f`、`SourceDensity`、`NoiseCoefficient = 0f`、`Overspill`）。

## 标准 Token

`glass-native/glass-core/src/tokens.rs` 是唯一真源，Android 读取生成文件：

```powershell
python tools/sync_design_contract.py
python tools/sync_design_contract.py --check
```

生成文件：`glassui-material/src/commonMain/kotlin/top/yukonga/glassui/kmp/material/internal/GlassTokensGenerated.kt`。`LiquidGlassTokens` 与 `GlassSurfaceRole` 直接引用它。

## 已移除旧 API

`GlassStyle(s)`、`GlassMaterial(s)`、`GlassColorLayer`、`GlassColorBlendMode`、`GlassShape`、`EdgeStroke(s)`、`GlassEdgeStrokes`、`Modifier.edgeStroke`、`TiltLight` 与旧轮廓 uniform 均已删除。请使用 `LiquidGlass`、`LiquidSquircleShape`、`GlassSurfaceRole` 与 `Modifier.glassEffect`；边缘高光/两侧黑线由 `LiquidGlass.strokeEnabled` 或 `stroke = Boolean` 控制。

## 相关页面

- [玻璃表面](./glass)
- [外观与 Token](../components/glass/glassappearance)
