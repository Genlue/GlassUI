---
name: glassui
description: Use when building, modifying, styling, or debugging Windows (Rust `glass-view`) or Android / Compose Multiplatform (`glassui-glass`) applications with GlassUI 3.2.0 (Liquid Glass SwiftUI 27 design system). Covers declarative architecture, solid-vs-glass material discipline, layout & modifiers, overlays, state/ActionCx, cross-platform tokens, and verification commands.
---

# GlassUI 3.2.0 Usage Skill (Windows + Android / KMP)

GlassUI is a 100% declarative, SwiftUI 27-aligned Liquid Glass component library targeting **native Windows (Rust / D3D11 / Direct2D / DirectComposition)** and **Android / Compose Multiplatform (AGSL / SkSL)**.

---

## 1. Non-Negotiable Design Rules (SwiftUI 27 Discipline)

Apply these rules on **both** platforms without exception:

1. **Embedded content is SOLID; Liquid Glass is only for floating chrome & overlays.**
   - **Solid (`#FFFFFF` light / `#1B1C20` dark + hairline border):** `card` / `GlassCard` (default `Solid`), `GlassFormSection`, `GlassGroupBox`, `GlassDisclosureGroup`, `table` / `GlassTable`, `date_picker` / `GlassDatePicker`, `tree_view` / `GlassTreeView`, `GlassSwipeRow`, `GlassReorderList`, `GlassEmptyState`.
   - **Floating Liquid Glass:** `window_shell` docked sidebar, `top_bar` / `GlassTopBar`, `GlassNavigationBar`, `GlassNavigationRail`, `glass_panel` / `GlassLayeredSurface`, modals (`sheet` / `alert` / `action_sheet` / `popover` / `menu` / `toast` / `tooltip`), and floating interactive buttons/controls.
   - Never cover an entire page in glass panels — pages read as *solid background + solid content cards + restrained floating glass chrome*.
2. **Optical & color token single source of truth.**
   - Canonical tokens live in `design-contract/contract.v1.json` and generate Rust `contract_generated.rs` plus Android `DesignContractGenerated.kt` / `GlassTokensGenerated.kt`.
   - Floating glass tint family: neutral light grey `#F2F2F7` (light mode) and translucent dark charcoal `#262629` with light ink `#F5F5F7` (dark mode; Sidebar `#222225`, InputGlass `#2A2A2E`).
   - After editing `design-contract/contract.v1.json`, always run `python tools/sync_design_contract.py` and verify with `python tools/sync_design_contract.py --check`.
3. **Shapes, clipping & press feedback.**
   - Square glass icon buttons are always pure circles; wide buttons are continuous capsules (`CircleShape` / clamped half-height radius).
   - Never draw rectangular press masks over rounded/capsule controls (on Android, pass `indication = null` or a shape-matched `GlassIndication(shape = ...)` on custom clickable containers).
   - Embedded cards (`card` / `GlassCard` / `GlassFormSection`) never clip their children so press swell (`> 1.0x`) and ambient shadows near edges stay intact.
4. **Zero imperative leaks in application code.**
   - Windows apps depend **only** on `glass-view` (never hand-compute `Rect`, `hit_test`, `pointer_*`, `begin_d2d`, or `present`).
   - Android pages wrap in `GlassScene` and **never** manually wire `rememberLayerBackdrop`, `Modifier.layerBackdrop`, `zIndex`, or pass `backdrop =` into components.

---

## 2. Building Windows Apps (`windows/glass-view`)

### 2.1 Minimal Project Setup

`Cargo.toml`:
```toml
[dependencies]
glass-view = { path = "../glass-view" }
```

