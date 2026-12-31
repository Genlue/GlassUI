# Android / KMP GlassUI 对齐审计 — SwiftUI 27 清理与最终验收

> 验收日期：2026-12-31。当前 Android 交付不包含动态取色（Monet）、FAB、悬浮工具栏、命令面板、Toast 等 SwiftUI 27 不存在的组件；库、示例、构建模块和文档统一使用 GlassUI / Glass 命名。

## 1. 当前验收摘要

| 项目 | 结果 |
| :--- | :--- |
| 光学核心 | 单一 AppleGlass-17 核心：`LiquidGlass` + `glassEffect`，强制高光与两侧黑线；无 runtime shader 时的 fallback 通过 `glassFallbackEdge` 绘制 overlay 边缘（高光渐变，不能精确还原两侧黑线） |
| 组件范围 | 81 个唯一顶层 `Glass*` 函数（87 个声明，含重载）；完整清单见 [ANDROID_COMPONENT_AUDIT.md](ANDROID_COMPONENT_AUDIT.md) |
| 测试 | `:glassui-glass:desktopTest` **159 项全绿**；`:glassui-material:desktopTest` **4 项全绿**（0 失败、0 跳过） |
| 构建 | `:example:android:assembleDebug`、`:docs:demo:compileKotlinWasmJs` 成功 |
| 产物 | `GlassUI-v1.1.0(6)-debug.apk`（14,958,439 bytes） |
| 模拟器 | MuMu Android 15 `emulator-5556`，1080×1920 @ 480 dpi；`com.glassui.gallery.debug` 安装并运行 |
| 视觉回归 | 刷新后独立复跑 8/8 PASS，全部 `mismatch_ratio = 0.0` |
| Token / Overlay | token parity OK；overlay 1460 个文件；补丁 6,312,961 bytes |
| 命名 | Gradle 模块 `glassui-*`、包 `top.yukonga.glassui.kmp`、`GlassTheme`、`GlassIcons.Symbol`、嵌套目录 `glassui/`；仅 Apache-2.0 版权声明与上游归属链接保留原项目名称 |

## 2. 本轮按 SwiftUI 27 清理的内容

### 2.1 删除的 Material / Android 专属能力

- **动态取色（Monet）**：删除 `ColorSchemeMode.Monet*`、`GlassTheme.isDynamicColor`、系统壁纸调色板读取、调色板风格/颜色规范（`ThemeColorSpec` / `ThemePaletteStyle`）、MaterialKolor 依赖及其映射文件；`ThemeController` 只保留 `System` / `Light` / `Dark`。
- **悬浮操作按钮** `GlassFloatingActionButton`：SwiftUI 以 `Button` + `.buttonStyle(.glassProminent)` 表达主操作，不提供独立 FAB 组件。
- **悬浮工具栏** `GlassFloatingToolbar`：SwiftUI 使用 `.toolbar` 语义，不提供可自由摆放的悬浮工具栏容器。
- 示例 `Scaffold` 中的 FAB / floatingToolbar 插槽、`AppState` 字段、设置页 7 个对应开关/位置/方向/样式项全部删除。
- 主题设置中的动态取色分组、预览取色计算、颜色页动态色板与 ColorPage 相关代码全部删除。

### 2.2 删除的非 SwiftUI 自定义组件与变体

- 整文件删除：`GlassFloatingActionButton.kt`、`GlassFloatingToolbar.kt`、`GlassCommandPalette.kt`、`GlassToast.kt`。
- 删除的顶层能力：`GlassCommandPalette`、`GlassToast` / `GlassToastHost`、`GlassTipView`、`GlassNotificationBanner`、`GlassCarousel`、`GlassNumericText`、`GlassStatusDot`、`GlassEditModeBar`、`GlassSectionIndexBar`、`GlassBadgeOverlay`、`GlassAvatar`、`GlassStatusBanner`、`GlassSkeleton`、`GlassFilterChips`、`GlassPagination`、`GlassAccordion`、`GlassCheckbox`、`GlassRadioGroup`、`GlassRangeSlider`、`GlassTickSlider`、`GlassVerticalSlider`、`GlassToggleButton`、`GlassKeyHint`、`GlassRating`、`GlassComboBox`、`GlassTokenField`、`GlassLabeledTextField`、`GlassActionButtons`、`GlassScrollbar`、`GlassBreadcrumbBar`、`GlassMenuBar`、`GlassSubmenu`。
- 组件库与受影响的文档/示例同步删除；文档中不再列出这些入口。此前删除的 iOS 场景（灵动岛、桌面小组件、共享/照片/文件选择器等）继续保持删除。

### 2.3 展示入口与文档

