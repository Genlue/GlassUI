# GlassUI — Liquid Glass Cross-Platform Design System (v3.2.0)

Native **Windows D3D11/HLSL (`windows/`) × Android/KMP AGSL (`android/`) × macOS SwiftUI 27 规范** 声明式 Liquid Glass 组件库。

- **长期愿景与架构宪章**：[GlassUI_长期愿景与理想架构.md](GlassUI_长期愿景与理想架构.md)
- **多平台能力矩阵（诚实状态基线）**：[docs/PLATFORM_CAPABILITY_MATRIX.md](docs/PLATFORM_CAPABILITY_MATRIX.md)
- **AI / 开发者使用 Skill（推荐入口）**：[.agents/skills/glassui/SKILL.md](.agents/skills/glassui/SKILL.md)
- 双端对齐与使用指南：[docs/GLASSUI_SWIFTUI27.md](docs/GLASSUI_SWIFTUI27.md)
- Windows 声明式视图层（`glass-view`：状态 → UI，自动布局 / 命中 / 动画 / 宿主）：[docs/GLASSUI_DECLARATIVE.md](docs/GLASSUI_DECLARATIVE.md)
- Windows 底层立即模式 API 契约（`glass-core` / `glass-win` / `glass-ui`）：[docs/GLASSUI_WINDOWS_API.md](docs/GLASSUI_WINDOWS_API.md)
- 跨端契约与 macOS SwiftUI 27 规范：[SWIFTUI27_MAPPING.md](SWIFTUI27_MAPPING.md)

---

## Repository Structure

```text
GlassUI/
├── .agents/skills/glassui/  # GlassUI 3.2.0 双端使用 Skill（Windows + Android 声明式开发手册）
├── windows/                 # Windows 端（纯 Rust + D3D11 + Direct2D + DirectWrite + DirectComposition + HLSL）
│   ├── glass-starter/       # 官方声明式 starter 模板（只依赖 glass-view；window_shell 标准外壳 + 三页）
│   ├── glass-core/          # 共享光学 Token（唯一源）、主题契约、TypeScale / IconScale、弹簧物理与布局数学
│   ├── glass-win/           # D3D11/D2D 渲染引擎、HLSL 着色器与 SmoothGlassPopup
│   ├── glass-ui/            # Windows SwiftUI 27 原生绘制组件库（由 glass-view 驱动）
│   ├── glass-view/          # 声明式视图层（retained 树 / State & Binding / 自动布局 / 命中 / 动画 / Win32 宿主）
│   ├── glass-demo/          # 完整声明式展示应用（概览 / 组件库 / 材质与光学 / 设置四页）
│   └── glass-view-demo/     # 声明式专项示例与 P2 验收台（支持 --shot / --dark / --click / --right-click / --hover）
├── android/                 # Android / KMP 端（完整可独立构建 Gradle 工程）
│   ├── glassui-material/    # LiquidGlass、12 角色生成表、AppleGlass-17 圆角与 AGSL/SkSL 着色器
│   ├── glassui-blur/        # Backdrop、AGSL 分离式高斯模糊、跨窗/仿射采样对齐（BackdropCoordinates）
│   ├── glassui-glass/       # 全部 Glass* 声明式组件、GlassScene 根弹层宿主、Modifier.glass* 修饰符、GlassLayeredSurface
│   ├── glassui-squircle/    # 连续超椭圆与同心圆角几何
│   ├── glassui-icons-symbol/# 统一可变符号图标库（GlassIcons.Symbol）
│   └── example/android/     # 纯 GlassUI 声明式展示应用（组件 / 图标 / 色彩 / 排版 / 设置）
├── design-contract/         # 平台无关、版本化的权威 Design Contract（contract.v1.json）
├── docs/                    # 双端技术文档、Platform Capability Matrix 与 Android 视觉回归基线
├── tools/                   # 跨端契约代码生成脚本（sync_design_contract.py）与 MuMu 视觉回归脚本
├── README.md
└── SWIFTUI27_MAPPING.md
```

---

## Quick Start

