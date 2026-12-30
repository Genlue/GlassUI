# Windows 端 GlassUI 使用文档与 SwiftUI 27 映射指南

> 适用工程：`glass-native/`（`glass-core` + `glass-win` + `glass-ui`）  
> 渲染栈：**纯 Rust + D3D11 + Direct2D + DirectWrite + DirectComposition + HLSL**（零 WebView2、零 Skia、零 JVM）  
> 跨端契约参考：[SWIFTUI27_MAPPING.md](../SWIFTUI27_MAPPING.md)

---

## 1. 参数开放原则（必读）

> [!IMPORTANT]
> **面向接入 GlassUI 的业务软件，仅开放「全局通透度 (`glass_clarity`)」这一项光学参数调节。**  
> 组件库内部已将 12 类表面角色（`DesktopWidget`、`Chrome`、`Sidebar`、`ContextMenu`、`Popover`、`Modal`、`Toast`、`ControlLens`、`TabBar`、`Toolbar`、`Inspector`、`InputGlass`）的模糊区间、遮罩色、折射强度、色散、圆角、高光与按压透镜参数锁定为出厂默认值。  
> `glass-demo` 中的「参数调节」页面仅作为组件库研发调试台使用；**业务软件不应向用户暴露分角色参数、折射/色散/高光/遮罩色等细粒度调参界面。**

### 业务软件允许调用的外观接口

| API (`glass_core::ThemeConfig`) | 类型 / 取值范围 | 说明 |
| :--- | :--- | :--- |
| `theme.set_glass_clarity(value)` | `f32`（`0.0..=1.0`） | **唯一开放的玻璃光学参数**：`0.0` 最通透（Ultra-Clear） / `0.5` 标准（Regular 默认） / `1.0` 高对比着色（Tinted） |
| `theme.color_mode` | `ColorMode::{Light, Dark, System}` | 浅色 / 深色 / 跟随系统 |
| `theme.accent_hex` | `u32`（如 `0x3482FF`） | 应用强调色；默认强制 `follow_system_accent = false` |
| `theme.appears_active` | `bool` | 窗口激活态（接入 `WM_ACTIVATE`，见第 4 节） |
| `theme.reduce_transparency` | `bool` | 无障碍降低透明度（对应 macOS `Reduce Transparency`） |

> 即使在 `glass_clarity = 0.0` 时，`ContextMenu`、`Popover`、`Modal` 等关键文字浮层仍保留组件库锁定的最小可读模糊，业务软件无需自行兜底。

---

## 2. 工程架构与依赖接入

| Crate | 职责 | 是否供业务软件直接依赖 |
| :--- | :--- | :--- |
| `glass-core` | 零依赖共享核心：主题契约、12 角色默认规格、弹簧物理（`SpringValue`、`PressFeedback`）、布局与日历数学（`SplitViewLayout`、`StackLayout`、`GridLayout`、`FocusChain`、`CalendarMath`）、C ABI（`glass_core.dll`） | 是 |
| `glass-win` | D3D11 / D2D1 / DirectWrite / DirectComposition 渲染引擎、11 个 HLSL 着色器、`Smooth-U` 桌面级浮窗 `SmoothGlassPopup` | 是（通常经 `glass-ui` 间接使用） |
| `glass-ui` | 全部原生组件（与 SwiftUI 27 一一映射），统一导出 `glass_win::SmoothGlassPopup`、`PopupPlacement` 等能力 | **是（主入口）** |
| `glass-demo` | 组件陈列馆与研发调试台（含 `--shot` 无头截图） | 否（仅作参考） |

在业务项目的 `Cargo.toml` 中引入路径依赖：

```toml
[dependencies]
glass-core = { path = "../glass-native/glass-core" }
glass-win  = { path = "../glass-native/glass-win" }
glass-ui   = { path = "../glass-native/glass-ui" }
```

---

## 3. 最小接入示例

### 3.1 初始化引擎与主题

```rust
use glass_core::{ColorMode, GlassSurfaceRole, ThemeConfig};
use glass_ui::{
    GlassButton, GlassButtonStyle, GlassContext, Icon, PressFeedback,
    SmoothGlassPopup, ensure_dispatcher_queue,
};
use glass_win::GlassEngine;

// 1. 初始化主题：仅开放全局通透度 + 标准外观项
let mut theme = ThemeConfig::default();
theme.color_mode = ColorMode::System;
theme.set_glass_clarity(0.5); // 业务软件唯一开放的玻璃参数（0.0..=1.0）

// 2. 创建原生渲染引擎（需已创建 Win32 HWND）
let engine = GlassEngine::new(hwnd, width_px, height_px, dpi)?;

// 3. 如需可溢出窗口的 OS 级浮层，初始化 SmoothGlassPopup（可选）
ensure_dispatcher_queue()?;
let mut popup = SmoothGlassPopup::new(dpi)?;
```

