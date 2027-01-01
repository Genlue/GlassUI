# GlassUI 声明式视图层（`glass-view`）

> 适用于 `windows/glass-view`（lib 名 `glass_view`）与示例 `windows/glass-view-demo`。
> 基于 2026-12-31 的工作树；`glass-ui` 既有公开签名完全不变，声明式层是**纯增量** crate。

`glass-view` 为 GlassUI 增加 **retained 视图层**：应用只描述 `状态 → UI`（`Element` 树），
运行时负责协调（reconcile）、自动布局、命中测试、事件分发、焦点 / 文本输入 / IME、弹簧动画
与渲染顺序。**应用代码里不出现手算 `Rect`、`layout()`、`hit_test`、`pointer_down`、
`begin_d2d`、`present`、`blur_pass`、`GlassContext`。**

- 设计、API、SwiftUI 27 对照、修饰符与限制：本文档
- 底层组件阶段规则 / 固有尺寸：`docs/GLASSUI_WINDOWS_API.md` §2 / §2.1 / §15
- 官方模板：**`windows/glass-starter`**（官方 `glass-view` 声明式应用模板，只依赖 `glass-view`，`cargo run -p glass-starter`，见 §11）—— 骨架是**标准窗口外壳** `window_shell`：贴窗口左缘、通栏全高的**高浓度玻璃侧栏**（浓磨砂 / 实底 `GlassSurfaceRole::Sidebar`）+ 顶部 macOS 27 窗口 chrome（三色交通灯 + 侧栏切换胶囊）+ 右侧 detail（见 §3.2「窗口外壳」与 §1）
- **完整展示应用：`windows/glass-demo`**（纯 `glass-view`，只依赖 `glass-view`；标准窗口外壳 + 概览 / 组件库 / 材质与光学 / 设置四页，`cargo run -p glass-demo`，见 §12）
- 轻量示例：`windows/glass-view-demo/src/main.rs`（461 行，含 1 个完整 App，同样用 `window_shell` 标准外壳：贴边浓玻璃侧栏 + chrome + detail 内的任务控件卡片 / 概览卡片）；逐控件单点示例 bin 见 §10
- 截图：**仓库不再存放截图**（仓库根 `glass-view-*.png` 已由 `.gitignore` 的 `/*.png` 忽略）。下文提到的 `glass-view-default.png`、`glass-view-active-dark.png`（`--preset active --dark --click 715,225`，悬停弹簧卡片 + 过滤后列表 + 草稿联动）、`glass-view-toast-kinds.png`（Success/Warning/Info + action）、`glass-view-menu-rich.png`（图标 + 快捷键 + 分隔线 + 选中 + 禁用）、`glass-view-editor-selection.png`（`text_editor` 跨行选区高亮）以及 **§7 限制清单批次截图**（`glass-view-limits` 示例）：`glass-view-limits-caret.png`（单行框点击「上海|周末」后输入 X → `上海X周末`）、`glass-view-limits-drag.png`（`text_editor` 真实 DirectWrite 跨行拖选高亮）、`glass-view-limits-selection.png`（失焦后选区仍以较淡 accent 绘制）、`glass-view-limits-alert.png`（`.alert` 模态对话框）、`glass-view-limits-scroll.png`（横向滚动条 + 拖动 thumb 后的纵向滚动）、`glass-view-limits-dark.png`（浅色窗口内 `.dark(true)` 卡片：深色玻璃按钮 / 输入框 / 嵌套 `.dark(false)`）、`glass-view-limits-toast.png`（一次触发 5 条只显示 3 条，其余排队），均由 `glass-view-demo/src/bin/glass-view-*.rs` 等示例 bin 用 `--shot <png>` 重新生成到仓库根（命令见 §10 末尾）

---

## 1. 一分钟上手

```toml
[dependencies]
glass-view = { path = "../windows/glass-view" }
```

```rust
use glass_view::prelude::*;

struct Counter { count: State<i32> }

impl App for Counter {
    fn new(cx: &mut AppCx) -> Self {
        Self { count: cx.use_state(|| 0) }
    }

    fn body(&mut self, _cx: &mut Cx) -> Element {
        let n = self.count.get(); // 读取即订阅：count 变化会自动重跑 body
        glass_panel(
            vstack(vec![
                text(format!("计数：{n}")).font_size(18.0).font_weight(FontWeight::SemiBold),
                hstack(vec![
                    button("+1").on_click({
                        let c = self.count.clone();
                        move || c.update(|v| *v += 1)
                    }),
                    button("清零").style(GlassButtonStyle::Bordered).on_click({
                        let c = self.count.clone();
                        move || c.set(0)
                    }),
                ])
                .spacing(8.0),
            ])
            .spacing(12.0),
        )
        .padding(20.0)
        .width(320.0)
    }
}

fn main() {
    glass_view::host::launch::<Counter>(Default::default());
}
```

```powershell
cd windows
cargo run -p glass-view-demo --bin glass-view-demo           # 交互运行
cargo run -p glass-view-demo --bin glass-view-demo -- --shot ..\glass-view-default.png
cargo run -p glass-view-demo --bin glass-view-demo -- --preset active --dark --shot ..\glass-view-active-dark.png
```

宿主 CLI：`--shot <png>`（可信单帧：`render_without_present` + `capture_after_present`，截图前
`settle_animations()` 保证确定性）、`--dark`、`--size WxH`（dp）、`--ui-scale <f32>`（全局 UI 缩放，覆盖 `AppOptions::ui_scale`，1.0 = 基准刻度）、`--click x,y`（dp，可重复，
经真实 `hit_test → pointer_down/up → State` 管线合成点击）。应用自定义参数可继续用
`--preset active` 这类 flag，在 `App::new(cx)` 里通过 `cx.arg_value("--preset")` / `cx.has_flag("--dark")` 读取。

**标准窗口外壳（官方模板 = 标准形态，从这里开始写新应用）**：窗口骨架**不是**浮在空中的圆角玻璃侧栏，而是 `window_shell(侧栏描述, detail)` —— **贴窗口左缘、通栏全高的高浓度玻璃侧栏**（`GlassSurfaceRole::Sidebar`：`--shot` / 无实时镜头时是 macOS 实底 `#ECEEF2` / `#15161A`，交互窗口里由宿主 `SidebarLiquid` 实时透镜 + 75–85% 浓 veil 承载；无圆角、无外边距、无悬浮阴影）+ 顶部 52dp titlebar 区的**三色交通灯**（红=关闭 / 黄=最小化 / 绿=缩放切换）与**侧栏切换胶囊**（点击或 `Ctrl+B` 折叠/展开，宽度弹簧动画）+ 侧栏导航行（图标 + 标题 + 可选计数 badge、选中胶囊弹簧、hover、`on_select`）（**默认不声明 footer**：侧栏底部保持连续的侧栏玻璃；只有真的需要底部固定提示 / 状态时才自行 `.footer(title, subtitle)` / `.footer_title(title)`，即使声明也只是细线 + 文案、不再画不透明色带）；右侧 `detail` 是任意声明式 `Element` 树，自动填满剩余宽度。**什么时候用什么**：页面内容卡片 / 分节 / 分组用**纯色** `card(..)`；真正浮在内容之上的 chrome 与浮层（popover 内容、sheet 内容、浮动工具栏）用 **`glass_panel(..)`**；**窗口骨架一律用 `window_shell`**。

```rust
use glass_view::prelude::*;

fn body(&mut self, cx: &mut Cx) -> Element {
    let page = self.page.get();
    let sidebar = SidebarSpec::new("GlassUI")              // 品牌标题（侧栏顶部，交通灯下方）
        .section_title("导航")
        .item(SidebarItem::new(Icon::Check, "任务清单").badge(3).on_select({ /* 改 State */ }))
        .item(SidebarItem::new(Icon::Gear, "偏好").on_select({ /* 改 State */ }))
        .active(page);                                      // 选中行（胶囊弹簧滑过去）
        // 可选：仅当需要底部固定提示 / 状态时声明；默认 None，不占高度、不画色带
        // .footer("版本 1.0", "Ctrl+B 折叠侧栏")
    window_shell(sidebar, detail)                           // 左侧贴边通高浓玻璃侧栏 + 右侧 detail
}
```

`windows/glass-starter` 就是这套外壳的官方模板（`src/pages.rs::sidebar_spec` + `App::body` 一行 `window_shell(...)`）；细节见 §3.2「窗口外壳」、§11 与 `windows/glass-starter/README.md`；`glass-view-demo` 是更完整的示例集（§10）。

---

## 2. 架构与设计

```text
        App::body(&mut Cx) -> Element            （仅 dirty 时重跑）
        App::backdrop(&mut Cx) -> Option<Element>（同一重建阶段求值；None = 纯色窗口背景）
                  │
                  ▼
   reconcile：扁平 pre-order Node arena，按「路径 + 显式 key」复用实例 id
                  │   - 命中旧路径 → 复用 NodeState（控件弹簧、文本编辑状态、动画、焦点）
                  │   - 新路径 → 新建 NodeState；带 .transition() 的节点以透明+下落进入
                  ▼
   layout（纯 Rust，无 GPU）：measure → arrange，产出每节点 Rect + 裁剪链 + scroll_max
                  │   TextMeasure trait：ApproxTextMeasure（默认/测试）/ FakeTextMeasure（单测）
                  │                       / EngineTextMeasure（宿主：glass_ui::measure_text_weighted）
                  ▼
   visual pass：每节点动画弹簧 → visual rect（offset/scale，祖先 offset 累乘进子节点）
                  │                     + eff_opacity（祖先乘法）+ eff_enabled + vclip
                  ▼
   hit_test：逆 pre-order（后绘制在上）→ 裁剪 / enabled / .hit_test / 透明度 → 顶层命中
                  │   回调：on_hover / on_press / on_click；叶片控件内建按下/拖动语义
                  ▼
   render：page 层 = 纯色 theme.window_bg(dark) + 可选 App::backdrop raw 舞台 → blit
                  │         → GlassContext::from_engine（Chrome blur）
                  │         → 按树顺序绘制 Panel / Card / 控件（复用 glass-ui 现有 draw API）
                  ▼
   present(false)（截图模式由宿主 capture_after_present 完成）
```

要点：

1. **声明式描述是纯数据**：`Element` 只包含 `kind + props + children + key`，没有任何 `Rect`。
   回调是 `Rc<dyn Fn()>` / `Rc<dyn Fn(bool)>`，通常捕获克隆后的 `State` 句柄。
2. **不重建 D3D 资源**：运行时只发 draw call；字体、纹理、backdrop 全由 `glass-win` 持有。
3. **脏标记**：`State::get/set/update` 使用 `Rc<StateSignal>` + 线程局部追踪器（`state::track`）。
   `App::body` 与控件同步（`binding.get()`）期间读取的状态会自动订阅当前 `Runtime`；
   任一 `State` 变化 → 置 `dirty` → 调宿主 waker（`PostMessageW(WM_APP+1)`）→ 下一帧重跑 body。
   干净状态下 `Runtime::sync()` 为 O(nodes) 空转，不重跑 body。
4. **diff 保留状态**：节点路径 = 父路径 + 子索引（或 `k:<key>`）；`for_each` 自动为每项加
   `.key(...)`。同路径节点复用同一 `NodeState`，因此增删 / 排序列表后焦点、文本编辑缓冲、
   toggle 弹簧、动画状态都跟着 key 走（见 `keyed_diff_preserves_widget_state_and_order` 测试）。
5. **窗口背景默认纯色，彩色背景由 App 自己声明**：page 层只有一种默认内容——纯色
   `theme.window_bg(dark)`（与 `clear_backbuffer` 同色），`--shot` 与交互宿主一致；运行时**不**硬编码
   任何彩色光斑 / 渐变。需要玻璃折射彩色内容的页面（例如材质演示）由 App 覆写
   `App::backdrop(&mut Cx) -> Option<Element>` 返回一棵**声明式 raw 舞台**（`zstack` + `rectangle().fg(..).radius(..).offset(..)`
   等），运行时在重建阶段把它按整窗视口布局并缓存在独立 arena，渲染时画在 page 层（纯色之上、停靠侧栏与所有玻璃之下）。
6. **阶段纪律**：所有渲染走 `render_frame`：`clear_backbuffer → begin_d2d(page) → 纯色背景 + 可选 backdrop → end_d2d →
   blit → GlassContext::from_engine → 树绘制 → present`。树绘制时：
   - `Panel` / `Card` 通过 `GlassPanel::draw` / `GlassCard::draw_composable` 的内容闭包递归子树（闭包内无 active D2D）；
   - 文本 / 图标 / 自定义 raw 用 `d2d_session` 自包；
   - Button / IconButton / Toggle / Slider / Segmented / SearchField / TextField 等只调用 `glass-ui` 既有
     state / options API（`ToggleState::draw`、`SliderState::draw`、`SegmentedState::draw`、
     `GlassButton::draw_with`、`GlassSearchField::draw_frame` …），不新增阶段。

---

## 3. 公开 API 清单

### 3.1 `App` / 上下文

| 项 | 说明 |
| --- | --- |
| `trait App: 'static { fn new(cx: &mut AppCx) -> Self; fn body(&mut self, cx: &mut Cx) -> Element; fn on_key(&mut self, cx: &mut Cx, key: KeyEvent) -> bool { false } fn backdrop(&mut self, cx: &mut Cx) -> Option<Element> { None } }` | 应用入口；`body` 只应为应用状态的纯函数；`on_key` 可选，接收未被控件 / 菜单消费的键盘事件，返回 `true` 表示已消费（见 §3.3「键盘路由」）；`backdrop` 可选（默认 `None`）——**可选的窗口背景**：返回 `Some(el)` 时运行时把这棵声明式树按整窗视口（`cx.viewport()`）布局并 raw 绘制在 **page 层**（纯色 `theme.window_bg(dark)` 之上，停靠侧栏与所有玻璃之下），供玻璃模糊 / 折射取样。只支持 raw 图元：`zstack / vstack / hstack / scroll_view`（容器 + `.clip(true)`）、`rectangle`（`.fg / .radius / .border`）、`divider`、`text`、`icon`、`badge`、`spacer`，均支持 `.opacity / .offset / .scale / .background(..)` 与 `.dark(bool)`；**玻璃控件（`panel / card / button / 输入框 / 各类 widget）及其子树被忽略**。背景是纯色（`None`）还是彩色舞台完全由 App 决定；`backdrop()` 在重建（sync）阶段求值、不在渲染里调用，读取 `State` 的订阅语义与 `body()` 完全相同（写入 → dirty → 下一次 `body + backdrop`），`cx.use_state` 在 `backdrop` 中使用独立的 hook 命名空间（与 `body` 的调用顺序互不影响）；每次重建静态生效（无进场 transition / 弹簧动画），不参与命中 / 焦点 / UIA。`Runtime::backdrop_active()` / `BackdropPrimitive` 列表（`Runtime::backdrop_primitives()`）可无 GPU 断言 |
| `AppCx::{use_state, args, arg_value, has_flag, viewport, dark}` | `new` 阶段：创建持久 `State`、读取命令行与初始视口 |
| `Cx::{use_state, viewport, dark, set_dark, request_focus, toast, toast_with, toggle_sidebar, sidebar_collapsed}` | `body` 阶段按调用顺序稳定的 hook `State`；`set_dark(bool)` 切全局明暗（`dark()` 立即反映，触发重建 + 重绘 + 唤醒宿主）；`request_focus(key)` 聚焦指定 key 的可聚焦节点；`toast(msg)` 弹默认 Info 运行时计时 Toast；`toast_with(msg, ToastOptions)` 指定 kind / duration / action（见 §3.3「Toast」）；`toggle_sidebar()` 折叠/展开 `window_shell` 的停靠侧栏（宽度弹簧）；`sidebar_collapsed()` 读取当前停靠侧栏折叠态（切换时运行时自动重跑 `body`，detail 可据此让开窗口左上角的交通灯 + 切换胶囊，见 §3.2「窗口外壳」）。`on_key` 中可用除 `use_state` 外的方法 |
| `ActionCx`（`Clone` 命令句柄） | `ActionCx::{dark, set_dark, request_focus, toast, toast_with, toggle_sidebar, sidebar_collapsed}` —— 与 `Cx` 同名语义，但用于**事件回调**（`Element::on_click_cx / on_hover_cx / on_press_cx / on_submit_cx`、`MenuItem::on_select_cx`）。命令推入运行时队列，回调返回后立即统一执行（重建 / 焦点 / Toast / 唤醒宿主），无需 `pending_*` State 队列；`--shot` 脚本每一步后 settle，命令即时可见 |
| `Component` 约定 | 普通函数 `fn my_widget(cx: &mut Cx, ...) -> Element` 即组件；任意 `impl Fn(&mut Cx) -> Element` 可直接调用 |

### 3.2 元素构造（`glass_view::prelude::*`）

| 构造器 | 说明 / 固有尺寸 |
| --- | --- |
| `vstack(children)` / `hstack(children)` / `zstack(children)` | 默认 spacing 8 / 8 / 0；VStack 交叉轴默认 `Stretch`，HStack 默认 `Center`，ZStack 默认 `Center` |
| `spacer()` | 主轴 `flex(1)` 弹性空白 |
| `text(s)` | 默认 13dp Regular、单行、截断；`.font_size / .font_weight / .fg / .text_align / .wrap / .max_lines / .truncate` |
| `icon(Icon)` | 默认 18dp；`.icon_size / .fg / .stroke` |
| `button(label)` | 32dp 高，内含文字+图标固有宽度；`.icon / .trailing_icon / .leading / .style(GlassButtonStyle) / .on_click` |
| `icon_button(Icon)` | 30×30；`.prominent / .radius / .icon_size / .tint(accent)` |
| `toggle(binding)` | 40×22，`Binding<bool>` 双向；复用 `ToggleState` 弹簧与按下透镜 |
| `slider(binding)` / `slider_range(binding, min, max)` | 14dp 高（`.label("…")` 时 32dp 含标签行）；拖动直接写绑定 |
| `segmented(labels, binding)` | 32dp 高，`Binding<usize>`；复用 `SegmentedState` 滑块弹簧 |
| `picker(binding, options)` | **菜单风格下拉 Picker**（SwiftUI `Picker` + `.pickerStyle(.menu)`）：`Binding<usize>` + `&[&str]`。触发器复用 `GlassPicker::draw_trigger`（当前选项文本 + chevron，高 32dp，固有宽 `max(120, 最宽选项 + 52)`，Stretch 栈拉满、`.width/.height` 可覆盖）。**弹层由运行时拥有**：点击触发器打开 `GlassPicker::draw_menu_aligned` 玻璃选项列表（`GlassPicker::menu_frame` 同一几何：`x = 触发器 x`、宽 `max(触发器宽, 164)`、选中行垂直居中对齐触发器、行高 32 + 上下 6 内边距；选中行 accent ✓ + 加粗；hover / 键盘光标行高亮；`0→1` 入场弹簧）；点击选项行 → 写 `binding` 并关闭（选中当前项只关闭不重建）；点击外部 / 触发器 / **Esc** → 关闭且吞掉该次点击（不穿透到底层）；↑ / ↓ 移动光标（从当前选中项起）、Enter / Space 确认、Tab 被吞掉；触发器可聚焦，关闭态 Space / Enter 打开。`.enabled(false)` 不可命中 + 窗口底色蒙层弱化 |
| `checkbox(binding, label)` | **复选框行**（`Toggle(.checkbox)`）：复用 `GlassCheckbox::draw`，高 24dp、固有宽 `16 + 9 + 文字宽`（Stretch 栈整行可点）；**点击整行**（框或 label 任意位置）切换 `Binding<bool>`，勾选标记弹簧动画（`0↔1`，snappy 0.20）；hover 自动传入；可聚焦，Space / Enter 切换；`.enabled(false)` 不可点 + 蒙层弱化 |
> **设计语言（Round 7，SwiftUI 27）**：① **嵌入内容面板纯色，玻璃只做悬浮修饰** —— 页面流里的卡片 / 分节 / 分组一律 `card(..)`（纯色 + hairline），只有真正浮在内容之上的 chrome 与浮层才用 `glass_panel(..)` / `.sheet` / `.alert` / `.popover` / `.menu` / Toast / Tooltip；② **大图标、大文字、粗文字、顶栏文字居中** —— 正文默认 16dp、控件标签 15dp SemiBold/Bold、大标题 34dp Bold、分节标题 20dp Bold；顶栏用 `top_bar(..)` 让标题在栏内居中；图标默认 22dp，工具栏 23dp、列表行 25dp、大图标 30dp。旧文档表里出现的 32dp 按钮 / 30dp 折叠头 / 24dp 单选行等旧尺寸已由 `TypeScale` / `IconScale` 取代。

| `radio_group(binding, options)` | **单选组**（`Picker(.radioGroup)`）：复用 `GlassRadioGroup::draw`，`Binding<usize>`。默认纵向：行高 24dp、行距 6dp、固有宽 `22 + 4 + 最宽选项`、高 `n*24 + (n-1)*6`；`.horizontal(true)` 改为单行等宽槽（每槽 `max(44, 22 + 4 + 选项宽)`，高 24dp）。点击选项写 `binding`；指针所在选项 `hovered_idx` 高亮；空白 / 行间隙点击不改值；`.enabled(false)` 不可点 + 蒙层弱化 |
| `stepper(binding, range, step)` | **数字步进器**（`Stepper`）：`Binding<f32>` + `RangeInclusive<f32>` + `step: f32`；复用 `GlassStepper`（右侧 `− / +` 胶囊 `min(78, w) × 30`，左侧数值文本/可选标签）。固有 `(150, 32)`（`.label("…")` 时按标签宽加宽：`max(150, 标签宽 + 26 + 78 + 12)`，数值文本为 `"标签  数值"`，小数位随 `step` 取 0 / 1 / 2 位）。点击 `−` / `+` 加减 `step` 并 clamp 到 `range`（到边界图标置灰、不越界、不改值）；半区按下 `PressFeedback` 缩放 + 按压面纱；点击左侧数值区不改值；`.enabled(false)` 不可点 + 蒙层弱化；`step` 非有限 / ≤0 或范围非有限时不改值 |
| `progress(value)` / `progress_ring(value, size)` | **线性 / 环形进度**（`ProgressView`，0..=1，越界夹取、NaN→0）。线性复用 `GlassProgressView::draw_linear`：固有 `(200, 14)`，Stretch 栈拉满、`.label("…")` 时上方多一行「标题 + 百分比」且固有高 32dp；环形复用 `draw_ring`：固有 `size × size`（`size` 夹到 `8..=512`，非有限取 44，描边宽 `clamp(size*0.13, 3, 7)`）。数值变化**仅在带 `.animation(spec)` 时**走弹簧逼近（`tick` 持续请求帧），否则直接吸附。`.enabled(false)` 蒙层弱化 |
| `gauge(value)` | **仪表弧**（`Gauge`，0..=1）：复用 `GlassGauge::draw`（270° 弧 + 中心百分比读数）；`.label("…")` 作为读数下方小字说明；固有 `(120, 104)`，`.width/.height` 可改（`layout::gauge_metrics` 按矩形求圆心 / 半径，弧始终居中不出框）；`.enabled(false)` 蒙层弱化 |
| `bar_chart(&[f32])` | **柱状图**（Swift Charts `BarMark`）：复用 `GlassBarChart::draw_signed`（带共享 0 基线的有符号柱：正值向上、负值向下，圆角柱帽 + 按幅值调透明度）。固有 `(180, 110)`，Stretch 栈拉满、`.width/.height/.frame` 覆盖；空 / 全零不绘制（不 panic），非有限样本按 0；`.fg(color)` 改数据色（默认 accent）；`.enabled(false)` 蒙层弱化 |
| `area_chart(&[f32])` | **面积折线图**（`AreaMark` + `LineMark`）：复用 `GlassAreaChart::draw`。固有 `(180, 110)`，Stretch 栈拉满；单值复制为平线渲染、空数据不绘制、非有限样本按 0、全等值退化为底部平线；`.fg(color)` 改线/填充色；`.enabled(false)` 蒙层弱化 |
| `donut_chart(&[f32])` | **环形图**（`SectorMark`）：复用 `GlassDonutChart::draw`，按正值占比分段（负值 / 非有限按 0，总和 0 不绘制），半径 `min(w,h)/2 - 4`、环厚 `clamp(min(w,h)*0.16, 6, 22)`；6 色 palette = `.fg(color)`（默认 accent）+ 5 个固定补色。固有 `(110, 110)`；`.enabled(false)` 蒙层弱化 |
| `sparkline(&[f32])` | **迷你趋势线**：复用 `GlassSparkline::draw`（1.8dp 折线 + 末端圆点）。固有 `(90, 28)`；单值复制为平线、空数据不绘制、非有限样本按 0；`.fg(color)` 改线色；`.enabled(false)` 蒙层弱化 |
| `disclosure(title, binding, content)` | **可折叠分组**（`DisclosureGroup`）：返回 `VStack(spacing: 6)` = 可点击/可聚焦的 30dp 折叠头（chevron 右/下 + 标题，hover 高亮，`binding` 为 `Binding<bool>`）+ `if_else(打开, content, 空)`。点击折叠头或聚焦后 Space / Enter 切换 `binding`（`body` 读取绑定自动订阅重建）；`content` 仅在展开时构建、入场带淡入 + 上浮 `.transition(SpringSpec::snappy(0.24))`，收起时作为 ghost 淡出后释放；折叠头 Stretch 栈拉满，固有宽 `标题宽 + 48` |
| `text_field(binding)` / `secure_field(binding)` / `search_field(binding)` | 32dp（搜索 36dp），`Binding<String>`；`.placeholder("…")`。**单击任意位置**：光标落到点击处的字符间隙（真实字体度量：DirectWrite `IDWriteTextLayout` 前缀宽度 / 无引擎时 `TextMeasure`；`secure_field` 按 `•` 掩码、`search_field` 用 `SearchFieldFrame::text_rect` 的文本区）；**按下拖动**以按下点为 `selection_anchor`、拖动点为 `cursor` 扩选（拖出控件外仍跟踪并夹到文本两端），松手保留选区；**双击选词**（`glass_ui::word_range_at` + `TextInputState::select_word_at`，CJK 单字成词、拉丁/数字/下划线成串、词内撇号/连字符归属；输入 / Backspace 替换整词）。长文本超出文本区时单行输入框按 `h_scroll` 横向滚动以保持光标可见（`text_field` / `secure_field` / **`search_field`** 都适用：`search_field` 的文本由 `glass-ui::GlassSearchField` 按 `TextInputState::h_scroll` 左移并裁剪在文本区内，搜索图标 / placeholder / 清除钮位置不变；偏移由纯函数 `glass_ui::h_scroll_to_keep_caret(current, caret_x, text_w, box_w)` 计算，点击 / 拖选 / `--click` 命中经同一 `h_scroll` 换算） |
| `glass_panel(child)` | **悬浮**玻璃容器（`GlassPanel`，默认 `Popover` 角色、padding 0）；`.role(GlassSurfaceRole) / .radius / .shadow / .tint / .padding`。只用于**浮在内容之上**的东西：Popover / Sheet / Alert / Menu 内容、浮动工具栏 / HUD、材质角色样品；**窗口骨架**用下面的 `window_shell`。嵌入页面内容流的面板一律用纯色 `card(..)` |
| **`window_shell(SidebarSpec, detail: Element) -> Element`** | **标准窗口外壳**：根节点填满视口；左侧**贴窗口左缘、通栏全高**的停靠侧栏（`GlassSurfaceRole::Sidebar` 高浓度玻璃：`--shot`/无实时镜头时为 macOS 实底 `#ECEEF2` / `#15161A`，交互窗口中宿主 `SidebarLiquid` 实时透镜就绪时改为 75–85% 浓 veil；无圆角 / 无外边距 / 无悬浮阴影）+ 顶部 52dp titlebar 区的三色交通灯与侧栏切换胶囊 + 导航行（footer 为**可选项**，默认 `None` 不占高度不绘制；声明后只在侧栏表面上画 1dp 细线 + 文案，不画独立色带背景）；右侧 `detail` 填满剩余宽度（`detail` 任意声明式 `Element`，可含 `.sheet/.alert`——浮层挂在 `window_shell` 根节点上即可）。侧栏折叠/展开由运行时拥有（宽度弹簧 `0 ↔ width`，`detail` 随之重排）；一个树里一个 shell（取首个 `WindowShell` 节点） |
| `SidebarSpec` | `SidebarSpec::new(brand)`：`.width(dp)`（默认 `SIDEBAR_WIDTH_DP = 232`）、`.section_title("导航")`、`.item(SidebarItem)`、`.active(index)`（选中行）、**可选** `.footer(title, subtitle)` / `.footer_title(title)`（默认 `None`：不预留高度、不画色带、底部就是连续的侧栏玻璃；只有需要底部固定提示 / 状态时才声明，声明后预留 68dp，仅画 1dp 细分隔线 + 文案，背景仍是侧栏本体）、`.collapsed(bool)`（声明初始/目标折叠态；之后 app 再改它也会跟随，而运行时自己的折叠态不受影响）。字段公开：`width / brand / section_title / items / active / footer / collapsed` |
| `SidebarItem` | `SidebarItem::new(Icon, label)`：`.tag("Tasks")`（行尾次要文字列，窄行自动隐藏）、`.badge(count)`（行尾计数胶囊，白色 10dp SemiBold on accent，接受任意 `ToString`）、`.on_select(\|\| ..)`（点击行 = 同一行按下并抬起时调用；回调里捕获 `State` 或调用 `cx.toast` 等）。字段公开：`icon / label / tag / badge / on_select` |
| `WindowAction` | 交通灯点击产生的窗口动作（运行时只记录到有序日志，**由宿主执行**）：`Close`（红）/ `Minimize`（黄）/ `Maximize`（绿，缩放切换）。`--shot` 模式下宿主不消费日志 → 点交通灯只记录、不会真的关窗 |
| 外壳纯几何 / 重导出 | `SIDEBAR_WIDTH_DP`(232)、`SHELL_HEADER_HEIGHT_DP`(52)、`shell_chrome_metrics(shell, w, fraction)`、`traffic_light_rects`、`traffic_group_rect`、`traffic_light_at(shell, w, fraction, x, y)`、`sidebar_toggle_rect`、`shell_sidebar_rect(shell, split)`、`shell_detail_rect(shell, split)`、`shell_nav_items(&spec)`、`shell_sidebar_options(..)`、`shell_sidebar_layout(&spec, panel) -> SidebarLayout`（复用 `glass_ui::sidebar_layout`）、`sidebar_badge_rect(row, scroll_y, w)`；全部纯函数（无 GPU 可测），与 `glass_core::ChromeMetrics` / `glass_ui::sidebar_layout` 同一来源 |
| `card(child)` | **纯色内容卡片**（`GlassCard`：亮 `#FFFFFF` / 暗 `#1B1C20` 填充 + hairline 边框，无模糊 / 折射 / 高光），默认 padding 16、radius 14；`.radius / .padding`。页面内嵌的统计卡、表单分节、列表分组、设置分组一律用它 |
| `top_bar(title, leading, trailing)` | **SwiftUI 27 顶栏**：`TypeScale::top_bar_height_dp()`（50.4dp，默认缩放 1）高，**大号粗体标题（`TypeScale::top_bar_title_dp()`，默认 18dp Bold）在顶栏内水平居中**，左右为对称槽位（`Vec<Element>`，通常放 `icon_button` / 状态文字）；`leading` 为空时右侧槽位仍靠右。`top_bar` 本身是透明行（无底色 / 模糊）：要让滚动内容在它下面被磨砂罩住，按 `.scroll_edge_blur()` 的用法放进 `zstack` 顶层并挂上该修饰符 |
| `TypeScale` / `IconScale` | 设计语言刻度（`glass_core::type_scale`，`prelude` 直接可用）。`*_BASE_DP` 是 `ui_scale() == 1.0` 的基准值，布局与绘制用访问器 `*_dp()` 读取（`base × ui_scale()`）：大标题 30.6 / 标题 25.2 / 副标题 19.8 / headline 18 / 顶栏标题 18 / 次级标题 15.3 / 正文 14.4（`text(..)` 默认）/ 控件标签 13.5 / caption 11.7 / 微标 10.8；图标：工具栏 17.1 / 列表行 16.2 / 大图标 23.4 / 按钮字形 14.4 / 内联与 `icon(..)` 默认 16.2；控件高度 `TypeScale::control_height_dp()`（34.2）、顶栏高度 50.4。**全局 UI 缩放**：`glass_core::set_ui_scale(f32)`（`prelude` 导出 `set_ui_scale` / `ui_scale`，默认 1.0，夹在 0.5..=2.5）；`glass-view` 应用也可用 `AppOptions { ui_scale: Some(1.1), .. }` 或命令行 `--ui-scale 1.1`。描边权重（`IconScale::DEFAULT_STROKE_DP` 等，Lucide 格单位）不随缩放；全部 Lucide 图标在绘制时统一再乘 `IconScale::STROKE_BOOST`（1.25，整体加粗一档；`.stroke(..)` 设的是调用点权重，会再乘该系数）。 |
| `scroll_view(child)` | **视觉 + 命中**裁剪到视口 + 纵向滚轮 + **可拖拽 overlay thumb**（热区 12dp，拖动按比例更新 offset、拖动中 thumb 加粗高亮、拖动不触发内容点击）；子树（raw 文本/图标/形状与玻璃控件）都被轴对齐矩形裁剪，见 §3.3「裁剪语义」与「滚动条」 |
| `.horizontal(true)`（`scroll_view` 修饰符，见 §3.3） | 显式开启横向滚动：子项按固有宽度（不受视口宽约束）排布，内容固有宽 > 视口时出现**底部横向 overlay thumb**（可拖，`wheel_xy(dx)` / `Shift+滚轮` 滚动）；未开启时保持纯纵向 |
| `rectangle()` | 纯色块（raw Direct2D，不触发玻璃模糊 / 阴影）。固有尺寸 **0×0**：用 `.width/.height/.frame`、`.flex(w)`、`.fill()`（ZStack / Panel / Card）或 VStack 默认 Stretch 拉伸；`.fg(color)` 设填充色，`.radius(r)` 圆角（clamp 到 `min(w,h)/2`），`.border(color, width)` 内描边（对应需求里的 `.stroke(color, width)`，因 `.stroke(f32)` 已用于图标线宽）；支持 `.on_click/.on_hover/.on_press`、`.opacity/.offset/.scale/.animation/.transition`、`.clip` |
| `divider()` | 细分隔线：固有 `0 × thickness`（默认 1dp），VStack 默认 Stretch 拉满内容宽；默认主题 `ctx.separator()` 色，`.thickness(dp)` 改线宽，`.fg(color)` 改颜色；可用 `.width/.height` 覆盖 |
| `badge(label)` | 徽标胶囊元素：白字 10dp SemiBold、高 18dp、最小宽 18dp、圆角 = h/2、固有宽 `max(18, 文字宽 + 10)`；纯数字 > 99 规范化为 `99+`。默认填充 `ctx.accent`，可用 `.fg(color)` / `.tint(color)` 改色（如灰色未读徽标）。固定 8×8 圆点：`rectangle().frame(8.0, 8.0).radius(4.0)` |
| `text_editor(binding)` | 多行编辑器（`TextEditor`），`Binding<String>` 双向。Enter 插入换行、自动换行增高（固有高 = 换行后文本高 + 2×8dp，最小 36dp，受 `.min_height/.max_height/.height/.flex` 约束），超出节点高度时内部纵向滚动并保持光标行可见；`.placeholder("…")`；IME / 粘贴 / 选区 / Ctrl+A/C/X/V / Shift+方向键 / **双击选词**（`glass_ui::word_range_at` + `TextInputState::select_word_at`）；**单击定位**：任意位置点击把光标放到点击处字符间隙（`editor::char_index_at_point` + 换行 / 软折行 / 内部滚动偏移，DirectWrite `HitTestTextPosition` 实测，无引擎时 `MeasureProbe`）；**按下拖动**跨行扩选（锚点 = 按下点，`cursor` 随指针，拖出编辑器外仍跟踪），松手保留；**选区高亮**：`selection_anchor..cursor` 之间按换行与软折行逐行绘制 accent 半透明圆角块，**无论是否聚焦都绘制**（未聚焦 alpha × 0.7 较淡；无选区不画）；**光标定位**用 DirectWrite 对光标所在段落前缀实测（`IDWriteTextLayout::HitTestTextPosition`，每帧按段落缓存 layout），CJK / Latin 混排精确，IME preedit 作为合成串参与同一布局（前缀宽度随 preedit 对齐、选区索引夹到文本长度不越界）；`.on_submit(f)` / `.on_submit_cx(f)` 时 **Ctrl+Enter** 提交并消费（普通 Enter 仍换行）；默认可聚焦 |
| `if_else(cond, then, other)` / `optional(Option<Element>)` | 条件视图；`Group` 在布局与协调时被透明展开 |
| `for_each(items, key_fn, build_fn)` | 带 key 的列表；子项自动 `.key(key_fn(item))` |

