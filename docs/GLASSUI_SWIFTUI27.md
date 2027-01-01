# Windows / Android 双端 GlassUI 使用文档与 SwiftUI 27 映射指南

> 适用工程：
> - **Windows 原生**：`windows/`（`glass-core` + `glass-win` + `glass-ui`），纯 **Rust + D3D11 + Direct2D + DirectWrite + DirectComposition + HLSL**（零 WebView2、零 Skia、零 JVM）
> - **Android / KMP**：`android/`（`glassui-core` + `glassui-material` + `glassui-blur` + `glassui-glass` + `glassui-squircle` + `glassui-icons-symbol` 等），Android 渲染走 **AGSL + 原生 `RenderEffect.createBlurEffect`**（Skiko/Desktop 复用同一份 `commonMain`）
> - **跨端契约参考**：[SWIFTUI27_MAPPING.md](../SWIFTUI27_MAPPING.md)  
> - **Windows API 契约（签名 / 固有尺寸 / 状态机 / 阶段约束 / 最小示例）**：[GLASSUI_WINDOWS_API.md](GLASSUI_WINDOWS_API.md)  
> - **光学唯一来源**：`AppleGlass-17`（高斯模糊替代汽化，所有非 `Identity` 玻璃强制叠加高光与两侧黑线）  
> - **圆角与色彩唯一来源**：Windows `windows/` 源码（`glass-core/src/tokens.rs`、`theme.rs`、`glass-ui/src/*.rs`），Android token 由 `tools/sync_glass_tokens.py` 自动生成。

---

## 1. 参数开放原则（必读）

> [!IMPORTANT]
> **面向接入 GlassUI 的业务软件，Windows 与 Android 双端均仅开放「全局通透度 (`glass_clarity` / `clarity`)」这一项光学参数调节。**  
> 组件库内部已将 12 类表面角色（`DesktopWidget`、`Chrome`、`Sidebar`、`ContextMenu`、`Popover`、`Modal`、`Toast`、`ControlLens`、`TabBar`、`Toolbar`、`Inspector`、`InputGlass`）的模糊区间、遮罩色、折射强度、色散、圆角、高光与按压透镜参数锁定为出厂默认值。  
> `glass-demo` 中的「参数调节」页面仅作为组件库研发调试台使用；**业务软件不应向用户暴露分角色参数、折射/色散/高光/遮罩色、圆角算法开关等细粒度调参界面。**

### 业务软件允许调用的外观接口

| Windows (`glass_core::ThemeConfig`) | Android (`GlassUITheme` / `GlassTheme`) | 类型 / 取值范围 | 说明 |
| :--- | :--- | :--- | :--- |
| `theme.set_glass_clarity(value)` | `clarity` | `f32` / `Float`（`0.0..=1.0`） | **唯一开放的玻璃光学参数**：`0.0` 最通透（Ultra-Clear） / `0.5` 标准（Regular 默认） / `1.0` 高对比着色（Tinted） |
| `theme.color_mode` | `ThemeController`（`System` / `Light` / `Dark`） | 枚举 | 浅色 / 深色 / 跟随系统（无 Monet 动态取色） |
| `theme.accent_hex` | 覆盖 `GlassTheme.colorScheme.primary` | `u32` / `Color`（如 `0x3482FF`） | 应用强调色；默认强制不跟随系统壁纸/强调色 |
| `theme.appears_active` | `appearsActive` | `bool` / `Boolean` | 窗口激活态（Windows 接 `WM_ACTIVATE`，Android 接 `Activity.onWindowFocusChanged`） |
| `theme.reduce_transparency` | `reduceTransparency` | `bool` / `Boolean` | 无障碍降低透明度（对应 macOS `Reduce Transparency`） |

> 即使在 `clarity = 0.0` 时，`ContextMenu`、`Popover`、`Modal` 等关键文字浮层仍保留组件库锁定的最小可读模糊，业务软件无需自行兜底。

---

## 2. 工程架构与依赖接入

### 2.1 Windows 原生 (`windows/`)

