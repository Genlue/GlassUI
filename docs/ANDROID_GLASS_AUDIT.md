# 安卓端 GlassUI 对齐审计 — 三轮迭代与最终验收

> 审计对象：`miuix/` 工作区（Android/KMP fork，上游 `compose-miuix-ui/miuix` @ `07186eb`）、`android-overlay/` 导出源码、`glass-native/` Windows 光学真源与 [SWIFTUI27_MAPPING.md](../SWIFTUI27_MAPPING.md) 三端规范。
> 目标：以唯一 **LiquidGlass / AppleGlass-17** 管线对齐 SwiftUI 27 的视觉、透视与外观状态语义，并在 Windows `glass-native` 与 SwiftUI 27 之间逐组件核对差异。
> 状态：2026-12-31 完成三轮全组件排查迭代；测试、构建、MuMu 真机与 8 状态视觉回归全部通过，根仓库与嵌套 `miuix/` 仓库均已提交。

---

## 0. 最终验收摘要

| 项目 | 结果 |
| --- | --- |
| 统一光学核心 | 唯一 `LiquidGlass` + `glassEffect` / `glassPanel`；Fusion、导航、控件与弹层均汇入同一解析路径 |
| 强制 AppleGlass-17 边缘 | 核心不再暴露 `strokeEnabled` / `stroke()` 开关；非 identity 表面一律绘制高光、两侧黑线与环阴影，除无 backdrop 的 fallback（现也叠加 AppleGlass overlay）和 runtime shader 不可用的平台降级外，只有无障碍「降低透明度」可将其降级为哑光 |
| 顶栏按钮规范 | Catalog 返回 / 更多 / 加号，首页 Tune / More，图标页 Search，下拉刷新、返回按钮：统一 `GlassIconButton` 44dp、图标 20dp、Chrome 角色、同阴影/折射/按压回弹 |
| 命名 | 应用 ID `com.glassui.gallery`、标签 `GlassUI`、`rootProject.name = GlassUI`、`GlassUITheme`、`com.glassui.gallery.MainActivity`、补丁 `glassui-modifications.patch`；上游 vendored 模块名与包名保留（见 §5） |
| 外观状态 | `GlassUITheme(clarity, reduceTransparency, appearsActive)`；Android 真实窗口焦点驱动 `appearsActive`；设置页可切换降低透明度与失焦柔化预览 |
| 通透度 | `resolveClarityTint` 低端不再强制 0.18 下限；`Color.Transparent` 在任意 clarity 下保持透明；0–1 区间连续且单调，Fusion 不再重复解析 clarity/tint |
| 角色 | 12 个 `GlassSurfaceRole` 从 Rust 真源生成；组件按 Windows 角色表映射；库内移除中文 label，由 Catalog 本地化显示实时矩阵 |
| 场景采样 | `GlassScene(pageContent, overlayContent)` 两槽 API：overlay（模糊栏/弹层）不进入 backdrop，杜绝顶栏按钮采样到自身 |
| 测试 / 构建 | `:miuix-glass:desktopTest` **161 项全绿**、`:miuix-material:desktopTest` **4 项全绿**；`:example:android:assembleDebug` 成功，APK 15,401,513 bytes（`GlassUI-v1.1.0(5)-debug.apk`）；`:docs:demo:compileKotlinWasmJs` 通过 |
| MuMu 验收 | `emulator-5556`（Android 15，1080×1920 @480dpi，包 `com.glassui.gallery.debug`）安装/启动成功；8 状态基线 **8/8 PASS，`mismatch_ratio = 0.0`** |
| 导出同步 | `sync_glass_tokens.py --check` → `Token parity OK`；`sync_android_overlay.py --check` → `Overlay parity OK: 110 files`；补丁 1,505,422 bytes |

---

## 1. 用户提出的三项问题：闭环证据

### 1.1 玻璃割裂 / 漏用 AppleGlass-17 高光与两侧黑线

