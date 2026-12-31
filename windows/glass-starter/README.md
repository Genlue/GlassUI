# GlassUI Starter

> 官方 **`glass-view` 声明式应用模板**：应用只描述 `状态 → Element`，协调（reconcile）、自动布局、命中测试、焦点 / 文本输入 / IME、弹簧动画与渲染全部由 `glass-view` 运行时负责。

`glass-starter` 是一个可直接编译运行的最小桌面应用：左侧玻璃侧栏 + **任务清单 / 偏好 / 空白模板** 三个页面，全部用 `glass-view` 声明式代码写成——`Cargo.toml` 只有一条依赖 `glass-view = { path = "../glass-view" }`，模板里**没有一行 Win32 / D2D / 手算 `Rect` / `hit_test` / `begin_d2d` / `present`**。新应用从这里开始：改 `pages.rs` 的 `body`、加 `State`，就能长成你自己的 App。完整 API 见 [docs/GLASSUI_DECLARATIVE.md](../../docs/GLASSUI_DECLARATIVE.md)。

![预览](preview.png)

## 一行启动

```rust
fn main() {
    glass_view::host::launch::<app::StarterApp>(glass_view::host::AppOptions {
        title: "GlassUI Starter".into(),
        width: 1080.0,
        height: 720.0,
        min_width: 900.0,
        min_height: 600.0,
        ..Default::default()
    });
}
```

无边框 DComp 窗口、DWM 圆角、标题栏拖拽、边缘缩放、DPI 缩放、8ms 帧定时器、消息循环、IME 转发、UIA provider 都由 `glass_view::host` 提供（见 `docs/GLASSUI_DECLARATIVE.md` §3.7）。

## 运行

在 `windows/` 目录执行：

```powershell
cargo run -p glass-starter                                         # 交互运行（默认任务清单页）
cargo run -p glass-starter -- --page 1                             # 偏好页
cargo run -p glass-starter -- --blank                              # 空白模板页
cargo run -p glass-starter -- --page 0 --shot ..\starter.png       # 无头截图（不显示窗口，exit 0）
cargo run -p glass-starter -- --page 0 --dark --shot ..\starter-dark.png
cargo run -p glass-starter -- --page 0 --sheet --shot ..\starter-sheet.png
cargo run -p glass-starter -- --page 0 --confirm --shot ..\starter-confirm.png
cargo run -p glass-starter -- --page 0 --details --shot ..\starter-details.png
```

本机 125% 缩放下默认窗口 1080×720 dp → 截图 1350×900 px（`--shot` 原始 PNG 是未压缩存储的 RGBA，约 4.9 MB；仓库内 `preview.png` 已无损重压缩为 1350×900 RGB / ≈107 KB）。

## 页面与交互

| 页面 | 入口 | 内容（全部由 `State` 驱动、双向绑定） |
| --- | --- | --- |
| **任务清单** | 默认 / `--page 0` / 侧栏「任务清单」（带未完成数 `badge`） | 顶部计数（共 / 进行中 / 已完成）+「新建任务」按钮（打开 `.sheet`）+「清除已完成」按钮（打开 `.alert`，无已完成项时 `.enabled(false)`）；`segmented` 过滤（全部 / 进行中 / 已完成）；快速添加 `text_field`（Enter 或 `+` 图标按钮，`.on_submit_cx` / `.on_click_cx` → `request_focus` + `toast`）；「高级选项」折叠行（`optional` 条件挂载：每周目标 `slider`、达成率、`重置示例数据` 按钮）；`for_each` 带 key 的任务列表（`toggle` 完成态 + 标题（完成项变灰）+ 优先级 `badge` + 删除 `icon_button(Close)`），放在 `scroll_view().flex(1.0)` 里（超出视口自动裁剪 + 右侧 overlay thumb，可滚轮 / 拖 thumb）。 |
| **偏好** | `--page 1` / 侧栏「偏好」 | **外观**卡片：`text_field` 改应用标题（侧栏标题即时生效）、`segmented` 主题（浅色 / 深色 / 跟随系统 → `cx.set_dark`）、`slider` 圆角 0–20 dp（卡片与任务行圆角实时变化）；**任务列表**卡片：`toggle` 显示已完成（隐藏已完成项、统计仍计入）、`toggle` 紧凑模式（行高 46→36、内边距 11→6、行距 8→4）；**关于**卡片。 |
| **空白模板** | `--blank` / `--page blank` / 侧栏「空白模板」 | 整窗 `rectangle()` 纯色画布 + 两个 `.frame().radius(h/2)` 圆形装饰 + 居中浮动 `panel`（图标 + 标题 + 说明 + 两个按钮 `.on_click_cx(|cx| cx.toast(..))`）。约 45 行，是「画布 + 浮层」类应用（地图 / 看板 / 画板）的最小起点。 |

