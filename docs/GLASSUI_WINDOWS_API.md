# GlassUI Windows API 契约（立即模式层：`glass-core` / `glass-win` / `glass-ui`）

> **声明式视图层（retained 树 / 状态绑定 / 自动布局 / 自动命中 / 动画 / 宿主）见 [docs/GLASSUI_DECLARATIVE.md](GLASSUI_DECLARATIVE.md)（`windows/glass-view` + `glass-view-demo`）**；新应用首选 `glass-view`，本文档是它所依赖的立即模式底层（`glass-ui` 组件 / `glass-win` 渲染引擎）API 契约。
> 适用于 `windows/glass-core`、`glass-win`、`glass-ui`。本文档记录**实际公开接口**、固有尺寸、状态机、阶段约束、最小示例与已知边界，不再只是 SwiftUI ↔ 组件名映射。
> 基于 2026-12-31 的 Windows 工作树（瘦身/去重后）。历史 demo 中仍有低层 `GlassX::draw(..., progress, press_t)` 调用；它们是兼容入口，新代码优先使用本文档的 state / host / options API。

## 1. 快速接入

```toml
[dependencies]
glass-core = { path = "../windows/glass-core" }
glass-win  = { path = "../windows/glass-win" }
glass-ui   = { path = "../windows/glass-ui" }
```

推荐渲染顺序（与 demo 实际执行顺序一致）：

1. `engine.clear_backbuffer(...)`（启用 live-liquid 侧栏时清成透明）。
2. `engine.begin_d2d(Some(&engine.pool.page), ...)` 录制页面内容与 `GlassSidebar::draw(...)`；`engine.end_d2d()`。
3. `engine.blit_to_backbuffer(&engine.pool.page, false)`；可选 `engine.build_top_blur_pyramid(...)`。
4. `let ctx = GlassContext::from_engine(engine, &theme, is_dark, accent);`（内部完成 Chrome 角色 `blur_pass`）。
5. 在同一 backbuffer 上绘制页面内玻璃控件；浮层直接调用 `GlassPopover::draw` / `GlassSheet::draw*` / `GlassAlert::draw` 等，**不要**调用方再 `blur_pass` 或手填 `role_tmp`。
6. `engine.present(false)`。

`GlassContext::from_engine(engine, theme, is_dark, accent) -> GlassContext` 会绑定 `pool.blur_b`、`pool.page`、`pool.role_tmp` 三个 backdrop。


需要可直接运行的新应用模板时，先看 `windows/glass-starter`（官方 `glass-view` 声明式 starter，见第 11 节）：

```powershell
cd windows
cargo run -p glass-starter                 # 交互运行（声明式 glass-view 模板）
cargo run -p glass-starter -- --shot ..\starter-smoke.png
```

## 2. 渲染阶段守卫（P0）

- 公开类型：`glass_win::D2dLayer::{Backbuffer, Offscreen}`；`GlassEngine::active_d2d_layer() -> Option<D2dLayer>`、`is_offscreen_recording() -> bool`。
- 录制 `Some(&pool.page / pool.mask / ...)` 时，任何控件内部 `begin_d2d(None, None)` 会立即触发带说明的 panic（DEBUG/RELEASE 均生效）。
- backbuffer 上允许**引用计数嵌套**（用于纯 D2D 控件/raw 绘制）；但外层 D2D clip/opacity layer 中再调用走 3D 合成的玻璃控件会破坏合成，导致控件消失并吞掉后续 D2D 文本而不 panic。
- **Sheet / Popover / DisclosureGroup 的新内容闭包**（`GlassSheet::draw_options/draw_with`、`GlassPopover::draw_with_content`、`GlassDisclosureGroup::draw_with`、`DisclosureState::draw_with`）由容器先完成自身全部 D2D 绘制并 `end_d2d()`，仅在动画达到 `CONTENT_REVEAL_THRESHOLD = 0.995` 后，在**无 active D2D、无 clip** 状态下调用 `content`。因此闭包内可直接调用任意标准玻璃控件（包括需要 auto-contrast offscreen mask 的图标按钮）；若要用 raw `Text::draw`/`fill_rect`/`draw_text`，请自行用 `begin_d2d(None, None)` / `end_d2d()` 包裹。内容不会随浮层淡入/缩放逐帧裁剪，低于阈值时不绘制但几何帧照常返回。
- `GlassCard::draw_with` / `draw_with_padding` 未改变：它们在调用方当前 D2D 会话中执行，只适合 raw/Text/纯 D2D 子内容。**卡片内要放玻璃控件**请改用 `GlassCard::draw_composable(engine, ctx, rect, radius, padding, |engine, ctx, inner| ...)`（或默认 16 dp padding 的 `GlassCard::draw_composable_default(engine, ctx, rect, radius, |...|)`）：入口断言无 active D2D，先在卡片自己的 D2D 会话里画完表面并结束，再在**无 active D2D、无 clip** 下调用闭包，闭包内可直接调用 `GlassButton` / `GlassIconButton` / `ToggleState::draw` / `SegmentedState::draw` / 嵌套 `GlassPanel`；raw 绘制自包 `d2d_session`。详见 §15.1。
- 任何 offscreen 录制（page/mask/blur）期间都不能开始/嵌套其他层：`GlassEngine::blur_pass` 直接断言无 active D2D，`GlassContext::from_engine/overlay` 在页面录制期间调用会立即 panic（不再静默丢层）；自动反色控件内部对 `pool.mask` 的 offscreen 切换也不能发生在外层 D2D 会话中。
- 未配套的 `end_d2d()` 同样 panic。

### 2.1 组件速查表（阶段 / 命中几何 / 自带 overlay 或状态）

阶段缩写：
- **page**：只能在 offscreen page 录制中调用（`begin_d2d(Some(&pool.page), ...)` 内）。
- **raw**：需要 active D2D（page 层或 `d2d_session` 内），自己不开 D2D 会话，无命中。
- **self-D2D**：函数内部自己 `begin_d2d(None, None)` / `end_d2d()`（轻量、可在 backbuffer 会话中嵌套，也适合 `d2d_session` 内调用）；返回的命中矩形由调用方持有。
- **glass-stage**：必须在**无 active D2D** 的 glass 阶段（`GlassContext::from_engine` 之后），内部走 `draw_glass_dp` 采样 backdrop；闭包型入口的闭包同样无 active D2D。
- **overlay**：glass-stage + 内部 `ctx.overlay(...)` 自带角色模糊（写 `pool.role_tmp`），会覆盖之前准备好的 backdrop，请放在本帧最后画（或之后重新 `prepare`）。

| 组件（`Glass*`） | 允许调用阶段 | 是否返回 `Response` / 命中几何 | 自带 overlay/blur · 状态 |
| --- | --- | --- | --- |
| **按钮 / 输入** | | | |
| `GlassButton` | glass-stage | `draw_with -> Response`（`draw`/`draw_alpha` 无） | 无 blur；press 由 `ButtonOptions::press_scale` 传入——**按下先膨胀**（`scale > 1.0`，默认 `PressFeedback::scale_for_depth(0.085)` → `1.085`）再弹簧恢复 `1.0`，`glass_ui::press_intensity(scale)` 以 `(scale - 1.0) / 0.085` 计（`0..=1`，rest/回弹下冲均夹到 0）；`ButtonOptions::{leading_text, content_align, trailing_icon}` 布局 |
| `GlassIconButton` | glass-stage（auto-contrast 走 offscreen mask） | `draw_with -> Response` | 无 blur；`IconButtonOptions::{radius, icon_size}` |
| `GlassSearchField` | glass-stage（`draw_glass_dp` + 自管 D2D） | `draw_frame -> SearchFieldFrame{field, clear, clear_enabled}`，文本区经 `frame.content_rect()` / `frame.font_size()` 取得（旧别名 `frame.text()`）；`frame(rect)`/`frame_for(rect,&state)` 纯几何 | 无 overlay；文本状态由 `TextInputState` 持有 |
| `GlassTextField` | self-D2D | 无 | `TextInputState` |
| `GlassSecureField` | self-D2D | `draw -> Rect`（眼睛按钮） | `TextInputState`（`secure`） |
| `GlassTextEditor` | self-D2D | 无 | `TextInputState` |
| `GlassTokenField` | glass-stage | `draw -> Vec<Rect>`（token 命中） | 无 |
| `GlassSearchScopeBar` | raw | 无 | 无 |
| **状态控件 / 选择器** | | | |
| `GlassToggle` / `ToggleState` | glass-stage（按下透镜时 blur/glass） | 无（`ToggleState` 自带状态） | 按下时 `blur_pass` + `draw_glass_dp`；`ToggleState` 弹簧 |
| `GlassSlider` / `SliderState` | glass-stage（按下透镜时 blur/glass） | 无 | 同上；`SliderState` 弹簧/拖动 |
| `GlassSegmentedPicker` / `SegmentedState` | self-D2D（轻量） | `draw(..., out_rects: &mut [Rect])` 写入单元；`SegmentedState::cell_rects(track, count) -> Vec<Rect>` 纯几何 | 无 blur；`SegmentedState` 滑块弹簧 |
| `GlassStepper` | glass-stage | `draw -> (Rect, Rect)`（− / +） | 无状态 |
| `GlassPicker` | `draw_trigger` glass-stage；`draw_menu*` overlay | `draw_menu* -> Rect`（未缩放菜单 base）；`measure(..)`；`menu_frame(anchor, options, selected) -> PickerMenuFrame{base, items}` | 菜单 overlay（`ContextMenu`） |
| `GlassColorPicker` | self-D2D | `draw -> [Rect; 8]` | 无状态 |
| `GlassColorPickerPanel` | overlay | `draw* -> ColorPickerFrame`；`measure()` | overlay（`Popover`） |
| `GlassComboBox` | `draw_trigger` glass-stage；`draw_suggestions` overlay | `draw_suggestions -> (Rect, Vec<Rect>)`；`measure(w, options)`；`draw_items_raw`（自有 DC） | 建议列表 overlay（`ContextMenu`） |
| `GlassRangeSlider` | self-D2D | `draw -> (Rect, Rect)` | 无状态 |
| `GlassTickSlider` | glass-stage | 无 | 无状态 |
| `GlassNumberPicker` | glass-stage | `draw -> (Rect, Rect)`（− / +） | 无状态 |
| `GlassTimePicker` | `draw_compact` glass-stage；`draw_popover*` overlay | `draw_popover* -> TimePickerFrame`；`measure_popover()` | 弹出层 overlay（`Popover`）；`draw_popover_raw` 写外部 DC |
| `GlassDatePicker` | `draw_compact` glass-stage；`draw_calendar_interactive` overlay | `draw_calendar_interactive -> (Rect, Rect, Rect, Vec<(u32, Rect)>)`；`measure_calendar(..)`；`draw_calendar_raw`（自有 DC） | 日历 overlay（`Popover`） |
| `GlassMultiDatePicker` | self-D2D | `draw -> Vec<(u32, Rect)>` | 无状态 |
| `GlassRating` | glass-stage | `draw -> Vec<Rect>` | 无状态（`draw_animated` 传 progress） |
| `GlassActionButtons` | glass-stage | `draw_help -> Rect` | 无状态 |
| `GlassProgressView` | self-D2D | 无 | 无状态（phase 传参） |
| **容器 / 卡片 / 侧栏 / 滚动** | | | |
| `GlassPanel` | glass-stage（assert 无 active D2D；`prepare`/`draw_prepared` 批处理） | `draw*/draw_prepared -> GlassPanelFrame{panel, content, radius}` | 每次 `draw` 自己做一次 role blur（`prepare` 可批量共享）；内容闭包可组合控件 |
| `GlassCard` | `draw` / `draw_with` / `draw_with_padding`：raw；`draw_composable` / `draw_composable_default`：glass-stage 入口、表面自开 D2D、闭包无 active D2D | `draw_with*`/`draw_composable* -> Rect`（内容区）；`content_rect(rect, padding)` | 无 blur；`draw_composable*` 内可放玻璃控件 |
| `GlassSectionHeader` | raw | 无 | 无 |
| `GlassBadge` | raw | 无 | 无 |
| `GlassSidebar` | **page**（`assert!(is_offscreen_recording())`） | `draw -> SidebarLayout`；`sidebar_layout(panel, &options)` 纯几何 | 无 blur；`SidebarOptions` |
| `DockedSidebar` | 同 `GlassSidebar`（兼容别名） | 同上 | — |
| `GlassScrollView` | self-D2D（内部 push clip） | 无（内容闭包在库的 D2D 会话内） | 需外部 `ScrollViewState`；闭包内不要调会切 render target 的玻璃控件 |
| `GlassScrollbar` | self-D2D | 无 | 需外部 `ScrollbarState`（`ScrollViewState::scrollbar_hit` 等） |
| `GlassVirtualGrid` | 纯几何（不绘制） | `visible_row_range` / `visible_cells` | 无 |
| `GlassEffectContainer` | self-D2D | 无 | 无 |
| **表单 / 文本 / 列表 / 导航** | | | |
| `GlassCheckbox` | self-D2D | `draw -> Rect` | 无（`CheckboxState` 管弹簧，draw 未绑定） |
| `GlassRadioGroup` | self-D2D | 无（自绘） | 选中索引传参 |
| `GlassLabel` / `GlassKeyHint` / `GlassLink` / `GlassLabeledContent` | raw | 无 | 无 |
| `GlassFormSection` | raw | `draw -> Rect` | 无 |
| `GlassBreadcrumbBar` | glass-stage | `draw -> Vec<Rect>`（`draw_interactive` 同） | 无 |
| `GlassListRow` | raw | 无 | 无 |
| `GlassTable` | raw | `draw_interactive -> (Vec<Rect>, Vec<Rect>, Vec<Rect>)` | 选择/滚动由调用方传参 |
| `GlassTreeView` / `GlassTreeRow` | raw | `GlassTreeView::draw -> Vec<Rect>` | 展开状态传参 |
| `GlassTabView` | glass-stage | 无（`draw_ext` 同） | 选中索引传参 |
| `GlassSplitHandle` | raw | 无 | 无 |
| `GlassToolbar` | glass-stage | `draw_frame -> ToolbarFrame{bar, items}`；`draw_responsive -> ResponsiveToolbarFrame`；`measure_items` | 无状态；`GlassOverflowMenu`：overlay，`draw -> (Rect, Vec<(usize, Rect)>)`，`measure(overflow_count)` |
| `GlassMenuButton` | `draw_trigger` glass-stage；`draw_menu` overlay | `draw_menu -> (Rect, Vec<Rect>)` | 菜单 overlay（`ContextMenu`） |
| `GlassMenuBar` | glass-stage（`glassdp`） | `draw -> Vec<Rect>` | 无状态 |
| **浮层（全部 overlay，自带 blur）** | | | |
| `GlassPopover` | overlay（`draw_raw` 走自有 DC） | `draw -> Rect`；`draw_with_content* -> PopoverFrame{panel, content, title, content_ready}` | overlay（`Popover`）；`draw_with_content*` 闭包在 `CONTENT_REVEAL_THRESHOLD` 后无 D2D 调用，可组合控件 |
| `GlassSheet` | overlay | `draw -> (Rect, Rect)`；`draw_with/draw_options -> SheetFrame{cancel, confirm, sheet, content, *_enabled, content_ready}` | overlay（`Modal`）；`draw_with/draw_options` 闭包可组合控件 |
| `GlassAlert` | overlay | `draw -> (Rect, Rect)` | overlay（`Modal`） |
| `GlassConfirmationDialog` | overlay | `draw -> (Vec<Rect>, Rect)` | overlay（`Modal`） |
| `GlassToast` | overlay | 无（`action_rect` 由宿主传入并自行命中） | overlay（`Toast`）；宿主计时（`OverlayState` 无自动关闭） |
| `GlassTooltip` | overlay（`draw_raw` 走自有 DC） | 无；`measure_text(engine, text)` 精确测量 | overlay（`Popover`） |
| `GlassDisclosureGroup` | `draw_with` overlay；`draw` 字符串入口 self-D2D | `draw -> (Rect, f32)`；`draw_with -> (Rect, f32)` | `draw_with` 闭包可组合控件；需 `DisclosureState` 时用 `DisclosureState::draw_with` |
| `GlassContextMenu` | overlay | `draw -> ()`；`draw_items_raw` + `measure(menu_w, items)` 给出行矩形 | overlay（`ContextMenu`） |
| `GlassSubmenu` | overlay（`draw_items_raw` 自有 DC） | `draw -> (Rect, Vec<Rect>)`；`measure(menu_w, items)` | overlay（`ContextMenu`） |
| `GlassCommandPalette` | overlay | 无（自绘） | overlay（`Popover`） |
| `GlassInspector` | overlay | `draw -> InspectorFrame` | overlay（`Inspector`） |
| **数据展示 / 桌面小组件** | | | |
| `GlassBarChart` / `GlassAreaChart` / `GlassSparkline` / `GlassStatusBanner` / `GlassSkeleton` / `GlassBadgeOverlay` | raw（`AreaChart::draw_shared` 自带 D2D；`BadgeOverlay` 仅 raw 图元） | 无 | 无状态 |
| `GlassDonutChart` | self-D2D | 无 | 无状态 |
| `GlassImageFrame` | glass-stage | 无 | 无状态 |
| `GlassDropZone` | self-D2D | 无 | 无状态（hover/drag 传参） |
| `GlassSwipeRow` | self-D2D | `draw -> Vec<Rect>` | 无状态（滑动量传参） |
| `GlassReorderList` | self-D2D | `draw* -> Vec<Rect>` | 无状态 |
| `GlassAccordion` | self-D2D | `draw* -> Vec<Rect>` | 展开集合传参 |
| `GlassPagination` | self-D2D | `draw* -> (Rect, Rect, Vec<(usize, Rect)>)`；`page_window(total, current, max)` | 无状态 |
| `GlassFilterChips` | self-D2D | 无（自绘） | 选中/过滤状态传参 |
| `GlassAvatar` | glass-stage | 无 | 无状态 |
| `GlassEmptyState` | glass-stage | `draw -> Rect`（行动按钮） | 无状态 |
| `GlassDesktopWidget` | glass-stage | 无 | 无状态 |

