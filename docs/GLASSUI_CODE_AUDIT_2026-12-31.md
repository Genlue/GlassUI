# GlassUI 代码质量审计（冗余 / 过时 / 技术债）

> 审计对象：`windows/` 全部 7 个 crate + `docs/*.md` / 根文档 + 工作树残留  
> 基线：`b2454cc`（HEAD，79 文件 +44197 / -2018），工作树 37 个未跟踪文件  
> 方式：只读；脚本统计（去注释/空白归一化，difflib 重复块，8 行滑窗哈希）、`cargo test --workspace`、`cargo clippy --workspace --all-targets`、文档与实现交叉核对。**未修改任何被审对象**。  
> 口径：LOC 按物理行；"src" 不含 `tests/` 与文件尾部 `#[cfg(test)]` 模块；"味道"默认只统计 src（测试里的 unwrap/assert 不计入）。  
> **后续（2026-12-31 晚）**：`glass-starter` 已改写为 `glass-view` 声明式模板（`main.rs` 24 / `app.rs` 110 / `pages.rs` 452 / `model.rs` 227，只依赖 `glass-view`，+5 单元测试），旧立即模式宿主（`src/host.rs`、`src/blank.rs`、旧 `src/app.rs`）已删除，`preview.png` 重压为 1350×900 / 107 KB；本文审计正文保留为历史记录，其中涉及 `glass-starter` 立即模式实现的行数 / 结论 / 建议不再代表当前工作树。**收尾（2026-12-31 深夜）**：`glass-demo` 已重做为声明式演示（纯 `glass-view` 依赖，标准窗口外壳 + 概览 / 组件库 / 材质与光学 / 设置四页，`src` 2 467 行 + 5 个 `data::tests` 单测），旧立即模式 demo（`main.rs` 2 751 / `app.rs` 2 244 / `scene.rs` 4 179 行，共 9 174 行）已删除；`cargo test --workspace --no-fail-fast` = 264 passed / 7 ignored / 0 failed。本文中涉及 `glass-demo` 立即模式实现的行数 / 结论 / 建议同样仅作历史记录。

---

## 0. 结论速览

| 维度（1–10） | 分层 | 命名 | 复杂度控制 | 重复控制 | 文档 | 测试 | 可维护性 | 风险 |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| 得分 | 6 | 6.5 | 3.5 | 4.5 | 4.5 | 5.5 | 4 | 5 |
| **总分** | **4.9 / 10**（8 维均值 4.94） | | | | | | | |

**一句话结论：不是"整仓屎山"，是"局部沼泽"——功能面广、测试与文档覆盖超出同类项目，但存在 3–4 个 2000+ 行巨石文件、单函数 2166 行、50 字段 god struct、两套宿主/两套滚动条/两段 124 行逐字复制的 HLSL，以及明显不同步的旧文档。根因是"时间压力下多轮子代理连续打补丁"叠加"新声明式层并行上线后没有回迁/收敛旧层"，而不是完全缺少设计（分层意图清晰，执行走样）。"屎山指数：6 / 10（局部 8 / 10：`glass-ui/primitives.rs`、`glass-view/runtime.rs`、`glass-demo/*`、`glass-win/engine.rs`）。**

---

## 1. 量化客观指标

### 1.1 LOC（源码 vs 测试）

| Crate | src 行 | 测试行 | 测试/源码 | 文件数(src+test) |
| :--- | ---: | ---: | ---: | ---: |
| glass-core | 2 848 | 350 | 0.12 | 7+4 |
| glass-win | 7 893 | 584 | 0.07 | 13+3 |
| glass-ui | 19 612 | 3 556 | 0.18 | 28+17 |
| glass-demo | 9 174 | 0 | 0.00 | 3+0 |
| glass-starter | 2 239 | 0 | 0.00 | 4+0 |
| glass-view | 11 495 | 5 369 | **0.47** | 10+9 |
| glass-view-demo | 1 768 | 0 | 0.00 | 5+0 |
| **合计** | **55 029** | **9 859** | **0.18** | 70+33 |

要点：新代码 `glass-view` 测试密度是旧层的 2.6 倍，是全仓质量最好的一块；`glass-demo`（9 174 行）与 `glass-starter`（2 239 行）**零测试**，占 src 的 21%。

### 1.2 文件 LOC Top 12