`src/main.rs` — pure `State -> Element` with declarative `.preferred_color_scheme(...)` (zero side effects in `body`):
```rust
use glass_view::host::{launch, AppOptions};
use glass_view::prelude::*;

struct MyApp {
    page: State<usize>,
    dark: State<bool>,
    sheet_open: State<bool>,
    confirm_open: State<bool>,
    draft: State<String>,
}

impl App for MyApp {
    fn new(cx: &mut AppCx) -> Self {
        Self {
            page: cx.use_state(|| 0usize),
            dark: cx.use_state(|| cx.dark()),
            sheet_open: cx.use_state(|| false),
            confirm_open: cx.use_state(|| false),
            draft: cx.use_state(String::new),
        }
    }

    fn body(&mut self, cx: &mut Cx) -> Element {
        let want_dark = self.dark.get();
        let page = self.page.clone();
        let sidebar = SidebarSpec::new("MyApp")
            .section_title("导航")
            .item(SidebarItem::new(Icon::Home, "概览").on_select({ let p = page.clone(); move || p.set(0) }))
            .item(SidebarItem::new(Icon::Gear, "设置").on_select(move || page.set(1)))
            .active(self.page.get());

        let open_sheet = self.sheet_open.clone();
        let open_confirm = self.confirm_open.clone();
        let detail = vstack(vec![
            top_bar("概览", vec![], vec![
                icon_button(Icon::Plus).on_click(move || open_sheet.set(true)),
            ]),
            scroll_view(
                vstack(vec![
                    card(
                        vstack(vec![
                            text("深色模式").font_size(16.0).font_weight(FontWeight::SemiBold),
                            toggle(self.dark.clone()),
                            button("删除演示")
                                .style(GlassButtonStyle::Destructive)
                                .on_click(move || open_confirm.set(true)),
                        ])
                        .align(Align::Start)
                        .spacing(10.0),
                    ),
                ])
                .padding(16.0)
                .spacing(12.0),
            )
            .flex(1.0),
        ]);

        let close_sheet = self.sheet_open.clone();
        let close_confirm = self.confirm_open.clone();
        let alert_opts = AlertOptions::new("确认操作？")
            .message("此操作演示直接通过 ActionCx 弹出 Toast。")
            .buttons(vec![
                AlertButton::destructive_cx("确认", |acx| acx.toast("已完成")),
                AlertButton::cancel("取消", || {}),
            ]);

        window_shell(sidebar, detail)
            .sheet(self.sheet_open.get(), move || close_sheet.set(false), || {
                glass_panel(
                    vstack(vec![
                        text("新建项").font_size(20.0).font_weight(FontWeight::Bold),
                        text_field(self.draft.clone()).placeholder("输入标题").focused(true),
                    ])
                    .spacing(12.0),
                )
                .role(GlassSurfaceRole::Modal)
                .padding(20.0)
                .width(400.0)
            })
            .alert(self.confirm_open.get(), alert_opts, move || close_confirm.set(false))
            .preferred_color_scheme(if want_dark { ColorMode::Dark } else { ColorMode::Light })
    }
}

fn main() {
    launch::<MyApp>(AppOptions {
        title: "MyApp".into(),
        width: 1080.0,
        height: 720.0,
        ..Default::default()
    });
}
```

### 2.2 Windows API Quick Reference (`use glass_view::prelude::*;`)

