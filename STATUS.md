# GlassUI 现状报告（2027-01-01 · 3.0.0 封版全量清零）

- 仓库：`https://github.com/Genlue/GlassUI`，分支 `main`，标签 `3.0.0`
- 结论一句话：**Android 端与 Windows 端已完成 3.0.0 封版全量清零与实机终验：Android 186/186 单测全绿 + 0 Kotlin 编译告警 + 系统 Back 键拦截 & 定位式 `GlassPicker` 无闪烁直关实机通过 + 全部 8 个示例页零手传 `backdrop`，Windows 298/298 单测全绿 + 0 Rust 代码告警 + `.preferred_color_scheme` / 全量弹层 `*_cx` / `full_screen_cover` / 6 个跨端组件 & 纯净 `prelude` 落地，跨端 Token 校验通过。**

---

## 一、Android 端（全绿 + MuMu 实机验收通过）

### 1. 已完成的核心修复与架构升级
- **P0 光学模糊全面恢复**：彻底移除 `GlassDebugFlags.kt`、`debug.glassui.*` 及损坏的原生 `RenderEffect.createBlurEffect`，统一切换至 AGSL 可分离模糊路径；`GlassUniforms.kt` / `LiquidTabShaders.kt` 降采样 `density` 下限放宽至 `0.25`。
- **P0 采样错位根治（MuMu 实拍验收通过）**：
  - 新增 `BackdropCoordinates.kt`：跨窗口统一走 `localToScreen -> screenToLocal`，同窗口精确还原 2D 仿射缩放/平移。
  - `LayerBackdrop` / `LayerBackdropModifier` / `DrawBackdropModifier` / `LiquidAutoContrast` / `CombinedBackdrop` 接入统一坐标换算与录制联动刷新；`LayerBackdropNode.onDetach()` 增加 `isDetaching` 保护，保持 `LayerBackdropCaptureTest` 7/7 全绿。
  - `GlassPicker` / `GlassIconMenu` / `GlassTooltipBox` 优先接入 `LocalGlassOverlayHost`；6 个示例页补齐 `backgroundColor = pageBg`；`GlassEffectContainer` 补齐 `backdropTextureOrigin` 偏移。
- **架构级 Bug 1 全盘根治（弹层永远覆盖在底部悬浮导航栏与侧边栏之上 + 完整入场/退场动画）**：
  - `GlassScene.kt` 支持嵌套场景自动向最外层根 `GlassScene` 委派 `LocalGlassOverlayHost` 与 `compositedBackdrop`（新增 `LocalInsideGlassOverlayHost` 防重入、`GlassOverlayLayer.FullScreenCover` / `Modifier.glassFullScreenCover`、`GlassAnimatedOverlayRegistration` 与 `LocalGlassOverlayVisibleState`），通过共享 `MutableTransitionState(false)` 与 `key(entry.key)` 保证所有提升弹层均完整播放入场（`false -> true`）与退场（`true -> false`）动画后再卸载。
  - `GlassPopovers.kt` / `GlassContextMenu.kt` / `GlassDropdown.kt` / `GlassTooltip.kt` 全部接入根 `GlassOverlayHost` 自动提升与共享动画状态。
  - 示例应用 `AppContent.kt` 外层统一包入根 `GlassScene`，覆盖竖屏 `GlassNavigationBar` 与宽屏 `PersistentGlassNavigationRail`。
- **架构级 Bug 2 & 容器圆角全盘根治（消除交互态矩形遮罩与表头圆角溢出）**：
  - 修复 `GlassButton.kt` 中 `GlassButtonStyle.Tinted` 无 backdrop/降级分支按压遮罩漏传 `surfaceShape` 的直接缺陷（彻底解决“下拉刷新”等胶囊按钮点击出现浅蓝直角矩形框的问题）。
  - 升级底层 `GlassIndication`（`android/glassui-ui/.../GlassIndication.kt`）支持 `shape: Shape`，非矩形形状通过 `drawOutline` 严格贴合轮廓绘制，不裁切按压膨胀与阴影且杜绝直角溢出。
  - 全盘清扫 `GlassCard`、`GlassTabRow`、`GlassDialogButton`、`GlassIconButton`、`GlassNavigationRail`、`GlassPopovers`、`GlassDropdown`、`GlassDataViews`、`GlassNavigationViews`、`GlassSelectors`、`GlassSwiftUIExtras` 全部交互控件，并修复 `GlassTable` 表头行未按顶部 `18.dp` 超椭圆裁切导致的左上/右上角底色溢出。