| `KeyEvent { vk, ctrl, shift }` | 键盘事件；`KeyEvent::new(vk, ctrl, shift)`、`is_escape / is_enter / is_tab / is_space / letter()`、常量 `VK_TAB / VK_ENTER / VK_ESCAPE / VK_SPACE / VK_BACKSPACE / VK_DELETE` |
| `PopoverPlacement` | `Below / BelowEnd / Above / Trailing / Leading` |
| `MenuItem` | 菜单条目：`MenuItem::new(label)`；`.selected(bool)` 左侧 ✓ 槽 + accent 高亮；`.icon(Icon)` 左侧图标列；`.shortcut("Ctrl+Enter")` / `.hint("…")` 右侧灰色提示列（别名）；`.disabled(bool)` 变灰不可选；`.on_select(f)` / `.on_select_cx(\|cx\| ..)`；`MenuItem::separator()` 细分隔线行（高 9dp，不可选） |
| `ToastKind` | `Info`（默认，accent Info 图标）/ `Success`（绿色 Check）/ `Warning`（琥珀 Warning）；图标与配色见 `render::toast_kind_icon / toast_kind_color`（明暗主题各一套配色） |
| `ToastOptions` | `ToastOptions::new()`：`.kind(ToastKind)`、`.duration(secs)`（clamp 到 `TOAST_MIN_DURATION..=TOAST_MAX_DURATION` = 0.5..60s）、`.action(label, \|\| ..)`（右侧按钮，点击运行回调并关闭该 Toast）。默认 Info + `TOAST_DURATION` + 无 action。可见条数上限由运行时配置：`Runtime::set_toast_max_visible(n)` / `RuntimeOptions::max_visible_toasts`，默认 `TOAST_MAX_VISIBLE = 3`；超出的按 FIFO 排队 |
| `TOOLTIP_DELAY` / `TOAST_DURATION` / `TOAST_FADE` / `TOAST_MIN_DURATION` / `TOAST_MAX_DURATION` / `TOAST_MAX_VISIBLE` | 运行时计时常量（秒）：0.5 / 2.4 / 0.22 / 0.5 / 60.0；默认可见 toast 上限 `3` |
| `AlertButton` | 对话框按钮：`AlertButton::new(label, f)`（`Default` 默认/肯定，强调色）、`AlertButton::cancel(label, f)`（`Cancel`，中性、排在最左、Esc 触发）、`AlertButton::destructive(label, f)`（`Destructive`，警示红 `GlassButtonStyle::Destructive`）；`.style(AlertButtonStyle)`、`.on_action(f)`；字段 `label / style` 公开 |
| `AlertOptions` | `AlertOptions::new(title)`：`.message(text)`（次要说明，自动换行）、`.button(AlertButton)`、`.buttons(Vec<AlertButton>)`；字段 `title / message / buttons` 公开。按钮列表为空时显示一个默认「好」按钮。`ActionSheetOptions` 是它的类型别名（供 `.action_sheet(..)` 使用，字段与语义相同） |
| `AlertButtonStyle` / `DragPhase` | `AlertButtonStyle::{Default, Cancel, Destructive}`；`DragPhase::{Start, Move, End}`（`.on_drag` 手势阶段） |
| `MULTI_CLICK_INTERVAL` / `MULTI_CLICK_SLOP` | 连击判定常量：同位置（≤ 4dp）且间隔 ≤ 0.5s 的连续点击累计为双击 / 三击（`Runtime::click`、宿主真实指针点击与 `--click` 连点均生效） |
| `UiaNodeInfo` | `Runtime::uia_nodes()` 返回的 UIA 子 fragment 描述：`name / control_type / rect / focusable / enabled / focused`（见 §3.7） |

### 3.3 通用修饰符（`Element` 链式方法）

