# GlassUI Starter

> **新应用首选声明式 `glass-view`**（retained 视图树 / 状态绑定 / 自动布局与命中 / 动画 / 完整宿主，指南见 [docs/GLASSUI_DECLARATIVE.md](../../docs/GLASSUI_DECLARATIVE.md)，示例 `cargo run -p glass-view-demo`）。  
> `glass-starter` 是**立即模式**（`glass-ui` + `glass-win`）的宿主模板与学习参考：适合需要手写 D2D 阶段 / 自定义绘制 / 直接复用立即模式组件的场景；它自身不依赖 `glass-view`。

`glass-starter` 是一个可直接编译、运行的 Windows 桌面模板：用当前公开的 `glass-ui` 立即模式组件 API（state / options 构建器）搭出「GlassUI Starter · 任务清单」小应用，让新应用不必再从 `glass-demo` 复制大量 Win32 / DirectComposition / DPI / 消息循环 / IME 代码。

> 这是**接入模板**，不是完整 App 框架。宿主部分（`src/main.rs` + `src/host.rs`，152 + 529 = 681 行）可以复制到新项目；`src/app.rs` 是可直接替换的示例业务页面；`src/blank.rs`（267 行）是 `--blank` 的“画布 + 浮层”最小起点。需要 retained 视图树 / 自动 diff 时请改用同仓 `glass-view`，而不是在本模板上扩展。

![预览](preview.png)

## 运行

在 `windows/` 目录执行：

```powershell
cargo run -p glass-starter
```

可选参数：

- `--dark`：以深色外观启动
- `--page 0|1`：启动页（0 = 任务清单，1 = 偏好）
- `--blank`：启动到**空白最小模板页**（`src/blank.rs`）：page 层 raw 画布 + 一个 `GlassPanel` + 一个 `GlassButton` / 圆角方形 `GlassIconButton`；滚轮缩放画布（示范 `WM_MOUSEWHEEL` → `AppState::on_wheel`）
- `--sheet`：启动时打开「新建任务」Sheet
- `--details`：启动时展开「高级选项」
- `--confirm`：启动时打开「清除已完成」确认对话框
- `--shot <png>`：不显示窗口，先渲染一帧暖帧并 present，再渲染最终帧但**不** present；随后调用 `GlassEngine::capture_after_present(path, false)`（先把当前 backbuffer 拷到 staging，再 present，再写 PNG），按约定顺序清理并退出（冒烟 / 回归用）。输出尺寸仍等于窗口客户区（125% 缩放下默认 1475×950 px）

构建并截图：

```powershell
cargo check -p glass-starter
cargo build -p glass-starter
.\target\debug\glass-starter.exe --shot ..\starter-smoke.png
.\target\debug\glass-starter.exe --shot ..\starter-prefs.png --page 1 --details
.\target\debug\glass-starter.exe --shot ..\starter-dark.png --dark --page 1
.\target\debug\glass-starter.exe --shot ..\starter-sheet.png --sheet
.\target\debug\glass-starter.exe --shot ..\starter-blank.png --blank
.\target\debug\glass-starter.exe --shot ..\starter-blank-dark.png --blank --dark
```

> 做“画布 + 浮层”类应用（地图、看板、画板）时，若走立即模式路线可以从 `src/blank.rs` 起步：它只有约 267 行，结构是 page 层 raw 画布 → `blit_to_backbuffer` → `GlassContext::from_engine` → 一个 `GlassPanel`，面板内容闭包（无 active D2D）里直接放 `GlassButton` / `GlassIconButton`，raw `Text` 用 `d2d_session` 包裹。`app.rs` 里为它只保留了委托入口（`set_blank` / `pointer_*` / `on_wheel` / `render_frame` / `step` / `escape`）。

## 文件职责