三个页面 + 侧栏 + 两个浮层（`.sheet` 新建任务：标题输入 + 优先级 `slider` + 取消 / 添加，**空标题禁用「添加」**；`.alert` 清除已完成：Cancel / Destructive「清除」，清完 `toast`）都挂在根节点上，Esc 关闭、Tab 限定在浮层内、关闭后焦点还原。`Ctrl+N` 打开「新建任务」Sheet（`App::on_key`）。

## CLI 参数

宿主级（由 `glass_view::host` 处理，所有 `glass-view` 应用通用）：

| 参数 | 说明 |
| --- | --- |
| `--shot <png>` | 无头截图：渲染 + settle 动画后写 PNG 并退出（exit 0） |
| `--dark` | 深色外观启动（同时把偏好页主题置为「深色」） |
| `--size WxH` | 初始客户区尺寸（dp），如 `--size 900x600` |
| `--click x,y` / `--dblclick x,y` / `--drag x1,y1,x2,y2` | 通过真实命中 → 指针链路合成点击 / 双击 / 拖拽（dp，可重复，按书写顺序执行） |
| `--type <text>` / `--key <combo>` / `--wheel x,y,delta` | 输入文本 / 按键（`Enter`、`Esc`、`Tab`、`Ctrl+A`、`Ctrl+N` …）/ 滚轮（向下为负） |

应用级（在 `src/app.rs` 的 `App::new` 里用 `cx.args()` 解析，`model::parse_startup`）：

| 参数 | 说明 |
| --- | --- |
| `--page 0\|1\|blank` | 启动页：任务清单 / 偏好 / 空白模板（未知值回退 `0`） |
| `--blank` | 等价 `--page blank`（优先于 `--page`） |
| `--sheet` | 启动时打开「新建任务」Sheet（标题输入自动聚焦） |
| `--details` | 启动时展开任务清单页的「高级选项」 |
| `--confirm` | 启动时打开「清除已完成」确认框 |

## 目录结构

| 文件 | 行数（`wc -l`） | 职责 |
| --- | ---: | --- |
| `src/main.rs` | 24 | 模块声明 + **一行式启动** `glass_view::host::launch::<app::StarterApp>(AppOptions { .. })`；文件头注释列出宿主级 / 应用级参数 |
| `src/app.rs` | 110 | `StarterApp` 的全部 `State` 字段（`App::new` 里 `cx.use_state` 创建、读取启动参数）、`App::body`（一次性提示 `flash → cx.toast`、主题 → `cx.set_dark`、页面分发 + 挂浮层）、`App::on_key`（`Ctrl+N`） |
| `src/pages.rs` | 452 | 纯函数页面构造：`tasks_page` / `prefs_page` / `blank_page` / `sidebar` / `nav_item` / `with_dialogs`（`.sheet` + `.alert`），每个构造与修饰符都有一行注释 |
| `src/model.rs` | 227 | **纯逻辑**（无 GPU / 窗口依赖）：`Task`、`seed_tasks`、`add_task`（空标题拒绝）、`set_done` / `remove_task` / `clear_done`、`stats`、`visible`（过滤 + 显示已完成）、`priority_of`、`parse_page` / `parse_startup`；尾部 `#[cfg(test)]` 5 个单元测试 |
| `preview.png` | — | `--page 0` 截图（1350×900 RGB，≈107 KB） |
| `Cargo.toml` | — | 只依赖 `glass-view = { path = "../glass-view" }` |

合计 `src` **813 行**（其中 `#[cfg(test)]` 测试约 90 行）。旧的立即模式宿主（`src/host.rs`、`src/blank.rs`、旧 `src/app.rs`）已整体删除。

## 从模板开始写自己的 App

1. **改状态**：在 `src/app.rs` 的 `StarterApp` 里加字段，在 `App::new` 里 `cx.use_state(..)` 创建（按调用顺序稳定，之后永久复用）。
2. **改视图**：在 `src/pages.rs` 的 `body` 里用 `Element` 描述 `状态 → UI`；`State::get()` 读取即订阅，变化自动重跑 `body`。
3. **加交互**：控件用双向绑定（`toggle` / `slider` / `segmented` / `text_field` 直接收 `State` / `Binding`）；按钮用 `.on_click`，需要 `toast / request_focus / set_dark` 时用 `.on_click_cx(|cx| ..)`。
4. **加浮层**：任意 `Element` 都能挂 `.sheet(presented, on_dismiss, || ..)` / `.alert(presented, AlertOptions, on_dismiss)` / `.popover(..)` / `.menu(..)`；本模板统一挂在根节点（`pages::with_dialogs`）。

```rust
// 例：加一个「只看高优先级」开关 —— 状态 + 一行视图即可
only_high: State<bool>,                                                   // app.rs：cx.use_state(|| false)
// pages.rs body 里：
hstack(vec![
    text("只看高优先级").font_size(12.5),
    spacer(),
    toggle(app.only_high.clone()).key("only-high"),
]).align(Align::Center),
```