值类型 / 非组件 `Glass*`：`GlassContext`（上下文）、`GlassButtonStyle`（枚举）、`GlassPanelOptions` / `GlassPanelFrame`、`GlassAccordion` 等 options/frame 结构只是参数或返回值，不参与阶段守卫；`IconPath` / `Text` / `Response` / `HitMap` 不是 `Glass*` 组件。状态对象（`ToggleState`、`SliderState`、`SegmentedState`、`DisclosureState`、`OverlayState`、`CheckboxState`）见 §6，各自 `draw*` 的阶段与上表同名组件一致。

## 3. 窗口铬层：`ChromeMetrics`（P0）

```rust
use glass_core::{ChromeMetrics, Rect};
let header = Rect::new(0.0, 0.0, window_w, 52.0);
let chrome = ChromeMetrics::for_header(header, 232.0, sidebar_fraction)
    .with_content_right(split.content.right());
let traffic = chrome.traffic_lights();       // [Rect; 3]，14 dp 直径 / 23 dp 间距 / 16 dp 左边距
let toggle  = chrome.sidebar_toggle();       // 34×34 dp，线性滑到侧栏右上 (14 dp 边距)
let nav     = chrome.history_nav();          // 66×34 dp
let toolbar = chrome.toolbar();              // 114×34 dp，右对齐 content_right
let theme_button = chrome.theme_toggle();    // 34×34 dp
let title_x = chrome.header_title_x();
```

- 常量：`HEADER_CENTER_Y_DP=26`、`CAPSULE_HEIGHT_DP=34`、`EDGE_MARGIN_DP=14`、`TRAFFIC_DIAMETER_DP=14`、`TRAFFIC_PITCH_DP=23`、`TOGGLE_SIZE_DP=34`、`NAV_WIDTH_DP=66`、`TOOLBAR_WIDTH_DP=114` 等。
- 所有字段公开（`sidebar_width`、`sidebar_fraction`、`content_right`、`origin_x/y` 等可覆盖）。
- `SidebarToggleCapsule::intrinsic_size() == (34.0, 34.0)`、`HistoryNavCapsule::intrinsic_size() == (66.0, 34.0)`、`TrafficLights::intrinsic_size() == (50.0, 14.0)`。
- 仍提供显式传 rect 的 `draw(engine, ctx, rect, ...)`；新增 `rects_in_header(header)`、`rect_in_header(header, sidebar_width, fraction)`、`draw_in_header(...)` 由 header 自行定位。
- Chrome 材质半径 token 为 26 dp，34×34 被夹到 17 dp，才是视觉正圆；自己生成 32×26 仍会退化成扁胶囊。
- 可选 HistoryNav：`ChromeMetrics.show_history_nav`（默认 `true`）与 `.with_history_nav(false)`；关闭时 `header_title_x()` 从 toggle capsule 右侧 + title_gap 计算，不再强制占 66 dp。

## 4. 角色化上下文与浮层（P0）

```rust
let ctx = GlassContext::from_engine(engine, &theme, is_dark, accent);
let inspector_ctx = ctx.with_role(GlassSurfaceRole::Inspector); // 仅换材质/tint，不重新模糊
let modal_ctx = ctx.overlay(engine, GlassSurfaceRole::Modal);   // 内部 blur_pass(page -> role_tmp) 并绑定
```

- `with_role(role) -> GlassContext<'a>`：不触发 blur；适合把已准备好的上下文换成其他 role 的材质/染色输入。
- `overlay(engine, role) -> GlassContext<'b>`：内部执行该 role 的 `blur_pass(pool.page, pool.blur_a, pool.role_tmp, ...)`，并将 `overlay_backdrop` 绑定到 `role_tmp`。
- `overlay` 返回的上下文同时把 `backdrop` 与 `crisp_backdrop` 指向 `role_tmp`，所以 Sheet/Popover 内的玻璃子按钮采样该 role 的模糊层（而非页面 Chrome blur）。这仍不是“玻璃表面合成后的二次 backdrop”；它只是同一份角色模糊目标，单一 `role_tmp` 仍要求浮层按顺序绘制。
- **浮层组件的 `draw` 已内置对应的 `overlay`/blur**，调用方传基础 `ctx` 即可：`GlassPopover`、`GlassTooltip`、`GlassCommandPalette` → `Popover`；`GlassSheet`、`GlassAlert`、`GlassConfirmationDialog` → `Modal`；`GlassToast` → `Toast`；`GlassContextMenu`、`GlassSubmenu`、`GlassPicker::draw_menu_aligned`、`GlassComboBox::draw_suggestions`、`GlassOverflowMenu`、`GlassMenuButton::draw_menu` → `ContextMenu`；`GlassInspector` → `Inspector`；`GlassDatePicker::draw_calendar_interactive`、`GlassTimePicker::draw_popover`、`GlassColorPickerPanel` → `Popover`。
- OS 级 `SmoothGlassPopup` 的 `draw_*_raw` 仍直接操作浮窗自己的 `ID2D1DeviceContext`，不经过 `GlassContext` / blur_pass。

## 5. 通用侧栏与 live-liquid 运行时（P0）

```rust
use glass_ui::{GlassSidebar, SidebarFooter, SidebarNavItem, SidebarOptions, SidebarSurface};
let items = [
    SidebarNavItem { icon: Icon::Home, label: "概览", label_en: "Overview" },
    SidebarNavItem { icon: Icon::Lock, label: "锁定项", label_en: "Locked" },
];
let options = SidebarOptions::new("MyApp", &items)
    .section_title("工作区")
    .active(tab)
    .hovered(hovered)
    .selection_pill(pill_top, pill_bot)
    .scroll(scroll_y)
    // 可选：仅当需要底部固定提示 / 状态时才声明；默认 None → 不预留高度、不画色带
    // .footer(SidebarFooter { title: "v1.0", subtitle: Some("Ctrl+B · 滚轮滚动") })
    .surface(SidebarSurface::Solid); // 或 Transparent / Veil(color)

// 必须处于 offscreen page 录制中：
let layout = GlassSidebar::draw(engine, &ctx, sidebar_rect, options, |engine, ctx, area| {
    // 这里由调用方绘制任意附加目录；D2D 裁剪已由库设置，content_y 已含滚动偏移。
    // 返回附加内容未滚动高度（dp），库用它计算 max_scroll。
    0.0
});
let base_item_rects = layout.item_rects;      // 未滚动坐标，命中测试用 rect.y - scroll_y
let max_scroll = layout.max_scroll;
```