- `LiquidGlassCatalogPage` 重写为只使用当前保留组件的 SwiftUI 对齐目录；不再引用任何已删 API。
- 设置页不再出现「悬浮工具栏」「悬浮操作按钮」「莫奈动态取色」；目录不再出现命令面板、Toast、Checkbox、Rating 等入口。
- 中英文玻璃分类文档重写为当前 API；删除 FAB / 悬浮工具栏专页及文档 Demo；移除无效的旧侧栏链接；主题指南删除动态取色章节。
- 根 `README.md`、`SWIFTUI27_MAPPING.md` 和 `glassui/README.md` 更新到新命名，并移除已删组件的映射行。

## 3. 之前修复且仍然生效的交互 / 边缘修复

1. **返回按钮**：正常入栈时 `pop()`；`backStackSize <= 1`（例如 `shot_page=catalog` 直接启动）时 `replace(Route.Main)`。
2. **菜单进入退出动效**：`GlassContextMenu` 使用 `MutableTransitionState` 驱动 enter/exit；`GlassDropdown` 在 Popup 首次组合时把菜单展开进度从 0 带动到 1；`GlassToolbarOverflowMenu` 默认触发器使用 `GlassIconButton`。
3. **边缘 fallback**：无 backdrop 的 `glassEffect` / `glassPanel` / `glass` / `GlassButtonSurface` / `GlassButton` 玻璃样式 / `GlassControlGroup` / `GlassNavigationBar` fallback 叠加 `glassFallbackEdge`；目录页由 `GlassEffectContainer(backdrop = pageBackdrop)` 提供页面 backdrop。
4. **已知平台边界**：`reduceTransparency` 按无障碍规范移除边缘；设备不支持 runtime shader 时，fallback 只能绘制方向性高光渐变，无法精确还原 AppleGlass-17 两侧黑线。这是平台限制，不是可切换的组件选项。

## 4. 命名迁移（本轮）

- 目录：`glassui/`、`glassui-core/`、`glassui-ui/`、`glassui-preference/`、`glassui-material/`、`glassui-blur/`、`glassui-glass/`、`glassui-squircle/`、`glassui-icons-symbol/`、`glassui-nav/`、`glassui-window/`。
- 包：`top.yukonga.glassui.kmp.*`；主题 `GlassTheme`；图标 `GlassIcons.Symbol`；窗口/弹层类型（如 `GlassWindow`、`GlassPopupHost`）同步更名。
- 导出 overlay 为 1460 个 Kotlin 文件；补丁 6,312,961 bytes；`tools/sync_android_overlay.py` 改为使用 pathspec，避免大规模重命名触发 Windows 命令行长度限制。
- `LiquidTab/` 是独立应用，仍使用其已发布的旧坐标依赖；不在本次 Android GlassUI 模块与展示应用范围内。

## 5. 验证命令与结果

```powershell
cd glassui
.\gradlew.bat :glassui-glass:desktopTest :glassui-material:desktopTest :example:android:assembleDebug :docs:demo:compileKotlinWasmJs
```

- `:glassui-glass:desktopTest`：159 项，0 失败、0 跳过（两步动态颜色测试随 Monet 模式删除；导航颜色与底部面板测试改用标准主题断言）。
- `:glassui-material:desktopTest`：4 项，0 失败。
- `:example:android:assembleDebug`：成功；产物 `GlassUI-v1.1.0(6)-debug.apk`（14,958,439 bytes）。
- `:docs:demo:compileKotlinWasmJs`：成功。
- MuMu：安装 v6 APK；`tools/android_visual_regression.py --update` 后再次独立运行，8/8 PASS，`mismatch_ratio = 0.0`。
- `tools/sync_glass_tokens.py --check`：Token parity OK；`tools/sync_android_overlay.py --check`：Overlay parity OK: 1460 files。

## 6. 已知限制

- 保留的组件仍包含为 SwiftUI 语义提供适配的 wrapper（如 `GlassTabRow`、`GlassNavigationRail`、`GlassTabView`、`GlassSplitView`、`GlassToolbarOverflowMenu` 等），它们已在组件审计中逐项说明；不再保留 FAB、悬浮工具栏、Monet 与第三节所列非 SwiftUI 组件。
- `GlassFallbackEdge` 的无 shader 退化路径只提供高光渐变，见第 3 节。
- 代码格式化 `spotlessCheck` 仍存在既有的非自动修复项（主要是既有公开 API 的参数顺序、`Modifier.composed` 与属性命名规则）；本轮未改动这些公开签名，编译、测试和视觉验收均通过。
- `LiquidTab/` 独立应用未迁移；本审计的命名与组件范围仅覆盖 GlassUI 的 Android/KMP 模块、示例和文档。

## 7. 提交

- `glassui/`：`eed129d` — `library: align with SwiftUI 27 and rename to GlassUI`（version code 6）。
- 根仓库提交与导出 overlay 同步在本文件所在仓库提交中更新。
