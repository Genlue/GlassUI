# SwiftUI 27 ↔ 糅合液态玻璃组件库（Android / Windows KMP）三端映射规范

> 目标：后续产品采用**统一后端 + 三端 UI** 架构：
> - **macOS**：直接使用原生 **SwiftUI 27**（Liquid Glass）
> - **Android**：使用本仓库糅合组件库（Miuix 视觉语言 + LiquidTab 液态玻璃与悬浮语言）
> - **Windows（Desktop JVM / Skiko）**：复用同一套 KMP `commonMain` 糅合组件库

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
| 标准玻璃 | `Glass.regular` | `LiquidGlass.Regular` | `blur = 4 dp`, `saturation = 1.5x`, `tint = White/Dark #211F26 @ 24%`, 外圈折射 `12/10 dp`, 双峰高光 `-45°` |
| 极清玻璃 | `Glass.clear` | `LiquidGlass.Clear` | `blur = 2 dp`, `saturation = 1.35x`, `tint = White @ 12%`, 折射 `10/10 dp` |
| 弹层玻璃 | `.sheet` / `.popover` 系统液态层 | `LiquidGlass.Overlay` | `blur = 8 dp`, `saturation = 1.5x`, `tint = 34%–40%`, 折射 `12/10 dp` |
| 激活态透镜 | 交互态系统折射放大透镜 | `LiquidGlass.PillLens` | 按压/拖动 `1.39x` 放大、`10/14 dp` 折射、`0.5` 七频段色散、青/粉焦散、`+90°` 双峰高光 |
| 无玻璃态 | `Glass.identity` | `LiquidGlass.Identity` | 无模糊、无折射、无描边 |
| 强调染色 | `.tint(color)` | `LiquidGlass.tint(color)` | 覆盖主操作/FAB/选中态色相 |
| 交互反馈 | `.interactive(_:)` | `LiquidGlass.interactive(enabled)` | 开启按压缩放与镜面高光响应 |
| 窗口失焦态 | `@Environment(\.appearsActive)` | `LocalAppearsActive` | 失焦时柔和镜面高光（`×0.45`）与底色（`×0.85`），**不改变强调色色相** |
| 连续圆角 | `RoundedRectangle(cornerRadius:style:.continuous)` / `Capsule` | `LiquidSquircleShape` / `GlassShape` | 内凹超椭圆连续曲线（`smoothing = -1f`） |
| 悬浮阴影 | 系统液态环境阴影 | `GlassShadows.Float` | `radius = 10 dp`, 浅色 `0.19f` / 深色 `0.14f` |

---

## 3. 组件与修饰符 1:1 映射表