- **核心层**：`LiquidGlass` 删除 `strokeEnabled` 字段与 `.stroke(enabled)` 方法；`ResolvedLiquidGlass.strokeEnabled = !reduceTransparency`，identity 表面不绘制；`resolveForEnvironment` 对所有非 identity 玻璃强制启用边缘。
- **Modifier 层**：`Modifier.glass()`、`Modifier.glassPanel()` 删除 `stroke` 参数，边缘在绘制链内无条件执行；`glassEffect` 统一走同一管线。
- **组件层**：全部组件（TopAppBar、TabRow、NavigationBar、NavigationRail、Dialog、BottomSheet、FloatingToolbar、SearchOverlay、IconButton、FAB、Button 等）的 `stroke: Boolean` 参数与 `Defaults.buttonStroke()/stroke()` 辅助函数已删除；相关调用点与测试迁移到强制边缘语义。
- **自绘 backdrop**：`GlassControls.kt` 三处自定义 `drawBackdrop`、`GlassNavigationBar` 的自定义绘制、`GlassFusionContainer` 的 `META_FUSION_SHADER` 均无条件调用 `appleGlassEdgeEffect` / 内置 AppleGlass 高光、黑线、环阴影（`if (true)` 之类的门控也已清理）。
- **常显按钮**：`GlassButtonSurface` 的 `surfaceFactor` 恒为 1，按钮材质不再随滚动从玻璃切换为素色；滚动只改变 backdrop 采样，不切换材质。`autoContrast` 仍由滚动进度门控，避免顶部静止时反色遮罩让图标“消失”。
- **例外与限制**：`reduceTransparency`（无障碍降低透明度）按设计把表面降为哑光并移除模糊/折射/边缘；这不是可选降级开关。无 backdrop 的 fallback 现已叠加 AppleGlass overlay 边缘；设备不支持 runtime shader 时 fallback 只能使用方向性高光渐变（无法精确绘制两侧黑线）。内容卡片（`GlassFormSection`/`GlassCard`）不是玻璃，不在该规则内。

### 1.2 顶部按钮尺寸未对齐

- Catalog 顶栏：返回、更多、命令面板三颗全部为 `GlassIconButton(size = 44.dp)`，图标统一 20dp；`GlassToolbarOverflowMenu` 新增 `trigger` 参数并默认 `actionSize = 44.dp`，使用同一 `GlassIconButton` 作为触发器，不再使用自建 `Box.size(38.dp)`。
- 其余页面顶栏：首页 Tune / More、图标页 Search、下拉刷新 Refresh、`BackNavigationIcon` 全部统一 20dp 图标与 44dp `GlassIconButton`。
- 更多图标统一为水平省略号（`GlassSymbols.More` 旋转 90°，首页 `MiuixIcons.Symbol.More` 加 `rotationZ = 90f`），与 iOS 27 顶栏一致。
- **真机证据**：`uiautomator` 层级中三个顶部按钮语义边界均为 `132×132 px`（44dp @3x；外层含阴影 144×144 px），均为 `clickable=true` 且各有唯一 `contentDesc`：`返回`、`更多操作`、`打开命令面板`。溢出菜单三项（全屏演示 / 分享面板 / 通知横幅）可见，菜单项边界位于屏幕安全区内（12dp 边距）。截图：[mumu-overflow-menu-open.png](android-audit/mumu-overflow-menu-open.png)、[mumu-home-dark.png](android-audit/mumu-home-dark.png)。

### 1.3 残留 `miuix` 命名

- 应用身份：`BuildConfig.APPLICATION_ID = com.glassui.gallery`，应用标签 `GlassUI`，`rootProject.name = GlassUI`，`MainActivity` 位于 `com.glassui.gallery` 包，APK 名 `GlassUI-v1.1.0(5)-debug.apk`。
- 自有 API：`MiuixGlassTheme` → `GlassUITheme`；`ColorPickerSection` 的 `miuixColor` → `glassAccentColor`；`GlassTheme.kt` 旧文件已移除。
- 工具链：补丁文件名 `glassui-modifications.patch`；`tools/sync_android_overlay.py` 的 `MIUIX` → `ANDROID_SOURCE`，改为相对固定上游 base commit 做 diff；文档/README 同步改名。
- **保留的 vendored 上游标识**（有意保留并在 README/UPSTREAM 说明）：上游模块目录 `miuix-*`、包名 `top.yukonga.miuix.*`、`MiuixTheme` / `MiuixIcons.Symbol`、嵌套仓库目录 `miuix/`。这是为了保持与 `compose-miuix-ui/miuix` 的可 patch 兼容，不代表 GlassUI 自有命名残留；GlassUI 自有应用、入口、主题、文件与变量已全部泛化。

