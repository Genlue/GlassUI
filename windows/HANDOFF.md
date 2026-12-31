# GlassUI Native (Windows) 当前状态与交接说明

> 工作目录：`c:\Users\25659\Desktop\Project\GlassUI\windows`  
> 架构：**纯 Rust + C ABI + D3D11 / Direct2D / DirectWrite / DirectComposition / HLSL**（零 JVM、零 Skia、零 WebView2）  
> **双端使用文档与 SwiftUI 27 完整映射**：[GLASSUI_SWIFTUI27.md](../docs/GLASSUI_SWIFTUI27.md)  
> **立即模式层 API 契约（`glass-core` / `glass-win` / `glass-ui`）**：[GLASSUI_WINDOWS_API.md](../docs/GLASSUI_WINDOWS_API.md)  
> **声明式视图层指南（`glass-view` / 官方 starter `glass-starter` / 示例 `glass-view-demo`）**：[GLASSUI_DECLARATIVE.md](../docs/GLASSUI_DECLARATIVE.md)  
> 跨端总契约：[SWIFTUI27_MAPPING.md](../SWIFTUI27_MAPPING.md)

**新应用推荐入口**：用声明式 `glass-view`（retained `Element` 树 / 状态绑定 / 自动布局 / 命中 / 动画 / 宿主，见 [docs/GLASSUI_DECLARATIVE.md](../docs/GLASSUI_DECLARATIVE.md)）——**从 `windows/glass-starter` 开始写**（官方 `glass-view` 声明式 starter 模板，`cargo run -p glass-starter`，只依赖 `glass-view`，`main.rs` 一行启动）；**完整声明式展示应用**见 `glass-demo`（`cargo run -p glass-demo`，概览 / 组件库 / 材质与光学 / 设置四页，只依赖 `glass-view`）；更轻量的单点示例集见 `glass-view-demo`。`glass-ui` 是立即模式底层组件库（`glass-core` + `glass-win` + `glass-ui`，见 [docs/GLASSUI_WINDOWS_API.md](../docs/GLASSUI_WINDOWS_API.md)），只在需要手写 D2D 阶段 / 自定义绘制时直接使用。

## 当前 Crate 结构（7 个）