- `GlassSidebar::draw` 管理：实底/透明/薄纱背景、右侧分隔线、品牌、章节标题、导航项、选择胶囊、滚动裁剪、可选固定页脚、`max_scroll` 计算。库内**不再含**“导航/基础组件/材质与光学/弹层与系统”等 demo 文案。
- **footer 是可选声明，不是标配**：`SidebarOptions::footer` 默认 `None` —— `footer_rect = None`、内容视口用满全高、底部不画任何东西（侧栏玻璃连续到底）。只有显式 `.footer(SidebarFooter { .. })` 时才在底部预留 `SIDEBAR_FOOTER_HEIGHT_DP`（68dp），并且**只画 1dp 细分隔线 + 文案**，背景仍是侧栏本体（`SidebarSurface::Solid / Veil` 整面已由 panel 填充，footer 区不再重复 `fill_rect` 一块不透明色带）。
- `SidebarOptions` 字段公开，builder 方法：`section_title`、`active`、`hovered`、`selection_pill`、`scroll`、`footer`（可选）、`surface`。另有纯函数 `sidebar_layout(panel, &options)` 可在首帧画面之前做布局/命中区。
- `DockedSidebar` 仅作为 `GlassSidebar` 的兼容类型别名保留，旧签名已删除。
- **调用阶段边界**：`GlassSidebar::draw` 只能在 offscreen page 录制中调用（入口 `assert!(engine.is_offscreen_recording())`，见 `glass-ui/src/sidebar.rs`）；它不是一个 glass-stage 组件，不能放进 `GlassPanel` 闭包或 `d2d_session`。
- **悬浮圆角侧栏**（不贴边、不占满高度、带 20–26 dp 圆角）：请用 `GlassPanel` + 组件组合——`GlassPanel::draw(engine, &ctx, sidebar_rect, GlassPanelOptions::new().role(GlassSurfaceRole::Popover).radius(26.0).padding(16.0), |engine, pctx, content| { /* GlassButton / GlassIconButton / ToggleState::draw / GlassSearchField / raw 自包 d2d_session */ })`；`GlassSidebar` 当前只提供贴边全高形态，行 hover / 选中胶囊 / 键盘遍历需宿主或 `GlassButton` 自行组合。
- **`SidebarLiquid` 边界**：live-liquid 独立窗口透镜只支持**贴边全高矩形**（`Rect::new(0.0, 0.0, SIDEBAR_W * fraction, win_h)`）。悬浮圆角面板（有外边距、圆角、不占满高度）没有对应的 `sync_window` 入口；不启用时只需 `SidebarLiquid::new()` 构造并在 `shutdown_glass_runtime` 传入，普通 `GlassPanel` 的模糊不受影响。对应 `glass-win/src/smooth_liquid/sidebar.rs`；声明式 starter 的侧栏是 `panel(role: Sidebar)` 玻璃容器，不使用 live-liquid（旧立即模式 starter 的 `host.rs::sync_sidebar_liquid` 已随改写删除）。
- live-liquid 运行时在 `glass_ui::SidebarLiquid`（也由 `glass_win::smooth_liquid` 导出）：

```rust
let mut sidebar_liquid = SidebarLiquid::new();
// 窗口移动 / 定时器 / 显隐变化时：
sidebar_liquid.sync_window(&mut engine, hwnd, sidebar_rect, visible, is_dark, vec![hwnd.0 as isize]);
// WM_SMOOTH_GLASS_FRAME 中：
let frame = sidebar_liquid.handle_frame(&mut engine); // 先 glass_frame_done，再 drain+patch slot 0
if frame.became_ready { /* 重新渲染一帧 */ }
// frame.other 转交给 SmoothGlassPopup::patch_pieces(&frame.other)
```

- 退出时使用 `shutdown_glass_runtime(&mut engine, &mut sidebar_liquid, popup_opt)`，强制顺序：`stop_glass()` → drop popup / 侧栏透镜 → `LiquidGpu::close()`。
- `GlassSidebar` 决定页面层背景；`SidebarLiquid` 决定独立窗口后方的 `GpuLens`；两者由同一 `visible/rect/is_dark` 驱动。

## 6. 状态与隐式动画（P1）

所有 state 都自带 `SpringValue`/`PressFeedback`，`step(dt)` 返回是否仍需下一帧；修改逻辑值只设置 target。

| 状态 | 构造/更新 | 绘制 | 固有尺寸 / 说明 |
| :--- | :--- | :--- | :--- |
| `ToggleState` | `new(bool)`、`set`、`toggle`、`press`、`release`、`snap`、`step(dt)` | `draw(engine, ctx, rect)` | 40×22 dp；`progress()`、`press_t()` 只读 |
| `SliderState` | `new(0..1)`、`with_range(v,min,max)`、`set`、`set_value`、`drag_to`、`begin_drag`、`end_drag`、`step(dt)` | `draw(engine, ctx, rect, label: Option<&str>)`（自动格式化动画值） | 值变化走弹簧，拖动 1:1 跟踪；`grab_t()` 驱动玻璃透镜 |
| `SegmentedState` | `new(selected, count)`、`select(idx)`、`snap`、`step(dt)` | `draw(engine, ctx, track, labels, &mut out_rects)` | 滑块位置由 state 持有 |
| `DisclosureState` | `new(expanded)`、`set`、`toggle`、`snap`、`step(dt)` | `draw_with(engine, ctx, x, y, w, title, summary, content_height, content_closure)` | 内容闭包在完全展开 (>=0.995)、无 active D2D 时调用，可放任意玻璃控件；返回 `(header_rect, total_h)` |
| `OverlayState` | `new(open)`、`with_springs(open, enter, exit)`、`open/close/toggle/set_open/snap`、`step(dt)` | 尚未绑定到 Sheet/Alert draw；宿主用 `progress()` / `is_visible()` 驱动自己的浮层 | `VISIBILITY_EPSILON=0.004`；退出动画未结束前 `is_visible()` 仍为 true |
| `CheckboxState` | `new(checked)`、`set/toggle/press/release/snap`、`step(dt)` | 尚未绑定到 GlassCheckbox draw；`progress()`、`press_t()` 可用于自定义绘制 | 自带 `CHECKBOX_CHECK_SPRING` 与 PressFeedback |

坐标约定：`ToggleState::draw` 使用 `rect.x/y` 为原点；`SliderState::draw` 的 `rect` 是轨道矩形（标签绘制在 `rect.y - 16`）；`SegmentedState::draw` 的 `track` 是整条轨道。

旧的低层入口 `GlassToggle::draw(..., progress, press_t)`、`GlassSlider::draw(..., value_01, grab_t)`、`GlassSegmentedPicker::draw(..., thumb_pos, &mut rects)` 仍保留供自定义渲染/迁移兼容，但不会自动产生动画；新代码请使用 state 对象。

## 7. 内容宿主（P1）

```rust
// 卡片：仍在当前 active D2D 中执行，仅适合 raw/Text/纯 D2D 子内容
GlassCard::draw_with(engine, &ctx, rect, 16.0, |engine, ctx, inner| {
    Text::new("标题").size(14.0).color(ctx.txt_primary()).draw(engine, inner);
});

// Sheet：容器先结束自身 D2D，在完全打开 (>=0.995) 且无 active D2D 时调用内容；闭包内可直接组合玻璃控件；raw Text 请自包 begin/end
let (cancel, ok) = GlassSheet::draw_with(engine, &ctx, win_w, win_h, 440.0, 280.0,
    "新建任务", "填写后点击完成", anim, |engine, ctx, area| { /* 子控件 */ });

// DisclosureGroup 子内容
let (header, total_h) = disclosure.draw_with(engine, &ctx, x, y, w, "高级", "展开", 104.0,
    |engine, ctx, area| { /* 子控件/Text */ });
```

- `GlassCard::draw_with_padding(..., padding, content)` 可定制内边距；`GlassSectionHeader` 仍是纯标题绘制（可置于卡片内容中）。
- `GlassDisclosureGroup::draw` / `GlassSheet::draw` / `GlassCard::draw` 旧入口保留；旧字符串/文本重载仍走各自独立的带 clip + opacity layer 的 D2D 文本路径，不委托给新的可组合闭包。

### 7.1 可定制 Sheet 操作区与 Popover 内容闭包

```rust
use glass_ui::{GlassPopover, GlassSheet, SheetOptions};

let opts = SheetOptions::new("新建任务", "填写后点击创建", 440.0, 280.0)
    .confirm_label("创建")
    .cancel_label("稍后再说")
    .confirm_enabled(!title.is_empty());
let frame = GlassSheet::draw_options(engine, &ctx, win_w, win_h, opts, anim, |engine, ctx, area| {
    // 可放 Text / 原始绘制，也可以嵌套普通玻璃控件（backbuffer 会话会被引用计数）。
    // 此闭包内无 active D2D：标准玻璃控件（含自动反色按钮）直接调用即可；raw 绘制请自包 begin_d2d/end_d2d。
});
if clicked(frame.confirm) && frame.confirm_enabled { /* 确认 */ }

let pop = GlassPopover::draw_with_content(
    engine, &ctx, anchor_rect, 280.0, 180.0, "筛选", anim,
    |engine, ctx, area| { /* 任意 Popover 内容 */ },
);
// anim_progress <= 0.004 时 frame 为 Default；其余进度都会返回本帧几何。
// 但内容闭包仅在 progress >= CONTENT_REVEAL_THRESHOLD (0.995) 时被调用（此时无 active D2D、无 clip）。
```

- `SheetOptions` 字段：`title, subtitle, width, height, cancel_label, confirm_label, cancel_enabled, confirm_enabled, show_actions`；builder 方法同名。默认操作按钮文案为“取消/完成”，均启用，`show_actions=true`。
- `GlassSheet::draw_options<F>(engine, ctx, win_w, win_h, options, anim_progress, content) -> SheetFrame`。
- `SheetFrame { cancel, confirm, sheet, content, cancel_enabled, confirm_enabled }`；禁用按钮以 42% 透明弱化绘制，但库不拦截点击，宿主必须检查 `*_enabled`。`show_actions(false)` 时两个 action rect 为空、enabled=false，内容区高度增加。
- `GlassPopover::draw_with_content<F>(engine, ctx, anchor, width, height, title, anim_progress, content) -> PopoverFrame`。
- `PopoverFrame { panel, content, title }`；`panel` 是当前动画帧的实际绘制矩形。`title` 为空/纯空白时隐藏标题条，`title` 为空矩形，内容区扩展到 `panel.y+14`。旧 `GlassPopover::draw(title, body, anim)` 保留旧像素行为（空标题仍有标题条）。

## 8. 图标、文本、布局、滚动、焦点、输入（P1）

### 8.1 图标

- 新增内置：`Icon::Lock`、`Icon::Gear`、`Icon::SidebarLeft`、`Icon::SidebarRight`，以及业务常用 `Icon::Wallet`、`CreditCard`、`Calendar`、`Tag`、`Flag`、`Filter`、`Sort`、`TrendUp`、`TrendDown`、`PieChart`；`SidebarToggleCapsule` 已改用 `SidebarLeft`。示例目录的“锁定组件位置”使用 `Lock`。
- 自定义路径：

```rust
use glass_ui::{Icon, IconPath, IconPathCommand};
static HEART_PLUS: IconPath = IconPath::new(&[
    IconPathCommand::MoveTo(0.0, 0.2),
    IconPathCommand::LineTo(0.0, 0.8),
    IconPathCommand::LineTo(0.8, 0.8),
]);
let icon = Icon::Custom(&HEART_PLUS);

// 填充路径（忽略 stroke_w，使用 FillGeometry）：
static FILLED_BADGE: IconPath = IconPath::filled(&[
    IconPathCommand::MoveTo(-0.8, 0.0),
    IconPathCommand::LineTo(0.0, -0.8),
    IconPathCommand::LineTo(0.8, 0.0),
    IconPathCommand::LineTo(0.0, 0.8),
    IconPathCommand::Close,
]);
let filled = Icon::Custom(&FILLED_BADGE);
```

坐标归一化到 `-1.0..=1.0`（按目标 size 缩放）；支持 `MoveTo/LineTo/CubicTo/Close`；`IconPath::new` 圆头描边、`IconPath::filled` 填充。`IconPath` 的相等比较按静态路径地址；其 `fill` 字段私有，请用构造器（结构体字面量写法不再兼容）。

### 8.2 文本

```rust
use glass_ui::{Text, measure_text, truncate_text, TextMetrics};
let text = Text::new("较长的说明文本")   // 默认 14.4dp Medium（TypeScale::body_dp()，随全局 UI 缩放）
    .size(16.0).weight(FontWeight::SemiBold).color(ctx.txt_secondary())
    .leading().middle()          // centered()/trailing()/top()/bottom()/align(...)
    .wrap(true).max_lines(2).truncate(true);
let m: TextMetrics = text.measure(engine, 220.0); // width/height/line_count
let used_h = text.draw_auto_height(engine, x, y, 220.0);
text.draw(engine, rect);       // 需要已激活的 D2D 层
let short = truncate_text(engine, "很长的标题", 120.0, 12.0, weight); // 二分测量 + …
```

`FontWeight` 枚举：`Thin, ExtraLight, Light, Regular, Medium, SemiBold, Bold, ExtraBold, Black, ExtraBlack`；`Text::weight<W: Into<FontWeight>>` 同时接受 `FontWeight` 与旧的 `DWRITE_FONT_WEIGHT`，另有 `weight_dw(DWRITE_FONT_WEIGHT)`。`From<DWRITE_FONT_WEIGHT>` 将非标准数值映射到最近档位。`measure_text_weighted` / `truncate_text_weighted` 接受 `FontWeight`；旧 `measure_text` / `truncate_text` 保持 DirectWrite 参数兼容。

`Text::draw` / `draw_auto_height` 不自行开启 D2D，遵循当前活动层（与 `fill_rect`/`draw_text` 相同）。`max_lines` 目前通过布局最大高度 + DirectWrite 省略号实现，高度以字号 1.34 倍估算。

### 8.3 布局

