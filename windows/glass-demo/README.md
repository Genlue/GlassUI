# GlassUI Demo

> 纯 **`glass-view` 声明式** 的完整展示应用（不是最小示例）：应用只描述 `状态 → Element`，布局、命中测试、焦点 / 输入 / IME、弹簧动画、浮层与渲染全部由 `glass-view` 运行时负责。

`glass-demo` 是 GlassUI 在 Windows 端的**主展示台**：标准窗口外壳（`window_shell`：贴边通高高浓度玻璃侧栏 + 交通灯 + 侧栏切换胶囊 + 4 个导航项；默认不声明 footer，侧栏底部是连续的侧栏玻璃）加右侧 4 个完整页面。`Cargo.toml` 的 `[dependencies]` **只有** `glass-view = { path = "../glass-view" }`；`src/` 里没有一行手算布局 / 命中测试 / Direct2D 绘制，也不引用 `glass-ui` / `glass-win` / Win32 API。

- 想**从零写自己的应用**：用 `windows/glass-starter`（官方 starter 模板，见 [../glass-starter/README.md](../glass-starter/README.md)）。
- 想**单点查看某个控件 / 修饰符**：用 `windows/glass-view-demo` 的示例 bins（`glass-view-widgets` / `glass-view-overlays` / `glass-view-shapes` / `glass-view-polish` / `glass-view-limits`）。
- 想看**完整应用怎么写**：就是本目录（四页：概览 / 组件库 / 材质与光学 / 设置）。

完整 API 指南：[docs/GLASSUI_DECLARATIVE.md](../../docs/GLASSUI_DECLARATIVE.md)（§3 构造器与修饰符全表、§4 SwiftUI 对照、§10–§12 示例与展示应用）。

## 运行

在 `windows/` 目录执行：

```powershell
cargo run -p glass-demo                                        # 交互运行（默认概览页）
cargo run -p glass-demo -- --page components                   # 概览 | components | materials | settings（也接受 0..3）
cargo run -p glass-demo -- --page overview --shot $env:TEMP\glassui-demo\overview.png
cargo run -p glass-demo -- --page components --dark --shot $env:TEMP\glassui-demo\components-dark.png
cargo run -p glass-demo -- --page components --overlay sheet  --shot $env:TEMP\glassui-demo\sheet.png
cargo run -p glass-demo -- --page components --filter picker  --shot $env:TEMP\glassui-demo\filter.png
cargo run -p glass-demo -- --page materials --expand           # 同时展开两处 disclosure 提示
cargo test -p glass-demo                                       # data.rs 的 5 个纯逻辑单元测试
```