| Category | Constructors & Key Modifiers |
| --- | --- |
| **Shell & Bars** | `window_shell(SidebarSpec, detail)`, `top_bar(title, leading, trailing)` |
| **Layout** | `vstack`, `hstack` (2-pass flex wrap remeasure), `zstack`, `grid(cols, kids)`, `wrap(kids)`, `custom_layout(layout, kids)` (`CustomLayout` + `LayoutProposal`), `virtual_list` / `virtual_grid` (`VirtualWindow`), `scroll_view(child)` (bounded measurement), `spacer()`, `divider()`, `if_else`, `optional`, `for_each` |
| **Runtime & Lifecycle** | `.environment(|env| ..)` / `.environment_tint(color)` / `.contrast(ContrastPreference)` / `.reduce_transparency(bool)` / `.reduce_motion(bool)` / `.layout_direction(LayoutDirection)`, `Cx::with_scope(key, \|cx\| ..)`, `Runtime::mount_instance`, `with_transaction` / `with_animation` / `without_animation` (+ completion), `.on_appear` / `.on_disappear` / `.task(\|token\| ..)` (`CancellationToken`), `observe_reads` |
| **Semantics & Presentation** | `.accessibility_label` / `.accessibility_hint` / `.accessibility_value` / `.accessibility_role` / `.accessibility_hidden` / `.accessibility_merge_descendants` / `.accessibility_action` (`Runtime::semantic_tree` + UIA bridge), `Runtime::presentations` / `top_modal_presentation` / `dismiss_top_presentation`, `Runtime::geometry_of_key` (`CoordinateSpace`) |
| **Layout Rules** | In `vstack().align(Align::Start)`, compact buttons keep intrinsic width while `divider()`, `grid`, `wrap`, `list_row`, `.fill()`, and rows containing `spacer()`/`.flex(...)` expand to container width |
| **Surfaces** | `card(child)` (solid content), `glass_panel(child).role(GlassSurfaceRole::...).liquid_glass_effect(LiquidGlassEffect::...)` (floating glass), `.standard_material(StandardMaterial::..., radius)`, `rectangle()`, `badge(label)` |
| **Controls** | `button`, `icon_button`, `toggle`, `checkbox`, `radio_group`, `slider`, `slider_range`, `stepper`, `segmented`, `picker`, `disclosure`, `progress`, `progress_ring`, `gauge` |
| **Inputs** | `text_field`, `secure_field`, `search_field`, `text_editor` — support `.placeholder(...)`, `.focused(bool)`, `.on_submit` / `.on_submit_cx` |
| **Lists & Data** | `list_row(selected, content)`, `selectable_list(items, selection, key, row)`, `table(headers, rows, selection)`, `tree_view(nodes, expanded, selection)` (`TreeNode`), `date_picker(year, month, day)`, `color_picker(palette, color)` |
| **Charts** | `bar_chart`, `area_chart`, `donut_chart`, `sparkline`, `heatmap_chart`, `scatter_chart`, `chart_palette(accent, first)`; modifiers `.chart_axes(true)`, `.x_labels(&[...])`, `.chart_legend(&[...])`, `.chart_unit("k")` (built-in hover tooltip) |
| **Events & ActionCx** | `.on_click` / `.on_click_cx`, `.on_right_click` / `.on_right_click_cx` (bubbles up), `.on_hover_cx`, `.on_press_cx`, `.on_drag`, `.on_double_click`. `ActionCx` supports `toast`, `toast_with`, `request_focus`, `toggle_sidebar`, `set_dark` |
| **Overlays** | `.sheet` / `.sheet_cx`, `.full_screen_cover` / `.full_screen_cover_cx`, `.alert` / `.alert_cx` (`AlertButton::{new_cx, cancel_cx, destructive_cx}`), `.action_sheet` / `.action_sheet_cx`, `.popover` / `.popover_cx`, `.menu` / `.menu_aligned(presented, Align::End, items, on_dismiss)` / `*_cx` (`MenuItem::on_select_cx`), `.tooltip(text)` |
| **Appearance** | Root `.preferred_color_scheme(ColorMode::Light / Dark / System)` for global theme; `.dark(bool)` for local subtree override; `AppOptions` supports `clarity` / `accent_policy` / `reduce_transparency` / `contrast` / `reduce_motion` / `layout_direction` |

### 2.3 Windows Verification & Headless Capture

```powershell
cd windows
cargo test --workspace --no-fail-fast
cargo build --workspace --bins

# Headless deterministic capture (supports --dark, --size WxH, --click x,y, --right-click x,y, --hover x,y, --press x,y)
cargo run -p glass-starter -- --dark --shot ..\starter-dark.png
```

---

## 3. Building Android / KMP Apps (`android/glassui-glass`)

### 3.1 App & Page Skeleton (Zero Manual `backdrop`)

Wrap the app root once in `GlassTheme` + `GlassUITheme` + root `GlassScene`. Nested pages also use `GlassScene` — their overlays automatically hoist to the outermost `GlassScene` above `GlassNavigationBar` / `GlassNavigationRail`, sample the composited backdrop (including bars underneath), play full enter/exit transitions, and intercept system Back in topmost `zIndex` order.