```rust
use glass_core::{StackAlign, StackBuilder, Rect};
let rects = StackBuilder::hstack(10.0)
    .child(40.0, 22.0)                 // 固有尺寸
    .flexible(80.0, 22.0, 1.0)         // 最小尺寸 + 弹性权重
    .flexible(80.0, 22.0, 2.0)
    .main_align(StackAlign::Center)
    .cross_align(StackAlign::Stretch)
    .layout(Rect::new(0.0, 0.0, 400.0, 44.0));
```

`StackBuilder` 先按子项固有/最小尺寸求和，再把主轴剩余空间按 grow 权重分配；支持主轴 Start/Center/End（Space-between 仍由旧 `StackLayout::hstack/vstack` 或手动计算）与交叉轴 Start/Center/End/Stretch。`Size`、`StackChild` 也已导出。

### 8.4 滚动与虚拟网格

- `ScrollViewState`：`set_metrics(viewport_h, content_h)`（仅保留速度；无滚动空间时才清）、`set_viewport_height`、`set_content_height`、`reset_metrics(vp, content)`（显式清零速度）、`scroll_to`、`scroll_by`、`handle_wheel(wheel_delta, step_dp)`（正 wheel = 向下揭示后续内容；Win32 `WM_MOUSEWHEEL` 需将 wheel delta 取反后传入）、`begin_drag(y)`、`drag_to(y, dt)`、`end_drag()`、`step(dt)`；`content_rect(viewport)`、`visible_range(row_h, gap_y, row_count)`。内部包含 `pub scrollbar: ScrollbarState`；惯性减速度 `SCROLL_DECELERATION`，最大速度 `SCROLL_MAX_VELOCITY`。
- `GlassScrollView::draw(engine, ctx, viewport, &mut state, |engine, content_rect| { /* 原始绘制 */ })` 会裁剪内容并调用 `GlassScrollbar::draw`。**注意**：闭包处于库自开的 backbuffer D2D 会话中，raw 绘制安全；再嵌套 backbuffer 玻璃控件虽不会被阶段守卫拒绝，但其 3D 合成可能打破当前 clip/layer，因此完整组件树请自行用 `state.content_rect(viewport)` 分层渲染后单独调用 `GlassScrollbar::draw`；会切 offscreen/调用 overlay/blur_pass 的控件在闭包内会明确 panic。
- `GlassVirtualGrid::visible_row_range(scroll_y, viewport_h, row_h, gap_y, row_count) -> Range<usize>`：统一行虚拟化范围（含一行 overscan）。列级 `visible_cells` 仍保留。

### 8.5 焦点与输入法

- `FocusChain`: `new(ids)`、`focus(id)`、`focus_id(id) -> bool`（鼠标点击同步）、`set_ids(Vec<u32>)`、`move_next(reverse)`、`handle_key(FocusKey::{Tab, ShiftTab, Home, End}) -> Option<u32>`。宿主在 `WM_KEYDOWN` 调用 `handle_key` 并消费按键即可接管 Tab 遍历；`FocusKey` 不读取键盘状态，SHIFT 判定仍由宿主提供。
- `InputSession`：`new(dpi_scale)`、`set_focus(Option<u32>)`、`has_focus()`、`handle_char(state, ch, multiline)`、`handle_key(state, hwnd, InputKey, ctrl, shift, multiline)`、`handle_vk(state, hwnd, vk, ctrl, shift, multiline)`（自动映射 VK_BACK/DELETE/方向/Home/End/Return）、`InputKey::from_vk(vk)`、`handle_ctrl_key(state, hwnd, 'a'|'c'|'x'|'v')`、`handle_ime_start(state, hwnd)`、`handle_ime_composition(hwnd, state, flags)`、`handle_ime_end(state)`、`sync_candidate(hwnd, state)`。
- 窗口过程仍必须把 `WM_CHAR/WM_KEYDOWN/WM_IME_*` 转发给 session（库不能替宿主拥有窗口过程），但字符插入、光标/选区、剪贴板、IME preedit/result、UTF-16 光标到字符数换算及候选窗定位均由 session 封装。`sync_candidate` 在 `state.last_caret_dp` 改变时调用 `position_ime_candidate`。

## 9. 统一 Response / 选项构建器（P2 起步）

```rust
use glass_ui::{ButtonOptions, GlassButton, GlassButtonStyle, Icon, Response};
let r: Response = GlassButton::draw_with(engine, &ctx, rect,
    ButtonOptions::new("保存").icon(Icon::Check).style(GlassButtonStyle::Prominent).hovered(hovered));
// Response { rect, hovered, pressed, clicked, changed }; clicked/changed 由宿主输入处理填入
```

- `Response` 统一 `rect / hovered / pressed / clicked / changed`，`hit(x, y)` 可直接做命中。
- `ButtonOptions` 与 `IconButtonOptions` 覆盖按钮/图标按钮的位置参数；`GlassButton::draw_with` / `GlassIconButton::draw_with` 返回 `Response`。禁用态（已按 §14.3 / 源码修正）：`enabled(false)` 且 `hide_when_disabled == false`（默认）时仍以 `opacity * disabled_opacity`（默认 `0.42`）**弱化绘制**，不响应 hover/press；只有 `hide_when_disabled(true)` 才跳过绘制。两种情况下 `Response` 都返回 `hovered=false, pressed=false`。
- `GlassToolbar::draw_frame(engine, ctx, rect, items, show_dividers) -> ToolbarFrame { bar, items: Vec<Rect> }` 返回真实命中槽位；`measure_items(bar, count)` 可用于预布局。旧 `GlassToolbar::draw` 签名保留。
- `GlassEngine::capture_after_present(&mut self, path, vsync) -> Result<()>`：先拷贝当前 backbuffer 到 staging，再 present，最后写 PNG；单帧状态变化后无需“渲染两帧”。旧 `capture_png(&self, path)` 仍可用，但在 active D2D 会话中会 panic。
- **尚未全量迁移**：其余组件仍保留位置参数或新旧并存签名；这是 P2 的后续工作，不应误认为全库已统一。

## 10. 验收命令与已知边界

```powershell
cd C:\Users\25659\Desktop\Project\GlassUI\windows
cargo test -p glass-core -p glass-ui -p glass-win --lib --tests
cargo build -p glass-demo
.\target\debug\glass-demo.exe --shot ..\audit-smoke.png --page 1   # 声明式展示台「组件库」页（四页 + 5 单测，见 GLASSUI_DECLARATIVE.md §12）
```

已覆盖的自动化测试：ChromeMetrics 几何（含 with_history_nav）、D2D 阶段状态机（offscreen 拒绝切换 + backbuffer 嵌套计数 + blur_pass 录制期拒绝）、侧栏选项/布局、状态隐式弹簧（含 Overlay/CheckboxState）、滚动/惯性/可见行、FocusChain 键盘路由、InputSession 字符/按键/VK 映射/IME 结束、Sheet/Popover 选项与几何及内容阈值、IconPath 填充/描边、FontWeight 映射、Text 默认值与 builder、Toolbar 槽位、公共声明式 API 集成测试、模糊金字塔 scissor 与 clip 栈交互（`clip_tests` 5 项）、HLSL 共享段字节一致性（2 项）。当前实测（`cargo test --workspace --no-fail-fast`，见 §15.7 末尾）：glass-core **21**、glass-ui 单测 **110** + 集成 1 + doctest 1（4 ignored）、glass-win **12**（另 1 个需 GPU 的 ignored）、glass-view 94（13 单元〔含 5 个 `shell.rs` 单测〕+ 22 declarative + 5 finalizer + 17 interaction + 14 limits + 8 polish + 14 shell + 1 uia，另 2 个 doctest ignored）、glass-starter **5**（`model::tests::*`：声明式模板的纯逻辑单元测试）、glass-demo **5**（`data::tests::*`：声明式展示应用的页面 / CLI / 过滤 / 活动 / 图表纯逻辑单测），合计 **264 passed / 7 ignored / 0 failed**（`glass-demo` 声明式重做后实测；含标准窗口外壳 `window_shell` 批次与 `glass-demo` 重做新增项）；`cargo build -p glass-demo -p glass-starter -p glass-view-demo` 与各 demo/starter `--shot` 均退出码 0。

**当前为两层架构**（2026-12-31）：

- **立即模式底层（本文档主体）**：`glass-core` + `glass-win` + `glass-ui`。`glass-ui` 是立即模式组件库：`GlassContext` 仍由调用方显式传参，布局只提供数学容器（`StackBuilder` 等）不自动随视图树重排；控件由宿主手写命中与事件路由；只有 Toggle/Slider/Segmented/Disclosure/Overlay/Checkbox 六类状态对象内置隐式动画（后两类尚未绑定到各自 draw）。这一层**没有**通用 `View` trait 或 retained 树——它们属于下一层；原立即模式 `glass-demo` 调试陈列馆已删除，`glass-demo` 现在是纯 `glass-view` 的声明式展示应用（见 `GLASSUI_DECLARATIVE.md` §12），立即模式能力只在 `glass-view` 内部复用或需要自定义绘制时直接使用。
- **声明式视图层**（[docs/GLASSUI_DECLARATIVE.md](GLASSUI_DECLARATIVE.md)）：`glass-view` 提供 retained `Element` 树、`App::body`、`State/Binding` 驱动的 keyed diff、自动布局 / 命中 / 动画 / 焦点 / 文本输入与 IME、内置 `.alert` / `.action_sheet` / `.sheet` / `.popover` / `.menu` / `.toast` / `.tooltip` 与 UIA provider，`glass_view::host` 提供完整 Win32 宿主；`glass-view-demo` 是声明式示例。新应用首选 `glass-view`；需要直接控制 D3D/D2D 阶段或复用既有立即模式组件时使用本文档 API。

跨端总映射见 [GLASSUI_SWIFTUI27.md](GLASSUI_SWIFTUI27.md)；光学与角色 token 见 `glass-core/src/tokens.rs`、`theme.rs`。

## 11. GlassUI Starter（官方声明式模板）

`windows/glass-starter` 是**官方 `glass-view` 声明式应用模板**——新应用从这里开始（不是立即模式模板）。它只依赖 `glass-view`（`Cargo.toml` 仅 `glass-view = { path = "../glass-view" }`），`src` 里没有 `glass_ui` / `glass_win` / `windows::` 引用，也没有手算 `Rect` / `hit_test` / `begin_d2d` / `present`；宿主（无边框 DComp 窗口、DWM 圆角、拖拽 / 缩放、DPI、消息循环、IME、UIA、`--shot` 脚本回放）全部由 `glass_view::host` 提供。旧的立即模式 starter（`host.rs` 529 行 / `app.rs` 1291 行 / `blank.rs` 267 行）已整体删除。

**骨架 = 标准窗口外壳 `window_shell(SidebarSpec, detail)`**（`glass-view` 声明式原语，新应用标准形态）：左侧**贴窗口左缘、通栏全高的高浓度玻璃侧栏**（`GlassSurfaceRole::Sidebar`：`--shot`/无实时镜头时为 macOS 实底 `#ECEEF2` / `#15161A`；交互窗口里宿主 `SidebarLiquid` 实时透镜就绪时叠加 75–85% 浓 veil；无圆角 / 无外边距 / 无悬浮阴影）——顶部 52dp 为 macOS 27 三色交通灯（`TrafficLights`，红=关闭 / 黄=最小化 / 绿=缩放切换）+ 侧栏切换胶囊（`SidebarToggleCapsule`，点击 / `Ctrl+B` 折叠展开、宽度弹簧）+ 品牌标题 + 分组标题 + 导航行（图标 / 标题 / 计数 badge / 选中胶囊弹簧 / hover / `on_select`）；**默认不声明 footer**（侧栏底部是连续的侧栏玻璃；需要底部固定提示 / 状态时自己加可选的 `.footer(title, subtitle)`）；右侧 `detail` 为任意声明式 `Element` 树，填满剩余宽度。**`window_shell` 用于窗口骨架；内容卡片用纯色 `card(..)`；悬浮 chrome / 浮层用 `glass_panel(..)`**（旧名 `panel(..)` 已删除；悬浮淡玻璃 + 圆角 + 阴影）。旧 starter 用 `panel(role: Sidebar)` 凑的"悬浮圆角侧栏"已移除。

```rust
// src/app.rs（body 末尾）—— 标准窗口外壳
let detail = match self.page.get() { Page::Blank => pages::blank_page(cx), Page::Tasks => pages::tasks_page(self, cx), Page::Prefs => pages::prefs_page(self, cx) };
let root = window_shell(pages::sidebar_spec(self), detail);   // 左：停靠浓玻璃侧栏 + chrome；右：detail
pages::with_dialogs(root, self, cx.dark())
```