| Crate | 职责 | 是否供业务软件直接依赖 |
| :--- | :--- | :--- |
| `glass-core` | 零依赖共享核心：主题契约、12 角色默认规格、弹簧物理（`SpringValue`、`PressFeedback`）、布局与日历数学（`SplitViewLayout`、`StackLayout`、`GridLayout`、`FocusChain`、`CalendarMath`）、C ABI（`glass_core.dll`） | 是 |
| `glass-win` | D3D11 / D2D1 / DirectWrite / DirectComposition 渲染引擎、11 个 HLSL 着色器、`Smooth-U` 桌面级浮窗 `SmoothGlassPopup` | 是（通常经 `glass-ui` 间接使用） |
| `glass-ui` | 全部原生组件（与 SwiftUI 27 一一映射），统一导出 `glass_win::SmoothGlassPopup`、`PopupPlacement` 等能力 | **是（主入口）** |
| `glass-demo` | 组件陈列馆与研发调试台（含 `--shot` 无头截图） | 否（仅作参考） |

在业务项目的 `Cargo.toml` 中引入路径依赖：

```toml
[dependencies]
glass-core = { path = "../windows/glass-core" }
glass-win  = { path = "../windows/glass-win" }
glass-ui   = { path = "../windows/glass-ui" }
```

### 2.2 Android / KMP (`android/`)

| Gradle 模块 | 职责 | 是否供业务软件直接依赖 |
| :--- | :--- | :--- |
| `:glassui-core` | 基础原语、颜色与排版基础设施 | 是（通常传递依赖） |
| `:glassui-material` | `LiquidGlass`、`GlassSurfaceRole`、生成表 `GlassTokensGenerated.kt`、`LiquidGlassTokens`、`LiquidSquircleShape`、AGSL/SkSL 着色器（含 `AUTO_CONTRAST_SHADER`） | 是 |
| `:glassui-blur` | `Backdrop`、`LayerBackdrop`、`drawBackdrop`、`liquidVibrancyBlur`、`frostedBackdropBlur`（Android 原生全分辨率 `RenderEffect.createBlurEffect`） | 是 |
| `:glassui-glass` | 全部 `Glass*` 声明式组件、`GlassScene`、`GlassLayeredSurface`、`GlassUITheme`、`GlassMotion`、`rememberAutoContrastInkColor` | **是（主入口）** |
| `:glassui-squircle` | 连续超椭圆/同心圆角几何实现（覆盖全库圆角算法，无开关） | 是 |
| `:glassui-icons-symbol` | 统一可变符号图标库（`GlassIcons.Symbol` / `GlassSymbols`） | 是 |
| `:glassui-ui` / `:glassui-preference` / `:glassui-nav` / `:glassui-window` | 主题宿主、基础排版文本、导航与窗口能力 | 按需 |
| `:example:shared` / `:example:android` | 纯 GlassUI 展示应用（5 个 tab：`首页`/`图标`/`色彩`/`排版`/`设置` + 主题设置/关于） | 否（仅作参考） |

---

## 3. 最小接入示例

### 3.1 Windows：初始化引擎与主题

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

> 新接入请优先使用 `GlassContext::from_engine(engine, &theme, is_dark, accent)`；它会完成 Chrome 角色 blur 并绑定三个 backdrop。浮层组件的 `draw` 已内置各自角色的 blur/backdrop，不再要求调用方先 `blur_pass(..., role_tmp)`。完整签名与阶段约束见 [GLASSUI_WINDOWS_API.md](GLASSUI_WINDOWS_API.md)。

```rust
let is_dark = theme.is_dark(system_dark);
let accent = theme.accent_color();

// 页面内容已录制并 blit 之后：自动完成 Chrome 角色 blur，并绑定 page / blur_b / role_tmp。
let ctx = GlassContext::from_engine(&engine, &theme, is_dark, accent);

// 浮层（如 GlassSheet::draw / GlassPopover::draw）内部自行解析 role 并 blur，无需调用方准备 role_tmp。
// 绘制按钮（配合 PressFeedback 获得一致的按压膨胀 + 最短停留 + 弹性恢复：按下 scale > 1.0，松开回到 1.0）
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

> 进阶：`ctx.with_role(role)` 只切换材质/tint 不重新模糊；`ctx.overlay(&engine, role)` 会执行该 role 的 blur 并绑定 `role_tmp`。完整说明见 [GLASSUI_WINDOWS_API.md](GLASSUI_WINDOWS_API.md)。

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

3. **中文 IME 支持**：宿主把 `WM_CHAR` / `WM_KEYDOWN` / `WM_IME_STARTCOMPOSITION` / `WM_IME_COMPOSITION` / `WM_IME_ENDCOMPOSITION` 转发给 `glass_ui::InputSession`，并在控件绘制后调用 `session.sync_candidate(hwnd, &state)`；session 内部封装字符/按键/剪贴板、preedit/result 与候选窗定位。低层 `position_ime_candidate` / `read_ime_*` 仍可使用。完整签名见 [GLASSUI_WINDOWS_API.md](GLASSUI_WINDOWS_API.md)。
4. **退出清理顺序**：使用 `glass_win::shutdown_glass_runtime(&mut engine, &mut sidebar_liquid, popup_opt)`，内部强制 `stop_glass()` → 释放 `SmoothGlassPopup` / 侧栏透镜 → `LiquidGpu::close()`；不要手工打乱顺序。

### 3.4 Android / Compose：最小接入示例

```kotlin
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassButton
import top.yukonga.glassui.kmp.glass.GlassButtonStyle
import top.yukonga.glassui.kmp.glass.GlassScene
import top.yukonga.glassui.kmp.glass.GlassTopBlurBar
import top.yukonga.glassui.kmp.glass.GlassUITheme
import top.yukonga.glassui.kmp.glass.LocalGlassChromeBackdrop
import top.yukonga.glassui.kmp.glass.isGlassDarkTheme
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.theme.GlassTheme