### 3.2 单帧渲染上下文 `GlassContext`

```rust
let is_dark = theme.is_dark(system_dark);
let accent = theme.accent_color();
let chrome_res = theme.resolve_role(GlassSurfaceRole::Chrome, is_dark);

let ctx = GlassContext {
    theme: &theme,
    is_dark,
    accent,
    appears_active: theme.appears_active,
    glass: theme.glass_for_role(GlassSurfaceRole::Chrome, is_dark),
    overlay_glass: theme.glass_for_role(GlassSurfaceRole::Popover, is_dark),
    tint: chrome_res.tint_color,
    backdrop: &engine.pool.combined,       // 或 pool.blur_b
    crisp_backdrop: &engine.pool.combined, // 自动反色采样源
    overlay_backdrop: &engine.pool.role_tmp,
};

// 绘制按钮（配合 PressFeedback 获得一致的深按压 + 最短停留 + 弹性回弹）
GlassButton::draw(
    &engine,
    &ctx,
    btn_rect,
    "保存",
    Some(Icon::Check),
    GlassButtonStyle::Prominent,
    press_feedback.scale.value,
    is_hovered,
);
```

### 3.3 必接的窗口消息规范

1. **高刷平滑动画**：使用 `timeBeginPeriod(1)` + `SetTimer` 驱动 `dt` 步进 `SpringValue` / `PressFeedback` / 滚动插值。
2. **焦点态联动（`WM_ACTIVATE`）**：忽略来自自身 `SmoothGlassPopup` 窗口的失焦事件，切换至其他应用时正常进入失焦态（红绿灯自动降至 `50%` 透明、侧边栏强调图标失色）：

```rust
WM_ACTIVATE => {
    let active = (wparam.0 & 0xFFFF) != 0;
    let other_hwnd = lparam.0;
    let is_own_popup = popup.hwnd().0 as isize == other_hwnd && other_hwnd != 0;
    if active || !is_own_popup {
        theme.appears_active = active;
    }
    LRESULT(0)
}
```

3. **中文 IME 支持**：在 `WM_CHAR` / `WM_IME_STARTCOMPOSITION` / `WM_IME_COMPOSITION` / `WM_IME_ENDCOMPOSITION` 中调用 `glass_ui::{position_ime_candidate, read_ime_comp_str, read_ime_cursor, read_ime_result_str}` 并配合 `TextInputState`。
4. **退出清理顺序**：若启用了 `smooth_liquid::glass_worker`，严格按 `stop_glass()` → 释放 `SmoothGlassPopup` / 侧栏透镜 → `LiquidGpu::close()` 顺序释放资源。

---

## 4. 可溢出窗口浮层 (`SmoothGlassPopup`) 使用指南

所有非页面内固定的浮层（菜单、下拉选择器、日历、时间选择、锚定气泡、取色面板、Tooltip）均支持通过 `SmoothGlassPopup` 作为独立 `WS_POPUP` 顶层浮窗渲染，**可自由溢出主窗口边界，仅避让桌面显示器工作区 `rcWork`**。

### 关键特性
- **永不抢占主窗口焦点**：内置 `WM_MOUSEACTIVATE -> MA_NOACTIVATE`、`WM_NCACTIVATE -> 0` 与 `GWLP_HWNDPARENT` 归属绑定；隐藏时使用 `SWP_HIDEWINDOW | SWP_NOACTIVATE`。
- **按需鼠标捕获**：普通点击不触发 `SetCapture`，仅在拖动滑块（如 HSV 调色面板）时通过 `set_allow_drag_capture(true)` 启用跨窗口拖动捕获。
- **Tooltip 真正穿透**：`set_passive(true)` 自动启用 `WS_EX_TRANSPARENT` 与 `HTTRANSPARENT`，不拦截鼠标事件。
- **同源渲染（零重复代码）**：直接复用组件库提供的 `measure*` 与 `draw_*_raw` 方法绘制至浮窗 Direct2D 交换链。

### 调用模板（以 `GlassPicker` 为例）

