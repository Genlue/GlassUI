# 外观与 Token

## 唯一根入口

`GlassUITheme` 是唯一的应用级外观入口，对应 Windows `ThemeConfig`：

```kotlin
GlassUITheme(
    clarity = appState.glassClarity,                 // 0f 最通透 .. 0.5f Regular .. 1f 最浓色
    reduceTransparency = appState.glassReduceTransparency,
    appearsActive = windowFocused && !appState.glassSimulateInactive,
) { AppContent() }
```

- `clarity` 通过 `LiquidGlass.resolveForEnvironment` 统一缩放模糊与遮罩。
- `reduceTransparency` 将表面降级为实体哑光，并移除模糊、折射、描边（这是强制 AppleGlass 边缘的唯一无障碍例外）。
- `appearsActive = false` 将高光柔化至 `0.45x`、遮罩降至 `0.85x`，不改变强调色色相。
- Android `MainActivity` 通过真实 `onWindowFocusChanged` 更新 `appearsActive`；设置页提供「降低透明度」与「失焦柔化预览」。

## Token 单一真源

`glass-native/glass-core/src/tokens.rs` 是唯一光学 Token 表，Android 通过脚本镜像生成：

```powershell
python tools/sync_glass_tokens.py          # 重新生成 GlassTokensGenerated.kt
python tools/sync_glass_tokens.py --check  # 漂移即失败（CI 门禁）
```

生成文件位于 `glassui/glassui-material/src/commonMain/kotlin/top/yukonga/glassui/kmp/material/internal/GlassTokensGenerated.kt`。`LiquidGlassTokens` 与 12 角色 `GlassSurfaceRole` 直接消费该生成表，Android 不再维护第二份手写角色表。

### 12 个语义角色

`DesktopWidget`、`Chrome`、`Sidebar`、`ContextMenu`、`Popover`、`Modal`、`Toast`、`ControlLens`、`TabBar`、`Toolbar`、`Inspector`、`InputGlass`。

每个角色包含 `blurMinDp..blurMaxDp`、浅/深色遮罩区间、RGB、折射端点、饱和度端点与圆角。`GlassSurfaceRole.resolve(clarity, isDark, appearsActive, reduceTransparency)` 与 Windows `GlassSurfaceRole::resolve` 数学一致。

## 圆角

`LiquidSquircleShape`（默认 `smoothing = -1f`）采用 AppleGlass-17 圆角场——与 Windows `nativeGlassRoundedField`、AGSL `agRoundedField` 同一数学。满半径方形/胶囊退化为真圆，较小半径面板保留 Apple 连续圆角；AGSL lens/dispersion 与 AppleGlass-17 边线用同一场计算轮廓和法线，剪裁与光学不会漂移。

圆角容器内的表面使用 `glassConcentricShape(outerRadius, inset)`：内层圆角 = 外半径 − inset，并夹到内层短边的一半（`LiquidGlassTokens.concentricRadius`，与 Windows `concentric_radius` 完全一致）。上下文菜单行、命令面板行、选择器高亮、菜单栏项与 TabBar lens 都遵循此规则；外层半径或 inset 改变时内层形状自动重算。

## 统一按压物理

所有非 identity 玻璃表面都保留 AppleGlass-17 高光与两侧黑线（不再暴露 `strokeEnabled` 开关）。有 backdrop 采样的效果路径运行完整 AppleGlass-17 shader；没有采样 backdrop 的表面（例如宿主未提供 backdrop 的弹层）也会通过 `glassFallbackEdge` 绘制 AppleGlass 边缘 overlay。只有「降低透明度」会移除边缘；设备不支持 runtime shader 时，fallback 边缘退化为方向性高光渐变（只有高光、没有精确的 AGSL 两侧黑线），这是平台限制，不是组件开关。所有交互玻璃共享 `rememberGlassPressProgress`：105ms 最短保持、默认 0.085 压缩深度、弹性 `pressUp` 回弹；驱动 `glassEffect`、`GlassButton`、`GlassIconButton`、`GlassToolbarOverflowMenu`、`Modifier.glassPress` 与控件透镜。

## MuMu 视觉回归

Android 示例支持确定性启动参数（`shot_page`、`shot_dark`、`shot_clarity`、`shot_reduce`、`shot_inactive`），覆盖 8 个状态：

```powershell
python tools/android_visual_regression.py --serial emulator-5556 --update   # 更新基线
python tools/android_visual_regression.py --serial emulator-5556          # 对比验证
```

基线位于 `docs/android-baselines/mumu-5556/`，最新报告写入 `docs/android-audit/latest-visual-regression.json`；对比会裁掉状态栏、允许轻微抗锯齿/时钟差异，失败时生成红色 diff 叠加图。

## 无障碍

交互控件暴露 `Role`、`selected` / `stateDescription` 与本地化 `contentDescription`。`GlassTooltipBox` 朗读提示文本，表头/单元格暴露排序与选择状态，分栏手柄暴露拖拽描述，取色滑杆暴露 `ProgressBarRangeInfo`。