## 模板演示的声明式要点

- **`State<T>` + 读取即订阅**：所有状态是 `State` 句柄；`toggle` / `slider` / `segmented` / `text_field` 直接接收 `State` 或 `Binding`，写回后 `body` 自动重跑（计数、过滤、变灰、行高、圆角即时联动）。
- **`for_each` + key**：任务行按 `id` 作为 key 协调，增删 / 过滤后行内控件（toggle 弹簧、文本焦点）不串位。
- **`Binding::new(get, set)`**：行内 `toggle` 的完成态绑定到 `State<Vec<Task>>` 里的 `done` 字段。
- **`.on_click_cx` / `.on_submit_cx` + `ActionCx`**：回调里直接 `cx.toast(..)` / `cx.request_focus("quick-add")`，命令在回调返回后立即生效。
- **`.sheet` / `.alert`**：模态浮层（scrim 阻断底层、Esc 关闭、Tab 陷阱、焦点还原）；`AlertButton::destructive / cancel`。
- **`scroll_view(...).flex(1.0)`**：列表超出视口时裁剪 + overlay thumb（滚轮 / 拖动）；默认窗口高度下约 9 条以上出现滚动条（`--details` 展开或窗口更矮时更早；紧凑模式下可显示更多条）。
- **`cx.set_dark(bool)`**：偏好页的 `segmented` 只写 `theme`，`App::body` 里换算成 `cx.set_dark` 并重建（明暗全量切换）。
- **`optional(cond.then(|| ..))` / `if_else`**：条件视图（高级选项、空状态）。
- **`rectangle()` 画布 + `zstack`**：空白模板页的整窗画布与圆形装饰（无回调的节点不参与命中，顶部 44dp 仍可拖动窗口）。
- **宿主级与应用级参数分离**：`--shot / --dark / --size / --click …` 由 `glass_view::host` 消费，应用参数留在 `cx.args()` 里自己解析。

## 验证记录

当前状态（2026-12-31，`windows/` 目录）：

```powershell
cargo test --workspace --no-fail-fast          # 226 passed / 7 ignored / 0 failed（基线 221 + starter 新增 5）
cargo test -p glass-starter                    # 5 passed（model::tests::*）
cargo build -p glass-starter                   # exit 0
.\target\debug\glass-starter.exe --page 0 --shot <tmp>\p0.png          # exit 0
.\target\debug\glass-starter.exe --page 1 --shot <tmp>\p1.png          # exit 0
.\target\debug\glass-starter.exe --blank --shot <tmp>\blank.png        # exit 0
.\target\debug\glass-starter.exe --page 0 --sheet --shot <tmp>\s.png   # exit 0
.\target\debug\glass-starter.exe --page 0 --confirm --shot <tmp>\c.png # exit 0
.\target\debug\glass-starter.exe --page 0 --details --shot <tmp>\d.png # exit 0
.\target\debug\glass-starter.exe --page 0 --dark --shot <tmp>\k.png    # exit 0
```

7 个状态截图 exit 0、PNG 非空、md5 互不相同；脚本化交互（`--click/--type/--key/--wheel`）验证过：侧栏切页、行内 toggle 改计数与过滤、快速添加（Enter 与 `+`，带 toast 与焦点回归）、Sheet 添加 / 空标题禁用、Alert 清除已完成（toast + 按钮禁用）、偏好页改标题 / 切深色 / 紧凑模式 / 关闭「显示已完成」/ 拖动圆角、`Ctrl+N`、10 条任务时 `scroll_view` 出现 thumb 并可滚轮滚动。

## 已知边界

- 数据只在内存里（不持久化、无窗口位置 / 偏好保存）；单窗口单实例；无托盘、无多语言、无触摸手势。
- 「跟随系统」主题 = 回到启动时的系统外观（`cx.dark()`），不监听运行期间的系统主题切换。
- 任务列表无虚拟化（一次性布局全部可见行；量级到数百条仍可用，更大规模请自行做窗口化）；无右键菜单 / 拖拽排序 / 双击编辑。
- 侧栏是 `panel(role: Sidebar)` 玻璃容器（不是旧立即模式的贴边 `GlassSidebar` + live-liquid 透镜）；没有标题栏红绿灯，窗口用拖拽 + 系统快捷键关闭。
- 模板按「教学清晰」优先：`pages.rs` 里三个页面的构造都写在同一文件并带注释，便于对照阅读；真实项目可以按页面拆分模块。
- 本模板不演示：`.menu` / `.popover` / `.action_sheet` / `.tooltip` / `text_editor`（见 `glass-view-demo` 的 `glass-view-overlays` / `glass-view-limits` 示例 bin 与 `docs/GLASSUI_DECLARATIVE.md` §10）。
