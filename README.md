# GlassUI — Liquid Glass Cross-Platform Design System (v2.0.0)

Native **Windows D3D11/HLSL (`windows/`) × Android/KMP AGSL (`android/`) × macOS SwiftUI 27 规范** Liquid Glass 组件库。

- 双端对齐与使用指南：[docs/GLASSUI_SWIFTUI27.md](docs/GLASSUI_SWIFTUI27.md)
- Windows API 契约（签名/固有尺寸/阶段约束/最小示例）：[docs/GLASSUI_WINDOWS_API.md](docs/GLASSUI_WINDOWS_API.md)
- **Windows 声明式视图层（`glass-view`：状态 → UI，自动布局/命中/动画/宿主）：[docs/GLASSUI_DECLARATIVE.md](docs/GLASSUI_DECLARATIVE.md)**（官方模板 = 标准窗口外壳 `window_shell`：贴窗口左缘通栏全高的**高浓度玻璃侧栏** + 顶部三色交通灯 / 侧栏切换胶囊 chrome + 右侧 detail；**完整声明式展示应用** = `glass-demo`〔概览 / 组件库 / 材质与光学 / 设置四页，纯 `glass-view` 依赖〕：`cargo run -p glass-demo`；轻量示例 = `cargo run -p glass-view-demo --bin glass-view-demo`，截图 `cargo run -p glass-view-demo --bin glass-view-demo -- --shot ..\glass-view-default.png`；`--shot` 产物写到仓库根但已被 `.gitignore` 忽略，仓库不存放截图）
- 跨端契约与 macOS SwiftUI 27 规范：[SWIFTUI27_MAPPING.md](SWIFTUI27_MAPPING.md)

---

## Repository Structure

```text
GlassUI/
├── windows/               # Windows 端（纯 Rust + D3D11 + Direct2D + DirectWrite + DirectComposition + HLSL）
│   ├── glass-starter/     # 官方声明式 starter 模板（glass-view；新应用从这里开始，只依赖 glass-view；标准窗口外壳 window_shell = 贴边通高高浓玻璃侧栏 + 交通灯/切换胶囊 chrome + detail）
│   ├── glass-core/        # 共享 Token、主题契约、弹簧物理与布局数学
│   ├── glass-win/         # 渲染引擎、HLSL 着色器与 SmoothGlassPopup
│   ├── glass-ui/          # Windows SwiftUI 27 立即模式组件库
│   ├── glass-demo/        # 完整声明式展示应用（纯 glass-view；概览 / 组件库 / 材质与光学 / 设置四页，cargo run -p glass-demo）
│   ├── glass-view/        # 声明式视图层（retained 树 / 状态绑定 / 自动布局 / 命中 / 动画 / 宿主）
│   └── glass-view-demo/   # 声明式 demo（主示例同为 window_shell 标准外壳；`cargo run -p glass-view-demo --bin glass-view-demo -- --shot ..\glass-view-default.png`，截图产物已被 `.gitignore` 忽略）
├── android/               # Android / KMP 端（完整可独立构建 Gradle 工程）
│   ├── glassui-material/  # LiquidGlass、12 角色生成表、AppleGlass-17 圆角与 AGSL/SkSL 着色器
│   ├── glassui-blur/      # Backdrop、liquidVibrancyBlur、全分辨率 frostedBackdropBlur
│   ├── glassui-glass/     # 全部 Glass* 组件、GlassScene、GlassLayeredSurface、自动反色滞回
│   ├── glassui-squircle/  # 连续超椭圆与同心圆角几何
│   ├── glassui-icons-symbol/ # 统一可变符号图标库（GlassIcons.Symbol）
│   └── example/android/   # 纯 GlassUI 展示应用（首页/图标/色彩/排版/设置）
├── docs/                  # 双端对齐文档与 Android 视觉回归基线
├── tools/                 # Token 同步与 MuMu 视觉回归脚本
├── README.md
└── SWIFTUI27_MAPPING.md
```

---

## Quick Start