@Composable
fun MyGlassScreen(
    clarity: Float = 0.5f,
    reduceTransparency: Boolean = false,
    appearsActive: Boolean = true,
) {
    GlassTheme {
        GlassUITheme(
            clarity = clarity,
            reduceTransparency = reduceTransparency,
            appearsActive = appearsActive,
        ) {
            val isDark = isGlassDarkTheme()
            val backdrop = rememberLayerBackdrop()

            GlassScene(
                backdrop = backdrop,
                modifier = Modifier.fillMaxSize().background(LiquidGlassTokens.pageBackground(isDark)),
                pageContent = {
                    // 注意：pageContent 内严禁把同一个 backdrop 传给子玻璃组件（自采样保护会跳过绘制）
                    // 页面主体列表/卡片/表单保持实体可读表面
                },
                overlayContent = {
                    GlassTopBlurBar(
                        backdrop = backdrop,
                        modifier = Modifier.align(Alignment.TopCenter),
                        blurRadius = 22f,
                    ) {
                        val chromeBackdrop = LocalGlassChromeBackdrop.current ?: backdrop
                        GlassButton(
                            text = "保存",
                            onClick = { /* ... */ },
                            style = GlassButtonStyle.Prominent,
                            backdrop = chromeBackdrop,
                        )
                    }
                },
            )
        }
    }
}
```

Android 宿主必接项：
1. **窗口失焦态**：在 `MainActivity.onWindowFocusChanged(hasFocus)` 更新 `appearsActive`，传给 `GlassUITheme(appearsActive = ...)`。
2. **严禁自采样**：`GlassScene.pageContent` 内正在录制 `backdrop`，内部控件（如 `GlassSegmentedTabRow` / `GlassTabRow`）应传 `backdrop = null` 或独立的 sibling `LayerBackdrop`；`overlayContent` 与悬浮栏则采样 `LocalGlassSceneBackdrop` / `LocalGlassChromeBackdrop`。
3. **统一深浅判断**：统一调用公共 `isGlassDarkTheme()`，不要在业务页散落 `background.luminance() < 0.5f`。

---

## 4. 浮层与分层采样指南

### 4.1 Windows：可溢出窗口浮层 (`SmoothGlassPopup`)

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

### 4.2 Android：分层合成浮层 (`GlassLayeredSurface`)

在 Android 上，`GlassAlert`、`GlassConfirmationDialog`、`GlassSheet`、`GlassPopover`、`GlassFullScreenCover` 与 `GlassTopBlurBar` 均采用**先合成下层、再供上层采样**的兄弟层结构，杜绝弹窗上的玻璃按钮直接穿透采样到底层未模糊页面：

1. 下层玻璃表面（模糊 + 遮罩 + 折射 + `AppleGlass-17` 高光/侧边黑线）绘制为**兄弟层**，并记录进独立的 `compositedBackdrop: LayerBackdrop`。
2. `GlassLayeredSurface` 通过 `LocalGlassEffectContainer`、`LocalGlassSceneBackdrop`、`LocalGlassChromeBackdrop` 向内容插槽下发该 `compositedBackdrop`（`nestedBackdrop`）。
3. 弹窗/顶栏内的子玻璃按钮、分段选择器、文本反色（`rememberAutoContrastInkColor`）只读取**经过下层处理后的表面**，既不自采样也不穿透。
4. 如需自定义带遮罩的弹窗背景，直接复用 `GlassLayeredSurface(backdrop, shape, glass, scrimColor = ...) { nestedBackdrop -> ... }`，内部已内置 `ScrimBackdrop` 处理压暗层。

---

## 5. SwiftUI 27 ↔ Windows `glass-ui` ↔ Android `glassui-glass` 完整组件映射表

> 约定：`—` 表示 Android 端按 SwiftUI 27 严格裁剪未保留；标注 **`@Deprecated`** 的组件仅保留兼容壳，新代码请使用推荐替代项。
>
> **Windows 端实际签名、固有尺寸、状态机、阶段约束与调用示例见 [GLASSUI_WINDOWS_API.md](GLASSUI_WINDOWS_API.md)**；本表只负责 SwiftUI ↔ 组件名映射，不再充当 API 契约。

### 5.1 按钮、工具栏与液态融合

| SwiftUI 27 | Windows `glass-ui` | Android `glassui-glass` | 说明 |
| :--- | :--- | :--- | :--- |
| `Button` `.buttonStyle(.glass / .glassProminent / .bordered / .destructive)` | `GlassButton` + `GlassButtonStyle` (`button.rs`) | `GlassButton` + `GlassButtonStyle` (`GlassButton.kt`) | 双端统一按压回弹；Android 亮色 `Tinted` 自动压暗保证对比度 |
| `Button` (圆形图标) | `GlassIconButton` (`button.rs`) | `GlassIconButton` (`GlassIconButton.kt`) | 支持自动反色；Android 采样独立 sibling `buttonSurfaceBackdrop` |
| `.toolbar` 分组胶囊 | `GlassToolbar::draw` (`toolbar.rs`) | `GlassControlGroup` (`GlassButton.kt`) | 与铬层统一材质与按压联动 |
| `.toolbar` 响应式溢出 / `visibilityPriority` / `topBarPinnedTrailing` | `GlassToolbar::draw_responsive` + `GlassOverflowMenu` (`toolbar.rs`) | `GlassToolbarOverflowMenu` (`GlassSwiftUIExtras.kt`) | 支持窄屏折叠溢出至 `...` 浮层，尾部项固定 |
| `GlassEffectContainer` | `GlassEffectContainer` (`container.rs`) | `GlassEffectContainer` / `GlassFusionContainer` (`GlassEffectContainer.kt`) | GPU `smin` 多项式平滑融合；Android 另提供 `GlassScene` (`GlassScene.kt`) 分离页面与 overlay backdrop |
| `CopyLink` / `ShareLink` / `HelpLink` | `GlassActionButtons` (`pickers_ext.rs`) | `GlassLink` (`GlassButton.kt`) | Android 已精简非标准变体，主线统一 `GlassButton` / `GlassLink` |

### 5.2 窗口铬层与分栏布局

| SwiftUI 27 / AppKit | Windows `glass-ui` | Android `glassui-glass` | 说明 |
| :--- | :--- | :--- | :--- |
| macOS 窗口红绿灯 | `TrafficLights` (`chrome.rs`) | — | 桌面窗口专属，Android 不适用 |
| 侧边栏折叠胶囊 / 前进后退 `< \| >` | `SidebarToggleCapsule` / `HistoryNavCapsule` (`chrome.rs`) | —（业务栏用 `GlassIconButton`） | 桌面窗口铬层专属 |
| `NavigationSplitView` 侧边栏 | `DockedSidebar` (`chrome.rs`) | `GlassNavigationRail` (`GlassNavigationRail.kt`) | 展开/收起过渡与失焦态联动 |
| `NavigationSplitView` 三栏分屏 | `SplitViewLayout` (`glass-core`) | `GlassSplitView` + `GlassSplitLayout` (`GlassSplitView.kt`) | Android 已将 7 个间距/圆角/宽度约束参数收敛进 `GlassSplitLayout` |
| `.inspector(isPresented:)` | `GlassInspector` + `InspectorFrame` (`inspector.rs`) | `GlassInspector` (`GlassSplitView.kt`) | 右侧浮动玻璃检视面板 |
| `HSplitView` 分隔条 | `GlassSplitHandle` (`navigation.rs`) | `GlassSplitHandle` (`GlassNavigationViews.kt`) | 可拖拽竖向分隔手柄 |
| `.scrollEdgeEffectStyle` 顶部模糊栏 | 5 级渐进模糊金字塔 | `GlassTopBlurBar` (`GlassTopBlurBar.kt`) / `GlassScrollEdgeBar` (`GlassSwiftUIExtras.kt`) / `GlassTopAppBar` **`@Deprecated`** | Android 已统一改用原生全分辨率 `frostedBackdropBlur`（`downscaleFactor = 1f`），`GlassTopAppBar` 引导迁至 `GlassTopBlurBar` |
| `NSScroller.Style.overlay` | `GlassScrollbar` + `ScrollbarState` (`scrollbar.rs`) | — | 桌面覆盖式滚动条，Android 已移除 |

### 5.3 基础输入与选择器

| SwiftUI 27 | Windows `glass-ui` | Android `glassui-glass` | 说明 |
| :--- | :--- | :--- | :--- |
| `Toggle` (`.switch`) | `GlassToggle` (`controls.rs`) | `GlassToggle` (`GlassControls.kt`) | 静置白胶囊，按压放大为折射玻璃透镜 |
| `Slider` | `GlassSlider` (`controls.rs`) | `GlassSlider` (`GlassControls.kt`) | 静置白胶囊，拖拽放大为折射色散水滴透镜 |
| `Slider`（双滑块 / 刻度） | `GlassRangeSlider` / `GlassTickSlider` (`advanced_inputs.rs`) | — | Android 已按 SwiftUI 27 原语裁剪 |
| `Picker(.segmented)` | `GlassSegmentedPicker` (`controls.rs`) | `GlassSegmentedPicker` (`GlassControls.kt`) | 弹性滑块 + 严格同心胶囊圆角 |
| `Picker(.menu)` | `GlassPicker` (`selectors.rs`) | `GlassPicker` (`GlassSelectors.kt`) / `GlassDropdownField` **`@Deprecated`** | **选中项重合锚定**弹出与退场动画；`GlassDropdownField` 已引导迁至 `GlassPicker` |
| `Picker(.inline)` | — | `GlassInlinePicker` (`GlassSelectors.kt`) | 内联列表选择 |
| `Stepper` | `GlassStepper` (`selectors.rs`) | `GlassStepper` (`GlassSelectors.kt`) | 胶囊 `− \| +`，滚动数字动效与左右独立按压形变 |
| `TextField` | `GlassTextField` (`input.rs`) | `GlassTextField` (`GlassTextField.kt`) | 统一推荐使用 `TextFieldState` 重载（示例页已清除旧 `value=` 调用） |
| `searchable` | `GlassSearchField` (`input.rs`) | `GlassSearchField` / `GlassSearchScopeBar` (`GlassInputs.kt`) / `GlassSearchOverlay` (`GlassSearchOverlay.kt`) | 胶囊搜索框、范围条与全屏搜索覆盖层 |
| `SecureField` | `GlassSecureField` (`input.rs`) | `GlassSecureField` (`GlassInputs.kt`) | 密码遮掩与明文切换 |
| `TextEditor` | `GlassTextEditor` (`forms.rs`) | `GlassTextEditor` (`GlassInputs.kt`) | 多行文本编辑 |
| `ComboBox` / `TokenField` | `GlassComboBox` / `GlassTokenField` (`advanced_inputs.rs`) | — | Android 已裁剪 |
| `WheelPicker`（滚轮） | `GlassNumberPicker` (`advanced_inputs.rs`) | `GlassWheelPicker` / `GlassNumberPicker` (`GlassSelectors.kt`) | 3D 垂直滚轮惯性回弹 + 均匀同心内衬 |
| `DatePicker` | `GlassDatePicker` (`widgets.rs`) | `GlassDatePicker` (`GlassSelectors.kt`) | 紧凑触发器 + 日历浮层 |
| `MultiDatePicker` | `GlassMultiDatePicker` (`pickers_ext.rs`) | `GlassMultiDatePicker` (`GlassSelectors.kt`) | 多选日期网格（选中日高对比度文字） |
| `DatePicker(.hourAndMinute)` | `GlassTimePicker` (`pickers_ext.rs`) | `GlassTimePicker` (`GlassSelectors.kt`) | 时分滚轮选择 |
| `ColorPicker` | `GlassColorPicker` / `GlassColorPickerPanel` (`selectors.rs` / `color_picker.rs`) | `GlassColorPicker` (`GlassSelectors.kt`) | 8 预设色板 + HSV(A) 面板 + `TextFieldState` Hex 输入 + 色板吸管 |
| Rating（五星评分） | `GlassRating` (`pickers_ext.rs`) | — | Android 已裁剪 |

### 5.4 表单、原语与指示器

| SwiftUI 27 | Windows `glass-ui` | Android `glassui-glass` | 说明 |
| :--- | :--- | :--- | :--- |
| `Toggle(.checkbox)` / `Picker(.radioGroup)` | `GlassCheckbox` / `GlassRadioGroup` (`forms.rs`) | — | Android 已按 SwiftUI 移动端规范裁剪 |
| `Form` / `Section` / `LabeledContent` | `GlassFormSection` / `GlassLabeledContent` (`forms.rs`) | `GlassFormSection` / `GlassLabeledContent` (`GlassControls.kt`) | 内嵌分组表单卡片与键值行 |
| `GroupBox` | — | `GlassGroupBox` (`GlassSwiftUIExtras.kt`) | 轻分组容器 |
| `Label` / `Link` / `Divider` / 键帽 | `GlassLabel` / `GlassLink` / `GlassDivider` / `GlassKeyHint` (`forms.rs`) | `GlassLabel` / `GlassDivider` (`GlassControls.kt`) / `GlassLink` (`GlassButton.kt`) | Android 已移除桌面快捷键键帽 `GlassKeyHint` |
| `DisclosureGroup` | `GlassDisclosureGroup` (`popovers.rs`) | `GlassDisclosureGroup` (`GlassPopovers.kt`) | 可折叠展开分组 |
| `ProgressView`（线性 / 环形） | `GlassProgressView` (`selectors.rs`) | `GlassProgressView` / `GlassProgressSpinner` (`GlassSelectors.kt`) | 确定进度与不确定旋转指示器 |
| `Gauge` | `GlassGauge` (`selectors.rs`) | `GlassGauge` / `GlassLinearGauge` (`GlassSelectors.kt`) | 开放式圆弧仪表盘与线性仪表 |
| `Badge` / `EmptyState` / `refreshable` | `GlassBadge` / `GlassEmptyState` | `GlassBadge` / `GlassEmptyState` (`GlassDataViews.kt`) / `GlassPullToRefreshButton` (`GlassSwiftUIExtras.kt`) | Android 已移除 `GlassAvatar`/`GlassStatusBanner`/`GlassSkeleton`/`GlassFilterChips` |
| `Card` / `SectionHeader` / `DesktopWidget` | `GlassCard` / `GlassSectionHeader` / `GlassDesktopWidget` (`card.rs` / `widgets.rs`) | `GlassCard`（遗留） / `GlassSectionHeader` (`GlassDataViews.kt`) | Android 新页面统一用 `GlassFormSection` |

### 5.5 导航、数据视图与图表

| SwiftUI 27 | Windows `glass-ui` | Android `glassui-glass` | 说明 |
| :--- | :--- | :--- | :--- |
| `TabView`（悬浮胶囊） | `GlassTabView` (`navigation.rs`) | `GlassNavigationBar` (`GlassNavigationBar.kt`) / `GlassTabView` (`GlassNavigationViews.kt`) | 静息底槽 + 拖拽折射透镜；Android 采样独立 `navSurfaceBackdrop` |
| 胶囊/分段 Tab 行 | — | `GlassTabRow` / `GlassScrollableTabRow` / `GlassSegmentedTabRow` (`GlassTabRow.kt`) | `GlassSegmentedTabRow.backdrop` 可空；独立 `tabSurfaceBackdrop` 自动反色 |
| `NavigationPath` 面包屑 | `GlassBreadcrumbBar` (`navigation.rs`) | — | Android 已裁剪 |
| `List` 行 | `GlassListRow` (`navigation.rs`) | `GlassListRow` (`GlassNavigationViews.kt`) | 已移除多余 `horizontal = 12.dp`，在 `GlassFormSection` 内与开关/分隔线精确对齐 |
| `Table` | `GlassTable` (`navigation.rs`) | `GlassTable` (`GlassNavigationViews.kt`) | 排序表头与选择态 |
| `OutlineGroup` | `GlassTreeView` / `GlassTreeRow` (`navigation.rs`) | `GlassTreeView` (`GlassNavigationViews.kt`) | 可展开缩进树形视图 |
| `swipeActions` | `GlassSwipeRow` (`data_views.rs`) | `GlassSwipeRow` (`GlassDataViews.kt`) | 滑动操作按钮（按背景亮度选黑/白字） |
| `onMove` 拖拽重排 | `GlassReorderList` (`data_views.rs`) | `GlassReorderList` (`GlassDataViews.kt`) | 抓手拖拽排序列表 |
| Accordion / Pagination | `GlassAccordion` / `GlassPagination` (`data_views.rs`) | — | Android 已裁剪 |
| `AsyncImage` / `onDrop` | `GlassImageFrame` / `GlassDropZone` (`data_views.rs`) | `GlassImageFrame` / `GlassDropZone` (`GlassDataViews.kt`) | 图片占位框架与拖拽区 |
| `LazyVGrid` | `GlassVirtualGrid` (`data_views.rs`) | —（直接使用 Compose `LazyVerticalGrid`） | — |
| Swift Charts | `GlassBarChart` / `GlassAreaChart` / `GlassDonutChart` / `GlassSparkline` | `GlassBarChart` / `GlassAreaChart` / `GlassDonutChart` / `GlassSparkline` (`GlassDataViews.kt`) + `GlassHeatmapChart` / `GlassScatterChart` (`GlassSwiftUIExtras.kt`) | 柱状、面积、圆环、迷你曲线、热力图与散点图 |

### 5.6 浮层与菜单（Windows 支持溢出窗口的标注为 ★；Android 均已接入 `GlassLayeredSurface` 分层采样）

| SwiftUI 27 | Windows `glass-ui` | Android `glassui-glass` | 说明 |
| :--- | :--- | :--- | :--- |
| `.contextMenu` | `GlassContextMenu` ★ (`overlays.rs`) | `GlassContextMenu` (`GlassContextMenu.kt`) | 高亮行与快捷键按底色亮度保证可读 |
| `Menu` / `MenuBarExtra` | `GlassMenuButton` ★ / `GlassMenuBar` / `GlassSubmenu` ★ | `GlassMenuButton` (`GlassButton.kt`) / `GlassIconMenu` (`GlassDropdown.kt`) | Android 已移除桌面 `GlassMenuBar` / `GlassSubmenu` |
| `.popover` | `GlassPopover` ★ (`popovers.rs`) | `GlassPopover` (`GlassPopovers.kt`) | 锚定气泡，点外收起 |
| `.help(_:)` | `GlassTooltip` ★ (`popovers.rs`) | `GlassTooltip` / `GlassTooltipBox` (`GlassTooltip.kt`) | 悬停/长按提示胶囊 |
| `.sheet` | `GlassSheet` (`popovers.rs`) | `GlassSheet` (`GlassPopovers.kt`) / `GlassBottomSheet` (`GlassBottomSheet.kt`) | 模态弹层与多 detent 贴底 sheet |
| `.fullScreenCover` | — | `GlassFullScreenCover` (`GlassPopovers.kt`) | 全屏模态页 |
| `.alert` | `GlassAlert` (`popovers.rs`) | `GlassAlert` (`GlassPopovers.kt`) / `GlassDialog` **`@Deprecated`** | Android `GlassAlert` 支持 `message = ""`、可选 `onCancel` 与自定义 `content` 插槽，全面覆盖旧 `GlassDialog`（20 参数） |
| `.confirmationDialog` | `GlassConfirmationDialog` (`popovers.rs`) | `GlassConfirmationDialog` (`GlassPopovers.kt`) | 动作确认弹层 |
| 命令面板 / Toast | `GlassCommandPalette` / `GlassToast` (`overlays.rs`) | — | Android 已按 SwiftUI 27 裁剪 |

---

## 6. 视觉与渲染不变量

1. **统一灰色液态玻璃色系**：`Chrome`、`TabBar`、`Toolbar`、`InputGlass` 统一使用浅色 `#FFFFFF` / 深色 `#717171`；Android 由 `tools/sync_glass_tokens.py` 从 `glass-core/src/tokens.rs` 生成，禁止手改色值。
2. **严格同心圆角**：Windows 调用 `glass_ui::concentric_radius(...)`，Android 调用 `LiquidGlassTokens.concentricRadius(...)` / `LiquidSquircleShape`（无圆角算法开关）。
3. **顶部模糊栏全分辨率**：Android `GlassTopBlurBar`、`GlassTopAppBar`、`GlassScrollEdgeBar` 统一使用 `Modifier.frostedBackdropBlur`（Android 原生 `RenderEffect.createBlurEffect(..., CLAMP)`，`downscaleFactor = 1f`），不再使用会将 480dpi 顶栏降采样至 `11.31×` 的旧 `textureBlur` 路径；Skiko 侧 `MIN_LEVEL_SIGMA = 4.0f` 保持 3.25σ 核覆盖与约 2.8× 更高像素密度。
4. **`AppleGlass-17` 强制边缘**：双端所有非 `Identity` 玻璃统一使用高斯模糊（替代汽化）并强制叠加高光与两侧黑线（`colorBias = -0.3`）；仅 `reduceTransparency` 按无障碍规范关闭。Android 端所有玻璃（含 `GlassSurfaceRole` 角色玻璃）只保留 **一条** AppleGlass-17 面色路径：`agGlassFaceToneTinted` 把角色 tint 并入 clarity 驱动的 veil，不再有 `useAppleFace` 双路径或独立 tint overlay；悬浮类角色统一中性灰 tint（亮 `#F2F2F7` / 暗 `#8E8E8E`）。
5. **自动反色防频闪与下层采样（Android）**：`rememberAutoContrastInkColor` 采样**处理后的 sibling 下层 `LayerBackdrop`**（非原始页面内容），内置 `LiquidAutoContrastHysteresis`（EMA `0.28f` + 施密特滞回死区 浅色 `0.14/0.28`、深色 `0.24/0.42` + `240ms` 最短保持时间），且跳过 `alpha <= 0.05f` 透明像素与 `LayerBackdrop.isCurrentlyRecording()` 自采样。
6. **平滑滚动与统一按压反馈**：Windows 启用 `NATURAL_SYMMETRIC` + `NO_SNAP` 与 `PressFeedback`；Android 统一使用 `rememberGlassPressProgress` / `GlassMotion` 弹簧曲线。
7. **材质克制（嵌入内容纯色，玻璃只做悬浮修饰）**：页面内容流里的卡片 / 分组 / 面板一律纯色（亮 `#FFFFFF` / 暗 `#1B1C20` + hairline 边框，无模糊 / 折射 / 高光），Liquid Glass 只用于悬浮 chrome 与浮层（顶栏 / 工具栏 / tab bar / popover / 菜单 / sheet / alert / toast / tooltip 与交互控件本体）；控件内部不再嵌套玻璃面板。Windows 现状：`GlassCard` = 内容表面、`GlassPanel` = 悬浮表面，声明式 `card(..)` / `glass_panel(..)`（旧 `panel(..)` 已删除）。
8. **SwiftUI 27 排版与图标刻度**：大标题 34 Bold、分节标题 20 Bold、正文 16 Medium、控件标签 15 SemiBold/Bold、caption 13/12；图标默认 22dp（工具栏 23、列表行 25、大图标 / 空状态 30）；**顶栏标题水平居中**（`glass_view::top_bar(..)`，56dp 高、20dp Bold，左右对称槽位）。Windows token 位于 `windows/glass-core/src/type_scale.rs`（`TypeScale` / `IconScale`）。