- **应用级参数**（`App::new` 读 `cx.args()`）：`--page overview|components|materials|settings`（或 `0..3` / 中文名）、`--overlay sheet|alert|actionsheet|popover|menu`（启动即打开对应浮层）、`--filter <关键词>`（预填组件过滤）、`--expand`（展开概览提示与组件库高级选项）。
- **宿主级参数**（`glass_view::host`，见 `docs/GLASSUI_DECLARATIVE.md` §3.7）：`--shot <png>`、`--dark`、`--size WxH`、`--click x,y`、`--type <text>`、`--key <combo>`（如 `Ctrl+2`）、`--wheel x,y,delta`、`--drag`、`--dblclick`。`--click` 走真实命中 → 指针 → State 管线，可与应用级参数任意组合。
- 截图默认写到系统 Temp（例如 `%TEMP%\glassui-demo\`），仓库不存放截图产物。

## 四个页面

| 页面 | 入口 | 内容要点 |
| --- | --- | --- |
| **概览** Overview | `--page overview` / 侧栏第 1 项 / `Ctrl+1` | 4 张纯色 `card` 统计卡（最近活动〔删除列表行后数量 + `sparkline` 实时变化〕、组件演示〔组件库页「记录一次演示」+1，带 `progress`〕、材质浓度〔材质页 tint 滑块联动〕、卡片圆角〔设置页滑块联动〕）；`disclosure` 折叠提示；图表卡 `bar_chart` + `area_chart`（随活动条数重算）；快捷操作面板（Prominent / Glass / Bordered 按钮 + 3 个不同 `icon_button`，`ActionCx::toast_with`）；`scroll_view` 里的最近活动 keyed 列表（hover 高亮、`icon_button` 删除、`if_else` 空状态 + 恢复示例）。 |
| **组件库** Components | `--page components` / `Ctrl+2` | 顶部 `search_field` 实时过滤 33 条组件索引（keyed `for_each`，无结果提示）并按分组隐藏 / 显示下方 6 个分节：01 按钮（三种 `GlassButtonStyle`、leading / trailing 图标、禁用态、计数器 State、5 种 `icon_button`）；02 选择（`toggle` / `slider` / `slider_range` / `segmented` / `picker` / `checkbox`〔含禁用〕/ `radio_group.horizontal(true)` / `stepper` / `disclosure`）；03 输入（`text_field` / `secure_field` / `search_field` / `text_editor` 带 `.min_height/.max_height`）；04 进度与图表（`progress` / `progress_ring` / `gauge` / `bar_chart` / `area_chart` / `donut_chart` / `sparkline`，全部由「演示强度」滑块 ×「范围」分段 ×「配色」Picker 实时驱动）；05 其它（`badge` / `.badge(..)` / `.badge_dot()`、`divider`、`rectangle` 色板 / 圆点 / 描边 / flex 自绘进度条、14 行 `scroll_view` 长列表）；06 浮层与反馈（`.sheet` 邀请表单 + 实时校验、`.alert`、`.action_sheet`、`.popover`、`.menu`〔icon / shortcut / selected / disabled / separator〕、`.tooltip`、Info / Success + 撤销 / Warning Toast）。 |
| **材质与光学** Materials | `--page materials` / `Ctrl+3` | 窗口背景彩色舞台（`App::backdrop` → `materials_backdrop`：4 块大圆角色块）+ 页内彩色背景舞台（`rectangle().fill()` 底板 + 5 个暖 / 冷圆角色块 + `.clip(true)`）上并排 8 个 `.role(GlassSurfaceRole)` 的 `glass_panel`（Sidebar / Popover / ContextMenu / Toolbar / Chrome / Toast / Modal / Inspector）；`slider` 调「示例浓度 tint」（实时改「当前示例」这块 `glass_panel` 的 `.tint(..)` 并联动概览统计卡；页面其余卡片是纯色 `card`）；`toggle` 深色外观（绑定 `theme` → `body` 同步 `cx.set_dark(bool)`）；节点级 `.dark(true)` 深色岛（内含按钮 / 输入框 / 开关，并演示嵌套 `.dark(false)`）；blur / tint / rim 三行观察点与侧栏实底回退说明。 |
| **设置** Settings | `--page settings` / `Ctrl+4` | `text_field` 改应用标题（侧栏品牌标题实时变化）；`segmented` 浅色 / 深色（`cx.set_dark`）；`slider_range` 圆角 4–24 dp（预览卡、概览统计卡、本页卡片同步）；`toggle` 紧凑列表 / 显示副标题（真实影响概览活动行、组件索引行、长列表行与页头副标题）；「恢复默认」一键重置全部演示 State（保留当前页面）；预览卡片 + About（版本 / 仅依赖 `glass-view` / 5 个单测 / 目录结构）。 |

## 窗口背景

运行时默认只填**纯色**窗口背景 `theme.window_bg(dark)`（与 `clear_backbuffer` 同色，`--shot` 与交互宿主一致），不会硬编码任何彩色光斑。彩色舞台由 App 自己声明：`DemoApp::backdrop`（`src/app.rs`）委托 `pages::backdrop`，**只有「材质与光学」页**返回 `materials::materials_backdrop(dark, vw, vh)`（全视口 `zstack` + 4 个按视口比例摆放的 `rectangle().frame(..).radius(..).fg(..).offset(..)` 蓝 / 紫 / 橙 / 青色块，明暗两套透明度），其余三页返回 `None` → 纯色。舞台画在 page 层（纯色之上、停靠侧栏与所有玻璃之下），供玻璃面板折射；切页时随 `page` State 重建自动切换。

## 源码结构（共 2 467 行，含教学注释与 5 个单测）

| 文件 | 行数 | 职责 |
| --- | ---: | --- |
| `src/main.rs` | 19 | 一行启动：`glass_view::host::launch::<app::DemoApp>(AppOptions { title: "GlassUI Demo", 1280×820 dp, min 1040×680, .. })` |
| `src/app.rs` | 330 | `DemoApp` 的全部 `State` 字段（`cx.use_state`）、`App::new`（`data::parse_startup(cx.args())`）、`App::body`（`flash → cx.toast_with`、`theme → cx.set_dark`、`window_shell(pages::sidebar_spec(self), pages::page(self, cx))` → `pages::with_overlays`）、`App::backdrop`（仅材质页彩色舞台，其余纯色）、`App::on_key`（`Ctrl+1..4` 切页）、`brand()` / `dark_binding()` / `reset_action()`（`'static` 恢复默认回调） |
| `src/data.rs` | 534 | 纯逻辑：`Page` / `OverlayPreset` / `Startup` 与 CLI 解析、邀请校验、`Activity` 与种子 / 增删、33 条组件索引与过滤、图表数据（`scaled` / `bar_data` / `area_data` / `donut_data` / `spark_data`）、配色与比例、`DemoRow` 长列表数据；**5 个 `#[cfg(test)]` 单测**（页面与 CLI 解析、邀请校验与活动列表、组件过滤、图表缩放、比例与配色） |
| `src/pages/mod.rs` | 304 | 主题色 / `muted` / `surface` / `inset` / `tone_color` / `titlebar`（`top_bar`，标题居中）/ `page_scroll` / `page_header`（34dp Bold 大标题）/ `section_panel`（纯色 `card` + 20dp Bold 标题）/ `labeled_row` 共享助手、`page` 分发、`sidebar_spec`（4 个 `SidebarItem` + `.active(i)`，默认无 footer）、`with_overlays`（根节点上的 `.sheet` / `.alert` / `.action_sheet`） |
| `src/pages/overview.rs` | 284 | 概览页：4 张 `stat_card`（`sparkline` / `progress` 槽）、`disclosure`、图表卡、快捷操作、活动 keyed 列表 + 空状态 |
| `src/pages/components.rs` | 616 | 组件库页：`components_page`（索引搜索 + 左右两列分节）与 6 个 `*_section`（按钮 / 选择 / 输入 / 图表 / 其它 / 浮层与反馈） |
| `src/pages/materials.rs` | 232 | 材质与光学页：`materials_backdrop`（`App::backdrop` 的窗口背景舞台）+ 页内彩色舞台 + 8 角色、实时调节 / 当前示例 / 深色岛三列、观察点说明 |
| `src/pages/settings.rs` | 164 | 设置页：品牌与外观、列表密度与恢复默认、实时预览卡片、关于 |