| 行数 | 文件 | 备注 |
| ---: | :--- | :--- |
| 4286 | `windows/glass-view/src/runtime.rs` | 全仓第一巨石，无内联测试，纯源码 |
| 4179 | `windows/glass-demo/src/scene.rs` | 5 个 `render_*` 巨型函数 |
| 3265 | `windows/glass-ui/src/primitives.rs` | 含 2166 行 `draw_icon` |
| 2751 | `windows/glass-demo/src/main.rs` | Win32 消息/命中全塞 |
| 2699 | `windows/glass-ui/src/popovers.rs` | 旧文本路径 + 新内容路径并存 |
| 2462 | `windows/glass-win/src/engine.rs` | 58 字段引擎 |
| 2244 | `windows/glass-demo/src/app.rs` | |
| 2018 | `windows/glass-ui/src/input.rs` | |
| 1823 | `windows/glass-view/src/render.rs` | |
| 1563 | `windows/glass-view/src/element.rs` | |
| 1489 | `windows/glass-view/src/layout.rs` | |
| 1395 | `windows/glass-ui/src/data_views.rs` | |

### 1.3 函数长度 Top 12（括号配平解析，1954 个函数：≥100 行 75 个，≥200 行 27 个）

| 行数 | 位置 | 函数 |
| ---: | :--- | :--- |
| **2166** | `windows/glass-ui/src/primitives.rs:742` | `fn draw_icon` |
| 1102 | `windows/glass-demo/src/scene.rs:1511` | `fn render_controls_glass` |
| 880 | `windows/glass-demo/src/scene.rs:49` | `fn render_frame` |
| 612 | `windows/glass-demo/src/main.rs:1209` | `fn handle_left_press` |
| 606 | `windows/glass-demo/src/main.rs:1822` | `fn wnd_proc` |
| 527 | `windows/glass-demo/src/app.rs:1713` | `fn hit_test` |
| 482 | `windows/glass-demo/src/scene.rs:3581` | `fn render_tuning_glass` |
| 384 | `windows/glass-view/src/render.rs:1440` | `fn render_node` |
| 371 | `windows/glass-demo/src/app.rs:1341` | `fn step` |
| 359 | `windows/glass-win/src/engine.rs:375` | `fn new` |
| 342 | `windows/glass-view-demo/src/main.rs:74` | `fn body` |
| 334 | `windows/glass-demo/src/main.rs:691` | `fn tick_smooth_menu` |

`draw_icon` 一个函数 = glass-core 全 crate（2848 行）的 76%；`glass-demo` 占 ≥200 行函数 27 个中的 12 个。

### 1.4 味道计数（仅 src）

| Crate | unsafe | unwrap() | expect | panic! | assert! | allow(clippy) | pub fn |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| glass-core | 1 | 0 | 0 | 0 | 0 | 0 | 137 |
| glass-win | 151 | **86** | 0 | 2 | 3 | 6 | 166 |
| glass-ui | 103 | 2 | 0 | 0 | 12 | **77** | 460 |
| glass-view | 49 | 7 | 0 | 0 | 0 | 4 | 268 |
| glass-demo | 44 | 5 | 0 | 0 | 0 | 1 | 40 |
| glass-starter | 30 | 0 | 0 | 0 | 0 | 0 | 41 |
| glass-view-demo | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| **合计** | **378** | **100** | 0 | 2 | 15 | 88 | 1112 |

- `FIXME/TODO/HACK/XXX`、`todo!/unimplemented!`、`#[deprecated]`、`#[allow(dead_code)]` 全仓 **0**（这点很干净，说明旧代码是"留着没删"而不是"标了 TODO 留着"）。
- `allow(clippy::too_many_arguments)` 90 处（`glass-ui` 77 处，`popovers.rs` 13、`input.rs` 10）；14 个函数 ≥3 个 bool 参数（`navigation.rs:463/915` 为 4 个）；`.key("...")` 字符串 key **203** 处。
- unwrap 集中在两处：`glass-win/src/engine.rs` 37、`glass-win/src/smooth_liquid/capture.rs` 41；`glass-view/src` 仅 7 个（且 6 个在 `uia.rs` 的 `Mutex::lock().unwrap()`）。
- unsafe 集中在 `engine.rs`（76）、`smooth_liquid/popup.rs`（42）、`glass-demo/main.rs`（42）、`glass-view/host.rs`（31）、`glass-starter/host.rs`（25）——基本是 Win32/COM 不可避免的 FFI，`glass-view`（49）是合理量级；未见散落算法层。

### 1.5 重复代码

**跨文件 / 同文件重复块（归一化后 ≥8 行，difflib）：共 69 对，合计 922 行（含重叠）。Top 10：**