---

## 2. 三轮迭代记录

### 第 1 轮 — 机制、数值与命名基线

- **通透度数值 bug**：`resolveClarityTint` 低端原用 `coerceAtLeast(0.18f)`，会在低 clarity 时凭空抬高 tint、造成非单调与反跳；现改为 `baseTint.alpha * 0.45f`，显式 `Color.Transparent` 在任意 clarity 保持透明。
- **消除重复解析**：`GlassFusionContainer` 改为调用 `glass.resolveForEnvironment(...)`，不再自行重复 clarity/tint。
- **可回归的数值契约**：`GlassTokenParityTest` 新增 4 项断言：12 角色端点与中点、0–1 连续/单调扫描、低 alpha tint 单调、ad-hoc blur 单调（8-bit 颜色量化处容差 0.005），当时测试从 154 → 159。
- **动效补全**：Dropdown/ColorPicker 箭头旋转；FilterChips 背景色过渡 + 选中 scale 1.04；Pagination 宽度与颜色过渡；Table 表头色/排序箭头/选中行背景；Stepper ± 按压背景；IconButton 共享弹簧缩放；ListRow 按压背景；Breadcrumb 按压缩放与语义；TabBarAccessory 按压 + `AnimatedContent`。
- **命名清理**：完成 §1.3 的 GlassUI 泛化与包/应用改名。

### 第 2 轮 — 与 Windows / SwiftUI 27 逐组件对齐

- **角色映射**：NavigationBar / TabRow / SegmentedTabRow / TabBarAccessory → `TabBar`；NavigationRail / SplitView sidebar → `Sidebar`；FloatingToolbar / GlassMenuBar → `Toolbar`；GlassButton（Glass / GlassActionButtons）与图标按钮 → `Chrome`；CommandPalette / Tooltip / 选择器 popup → `Popover`；ContextMenu → `ContextMenu`；Sheet / Alert / Confirmation → `Modal`；Toast / NotificationBanner → `Toast`；SearchOverlay 默认 → `InputGlass`；SplitView inspector → `Inspector`。
- **角色自检矩阵**：Catalog 新增 12 角色实时通透度矩阵（模糊 dp、遮罩 alpha、折射 dp 均由 `role.resolve(...)` 计算），真机截图 [mumu-role-matrix.png](android-audit/mumu-role-matrix.png)。
- **新增 `GlassButtonStyle.Bordered`** 中性描边胶囊，补齐 Windows 按钮层级。
- **强制 AppleGlass-17 边缘**：完成 §1.1 的核心、Modifier、组件与自绘路径清理，并更新顶栏测试为“始终玻璃、只切采样”的语义。
- **顶栏统一**：完成 §1.2 的 44dp / 20dp 规范与水平省略号。
- **场景采样 API**：`GlassScene` 改为 `pageContent` / `overlayContent` 两槽，新增 `GlassSceneSharesOneBackdropWithPageAndOverlay` 测试；同步 `glass.md` / `zh_CN/guide/glass.md` 示例。

### 第 3 轮 — 细节、可访问性与最终回归

- **控件按压物理**：`GlassIconButton` 改用共享 `rememberGlassPressProgress`（0.06 深度弹簧）；FAB 保留自身 0.10 缩放并通过 `pressScaleDepth = 0f` 避免双重缩放；TabBarAccessory 播放/下一首同样按压缩放。
- **可访问性节点修正**：`GlassIconButton` 采用 `clickable(...).clearAndSetSemantics { contentDescription; role = Role.Button; onClick { ... } }`，顶部按钮从“可点击空节点 + 子描述节点”整合为单个带标签的按钮节点；首页、图标页、下拉刷新、返回、底部弹窗、文档 demo 的图标均把描述移到参数上，子图标 `contentDescription = null`。同步修复 `GlassNavigationRail` 折叠按钮描述被 `clearAndSetSemantics` 清理的问题，NavigationRail 三个回归测试恢复通过。
- **弹层定位**：`GlassContextMenu` 改为自定义 `PopupPositionProvider`：12dp 屏幕边距、按 layoutDirection 与 anchor 右对齐、上下自动避让；修复菜单贴右边缘无圆角留白的问题。
- **本地化**：`GlassDatePicker` 新增 `weekdayLabels` / `monthTitle` / `previousMonthLabel` / `nextMonthLabel`；`GlassMultiDatePicker` 新增 `weekdayLabels` / `headerText`；`GlassTimePicker` 新增 `hourLabel` / `minuteLabel`。库默认英文保持中立，Catalog 传中文，真机验证显示 `2026年12月`、星期 `日 一 二 三 四 五 六`、时间标签 `时` / `分`（[mumu-date-picker-zh.png](android-audit/mumu-date-picker-zh.png)）。
- **界面简洁性**：删除全部描边开关及默认 helper；`GlassSurfaceRole` 移除中文 label（库不绑定 locale，Catalog 自建中文映射）；顶栏统一为三颗同规格玻璃圆钮；弹层统一 12dp 安全边距；相关文档、测试与示例同步。
- **最终回归**：重建安装 APK，刷新 8 张 MuMu 基线后再做不带 `--update` 的独立复跑，8/8 PASS 且 `mismatch_ratio = 0.0`。

