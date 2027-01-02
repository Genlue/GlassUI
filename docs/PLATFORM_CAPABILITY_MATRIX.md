# GlassUI Platform Capability Matrix

**对应架构宪章**：`GlassUI_长期愿景与理想架构.md`（版本 3.0，第 13.4 / 16 / 17.5 节）  
**最后核实日期**：2027-01-02  
**状态枚举定义**：
- `Implemented`：已在该平台实际实现并有自动化测试或运行验证。
- `Partial`：存在实现，但存在已知范围或功能限制。
- `Planned`：长期目标，当前尚未实现。
- `Unsupported`：当前平台不支持或项目明确不提供。
- `Native`：由平台原生框架提供，GlassUI 负责映射或集成。
- `Mapped`：存在设计语义映射与文档规范，但不代表 GlassUI 自身实现了底层运行时。

---

## 一、核心架构能力矩阵

| 能力域 | 能力项 | Windows (`glass-*`) | Android (`android/*`) | macOS (SwiftUI) | 当前源码入口与验证说明 |
|---|---|---|---|---|---|
| **Design Contract** | 版本化平台无关 Design Contract (`contract.v1.json`) | `Partial` | `Partial` | `Mapped` | **L2+**：`contract.v1.json` + `sync_design_contract.py --check` 已生成强调色/预设、`DEFAULT_GLASS_CLARITY (0.35)`、调色板、标准材质、`motion_intent`、`SHAPE_*`（含 `CardCornerRadius=16.0`）、`TYPOGRAPHY_*`、`SPACING_*`、39 项光学常量及 12 角色光学表；Android `LiquidGlass.kt` 与 `GlassType` 均已直接消费生成表 |
| **Design Contract** | 12 角色光学 Token 与契约同步校验 | `Implemented` | `Implemented` | `Mapped` | **L3**：唯一源 `design-contract/contract.v1.json` + `tools/sync_design_contract.py --check` 生成双端 Rust/Kotlin 常量与 12 角色光学表 |
| **Appearance** | Semantic Color Roles（Foreground 5 级 / Surface / Fill / Border / Accent / Status） | `Partial` | `Partial` | `Mapped` | **L2**：`appearance.rs` / `AppearanceContract.kt` 契约完备；双端标杆组件（Windows `render.rs` Button/Card 与 Android `GlassButton`/`GlassCard`）已消费，其余存量组件渐进迁移中 |
| **Appearance** | Theme 与 ColorEnvironment 分离 | `Partial` | `Partial` | `Native` | **L2**：Windows `set_theme`/`set_dark`/`Command::SetDark`/`preferred_color_scheme` 全路径保留并同步 `Environment`；Android 嵌套 `GlassUITheme` 改用 `parentColorEnv.copy(...)` 继承父字段；存量组件仍并存 `ThemeConfig`/`GlassTheme` |
| **Appearance** | AccentPolicy (`FollowPlatform`/`AppDefined`/`UserSelected`) 与局部 Tint 继承 | `Partial` | `Partial` | `Native` | **L2**：默认 `AppDefined(0x3482FF)`，`Destructive` 不受 Tint 覆盖；Windows `render_frame` 读取 `effective_tint()`，Android `GlassButton` 等消费子树 `tintOverride` |
| **Appearance** | Component Style Resolver + WCAG 对比度评估与无障碍回退 | `Partial` | `Partial` | `Native` | **L2**：双端 `GlassButton` 已调用 `resolve_component_style` / `ComponentStyleResolver.resolve`（Android 已补齐 `Hovered`/`Focused` 映射与 `focusRing`，Windows `Glass` 变体仍保留光学路径）；`GlassCard`/`GlassToggle`/`GlassSlider`/`GlassCheckbox`/`GlassRadioGroup`/`GlassSegmentedPicker` 消费 `contrast`/`best_contrast_foreground` 增强边框与对比度 |
| **Material** | Standard Material 与 Liquid Glass Effect 严格分离 | `Partial` | `Partial` | `Native` | **L2+**：双端已提供独立 `.standard_material` / `Modifier.standardMaterial` 模糊+饱和+降级路径；双端已彻底合并旧 `LiquidGlass` 与多套 Modifier，统一由 `LiquidGlassEffect`（Android 单一 `Modifier.glassEffect` + `LiquidGlassPipeline`、Windows `ResolvedGlassSurface` + `glass_panel().liquid_glass_effect(...)`）驱动 |
| **Material** | 窗内 Liquid Glass 实时背景采样与折射/高光合成 | `Implemented` | `Implemented` | `Native` | **L3**：Windows D3D11/D2D/HLSL；Android Compose + AGSL 分离式高斯模糊 |
| **Material** | 外部桌面/跨进程实时背景采样 | `Partial` | `Unsupported` | `Native` | Windows 仅限窗内渲染管线与受控弹出窗；Android 不支持跨进程桌面采样 |
| **Material** | `glass_clarity` 清晰度参数与 `ReduceTransparency` 分离 | `Implemented` | `Implemented` | `Mapped` | **L3**：`glass_clarity` 为 GlassUI 自有参数，非 SwiftUI 公开 API；`ReduceTransparency` 优先级更高 |
| **Material** | Glass Group / Container（多玻璃形状融合与过渡） | `Partial` | `Implemented` | `Native` | Android 具备 `GlassEffectContainer`（L3）；Windows 具备容器组合与分层采样，持续演进 |
| **Runtime** | Retained 视图树、路径与显式 Key Reconciliation、NodeState 复用 | `Implemented` | `Native` | `Native` | **L3**：Windows `glass-view/src/tree.rs`, `runtime/mod.rs`；Android 由 Compose Runtime 提供 |
| **Runtime** | State / Binding 状态所有权 | `Implemented` | `Native` | `Native` | **L3**：Windows `glass-view/src/state.rs`（单线程 `Rc<RefCell<T>>`），已支持 `Cx::with_scope(key, ...)` 隔离自定义组件局部状态及 `Runtime::mount_instance` |
| **Runtime** | Environment 子树继承与局部覆盖（非 Theme 同义词） | `Partial` | `Native` | `Native` | **L2+**：`set_theme`/`set_dark`/`Command::SetDark`/`preferred_color_scheme` 全路径保留并同步 `Environment`；`render.rs`/`layout_pass.rs`/`layout.rs` 传播完整字段且 `LayoutDirection::Rtl` 已接入 `arrange_*` 含子树覆盖测试；`measure_node` 与 `CustomLayout` 尚待接入 `Environment` |
| **Runtime** | Observation 按读依赖失效 | `Partial` | `Native` | `Native` | **L1**：`state.rs` (`observe_reads`) 独立单测已建，尚未接入 `Runtime::rebuild` 做子树增量跳过 |
| **Runtime** | Transaction 与统一更新/动画调度 | `Partial` | `Native` | `Native` | **L2**：已接入 `tx.animation` 弹簧覆盖、完成回调与全局 `reduce_motion`，并修复 `AmbientMesh`/`ImageSpin` 持续动画阻塞 `on_complete` 的缺陷；`PENDING_TXS` 仍为线程全局且未覆盖控件/浮层弹簧 |
| **Runtime** | Lifecycle (`on_appear`/`on_disappear`) 与可取消 AsyncTask | `Implemented` | `Native` | `Native` | **L2+**：`lifecycle.rs` + `runtime/mod.rs` 在 `rebuild` 阶段自动触发挂载/卸载与 `CancellationToken` 取消 |
| **Layout** | 基础声明式布局（VStack/HStack/ZStack/Grid/Wrap/ScrollView） | `Implemented` | `Native` | `Native` | **L3**：Windows `glass-view/src/layout.rs` |
| **Layout** | 统一 Proposal/Measurement 协议、LayoutCache 与 CustomLayout 扩展 | `Partial` | `Native` | `Native` | **L2+**：`CustomLayout::place_subviews_in` 已接收 `Environment` / `LayoutDirection`（含 RTL 集成测试）并接入单帧 `measure_cache`；尚未支持跨帧失效与对齐指南 |
| **Layout** | Geometry 与多坐标空间查询 | `Implemented` | `Native` | `Native` | **L3**：`host.rs` 已同步 Win32 `ClientToScreen` 原点至 `Runtime::window_origin_px`，`geometry_of_key` 返回变换后 `st.visual` |
| **Layout** | 真正视口窗口化的虚拟化集合（VirtualizedList/Grid） | `Partial` | `Native` | `Native` | Android: Compose `LazyColumn`/`LazyVerticalGrid`（Native）；Windows: `virtual_scroll_list`/`virtual_scroll_grid`（**L2+**，已自动联动 `scroll_view` 并按可见行区间变化防抖重建，待补不定高行与焦点自动滚入） |
| **Interaction** | 统一 Hit Testing、指针/手势与事件路由 | `Implemented` | `Native` | `Native` | **L3**：Windows `glass-view/src/runtime/pointer.rs` |
| **Interaction** | Focus 遍历（Tab/Shift+Tab/方向键）与快捷键 | `Implemented` | `Native` | `Native` | **L3**：Windows `glass-view/src/runtime/keys.rs` |
| **Interaction** | Text Input 与原生 IME（Windows 仅 IMM32） | `Partial` | `Native` | `Native` | **L2+**：Windows `editor.rs`, `runtime/text_input.rs`, `host.rs` 已实现 IMM32 多行编辑与预编辑组合；**尚未接入 TSF** |
| **Presentation** | Menu / Popover / Sheet / Alert / Modal / Toast / Tooltip | `Partial` | `Implemented` | `Native` | Android `GlassScene` 为统一根弹层宿主（**L3**）；Windows 为 `PresentationEntry` 投影层 + 统一退栈 + 真实 Toast/Tooltip 布局矩形（**L2+**） |
| **Accessibility** | 统一语义节点（SemanticNode）与原生无障碍桥接 | `Partial` | `Implemented` | `Native` | Windows `host.rs::sync_uia` 已贯通 `SemanticTree`、真实 `Window`/`List`/`ListItem`/`Menu`/`Image`/`Progress` ControlType、稳定 `node_id` RuntimeId、`Invoke`/`Toggle`/`Value`/`RangeValue` + `WM_APP_WAKE` 唤醒与 `UiaRaise*` 通知；尚缺 `SelectionItem`/`ExpandCollapse`/`TextProvider`、真实 `IsOffscreen` 与多窗口 HWND 隔离 |
| **Rendering** | GPU 设备丢失恢复与资源生命周期管理 | `Partial` | `Native` | `Native` | `GlassEngine::present`（`engine.rs`）已检测 `DXGI_ERROR_DEVICE_REMOVED`/`DEVICE_RESET`，`host.rs::render_now` 可自动重建 `GlassEngine` 并保留 `Runtime` 状态；`smooth_liquid` 独立 popup/gpu 路径与实机 fault-injection 测试尚待补齐 |

---

## 二、已知限制与事实核对原则

1. **macOS 定位**：本仓库不提供与 Windows 同构的 Rust macOS UI Runtime；macOS 端采用原生 SwiftUI 27 映射 GlassUI Design Contract（参见 `SWIFTUI27_MAPPING.md`）。
2. **`glass_clarity` 归属**：`glass_clarity` / `clarity` 是 GlassUI 自身定义的外观清晰度参数，不属于 Apple SwiftUI 公开 API。
3. **状态更新规则**：任何能力只有在源码实现且通过对应平台编译与可执行测试后，才能从 `Planned` / `Partial` 升级为 `Implemented`。
