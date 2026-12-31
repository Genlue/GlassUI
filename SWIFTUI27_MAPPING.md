# SwiftUI 27 ↔ 糅合液态玻璃组件库（Android / Windows KMP）三端映射规范

> 目标：后续产品采用**统一后端 + 三端 UI** 架构：
> - **macOS**：直接使用原生 **SwiftUI 27**（Liquid Glass）
> - **Android**：使用本仓库 KMP 糅合组件库（Miuix 视觉语言 + LiquidTab 液态玻璃与悬浮语言），渲染走 Android AGSL
> - **KMP Desktop（Skiko）**：可选共享源码路径，复用同一套 `commonMain` 糅合组件库，渲染走 Skiko SkSL
> - **Windows 原生**：当前 Windows 交付主线是 `glass-native/`（纯 Rust + D3D11/D2D1/DirectWrite/DirectComposition + HLSL），与本文档规范 1:1 对齐；使用与映射见 [docs/WINDOWS_GLASSUI_SWIFTUI27.md](docs/WINDOWS_GLASSUI_SWIFTUI27.md)。KMP Desktop 仅作为同一份组件源码的补充运行路径，不是 Windows 的发布实现。

---

## 1. 核心设计原则（三端一致）

1. **玻璃仅用于悬浮铬层（Chrome），内容保持实体**：
   - 悬浮底栏（`TabView` / `GlassNavigationBar`）、侧边栏、顶栏悬浮按钮、悬浮工具栏、FAB、弹出菜单、对话框、底部弹层采用**液态玻璃**。
   - 正文列表、卡片（`Card`）、设置项（`Preference`）保持**高可读实体表面**。
2. **玻璃内非强调色前景必须独立自动反色**：
   - 未选中/非强调色图标与文字依据**各自正下方元素的真实亮度（含玻璃自身底色叠加）**，自动切换为高对比度的近黑或纯白。
   - 已选中/强调色元素（如当前 Tab、主按钮、Switch 开启态）**严格保持应用内强调色**，不参与自动反色。
3. **应用内强调色优先于操作系统主题色**：
   - macOS SwiftUI 27 默认极易在窗口、菜单、Toolbar、Sheet 或失焦状态下静默回退到系统强调色（System Settings → Appearance → Accent color）。
   - 三端必须统一读取后端下发的 `accentColorHex`（或用户软件内配置），严禁 macOS 端直接依赖系统默认主题色。

---

## 2. 材质与光学 Token 映射