```kotlin
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.glass.*
import top.yukonga.glassui.kmp.material.LiquidGlassTokens

@Composable
fun MyScreen(padding: PaddingValues) {
    val isDark = isGlassDarkTheme()
    val pageBg = LiquidGlassTokens.pageBackground(isDark)
    var showSheet by remember { mutableStateOf(false) }
    var showAlert by remember { mutableStateOf(false) }
    var showConfirm by remember { mutableStateOf(false) }
    var showPopover by remember { mutableStateOf(false) }
    var pickerIdx by remember { mutableIntStateOf(0) }

    GlassScene(
        modifier = Modifier.fillMaxSize().background(pageBg),
        pageContent = {
            LazyColumn(
                modifier = Modifier
                    .fillMaxSize()
                    .glassSheet(
                        visible = showSheet,
                        onDismissRequest = { showSheet = false },
                        title = "编辑",
                        detent = GlassSheetDetent.Medium,
                        doneLabel = "完成",
                    ) {
                        Text("Sheet 内容")
                    }
                    .glassAlert(
                        visible = showAlert,
                        title = "确认删除？",
                        message = "此操作不可撤销。",
                        confirmText = "删除",
                        cancelText = "取消",
                        destructive = true,
                        onConfirm = { showAlert = false },
                        onDismissRequest = { showAlert = false },
                    )
                    .glassConfirmationDialog(
                        visible = showConfirm,
                        title = "选择操作",
                        actions = listOf(
                            GlassDialogAction("导出") { /* ... */ },
                            GlassDialogAction("删除", destructive = true) { /* ... */ },
                        ),
                        onDismissRequest = { showConfirm = false },
                        cancelText = "取消",
                    ),
                contentPadding = PaddingValues(
                    top = padding.calculateTopPadding() + 64.dp,
                    bottom = padding.calculateBottomPadding() + 96.dp,
                    start = 16.dp,
                    end = 16.dp,
                ),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                item {
                    GlassFormSection(title = "基础控件") {
                        GlassPicker(listOf("选项 1", "选项 2", "选项 3"), pickerIdx, { pickerIdx = it })
                        GlassDivider()
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            GlassButton("打开 Sheet", onClick = { showSheet = true })
                            GlassButton(
                                text = "气泡",
                                onClick = { showPopover = !showPopover },
                                modifier = Modifier.glassPopover(
                                    visible = showPopover,
                                    onDismissRequest = { showPopover = false },
                                ) {
                                    Text("锚定气泡内容")
                                },
                            )
                        }
                    }
                }
            }
        },
        overlayContent = {
            GlassTopBar(
                title = "首页",
                modifier = Modifier.align(Alignment.TopCenter),
                applyDefaultInsets = false,
                contentPadding = PaddingValues(
                    start = 12.dp,
                    end = 12.dp,
                    top = padding.calculateTopPadding() + 6.dp,
                    bottom = 8.dp,
                ),
                trailing = {
                    GlassIconButton(onClick = { showConfirm = true }, contentDescription = "更多") {
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.More),
                            contentDescription = null,
                            tint = LiquidGlassTokens.primaryInk(isDark),
                            modifier = Modifier.size(GlassIconSize.Toolbar).graphicsLayer { rotationZ = 90f },
                        )
                    }
                },
            )
        },
    )
}
```

### 3.2 Android / KMP API Quick Reference (`top.yukonga.glassui.kmp.glass.*`)