| 修饰符 | 作用 |
| --- | --- |
| `.key(k)` | 显式协调 key（列表行 / 条件块稳定身份） |
| `.width / .height / .frame(w, h)` | 固定尺寸 |
| `.min_width / .max_width / .min_height / .max_height` | 约束（固定尺寸也受其裁剪） |
| `.flex(weight)` | 父 Stack 主轴弹性权重；`flex(1)` 占满剩余空间 |
| `.padding(p)` | 容器内边距（Panel / Card 同步传入 `GlassPanelOptions::padding` / `draw_composable`） |
| `.spacing(s)` | Stack 子项间距 |
| `.align(Align)` | Stack 交叉轴对齐 / ZStack 子项对齐（`Start / Center / End / Stretch`） |
| `.main_align(Align)` | Stack 主轴分布（Start / Center / End） |
| `.fill()` | 在 ZStack / Panel / Card 中占满内容盒 |
| `.opacity(o)` / `.offset(x, y)` / `.scale(s)` | 动画目标（无 `.animation` 时立即生效） |
| `.animation(SpringSpec)` | 目标变化时用弹簧逼近；未收敛时 `tick` 持续请求下一帧 |
| `.transition(SpringSpec)` | **进入 + 退出过渡**：首次构建之后新增的节点以「透明 + 下移 10dp」进入；**被移除**的节点（含 keyed 列表删除）若带 `.transition(..)`，整个被移除子树保留为 ghost 按目标 → opacity 0、下移 +10dp 做退出动画；ghost 不在活动树内——不参与命中 / 焦点 / 事件，只绘制；弹簧收敛后释放其状态，`settle_animations()` 直接落定并释放。退出动画期间重新插入同 key（无 key 时同路径）节点会**接管** ghost 当前的 opacity / offset 弹簧值继续回到目标值（不闪断）。**ghost 随布局重排**：每次布局后 `relayout_ghosts` 按 ghost 旧的父节点路径 + 旧前驱兄弟路径（就近仍存在者）从新布局重算其 slot（VStack / Scroll 取前驱下方 + spacing，HStack 取前驱右侧 + spacing，无前驱取父内容起点），整棵 ghost 子树随之平移——滚动 / 上方增删行 / 视口变化时 ghost 跟着让位而不是停在移除瞬间的矩形；ghost 仍不可命中、不查询（`id_of_key` / `rect_of_key` / `key_rects` 都不含它）、不参与事件与焦点，弹簧收敛后释放。`Runtime::ghost_rects()` 返回各 ghost 根节点当前视觉矩形 |
| `.enabled(bool)` | 禁用：不命中、变灰（Button 走 `ButtonOptions::enabled`），子节点一并失效 |
| `.hit_test(bool)` | 自身退出命中（点击穿透到父/下层），子节点不受影响 |
| `.focusable(bool)` | 覆盖默认可聚焦性（默认 TextInput / Button / IconButton / Toggle / Slider / Segmented 可聚焦） |
| `.clip(bool)` | 将子树裁剪到自身矩形（Panel / Card / Scroll 默认开），见下方「裁剪语义」 |
| `.badge_tint(color)` | 修改 `.badge(..)` / `.badge_dot()` 叠加层的填充色（默认 `ctx.accent`；白字不变） |
| `.on_submit(f: Fn())` / `.on_submit_cx(f: Fn(&mut ActionCx))` | 文本类控件的回车提交：`text_field / search_field / secure_field` 的 **Enter**（提交前先把编辑缓冲写回绑定）与 `text_editor` 的 **Ctrl+Enter**。有 `on_submit` 时对应按键被消费，不再冒泡到 `App::on_key` / 不再触发聚焦按钮的 Space/Enter 激活；单行框没有 `on_submit` 时 Enter 冒泡给 `App::on_key`。`on_submit_cx` 额外传入 `ActionCx`（可 `toast / toast_with / set_dark / request_focus`） |
| `.focused(bool)` | 声明式焦点请求：上升沿（`false→true`，含首帧 `true`）在节点可聚焦且启用时抢占焦点；下降沿仅在该节点正持有焦点时释放。持续保持 `true` 不会在用户把焦点移到别处后重新抢回（类 SwiftUI `@FocusState`） |
| `.tooltip(text)` | 悬停约 500ms（`TOOLTIP_DELAY`）后在该节点下方浮出提示胶囊（超出底部自动翻到上方），移开即隐藏；节点无需可交互；由运行时计时、在顶层 overlay 层绘制 |
| `.overlay(align, \|\| el)` | 在节点矩形内按 `align`（Start 左上 / Center 居中 / End 右下）叠加非裁剪内容；不占布局、不改变命中；内容可溢出锚点、父容器和父裁剪；内容节点可命中（**仅其自身矩形**），其余区域命中穿透到原树 |
| `.popover(presented, placement, on_dismiss, \|\| el)` | 锚定浮层（`presented == false` 时不挂载任何节点）。`placement`：`Below / BelowEnd / Above / Trailing / Leading`，空间不足自动翻转并夹在视口内（8dp 边距）；内容按固有尺寸布局、带淡入 + 10dp 上升过渡；不被祖先裁剪；**点击外部**（含锚点）或 **Esc** 触发 `on_dismiss`，外部点击被吞掉不穿透；内容内非交互区域吞掉点击且不关闭。打开时焦点进入 popover 内首个可聚焦节点，**Tab / Shift+Tab 只在 popover 子树内循环**，关闭后焦点按焦点栈还原（见 §3.3「键盘路由」第 4 条） |
| `.sheet(presented, on_dismiss, \|\| el)` | 模态 sheet：全视口半透明 scrim + 居中内容（内容固有尺寸、上限为视口 - 2×24dp），带淡入 + 上升过渡；**阻挡**其下所有命中（scrim 点击不关闭也不穿透），内容内可正常交互，**Tab 焦点被限制在 sheet 内容子树内**，**Esc** 触发 `on_dismiss`；关闭后焦点还原到打开前聚焦的节点 |
| `.menu(presented, &[MenuItem], on_dismiss)` | 锚定在触发元素下方的菜单（空间不足翻到上方）：条目支持 `.selected(bool)`、`.icon(Icon)`、`.shortcut(..)` / `.hint(..)`、`.disabled(bool)`、`.on_select(f)` / `.on_select_cx(\|cx\| ..)`，以及 `MenuItem::separator()` 细分隔线行。运行时以 `ContextMenu` 玻璃面板绘制：行高 32dp、分隔线行高 9dp、间距 2、内边距 6；**宽度按列自适应**（左侧 ✓ 槽仅在有选中行时保留 16dp、图标列 18+6dp 仅在有图标时保留、右侧快捷键列 = 最宽快捷键宽 + 14dp 间隙；纯文字且无选中行时为 `max(160, 最长标签 + 20)`，有选中行 +16dp）；选中行 accent ✓ + 高亮，hover / 键盘光标高亮（禁用行不亮）。点击行 → 先 `on_select` / `on_select_cx` 再 `on_dismiss`；**禁用 / 分隔线行吞掉点击且不关闭菜单**；点击外部 / Esc → `on_dismiss`；↑ / ↓ 移动光标（**跳过 disabled / separator**）、Enter 仅激活可选行；菜单打开时拦截点击与滚轮，不穿透到底层；焦点从背景移入菜单（背景不再持有焦点），**Tab 被菜单吞掉不逃逸**，Esc / 选择 / 外部点击关闭后焦点还原到打开前的节点 |
| `.alert(presented, AlertOptions, on_dismiss)` | 模态对话框（`presented == false` 不挂载）：全视口 scrim + 居中玻璃面板（默认宽 340dp，高随标题 / 说明换行自适应）。标题 15dp SemiBold、说明 12dp 次要色换行；按钮行高 32dp、间距 8、右对齐，**Cancel 风格恒在最左**，其余按声明顺序，Default 用 `GlassButtonStyle::Prominent`、Destructive 用警示红、Cancel 用中性 Glass。**焦点陷阱**：打开时焦点离开背景并落到默认按钮（首个 Default 风格按钮，否则最后一个非 Cancel 按钮），`Tab / Shift+Tab` 在按钮间循环不逃逸，按钮获得 accent 焦点环；**Esc** 触发 Cancel 按钮的 `on_action`（无 Cancel 时无）随后调用 `on_dismiss`；**Enter / Space** 激活当前聚焦按钮（初始即默认按钮，因此 Enter = 默认按钮）；点击按钮 → 先 `on_action` 再 `on_dismiss`；**scrim 与面板空白区吞掉所有命中**（背景不可点、不穿透），点击 scrim 不关闭；关闭后焦点还原到打开前的节点。`Runtime::alert_geometry / alert_button_rects / alert_focus_index` 可查询几何与焦点（测试 / 工具） |
| `.action_sheet(presented, ActionSheetOptions, on_dismiss)` | 底部操作表（`presented == false` 不挂载）：全视口 scrim + **底部居中**的玻璃面板（默认宽 360dp、距窗口底 20dp、圆角 20dp）。`ActionSheetOptions` = `AlertOptions`：标题 15dp SemiBold、说明 12dp 次要色居中换行；按钮为**纵向堆叠的全宽行**（高 40dp、内缩 18dp、行距 8dp），非 Cancel 按钮按声明顺序在上，**Cancel 独立分组置底**（组间距 14dp）。交互与 `.alert` 相同：打开时焦点离开背景、落在默认按钮（首个 `Default` 风格，否则最后一个非 Cancel → 首个非 Cancel），`Tab / Shift+Tab` 在按钮间循环不逃逸，**Esc** 触发 Cancel 的 `on_action` + `on_dismiss`，**Enter / Space** 激活当前聚焦按钮，点击按钮同样先 `on_action` 再 `on_dismiss`；scrim 与面板空白吞掉所有命中；关闭后按焦点栈还原（见下）。纯几何：`layout::{action_sheet_panel_size, action_sheet_header_rects, action_sheet_button_layout, action_sheet_order}`；查询：`Runtime::action_sheet_geometry() -> Option<(Rect, Vec<(usize, Rect)>)>`（同时兼容 `alert_geometry / alert_button_rects / alert_focus_index`） |
| `.dark(bool)` | **节点级完整材质**：最近祖先的 `.dark(..)` 生效（嵌套覆盖外层，回到全局用 `Runtime::dark()`）；子树内 `is_dark` 与该 `is_dark` 下的**玻璃材质 `glass` / `overlay_glass` / `tint` 从主题重新解析**（`render::resolve_appearance(theme, dark, accent)`，与 `GlassContext::from_engine` 同一算法），因此浅色窗口里的 `.dark(true)` 卡片内 Panel / Card / Button / IconButton / Toggle / Slider / Segmented / TextField / text_editor、文字、阴影全部按局部明暗绘制；挂在 dark 节点上的 `.overlay / .popover / .sheet / .menu / .alert` 也继承锚点链的局部明暗解析浮层材质。`Runtime::effective_dark_of_key / overlay_dark_for_key` 可查询 |
| `.horizontal(bool)` | 对 `scroll_view`：横向滚动开关（默认 `false`，保持纯纵向）。开启后：子项按**固有宽度**（无界可用宽）排布并随 `scroll_x` 左移；`scroll_x_max = max(0, 内容固有宽 + 2×padding − 视口宽)`；底部出现横向 overlay thumb（4dp 高、距底 3dp、最小宽 24dp，长度按 `viewport.w / (viewport.w + scroll_x_max)`，位置按 `scroll_x / scroll_x_max`）；`Runtime::wheel_xy(x, y, dx, dy)` 的 `dx` 或宿主 `Shift+滚轮` 驱动横向滚动（每刻度 56dp），底部 thumb 可拖（热区 12dp 高）。对 `radio_group`：`.horizontal(true)` 把选项排成单行等宽槽（见 §3.2） |
| `.on_drag(f: Fn(DragPhase, f32, f32))` | 通用拖拽手势：在元素上按下 → `Start(0, 0)`；按住移动（即使拖出元素外仍持续收到）→ `Move(dx, dy)`；松开 → `End(dx, dy)`。`dx / dy` 是相对按下点的 dp 位移。指针移动超过 3dp 后松开**不再触发 `.on_click`**（防误点击）；未超过阈值仍是普通点击。拖动期间按钮的 pressed 视觉保持到松开。`Runtime::gesture_dragging()` 查询是否进行中 |
| `.on_double_click(f: Fn())` | 元素级双击回调（`Runtime::double_click` / 宿主 `WM_LBUTTONDBLCLK` / 连续两次 `--click` 或 `--dblclick`）。文本控件上会先执行双击选词再调用回调（不冲突）；非文本控件不改变其它行为。**三击**：同位置 0.5s 内第三次点击时，`text_editor` 选中光标所在逻辑行（`\n` 分隔、不含换行符，`editor::logical_line_range`），`text_field / secure_field / search_field` 全选；第 4 次点击重新从单击开始计数 |
| `.on_click(f)` / `.on_hover(f: Fn(bool))` / `.on_press(f: Fn(bool))` | 事件修饰符；回调捕获 `State`，运行时不持有借用。**hover 沿祖先链冒泡**：指针进入子节点时，命中节点与所有祖先各自收到 `on_hover(true)`，在兄弟之间移动不抖动，离开整棵子树才 `on_hover(false)`（自叶向根） |
| `.on_click_cx(f: Fn(&mut ActionCx))` / `.on_hover_cx(f: Fn(&mut ActionCx, bool))` / `.on_press_cx(f: Fn(&mut ActionCx, bool))` | 带 [`ActionCx`](#31-app--上下文) 命令句柄的回调变体（原 `on_click` 等保留）：`cx.toast(msg)` / `cx.toast_with(msg, ToastOptions)` / `cx.set_dark(bool)` / `cx.request_focus("key")` 在回调返回后立刻生效并唤醒重建（`ActionCx::dark()` 反映队列中的明暗），不必再把命令塞进 `pending_*` State 队列。click / submit 回调的原版本也仍可与 `_cx` 版共存 |
| `.fg(ColorF)` | 前景色：Text / Icon 文字图标色；**`rectangle()` 的填充色**；`divider()` 的线色；图表族（`bar_chart / area_chart / donut_chart / sparkline`）的数据色（默认 `ctx.accent`；donut 作为 palette 首色） |
| `.label(impl Into<String>)` | 可选标签：`slider`（轨道上方标题 + 数值）、`stepper`（数值文本前缀 `"标签  数值"`）、`progress`（进度条上方「标题 + 百分比」行，固有高 14→32dp）、`gauge`（中心读数下方小字说明） |
| `.radius(f32)` | Panel / Card / IconButton 圆角；**`rectangle()` 圆角**（绘制时 clamp 到 `min(w,h)/2`） |
| `.border(color, f32)` | **`rectangle()` 的内描边**（`(color, width_dp)`，描边贴着填充内缘；`.stroke(f32)` 保留给图标线宽） |
| `.thickness(f32)` | **`divider()` 线宽（dp）** |
| `.background(color, radius)` | 在节点**自身矩形**（`visual`）下先画一块圆角纯色背景，再画节点内容；纯 raw Direct2D（无模糊 / 阴影），**不改变布局 / 命中**，随 `.opacity` 缩放透明度，受祖先裁剪约束 |
| `.background_stroke(color, width)` | `.background(..)` 的内描边（`(color, width_dp)`）；可单独使用（透明底 + 描边） |
| `.badge(impl Into<String>)` | 右上角胶囊徽标**叠加层**：accent 底、白字 10dp、最小 18×18、圆角 = h/2、>`99` 显示 `99+`；**不参与布局 / 命中**，画在节点内容之后、节点矩形右上角（向外跨角 2dp，受**祖先**裁剪而非自身裁剪）；纯数字标签在构造时规范化 |
| `.badge_dot()` | 右上角 8dp accent 圆点叠层（同上，不参与布局 / 命中） |
| `.scroll_edge_blur()` | **滚动边缘磨砂带**（SwiftUI 27 `.scrollEdgeEffectStyle(.soft)`）：在这个节点自身宽度、从顶边起 `theme.top_blur_height_dp`（默认 64dp）高的区域内，**先**把 5 级渐进模糊金字塔（由 page 层——窗口底色 + `App::backdrop` + 侧栏——生成的 `[32, 18, 8, 2, 0] dp` 模糊 + `MaskTarget::TopBlurBar` 色调面纱）合成到 backbuffer，**再**画这个节点自己的内容。把顶栏放在滚动内容**之后**的 `zstack` 里并挂上它（`zstack([scroll_view(..).fill(), vstack([top_bar(..).scroll_edge_blur(), spacer()]).fill()])`），内容滚到顶栏下面时就会被渐进磨砂罩住，而标题与槽位按钮保持清晰浮在上面（内容顶部记得留出顶栏高度）。面纱浓度随纵向 `Scroll` 的滚动量增强：静止时强度 `0.50 × top_blur_strength`、滚动 ≥24dp 后到 `1.0 × top_blur_strength`（veil `0.68 → 0.82 × top_blur_veil_alpha`）。`theme.top_blur_pyramid_enabled == false` 时不绘制；**不改变布局 / 命中 / 焦点**，平移整个 `zstack` 或只给 `top_bar` 用都不会影响其它节点命中。相关主题字段：`ThemeConfig::{top_blur_pyramid_enabled, top_blur_height_dp, top_blur_radius_scale, top_blur_strength, top_blur_veil_alpha, top_blur_tint_light, top_blur_tint_dark}`。侧栏导航行滚到窗口左上角 chrome（红绿灯 / 侧栏切换胶囊）下面时，运行时自动在侧栏顶边合成 `sidebar_blur_height_dp` 高的 `SIDEBAR_PYRAMID` 渐变磨砂（`theme.top_blur_pyramid_enabled` 控制），无需应用声明 |

**裁剪语义（`scroll_view` / `glass_panel` / `card` / `.clip(true)`）**：

- **裁剪矩形 = 轴对齐矩形**，圆角**不**参与裁剪（面板内容靠 `.padding` 留在圆角内）。
- 裁剪链在**渲染期**按动画后的 `visual` 递归计算：`Scroll` 裁到自身 `visual`（视口；子节点的 `visual`
  已含滚动偏移与弹簧），`Panel` / `Card` 的内容闭包裁到面板自身 `visual`，任意 `.clip(true)` 节点裁到自身
  `visual`；沿祖先链取交集，交集为空时保持「裁剪为空」而**不会**退化成不裁剪。
- 同一裁剪同时作用于两条渲染路径：**raw Direct2D**（Text / Icon / Shape / Divider / Badge / `background`
  以及玻璃控件内部的文字图标）通过 Direct2D `PushAxisAlignedClip` / `PopAxisAlignedClip`（`ALIASED`）；
  **D3D 玻璃 pass**（`draw_glass_dp_alpha`、`draw_shadow_dp`、`draw_glass_union_dp_alpha`、
  `composite_auto_contrast_dp`、`blit_to_backbuffer` 等所有到 backbuffer 的绘制）通过 scissor rect +
  `ScissorEnable: true` 的 rasterizer state。两种裁剪都按 DPI 换算像素并与后缓冲求交；离屏目标
  （`pool.page` / `pool.mask` / 模糊中间层）不受裁剪影响。
- 引擎层 API（`glass-win`）：`GlassEngine::{clip, set_clip, push_clip, pop_clip, with_clip, clear_clips}`
  （逻辑 dp 坐标）；`glass-view` 在每帧开始时 `clear_clips()`。
- 纯逻辑断言（无 GPU）：`Runtime::paint_clip_of_key(key) -> Option<Rect>` 返回节点绘制时生效的裁剪矩形
  （与渲染器同一规则）；`Runtime::rect_of_key` 返回动画后的 `visual`。
- **迁移对照：从 Panel 硬凑 → `rectangle` / `.background`**

  | 需求 | 旧写法（借玻璃 Panel） | 新写法 |
  | --- | --- | --- |
  | 选中行高亮底色 | `zstack([glass_panel(spacer()).fill().radius(11).shadow(false).tint(accent).opacity(0.9), row])` | `zstack([rectangle().fill().fg(accent.with_alpha(0.22)).radius(9.0), row])`，或直接 `row.background(accent.with_alpha(0.22), 9.0)` |
  | 未读圆点 | `text("●").font_size(8.0).fg(accent)` | `rectangle().frame(8.0, 8.0).radius(4.0).fg(accent)` |
  | 计数胶囊 | 无法画成胶囊（Panel 最小圆角 / 模糊） | `badge("12")` 元素，或任意节点 `.badge("12")` / `.badge_dot()` 叠层 |
  | 模态 scrim | `glass_panel(spacer()).fill().radius(0).tint(black).opacity(0.35)` | `rectangle().fill().fg(ColorF::rgba(0.0, 0.0, 0.0, 0.35))` |
  | 分割线 | `rectangle` 不存在时用 `text("────")` 或空 Panel | `divider()` / `divider().thickness(2.0).fg(color)` |
  | 行悬停 / 选中底 + 描边 | 两个 Panel 叠加 | `.background(fill, 10.0).background_stroke(border, 1.0)` |

**键盘路由（`Runtime::key_down(vk, ctrl, shift)` / 宿主 `WM_KEYDOWN` / `--key`）**：

1. 最上层若为 **alert 对话框**：Esc → Cancel 按钮 `on_action` + `on_dismiss`；Enter / Space → 当前聚焦按钮（初始为默认按钮）；Tab / Shift+Tab → 在按钮间循环（不逃逸）。
   最上层若为 **picker 弹层**（`picker_menu_open()`）：`↑ / ↓` 移动光标（自当前选中项起环绕）、Enter / Space 选中光标行（无光标则当前项）并关闭、Esc 关闭（焦点留在触发器）、Tab 被吞掉。
   最上层若为 **菜单**：`↑ / ↓ / Enter / Esc` 由菜单消费（光标行高亮、Enter 激活并关闭、Esc 关闭），Tab 被吞掉。
2. 聚焦的 `text_field` / `search_field` / `secure_field` / `text_editor` 消费自己的编辑键：字符（`WM_CHAR` /
   `--type`）、Backspace / Delete / 方向键 / Home / End、Ctrl+A / C / X / V、多行 Enter（换行）、单行 Enter →
   `.on_submit`、多行 Ctrl+Enter → `.on_submit`。
3. 其余一律冒泡到 `App::on_key(&mut self, cx: &mut Cx, key: KeyEvent) -> bool`（`KeyEvent { vk, ctrl, shift }`，
   辅助方法 `is_escape / is_enter / is_tab / is_space / letter`）：Esc、Ctrl+Enter 等修饰组合、无文本焦点时的
   所有键、单行框无 `.on_submit` 时的 Enter、Tab。返回 `true` 表示 App 消费，运行时不再执行默认行为。
4. 运行时默认：存在 `window_shell` 时 **Ctrl+B** 折叠/展开停靠侧栏（`App::on_key` 先拿到按键，可自行消费覆盖）；
   Esc 关闭最上层可关闭 overlay（popover / sheet / menu / alert / action_sheet），否则清除焦点；Tab / Shift+Tab 在可聚焦
   节点间循环 —— **打开任意模态浮层时只在最上层浮层内循环**（sheet / popover：仅其内容子树；alert / action_sheet / menu：运行时绘制的
   按钮 / 菜单光标，`Runtime::tab_order()` 为空）；Space / Enter 激活聚焦的按钮 / 开关 / 复选框 / 折叠头 / `on_click`，
   聚焦的 `picker` 触发器则打开其选项弹层。
   **浮层焦点栈**：每个阻塞浮层（alert / action_sheet / sheet / popover / menu）打开时各自压栈并记录打开前的焦点节点；关闭最上层时
   焦点还原到「该浮层打开前节点」——若它仍位于下一层浮层的作用域内则回到上一层浮层里的那个元素，否则回到下一层浮层的首个可聚焦
   节点；全部关闭后回到最初的 opener（若已不存在则清空焦点）。例如 sheet 内打开 alert：关 alert 回到 sheet 中打开它的按钮，再关
   sheet 回到主树的原始 opener。

`App::on_key` 中 `State` 写入会触发重建；`cx.set_dark / cx.request_focus(key) / cx.toast(msg) / cx.toast_with(msg, opts)` 在回调返回后由
运行时统一执行（`on_key` 内不要调用 `cx.use_state`，请用 App 自身的 `State` 字段）。

**Toast 语义（`Cx::toast / toast_with`、`ActionCx::toast / toast_with`、`Runtime::toast / toast_with`）**：
运行时计时、底部居中、**非模态**（不抢焦点、不阻挡点击，只有自己的 action 按钮可点）；同时可见条数上限
`toast_max_visible`（默认 `TOAST_MAX_VISIBLE = 3`，由 `Runtime::set_toast_max_visible(n)` 或
`RuntimeOptions::max_visible_toasts` 配置）：达到上限后新 toast 进入 **FIFO 队列**（不丢弃），可见 toast 到期时
按队列顺序依次滑入；`Runtime::{toast_count, toast_max_visible, toast_queued_count, toast_messages, toast_age}` 可查询。
新的在下方，旧的向上叠放，间距 8dp、底边距 26dp、高 38dp，宽度
`max(40, 内容宽)` 并夹在视口内 `vw - 24`）；内容宽 = 左导引 36 + 消息实测宽 +（action 时 `12 + action宽`）+ 右 14。
`ToastKind` 决定左侧图标与配色：`Info` → `Icon::Info` + accent；`Success` → `Icon::Check` + 绿色；`Warning` →
`Icon::Warning` + 琥珀色（明暗主题各一套，`render::toast_kind_color`）。淡入 / 淡出各 `TOAST_FADE`(0.22s)；默认寿命
`TOAST_DURATION`(2.4s)，`.duration(secs)` 夹在 `TOAST_MIN_DURATION..=TOAST_MAX_DURATION`(0.5..60s)。`.action(label, f)` 在
右侧绘制 accent 药丸按钮（`GlassToast::draw_with`），运行时按与渲染相同的纯几何函数算命中区（按钮外扩 4dp），
按下并在同一按钮内抬起 → 调 `f()` 并移除该 Toast；点到别处不会触发也不会关闭。纯几何函数（可单测）：
`render::{toast_action_width, toast_content_width, toast_base_rect, toast_message_rect, toast_action_rect,
toast_action_hit_rect, toast_kind_icon, toast_kind_color}`；运行时查询：`Runtime::{toast_action_rect, toast_messages,
toast_age}`。`--shot` 下 `settle_animations` 仍把存活 Toast 停在淡入结束处（`age = max(age, TOAST_FADE + 0.001)`），
且最小寿命 0.5s 保证不会出现「已过期不可见」。

**浮层（`.overlay / .popover / .sheet / .menu / .tooltip / toast`）与「手写 zstack 占位」的差异**：

| 维度 | 手写 `zstack([main, optional(layer)])` + 手调 `.offset()` | 声明式浮层 |
| --- | --- | --- |
| 层级 | 由书写顺序决定，后面的兄弟只能盖住前面的兄弟；放在 `panel/card` 里的层会被父裁剪 | **顶层 overlay 层**：所有浮层在主树之后按挂载顺序布局/绘制/命中，永不被父容器或父裁剪裁掉；嵌套浮层的根节点从零坐标/透明度开始，不受锚点祖先 offset 影响 |
| 锚定 | 手算常量；窗口缩放 / 列表变化就偏 | 锚定到触发节点 `anchor`，popover 5 种 placement 自动翻转，菜单 / sheet 自动夹在视口内 |
| 命中 | 需要自己铺全屏 scrim 去「挡住」底层；漏铺就会点穿 | popover / menu 自动**吞掉**外部点击并可 `on_dismiss`；sheet / alert 全视口**阻断**底层、Esc 关闭、Tab 限定在浮层内（alert / sheet / popover / menu 均限制 Tab 并在关闭后还原焦点）；`.overlay` 只声明自己的节点、不挡底层 |
| 键盘 | 需自己接 Esc / 方向键 | Esc 关最上层；菜单 ↑↓/Enter 选择；焦点被模态 sheet 约束 |
| 过渡 | 每个浮层手挂 `.transition(..)` | 浮层内容自动带淡入 + 10dp 上升过渡（内容自带 `.transition` / `.animation` 时以内容为准） |
| 计时 | toast / tooltip 需要 App 自己写状态与过期逻辑 | `Cx::toast(msg)` 由运行时计时（`TOAST_DURATION = 2.4s`，淡入淡出 `TOAST_FADE = 0.22s`，`tick(dt)` 自动推进并请求帧、自动移除）；`.tooltip(text)` 由运行时按 `TOOLTIP_DELAY = 0.5s` 延迟显示 |

**滚动条（`scroll_view`）**：内容超出视口（`scroll_max > 0.01`）时在视口右侧内缘绘制 4dp 宽、圆角胶囊 thumb
（距边 3dp，最小高 24dp，长度按 `viewport.h / content_h`，位置按 `scroll / scroll_max`；浅色 `rgba(0,0,0,0.30)`、
深色 `rgba(1,1,1,0.34)`，由运行时自动明暗；**拖动中加粗 2dp 且 alpha 提高到 0.56 / 0.62**）。thumb 画在内容之后、
同一视口裁剪内。

- **拖拽**：命中热区为 thumb 向外扩 6dp（宽 ≥ 12dp，`render::scrollbar_thumb_hit`）；`pointer_down` 落在热区时
  优先于内容节点开始 thumb 拖拽（不设 `pressed`，因此不会触发内容点击 / `on_click`）；`pointer_move` 按比例
  更新 `scroll / scroll_x`（`value = target`，无弹簧滞后；`render::scrollbar_drag_vertical / scrollbar_drag_horizontal`
  纯函数），并标记布局脏；松手结束。`Runtime::drag_state() -> Option<DragState { id, axis }>` 暴露拖拽中的滚动节点与
  轴向（`DragAxis::Vertical / Horizontal`）。拖动期间不改变 hover / 焦点。
- **横向**：`scroll_view(child).horizontal(true)`（见 §3.3 `.horizontal`）在内容固有宽超出视口时于底部绘制
  4dp 高的横向 thumb（`render::h_scrollbar_thumb`，热区 `h_scrollbar_thumb_hit`），同样可拖；`Runtime::wheel_xy(x, y, dx, dy)`
  （`dx` / `dy` 为滚轮刻度，每刻度 56dp；`wheel` 等价于 `wheel_xy(x, y, 0, delta)`）与宿主 `Shift+滚轮` 驱动横向滚动。
- **纯几何**：`glass_view::render::{scrollbar_thumb, scrollbar_thumb_hit, h_scrollbar_thumb, h_scrollbar_thumb_hit,
  scrollbar_drag_vertical, scrollbar_drag_horizontal}`；查询：`Runtime::{scroll_offset_of_key, scroll_x_offset_of_key, drag_state}`。

`SpringSpec`：`SpringSpec::smooth(secs)` / `snappy(secs)` / `bouncy(secs)` / `swiftui(duration, bounce)` / `new(SpringParams)`。

**窗口外壳（`window_shell`）的运行时语义**：

- **画法**：侧栏在 **page 层**用 `glass_ui::GlassSidebar`（`SidebarOptions` + `SidebarSurface`）绘制——`glass-view` 把 `SidebarSpec` 映射成 `SidebarOptions::new(brand, nav).section_title(..).active(..).hovered(..).selection_pill(..).scroll(..).footer(..).surface(..)`，所以品牌行、分组标题、导航行、选中胶囊、可选底部 footer（`spec.footer` 为 `None` 时 `footer_rect = None`、不画任何底部色带；为 `Some` 时也只在侧栏表面上画 1dp 细线 + 文案）、滚动裁剪与旧立即模式 `glass-demo` 的停靠侧栏同源（旧立即模式 demo 已删除，现 `glass-demo` 是纯声明式展示应用，见 §12）；计数 badge 由运行时用 accent 胶囊 + 白字 10dp 叠画在行尾。`SidebarSurface::Solid` = macOS 实底侧栏（`--shot`、无 GPU 实时镜头时的默认）；宿主 `glass_ui::SidebarLiquid` 就绪（交互窗口）时 `glass-view` 改用 `SidebarSurface::Veil(Sidebar 角色 tint, alpha 0.75–0.85)` + 透出窗口后的实时透镜（透明后缓冲只保留 detail 背景）。窗口 chrome（`TrafficLights::draw` + `SidebarToggleCapsule::draw`）画在 **glass 阶段**、随 shell 节点绘制顺序（在 detail 之后、overlay 之前）。
- **布局**：`sidebar = (shell.x, shell.y, split, shell.h)`、`detail = (shell.x + split, shell.y, shell.w - split, shell.h)`；`split` 是宽度弹簧的当前值（`0` 折叠 ↔ `spec.width` 展开）。布局 pass 每帧读取 `split`，`detail` 子树按新宽度重新排布；`sidebar` 宽 0 时 `detail` 贴到窗口左缘。
- **折叠/展开**：点击切换胶囊（同一控件按下并抬起）、`Ctrl+B`（`App::on_key` 未消费时由运行时默认处理）、`Cx::toggle_sidebar()` / `ActionCx::toggle_sidebar()`、`Runtime::{toggle_sidebar, set_sidebar_collapsed}` 都改运行时拥有的折叠态并设目标宽度；弹簧用 `SpringParams::smooth(0.24)`，收敛时精确落到目标（折叠后宽恰为 0）。切换会让运行时**重跑 `App::body`**，app 可用 `Cx::sidebar_collapsed()` 让 detail 让开窗口左上角的 chrome（官方模板在侧栏折叠时给标题栏加 124dp 前导缩进）。
- **命中优先级**：`resolve_hit` = 顶层浮层 → **shell（切换胶囊 → 交通灯三色柱列 → 侧栏行 → 侧栏空白面）** → 主树。所以 chrome 控件与整个停靠侧栏都不会落到宿主 `WM_NCHITTEST` 的"顶部 44dp 空白处拖窗"分支（`Runtime::hit_test` 对 shell 的命中返回 shell 根节点 `HitInfo`）；detail 顶部没有控件的空白处仍然返回 `None` → 可拖动窗口。侧栏空白区域的点击被吞掉，不会穿透到 detail。
- **交通灯**：红/黄/绿命中区由 `traffic_light_at` 按 23dp 柱列（外扩到 `traffic_group`) 计算；悬停整组时绘制悬停字形。点击在抬起且仍在同一颗灯上时向 **窗口动作日志** push `WindowAction::{Close, Minimize, Maximize}`；宿主 `WM_LBUTTONUP` 后用 `Runtime::take_window_actions()` 取走并执行（`PostMessage(WM_CLOSE)` / `ShowWindow(SW_MINIMIZE)` / `IsZoomed ? SW_RESTORE : SW_MAXIMIZE`）。`--shot` 模式宿主不取日志（也不会真的关窗），测试用 `Runtime::window_actions()/take_window_actions()` 断言。
- **导航行**：按下记 `pressed_item`、抬起且仍在同一行才调用 `on_select`（跨行滑动松手不触发）；hover 行传给 `SidebarOptions::hovered` 画 hover 底；选中胶囊目标由 `glass_ui::sidebar_layout` 的 `item_rects[active]` 算出，切换 `active` 后用 `SpringSpec::snappy(0.26)` 滑到新行（首次布局直接落位）。
- **滚动**：指针在停靠侧栏内滚轮（`wheel_xy` 的 `dy`，每刻度 56dp）驱动侧栏滚动弹簧（`smooth(0.22)`），`max_scroll` 来自 `sidebar_layout`；未溢出时滚轮被侧栏吞掉。**没有**可拖的侧栏滚动条 thumb，也不支持拖拽滚动（见 §7.2）。
- **查询**：`Runtime::{sidebar_rect, detail_rect, sidebar_collapsed, sidebar_width, sidebar_pill, sidebar_scroll_offset, window_actions, take_window_actions}`（测试 / 宿主 / 实时镜头同步用）。

### 3.4 状态与绑定（`glass_view::state`）

| 项 | 说明 |
| --- | --- |
| `State<T>::new(v)` | 创建共享句柄（`Clone`，`Rc<RefCell<T>>` + 订阅信号） |
| `State::{get, peek, set, update, binding}` | `get` 读取并订阅；`peek` 不订阅；`set/update` 通知所有运行时；`binding()` 产出双向绑定 |
| `Binding<T>::{new(get, set), get, set}` | `impl From<State<T>>` / `From<&State<T>>`；`toggle()/slider()/segmented()/text_field()/search_field()/secure_field()` 直接接受 `State` 或 `Binding` |
| `AppCx::use_state` / `Cx::use_state` | 持久化 hook 状态（按调用顺序） |

### 3.5 布局（`glass_view::layout`，纯 Rust 可无 GPU 测试）

| 项 | 说明 |
| --- | --- |
| `trait TextMeasure { fn measure(&self, req: &TextRequest) -> Measured; }` | 文本度量抽象 |
| `ApproxTextMeasure` / `FakeTextMeasure` / `EngineTextMeasure` | 默认近似 / 精确假度量（单测）/ DirectWrite（宿主） |
| `layout_elements(&Element, viewport, &dyn TextMeasure) -> ElementLayout` | 纯函数布局，`rects` 按 pre-order 排列（Group 已展开） |
| `Align` | `Start / Center / End / Stretch` |

布局规则：

- **Stack**：非 flex 子项按固有尺寸排列；`flex > 0` 子项先取固有高度/宽度的理想值，再把
  `剩余 = 容器主轴 - 所有子项固有之和 - 间距` 按权重分配（可为负 → 收缩，不低于 0）。**flex 分配后的
  最终尺寸再按该子项自身的 `[min, max]` 夹紧**（`.flex(2).max_width(420)` 不会超过 420dp）；
  `max_width < min_width` 时 **min 优先**（等效 `max = min`，结果恒为 `min_width`）。`align(Stretch)` 时：
  VStack 中未显式设宽且「可拉伸」的子项拉满内容宽（Text / Button / Slider / Segmented / TextInput /
  TextArea / Stack / Panel / Card / Scroll / Spacer / Shape / Divider）；HStack 中未显式设高且可拉伸的
  子项拉满内容高（Stack / Panel / Card / Scroll / TextInput / Shape）。
- **`button(label)` 固有宽度**与 `GlassButton::content_rects` 一致（标题按 11.5dp Medium 度量）：
  无图标居中 = `label + 34`；仅前置图标 = `label + 34`；仅 trailing 图标 = `label + 68`（左右各留 34dp）；
  两图标居中 = `label + 60`；`leading` 风格 = `左 26/14 + label + 右 34/12`；最小宽 60dp。因此
  `.trailing_icon(..)` 不再与标题重叠，也无需手写 `.width(..)`。