| Crate | 职责 | 自动化测试（`cargo test --workspace`） |
| :--- | :--- | :--- |
| `glass-core` | 零依赖共享核心：`tokens.rs`（12 类 `GlassSurfaceRole`）、`theme.rs`、`motion.rs`（`SpringValue` + `PressFeedback`）、`layout.rs`（`SplitViewLayout` / `StackLayout` / `GridLayout` / `FocusChain` / `CalendarMath`）、`abi.rs`（C ABI） | 21 单元 |
| `glass-win` | D3D11/D2D1/DirectWrite/DirectComposition 渲染引擎（`engine.rs`、`shaders.rs`、`backdrop.rs`、`png.rs`）与 `smooth_liquid/`（含 OS 级无焦点夺取浮窗 `SmoothGlassPopup`）；`shaders.rs` 的 `NATIVE_GLASS_FIELD_HLSL` 与 `smooth_liquid/gpu.rs` 共享同一份 AppleGlass-17 场函数 HLSL | 12 单元 + 1 ignored（需真实 D3D11 设备的 GPU 探针） |
| `glass-ui` | 完整 SwiftUI 27 原生组件库（**27** 个模块，均提供同心圆角与与浮窗共享的 `draw_*_raw` 渲染入口）；**立即模式**底层组件，由 `glass-view` 复用其 draw API | 110 单元 + `tests/declarative_api.rs` 1 + doctest 1（4 ignored） |
| `glass-view` | **声明式视图层**（retained `Element` 树、`App::body`、`State/Binding` + keyed diff、纯 Rust 布局、命中/焦点/IME、弹簧动画、`.alert` / `.action_sheet` / `.sheet` / `.popover` / `.menu` / `.toast` / `.tooltip`、**标准窗口外壳 `window_shell`**〔贴边通高高浓玻璃侧栏 + 交通灯 / 切换胶囊 chrome + 导航行（footer 可选声明，默认无）+ detail〕、UIA provider、`host` 完整 Win32 宿主〔窗口动作、`SidebarLiquid` 实时镜头接线〕） | 94（13 单元〔含 5 个 shell 单测〕+ 22 declarative + 5 finalizer + 17 interaction + 14 limits + 8 polish + 14 shell + 1 uia）+ 2 doctest ignored |
| `glass-view-demo` | 声明式示例：`glass-view-demo` 主示例（**标准窗口外壳**：`window_shell` 停靠浓玻璃侧栏 + chrome + detail 控件卡片 / 概览卡片）+ 4 个附加 bin（`glass-view-shapes` / `glass-view-overlays` / `glass-view-polish` / `glass-view-limits`），支持 `--shot` 无头截图 | 0（纯示例） |
| `glass-demo` | **声明式展示台（`glass-view`）**：纯 `glass-view` 的完整展示应用（只依赖 `glass-view`，`src` 2 467 行，含 5 个 `data::tests::*` 单测）；标准窗口外壳 `window_shell` + 四页：**概览**（State 派生统计卡 / `sparkline` / `progress` / `bar_chart` + `area_chart` / 快捷操作 Toast / keyed 活动列表 + 删除 + 空状态 / `disclosure`）、**组件库**（`search_field` 实时过滤 33 条索引与 6 个分节：按钮 / 选择 / 输入 / 进度与图表 / 其它 / 浮层与反馈，覆盖全部声明式控件 + `.sheet/.alert/.action_sheet/.popover/.menu/.tooltip/toast`）、**材质与光学**（彩色舞台 8 种 `GlassSurfaceRole` + tint 滑块 + 深色开关 + 节点级 `.dark(true)` 岛）、**设置**（标题 / 外观 / 圆角 / 密度 / 副标题 / 恢复默认 / About）；CLI：`--page` / `--overlay` / `--filter` / `--expand`；旧立即模式 demo（9 174 行）已删除 | 5 单元（`data::tests::*`） |
| `glass-starter` | **声明式 starter（`glass-view`）**：官方应用模板，只依赖 `glass-view`；**标准窗口外壳** `window_shell(pages::sidebar_spec(self), detail)`（左侧贴边通高浓玻璃侧栏：交通灯 + 侧栏切换胶囊 + 导航〔任务清单带未完成数 badge / 偏好 / 空白模板〕，默认不声明 footer；右侧 detail 三页各带 52dp 标题栏）——`app.rs`（State + `App::body` + `on_key`）、`pages.rs`（`sidebar_spec` / `chrome_inset` / detail 三页 / `.sheet` / `.alert`）、`model.rs`（纯逻辑） | 5 单元（`model::tests::*`） |

合计（2026-12-31，`glass-demo` 声明式重做后实测）：`cargo test --workspace --no-fail-fast` → **264 passed / 7 ignored / 0 failed**（上轮 259 + 新增 `glass-demo` `data::tests` 5 个纯逻辑单测；7 ignored = 6 个 `ignore` 文档示例 + 1 个 GPU 探针）。

## 已完成里程碑