| 行数 | 位置 A | 位置 B | 内容 |
| ---: | :--- | :--- | :--- |
| **124** | `glass-win/src/shaders.rs:157` | `glass-win/src/smooth_liquid/gpu.rs:166` | HLSL `nativeGlassSafeNormal` / `nativeGlassRoundedField` 整段逐字复制（着色器字符串内嵌两份） |
| 42 | `glass-starter/src/host.rs:105` | `glass-view/src/host.rs:467` | DComp/窗口创建样板 |
| 32 | `glass-starter/src/host.rs:295` | `glass-view/src/host.rs:651` | `wnd_proc` 消息分发 |
| 30 | `glass-demo/src/main.rs:88` | `glass-demo/src/scene.rs:559` | 同一文件族初始化 |
| 28 | `glass-demo/src/main.rs:207` | `glass-demo/src/scene.rs:723` | |
| 25 | `glass-demo/src/main.rs:1041` | `glass-view/src/host.rs:495` / `glass-starter/src/host.rs:133` | `--shot`/脚本回放 |
| 22 | `glass-ui/src/overlays.rs:691` | `glass-ui/src/selectors.rs:454` | 面板/阴影/圆角绘制块 |
| 22 | `glass-ui/src/advanced_inputs.rs:47` | `glass-ui/src/controls.rs:134` | 轨道/滑块几何 |
| 20 | `glass-ui/src/forms.rs:227` | `glass-ui/src/input.rs:909` | 文本输入框内框 |
| 16 | `glass-ui/src/advanced_inputs.rs:276` | `glass-ui/src/input.rs:1134` | 文本区几何 |
| 15 | `glass-ui/src/forms.rs:216` | `glass-view/src/render.rs:459` | 输入框几何（跨层） |
| 14 | `glass-starter/src/host.rs:269` | `glass-view/src/host.rs:623` | `wnd_proc` |

**专项对比：**
- `glass-view-demo/src/bin/*.rs` 4 个 bin：文本 6-gram Jaccard ≈ **0.00–0.01** —— 它们不复制正文，但**复用宿主模板为 0**：每个 bin 各自写 `fn main` + `AppOptions` 解析 + `MUTED` 常量（4×约 15–25 行），且**没有共享 test harness**；属于"结构模板重复、可抽 `demo-common`"，不是严重复制粘贴。
- `glass-starter/src/host.rs`（529 行）vs `glass-view/src/host.rs`（848 行）：6-gram Jaccard **0.16**，最长共同块 42 行，`diff` 差异行 703 / 总 1377 行；`wnd_proc`、消息循环、DComp 创建**实质是同一套 Win32 宿主的两个分叉**。

### 1.6 测试

`cargo test --workspace --no-fail-fast`（exit 0）：**216 passed / 0 failed / 7 ignored**。

| 目标 | passed | ignored |
| :--- | ---: | ---: |
| glass-core lib | 21 | 0 |
| glass-ui lib | 110 | 0 |
| glass-ui `tests/declarative_api.rs` | 1 | 0 |
| glass-ui doctest | 1 | 4(ignore) |
| glass-view lib | 8 | 0 |
| glass-view declarative / finalizer / interaction / limits / polish / uia | 22 / 5 / 17 / 14 / 8 / 1 | 0 |
| glass-view doctest | 0 | 2(ignore) |
| glass-win lib | 8 | 1 |
| glass-demo / glass-starter / glass-view-demo | **0** | 0 |

- 7 个 ignored = 1 个需真实 D3D11 设备的集成测试（`glass-win/src/engine.rs:2394` 的 `flip_model_capture_reads_the_just_drawn_frame`）+ 6 个文档示例（` ```ignore `：glass-ui 4 处、glass-view 2 处）。**没有长期躺平的 `#[ignore]` 业务测试**；但 6 个 ignore 文档示例意味着 `glass-view/src/host.rs:6` 等"最小宿主示例"从未被编译验证。
- `glass-view/tests/*.rs` 重复 helper：`fn fake() -> FakeTextMeasure` **5 份**（declarative:11、finalizer:13、interaction:17、limits:19、polish:19），`fn approx` **5 份**（:15/:17/:21/:23/:23），`struct *App` 共 **40 个**散落在 5 个文件（declarative 10、interaction 12、limits 8、finalizer 5、polish 5）。抽 `tests/common/mod.rs` 可消掉约 60–80 行。

### 1.7 Clippy

