# 外观与 Token

## 唯一根入口

`GlassUITheme` 是唯一的应用级外观入口，对应 Windows `ThemeConfig`：

```kotlin
GlassUITheme(
    clarity = appState.glassClarity,                 // 0f 最通透 .. 0.5f Regular .. 1f 最浓色
    reduceTransparency = appState.glassReduceTransparency,
    appearsActive = windowFocused && !appState.glassSimulateInactive,
    accent = appState.accentColor,                   // 可选：全 App 覆盖 GlassTheme primary
    isDark = isDark,                                 // 切换 GlassTheme 极性且不重置子树状态
) { AppContent() }
```

- `clarity` 通过 `LiquidGlass.resolveForEnvironment` 统一缩放模糊与遮罩。
- `reduceTransparency` 将表面降级为实体哑光，并移除模糊、折射、描边（这是强制 AppleGlass 边缘的唯一无障碍例外）。
- `appearsActive = false` 将高光柔化至 `0.45x`、遮罩降至 `0.85x`，不改变强调色色相。
- `accent`（可空）直接设置整个子树的颜色方案 `primary`；`GlassTheme` 包装层始终存在，因此切换 `isDark` / `accent` 会原位更新颜色，不会重建子树内的 `remember` / `ScrollState` / `TextFieldState`。
- Android `MainActivity` 通过真实 `onWindowFocusChanged` 更新 `appearsActive`；设置页提供「降低透明度」与「失焦柔化预览」。

### Android 系统栏（`SystemBarStyle`）

`GlassUITheme` 只负责应用内 Liquid Glass 的明暗极性，**不会**自动修改 Android 状态栏 / 导航栏图标深浅。宿主 `Activity` 需要通过 `androidx.activity.SystemBarStyle` 同步自己的明暗判断：

```kotlin
// MainActivity.onCreate
setContent {
    var isDark by remember { mutableStateOf(systemDark) }
    LaunchedEffect(isDark) {
        enableEdgeToEdge(
            statusBarStyle = if (isDark) {
                SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)
            } else {
                SystemBarStyle.light(
                    android.graphics.Color.TRANSPARENT,
                    android.graphics.Color.TRANSPARENT,
                )
            },
            navigationBarStyle = /* 同上 */,
        )
    }
    GlassUITheme(isDark = isDark) { AppContent() }
}
```

若应用跟随系统主题，可使用 `SystemBarStyle.auto(lightScrim, darkScrim, detectDarkMode)`。完整示例见 `example/android/src/main/kotlin/com/glassui/gallery/MainActivity.kt` 的 `systemBarStyle(colorMode)`。

## Token 单一真源

`glass-native/glass-core/src/tokens.rs` 是唯一光学 Token 表，Android 通过脚本镜像生成：

```powershell
python tools/sync_design_contract.py          # 重新生成契约与 GlassTokensGenerated.kt
python tools/sync_design_contract.py --check  # 漂移即失败（CI 门禁）
```

生成文件位于 `glassui/glassui-material/src/commonMain/kotlin/top/yukonga/glassui/kmp/material/internal/GlassTokensGenerated.kt`。`LiquidGlassTokens` 与 12 角色 `GlassSurfaceRole` 直接消费该生成表，Android 不再维护第二份手写角色表。

### 12 个语义角色

`DesktopWidget`、`Chrome`、`Sidebar`、`ContextMenu`、`Popover`、`Modal`、`Toast`、`ControlLens`、`TabBar`、`Toolbar`、`Inspector`、`InputGlass`。

每个角色包含 `blurMinDp..blurMaxDp`、浅/深色遮罩区间、RGB、折射端点、饱和度端点与圆角。`GlassSurfaceRole.resolve(clarity, isDark, appearsActive, reduceTransparency)` 与 Windows `GlassSurfaceRole::resolve` 数学一致。

## 圆角

`LiquidSquircleShape`（默认 `smoothing = -1f`）采用 AppleGlass-17 圆角场——与 Windows `nativeGlassRoundedField`、AGSL `agRoundedField` 同一数学。满半径方形/胶囊退化为真圆，较小半径面板保留 Apple 连续圆角；AGSL lens/dispersion 与 AppleGlass-17 边线用同一场计算轮廓和法线，剪裁与光学不会漂移。

圆角容器内的表面使用 `glassConcentricShape(outerRadius, inset)`：内层圆角 = 外半径 − inset，并夹到内层短边的一半（`LiquidGlassTokens.concentricRadius`，与 Windows `concentric_radius` 完全一致）。上下文菜单行、命令面板行、选择器高亮、菜单栏项与 TabBar lens 都遵循此规则；外层半径或 inset 改变时内层形状自动重算。

## 统一按压物理

所有非 identity 玻璃表面都走**唯一** AppleGlass-17 光学路径：高斯模糊 → SDF 折射 → `agGlassFaceToneTinted` 面色（角色 tint 的 rgb/alpha 并入 clarity 驱动的 veil，角色颜色与遮挡度与 clarity、暗色模式共同决定，不再有第二条平铺 tint / 直通路径）；裸 `LiquidGlass.Regular` 保持 `agGlassFaceTone` 默认面色。所有悬浮类角色（`Modal`、`Popover`、`ContextMenu`、`Toast`、`Toolbar`、`Chrome`、`TabBar`、`ControlLens`）共用同一中性灰 tint 族（亮 `#F2F2F7` / 暗 `#8E8E8E`），弹窗、表单、气泡、菜单与 Toast 都与其下方胶囊的灰一致，不再出现纯黑或纯白块。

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