| Category | Preferred APIs |
| --- | --- |
| **Theme & Scene** | `GlassApp(...)` *(Preferred one-shot root)*, `GlassUITheme(isDark = ...)`, `GlassScene(pageContent, overlayContent, toastState)`, `isGlassDarkTheme()` |
| **Presentation Modifiers** *(Preferred)* | `Modifier.glassSheet`, `Modifier.glassFullScreenCover`, `Modifier.glassAlert`, `Modifier.glassConfirmationDialog`, `Modifier.glassPopover`, `Modifier.glassContextMenu`, `Modifier.glassHelp` |
| **Chrome & Navigation** | `GlassTopBar` (pass `onBack` for automatic round glass back button; never put theme switches in leading slot), `GlassNavigationBar`, `GlassNavigationRail`, `GlassToolbarOverflowMenu`, `GlassSearchOverlay` (auto-hoisted), `GlassSplitView`, `GlassInspector` |
| **Solid Containers** | `GlassCard` (default `GlassSurfaceStyle.Solid`), `GlassFormSection`, `GlassGroupBox`, `GlassDisclosureGroup`, `GlassTable`, `GlassTreeView`, `GlassListRow`, `GlassLabeledContent`, `GlassDivider`, `GlassSectionHeader`, `GlassSwipeRow`, `GlassReorderList`, `GlassEmptyState`, `GlassDropZone` |
| **Buttons & Controls** | `GlassButton` (`Glass`, `GlassProminent`, `Tinted`, `Bordered`, `Plain`, `Destructive`), `GlassIconButton`, `GlassControlGroup`, `GlassMenuButton`, `GlassLink`, `GlassToggle`, `GlassCheckbox`, `GlassRadioGroup`, `GlassSlider`, `GlassStepper`, `GlassProgressView`, `GlassProgressSpinner`, `GlassGauge`, `GlassLinearGauge`, `GlassToastHost` + `rememberGlassToastState()` |
| **Selectors & Inputs** | `GlassPicker` (anchored; latches open index & dismisses immediately on selection with zero flicker), `GlassSegmentedPicker`, `GlassInlinePicker`, `GlassWheelPicker`, `GlassNumberPicker`, `GlassDatePicker`, `GlassMultiDatePicker`, `GlassTimePicker`, `GlassColorPicker`, `GlassTextField`, `GlassSearchField`, `GlassSecureField`, `GlassTextEditor`, `GlassSearchScopeBar` |
| **Charts** | `GlassBarChart`, `GlassAreaChart`, `GlassDonutChart`, `GlassSparkline`, `GlassHeatmapChart`, `GlassScatterChart` |
| **Appearance & Design Contract** | `ColorEnvironment` / `LocalColorEnvironment`, `AccentPolicy`, `ForegroundRole` (5-level), `SurfaceRole`, `ComponentStyleResolver`, `StandardMaterial` vs `LiquidGlassEffect` (`Regular`/`Clear`/`Identity` + `.interactive()`/`.tint()`) |
| **Glass Surface & Fusion** | `GlassLayeredSurface`, `GlassEffectContainer`, `GlassFusionContainer` + `Modifier.glassFusionMember`, `Modifier.standardMaterial`, `Modifier.glassEffect`, `Modifier.glassPanel`, `Modifier.liquidAutoContrastContent` (all accept `LiquidGlassEffect` and auto-inherit backdrop from enclosing `GlassScene` / `GlassEffectContainer`) |

### 3.3 Android Verification Commands

```powershell
cd android
$env:ANDROID_HOME = "C:\Users\25659\AppData\Local\Android\Sdk"
.\gradlew.bat :glassui-glass:desktopTest :example:android:assembleDebug --no-daemon

# Design Contract parity check (covers palette, typography, spacing, shapes, motion & 12 glass roles)
python tools/sync_design_contract.py --check

# Install & verify on emulator (e.g. MuMu 127.0.0.1:16416)
adb -s 127.0.0.1:16416 install -r example\android\build\outputs\apk\debug\GlassUI-v1.1.0(20)-debug.apk
```

---

## 4. Common Anti-Patterns to Avoid

| Anti-Pattern | Correct Pattern |
| --- | --- |
| Calling `cx.set_dark(...)` inside Windows `App::body` | Attach `.preferred_color_scheme(ColorMode::...)` on the root `Element` |
| Staging a `flash: State<Option<String>>` to emit a Toast from Windows Sheet/Alert | Use `.on_click_cx`, `AlertButton::*_cx`, `MenuItem::on_select_cx`, or `.sheet_cx` / `.alert_cx` and call `acx.toast(...)` directly |
| Manually calling `rememberLayerBackdrop` / `.layerBackdrop(...)` / passing `backdrop =` in Android pages | Wrap in `GlassScene(pageContent = { ... }, overlayContent = { ... })` and let all components inherit automatically |
| Using `android.graphics.RenderEffect.createBlurEffect` on Android | Always use `glassui-blur`'s AGSL separable Gaussian blur (`liquidVibrancyBlur` / `frostedBackdropBlur`) |
| Writing `.clickable { ... }` on a rounded/pill Android container without `indication` | Pass `interactionSource = remember { MutableInteractionSource() }, indication = null` or `GlassIndication(shape = yourShape)` |
| Putting glass blur on embedded cards, tables, or date pickers | Keep embedded panels solid (`card` / `GlassCard` / `GlassFormSection` / `GlassTable` / `GlassDatePicker`) |
| Adding theme toggles to `GlassTopBar`'s leading slot | Reserve `leading` strictly for navigation (`onBack` / sidebar toggle); put theme mode controls inside Settings content |