| 文件 | 约行数 | 职责 |
| --- | ---: | --- |
| `src/main.rs` | 152 | CLI 解析（`--shot`/`--dark`/`--page`/`--blank`/`--sheet`/`--details`/`--confirm`）；每显示器 DPI 感知与 COM 初始化；`--glass-worker` 捕获子进程入口；创建窗口与 `GlassEngine`；截图模式的“渲染暖帧 → 最终帧 `render_without_present` → `capture_after_present`（暂存 → present → 写 PNG）→ 清理退出”和正常模式的“ShowWindow → 计时器/消息循环 → 清理”编排 |
| `src/host.rs` | 529 | **可复制宿主模板**：无边框 DComp 窗口创建、DWM 圆角/深色/关闭系统亚克力、`WM_NCCALCSIZE`/`WM_NCHITTEST`/`WM_GETMINMAXINFO`、标题栏拖动与 7px 缩放边框、最小尺寸、DPI/resize、`SetTimer` 帧定时器、`GetMessageW` 消息循环、全部鼠标（含 `WM_MOUSEWHEEL` → `AppState::on_wheel(x, y, delta)`，屏幕坐标转客户区 dp）/键盘/IME 消息转发、`render_now` / `render_without_present`、`SidebarLiquid::sync_window` / `handle_frame` 接线、截图与退出 |
| `src/app.rs` | 1291 | **示例应用**：`AppState`、命中测试与事件路由、页面布局、声明式渲染（硬表面 + glass 控件 + 弹层）、业务动作（添加/完成/筛选/清除/切页/主题/重置）；`on_wheel` 对普通页为空实现，`--blank` 时把事件与渲染委托给 `blank::BlankPage`；`render` 以 present 收尾，`render_without_present` 供截图路径使用 |
| `src/blank.rs` | 267 | **`--blank` 空白最小模板页**：`BlankPage`（点击计数、滚轮缩放 0.5–2.0、hover/press）；`render` 画 page 层 raw 画布（网格 + 圆环 + `Text` 标题）→ `GlassContext::from_engine` → `GlassPanel`（`radius(22).padding(16)`）→ 闭包内 `d2d_session` 画文本 + `GlassButton::draw_with` + `GlassIconButton::draw_with(.radius(10).icon_size(16))`；命中矩形由 `BlankPage` 在渲染时记录 |
| `preview.png` | - | 默认任务页截图（由 `--shot` 生成；仓库内版本已无损压缩为 85 KB / RGB 1475×950，像素与原图逐一相同） |
| `Cargo.toml` | - | 依赖仅使用 workspace 内的 `glass-core`、`glass-win`、`glass-ui` 与现有 `windows` 依赖 |

复制到新项目时：保留 `main.rs` 的宿主编排和 `host.rs`，把 `app.rs` 换成自己的 `AppState` / `render` 即可；更推荐直接删掉任务清单业务、保留 `blank.rs`（或照它重写自己的页面模块）。`host.rs` 只通过 `AppState` 的公开方法交互：`set_viewport`、`set_active`、`pointer_down/move/up`、`on_wheel`、`escape`、`toggle_sidebar`、`submit_task`、`step(dt)`、`render(&mut engine)`、`input` / `new_task` / `dirty` 等。

### `page_context()` 是什么

`app.rs` 里的 `page_context()` 是**page 层 raw 绘制专用的手填 `GlassContext`**：它只在 `engine.begin_d2d(Some(&engine.pool.page), ...)` 录制期间传给 `draw_hard_content` / `draw_sidebar`，为 raw 的 `Text` / `fill_*` 提供颜色与占位 backdrop，**不会执行任何 blur**，也不能拿它去画玻璃控件。玻璃阶段一律使用 `GlassContext::from_engine(engine, &theme, dark, accent)`（内部自动完成 Chrome 角色模糊并绑定 backdrop，不需要手填九个字段）；`glass-starter` 之外的业务代码不要模仿手填 `GlassContext`。

## 模板覆盖的能力