```rust
// src/main.rs（24 行）—— 一行式启动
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

| 文件 | 行数 | 职责 |
| --- | ---: | --- |
| `src/main.rs` | 24 | 模块声明 + 一行 `host::launch::<app::StarterApp>`；文件头列出宿主级 / 应用级参数 |
| `src/app.rs` | 114 | `StarterApp` 的 `State` 字段（`cx.use_state` + `model::parse_startup(cx.args())`）、`App::body`（`flash → cx.toast` / `theme → cx.set_dark` / detail 页面分发 → `window_shell(pages::sidebar_spec(self), detail)` → `with_dialogs`）、`App::on_key`（`Ctrl+N` 打开新建任务 Sheet） |
| `src/pages.rs` | 447 | 纯函数页面：`sidebar_spec`（`SidebarSpec`：品牌标题 `GlassUI` + 导航〔任务清单带未完成数 badge / 偏好 / 空白模板〕+ `active`，默认不声明 footer）、`chrome_inset`（侧栏折叠时标题栏让开窗口左上角 chrome 的 124dp 前导缩进）、`tasks_page` / `prefs_page` / `blank_page`（detail 三页，各带 52dp 标题栏）/ `with_dialogs`（`.sheet` + `.alert`） |
| `src/model.rs` | 227 | 纯逻辑：`Task` / `seed_tasks` / `add_task`（空标题拒绝）/ `set_done` / `remove_task` / `clear_done` / `stats` / `visible`（过滤 + 显示已完成）/ `priority_of` / `parse_page` / `parse_startup` + 5 个 `#[cfg(test)]` 单元测试 |

合计 `src` 812 行（含约 90 行单元测试）。

页面与交互（全部由 `State` 驱动、双向绑定）：

- **任务清单页**（`--page 0`，默认）：detail 顶部 52dp 标题栏「任务清单」+「新建任务」（`.sheet`）+「清除已完成」（`.alert`，无已完成项时 `.enabled(false)`）；统计行 + `segmented` 过滤（全部 / 进行中 / 已完成）；快速添加 `text_field` + `+` `icon_button`（`.on_submit_cx` / `.on_click_cx` → `cx.request_focus` + `cx.toast`）；「高级选项」折叠行（`optional` 条件挂载：每周目标 `slider` + `重置示例数据`）；`for_each` 带 key 的任务行（`toggle` 完成态 `Binding::new` + 标题〔完成项变灰〕+ 优先级 `badge` + 删除 `Close` `icon_button`）放在 `scroll_view(...).flex(1.0)`（默认窗口高度约 9 条起出现 overlay thumb，可滚轮 / 拖 thumb）。
- **偏好页**（`--page 1`）：`text_field` 改应用标题（侧栏品牌标题即时生效）、`segmented` 主题（浅色 / 深色 / 跟随系统 → `cx.set_dark`）、`slider` 圆角 0–20 dp（卡片与任务行圆角）、`toggle` 显示已完成（隐藏已完成项）、`toggle` 紧凑模式（行高 46→36、内边距 11→6、行距 8→4）。
- **空白模板页**（`--blank` / `--page blank`）：detail 区域 `rectangle()` 画布 + `.frame().radius(h/2)` 圆形装饰 + 居中 `panel` + 两个 `.on_click_cx(|cx| cx.toast(..))` 按钮，约 30 行，「画布 + 浮层」应用的起点。
- **外壳交互（运行时拥有）**：点侧栏导航行 → 选中胶囊弹簧 + 切页；点切换胶囊 / `Ctrl+B` → 侧栏宽度弹簧 `232 ↔ 0` 折叠 / 展开、detail 随之重排；点交通灯红 / 黄 / 绿 → `WindowAction::{Close, Minimize, Maximize}`（宿主执行 `WM_CLOSE` / `SW_MINIMIZE` / `SW_MAXIMIZE|SW_RESTORE`；`--shot` 只记录不关窗）；侧栏内滚轮 → 导航滚动（溢出时）。侧栏行不是 Element 节点（无 key / Tab 焦点 / UIA 子节点），只支持滚轮滚动；实时液态镜头只在交互窗口 `SidebarLiquid` 就绪时启用（`--shot` 用 macOS 实底侧栏）。
- **浮层**：`.sheet` 新建任务（标题输入 + 优先级 `slider` + 取消 / 添加，空标题禁用「添加」）；`.alert` 清除已完成（Cancel / Destructive「清除」，清完 `toast`）。挂在 `window_shell` 根节点上，Esc 关闭、Tab 限定在浮层内、关闭后焦点还原。

应用级 CLI（`cx.args()` 解析）：`--page 0|1|blank`、`--blank`（等价 `--page blank`，优先）、`--sheet`、`--details`、`--confirm`。宿主级 CLI（`glass_view::host`）：`--shot <png>`、`--dark`、`--size WxH`、`--click x,y`、`--dblclick x,y`、`--drag x1,y1,x2,y2`、`--type <text>`、`--key <combo>`、`--wheel x,y,delta`。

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
```

- 模板说明与「从模板开始写自己的 App」：`windows/glass-starter/README.md`；`preview.png` = `--page 0` 截图（1350×900 RGB / ≈152 KB；侧栏默认无 footer，底部连续）。
- 标准外壳与悬浮面板的分工：**窗口骨架用 `window_shell`**（贴边通高高浓玻璃侧栏 + 交通灯 / 切换胶囊 chrome + detail）；**内容卡片用纯色 `card(..)`**；**悬浮 chrome / 浮层用 `glass_panel(..)`**（悬浮淡玻璃 + 圆角 + 阴影）。见 §16 设计语言。
- 立即模式（`glass-ui` / `glass-win` 阶段 API）最小示例见本文档 §12+ 的组件示例（旧立即模式 `windows/glass-demo` 已删除；`glass-demo` 现为声明式展示应用，见 `GLASSUI_DECLARATIVE.md` §12）；更多声明式原语（`.menu` / `.popover` / `.action_sheet` / `.tooltip` / `text_editor` / `rectangle` + `badge` / 滚动条拖拽）见 `glass-view-demo` 的 `glass-view-shapes` / `glass-view-overlays` / `glass-view-polish` / `glass-view-limits` 示例 bin（`docs/GLASSUI_DECLARATIVE.md` §10）。
- 2026-12-31 晚实测（标准外壳批次）：`cargo test --workspace --no-fail-fast` → **245 passed / 7 ignored / 0 failed**（新增 `glass-view` `tests/shell.rs` 14 个 + `src/shell.rs` 5 个单测）；`cargo build -p glass-starter -p glass-view-demo` 成功；status 截图（`--page 0` / `--page 1` / `--blank` / `--sheet` / `--confirm` / `--dark` / `--click 201,26` 折叠侧栏）全部 exit 0、md5 互异；`--click 116,166`（点导航「偏好」行）与 `--page 1` md5 相同、`--key Ctrl+B` 与 `--click 201,26` md5 相同；`--click 23,26 --click 46,26 --click 69,26`（点三色交通灯）exit 0 且不关窗。

## 12. 通用组合能力增补（Round 2 反馈回流）

### 12.1 任意定位/任意内容的悬浮玻璃面板 `GlassPanel`

```rust
use glass_ui::{GlassPanel, GlassPanelOptions};
use glass_core::{GlassSurfaceRole, Rect};

// 必须在 page 录制已 end_d2d、当前没有 active D2D 的 glass 阶段调用。
let frame = GlassPanel::draw(engine, &ctx, Rect::new(x, y, w, h),
    GlassPanelOptions::new().role(GlassSurfaceRole::Popover).radius(18.0).padding(14.0),
    |engine, role_ctx, content| {
        // 表面已经画完；闭包无 active D2D、无 clip，可直接调用标准玻璃控件。
        // raw fill_rect/draw_text/Text::draw 请自包 engine.begin_d2d(None,None)/end_d2d()。
        GlassButton::draw(engine, role_ctx, content, "按钮", None, GlassButtonStyle::Glass, 1.0, false);
});
// frame = GlassPanelFrame { panel, content, radius }
```

- `GlassPanelOptions`（`Default`：Popover 角色、`radius=None` 用主题角色圆角、阴影开、tint=None 用角色 tint、opacity=1、padding=0）builder：`.role()/.radius()/.show_shadow()/.tint()/.opacity()/.padding()`。
- 入口断言无 active D2D；内部 `ctx.overlay(engine, role)`、`draw_glass_dp_alpha`；opacity<=0.002 时表面与 content 都跳过但仍返回几何。
- 另有 `GlassPanel::draw_with_role(engine, ctx, rect, role, content)`。它不预设侧栏/列表/工具栏结构，可用于自由浮动的侧栏、检查器、工具栏、卡片或地图标牌。
- 它是“单一 role_tmp 顺序模糊”的实现：多个 GlassPanel 顺序调用时后者复用 role_tmp 作为新 backdrop，画面正确；但不支持并发持有各自 backdrop 或把前一个玻璃面板表面合成进下一个 backdrop 的级联玻璃。

### 12.2 Popover 方位/避让与 Slider 格式

```rust
use glass_ui::{GlassPopover, PopoverPlacement};
let frame = GlassPopover::draw_with_content_placed(
    engine, &ctx, anchor, 280.0, 220.0, "分类筛选", anim,
    window_bounds, PopoverPlacement::Auto, |engine, ctx, area| { /* 控件 */ });
```

- `PopoverPlacement::{Above, Below, Auto}`（默认 Above）。Auto：上方空间足够优先 Above；不足且下方空间更大时翻到 Below，否则保持 Above；面板最终水平/垂直 clamp 到 `bounds`。细节见 `glass_ui::popovers`。
- 新 API 的箭头会随 Above（底边向下）或 Below（顶边向上）切换；旧 `draw_with_content` 保持旧几何/默认 Above。
- `SliderState::draw_formatted(engine, ctx, rect, label, &|v| format!("..."))`：format 收到 `animated_value()`，仅 label=Some 时调用；旧 `draw` 默认格式不变。

### 12.3 颜色与原始/控件混排助手

- `ColorF::multiply_alpha(f)` 保留 RGB 并把原 alpha 乘以 f；`with_opacity(f)` 是它的别名。**`with_alpha` 仍是设置绝对 alpha**，复用自带 alpha 的颜色时请改用乘法版本。
- `glass_ui::d2d_session(engine, |engine| { /* raw fill/draw_text/Text */ })`：自动 `begin_d2d(None,None)`/`end_d2d`（即使闭包 unwind 也会收尾）；外层若已有 backbuffer 会话会合法嵌套，offscreen 录制中会 panic。
- `glass_ui::raw_then_controls(engine, || { /* raw */ }, || { /* 标准控件 */ })`：要求入口无 active D2D；先执行 raw 会话并关闭，再执行控件闭包（无 active D2D），返回 `(R, C)`。适合 Sheet/Popover/Disclosure 新内容闭包内混排。

### 12.4 图表与分页

- `GlassAreaChart::draw_shared(engine, ctx, rect, &[(&[f32], ColorF)], zero_baseline)`：所有序列共享同一 Y 轴域，`zero_baseline=true` 强制包含 0；沿用旧面积+折线风格，需当前有 active D2D（可用 `d2d_session`）。
- `GlassBarChart::draw_signed(engine, ctx, rect, values, color)`：正负值共用零基线，负值向下；0 不画柱；需 active D2D。旧 `draw` 不变。
- `GlassPagination::page_window(total_pages, current, max_visible) -> Vec<usize>`（真实 0-based 页码窗口）与 `GlassPagination::draw_windowed(engine, ctx, rect, current, total, max_visible) -> (Rect, Rect, Vec<(usize, Rect)>)`；旧 `draw_animated` 不变。
- `GlassSparkline::draw` 的末点 x 改为内缩 3 dp，避免在卡片/裁剪边缘被切半。

### 12.5 搜索与滚动条拖拽

- `SearchFieldFrame { field, clear, clear_enabled }` 与 `GlassSearchField::draw_frame(engine, ctx, rect, state, placeholder, focused, hovered) -> SearchFieldFrame`：value 为空时 `clear_enabled=false`；`frame.handle_clear_click(&mut state, px, py) -> bool` 只会在 enabled 且命中时清空文本，重复调用安全。旧 `draw` 保留。
- `ScrollViewState::{scrollbar_hit(viewport, px, py), begin_scrollbar_drag(viewport, py), drag_scrollbar(py), end_scrollbar_drag()}`：滚动条 thumb 拖拽 1:1、空白轨道翻页 85%（至少 120dp）、无 fling；与内容拖拽互斥。

Round 2 阶段验证（历史归档；当前数字见 §15.7 末尾）：glass-core 15 passed；glass-ui 单测 77 + 集成 1 passed；glass-win 5 passed + 1 个 GPU ignored；`cargo build -p glass-demo -p glass-starter` 与 demo/starter `--shot` 均退出码 0。

## 13. 面板批处理、圆角裁剪、文本增强与命中表（Round 3 反馈回流）

### 13.1 GlassPanel 批量共享模糊与面板级光学

```rust
use glass_ui::{GlassPanel, GlassPanelOptions};
// 每帧每个 role 只 blur 一次：
let layer_ctx = GlassPanel::prepare(engine, &ctx, GlassSurfaceRole::Popover, Some(18.0), Some(1.25));
for panel in panels {
    GlassPanel::draw_prepared(engine, &layer_ctx, panel.rect,
        GlassPanelOptions::new().role(GlassSurfaceRole::Popover).radius(panel.radius).padding(12.0),
        |engine, content_ctx, content| { /* 可组合控件；raw 自包 D2D */ });
}
```

- `GlassPanelOptions` 新增字段：`blur_dp: Option<f32>`、`saturation: Option<f32>`、`glass: Option<LiquidGlass>`，builder `.blur_dp()/.saturation()/.glass()`。`glass` 覆盖面板材质/own_optics，`tint` 与 `glass` 会传播给内容闭包收到的 context（子玻璃控件继承）。
- `GlassPanel::prepare<'a, 'b>(engine: &'b GlassEngine, ctx: &GlassContext<'a>, role, blur_dp, saturation) -> GlassContext<'b> where 'a: 'b`：无 active D2D、执行一次 role blur 到 `role_tmp`，返回 backdrop 指向 `role_tmp` 的 context。
- `GlassPanel::draw_prepared(engine, role_ctx, rect, options, content) -> GlassPanelFrame`：**不 blur/不 overlay**，直接用传入 role_ctx 的 backdrop；`options.blur_dp/saturation` 在 draw_prepared 中被忽略（应传给 prepare）；`options.glass/tint` 生效并传播给内容。
- 旧 `GlassPanel::draw` / `draw_with_role` 保留；`draw` 会先 `prepare` 再 `draw_prepared`，因此单面板也自动支持 `blur_dp/saturation/glass` 覆盖。
- **批处理边界**：`role_tmp` 是单一共享目标。同一批 `layer_ctx` 的所有 `draw_prepared` 完成前，不要再次 `prepare`、调用 `GlassPanel::draw`、`GlassContext::overlay` 或自带 overlay 的浮层，也不要在内容闭包里再画面板，否则 backdrop 会被覆盖。批量面板采样同一份页面模糊，不累积面板之间的玻璃折射。
- `GlassPanelOptions` 增加了公开字段：外部若写出穷举结构体字面量需补字段（建议 `GlassPanelOptions::new()`/`..Default::default()` + builder）。