- **`text_editor(binding)`**：自然宽 200dp（Stretch 栈 / `.fill()` 下拉伸），固有高 = 换行后文本高
  （按可用宽 - 2×10dp 折行）+ 2×8dp，最小 36dp。
- **ZStack**：子项默认取固有尺寸后按 `align` 定位；`.fill()` 取满内容盒。
- **`rectangle()`**：固有 0×0；显式 `.width/.height` 优先；`.fill()` 填满 ZStack / Panel / Card 内容盒；
  在 Stack 主轴里由 `.flex(w)` 分配；VStack 默认 `Stretch` 且未显式设宽时拉满内容宽，HStack 在
  `align(Stretch)` 且未显式设高时拉满内容高（例如 1dp 竖线 `rectangle().width(1.0)`）。
- **`divider()`**：固有 `0 × thickness`（默认 1dp），可拉伸规则同 `rectangle()` 的宽度项。
  **`badge(label)`**：固有 `max(18, 文字宽 + 10) × 18`（10dp SemiBold 文本度量）。
- **Panel / Card**：子项获得内边距后的内容盒；Stack / Panel / Card / Scroll 子项填满，Text 取内容宽 +
  固有高，固定尺寸控件按固有尺寸左对齐；显式 `.fill()` 的子项占满内容盒。
- **Scroll**：子项按视口宽度测量并纵向排布，滚动偏移参与子项定位；`.horizontal(true)` 时子项按**固有宽度**（无界宽）测量并随 `scroll_x` 左移，`scroll_max` / `hscroll_max` 写入布局输出；裁剪链写入 `clips`（空交集保持为零面积裁剪而非 `None`）。
- 根节点：容器类型且未显式设宽/高时填满视口；否则取测量尺寸（不超过视口）。
- **裁剪链**：`clip = 祖先裁剪 ∩ 自身裁剪`；Panel / Card / Scroll / `.clip(true)` 加入自身矩形。
  命中测试同时受 `vclip`（动画后偏移的布局裁剪）与零面积规则约束。
- **Group 身份（稳定路径）**：`if_else / optional / for_each` 的透明 Group 被展开时，其 **带 key 的**
  后代直接挂在包裹它的父节点键命名空间下（`{parent}/g/k:{key}`，`for_each` 行即 `{parent}/g/k:{行key}`），
  **不再包含 Group 自身在兄弟中的下标** —— 在前面条件性插入 / 移除兄弟（例如 `if show { kids.push(optional(..)) }`
  位于列表之前）不会改变后续行 / 分支的节点 id，State、编辑缓冲与焦点全部保留。无 key 的后代仍按
  `{parent}/g{i}/{j}` 位置命名。Group 自身可用 `.key("name")` 固定为 `{parent}/g:name`。同一父节点下
  被 Group 展开的 keyed 后代共享 `{parent}/g/k:{key}` 命名空间，key 需在父内唯一。
- **浮层布局**：overlay 子树不参与锚点布局；在独立 pass 中按固有尺寸测量（sheet 上限视口 - 48dp，
  其余上限视口 - 16dp），相对于锚点布局矩形定位（`.overlay` 按 `align` 对齐锚点矩形，`.popover` 按
  `placement` 留 6dp 间隙并翻转，`.menu` 宽 = `max(160, label_x + 最长标签 + shortcut_gap + 最宽快捷键 + 10)`（`label_x = 10 + ✓槽16? + 图标列24?`；无选中/图标/快捷键时退化回 `max(160, 标签 + 20)`），行高 32dp、分隔线行 9dp、间距 2、内边距 6，位于锚点下方 4dp 并翻转，`.sheet` 在视口居中），随后以 `clip = None` 排布子树（不被祖先裁剪）。菜单行矩形由 `layout::menu_row_rects(panel, items)` 计算，列宽由 `layout::menu_columns(measure, items)` 计算（渲染 / 命中 / 测试共用）。

### 3.6 运行时（`glass_view::runtime`）

| 项 | 说明 |
| --- | --- |
| `Runtime::mount::<A>(RuntimeOptions)` / `Runtime::new::<A>((w, h))` | 构造并调用 `App::new` |
| `RuntimeOptions { viewport, dark, args, theme, max_visible_toasts }` | 视口（dp）、明暗、命令行、`ThemeConfig`、同时可见 toast 上限（默认 `TOAST_MAX_VISIBLE = 3`） |
| `set_measure / use_engine_measure(&GlassEngine)` | 替换文本度量（测试用 `FakeTextMeasure`；宿主用 DirectWrite） |
| `set_wake_host(f)` / `set_hwnd(HWND)` / `set_theme` / `set_dark` / `set_viewport` / `set_theme` | 宿主接线 |
| `sync()` / `mark_dirty()` / `is_dirty()` | 手动同步（通常由事件 / `tick` / `render` 自动触发） |
| `pointer_move(x, y)` / `pointer_down(x, y)` / `pointer_up(x, y)` / `click(x, y)` / `double_click(x, y)` / `wheel(x, y, delta)` / `wheel_xy(x, y, dx, dy)` | 指针事件（dp；命中、捕获、拖动由运行时处理）。`pointer_down`：toast action → overlay 滚动条 thumb 命中（开始拖拽，优先于视口内容）→ 浮层 → 节点；文本控件按下即按字符间隙定位光标并记录拖拽锚点；`.on_drag` 元素开始手势。`pointer_move`：thumb 拖动 → 悬停 → Slider / 文本拖选 / 手势 `Move`。`pointer_up`：结束拖拽；拖拽超过 3dp 的手势不触发点击。`double_click`：文本控件按词选中 + 元素 `.on_double_click`。**连击计数**：`pointer_up` 完成一次点击时记录 `(位置, 节点, 时间)`（`ClickRecord`），同位置 ≤ `MULTI_CLICK_SLOP`(4dp) 且 ≤ `MULTI_CLICK_INTERVAL`(0.5s) 的连续点击累计：第 2 次执行双击选词 / `.on_double_click`，第 3 次执行三击（`text_editor` 选逻辑行、单行框全选），第 4 次重新计为单击；`double_click(x, y)` 会把已有单击提升为双击（`--dblclick` = `--click` + `double_click`），因此连续 `--click` 与真实指针点击都能触发双击 / 三击。`wheel` = `wheel_xy(x, y, 0, delta)`；`wheel_xy` 的 `dx` 滚动横向 `scroll_view`、`dy` 滚动纵向（每刻度 56dp） |\n| `pointer_down_with_engine(&GlassEngine, x, y)` / `pointer_move_with_engine` / `pointer_up_with_engine` | 同上的宿主入口：先 `use_engine_measure(engine)` 再转发（DirectWrite 字符落点 / 选区 / thumb 几何与真实渲染一致）；旧的无引擎签名保留（使用已安装的 `TextMeasure`） |
| `key_down(vk, ctrl, shift)` / `char(ch)` / `focus_next(reverse)` / `request_focus(key) -> bool` | 键盘与焦点（打开的 picker 弹层 → 菜单 → 文本框 → `App::on_key` → 运行时默认，见 §3.3；`request_focus` 把焦点交给指定 key 的可聚焦节点） |
| `toast(msg)` / `toast_with(msg, ToastOptions)` / `toast_count()` / `toast_messages() -> Vec<(String, ToastKind)>` / `toast_age(i) -> Option<f32>` / `toast_action_rect() -> Option<Rect>` / `set_toast_max_visible(n)` / `toast_max_visible()` / `toast_queued_count()` / `tooltip_visible()` | 运行时计时 Toast（含 kind / duration / action 命中区查询、可见上限与 FIFO 排队查询）、Tooltip 文案（测试 / 宿主查询） |
| `menu_panel_rect() -> Option<Rect>` / `menu_row_rects() -> Vec<Rect>` | 最上层已打开 `.menu` 的面板矩形与逐行矩形（含分隔线行；测试 / 工具查询） |
| `picker_menu_rect() -> Option<Rect>` / `picker_menu_rows() -> Vec<Rect>` / `picker_menu_open() -> bool` / `picker_open_id() -> Option<u32>` | 当前打开的 `picker` 选项弹层（`GlassPicker::menu_frame` 几何）：`base` 面板矩形、逐行矩形（每选项一个）、是否打开、触发器节点 id；未打开时 `None` / 空 / `false`（测试 / 工具查询） |
| `alert_geometry() -> Option<(Rect, Vec<(usize, Rect)>)>` / `alert_button_rects() -> Vec<Rect>` / `alert_focus_index() -> Option<usize>` / `action_sheet_geometry() -> Option<(Rect, Vec<(usize, Rect)>)>` | 最上层 `.alert` / `.action_sheet` 的面板矩形、按钮布局（显示索引 → rect，含从左到右 / 从上到下顺序）与当前焦点按钮索引（测试 / 工具查询）；`action_sheet_geometry` 仅在顶层为 action sheet 时返回 `Some` |
| `uia_nodes() -> Vec<UiaNodeInfo>` | UIA 子 fragment 候选（逻辑 dp 坐标）：主树中带 `.key(..)` 或可聚焦、可见且启用的节点；`name` 取 tooltip > 按钮标签 / 文本 / 输入框值 / placeholder / slider 标签 / key，`control_type` 粗映射 Button / Edit / CheckBox / Slider / Text / Group（宿主 `sync_uia` 换算为屏幕像素后交给 `glass_view::uia`） |
| `drag_state() -> Option<DragState>` / `gesture_dragging() -> bool` / `tab_order() -> Vec<u32>` | overlay 滚动条 thumb 拖拽状态（`DragState { id, axis: DragAxis }`）、`.on_drag` 手势是否进行中、当前 Tab 可达节点（alert / menu 打开时为空） |
| `ghost_count()` / `ghost_opacity() -> Option<f32>` / `ghost_rects() -> Vec<Rect>` / `opacity_of_key(key)` / `effective_dark_of_key(key)` / `overlay_dark_for_key(anchor_key)` / `key_text_states()` | 退出过渡 ghost 数量 / 当前透明度、节点绘制透明度、节点有效局部明暗（最近 `.dark` 祖先或全局）、锚点浮层继承的明暗、全部带 key 文本控件的 `(key, value, selection, focused)` 快照（测试 / `GLASS_VIEW_DUMP` 诊断） |
| `ime_start(hwnd)` / `ime_composition(hwnd, flags)` / `ime_end()` / `sync_ime_candidate(hwnd)` | IME 预编辑、提交、候选窗定位（复用 `InputSession` + `TextInputState`） |
| `tick(dt) -> bool` | 步进控件 / 动画弹簧、菜单与 Toast 计时、Tooltip 悬停延迟；返回是否需要重绘（含聚焦文本闪烁） |
| `settle_animations()` | 先物化待重建（新节点自带入场过渡）再把所有弹簧 / 控件状态落到目标（确定性截图；进行中的 Toast 停在淡入结束处、已悬停的 Tooltip 直接显示） |
| `render(&mut GlassEngine, present: bool)` / `render_without_present(&mut GlassEngine)` | 渲染桥（主树 → overlay 层 → tooltip / toast） |
| `hit_test(x, y) -> Option<HitInfo>` / `rect_of_key(key)` / `id_of_key(key)` / `key_rects()` / `paint_clip_of_key(key)` | 查询（测试 / 宿主 caption 区域判断）；`hit_test` 与渲染同序：打开的 `picker` 弹层优先，其次浮层，popover / menu / sheet / picker 弹层遮挡区返回 `None`（不穿透）；入场过渡节点首帧即可命中（按目标可见性而非动画中间 opacity） |
| `scroll_offset_of_key(key) -> Option<(f32, f32)>` / `scroll_x_offset_of_key(key) -> Option<(f32, f32)>` | `scroll_view` 的纵向 / 横向 `(offset, max)` 滚动状态 |
| `has_text_focus()` / `focus()` / `text_state(id)` / `node_count()` | 焦点与编辑状态查询 |
| `backdrop_active() -> bool` / `backdrop_primitives() -> Vec<BackdropPrimitive>` | 当前是否声明了窗口背景（`App::backdrop` 返回 `Some`；`false` = page 层纯色 `theme.window_bg(dark)`）；背景里**实际会被绘制**的 raw 图元（按绘制顺序，`BackdropPrimitive { rect: Rect, kind: &'static str, fill: Option<ColorF> }`，跳过玻璃节点及其子树与 `.opacity(0)` 节点；`rect` 是应用 `.offset / .scale` 后的 `visual`，`fill` 为 `rectangle` 的 `.fg` 或任意节点的 `.background` 颜色）——无 GPU 可断言的测试 / 工具查询 |
| `HitInfo { id, path }` | 命中结果 |
| `sidebar_rect() -> Option<Rect>` / `detail_rect() -> Option<Rect>` / `sidebar_collapsed() -> bool` / `sidebar_width() -> f32` | `window_shell` 的停靠侧栏当前（动画中）矩形、detail 矩形、折叠目标态、侧栏当前动画宽度（无 shell 时 `None` / `false` / `0.0`） |
| `toggle_sidebar()` / `set_sidebar_collapsed(bool)` | 折叠/展开停靠侧栏（宽度弹簧；切换会触发 `App::body` 重跑并唤醒宿主） |
| `sidebar_pill() -> Option<(f32, f32)>` / `sidebar_scroll_offset() -> Option<(f32, f32)>` | 选中胶囊 `(top, bottom)`（未滚动侧栏坐标，动画值）与侧栏滚动 `(offset, max_scroll)`（测试 / 诊断） |
| `window_actions() -> &[WindowAction]` / `take_window_actions() -> Vec<WindowAction>` | 交通灯点击产生的窗口动作有序日志 / 取走（宿主执行；`--shot` 不取） |
| `ActionCx` / `ToastKind` / `ToastOptions` / `TOAST_MIN_DURATION` / `TOAST_MAX_DURATION` | 回调命令句柄与 Toast 选项（同 §3.1 / §3.2；`glass_view::prelude::*` 一并导出） |
| `render::toast_*` 纯几何 / 配色 | `toast_action_width / toast_content_width / toast_base_rect / toast_message_rect / toast_action_rect / toast_action_hit_rect / toast_kind_icon / toast_kind_color`（无 GPU 可测；渲染与命中测试共用） |
| `render::scrollbar_*` 纯几何 | `scrollbar_thumb / scrollbar_thumb_hit / h_scrollbar_thumb / h_scrollbar_thumb_hit / scrollbar_drag_vertical / scrollbar_drag_horizontal` |
| `render::resolve_appearance(&ThemeConfig, dark, accent) -> ResolvedAppearance` | 纯函数：给定明暗解析 glass / overlay_glass / tint / 文字色（`GlassContext::from_engine` 与节点 `.dark(bool)` 共用同一算法，可无 GPU 断言） |
| `render::ResolvedAppearance { is_dark, glass, overlay_glass, tint, text_primary, text_secondary }` | 外观解析结果 |

### 3.7 宿主（`glass_view::host`）

| 项 | 说明 |
| --- | --- |
| `host::launch::<A>(AppOptions)` | 一行启动：`run` + 错误处理 |
| `host::run::<A>(AppOptions) -> windows::core::Result<()>` | 可恢复错误入口（`--shot` 走完自动退出） |
| `AppOptions { title, width, height, min_width, min_height, dark }` | 初始窗口选项（dp） |
| 窗口能力 | 无边框 `WS_POPUP|WS_THICKFRAME` + DComp（`WS_EX_NOREDIRECTIONBITMAP`）、DWM 圆角 / 暗色标题栏 / 关闭系统 Acrylic、8px 边缘缩放、顶部 44dp 空白处可拖拽（`WM_NCHITTEST` 查询 `runtime.hit_test`：`window_shell` 的 chrome 控件与停靠侧栏返回 `Some` → `HTCLIENT`，点交通灯 / 切换胶囊不会被当成拖窗）、DPI 缩放与 `WM_DPICHANGED`、8ms 帧定时器、`WM_APP+1` 唤醒、`SetCapture` 拖动、IME 转发 |
| 窗口外壳接线（`window_shell` 应用） | 交通灯窗口动作：`WM_LBUTTONUP` 后 `runtime.take_window_actions()` → `Close: PostMessage(hwnd, WM_CLOSE)` / `Minimize: ShowWindow(SW_MINIMIZE)` / `Maximize: IsZoomed ? SW_RESTORE : SW_MAXIMIZE`（`--shot` 回放、`set_sidebar_collapsed` 均不执行）。实时液态镜头：交互模式（非 `--shot`）每帧 `SidebarLiquid::sync_window(&mut engine, hwnd, runtime.sidebar_rect(), visible = !collapsed, dark, exclude = [hwnd])`，处理 `WM_SMOOTH_GLASS_FRAME`（`handle_frame` → 首次 `became_ready` 时重新渲染），在 `WM_MOVE / WM_SIZE / 定时器` 同步；窗口关闭时 `shutdown_glass_runtime(engine, sidebar_liquid, None)`。无 `window_shell` 的应用/无实时镜头时 `sync_window(visible=false)` 是空操作，侧栏退回 `SidebarSurface::Solid` |
| 无障碍 / UI Automation（`glass_view::uia`） | 宿主 `WM_GETOBJECT`（`lparam == UiaRootObjectId`）调用 `UiaReturnRawElementProvider(hwnd, wparam, lparam, &provider)` 返回 **root provider**（`IRawElementProviderSimple + IRawElementProviderFragment + IRawElementProviderFragmentRoot`，`#[implement]`）：`Name` = 窗口标题（`GetWindowTextW`）、`ControlType` = `UIA_WindowControlTypeId`(50032)、`BoundingRectangle` = 窗口屏幕像素矩形、`IsKeyboardFocusable` / `IsEnabled` / `IsControlElement` / `IsContentElement` / `HasKeyboardFocus` / `ProcessId` / `ClassName` / `ProviderDescription`、`RuntimeId`（`[UiaAppendRuntimeId, tag]`）、`FragmentRoot` / `SetFocus`。**子 fragment**：宿主每帧 `sync_uia` 用 `Runtime::uia_nodes()`（带 key 或可聚焦节点）生成屏幕像素 `UiaChild` 快照；`Navigate` 支持 `FirstChild / LastChild / NextSibling / PreviousSibling / Parent`，`ElementProviderFromPoint` 按子 rect 命中，`GetFocus` 返回 focused 子节点；子节点 `Name` 取 tooltip / 按钮标签 / 文本 / 输入值 / placeholder / key，`ControlType` 粗映射 Button(50000) / Edit(50004) / CheckBox(50002) / Slider(50015) / Text(50020) / Group。`WM_DESTROY` / shot 退出时 `uia::uninstall` 释放 provider。真实客户端验证：`tests/uia.rs` 用 `IUIAutomation::ElementFromHandle(hwnd)` 读取 root 的 `CurrentName / CurrentControlType / CurrentBoundingRectangle` 并断言，子 fragment 经 COM `IRawElementProviderFragmentRoot::Navigate(FirstChild)` 读取。**未覆盖**：UIA pattern（Invoke / Value / Toggle / RangeValue）、TextRange / 选区、事件、以及 UIA core 对 HWND raw provider 的树遍历（`FindFirst`/TreeWalker 返回默认 Win32 client 子节点，不转发 `Navigate`；`FrameworkId` 由 UIA core 固定报告 `"Win32"`） |
| 脚本化 CLI（`--shot` 模式按命令行顺序重放） | `--shot <png>`、`--dark`、`--ui-scale <f32>`、`--size WxH`、`--click x,y`、`--type <text>`（逐字符 `runtime.char`）、`--key <combo>`（`Esc / Tab / Shift+Tab / Enter / Ctrl+Enter / Ctrl+A / Backspace / Delete / Up / Down / Left / Right / Home / End / Space / F1..F12 / 单个字母或数字`，修饰键 `Ctrl`/`Shift` 用 `+` 连接）、`--wheel x,y,delta`（滚轮刻度，向下为负；真实窗口里 `Shift+滚轮` 映射为横向 `wheel_xy(dx)`）、`--drag x1,y1,x2,y2`（按下 → 8 步移动 → 松开：拖选文本 / 拖滚动条 thumb / 触发 `.on_drag`）、`--dblclick x,y`（双击选词 / `.on_double_click`）。**每一步之前先物化重建并 `settle_animations`，执行后再次 settle + 渲染**，因此「打开菜单 → 立即点击选项」这类脚本能命中刚出现的节点；最后再截图。`WM_LBUTTONDOWN / WM_MOUSEMOVE / WM_LBUTTONUP` 走 `pointer_*_with_engine`（实时 DirectWrite 度量）。环境变量 `GLASS_VIEW_DUMP=1` 会打印带 key 节点的矩形、当前聚焦文本值以及每个带 key 文本控件的 `value / selection / focused`（便于计算 `--click` 坐标与核对落点） |

### 3.8 重导出值类型

`glass_view::{ColorF, GlassSurfaceRole, Rect, FontWeight, GlassButtonStyle, Icon}`；
`prelude` 再导出全部构造器 / 修饰符 / 状态 / 布局 / 运行时类型。

---

## 4. SwiftUI 27 对照表