- ✅ 全部 SwiftUI 27 常用桌面组件补齐与动效接入（按钮、工具栏溢出、GPU `smin` 融合、输入 + 中文 IME、高级输入、日历/时间/HSV 调色、表格排序多选、树形、拖拽重排、滑动操作、图表、检视面板等）。
- ✅ 11 类非页面内固定浮层全部支持 `SmoothGlassPopup` 溢出窗口（仅避让桌面 `rcWork`），并解决点击浮窗导致主窗口失焦 flicker（`MA_NOACTIVATE` + `GWLP_HWNDPARENT` + 按需拖拽捕获 + `WM_ACTIVATE` 过滤 + Tooltip `WS_EX_TRANSPARENT`）。
- ✅ 全量修复容器内外同心圆角（`concentric_radius`）、`GlassMenuBar` `3 dp` 均匀边距、顶部铬层统一 `14 dp` 边距与 `GlassPicker` 选中项重合定位。
- ✅ 统一浅色 `#FFFFFF` / 深色 `#717171` 灰色液态玻璃色系、失焦 50% 红绿灯与侧栏图标失色、`PressFeedback` 深按压回弹。
- ✅ 修复滚动文字颤抖（`D2D1_DRAW_TEXT_OPTIONS_NO_SNAP` + `DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC`）。
- ✅ 清理历史无用产物（`target-v6/`、`shots/` 临时截图，释放 ~695 MB）。
- ✅ 声明式视图层 `glass-view` 上线（retained `Element` 树、keyed diff、自动布局/命中、`.alert`/`.action_sheet`/`.sheet`/`.popover`/`.menu`/`.toast`/`.tooltip`、`.dark(bool)`、双/三击、UIA provider、`host` 宿主）+ `glass-view-demo` 与 `docs/GLASSUI_DECLARATIVE.md`。
- ✅ 2026-12-31 瘦身阶段（P0/P1 快赢）：删除未跟踪截图产物并 `.gitignore` `/*.png`、`windows/*.png`、`windows/.*.png`；`glass-starter/preview.png` 无损压缩 5.6 MB → 85 KB（RGB 像素逐一相同）；引擎模糊金字塔两处消除每次调用 `CreateRasterizerState`，改用常驻 `rasterizer_scissor` 并遵守 clip 栈（`engine.rs` `clip_tests`）；`shaders.rs` 与 `smooth_liquid/gpu.rs` 的 156 行 HLSL 去重为 `NATIVE_GLASS_FIELD_HLSL`（字节级等价测试）。
- ✅ 2026-12-31 晚：**`glass-starter` 改写为 `glass-view` 声明式模板**（官方 starter 就是声明式应用）：删除旧立即模式 `src/host.rs`（529 行）/ `src/blank.rs`（267 行）/ 旧 `src/app.rs`（1291 行），`Cargo.toml` 只留 `glass-view`，`src` 合计 813 行（main 24 / app 110 / pages 452 / model 227）；任务清单 / 偏好 / 空白模板三页 + `.sheet` / `.alert` / `scroll_view` / `ActionCx` / `cx.set_dark`；新增 5 个纯逻辑单元测试；`preview.png` 重新生成为 1350×900 RGB / 107 KB。
- ✅ 2026-12-31 深夜：**标准窗口外壳 `window_shell`（贴边停靠高浓度玻璃侧栏 + window chrome）**：`glass-view` 新增 `shell.rs`（`window_shell(SidebarSpec, detail)`、`SidebarItem`〔icon / label / tag / badge / on_select〕、`SidebarSpec`〔width=232 / brand / section_title / items / active / footer / collapsed〕、纯几何 `shell_chrome_metrics` / `traffic_light_rects` / `sidebar_toggle_rect` / `shell_sidebar_rect` / `shell_detail_rect` / `traffic_light_at` / `shell_sidebar_layout` / `sidebar_badge_rect`）与 `runtime/shell.rs`（宽度弹簧 `232↔0`、选中胶囊弹簧、侧栏滚轮滚动、chrome/导航行命中与 hover/press、`WindowAction::{Close, Minimize, Maximize}` 日志、`Cx::{toggle_sidebar, sidebar_collapsed}` / `ActionCx::toggle_sidebar`、`Runtime::{sidebar_rect, detail_rect, sidebar_collapsed, sidebar_width, sidebar_pill, sidebar_scroll_offset, window_actions, take_window_actions, toggle_sidebar, set_sidebar_collapsed}`）；侧栏在 page 层复用 `GlassSidebar`（`--shot`/无镜头 = `SidebarSurface::Solid` 实底 `#ECEEF2` / `#15161A`；交互窗口 `SidebarLiquid` 实时透镜就绪 = `SidebarSurface::Veil` 75–85% 浓 tint），chrome 在 glass 阶段用 `TrafficLights` / `SidebarToggleCapsule`；宿主 `host.rs` 接入 `SidebarLiquid::sync_window` / `WM_SMOOTH_GLASS_FRAME` 与 `WM_LBUTTONUP` 后执行 `take_window_actions()`（`--shot` 不取 → 点交通灯不关窗）；chrome 命中优先于 `WM_NCHITTEST` 标题栏拖拽；`Ctrl+B` 默认折叠（`App::on_key` 可覆盖）；切换会重跑 `App::body`。`glass-starter` 与 `glass-view-demo` 主示例改为 `window_shell` 标准外壳（旧 `panel(role: Sidebar)` 悬浮圆角侧栏移除）；测试 226 → **245 passed / 7 ignored / 0 failed**（`src/shell.rs` 5 单测 + `tests/shell.rs` 14 集成测试）；`preview.png` 1350×900 RGB / ≈98 KB；`docs/GLASSUI_DECLARATIVE.md` §1/§3/§4/§7.2/§10/§11、`docs/GLASSUI_WINDOWS_API.md` §11、`windows/glass-starter/README.md`、根 `README.md` 同步。
- ✅ 2026-12-31 背景修正：**窗口背景默认纯色，彩色背景改由 App 声明**——删除 `glass-view` runtime 硬编码的 4 块彩色光斑（旧 `render.rs::draw_backdrop`），page 层默认只填 `fill_rect(theme.window_bg(dark))`（`--shot` 与交互宿主一致）；`App` trait 新增默认方法 `fn backdrop(&mut self, cx: &mut Cx) -> Option<Element> { None }`（`backdrop` 在重建阶段求值、独立 hook 命名空间、`State` 订阅同 `body`；整窗视口布局进私有 arena，page 层 raw 绘制在纯色之上 / 侧栏与玻璃之下；只 raw 图元 `zstack/vstack/hstack/scroll_view/rectangle/divider/text/icon/badge/spacer` + `.opacity/.offset/.scale/.background/.dark`，玻璃控件及其子树忽略）；`render.rs` 抽出 `paint_solid_block / paint_badge_pill / paint_raw_leaf` 供主树与背景共用（`draw_solid_block / draw_badge_pill` 保留为包一层 `d2d_session` 的入口）；新增 `Runtime::{backdrop_active, backdrop_primitives}` 与 `BackdropPrimitive`、`runtime/backdrop.rs`；`glass-demo` 仅「材质与光学」页通过 `DemoApp::backdrop` → `pages::materials::materials_backdrop` 声明 4 块大圆角色块舞台（其余三页纯色）；`glass-starter` / `glass-view-demo` 6 个 bin 默认纯色（出图目检正常，无 bin 需要彩色舞台）；`preview.png` 重出 1350×900 RGB / 148 KB；`glass-view/tests/backdrop.rs` 8 个新测试；`cargo test --workspace --no-fail-fast` = **272 passed / 7 ignored / 0 failed**；`docs/GLASSUI_DECLARATIVE.md` §2/§3.1/§3.6/§7.2/§11/§12、`windows/glass-demo/README.md`、`windows/glass-starter/README.md`、`docs/GLASSUI_WINDOWS_API.md` 同步。
- ✅ 2026-12-31 收尾：**`glass-demo` 重做为纯 `glass-view` 声明式展示应用**（删除旧立即模式 `src/main.rs` 2 751 / `src/app.rs` 2 244 / `src/scene.rs` 4 179 行；新 `src` = `main.rs` 19 / `app.rs` 330 / `data.rs` 534 / `pages/{mod,overview,components,materials,settings}.rs` 288/284/616/232/164，合计 2 467 行，5 个 `data::tests` 单测；`Cargo.toml` 只留 `glass-view`；`src` 中 `glass_ui` / `glass_win` / `windows::` / `Rect::new` / `hit_test` / `pointer_down` / `begin_d2d` / `d2d_session` / `GlassContext` 0 命中）；四页（概览 / 组件库 / 材质与光学 / 设置）+ 标准窗口外壳 `window_shell`；CLI `--page overview|components|materials|settings`（也接受 `0..3`）、`--overlay`、`--filter`、`--expand`；新增 `windows/glass-demo/README.md`、`docs/GLASSUI_DECLARATIVE.md` §12；测试 259 → **264 passed / 7 ignored / 0 failed**；6 张验证截图（4 页浅色 + 概览/组件库深色，1280×820 dp @175% = 2240×1435）写到系统 Temp、md5 互异；`--click` 验证侧栏切页（md5 与 `--page` 相同）、切页保留状态（组件演示 1/12）、点击打开 `.sheet` / `.alert` / `.menu` / `.popover` / Toast；`glass-starter` / `glass-view-demo` `--shot` 与外部 `Round6_maildesk` / `Round3_components/maps-components` `cargo build` 回归通过。

## 构建与运行

```powershell
cd c:\Users\25659\Desktop\Project\GlassUI\windows
cargo test --workspace --no-fail-fast        # 272 passed / 7 ignored / 0 failed
cargo run -p glass-demo                       # 完整声明式展示台（四页：概览 / 组件库 / 材质与光学 / 设置）
cargo run -p glass-starter                    # 官方声明式 starter（标准窗口外壳：贴边浓玻璃侧栏 + chrome）
cargo run -p glass-view-demo --bin glass-view-demo   # 更轻量的声明式示例集（主示例同为标准外壳）
cargo build --release
.\target\release\glass-demo.exe               # 同一展示台（release）；无头截图加 --shot <png>
```
