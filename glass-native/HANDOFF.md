# GlassUI Native (Windows) 交接文档

> 工作目录：`c:\Users\25659\Desktop\Project\GlassUI\glass-native`
> 架构：**全 Rust + C ABI + D3D11 / Direct2D / DirectWrite / HLSL**（零 JVM、零 Skia、零 WebView2）
> 三端映射基准：[SWIFTUI27_MAPPING.md](file:///c:/Users/25659/Desktop/Project/GlassUI/SWIFTUI27_MAPPING.md)（严格以糅合版参数为准，不单独看 LiquidTab 或 Miuix）

---

## 1. 当前工程结构与构建状态

Release 编译：`cargo build --release`（`glass-win` / `glass-ui` / `glass-demo` 零错误零警告；产物 `glass_core.dll` 108 KB、`glass-demo.exe` 405 KB）。

| Crate | 职责 | 关键文件 |
| :--- | :--- | :--- |
| `glass-core` | 零依赖纯 Rust 共享核心 + C ABI（`extern "C"`），供 Windows / Android / macOS 一后端通用 | `src/tokens.rs`, `src/theme.rs`, `src/motion.rs`, `src/abi.rs`, `src/layout.rs` |
| `glass-win` | D3D11 + D2D1 + DirectWrite + DirectComposition + 10 个 HLSL Shader | `src/shaders.rs`, `src/backdrop.rs`, `src/engine.rs`, `src/png.rs` |
| `glass-ui` | 独立可复用 SwiftUI 27 × Android Miuix 组件库 | `src/button.rs`, `src/toolbar.rs`, `src/container.rs`, `src/controls.rs`, `src/chrome.rs`, `src/overlays.rs`, `src/card.rs`, `src/primitives.rs` |
| `glass-demo` | 4 页真实切换陈列馆（概览 / 组件库 / 光学材质 / 三端映射）+ 实时检视器 | `src/app.rs`, `src/scene.rs`, `src/main.rs` |

---

## 2. 已拍板锁定的美术与光学规范（请勿回退）

1. **干净黑白灰层级**：浅色 `#F5F5F7 / #FFFFFF`、深色 `#111114 / #1B1C20`，强调色与语义信息色仅作点缀；**强制 `followSystemAccent = false`**。
2. **布局规则**：桌面宽屏**无底部悬浮导航栏**，导航置于左侧边栏；右侧检视器贴边停靠（`Ctrl+I` 折叠）。
3. **顶部统一胶囊系统 & macOS 红绿灯**：
   - 移除所有 Windows 原生 min/max/close 按钮。
   - 精确 macOS 规格：直径 `12 dp`、中心距 `20 dp`（间距 `8 dp`）、`#FF5F57 / #FEBC2E / #28C840`（失焦灰化，悬停任一同步显示三符号 `× − +`），收起侧栏仍固定左上角。
   - 顶部中线严格锁定 `y = 26 dp`、统一高度 `34 dp`；**侧栏展开/收起玻璃胶囊**平时位于侧栏右上角，收起时沿同一中线用弹簧滑至红绿灯右侧。
4. **纯上下高光（零左右光）**：`PANEL_STROKE_ROTATION_DEG = 0.0`；HLSL `bloom_stroke_ps` / `bloom_union_ps` 使用解析 SDF 外法线 `gradSdRoundedRect`，仅保留 `top = pow(max(-n.y, 0), 2.2)` 与 `bot = 0.62 * pow(max(n.y, 0), 2.4)`。
5. **纯圆胶囊**：`sdLiquidSquircle` 中 `capsuleMix = smoothstep(0.70, 0.95, radius / minHalf)`，胶囊/圆形严格走 `p = 2.0` 纯圆弧，仅大矩形卡片保留柔和连续圆角（`p = 2.25`）。
6. **轻盈玻璃阴影**：`SHADOW_BLUR_RADIUS_DP = 7.5`，`LIGHT_SHADOW_ALPHA = 0.055`，`DARK_SHADOW_ALPHA = 0.065`，`offset_y = 1.5 dp`；微小拨片取消重影。
7. **按压后扩大玻璃化**：`GlassSlider` / `GlassToggle` 拨片**静置为干净实体白胶囊**，按压/拖拽时通过 `CopyResource -> pool.combined` 放大并转为清透折射色散玻璃透镜（轨道直接穿过水滴弯折放大）。
8. **Q 弹微动效**：基于 `GlassMotion`（`SpringParams` 阻尼/周期），涵盖侧栏弹性选中条、分段滑块、开关中程拉伸、按钮按压微缩、弹窗缩放进出、Toast 上浮。
9. **采样边界**：核心交互控件折射限定在应用内内容（`pool.page` / `pool.blur_b` / `pool.combined` / `pool.pyr_8`）。
10. **顶部金字塔模糊**：`[32, 18, 8, 2, 0] dp` 5 级仅作用于顶部滚动边缘，底部关闭。

---

## 3. 【优先修复】侧边栏 Acrylic 问题

**用户明确反馈**：当前左侧边栏采用 Windows 11 DWM Acrylic（`DWMSBT_TRANSIENTWINDOW` + alpha=0），导致**侧边栏上方的玻璃控件（例如展开/收起胶囊）失效**（因 `pool.page` / `pool.blur_b` 不包含窗口后桌面像素，胶囊只能采到错误背景），用户不接受当前方案。

**新会话开工第一步（二选一，与用户确认或按推荐落地）**：
- **方案 A（推荐，稳、轻、完全可控）**：去掉 `DWMSBT_TRANSIENTWINDOW` / `WS_EX_NOREDIRECTIONBITMAP` / alpha=0，改回 **不透明干净的 macOS 侧栏表面**（浅色 `#ECEEF2` 或 `#F0F1F4`，深色 `#15161A`，`1px` 分割线），把侧栏区域也纳入 `pool.page`（或渲染侧栏背景后 `CopyResource`），其上玻璃胶囊即可 100% 正常折射。
- **方案 B（实时采样 + 自家玻璃）**：若仍要侧栏呈现窗口内或窗口后的磨砂透色：
  - *应用内版*：让主内容背景横向铺满全窗，侧栏改走自家 `glass-win` 模糊 + 遮罩（高模糊 + 高遮罩）；
  - *真桌面版*：接入 `Windows.Graphics.Capture` / 轻量桌面纹理采样写入 `pool.page`，但需注意功耗、权限与黑边/自身遮挡（`WDA_EXCLUDEFROMCAPTURE`）。

---

## 4. 已迁移控件 vs 待迁移清单

### 已完成（`glass-ui`）
- `GlassButton`（`.glass` / `.glassProminent` / `.bordered` / `.destructive`）
- `GlassIconButton`（支持 9 点 GPU 自动反色）
- `GlassToolbar`（分组胶囊工具栏）
- `GlassEffectContainer`（**真 GPU HLSL `smin` 多项式平滑融合**，最多 4 形状，实时折射 + 纯上下高光）
- `GlassToggle`（按压扩大玻璃化 + 中程拉伸）
- `GlassSlider`（按压扩大玻璃透镜弯折轨道）
- `GlassSegmentedPicker`（弹性滑移）
- `GlassCard` / `GlassSectionHeader` / `GlassBadge`
- `TrafficLights` / `SidebarToggleCapsule` / `DockedSidebar`
- `GlassToast` / `GlassContextMenu` / `GlassCommandPalette`

### 下一会话待迁移（SwiftUI 27 基础控件）
1. **文本输入**：`GlassTextField` / `GlassSearchField` / `GlassSecureField`（含光标、选区、剪贴板，以及 Win32 **IMM32 / TSF 中文 IME** 候选窗定位）
2. **选择器与步进**：`GlassStepper`、`GlassPicker(.menu)` 下拉选择菜单、`GlassColorPicker`（对齐 8 预设 + 自定义 Hex）
3. **指示与进度**：`GlassProgressView`（线性与环形不确定态）、`GlassGauge`
4. **弹层与容器**：`GlassPopover`（带箭头锚定气泡）、`GlassSheet`（模态弹层）、`GlassAlert`（对话框）、`GlassTooltip`（悬停延迟提示）、`GlassDisclosureGroup`（折叠分组）
5. **交互收尾**：确认右侧 `Inspector` 也可随主题统一为 `glass-ui` 控件（当前已完成大部分替换）。

---

## 5. 快速运行与截图命令

```powershell
# 编译
cd c:\Users\25659\Desktop\Project\GlassUI\glass-native
cargo build --release

# 启动交互窗口
.\target\release\glass-demo.exe

# 无界面截图自检（支持 --dark / --accent 0..7 / --page 0..3 / --collapsed / --hover-lights / --grab-slider / --scroll <dp> / --palette / --context-menu / --toast）
.\target\release\glass-demo.exe --page 1 --grab-slider --shot shots\check.png
```