- **双端深色液态玻璃色系全盘重构（去灰蒙、提通透）**：
  - `windows/glass-core/src/tokens.rs`（并同步 `GlassTokensGenerated.kt`）：8 个悬浮玻璃角色深色底色由 `0x8E8E8E` 统一重构为深邃炭灰 `0x262629`（`Sidebar` `0x222225`、`InputGlass` `0x2A2A2E`、`top_blur_tint_dark` `0x1E1E22`），全面下调深色不透明度；`LiquidTabShaders.kt` 同步压低深色基础面纱；`GlassDesign.kt` / `GlassContextMenu.kt` / `GlassDropdown.kt` 恢复高对比度亮白墨色与标准警示红。
- **Android P2（第 4 轮反馈 F2–F5）**：深色灰玻璃墨色统一与 `GlassLayeredSurface` 自动继承；`GlassDatePicker` 精确公历星期计算与 `(year, month, day)` 回调；`GlassTabRow` 默认 `backdrop` 继承。
- **3.0.0 封版终审收口与全量缺陷清零**：
  - **单测同步**：同步 `BackdropSamplingAlignmentTest.kt`（深炭灰玻璃亮白墨色）与 `GlassSwiftUI27FinalPolishTest.kt`（`Modal` 深色 veil 区间 `0.62..0.84`），补齐 `GlassOverlayHostAndIndicationTest` 的系统 Back 栈顶关闭与 `GlassPicker` 即刻消失单测。
  - **系统 Back 键全量弹层拦截 & 搜索托管**：`GlassScene.kt` 新增 `GlassOverlayBackHandler`（含 `LocalNavigationEventDispatcherOwner` 防护），根 Overlay Host 按 `zIndex` 栈顶优先消费系统返回键关闭顶层弹层；`GlassPopovers.kt` / `GlassContextMenu.kt` / `GlassDropdown.kt` / `GlassSelectors.kt` / `GlassSearchOverlay.kt` 全路径接入根 `GlassOverlayHost`。
  - **定位式 `GlassPicker` 无闪烁直关**：`GlassScene.kt` 扩展 `GlassAnimatedOverlayRegistration(immediateExit)`；`GlassSelectors.kt` 打开时锁定 `anchoredIdx` 冻结垂直锚点与缩放支点，点击选项当帧立即卸载菜单、零移位零闪烁（外部点击/Back 保留原位退场动画）。
  - **API 净化与编译告警清零**：`GlassButton.kt` 统一 `CircleShape`；为 `Modifier.glass` / `Modifier.glassPanel` / `glassDialogSurface` / `glassBottomSheetSurface` / `Modifier.liquidAutoContrastContent` 补齐默认 `backdrop` 自动继承；清零全部 10 个纯色组件死 `backdrop` 形参（含 `GlassStepper` / `GlassNumberPicker` / `GlassDatePicker` / `GlassMultiDatePicker` / `GlassTimePicker` / `GlassGauge` / `GlassSegmentedPicker` / `GlassDisclosureGroup` / `GlassSearchScopeBar` / `GlassSecureField` / `GlassTextEditor`）；清零 `GlassDataViews.kt` / `GlassNavigationBar.kt` / `GlassInputs.kt` 全部 6 条 Kotlin 编译器告警。
  - **示例声明式全页净化**：全部 8 个示例 `*Page.kt`（`LiquidGlassCatalogPage` / `AboutPage` / `LicensePage` / `ThemeSettingsPage` / `IconPage` / `SettingsPage` / `ColorPage` / `TextStylePage`）清零手传 `backdrop`，统一使用 `GlassScene` + `Modifier.glass*`；删除废弃 `CombinedBackdrop.kt` 与 `PageUtils.kt` 旧顶栏桥接；更新 `android/README.md:5` 为 AGSL 分离高斯模糊与 `#262629` 深炭灰规格。

