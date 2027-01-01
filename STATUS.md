# GlassUI 现状报告（2027-01-01 15:30）

- 仓库：`https://github.com/Genlue/GlassUI`，分支 `main`
- 当前提交：`c63b114`（本轮全部改动已提交并推送；本报告为紧随其后的文档提交）
- 结论一句话：**Windows 端主体可用、r8 收尾未完全验收；Android 端玻璃渲染当前处于半完成的迁移状态，视觉上“玻璃完全崩坏”，不可用。**

---

## 一、Android 端

### 1. 已落地并有测试/截图背书的成果
- Rounds 1–3（Antigravity）：声明式 + SwiftUI 27 重构，删除旧 dialog/top-app-bar 等遗留组件，补齐 Checkbox/RadioGroup/Toast 与 `.glassSheet/.glassAlert/.glassPopover/.glassContextMenu` 修饰符，按压动效统一为“按下先放大、松手回弹”，逐层 composited backdrop 采样。
- 第 3 轮收尾 5 项：`GlassUITheme` 明暗切换保状态 + `accent` 参数；Modal 磨砂与 Sheet Large 顶部留白；`+` 按钮继承 `MinLegibilityBlur`；Popover 紧凑内容收边；Toast `show` 参数顺序、`GlassTextField(placeholder)`、`GlassGauge(valueFormatter)`、`SystemBarStyle` 文档。当时 `:glassui-glass:desktopTest` 163 通过。
- 光学统一（“两套”质询修复）：删除 `useAppleFace` 双分支与 `TINT_OVERLAY_SHADER`，所有 role 统一走 AppleGlass-17 面 + 高斯模糊；Android token 由 `windows/glass-core/src/tokens.rs` 同步生成。
- 悬浮玻璃统一灰色系：Chrome / ContextMenu / Popover / Modal / Toast / ControlLens / TabBar / Toolbar 统一 `light 0xF2F2F7`、`dark 0x8E8E8E`，`sync_glass_tokens.py --check` 通过。
- 导航栏按压透镜下沉到图标/标签之下（Layers 重排，删除隐藏图标复制层与 `CombinedBackdrop`）。
- 设计语言：`GlassDesign.kt` 新增 `GlassSurfaceStyle`、`GlassType`、`GlassIconSize`、`GlassTopBar`（居中标题）；`GlassCard` 默认纯色（`Solid`），FormSection/GroupBox/Table/SplitView/Inspector 等内嵌面板改纯色；`GlassUITheme`/`theme` 字号字重抬升。当时 `:glassui-glass:desktopTest` **170 通过**、`:example:android:assembleDebug` 通过，截图见 `android/build/crops/design_*.png`。

### 2. 当前为什么“玻璃完全崩坏”（P0，未恢复）
光学修复子代理在 MuMu（Adreno 640 / GLES 3.2 / SDK 35）上做实机半径扫描，结论：

| 半径 | 采样结果（亮色 Popover 内） |
|---|---|
| r=0 / 仅 ColorFilter | 颜色正常 |
| r=8,10,12,18,20,22,24,26,28,30,34.5 | 全部 `[221~222, 223, 221, 243]`：**RGB 被清零为黑底、仅 alpha 被正确模糊** |

- 根因不是“大半径阈值”，而是这台 MuMu 上 HWUI 原生 `RenderEffect.createBlurEffect` 只要半径 > 0 就输出 **RGB=0、alpha 正确**；下游 AGSL 着色器再采样这层数据，就得到硬边灰色剪影/块状糊斑（第 4 轮空白测试里大量弹层撕裂即来源于此）。
- 子代理决定放弃原生 `RenderEffect` 模糊，改走 common `blur()`（AGSL 可分离 taps）路径，但**改动只做到一半就被积分中止**：
  - `android/glassui-blur/src/androidMain/.../LiquidBackdropBlur.android.kt` 里新增了 `agblur` 分支，但只有在系统属性 `debug.glassui.flags` 命中 `agblur` 时才启用；**默认路径仍是坏掉的 `RenderEffect.createBlurEffect`**。
  - 临时诊断代码未清理：`GlassDebugFlags.kt`（注释即 “TEMPORARY diagnostic switches — to be removed before final”）、`GlassDebug` 的 `log/nolens/noedge/noshader/agblur1/decal/noblur/nosat` 分支、`debug.glassui.r` 半径覆盖，以及 `BackdropEffects.kt` / `GlassUniforms.kt` 中的 debug 开关。
  - 因此当前 Android 端玻璃**既没恢复，也不是一个干净的实现**。