---

## 7. Android 端当前验收快照（2026-12-31）

| 检查项 | 结果 |
| :--- | :--- |
| 单元 / UI 测试 | `:glassui-blur:desktopTest`、`:glassui-glass:desktopTest`（163 项）、`:glassui-material:desktopTest` 全绿 |
| Android 构建 | `:example:android:assembleDebug` 成功（`GlassUI-v1.1.0(6)-debug.apk`）；展示应用 5 个主 tab 与主题设置页为 **100% 纯 GlassUI** |
| Token 同步与仓库结构 | `sync_glass_tokens.py --check` **OK**；`windows/`（Windows）与 `android/`（Android/KMP）双端完整工程直接纳入根仓库（已移除冗余 `android-overlay/` 与 `LiquidTab/`） |
| MuMu 视觉回归 | `android_visual_regression.py --serial 127.0.0.1:16416` **8/8 PASS**（全部 `mismatch_ratio = 0.0`） |
| 已知后续收敛项 | 在下个大版本移除已标记 `@Deprecated` 的 `GlassDialog`、`GlassTopAppBar`、`GlassDropdownField` 及旧 `GlassCard` / `TextField(value=...)` 重载；将 `AboutPage.kt` / `utils/PageUtils.kt` 迁移至纯 GlassUI |