- **宿主**：`WS_EX_NOREDIRECTIONBITMAP` + DirectComposition 窗口；DWM 圆角（`DWMWCP_ROUND`）、深色属性（`DWMWA_USE_IMMERSIVE_DARK_MODE`）、关闭系统背景材质（`DWMSBT_NONE`）；去掉系统顶部非客户区并保留系统缩放/贴靠/最大化；拖动标题栏；`WM_GETMINMAXINFO` 最小 900×600 dp；`WM_SIZE` / `WM_DPICHANGED` 更新引擎并重排；`WM_MOUSEWHEEL` 把屏幕坐标转客户区 dp 后调用 `AppState::on_wheel(x, y, delta)`（delta 以 120 为一格）。
- **空白模板页**：`--blank` → `BlankPage`（`src/blank.rs`）：page 画布（网格 + 随滚轮缩放的圆环）+ `GlassPanel` + `GlassButton` / `GlassIconButton`（后者示范 `.radius(10.0).icon_size(16.0)` 的圆角方形图标按钮），按钮点击计数、未按下即不触发。
- **帧循环**：`SetTimer(hwnd, 1, 8ms)` + `GetMessageW`；仅在 `AppState::step(dt)` 报告有动画或 `dirty` 时重绘，输入框聚焦时因光标闪烁持续重绘。
- **顶部 chrome**：`ChromeMetrics::for_header(header, 232.0, fraction).with_content_right(...)` 计算布局；`TrafficLights`（可点击关闭/最小化/最大化）、`SidebarToggleCapsule`（折叠/展开）、`HistoryNavCapsule`（页面后退/前进）、页标题。
- **侧栏**：`GlassSidebar::draw` + `SidebarOptions`（品牌、章节、激活项、hover、`SidebarFooter`、`Solid`/`Veil`）；`SidebarLiquid` 在启动、窗口移动、resize、每帧动画中调用 `sync_window`，在 `WM_SMOOTH_GLASS_FRAME` 中调用 `handle_frame`，`became_ready` 时重绘；截图模式固定使用实底。
- **状态对象（四类全部接入）**：`ToggleState`（“仅显示未完成”筛选、“专注时通知”）、`SliderState`（每周目标 0–20，含拖动 1:1 与程序设值弹簧）、`SegmentedState`（新任务优先级 低/中/高）、`DisclosureState`（高级选项）；每次 `step(dt)` 后直接 `draw`，业务只改逻辑值。
- **按钮与弹层**：`GlassButton::draw_with`（添加、新建任务…、清除已完成、切换深/浅色、重置示例）；`GlassSheet::draw_with`（新建任务，内嵌 `GlassTextField`，完成即加入清单）；`GlassConfirmationDialog::draw`（清除已完成，破坏性操作）。
- **文本**：`Text` 构建器；`truncate_text` 用于长任务标题与状态行的单行省略；高级选项内演示 `Text::wrap(true).max_lines(2).truncate(true)` 并用 `measure()` / `draw_auto_height()` 把实时测量结果直接画在界面上。库侧 `GlassTooltip::measure_text(engine, text)` 用 `Text::new(text).size(10.5).weight(FontWeight::Medium).measure(engine, 100000.0)` 真测量 + 24 dp 内边距并 clamp 到 64..320 dp（旧 `GlassTooltip::measure` 字符估算保留）；`GlassTooltip::draw_placed(..., bounds, placement)` 按 `bounds` 上下空间选位/翻转、水平居中并 clamp 到 `bounds`，旧 `GlassTooltip::draw` 行为不变。
- **图标 / 颜色工具**：`Icon` 新增 `Cursor`、`Undo`、`Redo`、`Rectangle`、`Circle`、`Text`、`Sticky`、`Line`、`Image`、`Layers`、`Frame`、`Hand`（`Grid` 沿用已有变体），保持 `Copy + PartialEq + Eq`，简单描边绘制；`ColorF::parse_css` 支持可选 `#` 的 `#RGB` / `#RRGGBB` / `#RRGGBBAA`（8 位按 RRGGBBAA，空白与大小写容忍），并提供 `to_hex_string`（`#RRGGBB`）、`mix`、`lighten`、`darken`。
- **输入**：`InputSession` + `TextInputState` + `GlassTextField`。`WM_CHAR` 插入字符；`WM_KEYDOWN` 路由 Backspace/Delete/方向键/Home/End 与 Ctrl+A/C/X/V，Enter 提交任务；点击输入框设置焦点（id = 1），点击其它位置或 Esc 取消。
- **IME**：`WM_IME_STARTCOMPOSITION` / `WM_IME_COMPOSITION` / `WM_IME_ENDCOMPOSITION` 已转发给 `InputSession::handle_ime_start/handle_ime_composition/handle_ime_end`；每帧绘制后若输入框聚焦则调用 `sync_candidate` 更新候选窗位置；即点即用位置集中在 `host.rs` 的 `WM_IME_*` 分支和 `render_now`。
- **两个业务页面**：任务清单页（输入/添加、任务行点击切换完成、仅显示未完成筛选、清除已完成、新建任务 Sheet）与偏好页（通知开关、每周目标滑块、优先级分段、高级选项展开、主题切换、新建任务 Sheet、重置示例）；通过侧栏导航项或 chrome 的历史导航切换。
- **正常退出清理**：`WM_DESTROY` → `PostQuitMessage(0)` → 跳出消息循环 → `KillTimer` → `uninstall_host` → `shutdown_glass_runtime(&mut engine, &mut sidebar_liquid, None)`（严格顺序：`stop_glass` → 释放侧栏透镜 → `LiquidGpu::close`）→ 释放宿主。