| SwiftUI 27（伪代码） | `glass-view` Rust | 说明 |
| --- | --- | --- |
| `struct ContentView: View { @State var n = 0; var body: some View { ... } }` | `struct MyApp; impl App { fn new(cx) -> Self; fn body(&mut self, cx) -> Element }` | `State` 在 `new` 或 `body`（`cx.use_state`）创建 |
| `@State var text = ""` | `State<String>` + `text.get()/set()/update()` | 读取即订阅；写入自动标脏并唤醒宿主 |
| `Text("hi").font(.headline).foregroundStyle(.secondary)` | `text("hi").font_size(17.0).font_weight(.SemiBold).fg(color)` | `Text` 默认主题主色 |
| `Image(systemName:)` / `Label` | `icon(Icon::Star).icon_size(18.0)` | 复用 `glass_ui::Icon` |
| `VStack(alignment: .leading, spacing: 8) { }` | `vstack(vec![...]).align(Align::Start).spacing(8.0)` | 默认 Stretch / 8 |
| `HStack(spacing: 8) { }` | `hstack(vec![...]).spacing(8.0)` | 默认 Center |
| `ZStack(alignment: .bottomTrailing) { }` | `zstack(vec![...]).align(Align::End)` | 子项 `.fill()` 占满 |
| `Spacer()` | `spacer()` | 主轴 flex 1 |
| `.padding(16)` / `.padding(.horizontal, 12)` | `.padding(16.0)` | 统一内边距（面板 / 卡片同时作为内容 padding） |
| `.frame(width:height:)` / `.frame(maxWidth:)` | `.width(w).height(h)` / `.flex(1.0).max_width(400.0)` | `.frame(w, h)` 简写 |
| `.frame(minWidth:maxWidth:)` | `.min_width(...).max_width(...)` | 固定尺寸也受 min/max 裁剪 |
| `GlassButton`（`glass-ui`） | `button("添加").icon(Icon::Plus).style(.Prominent).on_click(..)` | 复用 `GlassButton::draw_with` / `Response` 状态 |
| `Button { } label: { Image(systemName:) }.buttonStyle(.glass)` | `icon_button(Icon::Trash).prominent(true).on_click(..)` | 复用 `GlassIconButton::draw_with` |
| `Toggle("仅显示未完成", isOn: $onlyOpen)` | `toggle(self.only_open.clone())` | 双向 `Binding<bool>` |
| `Slider(value: $priority)` | `slider(self.priority.clone()).label("新任务优先级")` | 双向 `Binding<f32>`；`slider_range` 自定义范围 |
| `Picker("", selection: $tab) { ... }.pickerStyle(.segmented)` | `segmented(&["全部","进行中","已完成"], self.filter.clone())` | 双向 `Binding<usize>` |
| `Picker("样式", selection: $style) { ForEach(styles) { Text($0.tag) } }.pickerStyle(.menu)` | `picker(self.style.clone(), &["标准地图", "混合地图", "卫星地图"])` | 菜单风格下拉：触发器 + 运行时弹层（选中行 ✓、点击外部 / Esc 关闭、↑↓/Enter）；`Runtime::picker_menu_rect / picker_menu_rows` 可查弹层几何 |
| `Toggle("接受", isOn: $ok).toggleStyle(.checkbox)` / `Checkbox` | `checkbox(self.ok.clone(), "接受条款")` | `GlassCheckbox::draw` 行（框 + label），整行点击切换，Space / Enter 切换 |
| `Picker("路线", selection: $route) { ... }.pickerStyle(.radioGroup)` / `RadioGroup` | `radio_group(self.route.clone(), &["最快", "避开收费", "风景"])`（`.horizontal(true)` 单行） | `GlassRadioGroup::draw`，点击选项写 `Binding<usize>`，hover 选项高亮 |
| `Stepper(value: $n, in: 0...10, step: 1) { Text("数量") }` | `stepper(self.n.clone(), 0.0..=10.0, 1.0).label("数量")` | `GlassStepper`（`− / +` 胶囊 + 数值文本），clamp 到范围、边界置灰 |
| `ProgressView(value: 0.6)` / `ProgressView(value: 0.6).progressViewStyle(.circular)` | `progress(0.6).label("下载")` / `progress_ring(0.6, 44.0)` | `GlassProgressView::draw_linear / draw_ring`；`.animation(spec)` 时数值变化走弹簧 |
| `Gauge(value: 0.72) { } currentValueLabel: { Text("72%") }` | `gauge(0.72).label("电量")` | `GlassGauge`（270° 弧 + 中心百分比），固有 120×104 |
| `Chart(data) { BarMark(..) }` / `AreaMark` / `SectorMark` (`Donut`) | `bar_chart(&[..])` / `area_chart(&[..])` / `donut_chart(&[..])` | 复用 `GlassBarChart::draw_signed` / `GlassAreaChart::draw` / `GlassDonutChart::draw`；默认 180×110 / 110×110，`.fg(color)` 改色 |
| `Chart(data) { LineMark(..) }.chartXAxis(.hidden)`（迷你趋势） | `sparkline(&[..])`（固有 90×28，`.width(..).height(..)`） | 复用 `GlassSparkline::draw`（折线 + 末端圆点） |
| `DisclosureGroup("高级", isExpanded: $open) { ... }` | `disclosure("高级设置", self.open.clone(), \|\| vstack(vec![...]))` | 运行时折叠头（chevron + 标题，点击 / Space 切换）+ 条件内容子树（入场淡入上浮 / 收起 ghost 淡出） |
| `TextField("标题", text: $draft)` / `.searchable` | `text_field(self.draft.clone()).placeholder("…")` / `search_field(self.query.clone())` | 点击自动聚焦；`InputSession` 路由键 / IME / 粘贴 |
| `SecureField` | `secure_field(binding)` | 眼睛按钮由 `GlassSecureField` 处理 |
| `ScrollView { }` | `scroll_view(child)` | 滚轮 / 拖动 / 裁剪（P1） |
| `ForEach(items, id: \.id) { item in ... }` | `for_each(&items, |t| t.id.to_string(), |t| ...)` | 自动 `.key`，keyed diff 保留行内状态 |
| `if cond { A } else { B }` / `if let x { }` | `if_else(cond, || a, || b)` / `optional(x.then(|| a))` | 透明 Group，不引入布局节点 |
| `.opacity()` / `.offset()` / `.scaleEffect()` / `.animation(.snappy)` | `.opacity(..).offset(x, y).scale(..).animation(SpringSpec::snappy(0.3))` | 弹簧逼近；未收敛持续 `tick` |
| `.transition(.move(edge:).combined(with: .opacity))` | `.transition(SpringSpec::snappy(0.25))` | 插入：透明 + 自下 10dp 淡入 |
| `.onTapGesture { }` / `.onHover { }` | `.on_click(..)` / `.on_hover(|on| ..)` / `.on_press(|down| ..)` | 运行时自动命中（z 序 / 裁剪 / enabled） |
| `.allowsHitTesting(false)` / `.disabled(true)` | `.hit_test(false)` / `.enabled(false)` | 穿透 / 禁用 |
| `.background(.ultraThinMaterial, in: .rect(cornerRadius:))` | `glass_panel(child).role(GlassSurfaceRole::Sidebar).radius(..)` | 浮层 / 卡片：`GlassPanel` 模糊 + 着色；**窗口骨架的停靠侧栏用 `window_shell`**（见下） |
| `NavigationSplitView { List { … } } detail: { … }` / `.navigationSplitViewColumnWidth(232)` | `window_shell(SidebarSpec::new("GlassUI").item(SidebarItem::new(Icon::Check, "任务清单").badge(3).on_select(..)).active(0), detail)`（`.width(232.0)` 改宽；需要底部固定提示时再加可选的 `.footer(title, subtitle)`） | 标准窗口外壳：贴左缘通高高浓玻璃侧栏 + 右侧 detail；侧栏选中胶囊弹簧、hover、计数 badge 由运行时绘制 / 命中；footer 可选（默认无，声明后只在侧栏表面画细线 + 文案） |
| `NavigationSplitView` 的侧栏折叠按钮 / `⌘B` / `@Environment(\.columnVisibility)` | `window_shell` 内置切换胶囊 + `Ctrl+B` + `Cx::{toggle_sidebar, sidebar_collapsed}` / `ActionCx::toggle_sidebar` / `Runtime::{toggle_sidebar, sidebar_collapsed, sidebar_rect}` | 折叠由运行时拥有（宽度弹簧 `0 ↔ width`，detail 重排）；``sidebar_collapsed()` 切换时自动重跑 `body`，detail 可让开窗口左上角的 chrome |
| 窗口左上角三色交通灯 / `ToolbarItem(placement: .navigation)` / 标题栏 | `window_shell` 内置 `TrafficLights`（红=关闭 / 黄=最小化 / 绿=缩放切换）+ `SidebarToggleCapsule`（`ChromeMetrics` 标准几何）；detail 顶部 52dp 用普通 `hstack(..).height(52.0)` 放标题 / 工具栏按钮 | 交通灯点击 → `WindowAction`（宿主执行 `WM_CLOSE` / `SW_MINIMIZE` / `SW_MAXIMIZE|SW_RESTORE`）；侧栏折叠时 chrome 留在窗口左上角，detail 标题用 `Cx::sidebar_collapsed()` 加前导缩进让开（官方模板 = 124dp） |
| `GroupBox { }` / `Card` | `card(child).padding(16.0)` | `GlassCard::draw_composable` |
| `.overlay(alignment:) { }` | `.overlay(Align::Center, \|\| spinner)` | 顶层 overlay 层、不裁剪、不占布局；仅内容节点可命中 |
| `.popover(isPresented:attachmentAnchor:arrowEdge:) { }` | `.popover(is_presented, PopoverPlacement::Below, on_dismiss, \|\| glass_panel(..))` | 锚定 + 自动翻转 + 点击外部 / Esc 关闭（`on_dismiss`） |
| `.sheet(isPresented:onDismiss:) { }` / `.alert` / 模态对话框 | `.sheet(is_presented, on_dismiss, \|\| glass_panel(..).width(520.0))` | 全视口 scrim + 居中内容 + 阻断底层 + Esc 关闭 + Tab 限定 |
| `.contextMenu { Button(..) }` / `Menu { Picker(..) }` | `.menu(is_presented, &[MenuItem::new("A").selected(sel).on_select(..)], on_dismiss)` | 锚定玻璃菜单，选中行 ✓，↑↓/Enter/Esc，点击外部关闭 |
| `.tooltip(_:)` / `.help(_:)` | `.tooltip("发送（Ctrl+Enter）")` | 悬停 500ms 后显示，运行时计时 |
| `.toast` / 临时提示条 | `Cx::toast("已保存草稿")`（或 `Runtime::toast`） | 运行时计时 2.4s、淡入淡出、底部居中，无需 App 计时 |
| `.onKeyPress(_:)` / `.onSubmit { }` | `App::on_key(&mut self, cx, KeyEvent) -> bool` / `.on_submit(f)` | 未被控件 / 菜单消费的键冒泡到 `App::on_key`；返回 `true` 消费；单行 Enter → `.on_submit` |
| `@FocusState` + `.focused($isFocused)` | `.focused(bool)` / `Cx::request_focus("key")` / `Runtime::request_focus("key")` | 上升沿聚焦、下降沿释放；目标不可聚焦 / 禁用时忽略 |
| `TextEditor(text: $body)` | `text_editor(binding).placeholder("…").min_height(120.0).max_height(190.0)` | Enter 换行、自动增高、内部滚动；Ctrl+Enter（`.on_submit`）提交 |
| `@Environment(\.colorScheme)` / `.preferredColorScheme` | `Cx::dark()` / `Cx::set_dark(bool)` / `Runtime::set_dark(bool)` / 宿主 `--dark`；节点级 `.dark(bool)` | `set_dark` 触发重建 + 重绘；节点级只翻转 `is_dark` 分支 |
| Tab 焦点遍历 / 键盘激活 | Tab / Shift+Tab / Space / Enter / Esc | 运行时维护焦点环与 `InputSession` |
| `UIViewRepresentable` / 手写布局 | 不支持（运行时接管布局）；自定义绘制仍可用 `glass_ui::d2d_session` | 纯声明式优先 |

---

## 5. SwiftUI 伪代码 ↔ Rust 声明式对照（并排）

### 5.1 计数器（State + 按钮）

```swift
// SwiftUI
struct CounterView: View {
    @State private var n = 0
    var body: some View {
        VStack(spacing: 12) {
            Text("计数：\(n)").font(.title3).bold()
            HStack(spacing: 8) {
                Button("+1") { n += 1 }.buttonStyle(.glassProminent)
                Button("清零") { n = 0 }.buttonStyle(.bordered)
            }
        }.padding(20).frame(width: 320)
    }
}
```

```rust
// glass-view
struct Counter { n: State<i32> }
impl App for Counter {
    fn new(cx: &mut AppCx) -> Self { Self { n: cx.use_state(|| 0) } }
    fn body(&mut self, _cx: &mut Cx) -> Element {
        let n = self.n.get();
        glass_panel(vstack(vec![
            text(format!("计数：{n}")).font_size(18.0).font_weight(FontWeight::SemiBold),
            hstack(vec![
                button("+1").style(GlassButtonStyle::Prominent).on_click({
                    let n = self.n.clone(); move || n.update(|v| *v += 1)
                }),
                button("清零").style(GlassButtonStyle::Bordered).on_click({
                    let n = self.n.clone(); move || n.set(0)
                }),
            ]).spacing(8.0),
        ]).spacing(12.0)).padding(20.0).width(320.0)
    }
}
```

### 5.2 双向绑定表单（Toggle + Slider + Segmented + 搜索框）

```swift
// SwiftUI
VStack(spacing: 11) {
    Toggle("仅显示未完成", isOn: $onlyOpen)
    Slider(value: $priority).frame(maxWidth: .infinity)
    Picker("", selection: $filter) {
        Text("全部").tag(0); Text("进行中").tag(1); Text("已完成").tag(2)
    }.pickerStyle(.segmented)
    TextField("输入标题", text: $draft)
}
```

```rust
// glass-view —— 绑定即数据流：控件直接写 State，body 重新求值
vstack(vec![
    hstack(vec![
        text("仅显示未完成").font_size(12.5),
        spacer(),
        toggle(self.only_open.clone()).key("only_open"),
    ]).align(Align::Center),
    slider(self.priority.clone()).label("新任务优先级"),
    segmented(&["全部", "进行中", "已完成"], self.filter.clone()).key("filter"),
    text_field(self.draft.clone()).placeholder("输入标题").key("draft"),
]).spacing(11.0).width(356.0)
```

### 5.3 带 key 的列表（ForEach + 条件视图 + 增删）

```swift
// SwiftUI
ForEach(visible) { task in
    HStack {
        Toggle("", isOn: task.done).labelsHidden()
        Text(task.title).strikethrough(task.done)
        Spacer()
        Button { tasks.removeAll { $0.id == task.id } } label: { Image(systemName: "xmark") }
    }
}
if visible.isEmpty { Text("没有匹配的任务").foregroundStyle(.secondary) }
```

```rust
// glass-view —— 行内状态（toggle 弹簧、焦点、编辑缓冲）跟随 key 迁移
let rows: Vec<Element> = visible.iter().map(|task| {
    let id = task.id;
    let tasks_ref = self.tasks.clone();
    hstack(vec![
        toggle(task.done.clone()).key(format!("done-{id}")),
        text(task.title.clone()).font_size(13.0).flex(1.0).truncate(true),
        icon_button(Icon::Close).icon_size(11.0).radius(13.0)
            .on_click(move || tasks_ref.update(|list| list.retain(|t| t.id != id))),
    ]).height(34.0).spacing(8.0).align(Align::Center)
}).collect();

let list = if_else(
    visible.is_empty(),
    || vstack(vec![icon(Icon::Search), text("没有匹配的任务").fg(MUTED)])
            .padding(12.0).spacing(6.0).align(Align::Center),
    || vstack(rows).spacing(5.0),
);
```

### 5.4 悬停 + 弹簧动画（opacity / scale / offset）

```swift
// SwiftUI
@State private var hovered = false
Card { ... }
    .opacity(hovered ? 1.0 : 0.80)
    .scaleEffect(hovered ? 1.016 : 1.0)
    .onHover { hovered = $0 }
    .animation(.snappy(duration: 0.30), value: hovered)
```

```rust
// glass-view —— 目标值来自 State；.animation 让运行时用弹簧逼近并持续请求帧
card(vstack(vec![
    text("悬停这块卡片").font_size(14.0),
    text(if hovered { "弹簧激活" } else { "静止" }).fg(MUTED),
]).spacing(8.0))
.key("hint")
.padding(16.0)
.on_hover({ let h = self.hover_hint.clone(); move |on| h.set(on) })
.opacity(if hovered { 1.0 } else { 0.80 })
.scale(if hovered { 1.016 } else { 1.0 })
.animation(SpringSpec::snappy(0.30))
```

### 5.5 条件出现过渡（transition）

```swift
// SwiftUI
if open {
    Button("appear") { }.transition(.move(edge: .bottom).combined(with: .opacity))
}
```

```rust
// glass-view —— 首次构建之后新增的节点以透明 + 下移 10dp 进入，命中在透明度收敛前自动失效
optional(self.open.get().then(|| {
    button("appear").key("appear").width(120.0).height(32.0)
        .transition(SpringSpec::snappy(0.25))
}))
```

---

## 6. 叶子控件的运行时语义

| 控件 | 按下 / 拖动 / 激活 | 状态与动画 |
| --- | --- | --- |
| `button` / `icon_button` | 按下记录 `PressFeedback`；抬起时仍在同一节点内才触发 `on_click` | `press_scale = PressFeedback::scale_for_depth(0.085)`：按下**先膨胀**（`scale` `1.0 → 1.085`，> 1.0）再释放弹簧回 `1.0`；`press_intensity(scale)` 以 `scale - 1.0` 计（`> 1.0` 才算按压态）；`hovered` 自动传入 `ButtonOptions/IconButtonOptions` |
| `toggle` | 按下 `press()`，抬起命中后 `binding.set(!on)` | `ToggleState` 弹簧 + 按下透镜；`set` 触发滑块过渡 |
| `slider` | 按下即开始拖动（`SetCapture` 级别捕获），移动按轨道比例调用 `binding.set`，抬起 `end_drag()` | `SliderState::drag_to` 即时跟随；外部改绑定时走隐式值弹簧 |
| `segmented` | 抬起命中后按 `SegmentedState::cell_rects` 定位单元写 `binding` | `SegmentedState` 滑块弹簧 |
| `picker` | 按下触发器即 `open_picker`（焦点落到触发器）；弹层行按下记录 `picker_pressed`，抬起仍在同一行 → 写 `binding` 并关闭；点击弹层外 / 触发器 / Esc → 关闭且吞掉该次点击；hover 记录 `picker_hover` 高亮行；↑↓ 记录 `picker_cursor`、Enter / Space 确认；Tab 被吞掉；关闭态聚焦触发器时 Space / Enter 打开 | 弹层入场 `picker_t` 弹簧 `0→1`（`tick` 步进、`settle_animations` 落定）；每节点 `picker_open` 至多一个为真；禁用 / 节点移除时在同步阶段自动清除；选中当前项只关闭不写绑定（不触发重建） |
| `checkbox` | 抬起命中整行 → `binding.set(!get)`；按下不改变值 | `WidgetState::Checkbox(SpringValue)` 勾选弹簧（snappy 0.20）；hover 传入 `GlassCheckbox::draw`；Space / Enter（聚焦）切换 |
| `radio_group` | 抬起命中后按 `layout::radio_option_at`（与 `GlassRadioGroup::draw` 同一行列几何）定位选项写 `binding`（值未变不写） | hover 叶子记录 `NodeState::hover_pos`，渲染时换算 `hovered_idx` 高亮所在选项；`.horizontal(true)` 等宽槽 |
| `stepper` | 按下按 `layout::stepper_side_at`（与 `GlassStepper::draw` 同一胶囊半区）记录 `stepper_press` 并 `PressFeedback::press()`；抬起仍在同一半区 → 值 ± `step` 后 clamp 到 `[min, max]` 写入（越界 / 值未变不写）；松手在节点外不改值 | `WidgetState::Stepper(PressFeedback)` 按压缩放 + 按压面纱；到达边界时对应侧图标置灰（`minus_enabled / plus_enabled`） |
| `progress` / `progress_ring` | 非交互（默认不可命中、不在 Tab 序） | `WidgetState::Progress { spring, params }`：带 `.animation(spec)` 时值变化走弹簧（`tick` 步进并请求帧），否则每次重建直接吸附；`settle_animations` 落定 |
| `gauge` / 图表族 | 非交互（默认不可命中、不在 Tab 序） | 纯绘制：数值 / 数据变化随重建即时更新（`gauge` 无弹簧；图表数据在构造时把非有限值归零，渲染时再防御性清洗） |
| `disclosure` 折叠头 | 抬起命中 → `binding.set(!get)`；聚焦后 Space / Enter 同样切换（内容子树为普通节点，照常命中 / 聚焦） | `body` 读取绑定订阅重建：展开时内容节点新建 → `.transition` 入场（opacity 0 / +10dp → 1 / 0）；收起时作为 ghost 淡出（`settle_animations` 释放）；chevron 随 `binding` 在右 / 下之间切换 |
| `search_field` | 点击任意位置按 `SearchFieldFrame::text_rect` 文本区定位光标（同 `text_field`，命中按当前 `h_scroll` 偏移换算）；按下拖动扩选、双击选词、三击全选；点击尾部清除按钮调用 `SearchFieldFrame::handle_clear_click`。**长文本横向滚动**：`GlassSearchField` 绘制文本 / 选区 / preedit 下划线 / 光标时统一左移 `TextInputState::h_scroll` 并用 `PushAxisAlignedClip` 裁剪到文本区，搜索图标 / placeholder / 清除钮位置不变；偏移由运行时 `clamp_input_hscroll` 经纯函数 `glass_ui::h_scroll_to_keep_caret` 维护（光标始终可见、不越过文本末尾） | 清除后同步写回绑定；`t.h_scroll` 随编辑 / 光标移动 / 点击更新 |
| `text_field` / `secure_field` | **单击任意位置** → 光标落到点击处字符间隙（DirectWrite 前缀度量 / 无引擎 `TextMeasure`）；**按下拖动** → 以按下点为锚点扩选（拖出控件仍跟踪），松手保留选区；**双击** → 按词选中（`word_range_at`：CJK 单字 / 拉丁数字下划线成串 / 词内 `'` `’` `-` 归属；`secure_field` 按 `•` 掩码显示）；点击选区外重定位光标并清选区；输入 / Backspace 替换选区；Esc 失焦。选区**聚焦时**由 glass-ui 绘制，**失焦后**由运行时以较淡 accent（×0.7 系数）继续绘制 | `InputSession` 路由 `WM_CHAR`、方向键 / Home / End / Backspace / Delete、Ctrl+A/C/X/V、`TextInputState` 光标闪烁；长文本超出文本区时单行输入框按 `h_scroll` 横向滚动保持光标可见（`h_scroll_to_keep_caret`；`search_field` 由 glass-ui 按同一偏移绘制并裁剪）；**三击**全选（`text_editor` 三击选逻辑行） |
| `.alert` 按钮 | 按下记录 `alert_pressed`（同时把焦点移到该按钮），抬起仍在同一按钮内 → 先 `on_action` 再 `on_dismiss`；Esc / Enter 见 §3.3 `.alert` | 焦点按钮（打开时的默认按钮索引）绘制 accent 焦点环；背景 scrim 阻断全部命中 |
| `.on_drag` / `.on_double_click` / `.on_click` / `.on_hover` / `.on_press` | 运行时按逆绘制序 + 裁剪 + enabled 命中；`.on_drag` 按下后捕获指针（Start → Move* → End），位移 > 3dp 抑制点击；`.on_double_click` 由 `double_click` 触发（文本控件同时选词） | 光标移动时 `on_hover(bool)` 仅在状态变化时触发；按钮按压视觉在拖动期间保持到松手 |

**焦点**：Tab / Shift+Tab 在 pre-order 的可聚焦节点（TextInput / Button / IconButton / Toggle /
Slider / Segmented / **Picker / Checkbox / Disclosure 折叠头**，或 `.focusable(true)`）之间循环；`Space` / `Enter`
激活按钮、切换开关 / 复选框，聚焦 Picker 时打开弹层、聚焦折叠头时展开 / 收起；`radio_group` / `stepper`
默认不进 Tab 序（纯指针控件，可显式 `.focusable(true)`）。`Esc` 取消文本焦点、关闭打开的 picker 弹层。
点击不可聚焦区域会清除焦点。焦点绑定的节点 id 经 keyed diff 保持稳定。

**IME**：`ime_start / ime_composition / ime_end` 直接转发到聚焦文本控件的 `InputSession`，
`read_ime_comp_str` / `read_ime_result_str` 解析 preedit 与提交；`sync_ime_candidate(hwnd)` 在每帧
绘制后按 `TextInputState::last_caret_dp` 调 `position_ime_candidate` 定位候选窗。**没有窗口句柄时**
（纯 headless 测试 / 尚未 `set_hwnd`）IME 相关调用安全降级为空操作，不会 panic；真实宿主在
`WM_IME_*` 中传入 HWND，宿主每帧 `sync_ime_candidate(hwnd)`。测试用字符注入 `runtime.char('你')`
验证 CJK 标量写入；未对真实 IMM32 候选窗做自动化断言（见 §7）。

---

## 7. 已知限制与后续（P1 状态，2026-12-31 限制清单批次 + §7.2 收尾批次更新）

### 7.1 本轮已完成（原 §7「未实现」清单逐条关闭）

- **A. 精确文本落点 / 拖选 / 双击选词（原第 5、7 条）**
  - 单击定位：`text_field / secure_field / search_field / text_editor` 任意位置按下，光标落到点击处的字符间隙。
    单行控件用与渲染一致的文本区（`GlassTextField` x+12/w−24、`GlassSecureField` x+12/w−48、`SearchFieldFrame::text_rect`）
    与 DirectWrite 前缀宽度（`IDWriteTextLayout::GetMetrics().widthIncludingTrailingWhitespace`）找最近光标位；无引擎时用
    `TextMeasure`（单测用 `FakeTextMeasure`）。多行 `text_editor` 复用 `editor::char_index_at_point` + `DwriteProbe /
    MeasureProbe`（换行 / 软折行 / `editor_scroll` 内部滚动偏移）。新增宿主入口 `Runtime::pointer_{down,move,up}_with_engine`
    （旧签名保留并沿用已安装度量）。单行长文本超出文本区时按 `h_scroll` 横向滚动以保持光标可见；`text_field` /
    `secure_field` / `search_field` 都适用（`search_field` 由 glass-ui 按同一 `h_scroll` 左移并裁剪，见 §7.1b）。
  - 按下拖动扩选：`text_drag { id, anchor }`，锚点 = 按下点字符，`cursor` 随指针（拖出控件外仍跟踪并夹到两端）；
    松手保留选区；点击选区外重定位光标并清选区；松手后点击行为与普通点击一致。不与父级滚动冲突（`scroll_view` 无拖拽滚动，
    thumb 拖拽在文本节点之前优先处理）。
  - 双击选词覆盖 `text_field / secure_field / search_field`（与 `text_editor` 共用 `word_range_at` + `select_word_at`），
    双击后输入 / Backspace 替换整词。**三击选整行已实现**（见 §7.1b：`ClickRecord` + `MULTI_CLICK_INTERVAL`/`MULTI_CLICK_SLOP`，`text_editor` 选光标所在逻辑行、单行框全选；`tests/finalizer.rs::triple_click_selects_logical_line_in_editor_and_all_in_single_line`）。
  - 选区绘制：`text_editor` 不再只在聚焦时绘制（未聚焦 ×0.7 较淡）；单行控件聚焦时由 glass-ui 绘制、**失焦后**由运行时
    在文本区裁剪内以较淡 accent（0.14/0.24 × 0.7）绘制选区。IME preedit 作为合成串参与同一 DWrite 布局：光标 / 下划线按
    preedit 字符宽度对齐，选区索引夹到文本长度不越界。
  - 分词（`glass_ui::word_range_at`）：CJK 表意文字 / 假名 / 谚文**单字成词**且不与拉丁 / 数字合并（`中文abc` → `中`、`文`、`abc`）；
    拉丁字母 / 数字 / 下划线成串（`foo_1`）；撇号 `'` `’` 与连字符 `-` 仅当位于两个词字符之间时归属该词（`don't-stop`、`it’s`），
    其余标点单字符成词。未做 UAX #29 词典分词（如泰语 / 韩语形态分析仍按上述规则）。
- **B. 滚动条拖拽 + 横向滚动（原第 2 条）**
  - 纵向 overlay thumb 可拖：热区 = thumb 外扩（`scrollbar_thumb_hit`，宽 12dp、上下各 +3dp）；按下命中热区优先于内容节点开始拖拽
    （不设置 `pressed`，拖动中 / 松手都不触发内容 `on_click`）；拖动按比例更新 offset（`value = target`，无弹簧滞后）并标记
    布局脏；拖动中 thumb 加粗 2dp、alpha 由 0.30/0.34 提到 0.56/0.62；`Runtime::drag_state()` 暴露 `DragState { id, axis }`，
    `NodeState::scroll_dragging` 驱动渲染；松手结束。
  - 横向滚动：新增 `scroll_view(child).horizontal(true)`（显式开关）。子项按固有宽度测量、随 `scroll_x` 左移；内容固有宽 > 视口时
    出现底部 4dp 横向 thumb（最小宽 24dp、位于底部内缘 3dp，可拖，热区 12dp 高）。`Runtime::wheel_xy(x, y, dx, dy)`（`wheel` 保留，
    等价 `wheel_xy(x, y, 0, delta)`），宿主 `Shift+滚轮` 映射为 `dx`；未开启 `.horizontal` 的 `scroll_view` 保持纯纵向。
  - 纯函数：`render::{scrollbar_thumb, scrollbar_thumb_hit, h_scrollbar_thumb, h_scrollbar_thumb_hit, scrollbar_drag_vertical,
    scrollbar_drag_horizontal}`；查询：`Runtime::{scroll_offset_of_key, scroll_x_offset_of_key, drag_state}`。
- **C. `.alert` 原语 + 浮层焦点陷阱（原第 1 条）**
  - 新增 `.alert(presented, AlertOptions, on_dismiss)`（运行时绘制的 `OverlayKind::Alert`，不占子节点）：全视口 scrim +
    居中玻璃面板（宽 340dp，高自适应；标题 / 说明 / 按钮行）。`AlertButton::{new, cancel, destructive}` + `AlertButtonStyle`
    （`Default` 强调色 `Prominent`、`Cancel` 中性 Glass、`Destructive` 警示红 `GlassButtonStyle::Destructive`）；Cancel 恒排最左，
    其余按声明顺序；空按钮列表显示默认「好」。Esc → Cancel 的 `on_action` + `on_dismiss`；Enter / Space → 当前聚焦按钮
    （初始为默认按钮 = 首个 Default 风格，否则最后一个非 Cancel）；Tab / Shift+Tab 在按钮间循环；打开时焦点进入对话框
    （背景节点不再持有焦点、`tab_order()` 为空），关闭后焦点还原到打开前节点；scrim 与面板空白区吞掉所有命中，背景不可点。
  - `sheet / popover / menu` 打开时同样限制 Tab 在浮层内（sheet / popover：仅内容子树可聚焦；menu：Tab 被吞掉且焦点从背景移入菜单），
    Esc 关最上层，关闭后焦点还原到打开前节点。`Runtime::alert_geometry / alert_button_rects / alert_focus_index / tab_order` 可查询。
  - **action sheet 与嵌套浮层焦点栈已在 §7.1b 实现**（`.action_sheet(presented, ActionSheetOptions, on_dismiss)`、`overlay_stack` 逐层焦点还原、`tests/finalizer.rs` 覆盖），不再是遗留项；本节 C 条仅记录 alert 原语本身。