### 2. 验证证据
- **单测**：`./gradlew :glassui-glass:desktopTest` — **34 套测试文件，186 passed / 0 failed / 0 skipped**（Kotlin 编译器 **0 warnings**）
  - `LayerBackdropCaptureTest`：7/7 通过
  - `BackdropSamplingAlignmentTest`：4/4 通过
  - `GlassOverlayHostAndIndicationTest`（弹层覆盖底栏 + 入场/退场动画 + 系统 Back 键栈顶依次关闭 + `GlassPicker` 选后即刻消失 + 胶囊/圆形按压态 + `GlassTable` 表头圆角零溢出）：7/7 通过
- **构建**：`./gradlew :example:android:assembleDebug` 成功产出 `android/example/android/build/outputs/apk/debug/GlassUI-v1.1.0(20)-debug.apk`
- **MuMu 实机验证（`127.0.0.1:16416`，`com.glassui.gallery.debug`）**：
  - 定位式 `GlassPicker` 选后即刻消失实测：`android/build/audit-shots/50_anchored_picker_open.png` → 点击「选项 3」后 35ms `51_anchored_picker_35ms_after.png` 与稳态 `52_anchored_picker_settled.png` 一致，零移位零闪烁。
  - 弹层覆盖底栏 + 系统 Back 键关闭实测（浅/深双色）：`android/build/audit-shots/31_v1_dark_sheet_open.png` → `32_v1_dark_sheet_after_back.png`、`33_v1_dark_alert_open.png`、`35_v1_dark_confirm_open.png`、`37_v1_light_sheet_open.png` → `38_v1_light_sheet_after_back.png`（4 次 `input keyevent 4` 均干净关闭当前弹层并停留在 `MainActivity`，零退回桌面）。
  - 胶囊按压态与表格圆角：`android/build/audit-shots/12_dark_table.png`、`13_dark_btn_press.png`、`24_light_table.png`（无矩形按压遮罩、无表头角溢出）。

---

## 二、Windows 端（r8 收尾 + P2 全量落地 + 无头抓帧全绿）

### 1. 已完成成果
- **r8 收尾**：消除 `windows/glass-ui/src/icons/svg.rs` 编译告警；清理旧探针大图并归档 6 张正式验收图至 `windows/screenshots/r8-icons-clip/`。
- **P2 全量落地（A1 / A2 / A4 / A5 / B1 / C1）**：
  - **A1（`layout.rs`）**：`HStack` 在 `flex` 分配/收缩计算出最终宽度后执行二阶段折行高度重测（同时覆盖 `measure_node` 与 `arrange_stack_h`），彻底消除折行文本/嵌套 `VStack` 与兄弟节点重叠。
  - **A2（`layout.rs`）**：修正 `VStack` 下 `Align::Start`/`Center`/`End` 子项宽度语义（新增 `has_horizontal_flex`），保留按钮/复选框等紧凑控件固有宽度，同时确保 `.fill()`、`divider()`、`grid`/`wrap`/`list_row` 及含 `spacer()`/`flex` 的子容器按可用宽度展开。
  - **A4 / A5（`element.rs` / `runtime/pointer.rs` / `runtime/mod.rs` / `runtime/menu.rs` / `host.rs` / `layout.rs` / `render.rs`）**：
    - 全链路补齐 `.on_right_click` / `.on_right_click_cx`、`Runtime::right_click` / `right_click_with_engine`（支持子节点向上冒泡）、`WM_RBUTTONUP` 及无头脚本 `--right-click` / `--hover`。
    - `OverlayKind::Menu` 新增 `align: Align` 与 `.menu_aligned(presented, align, items, on_dismiss)`，支持 `Start` / `Center` / `End` 与右缘视口防溢出。
    - 新增并导出声明式 `list_row` 与 `selectable_list`（含明暗自适应选中胶囊、hover 反馈与焦点环）。
  - **B1（`element.rs` / `render.rs` / `lib.rs` / `runtime/pointer.rs` / `runtime/config.rs`）**：导出 `chart_palette`；为 `bar_chart` / `area_chart` / `donut_chart` 补齐 `.chart_axes`、`.x_labels`、`.chart_legend`、`.show_legend`、`.chart_unit` 以及 hover 柱/点/扇区高亮与数值提示气泡；导出 `Runtime::needs_redraw()`。
  - **C1（`element.rs` / `layout.rs` / `render.rs` / `runtime/backdrop.rs` / `lib.rs`）**：新增并导出 `grid(columns, children)` 与 `wrap(children)` 布局容器；优化 `scroll_view` 为结合可用空间与子项尺寸的有界测量策略（替代硬编码 `200×160`）。
