# GlassUI Native (Windows) 当前状态与交接说明

> 工作目录：`c:\Users\25659\Desktop\Project\GlassUI\windows`  
> 架构：**纯 Rust + C ABI + D3D11 / Direct2D / DirectWrite / DirectComposition / HLSL**（零 JVM、零 Skia、零 WebView2）  
> **双端使用文档与 SwiftUI 27 完整映射**：[GLASSUI_SWIFTUI27.md](../docs/GLASSUI_SWIFTUI27.md)  
> **Windows API 契约（声明式宿主指南）**：[GLASSUI_WINDOWS_API.md](../docs/GLASSUI_WINDOWS_API.md)  
> **可直接运行的最小宿主模板**：`windows/glass-starter`（`cargo run -p glass-starter`）  
> 跨端总契约：[SWIFTUI27_MAPPING.md](../SWIFTUI27_MAPPING.md)

## 当前 Crate 结构

| Crate | 职责 |
| :--- | :--- |
| `glass-core` | 零依赖共享核心：`tokens.rs`（12 类 `GlassSurfaceRole`）、`theme.rs`、`motion.rs`（`SpringValue` + `PressFeedback`）、`layout.rs`（`SplitViewLayout` / `StackLayout` / `GridLayout` / `FocusChain` / `CalendarMath`）、`abi.rs`（C ABI） |
| `glass-win` | D3D11/D2D1/DirectWrite/DirectComposition 渲染引擎（`engine.rs`、`shaders.rs`、`backdrop.rs`、`png.rs`）与 `smooth_liquid/`（含 OS 级无焦点夺取浮窗 `SmoothGlassPopup`） |
| `glass-ui` | 完整 SwiftUI 27 原生组件库（共 21 个模块，均提供同心圆角与与浮窗共享的 `draw_*_raw` 渲染入口） |
| `glass-demo` | 5 页陈列馆与研发调试台（概览 / 组件库 / 光学材质 / 三端映射 / 参数调节）；**业务软件仅开放全局通透度 `glass_clarity`** |

## 已完成里程碑

- ✅ 全部 SwiftUI 27 常用桌面组件补齐与动效接入（按钮、工具栏溢出、GPU `smin` 融合、输入 + 中文 IME、高级输入、日历/时间/HSV 调色、表格排序多选、树形、拖拽重排、滑动操作、图表、检视面板等）。
- ✅ 11 类非页面内固定浮层全部支持 `SmoothGlassPopup` 溢出窗口（仅避让桌面 `rcWork`），并解决点击浮窗导致主窗口失焦 flicker（`MA_NOACTIVATE` + `GWLP_HWNDPARENT` + 按需拖拽捕获 + `WM_ACTIVATE` 过滤 + Tooltip `WS_EX_TRANSPARENT`）。
- ✅ 全量修复容器内外同心圆角（`concentric_radius`）、`GlassMenuBar` `3 dp` 均匀边距、顶部铬层统一 `14 dp` 边距与 `GlassPicker` 选中项重合定位。
- ✅ 统一浅色 `#FFFFFF` / 深色 `#717171` 灰色液态玻璃色系、失焦 50% 红绿灯与侧栏图标失色、`PressFeedback` 深按压回弹。
- ✅ 修复滚动文字颤抖（`D2D1_DRAW_TEXT_OPTIONS_NO_SNAP` + `DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC`）。
- ✅ 清理历史无用产物（`target-v6/`、`shots/` 临时截图，释放 ~695 MB）。
- ✅ 2026-12-31 声明式宿主升级：D2D 阶段守卫（offscreen 禁止切目标、backbuffer 引用计数嵌套）、共享 `ChromeMetrics`、角色化 `GlassContext::from_engine/with_role/overlay` 与浮层内建 blur、通用内容宿主 `GlassSidebar` + `SidebarLiquid`/严格退出助手、`Toggle/Slider/Segmented/DisclosureState` 隐式弹簧、`StackBuilder` 固有尺寸+flex 布局、`GlassScrollView`/`ScrollViewState`、`Text` 测量截断、`Icon::{Lock,Gear,SidebarLeft,SidebarRight,Custom}`、`FocusChain` 键路由、`InputSession` IME 路由、`Response`/`ButtonOptions` 起步。测试见 API 文档第 10 节。

## 构建与运行

```powershell
cd c:\Users\25659\Desktop\Project\GlassUI\windows
cargo test -p glass-core
cargo build --release
.\target\release\glass-demo.exe
```