- **D. 节点级 `.dark(bool)` 完整材质（原第 6 条）**
  - 子树 `.dark(true/false)` 时用最近祖先的值作为局部 `is_dark`，并通过 `render::resolve_appearance(theme, dark, accent)`
    （与 `GlassContext::from_engine` 同一算法）重新解析 `glass / overlay_glass / tint`，渲染上下文 `resolve_dark_ctx` 替换后传给
    子树：Panel / Card / Button / IconButton / Toggle / Slider / Segmented / TextField / text_editor、文字、阴影全部按局部明暗绘制；
    嵌套取最近祖先；挂在 dark 节点上的 `.overlay / .popover / .sheet / .menu / .alert` 继承锚点链的局部明暗（`OverlayRoot::dark`）。
  - 查询：`Runtime::effective_dark_of_key / overlay_dark_for_key`；纯函数 `render::resolve_appearance` 可无 GPU 断言材质差异。
- **E. 退出过渡 + 通用手势（原第 4 条）**
  - 退出过渡：被移除且带 `.transition(..)` 的节点（含 keyed 列表删除）整棵子树作为 `Ghost`（独立 arena 快照 + 状态）保留，
    目标 opacity → 0、offset_y +10dp，按该 `SpringSpec` 收敛；ghost 不在活动树内——`hit_test` 不命中、不收事件、不参与焦点；
    收敛后释放状态；`settle_animations()` 直接落定并释放。退出动画期间重新插入同 key（无 key 用同路径）节点**接管** ghost 当前
    opacity / offset 弹簧值继续回到目标（不闪断）。`Runtime::ghost_count / ghost_opacity / opacity_of_key / ghost_rects` 可查询。
    限制：ghost 不占布局（不影响兄弟排布）；每次布局后 `relayout_ghosts` 按新布局重算其 slot 并让整棵 ghost 子树跟随重排（见 §7.1b）；最多同时保留 24 个 ghost（超出丢最旧）。
  - 手势：`.on_drag(|phase: DragPhase, dx, dy|)`（`DragPhase::{Start, Move, End}`，dx/dy 为相对按下点的 dp 位移；按下后拖出元素
    仍持续收到；移动 > 3dp 后松手不触发 `on_click`；`Runtime::gesture_dragging()`）；`.on_double_click(||)` 元素级（文本控件先选词
    再回调，不冲突）。**仍未做**：多指 / 长按 / 速度识别器、跨节点拖放（drag & drop）。（三击已实现，见 §7.1b。）
- **F. Toast 小项（原第 7 条后半）**
  - 可见条数可配置：`Runtime::set_toast_max_visible(n)` / `RuntimeOptions::max_visible_toasts`（默认 `TOAST_MAX_VISIBLE = 3`）；
    达到上限后新 toast 进入 FIFO 队列而非丢弃（不再挤掉最旧），可见 toast 到期后按队列顺序依次滑入；`toast_queued_count()` 查询。
    Toast 保持**非模态**：不抢焦点、不阻挡点击，仅 action 按钮可点。
- **其他（顺带）**：宿主新增 `--drag x1,y1,x2,y2`、`--dblclick x,y`、`Shift+滚轮 → wheel_xy(dx)`；`GLASS_VIEW_DUMP=1` 额外打印
  `focused_text` 与每个带 key 文本控件的 `value / selection / focused`；示例 `windows/glass-view-demo/src/bin/glass-view-limits.rs`
  （preset `text / alert / actionsheet / search / scroll / dark / toast`）。

### 7.1b 本批次已完成（§7.2 收尾，2026-12-31）

- **UIA 最小真实实现**：`glass_view::uia` + 宿主 `WM_GETOBJECT`；root provider（Name / ControlType / BoundingRectangle / IsKeyboardFocusable / RuntimeId 等）与 keyed / 可聚焦子 fragment（粗映射 Button / Edit / CheckBox / Slider / Text / Group），真实 `IUIAutomation` 客户端测试见 §9 `tests/uia.rs`；覆盖范围与未覆盖项见 §7.2 第 1 条与 §3.7。
- **`search_field` 长文本横向滚动**：`TextInputState::h_scroll` + `map_selection_over_preedit` / `h_scroll_to_keep_caret` 纯函数；glass-ui 绘制左移 + 裁剪，运行时命中按同一偏移换算（`tests/finalizer.rs`、`glass-ui::input::session_tests`）。
- **连击（双击 / 三击）**：`ClickRecord` 记录同位置 ≤0.5s 的连续点击；三击 `text_editor` 选逻辑行（`editor::logical_line_range`，不含换行），单行框全选；`--click` 连点、真实指针点击、`--dblclick` / `WM_LBUTTONDBLCLK` 统一计数。
- **浮层焦点栈**：`overlay_stack: Vec<OverlayFocusEntry>` 逐层记录打开前焦点；关闭最上层回上一层浮层内元素，全部关闭回 opener。
- **action sheet**：`.action_sheet(presented, ActionSheetOptions, on_dismiss)`（`OverlayKind::ActionSheet`）底部居中、纵向堆叠全宽按钮、Cancel 独立分组置底，Esc / Enter / Tab / 焦点陷阱与还原同 alert；`Runtime::action_sheet_geometry()`。
- **ghost 随布局重排**：`relayout_ghosts` 每次布局后按旧父路径 + 旧前驱兄弟路径重算 ghost slot 并平移整棵 ghost 子树；`Runtime::ghost_rects()`。
- **IME preedit 选区对齐**：`glass_ui::map_selection_over_preedit(sel, cursor, preedit_len, value_len)` 把选区索引映射到含 preedit 的显示串（插入点之后右移 preedit 宽度、夹取到显示长度），单行框与 `text_editor` 选区矩形共用。
- **demo 使用 `scroll_view`**：主示例任务列表放进 `scroll_view(...).flex(1.0)`（滚动 / 裁剪 / overlay thumb 在任务溢出时出现；`--click/--type/--wheel` 脚本验证并产出 `glass-view-demo-scroll.png`）。

### 7.1c 本批次已完成（声明式控件补齐 / 组件对齐 SwiftUI 27，2026-12-31）

原缺口：`glass-ui` 已有的 `GlassPicker` / `GlassCheckbox` / `GlassRadioGroup` / `GlassStepper` /
`GlassProgressView` / `GlassGauge` / `GlassBarChart` / `GlassAreaChart` / `GlassDonutChart` /
`GlassSparkline` 没有声明式封装。本批次全部补齐（`glass_view::prelude` 导出，命名 SwiftUI 风格小写）：

- **表单族**：`picker(binding, options)`（触发器 `GlassPicker::draw_trigger` + 运行时拥有的弹层
  `GlassPicker::draw_menu_aligned`；`NodeState::picker_open / picker_t` + `Runtime::picker_{hover,cursor,pressed}`；
  命中 / 悬停 / 键盘 / 外部点击吞掉 / Esc / 禁用清理都在运行时；`Runtime::picker_menu_rect / picker_menu_rows /
  picker_menu_open / picker_open_id` 可查询）、`checkbox(binding, label)`（`GlassCheckbox::draw` +
  `WidgetState::Checkbox(SpringValue)` 勾选弹簧）、`radio_group(binding, options)`（`GlassRadioGroup::draw` +
  `NodeState::hover_pos` 选项 hover 高亮；`.horizontal(true)` 复用 `.horizontal` 修饰符）、
  `stepper(binding, range, step)`（`GlassStepper::draw` + `WidgetState::Stepper(PressFeedback)`；半区命中
  `layout::stepper_side_at` 与绘制同一几何；clamp / 边界置灰）。
- **进度 / 仪表**：`progress(value)`（`GlassProgressView::draw_linear`，`.label("…")` 标题 + 百分比行）、
  `progress_ring(value, size)`（`draw_ring`）、`gauge(value)`（`GlassGauge::draw`，`layout::gauge_metrics`
  纯几何）。`progress*` 在 `.animation(spec)` 时数值变化走 `WidgetState::Progress { spring, params }` 弹簧
  （`tick` 步进、`settle_animations` 落定），无 `.animation` 直接吸附。
- **图表族**：`bar_chart`（`draw_signed`，带 0 基线的正负柱）、`area_chart`（`draw`）、`donut_chart`（`draw` +
  6 色 palette）、`sparkline`（`GlassSparkline::draw`）；构造时非有限样本归零，空 / 单值 / 负数 / 全零 / NaN
  均在 `tests/widgets.rs::degenerate_*` 覆盖（不 panic，尺寸不变）。`.fg(color)` 改数据色。
- **DisclosureGroup**：`disclosure(title, binding, content)` = 新 `ElementKind::DisclosureHeader`（可点击 /
  可聚焦 / hover / chevron 朝向，`Space` / `Enter` 切换）+ `if_else(binding.get(), content, 空)`：
  `content` 仅展开时构建，入场经 `.transition` 淡入上浮，收起时作为 ghost 淡出（复用既有退出过渡）。
- **命中 / 焦点 / UIA**：`HitTarget::{PickerItem, PickerBlocked}`；picker 弹层在 `resolve_hit` 中最先判定
  （高于 `OverlayRoot` 浮层）；`node_interactive` 增加 Picker / Checkbox / RadioGroup / Stepper /
  DisclosureHeader，`node_focusable` 增加 Picker / Checkbox / DisclosureHeader；`uia_control_type` 粗映射
  Picker / RadioGroup / Stepper / DisclosureHeader → Button、Checkbox → CheckBox，`uia_node_name` 取
  选中选项 / label / 标题 / stepper 数值。
- **禁用态**：所有无原生 disabled 参数的叶子控件在 `.enabled(false)` 时跳过命中（`eff_enabled`）并在绘制后
  叠一层窗口底色蒙层（`draw_disabled_veil`，60% 透明度）弱化；`DisclosureHeader` 直接使用弱化配色。
- **纯几何**：`layout::{radio_cells, radio_option_at, stepper_buttons, stepper_side_at,
  format_stepper_value, stepper_text, gauge_metrics, picker_menu_frame, unit_value}` 与
  `layout::*_W / *_H` 固有尺寸常量，无 GPU 可断言。
- **测试 / 示例**：`tests/widgets.rs` 14 项；`glass-view-demo/src/bin/glass-view-widgets.rs`（浅 / 暗 / alt /
  picker 展开截图）。文档 §3.2 / §3.6 / §4 / §6 / §9 / §10 同步。

### 7.2 仍未实现 / 已知限制（不静默省略）

1. **UIA 覆盖边界**：root provider 与子 fragment 已实现并经真实 `IUIAutomation` 客户端验证（Name / ControlType / BoundingRectangle；子 fragment 经 COM `Navigate` 读取）。仍**未覆盖**：
   - UIA pattern（Invoke / Value / Toggle / RangeValue / Selection）与 TextRange / 选区 / 事件订阅 —— `GetPatternProvider` 返回不支持；
   - UIA core 对 HWND raw provider 的**树遍历**不转发 `Navigate`（`FindFirst` / `ControlViewWalker.GetFirstChildElement` 返回默认 Win32 client 子节点而非我们的子 fragment）——子 fragment 目前只能由直接调用 provider COM 接口的客户端 / 辅助技术访问；`FrameworkId` 由 UIA core 固定为 `"Win32"`（provider 自己的 `UIA_FrameworkIdPropertyId` 返回值被覆盖）。
2. **文本分词（词典分词）**：`word_range_at` 仍为规则式（CJK 单字 + 拉丁 / 数字 / 下划线串 + 词内撇号 / 连字符），非 UAX #29 词典分词；泰语等无空格语言的词典切分未做（双击只按上述规则；三击选整行不受影响）。
3. **IME preedit 选区**：选区索引已按 preedit 插入位置与宽度映射（`map_selection_over_preedit`，夹取不越界），选区矩形与字形对齐；但当选区**跨过光标**（同时包含 preedit 前后的文本）时高亮仍是一段连续区间，会把 preedit 字形一起覆盖（不做分段镂空）。
4. **窗口外壳（`window_shell`）—— 实时液态镜头**：`SidebarLiquid` 只在**交互式宿主**里启用，且需要 `engine.sidebar_liquid_ready` 就绪（依赖显示器捕获 + 独立 GpuLens 交换链，与旧立即模式 `glass-demo` 同一套）；`--shot`、headless / 测试、以及镜头尚未就绪或捕获不可用时，侧栏自动使用 `SidebarSurface::Solid`（macOS 实底 `#ECEEF2` / `#15161A`）——视觉上仍是"贴边、通高、浓玻璃"，但没有实时折射；Veil（75–85% 浓 tint）只在实时镜头之上叠加。未对真实交互窗口的实时透镜做自动化截图断言（本仓库的环境只能用 `--shot` 验证 Solid 路径）。
5. **窗口外壳 —— 侧栏内容不是树节点**：导航行 / 品牌 / 可选 footer（`spec.footer` 声明了才画）由运行时按 `SidebarSpec` 用 `GlassSidebar` 绘制，**不**进入 Element 树：没有各自的 `key` / `rect_of_key`、不参与 Tab 焦点遍历、不出现在 `Runtime::uia_nodes()`（UIA 子 fragment）里；hover / 选中 / 滚动都是运行时状态。`window_shell` 的 detail 子树照常有完整节点能力。一个树只支持一个 `window_shell`（取首个）。
6. **窗口外壳 —— 侧栏滚动与细节**：侧栏只支持滚轮滚动（弹簧偏移，`sidebar_scroll_offset` 可查），没有可拖拽的 overlay thumb，也不支持拖拽滚动；侧栏行计数 badge 宽度在绘制时用 `TextMeasure` 量，不参与布局。detail 的标题栏需由应用自己在顶部留出 52dp（官方模板用 `.height(52.0)` 的 hstack），侧栏折叠后 chrome 位于窗口左上角 x ≤ 124dp，应用用 `Cx::sidebar_collapsed()` 决定是否加前导缩进；`Cx::sidebar_collapsed()` 只反映"目标折叠态"，不反映弹簧中间值。折叠侧栏的中途宽度下导航行仍按当前宽度绘制（极窄时文字被裁），不单独做淡出。
7. **`picker` 弹层细节**：几何沿用 `GlassPicker::menu_frame` 的 macOS 锚定语义——选中行对齐触发器中心，
   **不做窗口边缘夹取**：选中项靠后（或触发器靠近窗口顶部）时菜单会向上伸出视口，伸出部分的选项行看得见
   但点在窗口外（与 `GlassPicker` 原语义一致，不做翻转 / 滚动）。弹层选项为静态 `&[&str]`：不支持图标、
   快捷键、分隔线、分组、多选或动态增删；弹层打开时它在命中排序上**高于** `OverlayRoot` 浮层（若同时还有
   `.menu` / `.popover` / `.alert` 打开，点击先被 picker 弹层消费，直到它关闭）。`picker` 触发器宽度默认
   按最宽选项测量（选项变化时宽度可能变）；`.enabled(false)` 或节点被移除时弹层在同步阶段自动关闭。
8. **图表族**：只封装数据绘制——**没有**坐标轴 / 刻度 / 网格 / 图例 / tooltip / 选中高亮 / 缩放交互；`.label("…")`
   对图表不生效（`glass-ui` 图表 draw 无标题参数，标题请用相邻 `text(..)`）。`donut_chart` palette 固定 6 色循环
   （`.fg` 只改首色）；`area_chart` / `sparkline` 的非有限样本被按 `0.0` 处理（不是断线）；全等值数据压缩为
   底部平线；`bar_chart` 空 / 全零不绘制任何柱（保留空白占位）。
9. **`gauge` / `progress` 动画**：`gauge` 无弹簧（数值变化随重建即时更新）；`progress` / `progress_ring` 仅在
   带 `.animation(spec)` 时对数值做弹簧（无 `.animation` 时直接吸附）；`checkbox` 勾选弹簧固定 snappy(0.20)，
   不受 `.animation(..)` 影响（`.animation` 仍作用于该节点的 opacity / offset / scale）。三者与图表默认
   **不进入 Tab 序**、不可点击；`radio_group` / `stepper` 同样默认不进 Tab 序（可显式 `.focusable(true)`）。
   UIA 仅粗映射 ControlType（无 RangeValue / Selection / Toggle pattern，见 §7.2 第 1 条）。
10. **`.enabled(false)` 弱化方式**：除 `button / icon_button / toggle / slider / segmented / 输入框`（glass-ui 原生
    enabled 参数）外，新控件没有原生 disabled 绘制参数——禁用时跳过命中 / 焦点，并在绘制结果上叠一层 60%
    窗口底色蒙层（`draw_disabled_veil`），不是重新着色的真正 disabled 主题色；在深色玻璃面板上表现为一条
    较暗的圆角底色带（可在截图 `glass-view-widgets-dark.png` 的「离线模式」复选框中看到）。
11. **`disclosure`**：`content` 是 `FnOnce`，在 `disclosure(..)` 被调用的那次 `body` 里**读取 `binding`** 决定是否
    构建（因此必须在 `body` 中使用才会订阅 / 重建）；若 `content` 返回的是 `Group`（`if_else` / `optional` /
    `for_each` 的返回值），`.transition` 无法挂到被透明展开的子节点上——展开 / 收起仍正常，只是没有淡入淡出
    过渡。折叠头不提供 summary / accent 色 / 禁用态参数（可用外层 `.enabled(false)` 弱化整个分组）。
12. **窗口背景（`App::backdrop`）**：默认是纯色 `theme.window_bg(dark)`，运行时不再自带任何彩色光斑 / 渐变；
    想要彩色舞台的页面必须由 App 自己声明（见 §3.1 `backdrop`）。限制：只 raw 图元（`zstack / vstack / hstack /
    scroll_view / rectangle / divider / text / icon / badge / spacer` + 上述修饰符），**玻璃控件、运行时 widget
    与浮动层（`.overlay / .sheet / ...`）被忽略**（不绘制、不命中、不进 UIA）；每次重建静态求值（`.transition` /
    `.animation` 弹簧不生效，`.opacity / .offset / .scale` 按目标值直接绘制）；不接收任何指针 / 键盘事件、不进入
    `rect_of_key` / Tab 序 / `uia_nodes()`；布局是整窗视口，停靠侧栏随后画在它上面（实底侧栏盖住背景的左栏部分；
    交互窗口的实时透镜模式下，背景只裁剪绘制在 detail 列内，侧栏区域保持透明以透出窗口后的实时透镜）。文本度量用运行时当前 `TextMeasure`（宿主为 DirectWrite），因此背景
    里的 `text` 尺寸与主树同源；`backdrop()` 求值期间调用 `cx.set_dark` 不会额外重跑 `body`（应在 `body` 里切明暗）。

---

## 8. 性能与阶段保证

- **重建只在 dirty 时发生**：`State` 读取注册依赖；干净 `sync()` 不调用 `App::body`
  （测试 `state_change_marks_dirty_and_body_only_runs_when_dirty`）。
- **每帧只 tick 动画 + render**：`Runtime::tick(dt)` 仅在仍有弹簧未收敛 / 控件动画 / 文本焦点闪烁 /
  状态脏时返回 `true`，宿主据此重绘；无动画时帧循环不做 GPU 工作。
- **不重建 D3D 资源**：`GlassEngine` 与 `BackdropPool` 由宿主单例持有；运行时只发 D2D / glass draw。
- **阶段**：渲染严格按 `docs/GLASSUI_WINDOWS_API.md` §2；`cargo test --workspace` 与真实窗口
  `--shot` 均 exit 0、无 panic、无 phase 断言触发。

---

## 9. 测试矩阵（`windows/glass-view/tests/declarative.rs`）

| 测试 | 覆盖 |
| --- | --- |
| `layout_vstack_padding_spacing_flex_spacer` | VStack 固定尺寸 / padding / spacing / flex Spacer 精确 Rect |
| `layout_hstack_flex_and_cross_center` | HStack flex 分配 + 交叉轴居中 |
| `layout_zstack_overlay_alignment_and_fill` | ZStack 对齐 + `.fill()` + 文本度量 |
| `layout_text_wrap_fake_measure` | Fake 文本度量 + 自动换行多行高度 |
| `layout_min_max_frame_and_alignment` | min/max 约束与显式尺寸 |
| `layout_root_fills_viewport_and_groups_flatten` | 根容器填满视口 / Group 透明展开 |
| `layout_positions_for_toggle_app` | 运行时布局结果 |
| `toggle_click_flips_two_way_binding_and_reruns_body` | Toggle 点击 → 绑定 → 重建 → 文本宽度变化 |
| `button_click_hover_press_callbacks` | hover 进入 / 离开、press 按下 / 抬起、拖出取消点击、`on_click` |
| `state_change_marks_dirty_and_body_only_runs_when_dirty` | 脏标记与「仅 dirty 重跑 body」 |
| `clipping_hit_test_and_disabled` | Panel 裁剪命中、禁用不可点、父级 on_click |
| `hit_test_false_passes_through_to_parent` | `.hit_test(false)` 穿透 |
| `text_input_focus_typing_tab_and_bindings` | 点击聚焦、CJK 写入、Backspace、外部 set 同步、Tab / Shift+Tab、Esc 失焦 |
| `slider_drag_and_segmented_clicks_update_bindings` | Slider 按下 / 拖动 / 抬起与双向绑定；Segmented 单元命中 |
| `spring_animation_converges_and_requests_frames` | opacity / offset / scale 弹簧；逐帧收敛并停止请求帧 |
| `transition_fades_in_new_nodes_and_becomes_hittable` | 插入过渡：透明 + 下移 → 收敛后可命中 |
| `keyed_diff_preserves_widget_state_focus_and_order` | 条件插入 + 列表删除后，keyed 节点焦点 / 编辑状态保留 |
| `tab_traversal_order_and_space_activation` | 焦点遍历顺序、Space / Enter 激活、循环 |
| `state::tests::*`（2 项） | State get/set/update 通知；Binding 双向 + 订阅 |
| `layout_rectangle_default_fill_flex_and_stretch` | `rectangle()`：0×0 固有尺寸、`.fill()`、显式宽高、HStack `.flex`、VStack Stretch |
| `layout_divider_badge_and_background_modifiers` | `divider()` / `badge()` 固有尺寸与 `99+`；`.background*` / `.badge*` 不改变布局 |
| `shape_hit_test_click_hover_and_spring_animation` | `rectangle()` 的 `on_click` / `on_hover` 命中与 opacity / offset / scale 弹簧 |
| `scroll_panel_and_clip_true_clip_chains_follow_visual_rects` | 渲染裁剪链：`paint_clip_of_key`（Scroll 视口 ∩ Panel）、滚动后视口不变、越界 / 完全裁掉不可命中 |

`windows/glass-view/tests/interaction.rs`（新增）：

| 测试 | 覆盖 |
| --- | --- |
| `keyboard_routing_widget_then_app_then_runtime` | 编辑键留在控件、`.on_submit` 消费 Enter、Ctrl+Enter / Esc / 无 `on_submit` Enter / Tab / 非文本焦点键冒泡到 `App::on_key`，返回 `true` 抑制默认行为 |
| `entering_node_is_hittable_and_clickable_on_first_frame` | `.transition` 入场节点首帧即可命中并触发 `on_click` |
| `cx_set_dark_switches_runtime_and_rebuilds_app` | `Cx::set_dark` → `Runtime::dark()` 立即生效、重建时 `cx.dark()` 反映新值；`Runtime::set_dark` 同步给 `Cx` |
| `node_level_dark_modifier_does_not_change_layout` | `.dark(bool)` 仅为绘制期覆盖，不影响布局 |
| `overlay_layer_is_unclipped_does_not_affect_layout_and_claims_only_its_own_nodes` | `.overlay` 不占布局、溢出锚点与 Panel、不被父裁剪（`paint_clip=None`）、只命中自身节点 |
| `popover_anchors_dismisses_outside_and_blocks_the_tree_behind` | popover 锚定 / 外部点击与 Esc 关闭 / 吞掉底层与 padding 点击 / 关闭后底层恢复可点 |
| `sheet_centers_blocks_everything_behind_and_esc_dismisses` | sheet 居中、scrim 与面板空白均阻断底层、内容可交互、Tab 限定在 sheet、Esc 关闭 |
| `menu_opens_anchored_selects_esc_outside_and_keyboard` | 菜单锚定行几何、点击选中并关闭、外部点击 / Esc 关闭、↑↓ + Enter 键盘选择、吞掉底层点击 |
| `tooltip_appears_after_hover_delay_and_toast_auto_dismisses` | tooltip 约 500ms 延迟出现 / 移开隐藏 / 显示帧请求重绘；`Cx::toast` 入队、`tick` 计时、`TOAST_DURATION` 后自动移除 |
| `focused_modifier_rising_edge_and_request_focus` | `.focused(true)` 首帧聚焦、稳态不抢焦点、下降 / 上升沿；`Cx::request_focus` 与 `Runtime::request_focus`，不可聚焦 key 忽略 |
| `text_editor_multiline_grows_scrolls_and_submits_on_ctrl_enter` | `text_editor`：Enter 换行、Ctrl+Enter 提交、随内容增高、`max_height` / `min_height` 约束、聚焦 / Tab / Esc |
| `button_intrinsic_width_reserves_trailing_and_leading_icon_slots` | 带 trailing / leading 图标的按钮固有宽度（标题盒容得下整段标题） |
| `flex_distribution_is_clamped_to_max_width_and_min_wins_over_smaller_max` | flex 后按 `max_width` / `max_height` 夹紧；`max_width < min_width` 时 min 优先 |
| `toggling_an_earlier_conditional_sibling_keeps_list_state_and_focus` | 条件性在列表前插入 / 移除兄弟，列表行的节点 id、编辑状态与焦点不漂移 |
| `hover_bubbles_to_ancestors_and_leaves_only_when_leaving_the_subtree` | 子星标 / 图标按钮间移动保持行 hover；离开子树才结束；嵌套控件各自 hover |
| `scrollbar_thumb_geometry_is_pure_and_proportional` | `scrollbar_thumb` 纯函数：无溢出 / 过小视口为 None、长度 / 位置比例、最小 24dp、夹在轨道内 |
| `runtime_exposes_scroll_offset_and_scrollbar_thumb_stays_inside_viewport` | `scroll_offset_of_key` 返回 `(offset, max)`、滚轮推进 56dp/格、thumb 留在视口内并随滚动下移 |

`windows/glass-view/tests/polish.rs`（P2 打磨，新增）：