```rust
use glass_ui::{GlassPicker, PopupOutcome, PopupPlacement, SmoothGlassPopup};

let (mw, mh, sel_off, item_rects) = GlassPicker::measure(anchor.w, &options, selected);
let screen_pt = client_dp_to_screen(hwnd, dpi_scale, anchor.x, anchor.center_y() - sel_off);
let menu_rad = theme.corner_radius_for(GlassSurfaceRole::ContextMenu);

popup.show_at_with_placement(
    hwnd,
    screen_pt,
    mw,
    mh,
    menu_rad,
    item_rects,
    dpi,
    is_dark,
    PopupPlacement::DesktopClamp {
        anchor_x: 0.5,
        anchor_y: (sel_off / mh.max(1.0)).clamp(0.0, 1.0),
    },
    true, // close_on_item_click：交互式日历/时间/调色板传 false
)?;

// 每帧 / WM_SMOOTH_GLASS_FRAME 驱动绘制与事件
let outcome = popup.tick(&mut |dc, factory, dwrite, m, hovered| {
    GlassPicker::draw_items_raw(dc, factory, dwrite, m, &options, selected, hovered, &theme, is_dark);
});
```

---

## 5. SwiftUI 27 ↔ Windows `glass-ui` 完整组件映射表

### 5.1 按钮、工具栏与液态融合

| SwiftUI 27 | Windows `glass-ui` | 所在模块 | 说明 |
| :--- | :--- | :--- | :--- |
| `Button` `.buttonStyle(.glass / .glassProminent / .bordered / .destructive)` | `GlassButton` + `GlassButtonStyle` | `button.rs` | 统一 `PressFeedback` 深按压回弹 + 按压内衬遮罩 |
| `Button` (圆形图标) | `GlassIconButton` | `button.rs` | 支持 9 点 GPU 自动反色 |
| `.toolbar` 分组胶囊 | `GlassToolbar::draw` | `toolbar.rs` | 与顶部铬层共享同一材质（`Chrome`），整体联动微缩 |
| `.toolbar` 响应式溢出 / `visibilityPriority` / `topBarPinnedTrailing` / `toolbarMinimizeBehavior` | `GlassToolbar::draw_responsive` + `GlassOverflowMenu` | `toolbar.rs` | 支持窄窗折叠溢出至 `...` 浮层（可溢出窗口） |
| `GlassEffectContainer` | `GlassEffectContainer` | `container.rs` | GPU HLSL `smin` 多项式平滑融合，支持按压态联动 |
| `CopyLink` / `ShareLink` / `HelpLink` | `GlassActionButtons`（`draw_action_animated` / `draw_help`） | `pickers_ext.rs` | 语义动作胶囊与圆形 `?` 帮助按钮 |

### 5.2 窗口铬层与分栏布局

| SwiftUI 27 / AppKit | Windows `glass-ui` | 所在模块 | 说明 |
| :--- | :--- | :--- | :--- |
| macOS 窗口红绿灯 | `TrafficLights` | `chrome.rs` | `14 dp` 直径 / `23 dp` 间距；失焦 **50% 透明**（浅色加深、深色改浅），悬停同步显示 `× − +` |
| 侧边栏折叠胶囊 | `SidebarToggleCapsule` | `chrome.rs` | 展开位于侧栏右上（右边距 `14 dp`），收起弹簧滑至红绿灯右侧；失焦强调图标失色 |
| 工具栏前进后退 `< \| >` | `HistoryNavCapsule` | `chrome.rs` | 与侧栏缝隙保持 `14 dp` 对齐，单侧独立按压遮罩与箭头缩放 |
| `NavigationSplitView` 侧边栏 | `DockedSidebar` | `chrome.rs` | 支持滚轮滚动、顶部 5 级渐进模糊金字塔、失焦强调图标失色 |
| `.inspector(isPresented:)` | `GlassInspector` + `InspectorFrame` | `inspector.rs` | 右侧停靠玻璃检视面板，含关闭按钮与拖拽分隔柄 |
| `HSplitView` 分隔条 | `GlassSplitHandle` | `navigation.rs` | 悬停/拖动高亮竖向分隔手柄 |
| `NSScroller.Style.overlay` | `GlassScrollbar` + `ScrollbarState` | `scrollbar.rs` | 悬停展开、空闲自动淡出的覆盖式滚动条 |

### 5.3 基础输入与选择器