| 概念 | SwiftUI 27（macOS） | 糅合组件库（Android AGSL / Windows SkSL） | 默认值 / 说明 |
| :--- | :--- | :--- | :--- |
| 标准玻璃 | `Glass.regular` | `LiquidGlass.Regular` / `GlassSurfaceRole.Chrome` | 通用 `Regular`：`blur = 4 dp`, `saturation = 1.5x`, 无角色遮罩默认 `White` / `#211F26 @ 24%`；`Chrome` 角色（由生成表给出）：`blur 0–5 dp`, 浅/深遮罩 `80%`, RGB `#FFFFFF/#717171`, 折射 `12/6 dp`, 圆角 `26 dp`。统一叠加 `AppleGlass-17` 高光与两侧黑线（`0°` 垂直）；边缘为强制项，核心不再暴露 `strokeEnabled` / 组件 `stroke` 开关 |
| 极清玻璃 | `Glass.clear` | `LiquidGlass.Clear` | `blur = 2 dp`, `saturation = 1.35x`, `tint = White @ 12%`, 折射 `10/10 dp` |
| 弹层玻璃 | `.sheet` / `.popover` 系统液态层 | `LiquidGlass.Overlay` / `GlassSurfaceRole.Modal` / `Popover` | 通用 `Overlay`：`blur = 8 dp`, `saturation = 1.5x`；`Modal`：`blur 8–22 dp`, 遮罩浅 `44–90%` / 深 `46–92%`, 折射 `8/3 dp`, 圆角 `20 dp`；`Popover`：`blur 5–18 dp`, 遮罩浅 `30–84%` / 深 `32–86%`, 折射 `10/4 dp`, 圆角 `25 dp` |
| 激活态透镜 | 交互态系统折射放大透镜 | `LiquidGlass.PillLens` / `GlassSurfaceRole.ControlLens` | 按压/拖动放大（`PillPressScale = 1.392857`）、`10/14 dp` SDF 折射、`0.5` 七频段色散；`ControlLens` 角色 `0 dp` 模糊、遮罩 `50%`、折射 `14/10 dp`、圆角 `32 dp` |
| 无玻璃态 | `Glass.identity` | `LiquidGlass.Identity` | 无模糊、无折射、无描边 |
| 强调染色 | `.tint(color)` | `LiquidGlass.tint(color)` | 覆盖主操作/FAB/选中态色相 |
| 交互反馈 | `.interactive(_:)` | `LiquidGlass.interactive(enabled)` | 开启按压缩放与镜面高光响应 |
| 窗口失焦态 | `@Environment(\.appearsActive)` | `LocalAppearsActive`（Android 真实 `onWindowFocusChanged` 接线） | 失焦时柔和镜面高光（`×0.45`）与底色（`×0.85`），**不改变强调色色相** |
| 连续圆角 | `RoundedRectangle(cornerRadius:style:.continuous)` / `Capsule` | `LiquidSquircleShape`（四角独立半径；`smoothing = -1` 使用 AppleGlass-17 圆角场） | 与 Windows `nativeGlassRoundedField` / AGSL `agRoundedField` 同一场；满半径方形/胶囊退化为真圆，面板保留连续圆角。容器内选中/按压态用 `LiquidGlassTokens.concentricRadius(outer, inset)`（内半径 = 外半径 − inset，并夹到内层短边一半），不再写死内层圆角 |
| 悬浮阴影 | 系统液态环境阴影 | `GlassShadows.Float` | `radius = 7.5 dp`, 浅色 `0.055f` / 深色 `0.065f` |
| 全局通透度 | SwiftUI 27 液态外观通透度（Windows `glass_clarity` / `reduce_transparency` / `appears_active`） | `GlassUITheme(clarity, reduceTransparency, appearsActive)` → 三个 CompositionLocal + `LiquidGlass.resolveForEnvironment` | 全应用**唯一**外观入口：`clarity` `0f..1f` 控制玻璃浓淡；角色玻璃按 `GlassSurfaceRole.resolve` 的端点曲线解析（与 Windows 12 角色表逐项一致），通用玻璃按 `resolveClarityBlur/Tint` 缩放；`reduceTransparency` 折叠为实体哑光并关闭模糊/折射/描边（强制边缘的唯一例外）；`appearsActive=false` 柔化高光/遮罩。表由 `glass-core/src/tokens.rs` 生成，不重复叠加。 |

---

## 3. 组件与修饰符 1:1 映射表