| 测试 | 覆盖 |
| --- | --- |
| `action_cx_click_toasts_switches_dark_and_requests_focus_without_state_queue` | `on_click_cx` 内 `toast / set_dark / request_focus` 立即生效、下一帧 `cx.dark()` 同步；`toast_with` kind + action 点击回调并关闭；`on_submit_cx`；`Cx::toast_with` |
| `action_cx_hover_variant_fires_and_drains_immediately` | `on_hover_cx` 收到 true 并即时应用 `toast` 命令（离开仅 false） |
| `toast_kind_icons_colours_and_pure_geometry` | `ToastKind` → 图标 / 明暗配色；`toast_content_width / toast_base_rect`（底部居中、叠加、视口夹紧）、`toast_message_rect / toast_action_rect / toast_action_hit_rect` 不重叠 |
| `toast_options_duration_is_clamped_and_custom_duration_expires` | `ToastOptions` 默认值、`duration` 夹紧、自定义寿命到期移除 / 默认 2.4s 移除、`settle_animations` 保留存活 Toast（最小寿命下仍可见） |
| `toast_action_click_outside_does_not_fire_and_closes_only_on_button` | action 按下后移出抬起不触发；点别处不触发；完整点击触发一次并关闭 |
| `rich_menu_geometry_adaptive_width_separator_and_disabled` | 图标 + 快捷键 + 选中 + 分隔线 + 禁用菜单的面板宽 / 高、行高（32 / 9）、行位置；点禁用行 / 分隔线无回调、不关闭；点普通行 `on_select` 并关闭 |
| `rich_menu_keyboard_skips_disabled_and_separator_and_select_cx_runs` | ↑↓ 跳过分隔线 + 禁用行并环绕、首按 ↓→首可选行 / ↑→末可选行；Enter 激活；`on_select_cx` toast + set_dark 立即生效；点击行同路径 |
| `text_editor_selection_shift_ctrl_a_and_double_click_word` | Shift+Right 扩展选区、Ctrl+A 全选、重置值清选区；双击选英文词 `world`、CJK 单字 `结`、CJK 后的拉丁串 `abc`（不再与中文合并）、空白字符；双击聚焦 |

`windows/glass-view/tests/limits.rs`（§7 限制清单批次，新增 14 项）：

| 测试 | 覆盖 |
| --- | --- |
| `single_line_click_places_caret_at_clicked_gap` | 单行框点击任意字符间隙定位光标、输入插在点击处（`上海\|周末` + X → `上海X周末`）、右侧 / 左侧夹取到末尾 / 开头、空串 → 0 |
| `drag_selects_text_keeps_selection_and_typing_replaces_it` | 按下拖动扩选（锚点 + 跟随）、拖出控件夹到末尾、松手保留、输入 / Backspace 替换选区、失焦保留选区、点选区内重定位并清选区 |
| `double_click_selects_words_in_single_line_fields` | `text_field` 双击选英文整词并输入替换；`中文abc` → CJK 单字 / `abc` 一串（CJK-Latin 边界切分） |
| `editor_click_drag_and_double_click_use_wrapped_geometry` | `text_editor` 单击定位（硬换行 / 段落）、按下拖动跨行选区、Backspace 删除选区、双击选词并替换 |
| `scrollbar_thumb_geometry_and_drag_math_are_pure` | 纵向 / 横向 thumb 纯函数、12dp 热区、纵向 / 横向拖动比例与 0..max 夹取 |
| `vertical_thumb_drag_scrolls_proportionally_without_clicking_content` | thumb 命中优先于内容、`drag_state`、拖动按比例更新 offset、松手保留、夹取到 max、拖动不触发内容 `on_click`、远离 thumb 的点击正常 |
| `horizontal_scroll_view_wheel_and_bottom_thumb_drag` | `.horizontal(true)` 内容固有宽 → `scroll_x_max`、`wheel_xy(dx)` 滚动、`wheel` 不影响横向、底部 thumb 拖动、夹取到 max、未开启时 `scroll_x == 0` |
| `alert_layout_focus_trap_enter_esc_and_restore` | alert 居中 / 宽 340、macOS 按钮顺序（Cancel 最左）、打开时焦点进对话框并落默认按钮、Tab / Shift+Tab 循环不逃逸、Enter = 默认按钮、Esc = Cancel、关闭后焦点还原 |
| `alert_blocks_background_and_buttons_click` | 真实点击按钮打开 alert、背景按钮不可点、scrim 点击不关闭不夺焦点、Destructive 按钮点击并还原焦点到打开按钮、Cancel 按钮点击 |
| `popover_sheet_menu_trap_tab_esc_and_restore_focus` | popover / sheet 的 `tab_order` 仅浮层内节点并循环、focus 进入浮层；menu 抢走键盘、Tab 被吞掉不逃逸；Esc 关闭后焦点还原到打开前节点、Tab 顺序恢复全局 |
| `node_dark_resolves_local_material_and_applies_to_overlays` | `resolve_appearance` 明暗 glass / tint / 文字色不同且等于主题解析；`.dark(true)` 子树内节点有效明暗、嵌套 `.dark(false)` 取最近祖先、浮层继承锚点链明暗、全局 dark 下 `.dark(false)` 反转为浅色 |
| `exit_transition_keeps_ghost_unhittable_then_releases_and_takeover` | `.transition` 移除节点成为 ghost、不命中 / 不收点击、透明度衰减、收敛后释放、`settle_animations` 直接落定、退出中重新插入同 key 接管弹簧（不闪回 0）并回到 1.0 |
| `on_drag_reports_phases_with_dp_deltas_and_suppresses_click` | `.on_drag` Start / Move / End 与 dp 位移、拖出元素仍收到、拖动后不触发 `on_click`、未移动 / < 3dp 仍是点击、`.on_double_click`、文本双击选词不冲突 |
| `toasts_visible_limit_is_configurable_and_overflow_queues_fifo` | 默认上限 3、超出 FIFO 排队（不丢弃）、到期后依次滑入、`set_toast_max_visible` 升降行为、`RuntimeOptions::max_visible_toasts`、`settle_animations` 保留可见 toast |

`windows/glass-view/tests/finalizer.rs`（§7.2 收尾批次，新增 5 项）：

| 测试 | 覆盖 |
| --- | --- |
| `search_field_long_text_scrolls_to_keep_caret_and_hit_tests_follow_offset` | `search_field` 长文本：`End` 后 `TextInputState::h_scroll` = 文本宽 − 文本区宽（94dp）；滚动后点击文本区左缘按同一偏移命中到 char 16（不是 0）；输入插入位置与命中一致；再次 `End` 偏移增长 |
| `triple_click_selects_logical_line_in_editor_and_all_in_single_line` | 单行框 3 次同点点击全选、输入替换；`text_editor` 3 次点击选中第 2 逻辑行（`(11, 26)`，不含换行）、输入替换整行；双击仍选词 |
| `stacked_overlays_restore_focus_to_each_layer_then_the_opener` | sheet 内打开 alert：alert 夺焦、Tab 为空；关 alert 焦点回到 sheet 中打开它的按钮；再关 sheet 焦点回到主树 opener；每层 Tab 作用域正确 |
| `action_sheet_bottom_stacked_buttons_focus_trap_enter_esc_and_click` | action sheet 底部居中（宽 360、距底 20）、按钮纵向堆叠全宽 40dp、行距 8 / Cancel 组 14dp 且置底；打开焦点落默认按钮（非 Cancel 首个 Default）、Tab 循环、scrim 吞点击；Enter 激活 + 关闭并还原；点击 Destructive 生效；Esc 触发 Cancel |
| `exit_ghost_follows_layout_reflow_while_siblings_move_up` | 删除中间行：兄弟上移、ghost 停在旧 slot 且不可命中 / 不查询；上方 banner 移除后布局变化，ghost slot 由新布局重算（上移 28dp 跟着让位）；`tick` 收敛后释放 |

`windows/glass-view/tests/uia.rs`（UIA 真实客户端验证，新增 1 项）：

| 测试 | 覆盖 |
| --- | --- |
| `uia_client_reads_root_and_child_fragments` | 独立 UI 线程创建 Win32 窗口并安装 `glass_view::uia` provider；测试线程 `CoCreateInstance(CUIAutomation)` → `ElementFromHandle(hwnd)` → `CurrentName` = 窗口标题、`CurrentControlType` = `Window`(50032)、`CurrentBoundingRectangle` = `GetWindowRect`；子 fragment 经 `IRawElementProviderFragment::Navigate(FirstChild)` 读 `Name="OK Button"` / `ControlType=Button`(50000) / `BoundingRectangle` |

`windows/glass-view/tests/widgets.rs`（声明式控件补齐批次，新增 14 项）：

| 测试 | 覆盖 |
| --- | --- |
| `layout_form_controls_intrinsic_sizes` | 纯布局：picker `max(120, 最宽选项+52)×32`（长选项加宽）、checkbox `(16+9+文字宽)×24`、纵向 radio `(22+4+最宽)×(n*24+(n-1)*6)`、横向 radio 每槽 `max(44, 26+选项宽)×24`、stepper `150×32`（长 `.label` 加宽为 `标签宽+26+78+12`） |
| `layout_data_controls_and_disclosure_intrinsic_sizes` | 纯布局：progress `200×14` / 带标签 `200×32`、ring `size×size`（NaN→44）、gauge `120×104`、bar/area `180×110`、donut `110×110`、sparkline `90×28`；disclosure 折叠仅 30dp 折叠头（宽 `标题宽+48`）、展开为 `30+6+内容高` 且旧内容节点被透明展开不残留空节点 |
| `form_layout_rects_match_intrinsic_sizes` | FormApp 全控件在 VStack（Stretch）中的最终 Rect：Stretch 控件拉满 400dp 内容宽、stepper / ring / gauge / donut / sparkline 保持固有宽，折叠 disclosure 无 `disc-body` 节点 |
| `picker_click_opens_selects_closes_and_esc_swallows` | 点击触发器 → `picker_menu_open`、`picker_menu_rect` = `GlassPicker::menu_frame` 几何（宽 `max(触发宽,164)`、高 `n*32+12`、选中行居中）、`picker_menu_rows` 3 行；hover + 点第 3 行 → `pick=2` 并关闭；重开时选中行对齐触发器中心（base.y=-60 / 第 3 行回到触发器位置）；弹层外 `hit_test=None`、点 radio 位置被吞掉（radio / 外部按钮不变、焦点清空）；Esc 关闭不改值；关闭后外部按钮恢复可点 |
| `picker_keyboard_arrows_enter_space_and_tab` | 点击触发器聚焦并打开；↓↓↑ 光标（0→1→2→1）、Tab 被吞掉、Enter 选中光标行（1）并关闭；Esc 关闭且焦点留在触发器；关闭态 Space 重新打开、打开态 Space 选中当前项并关闭 |
| `checkbox_click_whole_row_and_space_toggle_binding` | 点击 label 区 / 拉满行最右缘均切换（整行可点）、点击即聚焦；Space / Enter 切换绑定 |
| `radio_group_click_selects_option_and_hover_tracks_pointer` | 点击各行（含拉满行最右缘）写 `binding`；指针经过选项 hover 不改变值；行间隙点击不改值 |
| `stepper_plus_minus_clamps_to_range_and_ignores_value_area` | `+` 9→10、最大值再点仍 10（clamp）、`-` 回 9；左侧数值区点击不改值；下界 0 再 `-` 仍 0、`+` → 1 |
| `disabled_controls_ignore_clicks_and_open_picker_closes_when_disabled` | `.enabled(false)` 时 picker / checkbox / radio / stepper 全部 `hit_test=None`、点击不改绑定；重新启用即恢复；**打开的 picker 弹层在触发器被禁用后于下一次同步自动关闭** |
| `disclosure_click_space_transition_and_collapse` | 点击折叠头展开：折叠头聚焦、`disc-body` 入场首帧 opacity<0.05 且 y 下移 10dp、容器高 30→49；`settle_animations` 后落位 y=866 / opacity=1；再点收起：`disc-body` 移除且成为 ghost、容器回 30，settle 后 ghost 释放；聚焦态 Space 往返切换 |
| `progress_animation_springs_only_with_animation_modifier_and_settles` | 干净帧 `tick` 返回 false；改值后 `.animation(..)` 的 progress 与 ring 持续请求帧直至弹簧收敛（<400 帧）、无 `.animation` 的 progress 不产生额外帧；布局不受数值影响；`settle_animations` 立即落定 |
| `degenerate_progress_gauge_and_chart_data_do_not_panic_and_keep_sizes` | progress NaN / >1 / <0、ring size 0→8 / NaN→44、gauge inf、bar 空 / 全零 / 负+NaN、area 单值 / 空 / 全负、donut 空 / 全零 / 负+NaN、sparkline 单值 / 空 / NaN+inf：全部有有限正尺寸、固有尺寸不变、`sync / settle / tick` 不 panic |
| `explicit_width_height_frame_and_keys_override_intrinsic_sizes` | `.width/.height/.frame` 覆盖 picker / ring / gauge / chart / spark 固有尺寸；`.label` 的 gauge 与横向 radio；`.fg` 图表色；`.key` 的 `id_of_key / rect_of_key` |
| `horizontal_radio_group_hit_tests_equal_slots` | `.horizontal(true)` + `.width(120)`：两个 60dp 等宽槽分别命中 0 / 1，行外点击不改值 |

`glass-ui` 单元（新增）：`input::session_tests::h_scroll_keeps_caret_visible_and_never_overscrolls`（`h_scroll_to_keep_caret`：文本放得下为 0、末尾光标贴右缘内 2dp、不超过 `text_w - box_w`、左移回滚、保持当前偏移、NaN / 退化夹取）、`input::session_tests::preedit_selection_maps_past_inserted_composition`（`map_selection_over_preedit`：插入点后右移 preedit 宽、点前不变、反向范围升序、越界夹到显示长度、光标在末尾时全选不含 preedit）。

`glass-ui` 单元：`input::session_tests::word_range_splits_cjk_and_latin_runs_with_connectors`（`中文abc`、`a-b` / `don't-stop` /
`it’s` 连接符归属、首尾连接符 / 标点单字符、越界夹取、空串）。

单元测试（`#\[cfg(test)\]`）：`editor::tests::*`（4 项：段落 / 软折行几何、实测前缀光标、跨行 / 换行选区矩形、
点位 → 行 / 列字符索引）、`layout::menu_tests::*`（2 项：纯文字菜单紧凑列、丰富菜单图标 / 快捷键 / 分隔线行几何）。

`windows/glass-win/src/engine.rs` 的 `clip_tests`（当前 **5 项**，纯函数）：`clip_intersect` 空交集保持「裁剪为空」、
`clip_to_scissor` 的 DPI 换算 / 向外取整 / 后缓冲夹紧、`clip_to_d2d` 的 dp 夹紧与零面积退化，以及瘦身阶段新增的
`blur_pyramid_scissor_honors_clip_and_restore_keeps_it`（模糊金字塔 region ∩ clip 与 `apply_rasterizer_for_target` 复原）
与 `blur_pyramid_composites_reuse_the_resident_scissor_rasterizer`（不再每次调用 `CreateRasterizerState`）。
`glass-win` 另有 `shaders::shared_hlsl_tests` 与 `smooth_liquid::gpu::glass_ps_tests`（各 1 项，断言去重后共享 HLSL 与
组装出的 fragment shader 与去重前逐字节一致，FNV-1a）。

实测（本轮结束，2026-12-31 瘦身后）：`cargo test --workspace --no-fail-fast` → **220 passed / 7 ignored / 0 failed**
（上一轮 216 passed / 7 ignored；瘦身阶段新增 `glass-win` scissor 回归 +2、HLSL 字节一致性 +2＝新增 4 项）。`glass-view` 单 crate：
8 单元 + 22 declarative + 5 finalizer + 17 interaction + 14 limits + 8 polish + 1 uia = 75 项全绿；`glass-ui` 110 项 + 集成 1 + doctest 1；
`glass-core` 21；`glass-win` 12 项 + 1 GPU ignored；7 ignored = 6 个文档示例（glass-ui 4、glass-view 2）+ 1 个 GPU 探针。
既有 `text_editor` 测试中两处按新语义更新期望：单击现在会移动光标（`interaction.rs` 编辑器聚焦点击改点在文本末尾之后，
保持原「末尾继续输入」意图）；双击 CJK 改为单字成词（`polish.rs`：`结` → `(19,20)`、`abc` → `(15,18)`）。
既有 208 项全部保持通过（`--click` 连点引入的连击计数未改变既有测试预期）。

> 2026-12-31 晚更新：`glass-starter` 改写为 `glass-view` 声明式模板并新增 5 个纯逻辑单元测试（`model::tests::*`）→
> `cargo test --workspace --no-fail-fast` = **226 passed / 7 ignored / 0 failed**（基线 221 + 5）；starter 的页面与 CLI 见 §11。
>
> 2026-12-31 深夜（标准窗口外壳批次）：新增 `glass-view/src/shell.rs` 5 个单测 + `glass-view/tests/shell.rs` 14 个集成测试
> （`src/shell.rs` 纯几何 / `sidebar_layout` 映射 / badge 位置；`tests/shell.rs`：外壳布局、折叠宽度弹簧收敛到 0、
> 切换胶囊 / Ctrl+B 往返、导航行点击切页与胶囊弹簧、跨行松手不触发、侧栏滚轮溢出滚动、交通灯 `WindowAction` 日志、
> chrome 命中先于标题栏拖拽、detail 事件仍生效、视口 resize 重排、`Cx::sidebar_collapsed` 重跑 body + `ActionCx::toggle_sidebar`）。
> `glass-view` 单 crate：13 单元 + 22 declarative + 5 finalizer + 17 interaction + 14 limits + 8 polish + 14 shell + 1 uia = **94 项**；
> 全工作区 `cargo test --workspace --no-fail-fast` = **264 passed / 7 ignored / 0 failed**（2026-12-31 `glass-demo` 声明式重做后实测：含 `glass-demo` 新增 5 个 `data::tests` 单测；另见 §12）。
>
> 2026-12-31 深夜（声明式控件补齐 / SwiftUI 27 对齐批次）：新增 `glass-view/tests/widgets.rs` 14 项（picker /
> checkbox / radio_group / stepper / progress / progress_ring / gauge / bar_chart / area_chart / donut_chart /
> sparkline / disclosure 的布局尺寸、命中、绑定、键盘、禁用、动画与退化数据）。`glass-view` 单 crate：13 单元 +
> 22 declarative + 5 finalizer + 17 interaction + 14 limits + 8 polish + 1 render_borrows + 14 shell + 1 uia +
> 14 widgets = **109 项**；全工作区 `cargo test --workspace --no-fail-fast` = **259 passed / 7 ignored / 0 failed**
> （基线 245 + 14，既有 245 项零退步）。

---

## 10. Demo 说明（`windows/glass-view-demo`）

主示例 `glass-view-demo`（`src/main.rs`，461 行）—— **标准窗口外壳**：`window_shell(SidebarSpec, detail)`：

- **左侧停靠侧栏**（`window_shell` 的 `SidebarSpec`，贴左缘通栏全高、高浓度玻璃 `GlassSurfaceRole::Sidebar`）：
  顶部 52dp titlebar 区是 macOS 27 交通灯（红 / 黄 / 绿，`TrafficLights`）+ 侧栏切换胶囊（`SidebarToggleCapsule`，点击或 `Ctrl+B` 折叠 / 展开，宽度弹簧）；品牌标题 `任务` + 分组标题 `导航` + 三个导航项（全部任务〔计数 badge=总数〕/ 进行中〔未完成数〕/ 已完成〔完成数〕，选中项带弹簧胶囊、hover 底、`on_select` 写入 `filter` / `only_open`）；**默认不声明 footer**，侧栏底部是连续的侧栏玻璃（无分隔线、无色带、无文案）。
- **右侧 detail**：顶部 52dp 标题栏（`任务 · state → Element …` + `完成数/总数`，侧栏折叠时标题自动右移让开窗口左上角的 chrome）+ 控制卡片（**可编辑搜索框**、`Toggle` 仅显示未完成、带标签 `Slider` 新任务优先级、`Segmented` 过滤、**文本输入 + 图标按钮添加**、`ForEach` 任务行（Toggle + 标题 + 图标按钮删除）放进 `scroll_view(list.key("task-list")).key("task-list-scroll").flex(1.0)`（超出视口裁剪 + 右侧 overlay thumb，滚轮 / 拖 thumb）、空状态条件视图、底部两个按钮 全部完成 / 清除已完成）+ 右列 `card` 概览（数字随状态更新）、**悬停弹簧卡片**（`on_hover` + opacity/scale + `SpringSpec::snappy`）、输入提示卡片（条件视图显示草稿文本，另有两个图标按钮）。
- `--preset active`（`filter=1`、`only_open=true`、草稿预填、任务 2 已完成、优先级 0.78 → 侧栏选中「进行中」）、`--preset hover`；`--click x,y` 通过真实事件管线合成点击（点侧栏行切换筛选与胶囊，点切换胶囊折叠侧栏）。
- 旧版在侧栏里用 `glass_panel(..).role(Sidebar)` 凑的"悬浮圆角玻璃侧栏"已移除：**窗口骨架用 `window_shell`，悬浮浮层用 `glass_panel(..)`，内容卡片用纯色 `card(..)`**。`glass-view-default.png` / `glass-view-active-dark.png` 不再入库，验证时 `--shot` 到系统 Temp 即可（例如 `--preset active --dark --shot %TEMP%\demo-active-dark.png`）。

附加示例（同包 `src/bin/`，`cargo run -p glass-view-demo --bin <名字>`）：

- **`glass-view-shapes`**（`src/bin/glass-view-shapes.rs`）：`rectangle()` 选中行 / 圆点 / scrim / 色块 + 描边、
  `divider()`、`badge()` 与 `.badge(..)` / `.badge_dot()` 叠加、`.background(color, radius)`、`scroll_view`
  裁剪（24 行列表 + 8 行玻璃按钮 / Toggle 在视口底边被裁掉，右侧可见滚动条 thumb）。
  `--shot ..\glass-view-shapes.png` / `--dark --shot ..\glass-view-shapes-dark.png`。
- **`glass-view-overlays`**（`src/bin/glass-view-overlays.rs`）：`.menu`（排序菜单，选中 ✓）、`.popover`（筛选面板）、
  `.sheet`（撰写模态：scrim + 居中面板 + 自动聚焦 + `text_editor`）、`.tooltip`（悬停 500ms）、`Cx::toast`（`--key T`）、
  `Cx::set_dark`（`--key D`）、`.focused(true)`、多行 `text_editor`、带 trailing 图标的按钮（`排序：最新优先 ▾`）、
  新图标（`Mail / Send / Reply / ReplyAll / Forward / Archive / Paperclip / MailUnread / Pencil`）。
  `--preset editor|menu|popover|sheet`。
- **`glass-view-polish`**（`src/bin/glass-view-polish.rs`，P2 打磨）：`--preset toast`（三个 `on_click_cx` 按钮分别弹
  Success + 撤销 / Warning + 重试 / Info 的 `toast_with`，可叠 3 条）、`--preset menu`（图标 + 快捷键 + ✓ 选中 +
  分隔线 + `Del` 禁用项，宽度自适应）、`--preset editor`（含 CJK / Latin 混排的多行 `text_editor`，`Ctrl+A` 看跨行
  选区高亮与精确光标）。截图：`glass-view-toast-kinds.png`、`glass-view-menu-rich.png`、`glass-view-editor-selection.png`。

- **`glass-view-limits`**（`src/bin/glass-view-limits.rs`，§7 限制清单批次）：`--preset text`（单行框精确落点 / 拖选 / 双击选词 +
  `text_editor` 拖选；直接以 **DirectWrite 真实度量**验证与渲染一致的落点）、`--preset alert`（`.alert` 模态对话框）、
  `--preset actionsheet`（`.action_sheet` 底部操作表：收藏 / 分享 / 删除（红）/ 取消置底）、
  `--preset search`（`search_field` 长文本横向滚动：点击后按 `End` 光标到末尾、文本左移、光标贴右缘）、
  `--preset scroll`（横向 `scroll_view.horizontal(true)` + 纵向 thumb 拖拽）、`--preset dark`（浅色窗口内 `.dark(true)`
  深色玻璃卡片 + 嵌套 `.dark(false)`）、`--preset toast`（一次 5 条只显示 3 条，其余排队）。截图：`glass-view-limits-caret.png`、
  `glass-view-limits-drag.png`、`glass-view-limits-selection.png`、`glass-view-limits-alert.png`、`glass-view-search-scroll.png`、
  `glass-view-action-sheet.png`、`glass-view-triple-click.png`、`glass-view-limits-scroll.png`、`glass-view-limits-dark.png`、
  `glass-view-limits-toast.png`（三击选行：`--preset text --click 78,223 --click 78,223 --click 78,223`）。
- **`glass-view-widgets`**（`src/bin/glass-view-widgets.rs`，声明式控件补齐批次）：一页展示全部新控件——
  左列 `picker`（地图样式，点击触发器展开运行时弹层）/ `checkbox`（含一个 `.enabled(false)` 离线项，蒙层弱化）/
  `radio_group`（路线偏好）/ 两个 `stepper`（带 `.label("缩放")` 的整数步进 + 0.5 步进，展示 `"缩放 12"` / `2.5`）/
  `disclosure("高级设置")`（展开态内含 checkbox + picker）；右列 `progress`（带标签 + `.animation` 弹簧）/
  `progress_ring(0.68, 52)` / 两个 `gauge`（电量 72% / 流量 36%）/ `bar_chart` / `area_chart`(.fg 绿) /
  `donut_chart` / 两条 `sparkline`（`.fg` 蓝 / 琥珀）。`--preset alt`：卫星地图、路线避开收费、缩放 20（`+` 边界置灰）、
  高级设置折叠、进度 / 仪表换值。截图：`glass-view-widgets.png`（浅色）、`glass-view-widgets-dark.png`、
  `glass-view-widgets-alt.png`、`glass-view-widgets-picker.png`（`--click 120,200` 打开地图样式弹层：选中行 ✓ 对齐触发器）。

截图命令（在 `windows/` 下）：