---

## 3. 与 Windows `glass-native` / SwiftUI 27 的对比结论

| 维度 | Windows / SwiftUI 27 参考 | Android GlassUI 现状 | 处置 / 剩余差异 |
| --- | --- | --- | --- |
| 光学核心 | Rust 真源 + HLSL（10 段 AppleGlass 效果链） | `LiquidGlass` 解析 + AGSL/Skiko RuntimeShader，同一套 token 与角色端点 | 已对齐；AGSL 为运行时 shader，不支持 shader 的设备走同一 `resolveForEnvironment` 的 Solid 回退 |
| 边缘 | AppleGlass-17 高光 + 两侧黑线 | 强制边缘，无开关；仅 reduceTransparency 移除 | 已对齐（用户指控项） |
| 采样对象 | D3D11 每帧 backbuffer / SwiftUI 场景 backdrop | Compose `LayerBackdrop` + `GlassScene` 页面/覆盖两槽 + `CombinedBackdrop` | 语义对齐；机制不同，详见 §4 限制 |
| 颜色 / 遮罩 | 12 角色端点、统一灰遮罩、失焦 ×0.45 高光 / ×0.85 底色 | 同一 Rust 真源生成；clarity 0–1 连续、低端透明不被抬高 | 已对齐；8-bit 量化容差已在测试中说明 |
| 按钮 | 常规 / 玻璃 / 着色 / 描边 / 降级；圆钮统一 | 新增 `Bordered`；Glass/GlassActionButtons/Chrome；IconButton 44dp | 已对齐 |
| 顶栏 | 悬浮玻璃栏 + 圆形 Chrome 按钮 | 全部 44dp `GlassIconButton`、20dp 图标、水平省略号、始终玻璃 | 已对齐 |
| 导航 | Windows 桌面 `TrafficLights` / `HistoryNavCapsule` / `DockedSidebar`；SwiftUI 27 `TabView` 悬浮胶囊 | 移动端 `GlassNavigationBar`（TabBar 角色）、`GlassNavigationRail`（Sidebar，可折叠/拖拽）、`GlassSplitView` | 桌面专属窗口控件不移植到手机；移动端等价物已覆盖 |
| 弹层 | `GlassPopover` / `GlassSheet` / `GlassAlert` / `GlassContextMenu` / `Toast` | `GlassPopover` / `GlassSheet` / `GlassAlert` / `GlassConfirmationDialog` / `GlassContextMenu` / `GlassToast`；popup 角色 Popover/Modal/Toast | 已对齐 |
| 吸管 | Windows 全屏取色 | `GlassColorPicker` 吸管模式点选预设色板/当前调色板 | **有意差异**：不申请 MediaProjection，零权限、任意设备可用 |
| macOS 原生 | SwiftUI 27 规范 + 映射文档 | 无独立 macOS 工程 | 规范已定义；本次只对 Android 端做实现与验收 |

---

## 4. 动效、采样、颜色与通透度复查结论