`cargo clippy --workspace --all-targets` exit 0：**123 warnings**。类别：`type_complexity` 30、`neg_cmp_op_on_partial_ord` 14、`too_many_arguments` 10、`doc_lazy_continuation` 5、`needless_range_loop` 4、其余 0–3 次。热点：`glass-view/src/render.rs` 8、`glass-view/src/runtime.rs` 10、`glass-ui/src/primitives.rs` 6、`tests/limits.rs` 13、`tests/interaction.rs` 14。**不是编译错误，但 123 条在全新 crate 里偏高，说明提交前未跑 clippy 门禁。**

### 1.8 文档体检

| 文件 | 行 | 字符 | 问题 |
| :--- | ---: | ---: | :--- |
| `docs/GLASSUI_DECLARATIVE.md` | 933 | 77 765 | 自我矛盾（见 §2）；单文件过长 |
| `docs/GLASSUI_WINDOWS_API.md` | 666 | 52 743 | 多处数字/结论停留在 Round 2–5（见 §2） |
| `docs/GLASSUI_SWIFTUI27.md` | 383 | 23 623 | 与 DECLARATIVE 无整行重复（交集 0），但定位需收敛 |
| `SWIFTUI27_MAPPING.md` | 192 | 11 987 | 仅 Android/Windows 设计规范，未提 `glass-view`（非错误，但已不完整） |
| `docs/GLASSUI_CROSS_SPIRAL_REPORT.md` | 86 | 7 385 | Round 1–5 历史记录，仍以 `DefaultProject/Test` 为活跃对象，无"已归档"标记 |
| `windows/glass-starter/README.md` | 118 | — | 行数表全面过期（见 §2） |
| `windows/HANDOFF.md` | 36 | — | Crate 表缺 2 个新 crate；模块数过期 |
| `README.md` | 76 | 3 323 | 相对最新，无需大改 |

---

## 2. 冗余 / 过时内容（红蓝对比）

### 2.1 具体过时 / 矛盾 / 重复（10 条，均可复核）

| # | 位置 | 文档原文/现状（红） | 实际（蓝） |
| ---: | :--- | :--- | :--- |
| 1 | `docs/GLASSUI_WINDOWS_API.md:387` | "**仍然是立即模式渲染内核，不是完整 SwiftUI runtime**：没有通用 `View` trait / retained tree / 自动 diff / `@State` 声明宏" | 已存在 `glass-view`：retained `Element` 树、`App::body`、`State/Binding`、keyed diff（`glass-view/src/runtime.rs`、`element.rs`），且该文档第 4 行自己已指向 `GLASSUI_DECLARATIVE.md` |
| 2 | `docs/GLASSUI_WINDOWS_API.md:385` | "最近一次验证（Round 2 反馈回流后）：glass-core 15、glass-ui 单测 77 + 集成 1、glass-win 5" | 实测 glass-core **21**、glass-ui **110** + 1、glass-win **8**（+1 ignored） |
| 3 | `docs/GLASSUI_WINDOWS_API.md:666` | "全部通过，**135 passed / 5 ignored** / 0 failed" | 实测 **216 passed / 7 ignored**（同仓 `GLASSUI_DECLARATIVE.md:849` 已写 216） |
| 4 | `docs/GLASSUI_WINDOWS_API.md:398,653` | `src/blank.rs`（约 **263** 行） | 实测 267 行 |
| 5 | `windows/glass-starter/README.md:47-49,5` | `host.rs` 414、`app.rs` 920、`blank.rs` 263；main+host "约 539 行" | 实测 `host.rs` **529**、`app.rs` **1291**、`blank.rs` 267；main(152)+host(529)=**681** |
| 6 | `windows/HANDOFF.md:10-17` | Crate 表只有 5 个 crate，`glass-ui`"共 **21** 个模块" | 工作区 7 个 crate（缺 `glass-view`、`glass-view-demo`）；`glass-ui/src/lib.rs` 实为 **27** 个 `pub mod` |
| 7 | `docs/GLASSUI_DECLARATIVE.md:657` | "三击选整行**未做**（无三击计时器）" | 同文件 `:711` 已写"三击 `text_editor` 选逻辑行"，`runtime.rs:3255` `perform_triple_click` 已实现并有截图/用例 |
| 8 | `docs/GLASSUI_DECLARATIVE.md:683,698` | "仍未做：**action sheet**……"、"未做：……三击" | 同文件 `:713` 已写 `.action_sheet(...)` 已实现；`element.rs:904` `pub fn action_sheet`、`layout.rs:1181-1226`、测试 `limits` 覆盖 |
| 9 | `windows/glass-starter/README.md:88,100` | "没有通用 `View` trait、retained 视图树"、验证结论停留在"第 5 轮前最终兼容修复后复验" | 对 starter 自身为真，但全文不提及同仓 `glass-view` 已是声明式替代品，读者会认为 Windows 端没有 retained runtime |
| 10 | `docs/GLASSUI_CROSS_SPIRAL_REPORT.md:1-86` | 以"第 5 轮为最终轮"、"目录 `DefaultProject/Test`"为活跃流程 | 该目录是外部测试工程（只读参考），文档无归档/历史标记，且与现行 `glass-view-demo` 双轨并存 |