- **跨端一致性排查**：核验 Windows 端 `render_overlays` 渲染与 `resolve_hit` 命中优先级严格高于 `window_shell` / `top_bar`，且 `render.rs` 无按钮矩形按压遮罩。
- **3.0.0 封版终审收口（声明式纯净度 + 跨端组件对齐 + 动画）**：
  - **声明式全局主题 `.preferred_color_scheme(Option<bool>)`**：`element.rs` & `runtime/mod.rs` 落地根节点声明式外观同步；`glass-starter` 与 `glass-demo` 全面移除 `App::body` 中的命令式 `cx.set_dark(...)` 副作用。
  - **全量弹层 `ActionCx` 回调与 `full_screen_cover`**：`AlertButton::{new_cx, cancel_cx, destructive_cx}`、`.on_action_cx` 与全部弹层 `alert_cx` / `action_sheet_cx` / `popover_cx` / `sheet_cx` / `menu_cx` / `menu_aligned_cx` / `full_screen_cover` / `full_screen_cover_cx` 全链路落地；`glass-starter` 彻底删除 `flash` 绕路状态。
  - **弹层入退场弹簧动画**：`runtime/mod.rs` / `runtime/animation.rs` / `render.rs` 为运行时绘制的 `Menu` / `Alert` / `ActionSheet` 接入 `overlay_anims`（入场）与 `exiting_overlays`（退场）弹簧（缩放 `0.94 -> 1.0` + 淡入淡出 + 轻滑移，并在 `settle_animations()` 确定性收敛）。
  - **跨端声明式组件补齐**：`element.rs` & `lib.rs` 新增并导出 `table`、`tree_view`（`TreeNode`）、`date_picker`（`gregorian_days_in_month` / `gregorian_first_day_weekday`）、`color_picker`、`heatmap_chart`、`scatter_chart`。
  - **彻底净化 `glass_view::prelude`**：`lib.rs` 从 `prelude` 移除 `shell_*_rect` / `traffic_light_*` / `FakeTextMeasure` / `Runtime` / `RuntimeOptions` / `Rect`，仅保留纯声明式业务符号。

### 2. 验证证据
- **全量单测**：`cargo test --workspace --no-fail-fast` — **298 passed / 0 failed / 8 ignored**（含 `windows/glass-view/tests/p2_features.rs` 8/8 全通过，覆盖 `d1_alert_action_cx_and_overlay_enter_exit_animations` 与 `d2_preferred_color_scheme_full_screen_cover_and_composites`）。
- **构建**：`cargo build --workspace --bins` 零 Rust 代码告警通过（新增 P2 展示程序 `windows/glass-view-demo/src/bin/glass-view-p2.rs`）。
- **无头抓帧验收图**：
  - `windows/screenshots/r8-icons-clip/`（6 张 r8 正式验收图）
  - `windows/screenshots/r9-p2/`（5 张 P2 验收图：`p2-light.png`、`p2-dark.png`、`p2-menu-right-click.png`、`p2-bar-hover.png`、`p2-donut-hover-dark.png`）
  - `windows/target/tmp/audit-starter-dark.png` / `audit-starter-dark-sheet.png` / `audit-starter-dark-alert.png` / `audit-starter-light-alert.png`（深/浅色 Sheet 与 Alert 验收通过）

---

## 三、跨端 Token 与后续事项

- **Token 同步校验**：`python tools/sync_glass_tokens.py --check` — **`Token parity OK`**。
- **可选后续项**：
  1. 补齐 `docs:demo` 的 `wasmJs` 目标本地编译校验。
  2. 执行 `git push origin main --follow-tags` 将本次 `3.0.0` 封版提交与标签推送到远端。