| SwiftUI 27 | Windows `glass-ui` | 所在模块 | 说明 |
| :--- | :--- | :--- | :--- |
| `Toggle` (`.switch`) | `GlassToggle` | `controls.rs` | 静置白胶囊，按压放大为折射玻璃透镜 |
| `Slider` | `GlassSlider` | `controls.rs` | 静置白胶囊，拖拽放大为折射色散水滴透镜 |
| `Slider`（双滑块区间） | `GlassRangeSlider` | `advanced_inputs.rs` | 支持 `lo..=hi` 双端按压透镜 |
| `Slider(in:step:)`（刻度） | `GlassTickSlider` | `advanced_inputs.rs` | 离散刻度点 + 弹簧滑移（`draw_animated`） |
| `Picker(.segmented)` | `GlassSegmentedPicker` | `controls.rs` | 弹性滑块 + 严格同心胶囊圆角 |
| `Picker(.menu)` | `GlassPicker` | `selectors.rs` | **选中项重合锚定**：展开时当前项正对触发按钮，支持 `SmoothGlassPopup` 溢出窗口 |
| `Stepper` | `GlassStepper` | `selectors.rs` | 胶囊 `− \| +`，独立半边按压遮罩与同心圆角 |
| `TextField` | `GlassTextField` | `input.rs` | 支持光标、选区、剪贴板、校验态及 IMM32 中文 IME |
| `searchable` | `GlassSearchField` | `input.rs` | 胶囊搜索框（`InputGlass` 角色）+ 清除按钮 |
| `SecureField` | `GlassSecureField` | `input.rs` | 密码遮掩、明文切换、强度提示 |
| `TextEditor` | `GlassTextEditor` | `forms.rs` | 多行编辑，复用 `TextInputState` 与中文 IME |
| `ComboBox` | `GlassComboBox` | `advanced_inputs.rs` | 可编辑输入 + 玻璃补全下拉（可溢出窗口） |
| `TokenField` | `GlassTokenField` | `advanced_inputs.rs` | 胶囊标签输入，严格同心外框与子胶囊圆角 |
| `WheelPicker`（数值滚轮） | `GlassNumberPicker` | `advanced_inputs.rs` | 垂直滚轮动画 + 均匀同心内衬 |
| `DatePicker` | `GlassDatePicker` | `widgets.rs` | 紧凑触发器 + 基于 `CalendarMath` 的真实翻月日历浮层（可溢出窗口） |
| `MultiDatePicker` | `GlassMultiDatePicker` | `pickers_ext.rs` | 多选与连续区间日期网格 |
| `DatePicker(.hourAndMinute)` | `GlassTimePicker` | `pickers_ext.rs` | 紧凑 `HH:MM` + 步进浮层（可溢出窗口） |
| `ColorPicker` | `GlassColorPicker` / `GlassColorPickerPanel` | `selectors.rs` / `color_picker.rs` | 8 预设色板 + HSV(A) 浮层取色器与吸管（可溢出窗口） |
| Rating（五星评分） | `GlassRating` | `pickers_ext.rs` | 悬停预览 + 点击弹跳动效 |

### 5.4 表单、原语与指示器

| SwiftUI 27 | Windows `glass-ui` | 所在模块 | 说明 |
| :--- | :--- | :--- | :--- |
| `Toggle(.checkbox)` | `GlassCheckbox` | `forms.rs` | 勾选态平滑缩放过渡 |
| `Picker(.radioGroup)` | `GlassRadioGroup` | `forms.rs` | 支持横向/纵向排列 |
| `Form` / `Section` / `LabeledContent` | `GlassFormSection` / `GlassLabeledContent` | `forms.rs` | 内嵌分组表单卡片与键值行 |
| `Label` / `Link` / `Divider` / 快捷键键帽 | `GlassLabel` / `GlassLink` / `GlassDivider` / `GlassKeyHint` | `forms.rs` | 统一图文与快捷键提示 |
| `DisclosureGroup` | `GlassDisclosureGroup` | `popovers.rs` | 可折叠展开分组 |
| `ProgressView`（线性 / 环形） | `GlassProgressView` | `selectors.rs` | 确定进度与不确定流光/旋转环 |
| `Gauge` | `GlassGauge` | `selectors.rs` | 开放式圆弧仪表盘 |
| `Avatar` / `Badge` / `FilterChips` | `GlassAvatar` / `GlassBadge` / `GlassFilterChips` / `GlassBadgeOverlay` | `widgets.rs` / `card.rs` / `data_views.rs` | 头像、角标、可切换筛选芯片 |
| `ContentUnavailableView` / `StatusBanner` / Skeleton | `GlassEmptyState` / `GlassStatusBanner` / `GlassSkeleton` | `widgets.rs` | 空状态、提示横幅、骨架屏 |
| `Card` / `SectionHeader` / `DesktopWidget` | `GlassCard` / `GlassSectionHeader` / `GlassDesktopWidget` | `card.rs` / `widgets.rs` | 卡片容器与桌面组件玻璃表面 |

### 5.5 导航、数据视图与图表