补充（疑点，非错误）：`docs/GLASSUI_SWIFTUI27.md` 是"双端对齐 + 组件清单"，`SWIFTUI27_MAPPING.md` 是"三端映射规范"，二者定位重叠约 60%（组件表/Token 表）但无整行重复；`GLASSUI_WINDOWS_API.md:4` 标题叫"声明式宿主指南"却讲立即模式 API，标题已误导。

### 2.2 死代码与僵尸导出

仓库 + `docs` + 外部只读工程全量符号引用扫描：`pub fn` 共 **1112** 个，**零外部引用（refs ≤ 1，仅自身定义）23 个**（占比 2%，整体很健康）。Top 名单：

- `glass-ui/src/container.rs:20` `draw_fused_icons`（已有 `draw_fused_icons_with_press` 在用）
- `glass-ui/src/widgets.rs:492` `draw_calendar_popover`
- `glass-ui/src/pickers_ext.rs:420` `draw_action`；`glass-ui/src/navigation.rs:1005` `draw_vertical`
- `glass-ui/src/input.rs:1359` `draw_with_strength`；`glass-ui/src/data_views.rs:1110/1115` `draw_dot` / `draw_count`
- `glass-win/src/engine.rs:851` `clear_rtv`、`:1318` `blit_region_to_backbuffer`、`:1548` `draw_top_blur_pyramid`（被同文件内 `draw_top_blur_pyramid_in_rect` 取代的早期入口）
- `glass-win/src/smooth_liquid/glass.rs:446` `capture_rect`；`smooth_liquid/motion.rs:234/237` `content_in/content_out`；`smooth_liquid/capture.rs:284` `dims`
- `glass-core`：`chrome.rs:137 with_sidebar_fraction`、`layout.rs:304 child_sized`、`motion.rs:283 set_target`、`theme.rs:437/461 inspector_bg/sidebar_veil`、`tokens.rs:278/335/341/809 pill_lens/with_blur/with_interactive/to_liquid_glass`

兼容层：`glass-ui` 中 `legacy`/`backward compatibility` 注释 **20+ 处**（`popovers.rs` 13 处最密，`input.rs:1042` `SearchFieldFrame::text()` 为别名、`button.rs:854` 旧 `draw` 等价 `draw_with`）；无 `#[deprecated]` 标注，使用者无法在编译期发现应迁移。

### 2.3 重复实现

| 重复对象 | 位置 | 判断 |
| :--- | :--- | :--- |
| HLSL 玻璃圆角场 124 行 | `glass-win/src/shaders.rs:157` vs `smooth_liquid/gpu.rs:166` | **确认重复**，改一处漏一处 |
| 滚动条几何/拖拽 | `glass-view/src/render.rs:238-330`（`scrollbar_thumb` / `h_scrollbar_thumb` / `scrollbar_drag_*`）vs `glass-ui/src/scrollbar.rs`（197 行，`ScrollbarState::compute_geometry` / `scroll_from_drag`） | **两套实现**，新层没复用旧层 |
| 单行输入框内框几何 | `glass-ui/src/forms.rs:205-227` vs `input.rs:887-909` vs `glass-view/src/render.rs:443-520` | 同一公式三处 |
| 两套 Win32 宿主 | `glass-starter/src/host.rs` vs `glass-view/src/host.rs`（Jaccard 0.16，42 行整块相同） | 分叉；starter 已不应再作为"新建应用首选" |
| 引擎 scissor 三套写法 | `engine.rs:896-916` `apply_rasterizer_for_target`（用常驻 `rasterizer_scissor`）vs `engine.rs:1447-1462` 和 `:1514-1528`（**每次调用现场 `CreateRasterizerState`**） | 后者绕开 clip 栈，且每帧创建 GPU 对象 |
| `glass-demo` vs `glass-view-demo` | 两个 demo crate 并存 | 可接受（旧展示 vs 新声明式），但 README/HANDOFF 未说明去留 |