| 功能 | SwiftUI 27（macOS） | 糅合组件库（`miuix-glass`） | 关键差异与对齐点 |
| :--- | :--- | :--- | :--- |
| 任意视图加玻璃 | `.glassEffect(_:in:isEnabled:)` | `Modifier.glassEffect(glass, shape, backdrop, isEnabled)` | 同样要求绑定形状（默认胶囊 `CircleShape`） |
| 玻璃分组协调容器 | `GlassEffectContainer(spacing:)` | `GlassEffectContainer(spacing, backdrop) { ... }` | 共享单一背景采样上下文与统一间距 |
| 悬浮底栏 / Tab | `TabView`（Liquid Glass 胶囊） | `GlassNavigationBar` | `56 dp` 胶囊、宽 `items * 76 dp`（上限 `380 dp`）、`CombinedBackdrop` 按压折射放大胶囊 |
| 侧边导航栏 | `NavigationSplitView` Sidebar | `GlassNavigationRail` | 展开/收起过渡与失焦联动 |
| 圆形玻璃按钮 | `Button { ... }.buttonStyle(.glass)` | `GlassIconButton` | 非强调色图标自动反色 |
| 主强调悬浮按钮 | `Button { ... }.buttonStyle(.glassProminent)` | `GlassFloatingActionButton` | 读取 `MiuixTheme.colorScheme.primary`，禁用自动反色 |
| 悬浮工具栏 | `.toolbar` 液态玻璃组 | `GlassFloatingToolbar` | `10 dp` 环境阴影 + 胶囊造型 |
| 分段 / 药丸标签 | `Picker(.segmented)` / 胶囊 Tab | `GlassSegmentedTabRow` / `GlassTabRow` | 未选中标签自动反色，选中态保持强调色 |
| 顶栏滚动边缘 | `.scrollEdgeEffectStyle` | `GlassTopAppBar` | 顶部高斯金字塔渐变模糊（`[32,18,8,2,0] dp`），折叠态标题/副标题在滚动覆盖内容时自动反色，**底部渐变模糊全局关闭** |
| 对话框 / 弹层 / 气泡 | `.alert` / `.sheet` / `.popover` | `glassDialogSurface` / `glassBottomSheetSurface` / `GlassPopup` | `8 dp` 清透液态模糊 + 实体 `GlassCard` 保障文字可读性 |
| 右键 / 长按上下文菜单 | `.contextMenu { ... }` | `GlassContextMenu` | 图标、快捷键提示、分割线、`destructive` 红色豁免反色 |
| 全局命令面板 | Spotlight / `Cmd+K` 启动器 | `GlassCommandPalette` | 实时筛选、方向键/回车/Esc、强调色高亮选中项 |
| 悬浮轻提示条 | 自定义液态 Toast Banner | `GlassToast` / `GlassToastHost` | 消息与图标自动反色，操作按钮保持应用内强调色 |
| 悬浮提示气泡 | `.help(_:)` / Popover Hint | `GlassTooltip` / `GlassTooltipBox` | Desktop 悬停延迟 + Android 长按触发，文本自动反色 |
| 三栏分屏 + 检视面板 | `NavigationSplitView` + `.inspector` | `GlassSplitView` / `GlassInspector` | 悬浮玻璃侧栏/检视栏 + 实体主内容区，宽屏桌面端首选 |
| **前景自动反色** | SwiftUI 27 自适应液态前景 | `Modifier.liquidAutoContrastContent(backdrop, glassTint, enabled, isDarkTheme)` | **9 点圆盘 GPU 采样**叠加 `24%` 玻璃底色，转换为线性光计算 WCAG 相对亮度：**浅色模式** `L ≈ 0.175`（深色卡片稳定翻白），**深色模式**轻度偏白 `L ∈ [0.22, 0.26]`（亮白元素透出时清晰翻黑），无 CPU 回读 |

---

## 4. 前景自动反色实现约束

在 `miuix-glass` 中，[LiquidAutoContrast.kt](file:///c:/Users/25659/Desktop/Project/GlassUI/miuix/miuix-glass/src/commonMain/kotlin/top/yukonga/miuix/kmp/glass/LiquidAutoContrast.kt) 使用 `BlendMode.DstIn` + `LIQUID_AUTO_CONTRAST_SHADER`：

1. **按元素独立判定**：例如底栏中 `Home` 位于白色卡片上时显示**近黑**，同一底栏的 `TextStyle` / `Settings` 位于深栗色卡片上时独立显示**纯白**；即便在**深色主题下**，只要某图标正下方滚过纯白图片/卡片，也会实时反色为**近黑**。
2. **图标与文字各自独立**：`LiquidNavTabContent` 对 `Icon` 和 `Text` 分别套用，徽章（`badge`）放在外层不参与反色以保持提示红点鲜艳。
3. **强调色豁免**：选中态 Tab、`GlassFloatingActionButton` 等强调色元素必须设置 `enabled = false`。
4. **Windows（Skiko）完全一致**：`AUTO_CONTRAST_SHADER` 使用展开的 9 次采样（无循环、`uniform float4`），在 Android AGSL 与 Desktop/Windows SkSL 下零差异运行。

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
  "glassBlurDp": 4.0,
  "glassTintAlpha": 0.24,
  "autoContrastForeground": true
}
```

| 字段 | Android / Windows（KMP） | macOS（SwiftUI 27） |
| :--- | :--- | :--- |
| `colorMode` | `ThemeController` (`Light`/`Dark`/`System`) | `.preferredColorScheme(...)` |
| `accentColorHex` | 覆盖 `MiuixTheme.colorScheme.primary`（默认与 Monet 模式均生效） | `theme.accentColor` + 全场景 `.tint(theme.accentColor)` |
| `followSystemAccent` | 默认 **`false`**（仅显式开启时启用 Monet/壁纸取色） | 默认 **`false`**（严禁静默覆盖软件内强调色） |
| `glassBlurDp` / `glassTintAlpha` | `LiquidGlassTokens` / `LiquidGlass` | 对应系统 `Glass.regular` / `Glass.clear` 档位映射 |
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