### 3. 另一项在途修复（UI 代理，代码已落地，最终实拍未验完）
- 顶栏左上角改回“后退铬层”，主题切换移出顶栏（设计规范写入 KDoc/文档/示例）；`GlassNavigationBar` 几何改为按 Tab 数取自然宽度并左对齐，新增右侧搜索胶囊槽位（无则留空），补充 `computeNavBarGeometry` 单测；修复父容器 clip 截断按压放大/阴影（`GlassClipBoundaryTest` 等）。
- 该代理在模拟器争用解决前已完成编译/单测并安装验证 APK（`android/build/verify/Probe`，`com.glassui.verify`），但**最终截图未确认**；且其代码落在上述光学迁移之后，整树当前是否还能干净编译/测试**未验证**。

### 4. 第 4 轮空白上下文验收（Android《浮岛》，39 张实机截图）
- 评分 **7.5 / 10**，无 P0；严格性：0 自绘、0 原生/Material 控件、0 手传 `backdrop`。
- 待办 P1：F1 拖拽重排/滑动行能力不足；F2 深色浮层文字对比度不统一（ContextMenu/Toast 白字压在灰玻璃）；F3 弹层 content 不自动继承 chrome 墨色；F4 `GlassDatePicker` 跨月偏移 bug 且回调只有 day；F5 `GlassTabRow` backdrop 无默认值。
- 报告与截图：`C:\Users\25659\Desktop\Project\DefaultProject\AndroidTest\Round4Final\REPORT.md`、`shots\`。

---

## 二、Windows 端

### 1. 已落地并验证的成果
- R7 材质克制 + SwiftUI 27 设计语言：`card` 纯色内容面板 / `glass_panel` 仅悬浮；`TypeScale`（大标题 34 Bold、headline 20 Bold、顶栏标题 20 Bold 等）与 `IconScale`（内联 20 / 工具栏 23 / 列表行 25 / 大图标 30 / 默认 22）；`top_bar` 标题居中 + 对称槽位；全控件字号/高度抬升。`cargo test --workspace --no-fail-fast` **277 passed / 7 ignored / 0 failed**，截图 `windows/screenshots/r7-solid-typography/`。

### 2. 本轮在途工作（r8，已写入磁盘但未最终验收）
- 图标库换主流：接入 Lucide（`windows/glass-ui/icons/LICENSE-LUCIDE.txt`、`gen_lucide.py`、`src/icons/lucide_data.rs`、`src/icons/svg.rs`），重写 `icons/*`，并重校侧栏/列表/工具栏图标与文字的尺寸比例（用户反馈原手写图标猎奇且过大不协调）。
- 正方形玻璃强制纯圆：新增 `windows/glass-core/src/corner.rs`，并在 `abi.rs`/`lib.rs`/`panel.rs`/`primitives.rs`/`button.rs` 等去掉 `w==h` 时的方圆（squircle），走真实圆弧半径 `min(w,h)/2`。
- 裁剪修复：`glass-win/src/engine.rs`、`shaders.rs`、`glass-view/src/host.rs`、`render.rs`、`runtime/animation.rs`、`motion.rs` 等，处理按压放大与阴影被容器 clip 截断（含新增探针 `windows/glass-view-demo/src/bin/glass-view-clip.rs`）。
- 状态：子代理在 15:27 前后被积分中止；**r8 的 `cargo test --workspace` / `cargo build` 与最终截图未复核**，`windows/screenshots/r8-icons-clip/` 中保留了 `_probe/_click/_press/_wip-*` 等调试截图（3 MB+ 单张），需在下一轮清理并重拍正式验收图。

### 3. 第 4 轮空白上下文验收（Windows《栖木》，34 张实机抓帧）
- 评分 **6.5 / 10**；0 自绘 / 0 原生控件 / 0 手写 backdrop；`cargo build` OK、5 单测通过。
- 待办 P1：A1 `flex(1)` 收缩后不重测折行高度导致兄弟重叠；A2 `.align(Align::Start)` 在 VStack 中令子项失去可用宽度；A4/A5 缺可选中 `List`/右键 `on_right_click`、菜单只能左对齐；B1 图表缺轴/刻度/hover/图例/调色板导出；C1 缺 book/note/clock 等图标、`scroll_view` 固有 200×160、缺 Grid/Wrap。
- 报告与截图：`C:\Users\25659\Desktop\Project\DefaultProject\WindowsTest\Round4Final\REPORT.md`、`shots\`。

---

## 三、下一轮必须优先处理（按优先级）
1. **P0 Android 玻璃恢复**：清理所有 `GlassDebug*` 临时开关/日志；把 `liquidVibrancyBlur`/`frostedBackdropBlur` 彻底从坏的 HWUI `createBlurEffect` 迁到已验证可用的 AGSL `blur()` 路径（含 `BackdropEffects` 级联/降采样与 saturation 的 RGB 正确性、性能）；在 MuMu 上对 Popover/Sheet/Dialog/Alert/导航栏/顶栏/按钮逐场景拍前后对比，确认无灰剪影、无块状撕裂、无采样偏移。
2. **P0 Android 整树收敛**：重新跑 `:glassui-glass:desktopTest`（170+）与 `:example:android:assembleDebug`；实拍确认后退铬层、导航栏左对齐紧凑+搜索胶囊、贴边按压/阴影不截断。
3. **P1 Windows r8 验收**：重跑 `cargo test --workspace --no-fail-fast` 与 `cargo build --workspace`；实拍确认 Lucide 图标协调、正方形关闭按钮为正圆、贴边按压/阴影不截断；清掉探针截图并归档 `r8-*` 正式截图。
4. **P2 第 4 轮反馈修复**：Android F2/F3/F4/F5（对比度、弹层墨色继承、日期跨月、TabRow 默认 backdrop）；Windows A1/A2（折行高度重测、align 语义）与 List/右键/图表/滚动/Grid 等。
5. 补 `docs:demo` 可编译校验（此前 wasmJs 目标未能本地验证）。

## 四、现场文件与复现
- Android 构建/测试：`cd C:\Users\25659\Desktop\Project\GlassUI\android && ./gradlew :glassui-glass:desktopTest`、`./gradlew :example:android:assembleDebug`
- Android 实机：MuMu `127.0.0.1:16416`；`android/build/verify/Probe`（`com.glassui.verify`）；截图 `android/build/crops/`
- Windows：`cd C:\Users\25659\Desktop\Project\GlassUI\windows && cargo test --workspace --no-fail-fast`、`cargo build --workspace`；截图 `windows/screenshots/r7-solid-typography/`、`windows/screenshots/r8-icons-clip/`
- Token 同步：`python tools/sync_glass_tokens.py`，校验 `--check`
- 第 4 轮应用：`DefaultProject\AndroidTest\Round4Final`（《浮岛》）、`DefaultProject\WindowsTest\Round4Final`（《栖木》）
- 调试复现玻璃崩溃：MuMu 上设置系统属性 `debug.glassui.flags=agblur`（临时逃生开关）可绕开坏的原生模糊，但该路径尚未完成全链路验收。