## 内容闭包（可组合内容）语义

`GlassSheet::draw_options` / `GlassSheet::draw_with`、`GlassPopover::draw_with_content`、`GlassDisclosureGroup::draw_with`（以及委托它的 `DisclosureState::draw_with`）把“容器壳”和“调用方内容”分层绘制：

1. 容器先在**自己的 D2D 会话**里画完 dimmer、玻璃表面、标题/副标题、内层卡片、箭头，或 header/分隔线，并 `end_d2d()`（Sheet 还会先弹出自己的 opacity layer）；之后才调用内容闭包。闭包执行时**没有 active D2D 会话，也没有外层 clip / opacity layer**。
2. 闭包内可以直接调用任意标准玻璃控件（`GlassPicker`、`SegmentedState::draw`、`GlassStepper`、需要自动反色离屏 mask 的按钮等）。原始 D2D 绘制（`Text::draw`、`GlassBadge::draw`、`draw_text`、`fill_rect` 等）要在闭包内自行 `engine.begin_d2d(None, None)` / `engine.end_d2d()`；标准玻璃控件必须放在这对 begin/end **之外**，由控件自己管理 D2D 会话。
3. 因为内容不再受外层 opacity / clip 保护，闭包只在进度达到 `glass_ui::popovers::CONTENT_REVEAL_THRESHOLD`（`0.995`）即**完全打开/展开**时调用，避免缩放或淡入动画中内容错位、溢出。低于阈值时只画容器壳，但 `SheetFrame` / `PopoverFrame` / `(header, total_h)` 的**当前帧几何仍会返回**（`anim_progress <= 0.004` 时 Sheet / Popover 仍返回默认帧）。`SheetFrame` 与 `PopoverFrame` 另带 `pub content_ready: bool`（`Default = false`）：构造帧时按本次 progress 是否达到 `0.995` 设置，低于阈值仍返回几何但 `content_ready == false`，宿主可据此判断内容闭包是否已执行/可命中；旧 `GlassPopover::draw` 返回 `Rect`、旧 `GlassSheet::draw` / `draw_with` 返回 `(Rect, Rect)` 的类型与行为不变。
4. 旧字符串入口 `GlassSheet::draw`、`GlassPopover::draw`、`GlassDisclosureGroup::draw` 只画纯 D2D 文本，**保持原来的 active D2D + opacity layer + clip 渲染与返回语义**；不要通过它们的字符串参数传入控件。

本模板的 `app.rs` 已按此实现：Sheet 与“高级选项”闭包内直接调用 `GlassTextField::draw`，把 `Text::draw` / `Text::draw_auto_height` 包在 `engine.begin_d2d(None, None)` / `engine.end_d2d()` 中；`--sheet` 与 `--page 1 --details` 截图即这两种闭包的回归样例。

## 未包含 / 已知边界