### 2.4 构建 / 仓库卫生

- 未跟踪文件 **37 个**：根目录 35 张截图（3–5 MB/张）+ `windows/preview.png` + `windows/..glass-view-menu-rich.png`（文件名含 `..` 的临时产物），合计 **约 150 MB**。
- 已跟踪大文件：`windows/glass-starter/preview.png` **5.6 MB**（与未跟踪的 `windows/preview.png` 字节相同，重复）。
- 根 `.gitignore` 只有 `windows/target/`、`windows/shots/` 等，**没有** `*.png` / `windows/*.png`；截图目录 `windows/shots/` 被忽略但根目录又散落同类文件。
- `windows/Cargo.toml`：members 7 个合理、无临时 feature；`glass-view` 用 path 依赖而非 `.workspace = true`（`glass-view/Cargo.toml`），与其余 6 个不一致（小瑕疵）。
- `docs/` 无旧审计残留 png；`docs/android-audit`、`docs/android-baselines` 是有意提交的视觉回归基线（Android 侧，非 Windows 冗余）。

### 2.5 测试冗余 / 脆弱

- 见 §1.6：`fake()`/`approx()` 5 份、40 个测试内 `App` 结构体；可合并。
- 测试整体"对行为"（点击→binding、布局坐标、焦点顺序、UIA fragment），不是对实现细节；唯一脆弱点是大量依赖固定坐标/`FakeTextMeasure` 字符宽度常量（如 `interaction.rs` 用 `--click` 同款坐标），改布局常量会成片红。

---

## 3. 「屎山代码」架构评测

### 3.1 最差文件 Top 8

| 排名 | 文件 | 证据 | 病因 |
| ---: | :--- | :--- | :--- |
| 1 | `glass-ui/src/primitives.rs` | 3265 行；`draw_icon` 2166 行（:742）单函数含所有图标的路径绘制；`test` 块从 :3053 起 | 从未拆分，图标 switch 巨函数 |
| 2 | `glass-view/src/runtime.rs` | 4286 行；`Runtime` 结构 **50 字段**（:605）、`NodeState` **18 字段**（:385）；`impl Runtime` 从 :717 到 :4112 = **3396 行**、137 个方法（76 `pub fn`）；单个文件同时管 reconcile/layout 回调/事件/焦点/文本输入/菜单/alert/action sheet/toast/tooltip/滚动/多击/UIA | 新框架"一个 Runtime 全包"，多轮补丁直接往同一 impl 里加 |
| 3 | `glass-win/src/engine.rs` | 2462 行；`GlassEngine` **58 字段**（:287）；37 个 src `unwrap()`；`new` 359 行；scissor 三套写法（见 §2.3）；2 处 `panic!` | 资源与状态全平铺在引擎结构体 |
| 4 | `glass-view/src/element.rs` | `Props` **37 字段**（:539），114 个 `pub fn`，几乎全是 builder 方法 + 泛型闭包 | 单一 Props 大结构承载所有节点属性（弱类型"万能 props"） |
| 5 | `glass-demo/src/scene.rs` | 4179 行；`render_controls_glass` 1102 行、`render_frame` 880 行、`render_tuning_glass` 482 行 | demo 绘图无拆分；降级为 P2（演示代码） |
| 6 | `glass-demo/src/main.rs` | 2751 行；`handle_left_press` 612 行、`wnd_proc` 606 行、`hit_test` 527 行（app.rs） | 手写 immediate 命中，历史债 |
| 7 | `glass-view/src/render.rs` | 1823 行；`render_node` 384 行；1459-1463 **每个节点每帧 `kind.clone()` + `props.clone()` + `children.clone()`** | 递归渲染用 clone 规避借用检查 |
| 8 | `glass-starter/src/app.rs` | 1291 行；README 仍写 920；手写 hit-test + 立即模式 | 已被 glass-view 取代却仍作为主推模板 |

### 3.2 Crate 评价