### Windows Native (`windows/`)

```powershell
cd windows
cargo run -p glass-starter                         # 官方声明式 starter（新应用起点）
cargo run -p glass-demo                            # 完整声明式展示应用
cargo run -p glass-view-demo --bin glass-view-p2   # P2 布局 / 列表 / 右键菜单 / 图表验收台
cargo test --workspace --no-fail-fast              # 全量单测（337 passed / 0 failed / 8 ignored）
cargo build --workspace --bins                     # 全量构建（0 Rust 代码告警）
```

### Android / KMP (`android/`)

```powershell
cd android
.\gradlew.bat :glassui-material:desktopTest :glassui-glass:desktopTest :example:android:assembleDebug
# 需配置 ANDROID_HOME（或 android/local.properties）；197 passed / 0 failed，0 Kotlin 编译器告警

# 跨端 Design Contract & Token 一致性校验与 MuMu 视觉回归
cd ..
python tools/sync_design_contract.py --check
python tools/sync_design_contract.py --check
python tools/android_visual_regression.py --serial 127.0.0.1:16416
```

---

## v3.2.0 Highlights

- **双端 100% 声明式 SwiftUI 27 体验**：
  - **Windows (`glass-view`)**：`App::body` 零副作用，支持根节点 `.preferred_color_scheme(ColorMode)` 三态声明式外观切换；全量弹层补齐 `*_cx` 回调（`AlertButton::{new_cx, cancel_cx, destructive_cx}` 与 `.sheet_cx` / `.alert_cx` / `.action_sheet_cx` / `.popover_cx` / `.menu_cx` / `.full_screen_cover_cx`）；`Menu` / `Alert` / `ActionSheet` 补齐弹簧入退场动画；新增 `grid`、`wrap`、有界 `scroll_view`、`list_row`、`selectable_list`、`.on_right_click`、`.menu_aligned`、图表刻度/图例/Hover，以及跨端对齐组件 `table`、`tree_view`、`date_picker`、`color_picker`、`heatmap_chart`、`scatter_chart`；`glass_view::prelude` 彻底收窄净化。
  - **Android / KMP (`glassui-glass` & `glassui-blur`)**：全面切换至全分辨率可分离 AGSL `RuntimeShader` 高斯模糊（彻底移除受损原生 `RenderEffect.createBlurEffect` 与调试开关）；`BackdropCoordinates` 统一同窗仿射与跨窗屏幕坐标采样对齐；根 `GlassScene` 托管全部弹层（`Sheet` / `FullScreenCover` / `Alert` / `ConfirmationDialog` / `Popover` / `ContextMenu` / `IconMenu` / `Picker` / `SearchOverlay` / `Tooltip`），100% 覆盖悬浮底栏与侧边栏、保留入退场动画并按栈顶优先拦截系统 Back 键；定位式 `GlassPicker` 锁定锚点实现点击选项即刻原地消失（零闪烁零移位）；升级 `GlassIndication` 支持贴合轮廓绘制消除矩形按压遮罩，全部公开玻璃修饰符默认自动继承 `backdrop`，全部纯色组件清除无用 `backdrop` 形参，示例 8 页全部零手传 `backdrop`。
- **统一光学与深浅色系**：唯一光学来源 `AppleGlass-17`；唯一跨端真相源 `design-contract/contract.v1.json` → `tools/sync_design_contract.py` 自动生成 Rust `contract_generated.rs` 与 Kotlin `DesignContractGenerated.kt` / `GlassTokensGenerated.kt`；深色悬浮玻璃统一为高通透炭灰（`#262629` 族）配高对比亮白墨色，浅色保持干净中性灰（`#F2F2F7`），嵌入内容面板一律纯色（`#FFFFFF` / `#1B1C20`）。

---

## License

Apache-2.0. Android/KMP 实现源自 [compose-miuix-ui/miuix](https://github.com/compose-miuix-ui/miuix)（Apache-2.0）并重构为 GlassUI 命名与光学体系；光学参考来自 [LiquidTab](https://github.com/big-dictator/LiquidTab)。