### 13.2 圆角裁剪与文本 Halo/旋转

```rust
use glass_ui::{rounded_clip, Text, FontWeight};
rounded_clip(engine, rect, 18.0, || { /* 需要 active D2D 的 raw 内容 */ });
Text::new("清水河校区").size(16.0).weight(FontWeight::Bold)
    .rotation_deg(-18.0).halo(ColorF::WHITE, 1.5).draw(engine, label_rect);
```

- `rounded_clip<R>(engine, rect, radius, f) -> R`：要求当前有 active D2D；用 D2D rounded-rectangle 几何作为 layer 掩码裁剪 f 内的 raw 绘制并自动 PopLayer（unwind 也恢复）；空 rect 不裁剪；radius<=0/NaN 用轴对齐矩形掩码；geometry/layer 创建失败退化为不裁剪。会创建额外离屏 surface，有性能成本。`rounded_clip_radius(rect, radius)` 提供夹紧后的半径。
- `Text::halo(color, radius)`：先用 halo 色在 8 个方向偏移绘制，再画正常色；`Text::rotation_deg(angle)`：绕 rect 中心旋转（正值屏幕顺时针），保留并恢复外部设备变换。`measure`/`truncate` 不受旋转与 halo 影响。

### 13.3 通用命中表与新增图标

- `HitMap<T: Copy>`：`new/clear/push(rect, id)/hit(x, y) -> Option<T>/remove(id) where T: PartialEq/retain(fn)/len/is_empty`。后 push 的区域优先命中（适合模态/浮层在上）；零/负面积与 NaN 区域不命中；`Rect::contains` 语义（含右下边界）。
- 新增内置图标：`Icon::{Map, Location, Briefcase, Pin, Bus, Bag, Cloud, Compass}`。

Round 3 阶段验证（历史归档；当前数字见 §15.7 末尾）：glass-core 15；glass-ui 单测 89 + 集成 1；glass-win 5 + 1 ignored；demo/starter `--shot` 退出码 0。

## 14. 第 4 轮反馈后的最终通用增补（冻结前）

### 14.1 可信截图与 content_ready

- Starter 的 `--shot` 现在走：暖帧渲染 → 最终帧 `render_without_present` → `engine.capture_after_present(path, false)`。需要截图动态交互后的最终帧时，请使用同样的“最后一帧不 present，再 capture_after_present”（引擎先拷贝当前 backbuffer 到 staging，再 present，再写 PNG）。`capture_png` 在 present 之后可能拿到 flip-discard 回收缓冲/旧帧；demo 的旧 `--shot` 仍用两帧静态渲染 + capture_png（仅因两帧相同而正确）。
- `SheetFrame` 与 `PopoverFrame` 新增 `pub content_ready: bool`（`Default=false`）：本帧是否达到 `CONTENT_REVEAL_THRESHOLD`（0.995）并调用了内容闭包。低于阈值时仍返回本帧几何，但 `content_ready=false`；宿主应使用该标志决定是否把内容子控件的热区纳入命中，避免进入动画期间的“空内容/误关闭”。

### 14.2 Tooltip 方位/边界/精确测量

```rust
use glass_ui::{GlassTooltip, PopoverPlacement};
let (tw, th) = GlassTooltip::measure_text(engine, "导出为 SVG");
GlassTooltip::draw_placed(engine, &ctx, anchor_x, anchor_y, "导出为 SVG", opacity, window_bounds, PopoverPlacement::Auto);
```

- `GlassTooltip::measure_text(engine, text) -> (f32, f32)`：用 DirectWrite `Text::measure` 真测量（10.5dp Medium，宽 +24，clamp 64..320，高 28）；旧 `measure(text)` 是字符数估算（64..260），保留但新代码应使用 `measure_text`。
- `GlassTooltip::draw_placed(engine, ctx, anchor_x, anchor_y, text, opacity, bounds, placement)`：Above/Below/Auto；Auto 在上方空间不足且下方更大时翻到下方；水平居中并 clamp 到 bounds，垂直 clamp 到 bounds；使用精确测量宽度。旧 `draw` 固定向上行为不变。

### 14.3 新增图标、颜色工具、按钮禁用态

- 新增设计/文件图标：`Icon::{Cursor, Undo, Redo, Rectangle, Circle, Text, Sticky, Line, Image, Layers, Frame, Hand}`（`Grid` 已有）。
- `ColorF` 新增：`parse_css(&str) -> Option<ColorF>`（可选 `#`，支持 `#RGB` / `#RRGGBB` / `#RRGGBBAA`，8 位按 alpha 在最后的 RRGGBBAA；容忍空白与大小写）、`to_hex_string() -> String`（`#RRGGBB` 大写）、`mix(other, t)`（RGBA 线性混合，t clamp 0..1）、`lighten(amount)`、`darken(amount)`（RGB 向白/黑插值、保留 alpha）。
- `ButtonOptions` 新增 `disabled_opacity: f32`（默认 0.42）与 `hide_when_disabled: bool`（默认 false）及 builder。`GlassButton::draw_with` 在禁用且未隐藏时以 `opacity * disabled_opacity` 弱化绘制，返回 `hovered=false/pressed=false`；`hide_when_disabled(true)` 才保持旧跳过。
- Starter 结构更新（Round 3 之后的行数见 §11 与 §15.6；历史：旧立即模式 starter，2026-12-31 晚已改写为 `glass-view` 声明式模板，见 §11）：`--shot` 采用可信单帧流程；`--blank` 空白模板页与 `WM_MOUSEWHEEL` 转发见 §15。

Round 4 阶段验证（历史归档；当前数字见 §15.7 末尾）：glass-core 21 passed；glass-ui 单测 95 + 集成 1 passed；glass-win 5 passed + 1 GPU ignored；共 122 passed / 1 ignored / 0 failed；demo、starter（含 `--sheet`）`--shot` 退出码 0。

## 15. 第 5 轮反馈修复（Round3_components 命中几何 / 卡片组合 / 按钮定制 / 模板）

本轮只做**新增**：旧公开签名全部保留。注意 `ButtonOptions`、`IconButtonOptions` 各新增了公开字段，外部若写穷举结构体字面量需补字段（请用 `ButtonOptions::new(..)` / `IconButtonOptions::new(..)` + builder）；`SearchFieldFrame` 保持原三字段（文本区几何改用 `content_rect()` / `font_size()` 方法，旧 `text()` 保留为 `content_rect()` 的别名；外部三字段字面量仍可编译）。新名字均已从 `glass_ui` crate 根导出。

### 15.1 命中几何纯函数（与绘制共用同一公式）

```rust
use glass_core::Rect;
use glass_ui::{GlassPicker, GlassSearchField, SegmentedState, TextInputState};

// 1) Segmented：layout() 阶段即可拿到每段命中矩形（draw 内部用同一函数填 out_rects）
let cells: Vec<Rect> = SegmentedState::cell_rects(track, labels.len());
// 等价：GlassSegmentedPicker::cell_rects(track, count)
if let Some(i) = cells.iter().position(|r| r.contains(px, py)) { state.select(i); }

// 2) SearchField：不依赖 draw 的 frame；点击文本区可直接定位光标
let mut frame = GlassSearchField::frame(search_rect);           // 空/空闲，clear_enabled=false
frame = frame.with_state(&search_state);                        // 按 value 刷新 clear_enabled
// 或：GlassSearchField::frame_for(search_rect, &search_state)
if frame.clear.contains(px, py) { /* frame.handle_clear_click(&mut state, px, py) */ }
if frame.content_rect().contains(px, py) {                      // 文本区内区 Rect（旧名 text() 是它的别名）
    // 注意：hit_test_click 必须传入 &GlassEngine（内部用 DirectWrite 测量做命中），
    // 指针路由层必须能拿到引擎；拿不到引擎时只能聚焦输入框，不能定位光标。
    search_state.hit_test_click(engine, frame.content_rect(), px, frame.font_size());
}

// 3) Picker 菜单：未缩放 base + 各行绝对命中矩形（draw_menu_aligned 画的是同一 base）
let menu = GlassPicker::menu_frame(trigger_rect, &options, selected);
let clicked = menu.items.iter().position(|r| r.contains(px, py));
```

- `GlassSegmentedPicker::cell_rects(track: Rect, count: usize) -> Vec<Rect>` 与 `SegmentedState::cell_rects(track: Rect, count: usize) -> Vec<Rect>`：`count == 0` 返回空 vec；否则每格 `(track.x + 3 + i * (track.w - 6) / count, track.y + 3, (track.w - 6) / count, track.h - 6)`。`GlassSegmentedPicker::draw` / `SegmentedState::draw` 的 `out_rects`、滑块 thumb 与标签位置全部来自 `cell_rects`；不受 label 长度影响。
- `SearchFieldFrame` 保持历史三字段 `field: Rect`、`clear: Rect`、`clear_enabled: bool`（外部结构体字面量 / 模式匹配仍源码兼容）；文本区内区几何通过方法暴露：`frame.content_rect() -> Rect`（首选名，返回文本区 `Rect`，**不是**文本内容/`&str`）、`frame.text() -> Rect`（`content_rect()` 的向后兼容别名，二者逐位相等）、`frame.font_size() -> f32`（`pub const SEARCH_FIELD_FONT_SIZE: f32 = 12.0`）。构造：`SearchFieldFrame::layout(rect) -> SearchFieldFrame`（空闲态）、`SearchFieldFrame::with_state(self, state: &TextInputState) -> SearchFieldFrame`（按 `!state.value.is_empty()` 刷新 `clear_enabled`）、`GlassSearchField::frame(rect) -> SearchFieldFrame`、`GlassSearchField::frame_for(rect, state) -> SearchFieldFrame`。纯函数 `SearchFieldFrame::clear_rect(rect) -> Rect`、`SearchFieldFrame::text_rect(rect, clear_enabled, has_preedit) -> Rect` 是唯一公式，`draw_inner` 与 `layout`/`text()` 都走它们：`text = (x + 34, y, max(w - 34 - right_pad, 16), h)`，`right_pad` 在 `clear_enabled || has_preedit` 时为 34，否则 14；`clear = (right - 28, center_y - 10, 20, 20)`。`frame.content_rect()` 与 `frame.text()` 都返回 `text_rect(field, clear_enabled, false)`。说明：IME preedit 且已提交文本为空时，`frame.text()` 宽度按空闲态（右留白 14），与 `draw_inner` 实际绘制的窄 20 dp 矩形仅宽度不同，`x`/`y`/`h` 一致，用于 `hit_test_click` 定位光标仍然准确；要精确绘制宽度用 `SearchFieldFrame::text_rect(frame.field, frame.clear_enabled, !state.ime_composition.is_empty())`。**未采纳**反馈里“给 `SearchFieldFrame` 增加 `pub text` / `pub font_size` 字段”的字面方案：Round3_components 回归工程在 `app.rs` 里用三字段字面量构造 `SearchFieldFrame`，加字段会导致其无法编译；因此改为同名方法暴露。
- `TextInputState::hit_test_click(&mut self, engine: &GlassEngine, text_rect: Rect, px: f32, font_size: f32)` **硬依赖 `&GlassEngine`**：内部调用 `engine.text_layout`（DirectWrite）测量点击位置对应的 UTF-16 偏移，再换算成字符下标；本轮**没有**提供引擎无关入口（如 `GlassSearchField::click_caret(&mut state, frame, x)`）。因此指针路由层必须能拿到 `&GlassEngine` 并向下透传（例如新增 `pointer_down_with_engine(&mut self, engine: &GlassEngine, x, y)`，旧的无引擎 `pointer_down` 保留但只做聚焦）；拿不到引擎时只能聚焦输入框（`InputSession::set_focus(Some(id))`），**不能**把光标定位到点击处。也正因如此，纯逻辑、无 GPU 的合成自检覆盖不了点击定位，要验证需像 `--selftest` 那样创建隐藏窗口 + 引擎。列为遗留边界（见 §15.7）。
- `PickerMenuFrame { pub base: Rect, pub items: Vec<Rect> }`；`GlassPicker::menu_frame(anchor: Rect, options: &[&str], selected_idx: usize) -> PickerMenuFrame`。`base = (anchor.x, anchor.center_y() - sel_center_offset, max(anchor.w, 164), n*32 + 12)`，`items[i]` 是 `base` 内 6 dp 内边距、32 dp 行高、宽 `max(base.w - 12, 20)` 的绝对矩形；`selected_idx` 越界夹到 `0..=n-1`（空 `options` 时 `items` 为空、`base.h = 12`、`base.y = anchor.center_y() - 22`）。`measure` 与 `draw_menu_aligned`（缩放动画围绕 `base`）都走同一公式。