- **`glass-view`（最好的一块，6.5/10）**：模块切分（element/runtime/render/layout/editor/uia/state/host）方向正确，测试 0.47 比例、无 TODO、unwrap 极少；问题是 `runtime.rs` 把 7 个关注点塞进一个 `impl Runtime`，`Props` 万能化，`render_node` 每帧克隆整片 props（渲染路径上 O(节点) 堆分配）。layer 间存在隐式耦合：`render.rs` 直接读 `NodeState` 字段并依赖 `glass-ui` 的控件绘制 API。
- **`glass-ui`（老层，5/10）**：27 个模块边界清楚，但 `primitives.rs` / `popovers.rs` / `input.rs` 三个 2–3k 行文件 + 77 个 `allow(too_many_arguments)` + 新旧双签名并存；`legacy` 路径没有 `#[deprecated]`，迁移成本被隐藏。
- **`glass-win`（5/10）**：渲染能力密集（59 个引擎方法），但 58 字段/2462 行的引擎 + per-frame `CreateRasterizerState` + 86 个 unwrap 是风险点；`unsafe` 必要且集中，可接受。
- **`glass-core`（7/10）**：2848 行、21 测试、0 unwrap；仅有 7 个零引用 helper。
- **`glass-view-demo`（7/10）**：小而清晰，4 个 bin 各自独立（Jaccard≈0），仅缺共享宿主样板。
- **`glass-demo`（3/10）**：9 174 行、0 测试、12 个 ≥200 行的 `render_*`，是最大单体债务，但属于"展示/调试台"，不影响库使用者。
- **`glass-starter`（4.5/10）**：定位过时（glass-view 已是更好的宿主），与 `glass-view/src/host.rs` 双叉维护。

### 3.3 系统性味道

- **状态/flag 爆炸**：`Runtime` 50 字段、`NodeState` 18 字段、`GlassEngine` 58 字段、`Props` 37 字段；大量 `Option<bool>`/`f32` 并列（`dark: Option<bool>`、`enabled`、`focused`、`hovered`…），没有状态机类型收口。
- **字符串 key / 弱类型**：203 处 `.key("...")`；运行时 `HashMap<u32, NodeState>` + `u32` 节点 id；UIA 名称 `uia_node_name() -> Option<String>` 每次遍历拍照都新分配 `String`（`runtime.rs:2072,4261`）。
- **布尔参数汤**：14 个 ≥3 bool 函数，`navigation.rs:463/915` 4 个，靠 `allow` 压掉 clippy。
- **错误处理**：库路径 `unwrap/expect` 在 `glass-win` 的 86 个 unwrap（含 `capture.rs` 41 个，属于"失败即崩"的图像/设备读取路径）；`glass-view` 相对干净。
- **每帧热点**：`render.rs:1459-1463`（节点 clone）、`runtime.rs:4125`（`compute_arena_visuals` 每节点 clone `children`）、`engine.rs:1447/1514`（每帧新建 D3D11 rasterizer state）。
- **命名一致性**：`glass-view` 遵循 SwiftUI 风格（`vstack`/`scroll_view`/`.on_drag`），`glass-ui` 是 `GlassXxx::draw_with` / `draw_*_raw`，两套命名并存但各自自洽；`draw_with_content_placed` 这类派生长名增多。
- **根因判断**：**70% 是"多轮子代理补丁直接追加在巨石文件上、缺少提交前门禁（clippy/行数/重复检测）"；20% 是"新层 glass-view 上线后没有旧层收敛计划（双宿主、双滚动条、旧文档）"；10% 是设计取舍（单 Runtime 中心化）。**

---

## 4. 修复优先级清单