- **动效**：全部交互控件具备按压/选中/展开反馈，使用 `GlassMotion` 的阻尼弹簧/内容淡入淡出；按钮与列表按压不阻塞点击语义；FAB 不与共享缩放叠加；箭头、分页、表格排序均为双向动画。
- **采样对象与位置**：页面玻璃采样 `LocalGlassSceneBackdrop`（页面内容槽）；顶栏胶囊采样 `LocalGlassChromeBackdrop`（页面 + 模糊栏合成结果），避免采样到自身；`GlassNavigationBar` 用 `CombinedBackdrop(page, tabsBackdrop)`；弹层和溢出菜单采样页面 backdrop 而非其自身；`GlassScene` 不把 overlay 放入页面 backdrop，防自采样测试覆盖。
- **颜色**：解析链唯一；自动反色（auto-contrast）随滚动进度门控并采样真实 backdrop，未滚动时使用主题 ink；选中日期/text 在强调色上按亮度取黑/白，避免对比度不足；失焦态按规范调整高光/底色不改色相。
- **通透度 / 模糊区间**：0–1 连续、单调；12 角色各自区间由 token 生成；`GlassFusionContainer` 使用 `resolveForEnvironment`，`resolveClarityTint` 低端强制值已移除；Reduce Transparency 作为唯一降级状态在 8 状态基线中单独覆盖。
- **简洁性**：玻璃只保留 AppleGlass-17 一种边缘表现；过期材质、形状、描边、弹层体系与双手写顶栏均已删除；顶栏仅三颗同规格按钮；库 API 不再暴露多余描边/降级参数；文档同步无残留 `stroke` 参数表。

---

## 5. 验证记录（2026-12-31）

| 验证 | 命令 / 结果 |
| --- | --- |
| Token 漂移 | `python tools/sync_glass_tokens.py --check` → `Token parity OK` |
| Overlay 漂移 | `python tools/sync_android_overlay.py --check` → `Overlay parity OK: 110 files` |
| 桌面测试 | `cd miuix; .\gradlew.bat :miuix-glass:desktopTest --console=plain` → **161 tests completed, 0 failed**；`:miuix-material:desktopTest` → **4 tests completed, 0 failed** |
| Android 构建 | `.\gradlew.bat :example:android:assembleDebug --console=plain` → **BUILD SUCCESSFUL**；产物 `GlassUI-v1.1.0(5)-debug.apk`，15,401,513 bytes |
| 文档示例 | `.\gradlew.bat :docs:demo:compileKotlinWasmJs --console=plain` → 成功 |
| 安装 / 启动 | `adb -s emulator-5556 install -r ...` 成功；`com.glassui.gallery.debug/.MainActivity` 冷启动正常 |
| 顶栏无障碍 | UI dump：`返回`、`更多操作`、`打开命令面板` 三个节点 `clickable=true`、各唯一 `content-desc`、语义 132×132 px；溢出菜单三项可见且带边距 |
| 选择器本地化 | 真机滚动验证 `时`、`分`、`2026年12月` 与中文星期显示 |
| 角色矩阵 | 真机显示「分角色通透度矩阵（统一滑杆驱动）」与 12 角色模糊/遮罩/折射实时数值（[截图](android-audit/mumu-role-matrix.png)） |
| 视觉回归 | 先 `--update` 生成 8 张基线，再不带 `--update` 复跑 → **8/8 PASS，全部 `mismatch_ratio = 0.0`**；报告 `docs/android-audit/latest-visual-regression.json` |
| 基线 | `docs/android-baselines/mumu-5556/01-home-light.png` … `08-catalog-inactive-window.png` |

产物：

- APK：`miuix/example/android/build/outputs/apk/debug/GlassUI-v1.1.0(5)-debug.apk`
- 补丁：`android-overlay/glassui-modifications.patch`（110 个源文件）
- 证据截图：`docs/android-audit/mumu-home-dark.png`、`mumu-overflow-menu-open.png`、`mumu-role-matrix.png`、`mumu-date-picker-zh.png`、`mumu-color-picker-open.png`
- 视觉基线：`docs/android-baselines/mumu-5556/`

---

## 6. 已知限制（明确不夸大）