## 纯声明式约束

`src/` 中 `glass_ui` / `glass_win` / `windows::` / `Rect::new` / `hit_test` / `pointer_down` / `begin_d2d` / `d2d_session` / `GlassContext` 出现次数为 **0**（`grep -rnE "glass_ui|glass_win|windows::|Rect::new|hit_test|pointer_down|begin_d2d|d2d_session|GlassContext" src | wc -l` → `0`）。所有尺寸来自 `.width/.height/.flex/.padding/.spacing` 与自动布局；所有交互来自 `Binding` 双向绑定或 `on_click` / `on_click_cx` 回调；所有浮层来自 `.sheet / .alert / .action_sheet / .popover / .menu / .tooltip` 与 `cx.toast_with`。

旧立即模式 `glass-demo`（`src/main.rs` 2 751 行 + `src/app.rs` 2 244 行 + `src/scene.rs` 4 179 行，0 测试）已整体删除。

## 已验证的交互脚本（`--click` 真实命中）

```powershell
# 点侧栏「组件库」行（116,166）→ 与 --page components 截图 md5 相同；点「概览」行（116,126）→ 与 --page overview md5 相同
glass-demo --click 116,166 --shot click-nav-components.png
glass-demo --page components --click 116,126 --shot click-nav-overview.png

# 切页保留状态：切到组件库 → 点标题栏「记录一次演示」（1216,26）→ 切到设置 → 切回概览：统计卡「组件演示」= 1/12
glass-demo --click 116,166 --click 1216,26 --click 116,246 --click 116,126 --shot state-preserved.png

# 组件库滚到底（wheel 700,500,-22）后点「Sheet 表单」（839,653）/「Alert 确认」（940,653）/ 菜单 / Popover / Success Toast
glass-demo --page components --wheel 700,500,-22 --click 839,653 --shot click-sheet.png
glass-demo --page components --wheel 700,500,-22 --click 940,653 --shot click-alert.png
```

`--overlay sheet|alert|actionsheet|popover|menu` 也可以不依赖坐标直接打开对应浮层（用于截图 / 回归）。