- **本模板自身**没有通用 `View` trait、retained 视图树、自动 diff、`@State` 宏或环境值继承；`app.rs` 是“立即模式渲染 + 手写命中测试”的示例，不是框架。**同仓 `glass-view` 提供声明式 retained 视图层**（`Element` 树 / `App::body` / `State/Binding` / 自动布局与命中 / `.alert` / `.action_sheet` / `.sheet` / `.popover` / `.menu` / UIA / 完整宿主），见 [docs/GLASSUI_DECLARATIVE.md](../../docs/GLASSUI_DECLARATIVE.md)；starter 不依赖它，新应用应优先选它。
- 任务列表未包含滚动/虚拟化：超出卡片可见行数的任务会显示“还有 N 项未显示”，不会滚动；侧栏也没有注入额外的滚动目录内容。
- 没有 demo 级高级效果：`SmoothGlassPopup` 多浮窗/右键菜单、Toast、命令面板、Inspector、日期/时间/颜色选择器、菜单栏、嵌套子菜单、图表等均未包含；`WM_SMOOTH_GLASS_FRAME` 的 `frame.other` 被直接忽略。
- live-liquid 侧栏依赖库的捕获子进程（本 exe 以 `--glass-worker` 被库重新拉起）和系统 Magnification 支持；当捕获不可用或处于 `--shot` 模式时会自动退回实底侧栏（`engine.sidebar_liquid_ready == false`），期间 `SidebarLiquid` 仍按约定同步，不需要额外的应用代码分支。
- 没有系统托盘、单实例、配置/窗口位置持久化、多语言切换、无障碍/UIA 语义、触摸或触控板手势、减少动态效果的系统设置接入。
- 控件操作在“按下并在同一控件上抬起”时触发；滑块拖动用 `SetCapture` 捕获但无惯性；任务行没有双击编辑、右键菜单或拖拽排序。
- `app.rs` 的布局是固定 dp 坐标加简单列宽计算，没有用 `StackBuilder`/数学布局容器做响应式排布；窗口缩到最小时只保证不重叠（内容宽度有下限），不保证每一行都重新排布。
- `WM_DPICHANGED` 只把新 DPI 交给 `GlassEngine::resize` 并重算视口，没有显式应用 `lParam` 中 Windows 建议的缩放后窗口矩形。
- `glass-ui` 的 `GlassButton::draw_with` 默认把禁用按钮**弱化绘制**：`enabled(false)` 且 `hide_when_disabled(false)` 时以 `opacity * disabled_opacity`（默认 `0.42`）调用 `draw_alpha`，`Response.hovered` / `Response.pressed` 均为 `false`；`ButtonOptions::hide_when_disabled(true)` 恢复旧的“跳过绘制”行为。两个字段都有同名 const builder。模板中的按钮仍未设置 `enabled(false)`（保持可点击），由状态栏提示（例如没有已完成任务时显示“没有已完成的任务可以清除。”）。

## 验证记录

当前状态（2026-12-31，`windows/` 目录）：`cargo test --workspace --no-fail-fast` → **220 passed / 7 ignored / 0 failed**（含 `glass-view` 75 项；`glass-win` 的 1 个 GPU 探针与 6 个文档示例按设计 ignored）。

```powershell
cargo test --workspace --no-fail-fast                              # 220 passed / 7 ignored / 0 failed
cargo check --workspace --all-targets                              # exit 0
cargo build -p glass-starter -p glass-demo -p glass-view-demo      # exit 0
.\target\debug\glass-starter.exe --shot ..\starter-smoke.png      # exit 0，默认任务页 1475×950，PNG 约 5.6 MB（未压缩存储），画面正常
.\target\debug\glass-starter.exe --shot ..\starter-sheet.png --sheet  # exit 0，Sheet 与内容闭包正常可见
.\target\debug\glass-demo.exe --shot ..\demo-smoke.png             # exit 0，demo 冒烟截图 1280×800 正常
```

另外验证过：`--page 1 --details`、`--dark --page 1`、`--sheet`、`--confirm`、`--blank` 的截图；以及真实显示窗口的运行模式（窗口标题正确并可响应、live-liquid 捕获 worker 子进程被拉起、发送 `WM_CLOSE` 后进程以退出码 0 正常结束且无残留子进程）。

## 说明

- `--shot` 在窗口未显示时先渲染并提交一帧暖帧，再渲染最终帧但不 present，由 `capture_after_present(path, false)` 先把当前 backbuffer 拷入 staging、再 present、再写 PNG。这样 PNG 一定是最后渲染的那一帧（`DXGI_SWAP_EFFECT_FLIP_DISCARD` 下 `capture_png` 若在 present 之后调用会读到翻转回收的旧缓冲）。此时 `SidebarLiquid` 不参与，侧栏是实底版本；只有在真实运行模式才会尝试 live-liquid 覆盖层。
- 本机 125% 缩放下默认窗口截图为 1475×950 px（1180×760 dp），`--shot` 写出的 PNG 约 5.6 MB（引擎 `png.rs` 使用未压缩 DEFLATE 存储块；仓库内 `preview.png` 已另行无损压缩为 85 KB，RGB 像素与原图逐一相同）。
- 新增本 crate 后 `windows/Cargo.lock` 自动多出一条 `glass-starter` 包记录；没有引入 workspace 之外的新依赖。
- 当前只支持单窗口单页面宿主；如果需要多个窗口，请为每个窗口各自创建 `GlassEngine` 与 `Host`（静态宿主指针目前是单例，需改成按 `HWND` 索引）；多窗口 / 声明式场景可直接评估 `glass-view`。