| 功能 | SwiftUI 27（macOS） | 糅合组件库（`miuix-glass`） | 关键差异与对齐点 |
| :--- | :--- | :--- | :--- |
| 任意视图加玻璃 | `.glassEffect(_:in:isEnabled:)` | `Modifier.glassEffect(glass, shape, backdrop, isEnabled)` | 同样要求绑定形状（默认胶囊 `CircleShape`） |
| 玻璃分组协调容器 | `GlassEffectContainer(spacing:)` | `GlassEffectContainer(spacing, backdrop) { ... }` | 共享单一背景采样上下文与统一间距；页面场景用 `GlassScene(pageContent, overlayContent)` 分槽，overlay 不进入页面 backdrop |
| 悬浮底栏 / Tab | `TabView`（Liquid Glass 胶囊） | `GlassNavigationBar` | `56 dp` 胶囊、宽 `items * 76 dp`（上限 `380 dp`）、`CombinedBackdrop` 按压折射放大胶囊 |
| 侧边导航栏 | `NavigationSplitView` Sidebar | `GlassNavigationRail` | 展开/收起过渡与失焦联动 |
| 圆形玻璃按钮 | `Button { ... }.buttonStyle(.glass)` | `GlassIconButton` | 默认 44 dp、图标 20 dp、Chrome 角色、强制 AppleGlass-17 边缘与共享按压弹簧；非强调色图标自动反色，无障碍输出单个带标签可点击节点 |
| 主强调悬浮按钮 | `Button { ... }.buttonStyle(.glassProminent)` | `GlassFloatingActionButton` | 读取 `MiuixTheme.colorScheme.primary`，禁用自动反色 |
| 悬浮工具栏 | `.toolbar` 液态玻璃组 | `GlassFloatingToolbar` | `10 dp` 环境阴影 + 胶囊造型 |
| 分段 / 药丸标签 | `Picker(.segmented)` / 胶囊 Tab | `GlassSegmentedTabRow` / `GlassTabRow` | 未选中标签自动反色，选中态保持强调色 |
| 顶栏模糊栏 | `.scrollEdgeEffectStyle` | `GlassTopBlurBar` / `GlassTopAppBar` | 统一磨砂顶部模糊栏（已取消金字塔模糊），悬浮胶囊按钮严格压在模糊栏**上方**，底部渐变模糊全局关闭；栏上方胶囊必须采样 `LocalGlassChromeBackdrop`（页面 + 毛玻璃栏的合成结果），不能采样原始页面 backdrop，否则会出现胶囊压在模糊栏上却折射出未模糊内容的错位。顶栏返回 / 更多 / 加号统一为 44 dp `GlassIconButton`（20 dp 图标、水平省略号），按钮材质始终显示，只切换 backdrop 采样 |
| 开关与滑块 | `Toggle(.switch)` / `Slider` | `GlassToggle` / `Switch`（经 `ProvideGlassSwitch` 全局接管）/ `GlassSlider` | `8 dp` 加粗滑条；静止态纯白实体胶囊，按压/拖拽瞬间通过自包含 `trackBackdrop` 折射轨道呈现 `AppleGlass-17` 放大透镜 |
| 矢量图标 | SF Symbols | `MiuixIcons.Symbol`（`GlassSymbols` 薄门面） | 统一使用 `miuix-icons-symbol` 可变符号库；禁止 Emoji / Unicode 符号及第二套手绘图标系统 |
| GPU 融球容器 | `GlassEffectContainer(spacing:)` | `GlassFusionContainer` | 基于 `META_FUSION_SHADER` 多项式 `smin` 实时融合（最多 8 个胶囊/圆角矩形），附 `AppleGlass-17` 边缘高光与两侧黑线 |
| 对话框 / 弹层 / 气泡 | `.alert` / `.sheet` / `.popover` / `Menu` | `glassDialogSurface` / `glassBottomSheetSurface` / `GlassPopover` / `GlassSheet` / `GlassAlert` / `GlassDropdownField` / `GlassIconMenu` | 统一的 AppleGlass 弹层与菜单体系；旧 `GlassPopup*` / `GlassDropdown*` 已删除 |
| 右键 / 长按上下文菜单 | `.contextMenu { ... }` | `GlassContextMenu` | 图标、快捷键提示、分割线、`destructive` 红色豁免反色 |
| 全局命令面板 | Spotlight / `Cmd+K` 启动器 | `GlassCommandPalette` | 实时筛选、方向键/回车/Esc、强调色高亮选中项 |
| 悬浮轻提示条 | 自定义液态 Toast Banner | `GlassToast` / `GlassToastHost` | 消息与图标自动反色，操作按钮保持应用内强调色 |
| 悬浮提示气泡 | `.help(_:)` / Popover Hint | `GlassTooltip` / `GlassTooltipBox` | Desktop 悬停延迟 + Android 长按触发，文本自动反色 |
| 三栏分屏 + 检视面板 | `NavigationSplitView` + `.inspector` | `GlassSplitView` / `GlassInspector` / `GlassSplitHandle` | 悬浮 AppleGlass 侧栏/检视栏 + 实体主内容区，双侧可拖拽并按 min/max 宽度约束，折叠动画可共存 |
| 表格 | `Table`（排序、多选） | `GlassTable` | 数值感知可排序表头、全选/多选复选框、原始行号选择与无障碍状态 |
| 取色器 | `ColorPicker` / `Color` 面板 | `GlassColorPicker` | 8 预设、HSV 饱和/明度面板、色相/透明度滑杆、可编辑 Hex（RGB/RGBA）、吸管点选色板（仅色板/当前调色板采样，不申请 MediaProjection 全屏取色） |
| 响应式工具栏 | `.toolbar` 自动溢出 | `GlassToolbarOverflowMenu` | 按可用宽度自动折叠，尾部 `pinnedTailCount` 项固定 |
| 统一按压物理 | 系统交互按压 | `rememberGlassPressProgress` / `Modifier.glassPress` | 105 ms 最短保持 + 0.085 压缩深度 + 弹性回弹，所有按钮/胶囊/工具栏共享 |
| **前景自动反色** | SwiftUI 27 自适应液态前景 | `Modifier.liquidAutoContrastContent(backdrop, glassTint, enabled, isDarkTheme)` | **9 点圆盘 GPU 采样**叠加 `24%` 玻璃底色，转换为线性光计算 WCAG 相对亮度：**浅色模式** `L ≈ 0.175`（深色卡片稳定翻白），**深色模式**轻度偏白 `L ∈ [0.22, 0.26]`（亮白元素透出时清晰翻黑），无 CPU 回读 |