```powershell
cargo run -p glass-view-demo --bin glass-view-demo -- --shot ..\glass-view-default.png
cargo run -p glass-view-demo --bin glass-view-demo -- --preset active --dark --shot ..\glass-view-active-dark.png
cargo run -p glass-view-demo --bin glass-view-demo -- --click 201,26 --shot ..\glass-view-demo-collapsed.png
cargo run -p glass-view-demo --bin glass-view-limits -- --preset text --click 84,159 --type X --shot ..\glass-view-limits-caret.png
cargo run -p glass-view-demo --bin glass-view-limits -- --preset text --drag 80,229,360,292 --shot ..\glass-view-limits-drag.png
cargo run -p glass-view-demo --bin glass-view-limits -- --preset text --drag 80,229,360,292 --click 88,386 --shot ..\glass-view-limits-selection.png
cargo run -p glass-view-demo --bin glass-view-limits -- --preset alert --shot ..\glass-view-limits-alert.png
cargo run -p glass-view-demo --bin glass-view-limits -- --preset scroll --drag 58,187,230,187 --drag 303,233,303,288 --shot ..\glass-view-limits-scroll.png
cargo run -p glass-view-demo --bin glass-view-limits -- --preset dark --shot ..\glass-view-limits-dark.png
cargo run -p glass-view-demo --bin glass-view-limits -- --preset toast --click 130,150 --shot ..\glass-view-limits-toast.png
cargo run -p glass-view-demo --bin glass-view-limits -- --preset search --click 220,136 --key End --shot ..\glass-view-search-scroll.png
cargo run -p glass-view-demo --bin glass-view-limits -- --preset actionsheet --shot ..\glass-view-action-sheet.png
cargo run -p glass-view-demo --bin glass-view-limits -- --preset text --click 78,223 --click 78,223 --click 78,223 --shot ..\glass-view-triple-click.png
cargo run -p glass-view-demo --bin glass-view-demo -- --preset active --dark --click 201,26 --shot ..\glass-view-active-dark.png
cargo run -p glass-view-demo --bin glass-view-shapes -- --shot ..\glass-view-shapes.png
cargo run -p glass-view-demo --bin glass-view-shapes -- --dark --shot ..\glass-view-shapes-dark.png
cargo run -p glass-view-demo --bin glass-view-overlays -- --preset editor --shot ..\glass-view-controls.png
cargo run -p glass-view-demo --bin glass-view-overlays -- --preset menu --shot ..\glass-view-menu.png
cargo run -p glass-view-demo --bin glass-view-overlays -- --preset popover --shot ..\glass-view-popover.png
cargo run -p glass-view-demo --bin glass-view-overlays -- --preset sheet --shot ..\glass-view-sheet.png
cargo run -p glass-view-demo --bin glass-view-overlays -- --preset editor --key T --shot ..\glass-view-toast.png
cargo run -p glass-view-demo --bin glass-view-overlays -- --preset editor --click 893,46 --shot ..\glass-view-tooltip.png
cargo test -p glass-view --test uia -- --nocapture
cargo run -p glass-view-demo --bin glass-view-overlays -- --preset editor --key D --shot ..\glass-view-controls-dark.png
cargo run -p glass-view-demo --bin glass-view-polish -- --preset toast --click 90,143 --click 184,143 --click 272,143 --shot ..\glass-view-toast-kinds.png
cargo run -p glass-view-demo --bin glass-view-polish -- --preset menu --shot ..\glass-view-menu-rich.png
cargo run -p glass-view-demo --bin glass-view-polish -- --preset editor --click 300,220 --key Ctrl+A --shot ..\glass-view-editor-selection.png
cargo run -p glass-view-demo --bin glass-view-widgets -- --shot %TEMP%\glass-view-widgets.png
cargo run -p glass-view-demo --bin glass-view-widgets -- --dark --shot %TEMP%\glass-view-widgets-dark.png
cargo run -p glass-view-demo --bin glass-view-widgets -- --preset alt --shot %TEMP%\glass-view-widgets-alt.png
cargo run -p glass-view-demo --bin glass-view-widgets -- --click 120,200 --shot %TEMP%\glass-view-widgets-picker.png
```

---

## 11. 官方 Starter（`windows/glass-starter`）

`windows/glass-starter` 是官方 `glass-view` 声明式应用模板（**新应用从这里开始**）：`Cargo.toml` 只有 `glass-view = { path = "../glass-view" }`，`src` 里没有 `glass_ui` / `glass_win` / `windows::` 引用，`main.rs` 一行式启动 + `glass_view::host` 提供完整宿主（无边框 DComp 窗口、DWM 圆角、拖拽 / 缩放、DPI、消息循环、IME、UIA、`--shot` 脚本回放）。**骨架 = 标准窗口外壳**：`App::body` 返回 `window_shell(pages::sidebar_spec(self), detail)` —— 左侧**贴窗口左缘、通栏全高的高浓度玻璃侧栏**（顶部 52dp：三色交通灯 + 侧栏切换胶囊；品牌标题 `GlassUI` + 分组标题 `导航` + 任务清单〔未完成计数 badge〕/ 偏好 / 空白模板；**默认不声明 footer**（底部保持连续的侧栏玻璃；需要底部固定提示时自己加 `.footer(title, subtitle)`））；右侧 `detail` = 三页之一（每页顶部 52dp 标题栏，侧栏折叠时自动让开窗口左上角的 chrome）。

| 文件 | 行数 | 职责 |
| --- | ---: | --- |
| `src/main.rs` | 24 | 一行 `glass_view::host::launch::<app::StarterApp>(AppOptions { title: "GlassUI Starter", 1080×720 dp, min 900×600, .. })` |
| `src/app.rs` | 114 | `StarterApp` 的 `State` 字段（`cx.use_state` + `model::parse_startup(cx.args())`）、`App::body`（`flash → cx.toast`、`theme → cx.set_dark`、detail 页面分发 → `window_shell(pages::sidebar_spec(self), detail)` → `with_dialogs`）、`App::on_key`（`Ctrl+N` 打开新建任务 Sheet） |
| `src/pages.rs` | 447 | `tasks_page` / `prefs_page` / `blank_page`（detail 三页，各自带 52dp 标题栏 + `chrome_inset`）、`sidebar_spec`（`SidebarSpec`：品牌标题 + 3 个 `SidebarItem` + `active`，默认无 footer）、`with_dialogs`（`.sheet` + `.alert`） |
| `src/model.rs` | 227 | 纯逻辑 `Task` / `seed_tasks` / `add_task` / `set_done` / `remove_task` / `clear_done` / `stats` / `visible` / `priority_of` / `parse_page` / `parse_startup` + 5 个 `#[cfg(test)]` 单元测试 |

合计 `src` 812 行（含约 90 行测试）。`pages.rs` 里**没有** `glass_panel(role: Sidebar)` / 悬浮圆角侧栏 / 手算 `Rect`：窗口骨架只有一行 `window_shell(..)`，detail 里的卡片与 Sheet / Alert 才是 `panel` / `card`。

**三个页面（detail）**

- **任务清单页**（`--page 0`，默认）：52dp 标题栏「任务清单」+「新建任务」（`.sheet`）+「清除已完成」（`.alert`，无已完成项时 `.enabled(false)`）；统计行 + `segmented` 过滤；快速添加 `text_field` + `+` `icon_button`（`.on_submit_cx` / `.on_click_cx` → `cx.request_focus("quick-add")` + `cx.toast`，空标题 toast 提示）；「高级选项」折叠行（`optional(details_open.then(..))`：每周目标 `slider_range` + 达成率 + `重置示例数据` `.on_click_cx`）；`for_each` 带 key 的任务行（`toggle(Binding::new(..))` 完成态 + 标题〔完成项变灰〕+ 优先级 `badge` + 删除 `icon_button(Close)`）放进 `scroll_view(...).flex(1.0)`（默认高度约 9 条起出现 overlay thumb，可滚轮 / 拖 thumb），空状态用 `if_else`。
- **偏好页**（`--page 1`）：`text_field` 改应用标题（侧栏品牌标题即时生效）；`segmented` 主题 浅色 / 深色 / 跟随系统（`body` 里读 `theme` → `cx.set_dark`，跟随系统 = 启动时的 `cx.dark()`）；`slider_range` 圆角 0–20 dp（卡片 `.radius` 与任务行 `.background(surface, radius)` 实时变化）；`toggle` 显示已完成（隐藏已完成项，统计仍计入）；`toggle` 紧凑模式（行高 46→36、内边距 11→6、行距 8→4）。
- **空白模板页**（`--blank` / `--page blank`）：detail 区域一块 `rectangle().fill()` 纯色画布 + 两个 `.frame().radius(h/2)` 圆形装饰 + 居中 `glass_panel(...)`（图标 + 标题 + 说明 + 两个按钮 `.on_click_cx(|cx| cx.toast(..))`）；约 30 行，「画布 + 浮层」类应用（地图 / 看板 / 画板）的起点（窗口骨架仍是左侧停靠侧栏）。

**交互（全部由运行时拥有）**：点侧栏导航行 → 选中胶囊弹簧滑到该行 + 切页；点侧栏切换胶囊或 `Ctrl+B` → 侧栏宽度弹簧折叠 / 展开（`detail` 随之左移 / 右移，折叠时标题栏加 124dp 前导缩进让开窗口左上角的交通灯 + 切换胶囊）；点交通灯红 / 黄 / 绿 → `WindowAction::{Close, Minimize, Maximize}`（交互宿主执行，`--shot` 只记录不关窗）；指针在停靠侧栏内滚轮 → 侧栏导航滚动（行数溢出时）。

**浮层**：`.sheet` 新建任务（标题 `text_field.focused(true)` + 优先级 `slider_range` + 取消 / 添加；**空标题禁用「添加」**）；`.alert` 清除已完成（`AlertButton::destructive("清除")` + `AlertButton::cancel("取消")`，清完 `toast`）。两个浮层都挂在 `window_shell` 根节点上（`with_dialogs`）——Esc 关闭、Tab 限定在浮层内、关闭后焦点还原到打开前节点。

**CLI**

- 应用级（`cx.args()`）：`--page 0|1|blank`、`--blank`（等价 `--page blank`，优先）、`--sheet`、`--details`、`--confirm`。
- 宿主级（`glass_view::host`，见 §1 / §3.7）：`--shot <png>`、`--dark`、`--size WxH`、`--click`、`--dblclick`、`--drag`、`--type`、`--key`、`--wheel`。

```powershell
cd windows
cargo run -p glass-starter                                   # 交互运行
cargo run -p glass-starter -- --page 0 --shot ..\starter.png
cargo run -p glass-starter -- --page 1 --shot ..\starter-prefs.png
cargo run -p glass-starter -- --blank --shot ..\starter-blank.png
cargo run -p glass-starter -- --page 0 --sheet --shot ..\starter-sheet.png
cargo run -p glass-starter -- --page 0 --confirm --shot ..\starter-confirm.png
cargo run -p glass-starter -- --page 0 --details --shot ..\starter-details.png
cargo run -p glass-starter -- --page 0 --dark --shot ..\starter-dark.png
cargo run -p glass-starter -- --page 0 --click 201,26 --shot ..\starter-collapsed.png          # 点切换胶囊 → 侧栏折叠（detail 左移）
cargo run -p glass-starter -- --click 116,166 --shot ..\starter-nav-prefs.png                 # 点侧栏「偏好」行 → 切页（与 --page 1 截图 md5 相同）
cargo run -p glass-starter -- --page 0 --key Ctrl+B --shot ..\starter-ctrlb.png               # Ctrl+B 折叠（与 --click 201,26 md5 相同）
cargo run -p glass-starter -- --page 0 --click 23,26 --click 46,26 --click 69,26 --shot ..\starter-traffic.png  # 点三色交通灯：只记录 WindowAction，不关窗
```

`preview.png` = `--page 0` 截图（1350×900 RGB / ≈152 KB，1080×720 dp 布局，本机 175% 缩放下 `--shot` 原始 1890×1260 再 Lanczos 缩到 1350×900；纯色窗口背景，模板不声明 `App::backdrop`；侧栏默认无 footer，底部连续）；`--page 0 --details` 展开高级选项、`--page 0 --dark` 深色、`--page 0 --click 201,26` 为侧栏折叠态（`--click 201,26` 是展开态切换胶囊中心，`107,26` 是折叠态胶囊中心，`116,166` 是「偏好」导航行中心；dp 坐标 = 截图像素 ÷ 系统缩放（本机 175% → ÷1.75））。`cargo test -p glass-starter` = 5 passed；`cargo test --workspace --no-fail-fast` = **245 passed / 7 ignored / 0 failed**（新增 `glass-view` `tests/shell.rs` 14 个 + `src/shell.rs` 5 个单测，其余目标与上轮一致）。更多写法说明见 `windows/glass-starter/README.md`。

---

## 12. 完整展示应用（`windows/glass-demo`）

三个声明式示例的分工（2026-12-31 起）：

| 目录 | 定位 | 入口 |
| --- | --- | --- |
| `windows/glass-demo` | **完整声明式 showcase**：纯 `glass-view` 的多页面展示应用（标准窗口外壳 + 四页 + 跨页联动 + 浮层与反馈），也是「一个真实应用怎么组织 State / 页面 / 数据 / 测试」的参考实现 | `cargo run -p glass-demo` |
| `windows/glass-starter` | **起步模板**：新应用从这里的任务清单 / 偏好 / 空白模板三页骨架开始改 | `cargo run -p glass-starter` |
| `windows/glass-view-demo` | **控件单点示例 bins**：`glass-view-demo` 主示例 + `glass-view-widgets` / `glass-view-overlays` / `glass-view-shapes` / `glass-view-polish` / `glass-view-limits` 每个 bin 只聚焦一类控件或修饰符（见 §10） | `cargo run -p glass-view-demo --bin <名字>` |

`glass-demo` 的 `Cargo.toml` 只有 `glass-view = { path = "../glass-view" }`；旧立即模式 `glass-demo`（`src/main.rs` 2 751 行 + `src/app.rs` 2 244 行 + `src/scene.rs` 4 179 行，0 测试）已整体删除。新 `src` 共 2 467 行（含教学注释与 5 个 `#[cfg(test)]` 单测），`src/` 中 `glass_ui` / `glass_win` / `windows::` / `Rect::new` / `hit_test` / `pointer_down` / `begin_d2d` / `d2d_session` / `GlassContext` 出现次数为 0。

| 文件 | 行数 | 职责 |
| --- | ---: | --- |
| `src/main.rs` | 19 | `glass_view::host::launch::<app::DemoApp>(AppOptions { title: "GlassUI Demo", 1280×820 dp, min 1040×680, .. })` |
| `src/app.rs` | 330 | `DemoApp` 的 `State` 集合、`App::new`（`data::parse_startup(cx.args())`）、`App::body`（`flash → cx.toast_with`、`theme → cx.set_dark`、`window_shell(pages::sidebar_spec(self), pages::page(self, cx))` → `pages::with_overlays`）、`App::backdrop`（委托 `pages::backdrop`：仅「材质与光学」页声明彩色舞台，其余页 `None` → 纯色）、`App::on_key`（`Ctrl+1..4` 切页）、`brand()` / `dark_binding()` / `reset_action()` |
| `src/data.rs` | 534 | 纯逻辑：`Page` / `OverlayPreset` / `Startup` 与 CLI 解析、`validate_invite`、`Activity` 种子与增删、33 条组件索引与 `filter_entries` / `group_visible`、图表数据（`scaled` / `bar_data` / `area_data` / `donut_data` / `spark_data`）、`palette` / `done_ratio` / `percent`、`demo_rows`；5 个 `#[cfg(test)]` 单测 |
| `src/pages/mod.rs` | 304 | 主题色与 `muted` / `surface` / `inset` / `tone_color`、`titlebar`（`top_bar`，标题居中） / `page_scroll` / `page_header` / `section_panel` / `labeled_row` 共享助手、`page` 分发、`backdrop` 分发（仅材质页 → `materials::materials_backdrop`）、`sidebar_spec`（4 个 `SidebarItem` + `.active(i)`，默认无 footer）、`with_overlays`（根节点 `.sheet` / `.alert` / `.action_sheet`） |
| `src/pages/overview.rs` | 284 | 概览页：4 张纯色 `card` 统计卡（`sparkline` / `progress`）、`disclosure`、`bar_chart` + `area_chart` 图表卡、快捷操作（三种按钮样式 + `icon_button`，`ActionCx::toast_with`）、`scroll_view` 里的 keyed 活动列表（hover 高亮 / 删除 / 空状态）；统计卡数字由其它页面 State 派生（组件演示次数、材质 tint、圆角） |
| `src/pages/components.rs` | 616 | 组件库页：`search_field` 实时过滤组件索引（keyed `for_each` + 空结果提示）并按分组隐藏 / 显示 6 个分节——01 按钮 / 02 选择 / 03 输入 / 04 进度与图表 / 05 其它 / 06 浮层与反馈（Sheet 校验表单、Alert、ActionSheet、Popover、Menu、Tooltip、三种 Toast + action） |
| `src/pages/materials.rs` | 232 | 材质与光学页：`materials_backdrop(dark, vw, vh)`（**窗口背景舞台**：全视口 `zstack` + 4 块按视口比例摆放的大圆角色块，明暗两套透明度，由 `DemoApp::backdrop` 仅在材质页返回）；页内彩色舞台（`rectangle().fill()` + 暖 / 冷圆角色块 + `.clip(true)`）上 8 种 `GlassSurfaceRole` 的 `panel`；tint `slider`（实时 `.tint(..)`）与深色外观 `toggle`（`cx.set_dark`）；节点级 `.dark(true)` 岛（含嵌套 `.dark(false)`）；blur / tint / rim 观察点 |
| `src/pages/settings.rs` | 164 | 设置页：应用标题 `text_field`（侧栏品牌实时变化）、外观 `segmented`、圆角 `slider_range`（预览卡 / 概览统计卡同步）、紧凑列表 / 显示副标题 `toggle`（影响概览与组件库行高 / 副标题）、「恢复默认」、实时预览卡片与 About |

**窗口背景（2026-12-31 修正）**：运行时不再硬编码彩色光斑；`glass-demo` 的四页里**只有「材质与光学」页**通过 `DemoApp::backdrop` 声明彩色舞台（`pages::materials::materials_backdrop`：`zstack` + 4 个 `rectangle().frame(视口比例).radius(..).fg(..).offset(..)` 蓝 / 紫 / 橙 / 青色块，明暗两套 alpha，供 8 个角色面板折射），其余三页（概览 / 组件库 / 设置）`backdrop()` 返回 `None` → page 层纯色 `theme.window_bg(dark)`（浅色 `#F3F3F7` / 深色 `#111114`，主内容照常用 `panel` / `surface()` 表面，出图目检对比度正常，无需额外底板）。切页时 `page` State 变化 → 重建 → `backdrop` 随之切换：`--page overview --click 100,208`（点侧栏「材质与光学」）与 `--page materials` 截图 md5 相同（彩色舞台），`--page materials --click 100,246`（点「设置」）与 `--page settings` md5 相同（纯色）。

**四个页面（detail，全部带 52dp 标题栏 + `page_scroll`）**

- **概览**（`--page overview` / `0` / `Ctrl+1`）：页头大标题 + 副标题（受「显示副标题」控制）；顶部 4 张统计卡——最近活动（条数 + `sparkline`，删行后实时变化）、组件演示（`demos_done / 12` + `progress`，组件库页「记录一次演示」+1）、材质浓度（`sample_tint` 百分比 + `progress`，材质页滑块联动）、卡片圆角（`radius` dp + `progress`，设置页滑块联动且统计卡自身圆角同步）；`disclosure` 折叠说明；图表卡（`bar_chart` + `area_chart`，热度系数随活动条数变化）；快捷操作面板（Prominent / Glass / Bordered 按钮、`icon_button` 的 `prominent / radius / icon_size`，均 `ActionCx::toast_with(Success/Info)`）；`scroll_view` 里 5 条活动的 keyed `for_each` 列表（行 hover 高亮、`icon_button(Close)` 删除、`if_else` 空状态 + 恢复示例）。
- **组件库**（`--page components` / `1` / `Ctrl+2`）：顶部索引面板 = `search_field`（绑定 `comp_query`）+ `N / 33 条` 计数 + keyed `for_each` 结果列表（96dp `scroll_view`，无结果显示提示）；查询为空显示全部 6 个分节，否则只保留命中条目的分组，全部不命中时显示「没有找到匹配的组件」空状态卡片 + 「清空搜索」。左列 01 按钮（三种 `GlassButtonStyle`、leading / trailing 图标、禁用按钮、计数器 State `-1 / +1 / 清零`、5 种 `icon_button`）、02 选择（`toggle`、带 `.label` 的 `slider`「演示强度」与 `slider_range` 0–100、`segmented` 每日/每周/每月、`picker` 配色、`checkbox`（含 `.enabled(false)`）、`radio_group.horizontal(true)`、`stepper` 0..=20 步长 1、`disclosure` 高级选项内含 checkbox + picker）、03 输入（`text_field` + 实时问候预览、`secure_field`、独立 `search_field`、`text_editor` `.min_height(84).max_height(132)` + 字数 / 行数）；右列 04 进度与图表（`progress` + `.animation`、`progress_ring`、`gauge`、`bar_chart`、`area_chart`、`donut_chart`、`sparkline`，全部由「演示强度」×「范围」×「配色」实时计算；「每月」柱状图含负值演示有符号柱）、05 其它（`badge` 元素与 `.badge(..)` / `.badge_dot()` 叠加、`divider`、`rectangle` 色板 / 圆点 / 描边 / HStack + flex 自绘进度条、14 行 keyed 长列表在 `scroll_view` 里）、06 浮层与反馈（按钮触发 `.sheet` 邀请表单〔名称 + 邮箱实时校验，确认后向概览活动列表顶部插入一条「已邀请 …」并 toast〕、`.alert` 删除确认〔Destructive + Cancel〕、`.action_sheet` 分享操作表、`.popover` 筛选气泡（内含 checkbox）、`.menu`〔图标 + 快捷键 + 选中 ✓ + 分隔线 + 禁用项〕、`.tooltip`、默认 Info Toast、Success + 「撤销」action Toast、Warning Toast）。
- **材质与光学**（`--page materials` / `2` / `Ctrl+3`）：舞台（`zstack` 高度 212dp、`.clip(true)`）= `rectangle().fill()` 圆角底板 + 5 个暖 / 冷色圆角色块（`rectangle().frame(w,w).radius(w/2).offset(..)`）+ 2×4 个不同 `.role(GlassSurfaceRole)` 的 `panel`（Sidebar / Popover / ContextMenu / Toolbar / Chrome / Toast / Modal / Inspector，各标注角色名与观察点）；下方三列——实时调节（`slider` 示例浓度 tint、`toggle` 深色外观 → `theme` → `cx.set_dark(bool)`、当前全局外观徽标）、当前示例（`glass_panel(...).tint(accent × (0.10 + 0.55 × tint))` 实时随滑块变浓 / 变淡，内含开关与按钮）、节点级 `.dark(true)` 岛（深色材质卡：按钮 / 输入框 / 开关 / 嵌套 `.dark(false)` 浅色按钮）；底部观察点三行（blur / tint / rim）+ 侧栏实底回退说明。
- **设置**（`--page settings` / `3` / `Ctrl+4`）：品牌与外观卡（应用标题 `text_field` → 侧栏品牌标题实时变化；外观 `segmented` 浅色 / 深色 → `cx.set_dark`；圆角 `slider_range` 4–24dp）；列表密度与显示卡（`toggle` 紧凑列表：概览活动行 54→40dp、组件索引行 32→26dp、长列表行 32→26dp、预览卡 padding 16→10dp；`toggle` 显示副标题：隐藏页头副标题与活动行说明；「恢复默认」→ `reset_action()` 一次性重置全部演示 State 并弹 Success Toast，保留当前页面）；预览卡片（`panel` 的 `.radius(radius)` 与 `.padding(if compact {10} else {16})` 实时变化）；关于卡片（版本、仅依赖 `glass-view`、5 个单测、目录结构）。

**CLI**（在 `windows/` 下）

- 应用级（`App::new` 读 `cx.args()`）：`--page overview|components|materials|settings`（也接受 `0..3` 与中文名；未知值回退概览）、`--overlay sheet|alert|actionsheet|popover|menu`（启动即打开对应浮层）、`--filter <关键词>`（预填组件过滤）、`--expand`（展开概览提示与组件库高级选项）。
- 宿主级（`glass_view::host`，见 §1 / §3.7）：`--shot <png>`、`--dark`、`--size WxH`、`--click x,y`、`--type`、`--key`（`Ctrl+1..4` 由 `App::on_key` 处理）、`--wheel`、`--drag`、`--dblclick`。

```powershell
cd windows
cargo run -p glass-demo                                                # 交互运行（概览）
cargo run -p glass-demo -- --page components --shot $env:TEMP\glassui-demo\components.png
cargo run -p glass-demo -- --page materials --dark --shot $env:TEMP\glassui-demo\materials-dark.png
cargo run -p glass-demo -- --page components --overlay sheet --shot $env:TEMP\glassui-demo\sheet.png
cargo run -p glass-demo -- --page components --filter picker --shot $env:TEMP\glassui-demo\filter.png
cargo run -p glass-demo -- --click 116,166 --shot $env:TEMP\glassui-demo\nav.png          # 点侧栏「组件库」行（y=126+40i）
cargo run -p glass-demo -- --page components --wheel 700,500,-22 --click 839,653 --shot $env:TEMP\glassui-demo\click-sheet.png
cargo test -p glass-demo                                               # 5 passed（data::tests::*）
```

- 侧栏导航行中心（dp，x=116）：概览 `126` / 组件库 `166` / 材质与光学 `206` / 设置 `246`；组件库滚到底（`--wheel 700,500,-22`）后浮层触发按钮：`Sheet 表单` (839,653)、`Alert 确认` (940,653)、`Popover 气泡` (846,695)、`Menu 菜单` (997,695)、`Success + 撤销` Toast (946,748)；标题栏「记录一次演示」中心 (1216,26)。
- 已用 `--click` 验证：点导航切页（`--click 116,166` 与 `--page components` 截图 md5 相同；`--page components --click 116,126` 与 `--page overview` md5 相同）；切页保留状态（`--click 116,166 --click 1216,26 --click 116,246 --click 116,126` → 概览「组件演示」统计卡 1/12）；滚到底后点击打开 `.sheet` / `.alert` / `.menu` / `.popover` 与 Success Toast 并截图。
- 截图写到系统 Temp（本机 175% 缩放：1280×820 dp → 2240×1435 px，未压缩 RGBA ≈ 12.9 MB / 张），不写入仓库。更多说明见 `windows/glass-demo/README.md`。