### 15.2 `GlassCard::draw_composable`（卡片内可放玻璃控件）

```rust
use glass_ui::{d2d_session, GlassButton, GlassCard, GlassIconButton, ButtonOptions, Icon, IconButtonOptions};

// 入口必须在无 active D2D 的 glass 阶段（与 GlassPanel 相同）。返回内容区 Rect。
let inner = GlassCard::draw_composable(engine, &ctx, card_rect, 16.0, 16.0, |engine, ictx, inner| {
    // 闭包无 active D2D、无 clip：可直接调用玻璃控件
    let r = GlassButton::draw_with(engine, ictx, Rect::new(inner.x, inner.y, inner.w, 34.0),
        ButtonOptions::new("查看指南").icon(Icon::Map).leading_text(true)
            .trailing_icon(Icon::ChevronRight));
    let _ = GlassIconButton::draw_with(engine, ictx, Rect::new(inner.x, inner.y + 44.0, 36.0, 36.0),
        IconButtonOptions::new(Icon::Plus).radius(10.0).icon_size(16.0));
    // raw 绘制自包 d2d_session：
    d2d_session(engine, |engine| { /* Text::draw / fill_* */ });
    let _ = r;
});
// 默认 16 dp padding 的便捷入口：
let inner = GlassCard::draw_composable_default(engine, &ctx, card_rect, 16.0, |engine, ictx, inner| { /* … */ });
```

- 精确签名：`GlassCard::draw_composable<F>(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, radius: f32, padding: f32, content: F) -> Rect where F: FnOnce(&GlassEngine, &GlassContext, Rect)`；`GlassCard::draw_composable_default<F>(engine, ctx, rect, radius, content) -> Rect`（padding = `GlassCard::DEFAULT_CONTENT_PADDING` = 16.0）；`GlassCard::content_rect(rect: Rect, padding: f32) -> Rect`。
- 语义：入口 `assert!(engine.active_d2d_layer().is_none(), "GlassCard::draw_composable must be called with no active Direct2D session: call engine.end_d2d() before drawing a composable card (its content closure also runs outside any Direct2D recording)")`（完整断言文案见 `glass-ui/src/card.rs`；从旧 `draw_with` 迁移时若仍在 `d2d_session` 里调用就会命中此 panic）；先在卡片自己的 D2D 会话里画表面并结束（`d2d_session`），再在无 active D2D、无 clip 下调用 `content`。与 Sheet/Popover/Disclosure 不同，**没有** `CONTENT_REVEAL_THRESHOLD`，每次调用都会执行闭包（卡片本身无进入动画）。
- 旧 `draw_with` / `draw_with_padding` 保持原样（调用方 active D2D 内执行，仅适合 raw/Text 内容）。
- **从旧写法迁移**（旧代码把“raw → 卡片 → raw”整体包在同一个外层 `d2d_session` 里）：

  ```rust
  // 旧：d2d_session(engine, |engine| { raw_before(engine); GlassCard::draw_with(...); raw_after(engine); });
  d2d_session(engine, |engine| { /* 1) 卡片之前的 raw */ });   // 该会话先结束，确保此刻无 active D2D
  let inner = GlassCard::draw_composable(engine, &ctx, card_rect, 16.0, 16.0, |engine, ictx, inner| {
      // 2) 闭包内无 active D2D：玻璃控件直接调；raw 内容自己再包 d2d_session
      GlassButton::draw_with(engine, ictx, /* … */);
      d2d_session(engine, |engine| { /* raw / Text::draw / fill_* */ });
  });
  d2d_session(engine, |engine| { /* 3) 卡片之后的 raw 另起会话，用 inner 定位 */ });
  ```

  要点：外层 `d2d_session` 若原本同时包住卡片前/后的 raw 绘制，必须拆开——卡片之前、闭包之内、卡片之后各自 `d2d_session`；“卡片后的 raw”只能挪到 `GlassCard::draw_composable(...)` 返回之后（不能再留在闭包里靠外层会话续着）。

### 15.3 `GlassIconButton`：显式圆角与图标尺寸

```rust
use glass_ui::{GlassIconButton, Icon, IconButtonOptions};
let resp = GlassIconButton::draw_with(engine, &ctx, rect_44x36,
    IconButtonOptions::new(Icon::Gear)
        .radius(10.0)      // 圆角方形；Some(0.0)=直角，Some(>=min(w,h)/2)=正圆/胶囊
        .icon_size(17.0)   // 默认仍为 15.0 dp；描边宽度按 size/15 等比缩放
        .hovered(hovered));
```

- `IconButtonOptions` 新增字段 `pub radius: Option<f32>`（默认 `None` = 沿用 `Chrome` 角色圆角，输出与旧版逐像素一致）与 `pub icon_size: Option<f32>`（默认 `None` = 15.0 dp）；const builder `.radius(f32)` / `.icon_size(f32)`。`pub const ICON_BUTTON_ICON_SIZE_DP: f32 = 15.0`。
- 纯函数：`icon_button_radius(rect: Rect, radius: f32) -> f32`（夹到 `0..=min(w,h)/2`；空 rect/NaN → 0）、`icon_button_icon_size(size: f32) -> f32`（非正/非有限回退 15.0）。
- 旧 `GlassIconButton::draw(...)` 仍等价于 `radius=None, icon_size=None`，不改签名。本轮**未**新增头像/文字徽标（`label`/`badge`）能力，列为遗留项（见 §15.7）。

### 15.4 `GlassButton`：左对齐行按钮 + 尾部 accessory

```rust
use glass_ui::{ButtonContentAlign, ButtonOptions, GlassButton, GlassButtonStyle, Icon};
let r = GlassButton::draw_with(engine, &ctx, row_rect,
    ButtonOptions::new("收藏的地点")
        .icon(Icon::Map)                       // 左图标（可选）
        .leading_text(true)                    // == .content_align(ButtonContentAlign::Leading)
        .trailing_icon(Icon::ChevronRight)     // 右侧 accessory（可选）
        .style(GlassButtonStyle::Glass)
        .hovered(hovered));
```

- `ButtonOptions` 新增 `pub trailing_icon: Option<Icon>` 与 `pub content_align: ButtonContentAlign`（默认 `None` / `Center`）；const builder `.trailing_icon(Icon)`、`.content_align(ButtonContentAlign)`、`.leading_text(bool)`。默认（Center、无 trailing）输出与旧版逐像素一致。
- `pub enum ButtonContentAlign { Center, Leading }`；`pub struct ButtonContentRects { pub icon: Rect, pub text: Rect, pub trailing: Rect, pub align: ButtonContentAlign }`（无图标时对应字段为 `Rect::default()`，图标盒为 13.5 dp 正方形）；`GlassButton::content_rects(rect: Rect, has_icon: bool, has_trailing: bool, align: ButtonContentAlign) -> ButtonContentRects` 是纯函数，`draw_button_content` 与截图/命中布局共用它：
  - `Center` 无 trailing：无图标 → `text = rect`；有图标 → `text = (x+26, y, max(w-34,0), h)`，图标中心 `(x+16, cy)`（旧行为）。
  - `Center` 有 trailing：`text = (x + (26 或 34), y, max(w - left - 34, 0), h)`，trailing 中心 `(right-16, cy)`。
  - `Leading`：`text = (x + (26 有图标 / 14 无图标), y, max(w - left - (34 有 trailing / 12), 0), h)`，文字左对齐。

### 15.5 宿主职责：`GlassToast` 与 `OverlayState`

- `GlassToast::draw(engine, ctx, base_rect, action_rect, message, action_label, anim_progress)` **只负责绘制**，不返回命中矩形、不监听点击。动作胶囊的 `action_rect` 由宿主布局并传入：宿主在点击路由里自行判断 `action_rect.contains(x, y)`（打开时/淡出期间均可按 `OverlayState::is_visible()` 决定是否拦截），再调用 `overlay.close()`。`anim_progress` 传 `OverlayState::progress()`。
- `OverlayState` 只有开合弹簧：`open/close/toggle/set_open/snap/step(dt)`、`is_open()`（目标逻辑值）、`is_visible()`（`open || progress > 0.004`，**关闭动画期间仍为 `true`**，用于继续绘制淡出帧）、`progress()`。**没有自动关闭计时**：需要 Toast “显示 N 秒后自动关闭”时，宿主自己维护计时器（例如 `toast_timer: f32 = 3.2`，在 `step(dt)` 中递减，到 0 调 `toast_overlay.close()`；重新打开时重置），并在 `step` 返回 `true` 时继续重绘。
- 逃生关闭（Esc）同样归宿主：例如 `Esc` 时若 `toast.is_visible()` 先 `close()`，否则再处理焦点/其他弹层。

### 15.6 Starter：滚轮转发与 `--blank` 空白模板页（历史记录）

> **2026-12-31 晚：`glass-starter` 已整体改写为 `glass-view` 声明式模板**（结构 / 行数 / CLI 见 §11），旧立即模式 `host.rs` / `app.rs` / `blank.rs` 已删除；`--blank` 现由 `pages::blank_page`（`rectangle()` 画布 + 圆形装饰 + 居中 `panel` + `.on_click_cx(|cx| cx.toast(..))` 按钮）实现。以下为旧立即模式实现的存档，仅供查阅：

- 旧 `host.rs` 在 `wnd_proc` 转发 `WM_MOUSEWHEEL`（`delta = ((wparam >> 16) as i16) as f32 / 120.0`，`lParam` 屏幕坐标经 `ScreenToClient` + `dpi_scale` 转成客户区 dp → `AppState::on_wheel`），`--blank` 页用它做画布缩放。
- 旧 `--blank` 进 `src/blank.rs`（267 行）的 `BlankPage`：page 层 raw 画布（细网格 + 随滚轮缩放的圆环）→ `blit_to_backbuffer` → `GlassContext::from_engine` → `GlassPanel` + `GlassButton::draw_with` / 圆角方形 `GlassIconButton::draw_with`。
- 旧 `app.rs` 的 `page_context()` 是 page 层 raw 绘制专用手填上下文；玻璃阶段一律用 `GlassContext::from_engine`。
- 旧行数：`main.rs` 152、`host.rs` 529、`app.rs` 1291、`blank.rs` 267（合计 2239）；现为 `main.rs` 24、`app.rs` 110、`pages.rs` 452、`model.rs` 227（合计 813，见 §11）。

### 15.7 本轮未实现 / 遗留边界