### Android / KMP (`android/`)

```powershell
cd android
.\gradlew.bat :glassui-blur:desktopTest :glassui-glass:desktopTest :glassui-material:desktopTest :example:android:assembleDebug

# Token 校验与 MuMu 视觉回归
cd ..
python tools/sync_glass_tokens.py --check
python tools/android_visual_regression.py --serial 127.0.0.1:16416
```

### Windows Native (`windows/`)

```powershell
cd windows
cargo run -p glass-demo                     # 完整声明式展示应用（标准窗口外壳 + 概览 / 组件库 / 材质与光学 / 设置四页；--page / --shot 见 windows/glass-demo/README.md）
cargo run -p glass-starter                  # 官方声明式 starter（标准窗口外壳：贴边浓玻璃侧栏 + chrome；任务清单 / 偏好 / 空白模板三页）
cargo run -p glass-view-demo --bin glass-view-demo   # 更轻量的声明式示例集（主示例：标准外壳 + 任务控件卡片 / 概览卡片）
cargo build --release
.\target\release\glass-demo.exe             # 完整声明式展示应用（release；无头截图加 --shot <png>）
```

---

## v2.0.0 Highlights

- **材质克制（2027-01-01，Windows 端）**：嵌入页面内容流的面板一律**纯色**（亮 `#FFFFFF` / 暗 `#1B1C20` + hairline 边框），玻璃只做**悬浮修饰**（顶栏 / 工具栏 / tab bar / popover / 菜单 / sheet / alert / toast / tooltip / 交互控件）；Windows 声明式层 `card(..)` = 内容卡片、`glass_panel(..)` = 悬浮玻璃（旧 `panel(..)` 删除），示例应用整页不再出现「大片灰」。
- **SwiftUI 27 设计语言（Windows 端）**：**大图标**（工具栏 23 / 列表行 25 / 大图标 30 dp）、**大文字**（大标题 34、分节 20、正文 16、控件标签 15 dp）、**粗文字**（Bold / SemiBold 为主）、**顶栏文字居中**（`glass_view::top_bar(..)`，56 dp 高）；刻度集中在 `windows/glass-core/src/type_scale.rs`。
- **唯一光学来源**：`AppleGlass-17`（高斯模糊替代汽化，所有非 `Identity` 玻璃强制叠加高光与两侧黑线）。
- **唯一圆角与色彩来源**：Windows `windows/` 源码（`glass-core/src/tokens.rs` → `tools/sync_glass_tokens.py` 自动生成 Android token，无圆角/模糊虚假开关）。
- **分层采样**：Android `GlassLayeredSurface` 确保弹窗上层玻璃采样经过下层处理，避免未模糊背景穿透。
- **全分辨率顶部模糊栏**：新增 `Modifier.frostedBackdropBlur`（Android 原生 `RenderEffect.createBlurEffect`，`downscaleFactor = 1f`），消除 480dpi 下 `11.31×` 降采样块状伪影。
- **防频闪自动反色**：`rememberAutoContrastInkColor` 采样处理后的 sibling 下层表面，配合 EMA + 施密特滞回 + `240ms` 最短保持时间。
- **API 收敛与纯 GlassUI 展示应用**：收敛 `GlassSplitLayout`、迁移至 `TextFieldState`、标记冗余遗留 API `@Deprecated`（`GlassDialog` / `GlassTopAppBar` / `GlassDropdownField`），展示应用 5 个主 tab 与主题设置全部纯 GlassUI 化。
- **仓库整理**：移除冗余 `android-overlay/`、`LiquidTab/`、嵌套 `.git`、旧版截图及上游 CI 文件，根仓库直接包含完整的 Windows + Android 双端工程。

---

## License

Apache-2.0. Android/KMP 实现源自 [compose-miuix-ui/miuix](https://github.com/compose-miuix-ui/miuix)（Apache-2.0）并重构为 GlassUI 命名与光学体系；光学参考来自 [LiquidTab](https://github.com/big-dictator/LiquidTab)。