1. **采样机制**：Android 使用 Compose `LayerBackdrop`（Skia/AGSL 离屏层）而非 Windows D3D11 每帧 backbuffer；视觉与状态语义按同一规范实现，但渲染管线不同，截图只在 MuMu Android 15（1080×1920）上做过 8 状态基线，不等于跨所有 GPU 的像素级一致性。
2. **吸管**：仅采样预设色板/当前调色板，不是 Windows 式全屏取色（不申请 MediaProjection）。
3. **桌面专属组件**：`TrafficLights`、`HistoryNavCapsule`、`DockedSidebar` 属于 Windows 桌面窗口语言，不移植到 Android；Android 以悬浮导航栏、可折叠导航轨与分栏等价。
4. **macOS 原生**：SwiftUI 27 仅有规范与映射文档，没有独立可运行的 macOS 工程；本次未新增。
5. **上游 vendored 命名**：`miuix-*` 模块、`top.yukonga.miuix.*` 包、`MiuixTheme`、`MiuixIcons.Symbol` 与嵌套仓库目录 `miuix/` 保留，以维持对上游的可 patch 性；GlassUI 自有的应用/入口/主题/文件/变量已泛化。
6. **无障碍边缘例外**：`reduceTransparency` 会按平台无障碍规范移除边缘/模糊/折射，这是唯一允许的例外；其余所有非 identity 玻璃表面边缘强制存在。

---

## 7. 2026-12-31 追加：Windows 圆角算法与同心圆角逻辑移植

### 7.1 单一圆角场（AppleGlass-17）

- Android 的 `LiquidSquircleShape`（默认 `smoothing = -1f`）不再使用 LiquidTab 的三次贝塞尔近似，改为直接采样 Windows `nativeGlassRoundedField` / AGSL `agRoundedField` 的同一个 AppleGlass-17 圆角场。KMP 用自适应弦长（初始 16 条外角射线、最多 8 次加密、每轮以 2px 弦长为限、20 次二分求根）生成轮廓；`smoothing == 0f` 仍保留精确圆形圆角，正值保留旧的向外三次曲线。
- **满半径即真圆**：对 44dp 方形按钮（R=22dp）该场在 `R=minHalf` 时 curvature=1，边界化简为 `|pt|=R` 的真圆，不再产生 1.053R 的超椭圆「方圆」。`GlassCornerGeometryTest.fullRadiusLiquidSquircleOutlineIsACircle` 以 720 个采样点断言 132px 轮廓的半径落在 66±0.5px；`LiquidSquircleCornerTest` 在 0–90° 的 15° 步进上断言场边界为圆。
- **轮廓与光学同源**：AGSL `LENS_SHADER` / `DISPERSION_SHADER` 现在注入 `APPLE_GLASS_EDGE_HELPERS`，用 `agRoundedField` 同时取 SDF 与法线（替换原先单独的 `sdRoundedRect` / `gradSdRoundedRect` + 1.5× 半径近似）；AppleGlass-17 边线 shader 原本已使用该场。Android 端至此与 Windows 主路径一致，轮廓、折射、高光、阴影使用同一个圆角场。
- 轮廓不再依赖 `LiquidGlassTokens.CornerSmoothing` 的 1.18R 外扩；这正是满半径方形按钮此前成为 1.053R 超椭圆的根因。`GlassTabRowDefaults.shape()` 等显式 `smoothing=0f` 的胶囊仍保持圆弧，符合 Windows 的 D2D 胶囊 / segmented track。

### 7.2 容器内同心圆角（选中/按压态跟随容器）

- 复用并强化 `LiquidGlassTokens.concentricRadius(outerRadius, inset, innerMinDimension)`（与 Windows `concentric_radius = (outer - inset).clamp(0, min(w,h)/2)` 同式），新增 `glassConcentricShape(outerRadius, inset)` 供 Compose 形状使用。
- 已接入：`GlassContextMenu` 选中/悬停行 = `cornerRadius − 6dp`；`GlassCommandPalette` 选中行 = `cornerRadius − 10dp`；`GlassPicker` 菜单（ContextMenu 角色半径 21.8dp）+ 选中行 = 半径 − 6dp；`GlassNumberPicker` 当前值高亮 = 18−5dp；`GlassWheelPicker` 中心高亮 = 18−8dp；`GlassDatePicker` 月份导航按钮 = 22−10dp；`GlassMenuBar` 展开项 = Toolbar 17dp − 3dp；`GlassNavigationBar` resting lens = TabBar 26dp − `innerPad`，按压 lens 展开到 `min(h/2, ControlLens 32dp)`。
- **外层角色半径**：ContextMenu 菜单 21.8dp、menu popup 21.8dp、CommandPalette 25dp、Popover 25dp、Sheet/Alert/Confirmation/BottomSheet 20dp、FloatingToolbar 默认 17dp、TabBarAccessory 26dp；`GlassButton` 与 `GlassControlGroup` 全样式改用 Chrome 角色形状（满半径仍按 AppleGlass 场退化为圆/胶囊）。
- 选中态/按压态不再使用写死的 12/14dp 或 CircleShape，而是随外层 `cornerRadius` 或角色半径变化；修改外层半径时内层自动重算，形状本身继续把半径夹到内层短边一半（与 Windows 的 `.clamp(0, row.h*0.5)` 一致）。