| # | 级别 | 问题 | 证据 | 建议动作 | 量级 |
| ---: | :---: | :--- | :--- | :--- | :---: |
| 1 | **P0** | 150 MB 未跟踪截图 + 5.6 MB 重复 png 入库 | `git status` 37 项；`windows/glass-starter/preview.png` 5.6 MB；`.gitignore` | 删临时 png（用户确认后）、`git rm` starter preview 或压到 <200 KB，`.gitignore` 加 `/*.png`、`windows/*.png`、`windows/..*.png` | S |
| 2 | **P0** | 引擎每帧 `CreateRasterizerState` + scissor 三套 | `engine.rs:1447-1462`、`:1514-1528` vs `:896-916` | 两处改为 `apply_rasterizer_for_target(rtv)` 前 `RSSetScissorRects` + 用常驻 `rasterizer_scissor`；补一条「blur pyramid 之后 clip 状态恢复」测试 | S |
| 3 | **P0** | 旧 API 文档与新实现直接矛盾 | `GLASSUI_WINDOWS_API.md:385,387,666`、`HANDOFF.md:10-17`、`glass-starter/README.md:47-49` | 改 1 段"当前状态" + 修数字（21/110/8、216/7、1291/529/267）；HANDOFF 加 `glass-view`/`glass-view-demo` 两行；starter README 指向 glass-view | S |
| 4 | **P0** | `GLASSUI_DECLARATIVE.md` 同文自相矛盾 | `:657,:683,:698` vs `:711,:713` | 删除 §7.1 中已闭条的"未做"句，§7.2 只保留真正未做项；933 行拆为「指南 + 限制/测试附录」两文件 | S |
| 5 | **P0** | `runtime.rs` 3396 行 god impl | `runtime.rs:717-4112`，50 字段 Runtime | 按域搬出 `menu.rs`/`alert.rs`/`toast.rs`/`scroll.rs`/`text_input.rs`（用 `impl Runtime` 分文件即可，不改 API），单文件目标 ≤1200 行 | L |
| 6 | **P0** | `draw_icon` 2166 行 | `primitives.rs:742` | 按图标族拆 `icon_*.rs` 子模块或 `match` 分派到小函数，每个 ≤150 行；保持 `draw_icon` 签名 | M |
| 7 | **P1** | 渲染/布局每帧克隆整片 `Props`+`children` | `render.rs:1459-1463`、`runtime.rs:4125` | `render_node` 改传 `&Node`/索引，按需借用字段（`kind`/`props` 用引用）；`children` 用 `&[usize]`；加「无每帧 clone」基准或计数断言 | M |
| 8 | **P1** | HLSL 124 行逐字复制 | `shaders.rs:157` ↔ `smooth_liquid/gpu.rs:166` | 抽出 `const NATIVE_GLASS_HLSL: &str` 由两处 `include_str!`/`format!` 共享 | S |
| 9 | **P1** | 滚动条两套实现 | `glass-view/src/render.rs:238-330` vs `glass-ui/src/scrollbar.rs` | 让 glass-view 复用 `ScrollbarState::compute_geometry`/`scroll_from_drag`，删本地 4 个函数 | M |
| 10 | **P1** | 两套 Win32 宿主分叉 | `glass-starter/src/host.rs` vs `glass-view/src/host.rs`（42+32+14 行相同块） | 决定 starter 去留：保留则复用 glass-view host 的消息循环/CLI，或将其标为 legacy 并在 README 顶部引导到 `glass-view` | M |
| 11 | **P1** | clippy 123 warnings（含 30 type_complexity / 14 浮点比较 / 10 too_many_arguments） | `cargo clippy --workspace --all-targets` | 加 CI 门禁 `-D warnings`；先批量修 `neg_cmp_op_on_partial_ord`（用 `total_cmp`/`matches!`）与 `type_complexity`（引入 type alias） | M |
| 12 | **P1** | 7 个零引用/遗留入口（engine 3、glass-ui 4）+ 旧 `draw*` 无 deprecated | §2.2 | 删除或标 `#[deprecated(note=...)]`；优先 `clear_rtv`、`blit_region_to_backbuffer`、`draw_fused_icons`、`draw_calendar_popover` | S |
| 13 | **P1** | 测试 helper 5 份重复 + 6 个 ignore doctest 从不编译 | `tests/{declarative,finalizer,interaction,limits,polish}.rs:11-23`；doctest 7 ignored | 建 `tests/common/mod.rs`；把 host 示例 doctest 改为 `no_run` 或抽 `examples/` 用 `cargo build --examples` 校验；补 1 个 demo/starter 冒烟单测（`--shot` 到临时文件） | S/M |
| 14 | **P2** | `glass-win` 86 unwrap（capture 41、engine 37）与 2 `panic!` | §1.4 | 可失败路径改 `Result`；`capture.rs` 先做边界检查再索引 | M |
| 15 | **P2** | `glass-ui` 兼容层（20+ `legacy` 注释、77 `allow`）+ `glass-demo` 12 个巨型函数 | `popovers.rs:661-1000`、`docs` 无迁移表 | 写 `docs/GLASSUI_MIGRATION.md` 列旧→新对照；demo 的 `render_*` 抽 `scene/` 子模块（可选） | L |

---

## 5. 局限与疑点

- 函数长度用括号配平估算，宏/嵌套字符串可能带来 ±数行误差；重复块基于归一化文本，不代表语义等价（如两处 HLSL 已人工确认逐字一致）。
- 零引用统计覆盖仓库 + `docs` + 外部只读工程 `DefaultProject/Test/*`，因此"零引用"数偏保守（真实死代码可能更多）。
- 未做运行时性能基准；每帧 clone 与 per-frame GPU state 创建是从代码路径直接判定的分配/开销，不含量化 FPS 数据。
- `docs/GLASSUI_SWIFTUI27.md:385` 类安卓表述未在本轮 Windows 审计范围内逐一核验。