---

## 4. 前景自动反色实现约束

在 `miuix-glass` 中，[LiquidAutoContrast.kt](file:///c:/Users/25659/Desktop/Project/GlassUI/miuix/miuix-glass/src/commonMain/kotlin/top/yukonga/miuix/kmp/glass/LiquidAutoContrast.kt) 使用 `BlendMode.DstIn` + `LIQUID_AUTO_CONTRAST_SHADER`：

1. **按元素独立判定**：例如底栏中 `Home` 位于白色卡片上时显示**近黑**，同一底栏的 `TextStyle` / `Settings` 位于深栗色卡片上时独立显示**纯白**；即便在**深色主题下**，只要某图标正下方滚过纯白图片/卡片，也会实时反色为**近黑**。
2. **图标与文字各自独立**：`LiquidNavTabContent` 对 `Icon` 和 `Text` 分别套用，徽章（`badge`）放在外层不参与反色以保持提示红点鲜艳。
3. **强调色豁免**：选中态 Tab、`GlassFloatingActionButton` 等强调色元素必须设置 `enabled = false`。
4. **KMP Desktop/Skiko 与 Android 完全一致**：`AUTO_CONTRAST_SHADER` 使用展开的 9 次采样（无循环、`uniform float4`），在 Android AGSL 与 Desktop/Windows Skiko SkSL 下零差异运行；Windows 原生 `glass-native` 的 `AUTO_CONTRAST_PS`（HLSL）采用同一 9 点采样算法与阈值（`AUTO_CONTRAST_LIGHT_LOW/HIGH`），三端判定一致。

---

## 5. 【重要】macOS SwiftUI 27 防止强调色被系统主题色覆盖

在 macOS 上，以下 **5 个常见陷阱**会导致 SwiftUI 27 忽略软件内强调色、改用系统设置里的蓝色/多色主题：

### 陷阱 1：依赖 `Assets.xcassets/AccentColor` 或 `Info.plist`
- **错误**：只在 Asset Catalog 配置静态 `AccentColor` 或留空，运行时切换软件内强调色完全无效，系统控件仍走 macOS 系统强调色。
- **正确**：在软件内维护可变的 `@Observable final class AppThemeStore`，统一持有后端下发的 `accentColor: Color`。

### 陷阱 2：只在一个子视图写 `.tint(...)`，遗漏 WindowGroup / Sheet / Popover / Toolbar
- **正确**：在 **`WindowGroup` 根视图** 和 **每一个独立呈现宿主**（`.sheet`、`.popover`、`.inspector`、独立 `Settings` 场景、菜单栏 `MenuBarExtra`）上都显式注入：

```swift
@main
struct MyApp: App {
    @State private var theme = AppThemeStore()

    var body: some Scene {
        WindowGroup {
            RootContentView()
                .environment(theme)
                // 1) 强制覆盖全窗口 SwiftUI 27 控件与 TabView 强调色
                .tint(theme.accentColor)
                // 2) 兼容仍读取 legacy accentColor 的 AppKit 桥接控件
                .environment(\.appAccentColor, theme.accentColor)
        }

        Settings {
            SettingsView()
                .environment(theme)
                .tint(theme.accentColor)
        }
    }
}
```

### 陷阱 3：`.glassEffect` 与 `.buttonStyle(.glassProminent)` 未显式传 `.tint`
- **错误**：只写了 `.buttonStyle(.glassProminent)` 或 `.glassEffect(.regular.interactive())`，在 macOS 27 上部分系统按钮会读取系统 controlTint。
- **正确**：显式绑定应用强调色：

```swift
// 主操作按钮（对应 GlassFloatingActionButton）
Button(action: submit) {
    Image(systemName: "plus")
}
.buttonStyle(.glassProminent)
.tint(theme.accentColor)

// 自定义强调态液态胶囊（对应 Modifier.glassEffect）
Text("Active")
    .glassEffect(.regular.tint(theme.accentColor.opacity(0.86)).interactive(), in: .capsule)

// 弹层必须再次声明 .tint，避免新呈现层脱离根作用域
.sheet(isPresented: $showSheet) {
    SheetContent()
        .environment(theme)
        .tint(theme.accentColor)
}
```

### 陷阱 4：窗口失焦（`appearsActive == false`）时被系统灰化丢失品牌识别
- macOS 27 失焦窗口默认会将部分原生铬层大幅淡出或灰化。
- **推荐策略**（与 Android/Windows `LocalAppearsActive` 一致）：
  - 允许高光与环境阴影柔化（模拟 `0.45x` 镜面强度）；
  - 通过自定义 `foregroundStyle(isSelected ? theme.accentColor.opacity(appearsActive ? 1.0 : 0.72) : .primary)` 保留软件内强调色色相，而不是完全变成无色灰。

### 陷阱 5：AppKit 桥接视图（如 `NSColor.controlAccentColor`）
- 如 macOS 端局部使用 `NSViewRepresentable`（列表选中高亮、搜索框光标、滚动条），**不要**使用 `NSColor.controlAccentColor`；统一传入 `NSColor(theme.accentColor)`。
- 在 `Info.plist` 中**不要**依赖 `NSAccentColorName` 驱动动态换色（它仅支持静态编译期资源名）。

---

## 6. 统一后端 → 三端主题配置契约（建议 Schema）

```json
{
  "colorMode": "system",
  "accentColorHex": "#7C4DFF",
  "followSystemAccent": false,
  "glassEnabled": true,
  "glassClarity": 0.5,
  "glassBlurDp": 4.0,
  "glassTintAlpha": 0.24,
  "reduceTransparency": false,
  "appearsActive": true,
  "autoContrastForeground": true
}
```

| 字段 | Android / Windows（KMP） | macOS（SwiftUI 27） |
| :--- | :--- | :--- |
| `colorMode` | `ThemeController` (`Light`/`Dark`/`System`) | `.preferredColorScheme(...)` |
| `accentColorHex` | 覆盖 `MiuixTheme.colorScheme.primary`（默认与 Monet 模式均生效） | `theme.accentColor` + 全场景 `.tint(theme.accentColor)` |
| `followSystemAccent` | 默认 **`false`**（仅显式开启时启用 Monet/壁纸取色） | 默认 **`false`**（严禁静默覆盖软件内强调色） |
| `glassClarity` | `GlassUITheme(clarity)` → `LocalGlassClarity`（默认 `0.5`）；`0..1` 同时缩放模糊半径与遮罩 alpha | 同级全局外观状态；映射系统 Liquid Glass 外观档位 |
| `glassBlurDp` / `glassTintAlpha` | `LiquidGlassTokens` / `LiquidGlass`（基准模糊与基准遮罩，最终值由 `glassClarity` 缩放） | 对应系统 `Glass.regular` / `Glass.clear` 档位映射 |
| `reduceTransparency` | `GlassUITheme(reduceTransparency)` → `LocalReduceTransparency`；实体哑光降级 | 系统 Reduce Transparency 无障碍设置 |
| `appearsActive` | `GlassUITheme(appearsActive)` → `LocalAppearsActive`；Android `MainActivity` 由 `onWindowFocusChanged` 真实驱动 | `@Environment(\.appearsActive)` |
| `autoContrastForeground` | `Modifier.liquidAutoContrastContent` | SwiftUI 27 自适应液态前景 |

---

## 7. 预设强调色对照表（与 Demo 设置页同步）

| 名称 | Hex | Android / Windows | macOS SwiftUI |
| :--- | :--- | :--- | :--- |
| Default | 系统默认蓝 (`#3482FF`) | `seedIndex = 0` | `Color(hex: "#3482FF")` |
| Blue | `#3482FF` | `seedIndex = 1` | `Color(hex: "#3482FF")` |
| Green | `#36D167` | `seedIndex = 2` | `Color(hex: "#36D167")` |
| Purple | `#7C4DFF` | `seedIndex = 3` | `Color(hex: "#7C4DFF")` |
| Yellow | `#FFB21D` | `seedIndex = 4` | `Color(hex: "#FFB21D")` |
| Orange | `#FF5722` | `seedIndex = 5` | `Color(hex: "#FF5722")` |
| Pink | `#E91E63` | `seedIndex = 6` | `Color(hex: "#E91E63")` |
| Teal | `#00BCD4` | `seedIndex = 7` | `Color(hex: "#00BCD4")` |