### 7.3 追加验证

| 验证 | 结果 |
| --- | --- |
| `:miuix-material:desktopTest` | **4 tests completed, 0 failed**（新增 2 项圆角场/同心半径测试） |
| `:miuix-glass:desktopTest` | **161 tests completed, 0 failed**（新增 `GlassCornerGeometryTest` 2 项） |
| `:example:android:assembleDebug` | **BUILD SUCCESSFUL**；`GlassUI-v1.1.0(5)-debug.apk`，15,401,513 bytes |
| `:docs:demo:compileKotlinWasmJs` | 成功 |
| Token / Overlay | `Token parity OK`；`Overlay parity OK: 110 files`；补丁 1,505,422 bytes |
| MuMu 视觉回归 | 新 APK 安装后 `--update` 刷新 8 张基线，再独立复跑 → **8/8 PASS，全部 `mismatch_ratio = 0.0`**；顶部三颗按钮在 [03-catalog-light.png](android-baselines/mumu-5556/03-catalog-light.png) 与 [04-catalog-dark.png](android-baselines/mumu-5556/04-catalog-dark.png) 中均为真圆 |

说明：圆的轮廓采用自适应折线逼近 AppleGlass 场（非解析贝塞尔闭式），新增测试约束 66px 轮廓误差 <0.5px；共享最小圆角半径以下的直角矩形仍由同一场退化为直角。

---

## 8. 2026-12-31 追加：组件可用性审计与展示页去场景化

- 逐组件审计结果见 [ANDROID_COMPONENT_AUDIT.md](ANDROID_COMPONENT_AUDIT.md)：顶层 `Glass*` composable 115 个 + 泛型 `GlassVirtualGrid` + `GlassActionButtons` 对象，全部列出 SwiftUI 27 对应、点击/手势入口、动效状态与只读属性。
- 移除 iOS 专属场景/非组件：`GlassDynamicIslandBanner`、`GlassNavigationStackDemo`、`GlassDesktopWidget`、`GlassTabBarAccessory`、`GlassShareSheet`、`GlassPhotosPicker`、`GlassFileImporter` 以及 `GlassActionButtons.SignInButton`。分享、照片、文件选择明确为应用/平台流程，不再假装成组件。
- `LiquidGlassCatalogPage` 重写为按组件类别组织的通用目录：移除账户头、TipKit 场景、iOS 设置复刻（飞行/无线局域网等）、灵动岛、Control Center/Swift Charts 文案与所有风格参数矩阵。所有可见占位文案改为「选项 1」「按钮 1」「说明文字」等；MainPage 改为「组件目录 / 按钮、输入、选择、弹层与导航」。设置页仍保留实际功能标签（如“降低透明度”）。
- 交互与动效补齐：`GlassDropZone` 新增可选 `onClick`；`GlassDatePicker` / `GlassMultiDatePicker` 选中单元、`GlassHeatmapChart` 选中单元、`GlassEditModeBar` 删除状态、`GlassMenuBar` 激活项新增颜色过渡。所有展示页按钮/菜单/弹层均绑定真实回调。
- 验证：`:miuix-glass:desktopTest` 161 项、`:miuix-material:desktopTest` 4 项全绿；`:example:android:assembleDebug` 与 `:docs:demo:compileKotlinWasmJs` 成功；最终 APK `GlassUI-v1.1.0(5)-debug.apk`（15,401,513 bytes）；MuMu 8 状态基线刷新并独立复跑 8/8 PASS（`mismatch_ratio = 0.0`）。

---

## 9. 2026-12-31 追加：返回键、菜单动效与边缘 fallback 修复（更正记录）