| SwiftUI 27 | Windows `glass-ui` | 所在模块 | 说明 |
| :--- | :--- | :--- | :--- |
| `TabView`（悬浮胶囊） | `GlassTabView`（`draw` / `draw_ext`） | `navigation.rs` | 静息底槽 + 拖拽膨胀折射透镜合一，支持角标与 `prominent` 按钮 |
| `NavigationPath` 面包屑 | `GlassBreadcrumbBar` | `navigation.rs` | 可点击胶囊路径栏 |
| `List` 行 | `GlassListRow` | `navigation.rs` | 图标徽章、副标题、选中态与箭头 |
| `Table` | `GlassTable`（`draw` / `draw_interactive`） | `navigation.rs` | 支持表头排序箭头、列分隔柄、多选复选框 |
| `OutlineGroup` | `GlassTreeView` / `GlassTreeRow` | `navigation.rs` | 可展开缩进树形视图 |
| `swipeActions` | `GlassSwipeRow` | `data_views.rs` | 轴对齐裁剪，左缩宽展现右侧操作胶囊 |
| `onMove` 拖拽重排 | `GlassReorderList` | `data_views.rs` | 抓手手柄、拖动高亮与插入指示线 |
| Accordion / Pagination | `GlassAccordion` / `GlassPagination` | `data_views.rs` | 弹簧展开手风琴与滑移圆点分页条 |
| `AsyncImage` / `onDrop` | `GlassImageFrame` / `GlassDropZone` | `data_views.rs` | 加载态占位框架与虚线拖拽上传区 |
| `LazyVGrid` | `GlassVirtualGrid` | `data_views.rs` | 配合 `GridLayout` 做视口裁剪 |
| Swift Charts | `GlassBarChart` / `GlassAreaChart` / `GlassDonutChart` / `GlassSparkline` | `data_views.rs` / `widgets.rs` | 柱状、面积折线、圆环与迷你曲线 |

### 5.6 浮层与菜单（全部支持溢出窗口的标注为 ★）

| SwiftUI 27 | Windows `glass-ui` | 所在模块 | 说明 |
| :--- | :--- | :--- | :--- |
| `.contextMenu` | `GlassContextMenu` ★ | `overlays.rs` | 右键菜单，支持 `CursorFlip` 避让桌面边界 |
| `Menu` / `MenuBarExtra` | `GlassMenuButton` ★ / `GlassMenuBar` / `GlassSubmenu` ★ | `widgets.rs` / `overlays.rs` | `GlassMenuBar` 均匀 `3 dp` 边距；下拉与级联子菜单支持勾选与禁用态 |
| `.popover` | `GlassPopover` ★ | `popovers.rs` | 锚定气泡，点外区域或 ESC 自动收起 |
| `.help(_:)` | `GlassTooltip` ★ | `popovers.rs` | 延迟悬浮提示胶囊，`WS_EX_TRANSPARENT` 穿透点击 |
| `.sheet` | `GlassSheet` | `popovers.rs` | 窗口居中模态弹层（固定于窗口内） |
| `.alert` | `GlassAlert` | `popovers.rs` | 居中警告对话框（固定于窗口内） |
| `.confirmationDialog` | `GlassConfirmationDialog` | `popovers.rs` | 动作确认弹层（固定于窗口内） |
| 命令面板（`Ctrl+K`） | `GlassCommandPalette` | `overlays.rs` | 全局命令搜索面板（固定于窗口内） |
| Toast 轻提示 | `GlassToast` | `overlays.rs` | 窗口底部悬浮提示（固定于窗口内） |

---

## 6. 视觉与渲染不变量

1. **统一灰色液态玻璃色系**：`Chrome`、`TabBar`、`Toolbar`、`InputGlass` 统一使用浅色 `#FFFFFF` / 深色 `#717171`，深色选中态使用凹陷暗槽（`rgba(0,0,0,0.24)`）或实心强调色 + 白字保证可读性。
2. **严格同心圆角**：所有嵌套子元素必须调用 `glass_ui::concentric_radius(outer_r, inset, inner_rect)` 计算内圆角，禁止硬编码与外框无关的圆角半径。
3. **顶部铬层统一边距**：侧栏展开/收起胶囊右边距、内容区 `< | >` 左边距、右侧工具栏胶囊右边距均统一为 **`14 dp`**。
4. **纯上下高光**：`0°` 垂直 SDF 外法线高光，零左右侧发光。
5. **平滑滚动零文字颤抖**：引擎与浮窗的 `ID2D1DeviceContext` 均启用 `DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC` + `D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE`，全部 `DrawText` 均携带 `D2D1_DRAW_TEXT_OPTIONS_NO_SNAP`。
6. **统一按压反馈**：所有按钮与铬层统一通过 `glass_core::PressFeedback` 驱动深按压、最短停留与弹性回弹。
