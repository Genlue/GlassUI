# GlassUI Native (Windows) 当前状态与交接说明

> 工作目录：`c:\Users\25659\Desktop\Project\GlassUI\windows`  
> 架构：**纯 Rust + C ABI + D3D11 / Direct2D / DirectWrite / DirectComposition / HLSL**（零 JVM、零 Skia、零 WebView2）  
> **双端使用文档与 SwiftUI 27 完整映射**：[GLASSUI_SWIFTUI27.md](../docs/GLASSUI_SWIFTUI27.md)  
> **立即模式层 API 契约（`glass-core` / `glass-win` / `glass-ui`）**：[GLASSUI_WINDOWS_API.md](../docs/GLASSUI_WINDOWS_API.md)  
> **声明式视图层指南（`glass-view` / `glass-view-demo`）**：[GLASSUI_DECLARATIVE.md](../docs/GLASSUI_DECLARATIVE.md)  
> 跨端总契约：[SWIFTUI27_MAPPING.md](../SWIFTUI27_MAPPING.md)

**新应用推荐入口**：用声明式 `glass-view`（retained `Element` 树 / 状态绑定 / 自动布局 / 命中 / 动画 / 宿主，见 [docs/GLASSUI_DECLARATIVE.md](../docs/GLASSUI_DECLARATIVE.md)，示例 `cargo run -p glass-view-demo`）；`glass-ui` 是立即模式底层组件库（`glass-core` + `glass-win` + `glass-ui`，见 [docs/GLASSUI_WINDOWS_API.md](../docs/GLASSUI_WINDOWS_API.md)）。`windows/glass-starter` 是立即模式宿主模板 / 学习参考（`cargo run -p glass-starter`），不再作为新应用的默认起点。

## 当前 Crate 结构（7 个）

| Crate | 职责 | 自动化测试（`cargo test --workspace`） |
| :--- | :--- | :--- |
| `glass-core` | 零依赖共享核心：`tokens.rs`（12 类 `GlassSurfaceRole`）、`theme.rs`、`motion.rs`（`SpringValue` + `PressFeedback`）、`layout.rs`（`SplitViewLayout` / `StackLayout` / `GridLayout` / `FocusChain` / `CalendarMath`）、`abi.rs`（C ABI） | 21 单元 |
| `glass-win` | D3D11/D2D1/DirectWrite/DirectComposition 渲染引擎（`engine.rs`、`shaders.rs`、`backdrop.rs`、`png.rs`）与 `smooth_liquid/`（含 OS 级无焦点夺取浮窗 `SmoothGlassPopup`）；`shaders.rs` 的 `NATIVE_GLASS_FIELD_HLSL` 与 `smooth_liquid/gpu.rs` 共享同一份 AppleGlass-17 场函数 HLSL | 12 单元 + 1 ignored（需真实 D3D11 设备的 GPU 探针） |
| `glass-ui` | 完整 SwiftUI 27 原生组件库（**27** 个模块，均提供同心圆角与与浮窗共享的 `draw_*_raw` 渲染入口）；**立即模式**底层组件，由 `glass-view` 复用其 draw API | 110 单元 + `tests/declarative_api.rs` 1 + doctest 1（4 ignored） |
| `glass-view` | **声明式视图层**（retained `Element` 树、`App::body`、`State/Binding` + keyed diff、纯 Rust 布局、命中/焦点/IME、弹簧动画、`.alert` / `.action_sheet` / `.sheet` / `.popover` / `.menu` / `.toast` / `.tooltip`、UIA provider、`host` 完整 Win32 宿主） | 75（8 单元 + 22 declarative + 5 finalizer + 17 interaction + 14 limits + 8 polish + 1 uia）+ 2 doctest ignored |
| `glass-view-demo` | 声明式示例：`glass-view-demo` 主示例 + 4 个附加 bin（`glass-view-shapes` / `glass-view-overlays` / `glass-view-polish` / `glass-view-limits`），支持 `--shot` 无头截图 | 0（纯示例） |
| `glass-demo` | 5 页陈列馆与研发调试台（概览 / 组件库 / 光学材质 / 三端映射 / 参数调节）；**业务软件仅开放全局通透度 `glass_clarity`**；旧层展示/调试用 | 0 |
| `glass-starter` | 立即模式最小宿主模板 / 学习参考（任务清单 + 偏好两页、`--blank` 空白模板页）；新应用首选 `glass-view` | 0 |

合计（2026-12-31 瘦身阶段实测）：`cargo test --workspace --no-fail-fast` → **220 passed / 7 ignored / 0 failed**（7 ignored = 6 个 `ignore` 文档示例 + 1 个 GPU 探针）。

## 已完成里程碑

- ✅ 全部 SwiftUI 27 常用桌面组件补齐与动效接入（按钮、工具栏溢出、GPU `smin` 融合、输入 + 中文 IME、高级输入、日历/时间/HSV 调色、表格排序多选、树形、拖拽重排、滑动操作、图表、检视面板等）。
- ✅ 11 类非页面内固定浮层全部支持 `SmoothGlassPopup` 溢出窗口（仅避让桌面 `rcWork`），并解决点击浮窗导致主窗口失焦 flicker（`MA_NOACTIVATE` + `GWLP_HWNDPARENT` + 按需拖拽捕获 + `WM_ACTIVATE` 过滤 + Tooltip `WS_EX_TRANSPARENT`）。
- ✅ 全量修复容器内外同心圆角（`concentric_radius`）、`GlassMenuBar` `3 dp` 均匀边距、顶部铬层统一 `14 dp` 边距与 `GlassPicker` 选中项重合定位。
- ✅ 统一浅色 `#FFFFFF` / 深色 `#717171` 灰色液态玻璃色系、失焦 50% 红绿灯与侧栏图标失色、`PressFeedback` 深按压回弹。
- ✅ 修复滚动文字颤抖（`D2D1_DRAW_TEXT_OPTIONS_NO_SNAP` + `DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC`）。
- ✅ 清理历史无用产物（`target-v6/`、`shots/` 临时截图，释放 ~695 MB）。
- ✅ 声明式视图层 `glass-view` 上线（retained `Element` 树、keyed diff、自动布局/命中、`.alert`/`.action_sheet`/`.sheet`/`.popover`/`.menu`/`.toast`/`.tooltip`、`.dark(bool)`、双/三击、UIA provider、`host` 宿主）+ `glass-view-demo` 与 `docs/GLASSUI_DECLARATIVE.md`。
- ✅ 2026-12-31 瘦身阶段（P0/P1 快赢）：删除未跟踪截图产物并 `.gitignore` `/*.png`、`windows/*.png`、`windows/.*.png`；`glass-starter/preview.png` 无损压缩 5.6 MB → 85 KB（RGB 像素逐一相同）；引擎模糊金字塔两处消除每次调用 `CreateRasterizerState`，改用常驻 `rasterizer_scissor` 并遵守 clip 栈（`engine.rs` `clip_tests`）；`shaders.rs` 与 `smooth_liquid/gpu.rs` 的 156 行 HLSL 去重为 `NATIVE_GLASS_FIELD_HLSL`（字节级等价测试）。

## 构建与运行

```powershell
cd c:\Users\25659\Desktop\Project\GlassUI\windows
cargo test --workspace --no-fail-fast        # 220 passed / 7 ignored / 0 failed
cargo run -p glass-view-demo                 # 声明式示例（推荐）
cargo run -p glass-view-demo -- --shot ..\glass-view-default.png
cargo run -p glass-starter                   # 立即模式宿主模板（学习参考）
cargo build --release
.\target\release\glass-demo.exe
```