用户指出的三个漏检均属实，原因与修复如下：

1. **左上角返回按钮**：正常从首页进入目录时 `Navigator.pop()` 可用；但用 `shot_page=catalog` 直接启动（视觉回归/调试也使用这种方式）时 back stack 只有一项，`pop()` 是空操作。现在返回按钮在 `backStackSize() > 1` 时 pop，否则 `replace(Route.Main)`；MuMu 上直接启动目录后点击返回已验证能回到首页。
2. **右上角展开菜单动效**：`GlassIconButton` 的按压缩放本身是有效的（按住截图实测按钮外接框从 130×132px 缩到 124×124px）；真正缺少的是 **弹出菜单打开动画**：`GlassContextMenu` 在 Popup 首次组合时使用 `AnimatedVisibility(visible = true)`，没有首帧 0→1 过渡。已改为 `MutableTransitionState` 驱动 enter/exit，并让 Popup 保留到退出动画结束；`GlassToolbarOverflowMenu` 的默认触发器也统一改为 `GlassIconButton`（与目录顶栏相同的按压/边缘/无障碍节点），`GlassDropdown` 的菜单补充 0→1 展开进度。
3. **某面板边缘没有高光 / 之前的说法不准确**：此前“所有玻璃都强制 AppleGlass-17 边缘，仅 Reduce Transparency 移除”的说法 **过于绝对**。完整 AppleGlass-17 shader 只在 `glassEffect`/`glass`/`glassPanel` 的 backdrop 采样路径执行；当 `backdrop == null`（未提供页面 backdrop 的 popover、菜单、picker 等）或 runtime shader 不可用时，fallback 只画纯色/普通边框，`GlassIconButton`/FAB 的无 backdrop 分支甚至绕过 `glassPanel`，因此面板会没有 AppleGlass 高光/两侧黑线。
   - 修复：新增 `glassFallbackEdge`，在无 backdrop 的 `glassEffect` / `glassPanel` / `glass` fallback、`GlassButtonSurface`、`GlassButton` Glass 样式、`GlassControlGroup` 与 `GlassNavigationBar` fallback 上叠加 AppleGlass-17 overlay shader（`drawLiquidBloomStroke` / `APPLE_GLASS_EDGE_OVERLAY_SHADER`）。
   - 修复：目录页整体由 `GlassEffectContainer(backdrop = pageBackdrop)` 包裹，未显式传 backdrop 的弹层/菜单/picker 现在会采样页面 backdrop，进入真正的玻璃路径而不是纯色 fallback。
   - 仍存在的例外：`reduceTransparency` 按无障碍规范移除边缘；设备不支持 runtime shader 时，fallback 边缘只能退化为方向性高光渐变，无法绘制精确的 AppleGlass-17 两侧黑线。这是平台/图形能力限制，不是组件级开关。
   - 另：`GlassFormSection`、`GlassCard`、`GlassListRow` 等是实底内容/表单面板，不是玻璃表面，本来就不应带 AppleGlass 高光与两侧黑线；只有顶栏、浮层、菜单、弹窗等 chrome 才是玻璃。

### 追加验证

- 修复了 `GlassBottomSheetSurfaceTest` 的 fallback 颜色断言：由于边缘现在强制覆盖 rim，采样点从 8px/1px 边缘移到 interior（60px），以区分“填充色”与“AppleGlass 边缘”。
- `:miuix-glass:desktopTest` **161 项**、`:miuix-material:desktopTest` **4 项**全绿；`:example:android:assembleDebug` 成功；APK **`GlassUI-v1.1.0(5)-debug.apk`（15,401,513 bytes）**；MuMu 8 状态基线刷新后独立复跑 **8/8 PASS，`mismatch_ratio = 0.0`**。
- 真机验证：正常导航与 `shot_page=catalog` 直接启动两种情况下返回键均可回退；打开目录 popover 后可看到页面 backdrop 采样的玻璃面板与 AppleGlass-17 高光边缘（[mumu-popover-open.png](android-audit/mumu-popover-open.png)）。
- Overlay 同步：**110 files**，补丁 **1,505,422 bytes**；Token parity OK。
- 提交：嵌套 `miuix/` = `3f79257`；根仓库在本轮文档更新后提交。