- `GlassSidebar` 仍只提供贴边全高 + offscreen page 形态；**悬浮侧栏**按 §5 用 `GlassPanel` + 组件组合。本轮未新增 `GlassSidebar::draw_on_backbuffer` / `GlassSidebarList`（改动面大、易与 page-only 契约冲突；先以文档明确边界）。
- `SidebarLiquid` live-liquid 仍仅支持贴边全高矩形（见 §5）。
- `GlassIconButton` 的 `label` / 徽标、`GlassAvatarButton` 未实现；头像按钮暂用 `GlassIconButton::draw_with` + `Icon::Custom` 或 `GlassAvatar`（无命中）自行组合。
- `GlassListRow` / `GlassAvatar` / `GlassSearchScopeBar` 等仍为 raw / 无 `Response`；长列表行按钮可先用 `GlassButton::draw_with(...).leading_text(true).trailing_icon(...)`。
- `ToggleState/SegmentedState/GlassSearchField/GlassPicker/GlassToast` 的 draw 仍不统一返回 `Response/Frame`（搜索框/分段/选择器已提供上述纯几何函数作为过渡）。
- `TextInputState::hit_test_click` 仍硬依赖 `&GlassEngine`（DirectWrite 文本测量），未提供引擎无关的点击定位入口（如 `GlassSearchField::click_caret(&mut state, frame, x)`）：指针路由层需能拿到并透传引擎；无引擎时只能聚焦、不能定位光标；无 GPU 的合成自检覆盖不了点击定位（见 §15.1）。`SearchFieldFrame::text()` 的命名歧义已通过新增 `content_rect()`（`text()` 保留为别名）解决，不再列为遗留项。

本轮验证（windows 下，2026-12-31 当前实测）：`cargo test --workspace --no-fail-fast` → 全部通过，**220 passed / 7 ignored / 0 failed**（其中 glass-core 21、glass-ui 110 + 集成 1 + doctest 1、glass-win 12 + 1 ignored、glass-view 75 + 2 doctest ignored；含本轮新增的 12 个纯函数/几何用例，以及 2026-12-31 瘦身阶段新增的 `glass-win` scissor 回归 2 项与 HLSL 字节一致性 2 项）；`cargo build -p glass-starter -p glass-demo -p glass-view-demo` 成功；starter `--shot`（默认页、`--blank`、`--blank --dark`）退出码 0；回归工程 `Test\Round3_components\maps-components` `cargo build` 成功、`--selftest` 32 项全 PASS（新 API 复验后 32/32）、`--shot` 退出码 0。（2026-12-31 晚：`glass-starter` 改写为 `glass-view` 声明式模板后重测 → **226 passed / 7 ignored / 0 failed**，7 个状态 `--shot` 全部 exit 0，见 §11。2026-12-31 深夜：标准窗口外壳 `window_shell` 批次后重测 → **245 passed / 7 ignored / 0 failed**，见 §11 末尾。2026-12-31 收尾：`glass-demo` 重做为纯 `glass-view` 声明式展示应用〔旧立即模式 `main.rs` 2 751 / `app.rs` 2 244 / `scene.rs` 4 179 行已删除；新 `src` 2 467 行 + 5 个 `data::tests` 单测〕后重测 → **264 passed / 7 ignored / 0 failed**，见 `GLASSUI_DECLARATIVE.md` §12。）


---

## 16. 设计语言（Round 7 · SwiftUI 27）：内容纯色 + 玻璃悬浮装饰 + 大图标 / 大文字 / 粗文字 / 顶栏居中

### 16.1 材质克制：嵌入内容面板纯色，玻璃只做悬浮修饰

| 类别 | 表面 | 组件 / API |
| :--- | :--- | :--- |
| 页面内嵌内容（统计卡、表单分节、设置分组、列表分组、嵌套子容器） | **纯色**：亮 `#FFFFFF` / 暗 `#1B1C20` 填充 + hairline `card_border`，**无模糊 / 折射 / 高光** | `glass_ui::GlassCard`（`draw` / `draw_composable*`）；声明式 `card(child)` |
| 悬浮 chrome 与浮层 | **玻璃**：`glass-ui::GlassPanel` / `.role(GlassSurfaceRole)` 统一中性灰 veil（亮 `#F2F2F7` / 暗 `#8E8E8E`，Chrome / ContextMenu / Popover / Modal / Toast / ControlLens / TabBar / Toolbar 同源） | 导航 / 顶栏 / 工具栏 / tab bar、`SmoothGlassPopup`、Popover / ContextMenu / Menu / Sheet / Alert / ActionSheet / Toast / Tooltip、按钮 / 图标按钮 / 分段控件 / 输入框 |
| 交互控件内部 | **不再**套玻璃面板（按钮里只有控件本体；卡片里可以放玻璃控件，但卡片本体保持纯色） | `GlassButton` / `GlassIconButton` / `GlassSegmentedPicker` / `GlassToggle` / 输入框 |

- `glass_ui::GlassCard` 是内容面板的唯一表面；`glass_ui::GlassPanel` 只承担浮动表面。主题值来自 `ThemeConfig::card_bg` / `card_border`（`glass-core/src/theme.rs`）。
- 声明式层：**`card(child)` = 内容卡片（纯色）**，**`glass_panel(child)` = 悬浮玻璃面板**（旧名 `panel(..)` 已删除，无兼容垫片；调用点与示例已全部迁移）。`.role(..) / .shadow(..) / .tint(..)` 只作用于 `glass_panel`，`.radius(..) / .padding(..)` 两者通用。
- 示例应用（`glass-demo` / `glass-starter` / `glass-view-demo`）里，页面内容一律 `card(..)`；`glass_panel(..)` 只保留在 Sheet / Popover 内容、浮动工具栏、材质与光学页的 8 个 `GlassSurfaceRole` 样品与「当前示例」tint 样品上 —— 不再出现「整页大片灰」。

### 16.2 SwiftUI 27 字体 / 图标刻度（`glass_core::{TypeScale, IconScale}`，dp）

> **全局 UI 缩放**：刻度基准整体为原 SwiftUI 27 刻度的 0.9×，记为默认缩放 `1.0`。所有布局 / 绘制通过访问器取值：`TypeScale::body_dp()` 等 = `*_BASE_DP × glass_core::ui_scale()`。调整方式：`glass_core::set_ui_scale(1.1)`（`glass_view::prelude` 也导出 `set_ui_scale` / `ui_scale`；夹在 `0.5..=2.5`）、`AppOptions { ui_scale: Some(1.1), .. }` 或命令行 `--ui-scale 1.1`。描边权重（`IconScale::DEFAULT_STROKE_DP` / `HEAVY_STROKE_DP`，Lucide 格单位）不随缩放——渲染线宽已随字形盒等比缩放；另外 `draw_icon` 对全部 Lucide 图标统一乘 `IconScale::STROKE_BOOST = 1.25`（整体加粗一档：调用点 1.8–1.95 格 → 约 2.25–2.45 格），该系数同样不随 `ui_scale` 缩放。

| 访问器（`ui_scale = 1.0` 时的值） | 值 | 用途 |
| :--- | ---: | :--- |
| `TypeScale::large_title_dp()` | 30.6 | 页面大标题（Bold） |
| `TypeScale::title_dp()` / `title2_dp()` | 25.2 / 19.8 | Sheet / 空状态标题（Bold） |
| `TypeScale::headline_dp()` | 18 | 分节 / 卡片标题（`GlassSectionHeader`、`section_panel`，Bold） |
| `TypeScale::top_bar_title_dp()` | 18 | 顶栏标题（Bold，**水平居中**） |
| `TypeScale::subheadline_dp()` / `body_dp()` | 15.3 / 14.4 | 副标题 / `text(..)` 默认正文 |
| `TypeScale::callout_dp()` | 13.5 | 控件标签：按钮 / 分段 / picker / checkbox / radio / 侧栏行 / toast / 菜单（SemiBold，选中态 Bold） |
| `TypeScale::caption_dp()` / `caption2_dp()` | 11.7 / 10.8 | 说明文字 / 徽标与快捷键 |
| `TypeScale::control_height_dp()` | 34.2 | 按钮 / 分段 / picker / 步进器 / 输入框统一高度（搜索框 40.2） |
| `TypeScale::icon_button_side_dp()` | 34.2 | 图标按钮边长 |
| `TypeScale::top_bar_height_dp()` | 50.4 | `top_bar(..)` 顶栏高度 |
| `IconScale::inline_dp()` | 16.2 | 按钮 / 标签内联图标、`GlassIconButton` 默认字形 |
| `IconScale::toolbar_dp()` | 17.1 | 顶栏 / 工具栏图标 |
| `IconScale::row_dp()` | 16.2 | 列表行 / 侧栏行 leading 图标 |
| `IconScale::large_dp()` | 23.4 | 大图标按钮 / 空状态 |
| `IconScale::button_glyph_dp()` / `button_glyph_box_dp()` | 14.4 / 16.2 | 按钮内字形 / 方形字形盒 |
| `IconScale::default_dp()` | 16.2 | 声明式 `icon(..)` 默认尺寸（调用点描边 1.9 格，绘制时 ×`STROKE_BOOST` 1.25） |

- 默认值：`glass_ui::Text::new` 默认 14.4dp **Medium**；声明式 `text(..)` 默认 14.4dp Medium；`icon(..)` 默认 16.2dp。`*_BASE_DP` 常量仍是公开的基准值（`ui_scale == 1.0`）；旧名 `TypeScale::BODY_DP` 等已改名 `*_BASE_DP`，实时尺寸统一走 `*_dp()` 访问器。`FontWeight` 枚举不变（`FontWeight::default()` 仍为 `Regular`）。
- 顶栏：`glass_view::top_bar(title, leading, trailing)` —— `zstack` 里标题 `.fill()` + `TextAlign::Center` 保证标题**在栏内居中**（不随左右槽位宽度漂移），左右槽位对称贴边（`leading` 左、`trailing` 右）。
- 弹窗 / 菜单：Alert 标题 19.8dp Bold、正文 13.5dp；ActionSheet 同；上下文菜单 13.5dp SemiBold、快捷键 10.8dp、菜单图标 16.2dp；Toast 消息 13.5dp SemiBold、动作 11.7dp SemiBold；Tooltip 11.7dp SemiBold；折叠头高 38dp（固定布局常量，不随缩放）。
- 对比度：纯色卡片上 `text_primary` / `text_secondary` 不变（暗色 `#F5F5F7` / 72% 亮灰次级、亮色 `#111114`），暗色卡片 `#1B1C20` 上正文与粗体标签均可读；灰玻璃（`#8E8E8E` 暗色 veil）上文字仍走 `auto_contrast_foreground`。

### 16.3 变更清单（Round 7）

- 新增 `windows/glass-core/src/type_scale.rs`（`TypeScale` / `IconScale`），`glass_core::*` 与 `glass_view::prelude::*` 均可直接使用。
- `glass-view`：`panel(..)` → `glass_panel(..)`（删除旧名）；新增 `top_bar(..)`；`text(..)` 默认 16dp Medium、`icon(..)` 默认 22dp；控件固有尺寸按 `TypeScale` 重算（按钮 38、图标按钮 38、分段 / picker / 步进器 / 输入 38、搜索 44、checkbox / 单选行 28、折叠头 38、菜单行标签 15dp）。
- `glass-ui`：`GlassCard` 文档改为「唯一内容面板表面」；`GlassSectionHeader` 20dp Bold；`GlassBadge` 12dp；`GlassButton` 标签 15dp SemiBold/Bold、图标框 18dp；`GlassIconButton` 默认图标 20dp；侧栏行 25dp 图标 + 15dp SemiBold/Bold 标签；`GlassEmptyState` 30dp 图标 + 22dp Bold 标题；分段 / picker / checkbox / radio / 输入框标签 15dp SemiBold。
- 示例：`glass-demo` 四页、`glass-starter` 三页、`glass-view-demo` 全部 bin 均已统一使用 `card(..)` + `top_bar(..)` + `TypeScale` / `IconScale`（可通过 `--shot <png>` 实时无头抓帧验收）。

### 16.4 全局 UI 缩放（0.9× 基准，默认缩放 1）

- `windows/glass-core/src/type_scale.rs`：所有 `TypeScale` / `IconScale` 尺寸刻度重定为原值的 0.9×（记为 `*_BASE_DP`，即 `ui_scale() == 1.0` 的基准）；新增访问器 `*_dp()`（= `base × ui_scale()`）与 `ui_scale()` / `set_ui_scale(f32)`（`MIN_UI_SCALE = 0.5`、`MAX_UI_SCALE = 2.5`，非法值忽略）；描边权重 `DEFAULT_STROKE_DP` / `HEAVY_STROKE_DP` 仍为 Lucide 格单位比例，不缩放。
- `glass-ui`：`GlassButton` / `GlassIconButton` / `GlassSidebar` / `GlassCard` / 输入框 / 选择器 / 文本全部改走 `*_dp()` 访问器；`ICON_BUTTON_ICON_SIZE_DP` → `icon_button_icon_size_dp()`，`SEARCH_FIELD_FONT_SIZE` → `search_field_font_size()`。
- `glass-view`：声明式布局（`layout.rs` / `element.rs` / `render.rs`）与示例应用全部改走访问器；`AppOptions::ui_scale: Option<f32>` 与宿主命令行 `--ui-scale <f32>`；`prelude` 导出 `set_ui_scale` / `ui_scale`。旧名 `TypeScale::*_DP` / `IconScale::*_DP` 已替换为 `*_BASE_DP`（基准值）+ `*_dp()`（实时值）。
