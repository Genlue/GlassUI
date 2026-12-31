//! 4-page interactive showcase host powered by the reusable `glass-ui` component library.
//!
//! Pages:
//! - Page 0: 概览 Overview (SwiftUI 27 calm monochrome hierarchy + quick preview)
//! - Page 1: 组件库 Controls (COMPLETE button styles, IconButtons, Toolbar groups,
//!           LIVE GPU `smin` `GlassEffectContainer` liquid fusion lab, GlassToggle/Slider/Picker!)
//! - Page 2: 光学材质 Optics (Regular/Clear/Overlay/Prominent studies, high-contrast auto-contrast,
//!           pure vertical top/bottom highlight, 5-level top blur pyramid)
//! - Page 3: 三端映射 Mapping (1:1 SwiftUI 27 ↔ Android ↔ Windows table + live JSON contract!)

use glass_core::{ColorF, GlassSurfaceRole, LiquidGlass, MaskTarget, Rect, ACCENT_PRESETS};
use glass_ui::{
    draw_icon, draw_input_label, draw_text, fill_rect, fill_rrect, stroke_rrect, CommandEntry,
    ContextMenuItem, GlassAccordion, GlassActionButtons, GlassAlert, GlassAreaChart, GlassAvatar,
    GlassBadge, GlassBarChart, GlassBreadcrumbBar, GlassButton, GlassButtonStyle, GlassCard,
    GlassCheckbox, GlassColorPicker, GlassColorPickerPanel, GlassComboBox, GlassCommandPalette,
    GlassConfirmationDialog, GlassContext, GlassContextMenu, GlassDatePicker, GlassDesktopWidget,
    GlassDonutChart, GlassDropZone, GlassEffectContainer, GlassEmptyState, GlassFilterChips,
    GlassFormSection, GlassGauge, GlassIconButton, GlassImageFrame, GlassInspector, GlassKeyHint,
    GlassLabeledContent, GlassLink, GlassListRow, GlassMenuBar, GlassMenuButton, GlassNumberPicker,
    GlassOverflowMenu, GlassPagination, GlassPicker, GlassPopover, GlassProgressView,
    GlassRadioGroup, GlassRangeSlider, GlassRating, GlassReorderList, GlassScrollbar,
    GlassSearchField, GlassSectionHeader, GlassSecureField, GlassSegmentedPicker, GlassSheet,
    GlassSidebar, GlassSkeleton, GlassSlider, GlassSparkline, GlassStatusBanner, GlassStepper,
    GlassSubmenu, GlassSwipeRow, GlassTabItemExt, GlassTabView, GlassTable, GlassTextEditor,
    GlassTextField, GlassTickSlider, GlassTimePicker, GlassToast, GlassToggle, GlassTokenField,
    GlassToolbar, GlassTooltip, GlassTreeNode, GlassTreeView, HistoryNavCapsule, Icon,
    ImageLoadState, ResponsiveToolbarItem, RichMenuItem, SidebarFooter, SidebarNavItem,
    SidebarOptions, SidebarSurface, SidebarToggleCapsule, Text, ToolbarItem, TrafficLights,
};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows_numerics::Vector2;

use crate::app::{
    AppState, HitTarget, SidebarPage, MASK_PRESETS, TOP_BAR_DRAG_H, TOP_BLUR_SLIDER_COUNT,
    TUNING_ROLE_SLIDER_COUNT,
};

/// Height of the DisclosureGroup child-content slot (controls + badge) in the demo.
const DISCLOSURE_BODY_H: f32 = 104.0;

/// Renders one complete frame using `glass-ui` components over `glass-win`.
pub fn render_frame(engine: &mut GlassEngine, state: &mut AppState) {
    let is_dark = state.is_dark();
    let accent = state.theme.accent_color();

    let bg = state.theme.window_bg(is_dark);
    let chrome_res = state.theme.resolve_role(GlassSurfaceRole::Chrome, is_dark);

    state.reset_page_hit_rects();

    let use_live_liquid = engine.sidebar_liquid_ready
        && !state.is_shot_mode
        && state.split.show_sidebar
        && state.split.sidebar.w > 2.0;

    // STAGE 1: Clear swapchain to transparent where the independent `Smooth-U` `Glass::Liquid`
    // (`GpuLens` + own `IDXGISwapChain1`) visual sits behind the sidebar!
    if use_live_liquid {
        engine.clear_backbuffer([0.0, 0.0, 0.0, 0.0]);
    } else {
        engine.clear_backbuffer([bg.r, bg.g, bg.b, 1.0]);
    }

    // STAGE 2: Record solid clean monochrome content layer into `pool.page`.
    engine.begin_d2d(
        Some(&engine.pool.page),
        Some(if use_live_liquid {
            [0.0, 0.0, 0.0, 0.0]
        } else {
            bg.to_array()
        }),
    );
    if use_live_liquid {
        let sb_r = state.split.sidebar.right();
        fill_rect(
            engine,
            Rect::new(sb_r, 0.0, (state.win_w_dp - sb_r).max(0.0), state.win_h_dp),
            bg,
        );
    }
    match state.active_tab {
        0 => render_overview_solid(engine, state, is_dark, accent),
        1 => render_controls_solid(engine, state, is_dark, accent),
        2 => render_optics_solid(engine, state, is_dark, accent),
        3 => render_mapping_solid(engine, state, is_dark, accent),
        _ => render_tuning_solid(engine, state, is_dark, accent),
    }
    engine.end_d2d();

    // STAGE 2b: Verbatim `Smooth-U` `Glass::Liquid` Sidebar overlay (tint veil + crisp nav items).
    // Uses the live resolved `GlassSurfaceRole::Sidebar` veil (defaults to 75%–85%, tunable in `参数调节`).
    let sidebar_res = state.theme.resolve_role(GlassSurfaceRole::Sidebar, is_dark);
    if state.split.show_sidebar && state.split.sidebar.w > 2.0 {
        engine.begin_d2d(Some(&engine.pool.page), None);
        let theme_snap = state.theme;
        let sb_ctx = make_ctx_stub(engine, &theme_snap, is_dark, accent);
        let nav_items: [SidebarNavItem; 5] = [
            SidebarNavItem {
                icon: Icon::Home,
                label: "概览",
                label_en: "Overview",
            },
            SidebarNavItem {
                icon: Icon::Grid,
                label: "组件库",
                label_en: "Controls",
            },
            SidebarNavItem {
                icon: Icon::Sparkle,
                label: "光学材质",
                label_en: "Optics",
            },
            SidebarNavItem {
                icon: Icon::Columns,
                label: "三端映射",
                label_en: "Mapping",
            },
            SidebarNavItem {
                icon: Icon::Sliders,
                label: "参数调节",
                label_en: "Tuning",
            },
        ];
        let hovered_idx = match state.hovered {
            HitTarget::SidebarItem(i) => Some(i),
            _ => None,
        };
        let surface = if use_live_liquid {
            SidebarSurface::Veil(
                sidebar_res
                    .tint_color
                    .with_alpha(sidebar_res.tint_alpha.clamp(0.0, 1.0)),
            )
        } else {
            SidebarSurface::Solid
        };
        let footer = if use_live_liquid {
            SidebarFooter {
                title: "Smooth-U Liquid · 实时折射",
                subtitle: Some("Ctrl+B 折叠 · 滚轮上下滚动"),
            }
        } else {
            SidebarFooter {
                title: "实底侧栏 · 顶部金字塔模糊",
                subtitle: Some("Ctrl+B 折叠 · 滚轮上下滚动"),
            }
        };
        let options = SidebarOptions::new("GlassUI", &nav_items)
            .section_title("导航")
            .active(state.active_tab)
            .hovered(hovered_idx)
            .selection_pill(state.sidebar_pill_top.value, state.sidebar_pill_bot.value)
            .scroll(state.sidebar_scroll_y)
            .footer(footer)
            .surface(surface);
        let layout = GlassSidebar::draw(
            engine,
            &sb_ctx,
            state.split.sidebar,
            options,
            |engine, ctx, area| {
                // Demo-only catalog injected by the host, not hardcoded in the library.
                let groups: [(&str, &[(Icon, &str)]); 3] = [
                    (
                        "基础组件",
                        &[
                            (Icon::Plus, "按钮与胶囊"),
                            (Icon::Sliders, "滑块与开关"),
                            (Icon::Search, "文本与中文 IME"),
                            (Icon::ChevronDown, "选择器与步进"),
                        ],
                    ),
                    (
                        "材质与光学",
                        &[
                            (Icon::Sparkle, "标准 / 极清玻璃"),
                            (Icon::Star, "smin 液态融合"),
                            (Icon::Info, "纯上下高光"),
                            (Icon::Refresh, "9 点自动反色"),
                        ],
                    ),
                    (
                        "弹层与系统",
                        &[
                            (Icon::Columns, "分屏与侧栏"),
                            (Icon::Bell, "轻提示 Toast"),
                            (Icon::Lock, "锁定组件位置"),
                            (Icon::Warning, "对话框 Alert"),
                            (Icon::Folder, "目录与折叠组"),
                            (Icon::Link, "三端契约 JSON"),
                        ],
                    ),
                ];
                let mut sy = area.content_y;
                let txt_pri = ctx.txt_primary();
                let txt_sec = ctx.txt_secondary();
                let panel = area.viewport;
                for (hdr, entries) in groups {
                    draw_text(
                        engine,
                        hdr,
                        Rect::new(panel.x + 18.0, sy, panel.w - 36.0, 18.0),
                        10.5,
                        DWRITE_FONT_WEIGHT_SEMI_BOLD,
                        txt_sec,
                        DWRITE_TEXT_ALIGNMENT_LEADING,
                        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                        false,
                    );
                    sy += 24.0;
                    for (ic, name) in entries {
                        let row = Rect::new(panel.x + 12.0, sy, (panel.w - 24.0).max(0.0), 30.0);
                        if let Ok(b) = engine.brush(txt_sec.with_alpha(0.88)) {
                            draw_icon(
                                &engine.d2d_dc,
                                &engine.d2d_factory,
                                *ic,
                                row.x + 18.0,
                                row.center_y(),
                                14.0,
                                1.5,
                                &b,
                            );
                        }
                        draw_text(
                            engine,
                            name,
                            Rect::new(row.x + 36.0, row.y, row.w - 44.0, row.h),
                            12.0,
                            DWRITE_FONT_WEIGHT_NORMAL,
                            txt_pri.with_alpha(0.76),
                            DWRITE_TEXT_ALIGNMENT_LEADING,
                            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                            false,
                        );
                        sy += 32.0;
                    }
                    sy += 12.0;
                }
                sy - area.content_y
            },
        );
        state.sidebar_max_scroll = layout.max_scroll;
        for (i, r) in layout
            .item_rects
            .iter()
            .enumerate()
            .take(state.sidebar_rects.len())
        {
            state.sidebar_rects[i] = *r;
        }
        engine.end_d2d();
    }

    // Blit complete opaque scene (sidebar + content) to backbuffer.
    engine.blit_to_backbuffer(&engine.pool.page, false);

    // STAGE 3: Build shared GPU blur textures from `pool.page`:
    // - `pool.page`: crisp 0 dp (DesktopWidget at clarity = 0.0)
    // - `pool.blur_b`: `Chrome` role blur for all page chrome controls (`ctx.backdrop`)
    // - `pool.pyr_*`: fixed scroll-edge blur pyramid (independent of glass roles)
    // Every overlay resolves and blurs its role inside the component itself (GlassContext::overlay).
    if state.theme.top_blur_pyramid_enabled {
        engine.build_top_blur_pyramid(state.theme.top_blur_radius_scale);
    }

    let theme_snap = state.theme;
    let ctx = GlassContext::from_engine(engine, &theme_snap, is_dark, accent);

    // STAGE 4: Render REAL GPU Liquid Glass interactive controls inside the active page!
    match state.active_tab {
        0 => render_overview_glass(engine, &ctx, state),
        1 => render_controls_glass(engine, &ctx, state),
        2 => render_optics_glass(engine, &ctx, state),
        4 => render_tuning_glass(engine, &ctx, state),
        _ => {}
    }

    // STAGE 5: macOS 27 / SwiftUI 27 `.scrollEdgeEffectStyle(.soft)` top blur bar.
    // Carries its own delicate light/dark veil even at start, intensifies on scroll,
    // and reveals an ultra-faint bottom hairline only when scrolled away from origin.
    if state.theme.top_blur_pyramid_enabled {
        let scroll_t = (state.scroll_y / 24.0).clamp(0.0, 1.0);
        let bar_strength = (0.50 + 0.50 * scroll_t) * state.theme.top_blur_strength;
        let bar_veil_a =
            ((0.68 + 0.14 * scroll_t) * state.theme.top_blur_veil_alpha).clamp(0.0, 1.0);
        let bar_tint = ColorF::from_hex(state.theme.mask_rgb(MaskTarget::TopBlurBar, is_dark))
            .with_alpha(bar_veil_a);
        engine.draw_top_blur_pyramid_in_rect(
            state.split.content,
            state.theme.top_blur_height_dp,
            bar_strength,
            bar_tint,
        );

        if state.scroll_y > 1.0 {
            let line_a = (if is_dark { 0.09 } else { 0.065 }) * scroll_t;
            let line_col = if is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, line_a)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, line_a)
            };
            engine.begin_d2d(None, None);
            fill_rect(
                engine,
                Rect::new(state.split.content.x, 52.0, state.split.content.w, 1.0),
                line_col,
            );
            engine.end_d2d();
        }
    }

    // STAGE 5b: Sidebar top progressive Gaussian blur pyramid (`[32, 18, 8, 2, 0] dp`)
    // Deep top shelf covering the entire traffic-light & capsule zone, cascading smoothly down to 88 dp!
    if state.split.show_sidebar && state.split.sidebar.w > 2.0 && state.sidebar_scroll_y > 0.5 {
        let sb_strength =
            (state.sidebar_scroll_y / 22.0).clamp(0.0, 1.0) * state.theme.top_blur_strength;
        let sb_bg = state.theme.sidebar_bg(is_dark);
        let sb_veil = (if use_live_liquid {
            sidebar_res.tint_alpha.clamp(0.0, 1.0)
        } else {
            0.84
        }) * state.theme.top_blur_veil_alpha;
        if sb_veil > 0.005 {
            engine.draw_sidebar_pyramid_in_rect(
                state.split.sidebar,
                state.theme.sidebar_blur_height_dp,
                sb_strength,
                sb_bg.with_alpha(sb_veil),
            );
        }
    }

    // STAGE 5c: Authentic macOS overlay scrollbars (`NSScroller.Style.overlay`),
    // inset cleanly below the toolbar blur bar and above the sidebar footer!
    let content_vp = Rect::new(
        state.split.content.x,
        54.0,
        state.split.content.w,
        (state.win_h_dp - 54.0).max(40.0),
    );
    let content_total_h = content_vp.h + state.max_scroll;
    GlassScrollbar::draw(
        engine,
        &ctx,
        &mut state.content_scrollbar,
        content_vp,
        state.scroll_y,
        state.max_scroll,
        content_total_h,
    );
    if state.split.show_sidebar && state.split.sidebar.w > 20.0 {
        let sb_vp = Rect::new(
            state.split.sidebar.x,
            50.0,
            state.split.sidebar.w - 1.0,
            (state.split.sidebar.h - 118.0).max(40.0),
        );
        let sb_total_h = sb_vp.h + state.sidebar_max_scroll;
        GlassScrollbar::draw(
            engine,
            &ctx,
            &mut state.sidebar_scrollbar,
            sb_vp,
            state.sidebar_scroll_y,
            state.sidebar_max_scroll,
            sb_total_h,
        );
    }

    // STAGE 6: Optional docked right `GlassInspector` (`Ctrl+I` or Controls-page toggle).
    // Uses `GlassSurfaceRole::Inspector` (live-tunable in `参数调节`).
    if state.split.show_inspector && state.split.inspector.w > 24.0 {
        let insp_res = state
            .theme
            .resolve_role(GlassSurfaceRole::Inspector, is_dark);
        let frame = GlassInspector::draw(
            engine,
            &ctx,
            state.split.inspector,
            "检视面板 · Inspector",
            Some("Ctrl+I 切换 · 独立角色材质"),
            state.hovered == HitTarget::ExtInspectorClose,
            false,
        );
        state.ext_inspector_close_rect = frame.close_btn;
        engine.begin_d2d(None, None);
        let bw = (frame.body.w - 32.0).max(40.0);
        let rows = [
            (
                "全局通透度",
                format!("{:.0}%", state.theme.glass_clarity * 100.0),
            ),
            ("检视模糊", format!("{:.1} dp", insp_res.blur_dp)),
            ("检视遮罩", format!("{:.0}%", insp_res.tint_alpha * 100.0)),
            (
                "当前页面",
                SidebarPage::ALL[state.active_tab].label().to_string(),
            ),
            (
                "外观模式",
                if is_dark {
                    "深色 Dark"
                } else {
                    "浅色 Light"
                }
                .to_string(),
            ),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            GlassLabeledContent::draw(
                engine,
                &ctx,
                Rect::new(
                    frame.body.x + 16.0,
                    frame.body.y + 12.0 + i as f32 * 30.0,
                    bw,
                    28.0,
                ),
                k,
                v,
                i < 3,
            );
        }
        engine.end_d2d();
    }

    // STAGE 8: Unified Top Header Capsule System (exact centerline `y = 26 dp`, exact macOS traffic lights!).
    // Copy the composited backbuffer (including the SwiftUI 27 ScrollEdge top blur bar & sidebar pyramid)
    // into `pool.combined`, and apply the macOS 27 gray-tinted capsule glass matching the real captures:
    // - Dark: neutral graphite `#4A494E @ 0.64` (reads cleanly as `#424142` over `#18–#25` chrome)
    // - Light: subtle cool gray `#DFDFE4 @ 0.34` (reads cleanly off `#FFFFFF` with `#EAEAEA` rim!)
    if let Some(bb) = engine.backbuffer_tex.as_ref() {
        unsafe {
            engine
                .d3d_ctx
                .CopyResource(&engine.pool.combined.texture, bb);
        }
    }
    // Top header capsules obey `GlassSurfaceRole::Chrome` live tint color, alpha & blur!
    let header_tint = chrome_res.tint_color;
    let chrome_ctx = GlassContext {
        backdrop: &engine.pool.combined,
        crisp_backdrop: &engine.pool.combined,
        tint: header_tint,
        glass: ctx.glass.with_tint(header_tint),
        ..ctx
    };
    render_top_chrome(engine, &chrome_ctx, state);

    // STAGE 9: Every overlay resolves & blurs through its OWN exact `GlassSurfaceRole` on full-res `role_tmp`!

    if !state.floating_popup_active
        && state.picker_anim.value > 0.01
        && state.picker_trigger_rect.w > 1.0
    {
        let options = [
            "标准 Regular (4dp)",
            "极清 Clear (2dp)",
            "弹层 Overlay (8dp)",
            "无玻璃 Identity",
        ];
        let phov = match state.hovered {
            HitTarget::PickerOption(i) => Some(i),
            _ => None,
        };
        state.picker_menu_rect = GlassPicker::draw_menu_aligned(
            engine,
            &ctx,
            state.picker_trigger_rect,
            &options,
            state.picker_selected,
            phov,
            state.win_h_dp,
            state.picker_anim.value,
        );
    }

    // Popover / Tooltip / CommandPalette / Calendar share `GlassSurfaceRole::Popover`

    if !state.floating_popup_active
        && state.popover_anim.value > 0.01
        && state.trigger_popover_rect.w > 1.0
    {
        state.popover_rect = GlassPopover::draw(
            engine,
            &ctx,
            state.trigger_popover_rect,
            248.0,
            96.0,
            "GlassPopover · 锚定气泡",
            "带三角指示箭头的液态玻璃气泡，采样下方应用内模糊层并保持纯上下高光。",
            state.popover_anim.value,
        );
    } else {
        state.popover_rect = Rect::default();
    }

    // Delayed hover tooltip (`.help(_:)`) on key chrome controls
    if !state.floating_popup_active
        && state.hover_timer > 0.45
        && !state.show_command_palette
        && !state.show_sheet
        && !state.show_alert
    {
        let tip = match state.hovered {
            HitTarget::SidebarToggle => Some((
                state.sidebar_toggle_rect.center_x(),
                state.sidebar_toggle_rect.bottom() + 42.0,
                "折叠 / 展开侧边栏 (Ctrl+B)",
            )),
            HitTarget::ThemeToggle => Some((
                state.theme_toggle_rect.center_x(),
                state.theme_toggle_rect.bottom() + 42.0,
                if is_dark {
                    "切换浅色模式"
                } else {
                    "切换深色模式"
                },
            )),
            HitTarget::ToolbarSearch => Some((
                state.toolbar_rect.x + 19.0,
                state.toolbar_rect.bottom() + 42.0,
                "命令面板 (Ctrl+K)",
            )),
            HitTarget::ToolbarInspector => Some((
                state.toolbar_rect.right() - 19.0,
                state.toolbar_rect.bottom() + 42.0,
                "前往参数调节 (Ctrl+I)",
            )),
            _ => None,
        };
        if let Some((ax, ay, text)) = tip {
            let op = ((state.hover_timer - 0.45) / 0.18).clamp(0.0, 1.0);
            GlassTooltip::draw(engine, &ctx, ax, ay, text, op);
        }
    }

    if state.toast_anim.value > 0.01 {
        GlassToast::draw(
            engine,
            &ctx,
            state.toast_rect,
            state.toast_action_rect,
            state.toast_message,
            "知道了",
            state.toast_anim.value,
        );
    }

    let menu_items: [ContextMenuItem; 5] = [
        ContextMenuItem {
            icon: Icon::Copy,
            label: "复制主题 JSON",
            shortcut: "Ctrl+C",
            destructive: false,
            divider_before: false,
        },
        ContextMenuItem {
            icon: Icon::Palette,
            label: "切换强调色",
            shortcut: "Ctrl+P",
            destructive: false,
            divider_before: false,
        },
        ContextMenuItem {
            icon: Icon::Sliders,
            label: "打开参数调节",
            shortcut: "Ctrl+I",
            destructive: false,
            divider_before: false,
        },
        ContextMenuItem {
            icon: Icon::SidebarLeft,
            label: "折叠侧边栏",
            shortcut: "Ctrl+B",
            destructive: false,
            divider_before: true,
        },
        ContextMenuItem {
            icon: Icon::Trash,
            label: "重置默认参数",
            shortcut: "Del",
            destructive: true,
            divider_before: false,
        },
    ];
    let menu_hover = match state.hovered {
        HitTarget::ContextMenuItem(i) => Some(i),
        _ => None,
    };
    if state.menu_anim.value > 0.01 {
        GlassContextMenu::draw(
            engine,
            &ctx,
            state.menu_rect,
            &menu_items,
            menu_hover,
            state.menu_anim.value,
        );
    }

    let cmd_entries: [CommandEntry; 5] = [
        CommandEntry {
            icon: Icon::Sparkle,
            label: "切换浅色 / 深色模式",
            hint: "Theme",
        },
        CommandEntry {
            icon: Icon::Palette,
            label: "循环切换强调色预设",
            hint: "Accent",
        },
        CommandEntry {
            icon: Icon::Grid,
            label: "前往组件库 (Controls)",
            hint: "Page 2",
        },
        CommandEntry {
            icon: Icon::Sliders,
            label: "打开参数调节中心",
            hint: "Tuning",
        },
        CommandEntry {
            icon: Icon::Columns,
            label: "折叠 / 展开左侧边栏",
            hint: "Ctrl+B",
        },
    ];
    GlassCommandPalette::draw(
        engine,
        &ctx,
        state.win_w_dp,
        state.win_h_dp,
        state.palette_rect,
        "搜索组件、光学参数或切换主题…",
        &cmd_entries,
        state.command_selected,
        state.palette_anim.value,
    );

    // Sheet / Alert / ConfirmationDialog share `GlassSurfaceRole::Modal` exact blur!
    let need_modal = state.sheet_anim.value > 0.01
        || state.alert_anim.value > 0.01
        || state.confirm_anim.value > 0.01;
    if need_modal {}

    if state.sheet_anim.value > 0.01 {
        let (cr, okr) = GlassSheet::draw(
            engine,
            &ctx,
            state.win_w_dp,
            state.win_h_dp,
            440.0,
            260.0,
            "GlassSheet · 模态弹层",
            "对应 SwiftUI 27 .sheet(isPresented:)",
            "外层采用 Overlay 级液态玻璃并柔化背景；正文内容嵌入高可读实体卡片，保障长文本阅读对比度。按 ESC 或点击下方按钮关闭。",
            state.sheet_anim.value,
        );
        state.sheet_cancel_rect = cr;
        state.sheet_confirm_rect = okr;
    }

    if state.alert_anim.value > 0.01 {
        let (cr, ar) = GlassAlert::draw(
            engine,
            &ctx,
            state.win_w_dp,
            state.win_h_dp,
            "恢复默认光学参数？",
            "这会将强调色、模糊半径、折射强度和侧栏层次全部重置为糅合版默认值。",
            "取消",
            "恢复默认",
            true,
            state.alert_anim.value,
        );
        state.alert_cancel_rect = cr;
        state.alert_confirm_rect = ar;
    }

    if !state.floating_popup_active
        && state.calendar_anim.value > 0.01
        && state.date_picker_rect.w > 1.0
    {
        let (_, prev_r, next_r, day_rects) = GlassDatePicker::draw_calendar_interactive(
            engine,
            &ctx,
            state.date_picker_rect,
            state.calendar_year,
            state.calendar_month,
            state.calendar_day,
            "",
            state.calendar_anim.value,
        );
        state.calendar_prev_rect = prev_r;
        state.calendar_next_rect = next_r;
        state.calendar_day_rects = day_rects;
    }
    if !state.floating_popup_active
        && state.ext_time_anim.value > 0.01
        && state.ext_time_rect.w > 1.0
    {
        state.ext_time_frame = GlassTimePicker::draw_popover(
            engine,
            &ctx,
            state.ext_time_rect,
            state.ext_time_hour,
            state.ext_time_min,
            state.ext_time_anim.value,
        );
    }
    if !state.floating_popup_active && state.ext_overflow_anim.value > 0.01 {
        if let Some(ov_anchor) = state.ext_overflow_trigger {
            let ov_items: [ResponsiveToolbarItem; 4] = [
                ResponsiveToolbarItem {
                    icon: Icon::Search,
                    label: "搜索",
                    active: false,
                    press_scale: 1.0,
                    visibility_priority: 30,
                    pinned_trailing: false,
                },
                ResponsiveToolbarItem {
                    icon: Icon::Share,
                    label: "分享",
                    active: false,
                    press_scale: 1.0,
                    visibility_priority: 10,
                    pinned_trailing: false,
                },
                ResponsiveToolbarItem {
                    icon: Icon::Bookmark,
                    label: "收藏",
                    active: false,
                    press_scale: 1.0,
                    visibility_priority: 5,
                    pinned_trailing: false,
                },
                ResponsiveToolbarItem {
                    icon: Icon::Plus,
                    label: "新建",
                    active: true,
                    press_scale: 1.0,
                    visibility_priority: 100,
                    pinned_trailing: true,
                },
            ];
            let ov_hov = match state.hovered {
                HitTarget::ExtOverflowItem(orig) => [1usize, 2].iter().position(|&x| x == orig),
                _ => None,
            };
            let (_, ov_rects) = GlassOverflowMenu::draw(
                engine,
                &ctx,
                ov_anchor,
                &ov_items,
                &[1, 2],
                ov_hov,
                state.ext_overflow_anim.value,
            );
            state.ext_overflow_item_rects = ov_rects;
        }
    }
    if !state.floating_popup_active
        && state.ext_combo_anim.value > 0.01
        && state.ext_combo_rect.w > 1.0
    {
        let chov = match state.hovered {
            HitTarget::ExtComboOption(i) => Some(i),
            _ => Some(state.ext_combo_selected),
        };
        let (_, crects) = GlassComboBox::draw_suggestions(
            engine,
            &ctx,
            state.ext_combo_rect,
            &[
                "Liquid Glass Regular",
                "Liquid Glass Clear",
                "SwiftUI 27 Toolbar",
                "GlassInspector",
            ],
            chov,
            state.ext_combo_anim.value,
        );
        state.ext_combo_item_rects = crects;
    }
    if !state.floating_popup_active
        && state.menu_btn_anim.value > 0.01
        && state.menu_btn_rect.w > 1.0
    {
        let m_items = [
            RichMenuItem::item(Icon::Sparkle, "标准玻璃", "⌘1").checked(state.picker_selected == 0),
            RichMenuItem::item(Icon::Palette, "切换强调色", "⌘P"),
            RichMenuItem::item(Icon::SidebarLeft, "折叠侧边栏", "⌘B").divider_before(true),
            RichMenuItem::item(Icon::Trash, "重置默认", "").destructive(true),
        ];
        let mhov = match state.hovered {
            HitTarget::MenuBtnDropdownItem(i) => Some(i),
            _ => None,
        };
        let (_, mrects) = GlassMenuButton::draw_menu(
            engine,
            &ctx,
            state.menu_btn_rect,
            178.0,
            &m_items,
            mhov,
            state.menu_btn_anim.value,
        );
        state.menu_btn_item_rects = mrects;
    }
    if !state.floating_popup_active && state.ext_menubar_anim.value > 0.01 {
        if let Some(mi) = state.ext_menubar_active {
            if let Some(anchor) = state.ext_menubar_rects.get(mi).copied() {
                let items: &[RichMenuItem] = match mi {
                    0 => &[
                        RichMenuItem::item(Icon::Plus, "新建窗口", "⌘N"),
                        RichMenuItem::item(Icon::Copy, "导出参数 JSON", "⌘E"),
                        RichMenuItem::item(Icon::Trash, "清空缓存", "")
                            .divider_before(true)
                            .destructive(true),
                    ],
                    1 => &[
                        RichMenuItem::item(Icon::Copy, "复制", "⌘C"),
                        RichMenuItem::item(Icon::Search, "全局搜索", "⌘K"),
                    ],
                    2 => &[
                        RichMenuItem::item(Icon::SidebarLeft, "切换侧边栏", "⌘B")
                            .checked(state.sidebar_open),
                        RichMenuItem::item(Icon::Sliders, "切换检视面板", "⌘I")
                            .checked(state.inspector_open),
                    ],
                    _ => &[
                        RichMenuItem::item(Icon::Info, "关于 GlassUI", ""),
                        RichMenuItem::item(Icon::Link, "查看三端映射", ""),
                    ],
                };
                let mhov = match state.hovered {
                    HitTarget::ExtMenuBarDropdownItem(i) => Some(i),
                    _ => None,
                };
                let (_, rects) = GlassSubmenu::draw(
                    engine,
                    &ctx,
                    (anchor.x, anchor.bottom() + 4.0),
                    174.0,
                    items,
                    mhov,
                    state.ext_menubar_anim.value,
                );
                state.ext_menubar_item_rects = rects;
            }
        }
    }

    // Custom mask-color HSV picker popover (Popover-role glass panel + GlassSlider controls).
    if !state.floating_popup_active {
        if let Some(mp) = state.mask_picker {
            let anchor = state.mask_custom_rect(mp.target, mp.dark);
            let pw = GlassColorPickerPanel::WIDTH;
            let ph = GlassColorPickerPanel::HEIGHT;
            let px = (anchor.right() - pw).clamp(
                state.split.content.x + 16.0,
                (state.win_w_dp - pw - 12.0).max(12.0),
            );
            let py = (anchor.y - ph - 8.0).max(TOP_BAR_DRAG_H + 10.0);
            let panel = Rect::new(px, py, pw, ph);
            state.mask_picker_rect = panel;
            let target_label = match mp.target {
                MaskTarget::Role(role) => role.label(),
                MaskTarget::TopBlurBar => "顶部模糊栏",
            };
            let title = format!(
                "自定义遮罩色 · {}（{}）",
                target_label,
                if mp.dark { "深色" } else { "浅色" }
            );
            let frame = GlassColorPickerPanel::draw(
                engine,
                &ctx,
                panel,
                &title,
                (mp.h, mp.s, mp.v),
                [
                    state.mask_picker_grab[0].value,
                    state.mask_picker_grab[1].value,
                    state.mask_picker_grab[2].value,
                ],
                mp.eyedropper,
                state.hovered == HitTarget::ColorPickerClose,
                state.hovered == HitTarget::ColorPickerEyedropper,
            );
            state.mask_picker_slider_rects = frame.sliders;
            state.mask_picker_close_rect = frame.close;
            state.mask_picker_eyedrop_rect = frame.eyedropper;
        }
    }

    if state.confirm_anim.value > 0.01 {
        let (acts, cancel_r) = GlassConfirmationDialog::draw(
            engine,
            &ctx,
            state.win_w_dp,
            state.win_h_dp,
            "确认操作 · ConfirmationDialog",
            "对应 SwiftUI 27 .confirmationDialog 动作弹层",
            &[
                ("导出当前分角色参数", false),
                ("重置全部参数为默认值", true),
            ],
            "取消",
            state.confirm_anim.value,
        );
        state.confirm_action_rects = acts;
        state.confirm_cancel_rect = cancel_r;
    }

    // Non-blocking flip present so 120Hz+ monitors are never stalled at 60Hz VSync!
    engine.present(false);
}

fn content_metrics(state: &AppState) -> (f32, f32) {
    let pad = 32.0;
    (
        state.split.content.x + pad,
        (state.split.content.w - pad * 2.0).max(320.0),
    )
}

fn make_ctx_stub<'a>(
    engine: &'a GlassEngine,
    theme: &'a glass_core::ThemeConfig,
    is_dark: bool,
    accent: ColorF,
) -> GlassContext<'a> {
    GlassContext {
        theme,
        is_dark,
        accent,
        appears_active: theme.appears_active,
        glass: LiquidGlass::regular(),
        overlay_glass: LiquidGlass::overlay(),
        tint: theme.glass_tint(is_dark, None),
        backdrop: &engine.pool.blur_b,
        crisp_backdrop: &engine.pool.page,
        overlay_backdrop: &engine.pool.pyr_8,
    }
}

// =============================================================================
// PAGE 0 — 概览 Overview
// =============================================================================
fn render_overview_solid(
    engine: &GlassEngine,
    state: &mut AppState,
    is_dark: bool,
    accent: ColorF,
) {
    let theme_snap = state.theme;
    let ctx = make_ctx_stub(engine, &theme_snap, is_dark, accent);
    let (col_l, col_w) = content_metrics(state);
    let mut y = 68.0 - state.scroll_y;
    let txt_pri = ctx.txt_primary();
    let txt_sec = ctx.txt_secondary();

    // Hero card
    let hero = Rect::new(col_l, y, col_w, 180.0);
    GlassCard::draw(engine, &ctx, hero, 18.0);
    GlassBadge::draw(
        engine,
        &ctx,
        Rect::new(hero.x + 26.0, hero.y + 22.0, 178.0, 24.0),
        "原生 D3D11 · 纯上下高光",
        accent,
        true,
    );
    draw_text(
        engine,
        "Liquid Glass · 桌面规范",
        Rect::new(hero.x + 26.0, hero.y + 54.0, hero.w - 134.0, 36.0),
        22.5,
        DWRITE_FONT_WEIGHT_BOLD,
        txt_pri,
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    draw_text(
        engine,
        "SwiftUI 27 干净黑白灰层级 · 实底 macOS 侧栏与像素级玻璃折射 · 统一 Rust 共享后端",
        Rect::new(hero.x + 26.0, hero.y + 92.0, hero.w - 134.0, 34.0),
        12.0,
        DWRITE_FONT_WEIGHT_NORMAL,
        txt_sec,
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
        true,
    );
    state.primary_btn_rect = Rect::new(hero.x + 26.0, hero.y + 132.0, 114.0, 30.0);
    state.secondary_btn_rect = Rect::new(hero.x + 150.0, hero.y + 132.0, 122.0, 30.0);

    // Subtle monochrome lens ring graphic
    let ox = hero.right() - 68.0;
    let oy = hero.center_y();
    if let Ok(sb) = engine.brush(if is_dark {
        ColorF::rgba(1.0, 1.0, 1.0, 0.12)
    } else {
        ColorF::rgba(0.0, 0.0, 0.0, 0.09)
    }) {
        unsafe {
            engine.d2d_dc.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 { X: ox, Y: oy },
                    radiusX: 32.0,
                    radiusY: 32.0,
                },
                &sb,
                1.0,
                None,
            );
            engine.d2d_dc.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 { X: ox, Y: oy },
                    radiusX: 18.0,
                    radiusY: 18.0,
                },
                &sb,
                1.0,
                None,
            );
        }
    }
    fill_rrect(engine, Rect::new(ox - 4.0, oy - 4.0, 8.0, 8.0), 4.0, accent);
    y += 196.0;

    // 3 Metric cards
    let mw = (col_w - 28.0) / 3.0;
    let metrics = [
        (
            "glass-ui 独立库",
            "独立组件 Crate",
            "按钮 / 工具栏 / 融合容器",
        ),
        ("0° 纯上下高光", "SDF 解析法线", "左右垂直边缘零侧光"),
        ("实底 macOS 侧栏", "pool.page 合入", "侧栏上方胶囊精准折射"),
    ];
    for (i, (title, val, sub)) in metrics.iter().enumerate() {
        let mr = Rect::new(col_l + i as f32 * (mw + 14.0), y, mw, 96.0);
        GlassCard::draw(engine, &ctx, mr, 14.0);
        draw_text(
            engine,
            title,
            Rect::new(mr.x + 14.0, mr.y + 14.0, mr.w - 28.0, 18.0),
            10.5,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            accent,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            val,
            Rect::new(mr.x + 14.0, mr.y + 38.0, mr.w - 28.0, 24.0),
            13.0,
            DWRITE_FONT_WEIGHT_BOLD,
            txt_pri,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            sub,
            Rect::new(mr.x + 14.0, mr.y + 66.0, mr.w - 28.0, 18.0),
            10.0,
            DWRITE_FONT_WEIGHT_NORMAL,
            txt_sec,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
    y += 112.0;

    // Quick controls card
    let qcard = Rect::new(col_l, y, col_w, 168.0);
    GlassCard::draw(engine, &ctx, qcard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(qcard.x + 22.0, qcard.y + 16.0, qcard.w - 160.0, 42.0),
        "玻璃化基础控件预览",
        Some("点击侧栏「组件库」查看完整按钮与融合实验台"),
    );
    GlassBadge::draw(
        engine,
        &ctx,
        Rect::new(qcard.right() - 134.0, qcard.y + 18.0, 52.0, 22.0),
        "已同步",
        ColorF::from_hex(0x22C55E),
        false,
    );
    GlassBadge::draw(
        engine,
        &ctx,
        Rect::new(qcard.right() - 74.0, qcard.y + 18.0, 52.0, 22.0),
        "v0.2",
        ColorF::from_hex(0xF59E0B),
        false,
    );

    state.seg_track_rect = Rect::new(
        qcard.x + 22.0,
        qcard.y + 72.0,
        324.0_f32.min(qcard.w - 44.0),
        34.0,
    );
    let sw_labels = ["强调色豁免", "G2 连续圆角", "失焦保色相"];
    let sw_w = (qcard.w - 44.0) / 3.0;
    for (i, label) in sw_labels.iter().enumerate() {
        let sx = qcard.x + 22.0 + i as f32 * sw_w;
        let sy_row = qcard.y + 120.0;
        state.switch_rects[i] = Rect::new(sx, sy_row, sw_w - 8.0, 32.0);
        draw_text(
            engine,
            label,
            Rect::new(sx + 48.0, sy_row, sw_w - 56.0, 32.0),
            12.0,
            DWRITE_FONT_WEIGHT_MEDIUM,
            txt_pri,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
    y += 184.0;

    // Footer tip card
    let foot = Rect::new(col_l, y, col_w, 56.0);
    GlassCard::draw(engine, &ctx, foot, 14.0);
    draw_text(
        engine,
        "点击左侧导航「组件库」→ 体验 GPU smin 液态玻璃融合容器",
        Rect::new(foot.x + 20.0, foot.y, foot.w - 40.0, foot.h),
        11.5,
        DWRITE_FONT_WEIGHT_MEDIUM,
        txt_sec,
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    y += 88.0;

    state.max_scroll = (y + state.scroll_y - state.win_h_dp + 24.0).max(80.0);
}

fn render_overview_glass(engine: &GlassEngine, ctx: &GlassContext, state: &mut AppState) {
    let p_s = state.press_scale_for(HitTarget::PrimaryAction);
    let s_s = state.press_scale_for(HitTarget::SecondaryAction);
    GlassButton::draw(
        engine,
        ctx,
        state.primary_btn_rect,
        "进入组件库",
        Some(Icon::Grid),
        GlassButtonStyle::Prominent,
        p_s,
        matches!(state.hovered, HitTarget::PrimaryAction),
    );
    GlassButton::draw(
        engine,
        ctx,
        state.secondary_btn_rect,
        "命令面板 ⌘K",
        Some(Icon::Search),
        GlassButtonStyle::Glass,
        s_s,
        matches!(state.hovered, HitTarget::SecondaryAction),
    );

    let seg_labels = ["标准 Regular", "极清 Clear", "弹层 Overlay"];
    GlassSegmentedPicker::draw(
        engine,
        ctx,
        state.seg_track_rect,
        &seg_labels,
        state.segmented_idx,
        state.seg_thumb_x.value,
        &mut state.segmented_rects,
    );

    for i in 0..3 {
        GlassToggle::draw(
            engine,
            ctx,
            state.switch_rects[i].x,
            state.switch_rects[i].y + 5.0,
            state.demo_switch_anim[i].value,
            state.demo_switch_press_anim[i].value,
        );
    }
}

// =============================================================================
// PAGE 1 — 组件库 Controls (STAR PAGE: Full SwiftUI 27 Glass Controls Suite!)
// =============================================================================
fn render_controls_solid(
    engine: &GlassEngine,
    state: &mut AppState,
    is_dark: bool,
    accent: ColorF,
) {
    let theme_snap = state.theme;
    let ctx = make_ctx_stub(engine, &theme_snap, is_dark, accent);
    let (col_l, col_w) = content_metrics(state);
    let mut y = 68.0 - state.scroll_y;

    // 1. ButtonStyle Matrix Card (responsive width fits symmetrically inside ANY column width!)
    let bcard = Rect::new(col_l, y, col_w, 134.0);
    GlassCard::draw(engine, &ctx, bcard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(bcard.x + 22.0, bcard.y + 16.0, bcard.w - 44.0, 42.0),
        "按钮样式 · ButtonStyle",
        Some(".glass / .glassProminent / .bordered / .destructive（纯上下高光）"),
    );
    let bgap = 10.0;
    let bw = ((bcard.w - 44.0 - bgap * 3.0) / 4.0).max(80.0);
    let bx0 = bcard.x + 22.0;
    let by0 = bcard.y + 76.0;
    for i in 0..4 {
        state.showcase_btn_rects[i] = Rect::new(bx0 + i as f32 * (bw + bgap), by0, bw, 36.0);
    }
    y += 150.0;

    // 2. GlassEffectContainer LIVE Metaball Liquid Fusion Lab!
    let fcard = Rect::new(col_l, y, col_w, 212.0);
    GlassCard::draw(engine, &ctx, fcard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(fcard.x + 22.0, fcard.y + 16.0, fcard.w - 150.0, 42.0),
        "液态融合容器 · GlassEffectContainer",
        Some("GPU smin 平滑并集 — 拖动下方滑块实时融合/分离"),
    );
    state.fusion_toggle_rect = Rect::new(fcard.right() - 122.0, fcard.y + 18.0, 100.0, 30.0);

    // Subtle neutral stripe stage behind the fused glass buttons so refraction is super legible!
    let stage = Rect::new(fcard.x + 22.0, fcard.y + 70.0, fcard.w - 44.0, 86.0);
    fill_rrect(
        engine,
        stage,
        12.0,
        if is_dark {
            ColorF::from_hex(0x131417)
        } else {
            ColorF::from_hex(0xF0F1F5)
        },
    );
    let stripe_count = 14;
    let sw_step = stage.w / stripe_count as f32;
    for i in 0..stripe_count {
        if i % 2 == 0 {
            let sr = Rect::new(
                stage.x + i as f32 * sw_step + 6.0,
                stage.y + 8.0,
                sw_step * 0.48,
                stage.h - 16.0,
            );
            fill_rrect(
                engine,
                sr,
                4.0,
                if is_dark {
                    ColorF::rgba(1.0, 1.0, 1.0, 0.06)
                } else {
                    ColorF::rgba(0.0, 0.0, 0.0, 0.055)
                },
            );
        }
    }
    // Single refined accent band right behind center button to show crisp optical bending!
    fill_rrect(
        engine,
        Rect::new(stage.center_x() - 18.0, stage.y + 8.0, 36.0, stage.h - 16.0),
        8.0,
        accent.with_alpha(if is_dark { 0.34 } else { 0.22 }),
    );

    // Compute animated button positions based on `fusion_anim`!
    let t = state.fusion_anim.value.clamp(0.0, 1.0);
    let btn_d = 46.0;
    let gap_sep = 22.0; // separated clean circles
    let gap_fused = 4.0; // close enough for thick molten liquid glass necks!
    let gap = gap_sep + (gap_fused - gap_sep) * t;
    let total_w = btn_d * 4.0 + gap * 3.0;
    let start_x = stage.center_x() - total_w * 0.5;
    for i in 0..4 {
        state.fusion_item_rects[i] = Rect::new(
            start_x + i as f32 * (btn_d + gap),
            stage.center_y() - btn_d * 0.5,
            btn_d,
            btn_d,
        );
    }

    state.fusion_slider_rect = Rect::new(fcard.x + 22.0, fcard.y + 178.0, fcard.w - 44.0, 22.0);
    y += 228.0;

    // 3. GlassIconButton & Grouped GlassToolbar (over half-light / half-dark auto-contrast strip!)
    let tcard = Rect::new(col_l, y, col_w, 168.0);
    GlassCard::draw(engine, &ctx, tcard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(tcard.x + 22.0, tcard.y + 16.0, tcard.w - 44.0, 42.0),
        "图标按钮与分组工具栏 · GlassToolbar",
        Some("放置于黑白对比底带上 — 未选中图标自动反色，选中项保持应用强调色"),
    );

    let tstage = Rect::new(tcard.x + 22.0, tcard.y + 70.0, tcard.w - 44.0, 76.0);
    let stage_gap = 12.0;
    let half_w = (tstage.w - stage_gap) * 0.5;
    fill_rrect(
        engine,
        Rect::new(tstage.x, tstage.y, half_w, tstage.h),
        12.0,
        if is_dark {
            ColorF::from_hex(0xFFFFFF)
        } else {
            ColorF::from_hex(0xF6F6F9)
        },
    );
    let dark_x = tstage.x + half_w + stage_gap;
    fill_rrect(
        engine,
        Rect::new(dark_x, tstage.y, half_w, tstage.h),
        12.0,
        ColorF::from_hex(0x16171B),
    );

    // Left half: 4 circular icon buttons (centered inside light half)
    let ib_d = 38.0;
    let ib_gap = 12.0;
    let ib_total = ib_d * 4.0 + ib_gap * 3.0;
    let ib_x0 = tstage.x + (half_w - ib_total).max(16.0) * 0.5;
    for i in 0..4 {
        state.showcase_icon_rects[i] = Rect::new(
            ib_x0 + i as f32 * (ib_d + ib_gap),
            tstage.center_y() - ib_d * 0.5,
            ib_d,
            ib_d,
        );
    }
    // Right half: Grouped GlassToolbar capsule (centered inside dark half)
    let tb_w = 168.0_f32.min((half_w - 20.0).max(120.0));
    state.showcase_toolbar_rect = Rect::new(
        dark_x + (half_w - tb_w) * 0.5,
        tstage.center_y() - 20.0,
        tb_w,
        40.0,
    );
    y += 184.0;

    // 4. Glass Controls (Toggle + Glass Lens Slider + Segmented Picker)
    let ccard = Rect::new(col_l, y, col_w, 162.0);
    GlassCard::draw(engine, &ctx, ccard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(ccard.x + 22.0, ccard.y + 16.0, ccard.w - 44.0, 42.0),
        "玻璃化调节控件 · Slider / Toggle / Picker",
        Some("滑块拖拽时圆点切换为折射放大透镜，开关拨片具备 Q 弹中程拉伸"),
    );
    state.showcase_slider_rect = Rect::new(ccard.x + 22.0, ccard.y + 84.0, ccard.w - 44.0, 22.0);
    state.seg_track_rect = Rect::new(
        ccard.x + 22.0,
        ccard.y + 114.0,
        310.0_f32.min(ccard.w - 44.0),
        32.0,
    );
    y += 178.0;

    // 5. Text Inputs & Win32 IMM32 Chinese IME
    let icard = Rect::new(col_l, y, col_w, 178.0);
    GlassCard::draw(engine, &ctx, icard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(icard.x + 22.0, icard.y + 16.0, icard.w - 44.0, 42.0),
        "文本输入与中文 IME · TextField / Search / Secure",
        Some("支持光标、选区、Ctrl+C/X/V/A 剪贴板及 Win32 IMM32 候选窗精确定位"),
    );
    let iw = ((icard.w - 44.0 - 12.0) * 0.5).max(120.0);
    state.text_field_rects[0] = Rect::new(icard.x + 22.0, icard.y + 84.0, iw, 34.0);
    state.text_field_rects[1] = Rect::new(icard.x + 22.0 + iw + 12.0, icard.y + 84.0, iw, 34.0);
    state.text_field_rects[2] = Rect::new(icard.x + 22.0, icard.y + 132.0, iw, 34.0);
    y += 194.0;

    // 6. Selectors, Stepper, Color Picker, Progress & Gauge
    let scard = Rect::new(col_l, y, col_w, 224.0);
    GlassCard::draw(engine, &ctx, scard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(scard.x + 22.0, scard.y + 16.0, scard.w - 44.0, 42.0),
        "选择器与指示器 · Stepper / Picker / Color / Progress / Gauge",
        Some("下拉菜单、步进器、8 预设色盘及线性/环形/仪表进度反馈"),
    );
    state.picker_trigger_rect = Rect::new(scard.x + 22.0, scard.y + 70.0, 178.0, 32.0);
    y += 240.0;

    // 7. Overlays & DisclosureGroup
    let ocard = Rect::new(
        col_l,
        y,
        col_w,
        196.0 + state.disclosure.progress().clamp(0.0, 1.0) * DISCLOSURE_BODY_H,
    );
    GlassCard::draw(engine, &ctx, ocard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(ocard.x + 22.0, ocard.y + 16.0, ocard.w - 44.0, 42.0),
        "弹层与折叠容器 · Popover / Sheet / Alert / Disclosure",
        Some("点击下方按钮预览对应液态玻璃弹层（全部从 α=0 平滑渐入，零 90% 突跳）"),
    );
    let obw = ((ocard.w - 44.0 - 20.0) / 3.0).max(96.0);
    state.trigger_popover_rect = Rect::new(ocard.x + 22.0, ocard.y + 68.0, obw, 34.0);
    state.trigger_sheet_rect = Rect::new(ocard.x + 22.0 + obw + 10.0, ocard.y + 68.0, obw, 34.0);
    state.trigger_alert_rect = Rect::new(
        ocard.x + 22.0 + (obw + 10.0) * 2.0,
        ocard.y + 68.0,
        obw,
        34.0,
    );
    y += ocard.h + 16.0;

    // 8. SwiftUI 27 Forms & Primitives (Checkbox / RadioGroup / FilterChips / TextEditor / Avatar / KeyHint / Link)
    let form_card = Rect::new(col_l, y, col_w, 282.0);
    GlassCard::draw(engine, &ctx, form_card, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(
            form_card.x + 22.0,
            form_card.y + 16.0,
            form_card.w - 44.0,
            42.0,
        ),
        "表单与基础原语 · Checkbox / Radio / Chips / TextEditor / Avatar",
        Some("补齐桌面应用常用表单与排版积木，对齐 SwiftUI 27 原生交互体验"),
    );
    state.editor_rect = Rect::new(
        form_card.x + 22.0 + (form_card.w - 44.0) * 0.48,
        form_card.y + 70.0,
        (form_card.w - 44.0) * 0.52,
        114.0,
    );
    y += form_card.h + 16.0;

    // 9. SwiftUI 27 Navigation & Data (GlassTabView / Breadcrumb / ListRow / Table / DatePicker / Tree / Chart / Status / Skeleton)
    // Height = content bottom (EmptyState bottom at nc_y + 568) + 22 dp bottom padding.
    let tree_extra = if state.tree_expanded { 28.0 } else { 0.0 };
    let nav_card = Rect::new(col_l, y, col_w, 590.0 + tree_extra);
    GlassCard::draw(engine, &ctx, nav_card, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(
            nav_card.x + 22.0,
            nav_card.y + 16.0,
            nav_card.w - 44.0,
            42.0,
        ),
        "导航与数据 · TabView / Tree / Table / Chart / FormSection / Dialog",
        Some("补齐 SwiftUI 27 桌面级全套基础组件，可直接拼装任意真实桌面软件界面"),
    );
    y += nav_card.h + 16.0;

    // 10. SwiftUI 27 Extended Parity Suite (RangeSlider / TickSlider / ComboBox / TokenField / NumberPicker / TimePicker / Charts / Swipe / Reorder / Accordion / Pagination / Inspector)
    let ext_card = Rect::new(col_l, y, col_w, 540.0);
    GlassCard::draw(engine, &ctx, ext_card, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(
            ext_card.x + 22.0,
            ext_card.y + 16.0,
            ext_card.w - 44.0,
            42.0,
        ),
        "SwiftUI 27 完整补齐套件 · 溢出工具栏 / 检视面板 / 双滑块 / 图表 / 拖拽 / 滑动",
        Some("全部新增玻璃角色已同步接入左侧「参数调节」（共 12 类独立可调角色）"),
    );
    y += ext_card.h + 32.0;

    state.max_scroll = (y + state.scroll_y - state.win_h_dp + 24.0).max(200.0);
}

fn render_controls_glass(engine: &GlassEngine, ctx: &GlassContext, state: &mut AppState) {
    // 1. ButtonStyle Matrix
    let btn_specs = [
        ("标准玻璃", Some(Icon::Share), GlassButtonStyle::Glass),
        ("主强调操作", Some(Icon::Plus), GlassButtonStyle::Prominent),
        ("常规描边", Some(Icon::Download), GlassButtonStyle::Bordered),
        ("删除操作", Some(Icon::Trash), GlassButtonStyle::Destructive),
    ];
    for (i, (label, icon, style)) in btn_specs.iter().enumerate() {
        let target = HitTarget::ShowcaseBtn(i);
        let ps = state.press_scale_for(target);
        GlassButton::draw(
            engine,
            ctx,
            state.showcase_btn_rects[i],
            label,
            *icon,
            *style,
            ps,
            state.hovered == target,
        );
    }

    // 2. GlassEffectContainer LIVE Metaball Liquid Fusion!
    let f_label = if state.fusion_merged {
        "拆分按钮"
    } else {
        "融合液态"
    };
    let ft_ps = state.press_scale_for(HitTarget::FusionToggle);
    GlassButton::draw(
        engine,
        ctx,
        state.fusion_toggle_rect,
        f_label,
        None,
        GlassButtonStyle::Glass,
        ft_ps,
        state.hovered == HitTarget::FusionToggle,
    );

    let t = state.fusion_anim.value.clamp(0.0, 1.0);
    let smooth_k = t * 24.0;
    let shapes: [(Rect, f32); 4] = [
        (
            state.fusion_item_rects[0],
            ctx.corner_radius(GlassSurfaceRole::Chrome, state.fusion_item_rects[0]),
        ),
        (
            state.fusion_item_rects[1],
            ctx.corner_radius(GlassSurfaceRole::Chrome, state.fusion_item_rects[1]),
        ),
        (
            state.fusion_item_rects[2],
            ctx.corner_radius(GlassSurfaceRole::Chrome, state.fusion_item_rects[2]),
        ),
        (
            state.fusion_item_rects[3],
            ctx.corner_radius(GlassSurfaceRole::Chrome, state.fusion_item_rects[3]),
        ),
    ];
    let f_icons = [Icon::Heart, Icon::Bookmark, Icon::Star, Icon::Share];
    let f_pressed = match state.pressed_target {
        HitTarget::FusionItem(i) => Some(i),
        _ => None,
    };
    GlassEffectContainer::draw_fused_icons_with_press(
        engine,
        ctx,
        &shapes,
        &f_icons,
        Some(state.fusion_active_idx),
        f_pressed,
        state.press_feedback.scale.value,
        smooth_k,
        true,
    );

    let f_val_txt = format!("k = {:.1} dp", smooth_k);
    GlassSlider::draw(
        engine,
        ctx,
        state.fusion_slider_rect,
        Some(("融合平滑半径 (smin k)", &f_val_txt)),
        state.fusion_strength,
        state.fusion_slider_grab.value,
    );

    // 3. GlassIconButtons + Grouped GlassToolbar
    let ib_icons = [Icon::Play, Icon::Heart, Icon::Bookmark, Icon::More];
    for (i, ic) in ib_icons.iter().enumerate() {
        let target = HitTarget::ShowcaseIconBtn(i);
        let ps = state.press_scale_for(target);
        let is_prom = state.showcase_active_icon == i;
        GlassIconButton::draw(
            engine,
            ctx,
            state.showcase_icon_rects[i],
            *ic,
            None,
            is_prom,
            ps,
            state.hovered == target,
            true,
        );
    }

    let tb_items: [ToolbarItem; 4] = [
        ToolbarItem {
            icon: Icon::Folder,
            active: state.showcase_toolbar_active == 0,
            press_scale: state.press_scale_for(HitTarget::ShowcaseToolbarItem(0)),
        },
        ToolbarItem {
            icon: Icon::Link,
            active: state.showcase_toolbar_active == 1,
            press_scale: state.press_scale_for(HitTarget::ShowcaseToolbarItem(1)),
        },
        ToolbarItem {
            icon: Icon::Sparkle,
            active: state.showcase_toolbar_active == 2,
            press_scale: state.press_scale_for(HitTarget::ShowcaseToolbarItem(2)),
        },
        ToolbarItem {
            icon: Icon::Refresh,
            active: state.showcase_toolbar_active == 3,
            press_scale: state.press_scale_for(HitTarget::ShowcaseToolbarItem(3)),
        },
    ];
    GlassToolbar::draw(engine, ctx, state.showcase_toolbar_rect, &tb_items, true);

    // 4. Glass Lens Slider (solid white at rest -> expands into refracting Liquid Glass droplet on press!) + Segmented Picker
    let sv_txt = format!("{:.0}%", state.showcase_slider_val * 100.0);
    GlassSlider::draw(
        engine,
        ctx,
        state.showcase_slider_rect,
        Some(("拇指滑块（按住拖拽后扩大并玻璃化折射）", &sv_txt)),
        state.showcase_slider_val,
        state.showcase_slider_grab.value,
    );

    let seg_labels = ["标准 Regular", "极清 Clear", "弹层 Overlay"];
    GlassSegmentedPicker::draw(
        engine,
        ctx,
        state.seg_track_rect,
        &seg_labels,
        state.segmented_idx,
        state.seg_thumb_x.value,
        &mut state.segmented_rects,
    );

    // 5. Text Inputs & Win32 IMM32 IME
    let (r0, r1, r2) = (
        state.text_field_rects[0],
        state.text_field_rects[1],
        state.text_field_rects[2],
    );
    draw_input_label(
        engine,
        ctx,
        Rect::new(r0.x, r0.y - 17.0, r0.w, 14.0),
        "标准输入框 GlassTextField",
    );
    draw_input_label(
        engine,
        ctx,
        Rect::new(r1.x, r1.y - 17.0, r1.w, 14.0),
        "胶囊搜索框 GlassSearchField",
    );
    GlassTextField::draw(
        engine,
        ctx,
        r0,
        &mut state.text_inputs[0],
        "输入文字（支持中文 IME）…",
        state.focused_input == Some(0),
        state.hovered == HitTarget::TextField(0),
    );
    state.search_clear_rect = GlassSearchField::draw(
        engine,
        ctx,
        r1,
        &mut state.text_inputs[1],
        "搜索组件或关键词…",
        state.focused_input == Some(1),
    );
    state.secure_eye_rect = GlassSecureField::draw(
        engine,
        ctx,
        r2,
        &mut state.text_inputs[2],
        "输入密码…",
        state.focused_input == Some(2),
        state.hovered == HitTarget::TextField(2),
    );
    draw_input_label(
        engine,
        ctx,
        Rect::new(r2.right() + 14.0, r2.y, r2.w, r2.h),
        "点击右侧眼睛图标切换明文/密文",
    );

    // 6. Stepper / Picker / ColorPicker / ProgressView / Gauge
    let (col_l, col_w) = content_metrics(state);
    let stepper_r = Rect::new(
        col_l + 22.0 + 196.0,
        state.picker_trigger_rect.y,
        (col_w - 44.0 - 196.0).min(210.0),
        32.0,
    );
    let step_txt = format!("层级数: {}", state.stepper_value);
    let step_side = if state.pressed_target == HitTarget::StepperMinus {
        Some(0)
    } else if state.pressed_target == HitTarget::StepperPlus {
        Some(1)
    } else {
        None
    };
    let (mr, pr) = GlassStepper::draw(
        engine,
        ctx,
        stepper_r,
        &step_txt,
        state.stepper_value > 1,
        state.stepper_value < 12,
        step_side,
        state.press_feedback.scale.value,
    );
    state.stepper_minus_rect = mr;
    state.stepper_plus_rect = pr;

    let picker_opts = [
        "标准 Regular",
        "极清 Clear",
        "弹层 Overlay",
        "无玻璃 Identity",
    ];
    GlassPicker::draw_trigger(
        engine,
        ctx,
        state.picker_trigger_rect,
        picker_opts[state.picker_selected.min(3)],
        state.picker_open,
        state.hovered == HitTarget::PickerTrigger,
    );

    let cp_rect = Rect::new(
        col_l + 22.0,
        state.picker_trigger_rect.bottom() + 20.0,
        (col_w - 150.0).max(296.0),
        28.0,
    );
    state.color_picker_rects =
        GlassColorPicker::draw(engine, ctx, cp_rect, state.selected_accent_idx, None);

    let prog_y = cp_rect.bottom() + 30.0;
    let prog_w = (col_w - 236.0).max(160.0);
    let det_txt = format!("{:.0}%", state.showcase_slider_val * 100.0);
    GlassProgressView::draw_linear(
        engine,
        ctx,
        Rect::new(col_l + 22.0, prog_y, prog_w, 12.0),
        Some(state.showcase_slider_val),
        state.progress_phase,
        Some(("同步进度", &det_txt)),
    );
    GlassProgressView::draw_linear(
        engine,
        ctx,
        Rect::new(col_l + 22.0, prog_y + 22.0, prog_w, 12.0),
        None,
        state.progress_phase,
        None,
    );

    // Indeterminate ring sits cleanly between the progress bars and the gauge — zero overlap!
    let gauge_cx = col_l + col_w - 64.0;
    let gauge_cy = cp_rect.bottom() + 28.0;
    GlassProgressView::draw_ring(
        engine,
        ctx,
        gauge_cx - 88.0,
        gauge_cy + 2.0,
        15.0,
        3.0,
        None,
        state.progress_phase,
    );
    GlassGauge::draw(
        engine,
        ctx,
        gauge_cx,
        gauge_cy,
        38.0,
        state.showcase_slider_val,
        &det_txt,
        "光学折射",
    );

    // 7. Overlays triggers & DisclosureGroup
    let p_ps = state.press_scale_for(HitTarget::TriggerPopover);
    let s_ps = state.press_scale_for(HitTarget::TriggerSheet);
    let a_ps = state.press_scale_for(HitTarget::TriggerAlert);
    GlassButton::draw(
        engine,
        ctx,
        state.trigger_popover_rect,
        "锚定气泡 Popover",
        Some(Icon::Info),
        GlassButtonStyle::Glass,
        p_ps,
        state.hovered == HitTarget::TriggerPopover,
    );
    GlassButton::draw(
        engine,
        ctx,
        state.trigger_sheet_rect,
        "模态弹层 Sheet",
        Some(Icon::Columns),
        GlassButtonStyle::Prominent,
        s_ps,
        state.hovered == HitTarget::TriggerSheet,
    );
    GlassButton::draw(
        engine,
        ctx,
        state.trigger_alert_rect,
        "警告弹窗 Alert",
        Some(Icon::Warning),
        GlassButtonStyle::Destructive,
        a_ps,
        state.hovered == HitTarget::TriggerAlert,
    );

    let disc_y = state.trigger_popover_rect.bottom() + 18.0;
    let (dh, _) = state.disclosure.draw_with(
        engine,
        ctx,
        col_l + 22.0,
        disc_y,
        col_w - 44.0,
        "GlassDisclosureGroup · 可折叠参数说明",
        if state.disclosure.is_expanded() { "点击收起" } else { "点击展开" },
        DISCLOSURE_BODY_H,
        |engine, ctx, area| {
            // The closure runs after the disclosure ended its D2D session (no clip, no active
            // layer). Raw D2D content (Text / GlassBadge) opens its own begin/end pair; the
            // nested glass button below composes outside that pair.
            let badge_w = (area.w * 0.42).clamp(132.0, 220.0);
            engine.begin_d2d(None, None);
            Text::new("所有 SwiftUI 27 基础控件已统一封装至 glass-ui crate，共享纯上下高光与自动反色管线。")
                .size(11.0)
                .color(ctx.txt_secondary())
                .wrap(true)
                .max_lines(2)
                .truncate(true)
                .draw(engine, Rect::new(area.x, area.y, area.w, 34.0));
            GlassBadge::draw(
                engine,
                ctx,
                Rect::new(area.x, area.y + 46.0, badge_w, 24.0),
                "内容插槽 · 子控件",
                ctx.accent,
                true,
            );
            engine.end_d2d();
            if area.w > badge_w + 138.0 {
                GlassButton::draw(
                    engine,
                    ctx,
                    Rect::new(area.x + badge_w + 12.0, area.y + 44.0, 122.0, 28.0),
                    "子按钮",
                    Some(Icon::Lock),
                    GlassButtonStyle::Bordered,
                    1.0,
                    false,
                );
            }
        },
    );
    state.disclosure_header_rect = dh;

    // 8. SwiftUI 27 Forms & Primitives
    let fc_y = state.trigger_popover_rect.bottom()
        + 18.0
        + 40.0
        + state.disclosure.progress().clamp(0.0, 1.0) * DISCLOSURE_BODY_H
        + 36.0;
    let fx = col_l + 22.0;
    let fleft_w = (col_w - 44.0) * 0.44;
    let cb_labels = [
        "启用统一通透度映射",
        "保留菜单最小可读模糊",
        "对齐 SwiftUI 27 阻尼",
    ];
    for (i, lbl) in cb_labels.iter().enumerate() {
        let hovered = state.hovered == HitTarget::CheckboxItem(i);
        state.checkbox_rects[i] = GlassCheckbox::draw(
            engine,
            ctx,
            fx,
            fc_y + 70.0 + i as f32 * 26.0,
            fleft_w,
            lbl,
            state.checkbox_anim[i].value,
            hovered,
        );
    }
    let radio_opts = ["极清", "均衡", "着色"];
    let rhov = match state.hovered {
        HitTarget::RadioItem(i) => Some(i),
        _ => None,
    };
    GlassRadioGroup::draw(
        engine,
        ctx,
        fx,
        fc_y + 156.0,
        fleft_w,
        &radio_opts,
        state.radio_selected,
        rhov,
        true,
        &mut state.radio_rects,
    );

    GlassTextEditor::draw(
        engine,
        ctx,
        state.editor_rect,
        &mut state.editor_input,
        "输入多行内容…",
        state.focused_input == Some(3),
        state.hovered == HitTarget::TextField(3),
    );

    let chip_labels = ["SwiftUI 27", "Liquid", "无突跳动效", "桌面端"];
    GlassFilterChips::draw(
        engine,
        ctx,
        fx,
        fc_y + 196.0,
        &chip_labels,
        state.chip_active,
        &mut state.chip_rects,
    );

    engine.begin_d2d(None, None);
    let av_x = fx + 14.0;
    let av_y = fc_y + 248.0;
    GlassAvatar::draw(
        engine,
        ctx,
        av_x,
        av_y,
        28.0,
        "G",
        ctx.accent,
        Some(ColorF::from_hex(0x22C55E)),
    );
    GlassAvatar::draw(
        engine,
        ctx,
        av_x + 36.0,
        av_y,
        28.0,
        "SW",
        ColorF::from_hex(0x7C4DFF),
        None,
    );
    GlassKeyHint::draw(
        engine,
        ctx,
        Rect::new(av_x + 70.0, av_y - 11.0, 50.0, 22.0),
        "Ctrl+K",
    );
    GlassKeyHint::draw(
        engine,
        ctx,
        Rect::new(av_x + 128.0, av_y - 11.0, 50.0, 22.0),
        "Ctrl+B",
    );
    state.docs_link_rect = Rect::new(fx + col_w - 44.0 - 84.0, av_y - 11.0, 84.0, 22.0);
    GlassLink::draw(
        engine,
        ctx,
        state.docs_link_rect,
        "查看规范",
        state.hovered == HitTarget::DocsLink,
    );
    engine.end_d2d();

    // 9. SwiftUI 27 Navigation & Data
    let nc_y = fc_y + 282.0 + 16.0;
    let nw = col_w - 44.0;
    let tab_items = [
        GlassTabItemExt {
            icon: Icon::Home,
            label: "首页",
            prominent: false,
            badge_count: None,
            badge_dot: false,
        },
        GlassTabItemExt {
            icon: Icon::Grid,
            label: "组件",
            prominent: false,
            badge_count: Some(12),
            badge_dot: false,
        },
        GlassTabItemExt {
            icon: Icon::Sparkle,
            label: "材质",
            prominent: false,
            badge_count: None,
            badge_dot: true,
        },
        GlassTabItemExt {
            icon: Icon::Columns,
            label: "映射",
            prominent: false,
            badge_count: None,
            badge_dot: false,
        },
    ];
    let tab_bar = Rect::new(fx, nc_y + 68.0, nw.min(316.0), 52.0);
    state.demo_tab_bar_rect = tab_bar;
    GlassTabView::draw_ext(
        engine,
        ctx,
        tab_bar,
        &tab_items,
        state.demo_tab_selected,
        state.demo_tab_lens.value,
        state.demo_tab_press.value,
        state.demo_tab_stretch,
        &mut state.demo_tab_rects,
    );
    let dp_w = 122.0_f32.min((nw - nw.min(316.0) - 14.0).max(106.0));
    state.date_picker_rect = Rect::new(fx + nw - dp_w, nc_y + 78.0, dp_w, 32.0);
    let date_lbl = format!(
        "{}/{:02}/{:02}",
        state.calendar_year, state.calendar_month, state.calendar_day
    );
    GlassDatePicker::draw_compact(
        engine,
        ctx,
        state.date_picker_rect,
        &date_lbl,
        state.show_calendar,
    );

    let bc_hov = match state.hovered {
        HitTarget::BreadcrumbItem(i) => Some(i),
        _ => None,
    };
    state.breadcrumb_rects = GlassBreadcrumbBar::draw_interactive(
        engine,
        ctx,
        Rect::new(fx, nc_y + 132.0, (nw - 218.0).min(280.0), 30.0),
        &["GlassUI", "Windows", "组件库"],
        bc_hov,
    );
    state.trigger_confirm_rect = Rect::new(fx + nw - 204.0, nc_y + 132.0, 100.0, 30.0);
    let cd_ps = state.press_scale_for(HitTarget::TriggerConfirmDialog);
    GlassButton::draw(
        engine,
        ctx,
        state.trigger_confirm_rect,
        "确认弹层",
        None,
        GlassButtonStyle::Glass,
        cd_ps,
        state.hovered == HitTarget::TriggerConfirmDialog,
    );
    state.menu_btn_rect = Rect::new(fx + nw - 94.0, nc_y + 132.0, 94.0, 30.0);
    GlassMenuButton::draw_trigger(
        engine,
        ctx,
        state.menu_btn_rect,
        "菜单",
        state.menu_btn_open,
        state.hovered == HitTarget::MenuBtnTrigger,
    );

    let half_nw = (nw - 16.0) * 0.56;
    let tbl_w = nw - 16.0 - half_nw;
    engine.begin_d2d(None, None);
    let list_specs = [
        (
            Icon::Sparkle,
            ctx.accent,
            "统一通透度",
            "单滑块控制 12 角色",
            "Live",
        ),
        (
            Icon::Columns,
            ColorF::from_hex(0x36D167),
            "SwiftUI 阻尼",
            "α=0 渐入 · 零突跳",
            "OK",
        ),
        (
            Icon::Info,
            ColorF::from_hex(0x7C4DFF),
            "跨端契约 JSON",
            "忽略系统强调色",
            "v2",
        ),
    ];
    for (i, (ic, col, t, sub, tr)) in list_specs.iter().enumerate() {
        let lr = Rect::new(fx, nc_y + 178.0 + i as f32 * 42.0, half_nw, 38.0);
        state.list_row_rects[i] = lr;
        GlassListRow::draw(
            engine,
            ctx,
            lr,
            *ic,
            *col,
            t,
            sub,
            tr,
            state.selected_list_row == i,
            state.hovered == HitTarget::ListRowItem(i),
            true,
            i < 2,
        );
    }

    let tbl_headers = ["角色", "0%", "100%"];
    let mut tbl_rows: Vec<&[&str]> = vec![
        &["桌面组件", "0 dp", "14 dp"],
        &["右键菜单", "6 dp", "18 dp"],
        &["模态弹层", "8 dp", "22 dp"],
    ];
    if let Some((col, asc)) = state.table_sort {
        tbl_rows.sort_by(|a, b| {
            let ord = a[col].cmp(b[col]);
            if asc {
                ord
            } else {
                ord.reverse()
            }
        });
    }
    let (th, _, trs) = GlassTable::draw_interactive(
        engine,
        ctx,
        Rect::new(fx + half_nw + 16.0, nc_y + 178.0, tbl_w, 118.0),
        &tbl_headers,
        &[1.45, 0.85, 0.95],
        &tbl_rows,
        &state.table_selected_rows,
        state.table_sort,
        true,
    );
    state.table_header_rects = th;
    state.table_row_rects = trs;

    // Additional SwiftUI 27 desktop primitives: FormSection + LabeledContent + expandable GlassTreeView + Sparkline + StatusBanner + Skeleton
    let row_y = nc_y + 312.0;
    let form_h = if state.tree_expanded { 96.0 } else { 68.0 };
    let form_r = GlassFormSection::draw(
        engine,
        ctx,
        fx,
        row_y + 20.0,
        half_nw,
        form_h,
        Some("Form / OutlineGroup / LabeledContent"),
        None,
    );
    GlassLabeledContent::draw(
        engine,
        ctx,
        Rect::new(form_r.x + 12.0, form_r.y + 4.0, form_r.w - 24.0, 28.0),
        "当前全局通透度",
        &format!("{:.0}%", state.theme.glass_clarity * 100.0),
        true,
    );
    fill_rect(
        engine,
        Rect::new(form_r.x + 12.0, form_r.y + 34.0, form_r.w - 24.0, 1.0),
        ctx.separator(),
    );
    let mut tree_nodes = vec![GlassTreeNode {
        depth: 0,
        has_children: true,
        expanded: state.tree_expanded,
        icon: Icon::Folder,
        label: "GlassUI / glass-ui",
    }];
    if state.tree_expanded {
        tree_nodes.push(GlassTreeNode {
            depth: 1,
            has_children: false,
            expanded: false,
            icon: Icon::Grid,
            label: "selectors.rs · Picker",
        });
    }
    let tree_hov = match state.hovered {
        HitTarget::TreeRowItem(i) => Some(i),
        _ => None,
    };
    state.tree_row_rects = GlassTreeView::draw(
        engine,
        ctx,
        Rect::new(
            form_r.x + 4.0,
            form_r.y + 38.0,
            form_r.w - 8.0,
            form_h - 38.0,
        ),
        &tree_nodes,
        state.tree_selected,
        tree_hov,
    );

    let right_x = fx + half_nw + 16.0;
    GlassSparkline::draw(
        engine,
        ctx,
        Rect::new(right_x, row_y + 24.0, tbl_w, 34.0),
        &[0.2, 0.45, 0.32, 0.68, 0.54, 0.86, 0.72, 0.94],
        None,
    );
    GlassSkeleton::draw(
        engine,
        ctx,
        Rect::new(right_x, row_y + 66.0, tbl_w * 0.68, 9.0),
        state.progress_phase,
    );
    GlassSkeleton::draw(
        engine,
        ctx,
        Rect::new(right_x, row_y + 80.0, tbl_w * 0.92, 9.0),
        state.progress_phase + 0.8,
    );
    // Banner sits 12 dp below the FormSection body (`form_r.bottom()` = row_y + 110).
    GlassStatusBanner::draw(
        engine,
        ctx,
        Rect::new(fx, form_r.bottom() + 12.0, nw, 34.0),
        Icon::Info,
        "所有参数调节已统一收口至左侧「参数调节」Tab；其余页面零干扰展示。",
        ctx.accent,
    );
    engine.end_d2d();

    // EmptyState sits 12 dp below the banner (banner bottom = form_r.bottom() + 46).
    GlassEmptyState::draw(
        engine,
        ctx,
        Rect::new(fx, form_r.bottom() + 58.0, nw, 88.0),
        Icon::Search,
        "无遗漏组件 · ContentUnavailableView",
        "点击日期框可弹出真实翻月日历 Popover，点击「确认弹层」可预览 ConfirmationDialog",
        None,
    );

    // 10. SwiftUI 27 Extended Parity Suite
    let ec_y = nc_y + 590.0 + if state.tree_expanded { 28.0 } else { 0.0 } + 16.0;
    let ex = fx;
    let ew = nw;
    let left_w = (ew - 20.0) * 0.50;
    let right_x = ex + left_w + 20.0;
    let right_w = ew - left_w - 20.0;

    // Row 1: GlassMenuBar + responsive GlassToolbar (with overflow `...`) + Inspector toggle
    let mb_r = Rect::new(ex, ec_y + 68.0, (left_w * 0.88).max(180.0), 30.0);
    let mb_hov = match state.hovered {
        HitTarget::ExtMenuBarItem(i) => Some(i),
        _ => None,
    };
    state.ext_menubar_rects = GlassMenuBar::draw(
        engine,
        ctx,
        mb_r,
        &["文件", "编辑", "视图", "帮助"],
        state.ext_menubar_active,
        mb_hov,
    );
    let resp_items: [ResponsiveToolbarItem; 4] = [
        ResponsiveToolbarItem {
            icon: Icon::Search,
            label: "搜索",
            active: false,
            press_scale: state.press_scale_for(HitTarget::ExtRespToolbarItem(0)),
            visibility_priority: 30,
            pinned_trailing: false,
        },
        ResponsiveToolbarItem {
            icon: Icon::Share,
            label: "分享",
            active: false,
            press_scale: 1.0,
            visibility_priority: 10,
            pinned_trailing: false,
        },
        ResponsiveToolbarItem {
            icon: Icon::Bookmark,
            label: "收藏",
            active: false,
            press_scale: 1.0,
            visibility_priority: 5,
            pinned_trailing: false,
        },
        ResponsiveToolbarItem {
            icon: Icon::Plus,
            label: "新建",
            active: true,
            press_scale: state.press_scale_for(HitTarget::ExtRespToolbarItem(3)),
            visibility_priority: 100,
            pinned_trailing: true,
        },
    ];
    let resp_r = Rect::new(right_x, ec_y + 68.0, 112.0, 32.0);
    let resp_frame = GlassToolbar::draw_responsive(
        engine,
        ctx,
        resp_r,
        &resp_items,
        0.0,
        state.ext_overflow_open,
    );
    state.ext_overflow_trigger = resp_frame.overflow_trigger;
    state.ext_resp_visible_rects = resp_frame.visible_rects;
    state.ext_inspector_btn_rect = Rect::new(
        right_x + 124.0,
        ec_y + 68.0,
        (right_w - 124.0).max(88.0),
        32.0,
    );
    let insp_lbl = if state.inspector_open {
        "收起检视"
    } else {
        "检视面板"
    };
    GlassButton::draw(
        engine,
        ctx,
        state.ext_inspector_btn_rect,
        insp_lbl,
        Some(Icon::Columns),
        if state.inspector_open {
            GlassButtonStyle::Prominent
        } else {
            GlassButtonStyle::Glass
        },
        state.press_scale_for(HitTarget::ExtInspectorToggle),
        state.hovered == HitTarget::ExtInspectorToggle,
    );

    // Row 2 (left): GlassRangeSlider + GlassTickSlider + GlassComboBox + GlassTokenField
    state.ext_range_rect = Rect::new(ex, ec_y + 126.0, left_w, 22.0);
    let r_lbl = format!(
        "{:.0}% – {:.0}%",
        state.ext_range_lo * 100.0,
        state.ext_range_hi * 100.0
    );
    GlassRangeSlider::draw(
        engine,
        ctx,
        state.ext_range_rect,
        Some(("区间滑块 RangeSlider", r_lbl.as_str())),
        state.ext_range_lo,
        state.ext_range_hi,
        state.ext_range_lo_grab.value,
        state.ext_range_hi_grab.value,
    );

    state.ext_tick_rect = Rect::new(ex, ec_y + 174.0, left_w, 22.0);
    let t_lbl = format!("档位 {}/5", state.ext_tick_idx + 1);
    GlassTickSlider::draw_animated(
        engine,
        ctx,
        state.ext_tick_rect,
        Some(("刻度滑块 TickSlider", t_lbl.as_str())),
        state.ext_tick_pos.value,
        state.ext_tick_idx,
        5,
        state.ext_tick_grab.value,
    );

    let combo_opts = [
        "Liquid Glass Regular",
        "Liquid Glass Clear",
        "SwiftUI 27 Toolbar",
        "GlassInspector",
    ];
    state.ext_combo_rect = Rect::new(ex, ec_y + 216.0, left_w, 32.0);
    let _ = GlassComboBox::draw_trigger(
        engine,
        ctx,
        state.ext_combo_rect,
        combo_opts[state.ext_combo_selected.min(3)],
        "输入或选择材质…",
        state.ext_combo_open,
        state.ext_combo_open,
    );

    let tok_r = Rect::new(ex, ec_y + 258.0, left_w, 34.0);
    state.ext_token_field_rect = tok_r;
    state.ext_token_remove_rects =
        GlassTokenField::draw(engine, ctx, tok_r, &state.ext_tokens, "点击添加标签…");

    // Row 2 (right): NumberPicker + TimePicker + Rating + ActionButtons
    let np_r = Rect::new(right_x, ec_y + 114.0, 68.0, 82.0);
    let np_press = if state.pressed_target == HitTarget::ExtNumberPrev {
        Some(0)
    } else if state.pressed_target == HitTarget::ExtNumberNext {
        Some(1)
    } else {
        None
    };
    let (np_prev, np_next) = GlassNumberPicker::draw_animated(
        engine,
        ctx,
        np_r,
        state.ext_number_val,
        10,
        48,
        "dp",
        state.ext_number_offset.value,
        np_press,
    );
    state.ext_number_prev_rect = np_prev;
    state.ext_number_next_rect = np_next;

    state.ext_time_rect = Rect::new(right_x + 82.0, ec_y + 114.0, 86.0, 32.0);
    GlassTimePicker::draw_compact(
        engine,
        ctx,
        state.ext_time_rect,
        state.ext_time_hour,
        state.ext_time_min,
        state.ext_time_open,
    );

    state.ext_copy_rect = Rect::new(
        right_x + 178.0,
        ec_y + 114.0,
        (right_w - 178.0).max(74.0),
        32.0,
    );
    GlassActionButtons::draw_action_animated(
        engine,
        ctx,
        state.ext_copy_rect,
        Icon::Copy,
        if state.ext_copy_confirmed > 0.0 {
            "已复制"
        } else {
            "复制"
        },
        state.ext_copy_confirmed > 0.0,
        state.press_scale_for(HitTarget::ExtCopyAction),
        state.hovered == HitTarget::ExtCopyAction,
    );

    let r_scales = [
        state.ext_rating_scales[0].value,
        state.ext_rating_scales[1].value,
        state.ext_rating_scales[2].value,
        state.ext_rating_scales[3].value,
        state.ext_rating_scales[4].value,
    ];
    let r_hov = match state.hovered {
        HitTarget::ExtRatingStar(s) => Some(s),
        _ => None,
    };
    state.ext_rating_rects = GlassRating::draw_animated(
        engine,
        ctx,
        right_x + 82.0,
        ec_y + 172.0,
        state.ext_rating,
        5,
        &r_scales,
        r_hov,
    );
    state.ext_help_rect = GlassActionButtons::draw_help(
        engine,
        ctx,
        right_x + right_w - 14.0,
        ec_y + 172.0,
        state.hovered == HitTarget::ExtHelpBtn,
    );

    // Row 2 (right lower): Charts trio (Bar + Area + Donut)
    let chart_y = ec_y + 210.0;
    let cw3 = (right_w - 76.0) * 0.5;
    engine.begin_d2d(None, None);
    GlassBarChart::draw(
        engine,
        ctx,
        Rect::new(right_x, chart_y, cw3, 66.0),
        &[0.35, 0.72, 0.50, 0.92, 0.64, 0.84],
        None,
    );
    GlassAreaChart::draw(
        engine,
        ctx,
        Rect::new(right_x + cw3 + 10.0, chart_y, cw3, 66.0),
        &[0.22, 0.48, 0.34, 0.68, 0.62, 0.90, 0.78],
        Some(ColorF::from_hex(0x36D167)),
    );
    GlassDonutChart::draw(
        engine,
        right_x + right_w - 30.0,
        chart_y + 33.0,
        24.0,
        7.0,
        &[
            (42.0, ctx.accent),
            (28.0, ColorF::from_hex(0x36D167)),
            (18.0, ColorF::from_hex(0xF59E0B)),
            (12.0, ColorF::from_hex(0x7C4DFF)),
        ],
    );
    engine.end_d2d();

    // Row 3 (left): SwipeRow + ReorderList + Pagination
    state.ext_swipe_rect = Rect::new(ex, ec_y + 306.0, left_w, 34.0);
    state.ext_swipe_action_rects = GlassSwipeRow::draw(
        engine,
        ctx,
        state.ext_swipe_rect,
        "滑动操作项（点击展开右侧按钮）",
        -116.0 * state.ext_swipe_anim.value,
        &[("删除", ColorF::from_hex(0xEF4444)), ("置顶", ctx.accent)],
    );
    let rhov = match state.hovered {
        HitTarget::ExtReorderItem(i) => Some(i),
        _ => None,
    };
    state.ext_reorder_rects = GlassReorderList::draw_interactive(
        engine,
        ctx,
        Rect::new(ex, ec_y + 350.0, left_w, 96.0),
        &state.ext_reorder_items,
        state.ext_reorder_drag,
        state.ext_reorder_insert,
        rhov,
    );
    let (pp, pn, prects) = GlassPagination::draw_animated(
        engine,
        ctx,
        Rect::new(ex, ec_y + 462.0, left_w, 28.0),
        state.ext_page_pill.value,
        state.ext_page,
        5,
    );
    state.ext_page_prev = pp;
    state.ext_page_next = pn;
    state.ext_page_rects = prects;

    // Row 3 (right): ImageFrame + DropZone + Accordion
    let img_w = (right_w - 10.0) * 0.44;
    GlassImageFrame::draw(
        engine,
        ctx,
        Rect::new(right_x, ec_y + 296.0, img_w, 84.0),
        12.0,
        ImageLoadState::Loaded(ctx.accent.with_alpha(0.75)),
        Some("AsyncImage"),
    );
    state.ext_dropzone_rect = Rect::new(
        right_x + img_w + 10.0,
        ec_y + 296.0,
        right_w - img_w - 10.0,
        84.0,
    );
    GlassDropZone::draw(
        engine,
        ctx,
        state.ext_dropzone_rect,
        "拖拽上传",
        "onDrop · 点击模拟",
        state.hovered == HitTarget::ExtDropZone,
    );
    state.ext_accordion_rects = GlassAccordion::draw_animated(
        engine,
        ctx,
        Rect::new(right_x, ec_y + 392.0, right_w, 124.0),
        &[
            ("手风琴 A · SwiftUI 27", "互斥展开容器，对齐桌面设置页。"),
            (
                "手风琴 B · Glass 角色",
                "已新增悬浮标签 / 工具栏 / 检视 / 输入玻璃。",
            ),
        ],
        &[
            state.ext_accordion_anims[0].value,
            state.ext_accordion_anims[1].value,
        ],
    );
}

// =============================================================================
// PAGE 2 — 光学材质 Optics
// =============================================================================
fn render_optics_solid(engine: &GlassEngine, state: &mut AppState, is_dark: bool, accent: ColorF) {
    let theme_snap = state.theme;
    let ctx = make_ctx_stub(engine, &theme_snap, is_dark, accent);
    let (col_l, col_w) = content_metrics(state);
    let mut y = 68.0 - state.scroll_y;

    let stage_card = Rect::new(col_l, y, col_w, 272.0);
    GlassCard::draw(engine, &ctx, stage_card, 16.0);
    let clarity_pct = format!(
        "当前统一通透度: {:.0}% {}",
        state.theme.glass_clarity * 100.0,
        if state.theme.reduce_transparency {
            "(已开启降低透明度)"
        } else if state.theme.glass_clarity < 0.1 {
            "(极清 Ultra-Clear)"
        } else if state.theme.glass_clarity > 0.85 {
            "(磨砂 Tinted)"
        } else {
            "(均衡 Balanced)"
        }
    );
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(
            stage_card.x + 22.0,
            stage_card.y + 16.0,
            stage_card.w - 44.0,
            42.0,
        ),
        "SwiftUI 27 分角色通透度矩阵（统一单滑块驱动）",
        Some(&clarity_pct),
    );

    let pattern = Rect::new(
        stage_card.x + 22.0,
        stage_card.y + 68.0,
        stage_card.w - 44.0,
        182.0,
    );
    fill_rrect(
        engine,
        pattern,
        12.0,
        if is_dark {
            ColorF::from_hex(0x0D0E11)
        } else {
            ColorF::from_hex(0xF3F4F6)
        },
    );
    for i in 0..24 {
        let px = pattern.x + i as f32 * (pattern.w / 24.0) + 4.0;
        let col = if i == 10 || i == 11 {
            accent.with_alpha(0.55)
        } else if i == 3 || i == 18 {
            ColorF::from_hex(0xFF5722).with_alpha(0.45)
        } else if i % 2 == 0 {
            if is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.16)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.16)
            }
        } else {
            ColorF::TRANSPARENT
        };
        if col.a > 0.001 {
            fill_rrect(
                engine,
                Rect::new(px, pattern.y + 10.0, 10.0, pattern.h - 20.0),
                5.0,
                col,
            );
        }
    }
    y += 288.0;

    // High-contrast monochrome cards
    let half_w = (col_w - 14.0) * 0.5;
    let lcard = Rect::new(col_l, y, half_w, 126.0);
    let dcard = Rect::new(col_l + half_w + 14.0, y, half_w, 126.0);
    fill_rrect(engine, lcard, 16.0, ColorF::WHITE);
    stroke_rrect(engine, lcard, 16.0, ctx.card_border(), 1.0);
    draw_text(
        engine,
        "亮白实体表面",
        Rect::new(lcard.x + 20.0, lcard.y + 18.0, lcard.w - 40.0, 24.0),
        14.5,
        DWRITE_FONT_WEIGHT_SEMI_BOLD,
        ColorF::from_hex(0x111114),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    draw_text(
        engine,
        "向上滚动穿过顶部玻璃栏，\n图标自动保持高对比近黑。",
        Rect::new(lcard.x + 20.0, lcard.y + 48.0, lcard.w - 40.0, 44.0),
        11.5,
        DWRITE_FONT_WEIGHT_NORMAL,
        ColorF::rgba(0.11, 0.11, 0.14, 0.62),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
        true,
    );
    draw_text(
        engine,
        "#FFFFFF · Light Surface",
        Rect::new(lcard.x + 20.0, lcard.bottom() - 28.0, lcard.w - 40.0, 18.0),
        10.5,
        DWRITE_FONT_WEIGHT_MEDIUM,
        ColorF::rgba(0.11, 0.11, 0.14, 0.42),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );

    fill_rrect(engine, dcard, 16.0, ColorF::from_hex(0x18191D));
    stroke_rrect(engine, dcard, 16.0, ColorF::rgba(1.0, 1.0, 1.0, 0.08), 1.0);
    draw_text(
        engine,
        "深黑实体表面",
        Rect::new(dcard.x + 20.0, dcard.y + 18.0, dcard.w - 40.0, 24.0),
        14.5,
        DWRITE_FONT_WEIGHT_SEMI_BOLD,
        ColorF::WHITE,
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    draw_text(
        engine,
        "即使浅色主题下滚动至此，\n非强调色图标也独立翻白。",
        Rect::new(dcard.x + 20.0, dcard.y + 48.0, dcard.w - 40.0, 44.0),
        11.5,
        DWRITE_FONT_WEIGHT_NORMAL,
        ColorF::rgba(1.0, 1.0, 1.0, 0.68),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
        true,
    );
    draw_text(
        engine,
        "#18191D · Dark Surface",
        Rect::new(dcard.x + 20.0, dcard.bottom() - 28.0, dcard.w - 40.0, 18.0),
        10.5,
        DWRITE_FONT_WEIGHT_MEDIUM,
        ColorF::rgba(1.0, 1.0, 1.0, 0.45),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    y += 144.0;

    let pyr_card = Rect::new(col_l, y, col_w, 108.0);
    GlassCard::draw(engine, &ctx, pyr_card, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(
            pyr_card.x + 22.0,
            pyr_card.y + 16.0,
            pyr_card.w - 44.0,
            42.0,
        ),
        "顶部 5 级渐进模糊金字塔（[32, 18, 8, 2, 0] dp）",
        Some("仅应用于顶部滚动边缘；底部渐变模糊保持关闭，符合糅合版规范"),
    );
    let lvl_w = (pyr_card.w - 44.0 - 32.0) / 5.0;
    for (i, label) in ["L0 · 32dp", "L1 · 18dp", "L2 · 8dp", "L3 · 2dp", "L4 · 0dp"]
        .iter()
        .enumerate()
    {
        let lr = Rect::new(
            pyr_card.x + 22.0 + i as f32 * (lvl_w + 8.0),
            pyr_card.y + 66.0,
            lvl_w,
            26.0,
        );
        fill_rrect(engine, lr, 8.0, ctx.subtle_fill());
        draw_text(
            engine,
            label,
            lr,
            10.5,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
    y += 140.0;
    state.max_scroll = (y + state.scroll_y - state.win_h_dp + 24.0).max(80.0);
}

fn render_optics_glass(engine: &GlassEngine, ctx: &GlassContext, state: &AppState) {
    let (col_l, col_w) = content_metrics(state);
    let pat_x = col_l + 22.0;
    let pat_y = 68.0 - state.scroll_y + 68.0;
    let pat_w = col_w - 44.0;
    let gap = 14.0;
    let sw = (pat_w - gap * 3.0) / 4.0;
    let sh = 138.0;
    let sy = pat_y + 22.0;

    let w_res = ctx
        .theme
        .resolve_role(GlassSurfaceRole::DesktopWidget, ctx.is_dark);
    let c_res = ctx
        .theme
        .resolve_role(GlassSurfaceRole::Chrome, ctx.is_dark);
    let m_res = ctx
        .theme
        .resolve_role(GlassSurfaceRole::ContextMenu, ctx.is_dark);
    let d_res = ctx.theme.resolve_role(GlassSurfaceRole::Modal, ctx.is_dark);

    // 1. Live `GlassDesktopWidget` — continuous exact blur on full-res `role_tmp` (zero bucket jump!)
    engine.blur_pass(
        &engine.pool.page,
        &engine.pool.blur_a,
        &engine.pool.role_tmp,
        w_res.blur_dp * engine.dpi_scale,
        w_res.saturation.min(1.25),
    );
    GlassDesktopWidget::draw(
        engine,
        ctx,
        &engine.pool.role_tmp,
        Rect::new(pat_x, sy, sw, sh),
        "桌面组件",
        &format!("{:.1} dp", w_res.blur_dp),
        &format!("底色 {:.0}% · 0–14", w_res.tint_alpha * 100.0),
        Icon::Sparkle,
    );

    // 2..4. Chrome / ContextMenu / Modal live role panels — each blurred continuously at its exact blur_dp!
    let roles = [
        (GlassSurfaceRole::Chrome, "铬层控件", c_res, "0–5"),
        (GlassSurfaceRole::ContextMenu, "右键菜单", m_res, "6–18"),
        (GlassSurfaceRole::Modal, "模态弹层", d_res, "8–22"),
    ];
    for (idx, (role, title, res, hint)) in roles.iter().enumerate() {
        let i = idx + 1;
        let r = Rect::new(pat_x + i as f32 * (sw + gap), sy, sw, sh);
        let glass = ctx.theme.glass_for_role(*role, ctx.is_dark);
        let rad = res.corner_radius_dp.max(0.0);
        engine.blur_pass(
            &engine.pool.page,
            &engine.pool.blur_a,
            &engine.pool.role_tmp,
            res.blur_dp * engine.dpi_scale,
            res.saturation.min(1.25),
        );
        engine.draw_glass_dp(
            &engine.pool.role_tmp,
            r,
            rad,
            &glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            Some(res.tint_color),
        );
        engine.begin_d2d(None, None);
        let metric_sz = (r.w * 0.165).clamp(14.5, 22.0);
        draw_text(
            engine,
            title,
            Rect::new(r.x + 8.0, r.y + 14.0, r.w - 16.0, 18.0),
            10.5,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            &format!("{:.1} dp", res.blur_dp),
            Rect::new(r.x + 8.0, r.y + 42.0, r.w - 16.0, 34.0),
            metric_sz,
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            &format!("底色 {:.0}% · {}", res.tint_alpha * 100.0, hint),
            Rect::new(r.x + 6.0, r.bottom() - 32.0, r.w - 12.0, 20.0),
            9.2,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
    }
}

// =============================================================================
// PAGE 3 — 三端映射 Mapping
// =============================================================================
fn render_mapping_solid(engine: &GlassEngine, state: &mut AppState, is_dark: bool, accent: ColorF) {
    let theme_snap = state.theme;
    let ctx = make_ctx_stub(engine, &theme_snap, is_dark, accent);
    let (col_l, col_w) = content_metrics(state);
    let mut y = 68.0 - state.scroll_y;
    let txt_pri = ctx.txt_primary();
    let txt_sec = ctx.txt_secondary();

    let map_card = Rect::new(col_l, y, col_w, 378.0);
    GlassCard::draw(engine, &ctx, map_card, 16.0);
    draw_text(
        engine,
        "三端 1:1 映射矩阵 · SwiftUI 27 ↔ Android ↔ Windows",
        Rect::new(
            map_card.x + 22.0,
            map_card.y + 18.0,
            map_card.w - 44.0,
            22.0,
        ),
        14.0,
        DWRITE_FONT_WEIGHT_SEMI_BOLD,
        txt_pri,
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );

    let rows: [(&str, &str, &str, &str); 9] = [
        (
            "组件 / 能力",
            "macOS SwiftUI 27",
            "Android (miuix)",
            "Windows (glass-ui)",
        ),
        (
            "融合容器",
            "GlassEffectContainer",
            "GlassContainer",
            "GPU smin 液态融合成形",
        ),
        (
            "玻璃按钮",
            ".buttonStyle(.glass)",
            "GlassIconButton",
            "GlassButton::Glass",
        ),
        (
            "主操作按钮",
            ".glassProminent",
            "GlassFAB",
            "GlassButton::Prominent",
        ),
        (
            "工具栏",
            ".toolbar 胶囊组",
            "GlassToolbar",
            "GlassToolbar (自动反色)",
        ),
        (
            "左侧栏",
            "NavigationSplitView",
            "NavigationRail",
            "实底侧栏 (#ECEEF2/#15161A)",
        ),
        (
            "调节控件",
            "Toggle/Slider/Picker",
            "Miuix 玻璃控件",
            "玻璃拨片 / 透镜滑块",
        ),
        (
            "高光方向",
            "纯上下边缘高光",
            "BLOOM 0°",
            "SDF 法线 |n.y| · 零侧光",
        ),
        (
            "自动反色",
            "自适应液态前景",
            "AUTO_CONTRAST",
            "9点WCAG · 零CPU回读",
        ),
    ];
    let rx = map_card.x + 20.0;
    let rw = map_card.w - 40.0;
    let c0 = rw * 0.15;
    let c1 = rw * 0.27;
    let c2 = rw * 0.24;
    let c3 = rw * 0.34;
    let mut ry = map_card.y + 52.0;
    for (idx, (a, b, c, d)) in rows.iter().enumerate() {
        let is_hdr = idx == 0;
        let row_r = Rect::new(rx, ry, rw, 32.0);
        if is_hdr {
            fill_rrect(engine, row_r, 8.0, ctx.subtle_fill());
        } else if idx % 2 == 0 {
            fill_rrect(
                engine,
                row_r,
                8.0,
                if is_dark {
                    ColorF::rgba(1.0, 1.0, 1.0, 0.025)
                } else {
                    ColorF::rgba(0.0, 0.0, 0.0, 0.022)
                },
            );
        }
        let col_d = if is_hdr { txt_sec } else { accent };
        draw_text(
            engine,
            a,
            Rect::new(rx + 10.0, ry, c0 - 10.0, 32.0),
            10.5,
            if is_hdr {
                DWRITE_FONT_WEIGHT_SEMI_BOLD
            } else {
                DWRITE_FONT_WEIGHT_MEDIUM
            },
            if is_hdr { txt_sec } else { txt_pri },
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            b,
            Rect::new(rx + c0 + 2.0, ry, c1 - 6.0, 32.0),
            10.0,
            DWRITE_FONT_WEIGHT_NORMAL,
            txt_sec,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            c,
            Rect::new(rx + c0 + c1 + 2.0, ry, c2 - 6.0, 32.0),
            10.0,
            DWRITE_FONT_WEIGHT_NORMAL,
            txt_sec,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        draw_text(
            engine,
            d,
            Rect::new(rx + c0 + c1 + c2 + 2.0, ry, c3 - 8.0, 32.0),
            10.0,
            if is_hdr {
                DWRITE_FONT_WEIGHT_SEMI_BOLD
            } else {
                DWRITE_FONT_WEIGHT_MEDIUM
            },
            col_d,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        ry += 34.0;
    }
    y += 394.0;

    // Live JSON Contract Preview Card
    let jcard = Rect::new(col_l, y, col_w, 232.0);
    GlassCard::draw(engine, &ctx, jcard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(jcard.x + 22.0, jcard.y + 16.0, jcard.w - 44.0, 42.0),
        "实时主题契约 JSON（glass-core 共享输出）",
        Some("所有参数仅在左侧「参数调节」Tab 中修改，以下契约实时同步"),
    );
    let code_box = Rect::new(jcard.x + 22.0, jcard.y + 66.0, jcard.w - 44.0, 146.0);
    fill_rrect(
        engine,
        code_box,
        10.0,
        if is_dark {
            ColorF::from_hex(0x0F1013)
        } else {
            ColorF::from_hex(0xF5F6F8)
        },
    );
    stroke_rrect(engine, code_box, 10.0, ctx.card_border(), 1.0);
    let json = state.theme.to_contract_json();
    draw_text(
        engine,
        &json,
        Rect::new(
            code_box.x + 14.0,
            code_box.y + 10.0,
            code_box.w - 28.0,
            code_box.h - 20.0,
        ),
        11.0,
        DWRITE_FONT_WEIGHT_MEDIUM,
        txt_pri,
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
        true,
    );
    y += 264.0;

    state.max_scroll = (y + state.scroll_y - state.win_h_dp + 24.0).max(80.0);
}

// =============================================================================
// PAGE 4 — 参数调节 Tuning (SINGLE SOURCE OF TRUTH for ALL glass parameters!)
// =============================================================================
fn render_tuning_solid(engine: &GlassEngine, state: &mut AppState, is_dark: bool, accent: ColorF) {
    let theme_snap = state.theme;
    let ctx = make_ctx_stub(engine, &theme_snap, is_dark, accent);
    let (col_l, col_w) = content_metrics(state);
    let mut y = 68.0 - state.scroll_y;

    // 1. MASTER Global Transparency + Appearance + Accent + Export
    let gcard = Rect::new(col_l, y, col_w, 210.0);
    GlassCard::draw(engine, &ctx, gcard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(gcard.x + 22.0, gcard.y + 14.0, gcard.w - 230.0, 40.0),
        "全局总控 · 唯一「通透度」滑块与主题设置",
        Some("当前数值已固化为默认规范（全局通透度默认 35%），仅全局通透度保留运行时调节"),
    );
    state.tuning_export_rect = Rect::new(gcard.right() - 122.0, gcard.y + 18.0, 100.0, 30.0);

    // Master global transparency slider (full wide prominent row!)
    state.tuning_clarity_rect = Rect::new(gcard.x + 22.0, gcard.y + 82.0, gcard.w - 44.0, 24.0);

    // Appearance (Light / Dark) + 8 Accent Swatches + Accessibility Toggle
    let row_y = gcard.y + 122.0;
    state.tuning_theme_light_rect = Rect::new(gcard.x + 22.0, row_y, 92.0, 30.0);
    state.tuning_theme_dark_rect = Rect::new(gcard.x + 120.0, row_y, 92.0, 30.0);

    let sw_sz = 24.0;
    let sw_x0 = gcard.x + 236.0;
    for i in 0..8 {
        state.tuning_accent_rects[i] =
            Rect::new(sw_x0 + i as f32 * (sw_sz + 10.0), row_y + 3.0, sw_sz, sw_sz);
    }

    let tog_y = gcard.y + 166.0;
    let toggle_labels = [
        "降低透明度 (无障碍)",
        "自动反色 Auto Contrast",
        "顶部模糊栏 ScrollEdge",
        "窗口激活态 Active",
    ];
    let tw = (gcard.w - 44.0) / 4.0;
    for (i, label) in toggle_labels.iter().enumerate() {
        let r = Rect::new(gcard.x + 22.0 + i as f32 * tw, tog_y, tw - 8.0, 26.0);
        state.tuning_toggle_rects[i] = r;
        draw_text(
            engine,
            label,
            Rect::new(r.x + 48.0, r.y, (r.w - 50.0).max(60.0), r.h),
            10.5,
            DWRITE_FONT_WEIGHT_MEDIUM,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
    y += gcard.h + 16.0;

    // 2. PER-COMPONENT PARAMETER EDITOR (ALL 12 roles including TabBar / Toolbar / Inspector / InputGlass!)
    // The `ControlLens` role reveals its 6 press-lens params; other roles reserve one note row.
    let role_rows = if state.selected_role() == GlassSurfaceRole::ControlLens {
        TUNING_ROLE_SLIDER_COUNT
    } else {
        6
    };
    let rcard = Rect::new(col_l, y, col_w, 580.0 + role_rows as f32 * 44.0);
    GlassCard::draw(engine, &ctx, rcard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(rcard.x + 22.0, rcard.y + 14.0, rcard.w - 44.0, 40.0),
        "分组件参数调节（全部 12 类环境角色 · 含标签栏 / 工具栏 / 检视面板 / 输入玻璃）",
        Some("每类玻璃组件均可独立调节模糊范围、遮罩范围、圆角与深/浅遮罩色"),
    );

    // 12 Role Selector Pill Tabs (2 neat rows of 6 tabs so every label reads cleanly!)
    let rx = rcard.x + 22.0;
    let rw = rcard.w - 44.0;
    let tab_gap = 6.0;
    let tab_cols = 6;
    let tab_w = (rw - tab_gap * (tab_cols - 1) as f32) / tab_cols as f32;
    let tab_y = rcard.y + 60.0;
    for i in 0..GlassSurfaceRole::COUNT {
        let col = i % tab_cols;
        let row = i / tab_cols;
        state.tuning_role_tab_rects[i] = Rect::new(
            rx + col as f32 * (tab_w + tab_gap),
            tab_y + row as f32 * 34.0,
            tab_w,
            28.0,
        );
    }

    // Left: live sliders for the selected role (5 role params + press-lens params for ControlLens);
    // Right: live preview stage over high-contrast stripes
    let ed_y = tab_y + 78.0;
    let slider_col_w = rw * 0.56;
    for i in 0..role_rows {
        state.tuning_role_slider_rects[i] =
            Rect::new(rx, ed_y + 18.0 + i as f32 * 44.0, slider_col_w, 22.0);
    }

    // Light & Dark Mask Color Swatch Rows right beneath the sliders!
    let col_row_y = ed_y + 18.0 + role_rows as f32 * 44.0 - 14.0;
    let sel_spec = state.theme.role_specs[state.selected_role() as usize];
    let (custom_light, custom_dark) = layout_mask_color_rows(
        engine,
        &ctx,
        rx,
        col_row_y,
        rw,
        sel_spec.tint_rgb_light,
        sel_spec.tint_rgb_dark,
        &mut state.tuning_role_light_swatch_rects,
        &mut state.tuning_role_dark_swatch_rects,
    );
    state.mask_picker_custom_light_rect = custom_light;
    state.mask_picker_custom_dark_rect = custom_dark;

    let prev_x = rx + slider_col_w + 22.0;
    let prev_w = (rw - slider_col_w - 22.0).max(160.0);
    let stage = Rect::new(prev_x, ed_y + 6.0, prev_w, 210.0);
    fill_rrect(
        engine,
        stage,
        14.0,
        if is_dark {
            ColorF::from_hex(0x0E0F13)
        } else {
            ColorF::from_hex(0xEFF1F5)
        },
    );
    for i in 0..14 {
        if i % 2 == 0 {
            let sx = stage.x + i as f32 * (stage.w / 14.0) + 5.0;
            let col = if i == 6 || i == 8 {
                accent.with_alpha(0.55)
            } else if i == 2 {
                ColorF::from_hex(0xFF5722).with_alpha(0.45)
            } else if is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.16)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.16)
            };
            fill_rrect(
                engine,
                Rect::new(sx, stage.y + 12.0, 11.0, stage.h - 24.0),
                5.0,
                col,
            );
        }
    }

    // 8-role live summary table underneath (clickable rows select the role!)
    let tbl_y = col_row_y + 74.0;
    let hdr_r = Rect::new(rx, tbl_y, rw, 28.0);
    fill_rrect(engine, hdr_r, 8.0, ctx.subtle_fill());
    let cols = [0.16, 0.20, 0.20, 0.10, 0.12, 0.22];
    let hdrs = [
        "角色 Role",
        "模糊范围 (0–100%)",
        "遮罩范围 (0–100%)",
        "圆角",
        "浅/深色",
        "当前解析值",
    ];
    let mut cx = rx;
    for (ci, h) in hdrs.iter().enumerate() {
        let cw = rw * cols[ci];
        draw_text(
            engine,
            h,
            Rect::new(cx + 8.0, hdr_r.y, cw - 10.0, hdr_r.h),
            10.0,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_secondary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        cx += cw;
    }

    for (ri, role) in glass_core::GlassSurfaceRole::ALL.iter().enumerate() {
        let rr = Rect::new(rx, tbl_y + 30.0 + ri as f32 * 26.0, rw, 24.0);
        state.tuning_role_row_rects[ri] = rr;
        let sel = ri == state.selected_tuning_role;
        if sel {
            fill_rrect(
                engine,
                rr,
                6.0,
                accent.with_alpha(if is_dark { 0.22 } else { 0.11 }),
            );
        } else if ri % 2 == 1 {
            fill_rrect(
                engine,
                rr,
                6.0,
                if is_dark {
                    ColorF::rgba(1.0, 1.0, 1.0, 0.025)
                } else {
                    ColorF::rgba(0.0, 0.0, 0.0, 0.02)
                },
            );
        }
        let spec = state.theme.role_specs[*role as usize];
        let res = state.theme.resolve_role(*role, is_dark);
        let vals = [
            role.label().to_string(),
            format!("{:.1} – {:.1} dp", spec.blur_min_dp, spec.blur_max_dp),
            format!(
                "{:.0}% – {:.0}%",
                spec.tint_min_light * 100.0,
                spec.tint_max_light * 100.0
            ),
            format!("{:.0} dp", spec.corner_radius_dp),
            String::new(),
            format!("{:.1} dp · {:.0}%", res.blur_dp, res.tint_alpha * 100.0),
        ];
        let mut rcx = rx;
        for (ci, v) in vals.iter().enumerate() {
            let cw = rw * cols[ci];
            if ci == 4 {
                let l_sw = Rect::new(rcx + 10.0, rr.center_y() - 6.0, 12.0, 12.0);
                let d_sw = Rect::new(rcx + 26.0, rr.center_y() - 6.0, 12.0, 12.0);
                fill_rrect(engine, l_sw, 6.0, ColorF::from_hex(spec.tint_rgb_light));
                stroke_rrect(engine, l_sw, 6.0, ctx.card_border(), 0.9);
                fill_rrect(engine, d_sw, 6.0, ColorF::from_hex(spec.tint_rgb_dark));
                stroke_rrect(engine, d_sw, 6.0, ctx.card_border(), 0.9);
            } else {
                draw_text(
                    engine,
                    v,
                    Rect::new(rcx + 8.0, rr.y, cw - 10.0, rr.h),
                    10.0,
                    if sel || ci == 0 {
                        DWRITE_FONT_WEIGHT_SEMI_BOLD
                    } else {
                        DWRITE_FONT_WEIGHT_NORMAL
                    },
                    if sel && ci == 0 {
                        accent
                    } else if ci == 0 {
                        ctx.txt_primary()
                    } else {
                        ctx.txt_secondary()
                    },
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    false,
                );
            }
            rcx += cw;
        }
    }
    y += rcard.h + 16.0;

    // 3. Global Optical Base (Smooth-U refraction + AppleGlass-17 highlight/side-darkening)
    let ocard = Rect::new(col_l, y, col_w, 290.0);
    GlassCard::draw(engine, &ctx, ocard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(ocard.x + 22.0, ocard.y + 14.0, ocard.w - 44.0, 40.0),
        "全局光学底层 · Smooth-U 折射与 AppleGlass-17 边缘",
        Some("统一驱动所有玻璃元件的 Snell 折射、色散、高光与两侧压黑"),
    );
    let pgap = 10.0;
    let pbw = ((ocard.w - 44.0 - pgap * 3.0) / 4.0).max(80.0);
    for i in 0..4 {
        state.tuning_preset_rects[i] = Rect::new(
            ocard.x + 22.0 + i as f32 * (pbw + pgap),
            ocard.y + 58.0,
            pbw,
            30.0,
        );
    }
    let col_gap = 26.0;
    let cw = (ocard.w - 44.0 - col_gap * 2.0) / 3.0;
    for i in 0..9 {
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        state.tuning_slider_rects[i] = Rect::new(
            ocard.x + 22.0 + col * (cw + col_gap),
            ocard.y + 118.0 + row * 50.0,
            cw,
            22.0,
        );
    }
    y += ocard.h + 36.0;

    // 4. Top scroll-edge blur bar & sidebar pyramid (progressive Gaussian blur)
    let bcard = Rect::new(col_l, y, col_w, 236.0);
    GlassCard::draw(engine, &ctx, bcard, 16.0);
    GlassSectionHeader::draw(
        engine,
        &ctx,
        Rect::new(bcard.x + 22.0, bcard.y + 14.0, bcard.w - 44.0, 40.0),
        "顶部模糊栏 · 渐进模糊金字塔（含侧边栏）",
        Some("控制内容区与侧边栏滚动时的顶部渐进模糊：高度 / 模糊强度 / 栏浓度 / 蒙版浓度 / 深·浅遮罩色"),
    );
    let tbw = (bcard.w - 44.0 - col_gap * 2.0) / 3.0;
    for i in 0..TOP_BLUR_SLIDER_COUNT {
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        state.top_blur_slider_rects[i] = Rect::new(
            bcard.x + 22.0 + col * (tbw + col_gap),
            bcard.y + 82.0 + row * 46.0,
            tbw,
            22.0,
        );
    }
    // Light & dark mask color swatch rows for the top blur bar
    let (custom_light, custom_dark) = layout_mask_color_rows(
        engine,
        &ctx,
        bcard.x + 22.0,
        bcard.y + 168.0,
        bcard.w - 44.0,
        state.theme.top_blur_tint_light,
        state.theme.top_blur_tint_dark,
        &mut state.top_blur_light_swatch_rects,
        &mut state.top_blur_dark_swatch_rects,
    );
    state.top_blur_custom_light_rect = custom_light;
    state.top_blur_custom_dark_rect = custom_dark;
    y += bcard.h + 36.0;

    state.max_scroll = (y + state.scroll_y - state.win_h_dp + 24.0).max(160.0);
}

/// Lays out one light/dark mask-color swatch block (two labels + two rows of 8 preset swatches
/// + a trailing custom-color button per row) inside `[x, x + total_w)`. Returns the two custom
/// button rects `(light, dark)`.
#[allow(clippy::too_many_arguments)]
fn layout_mask_color_rows(
    engine: &GlassEngine,
    ctx: &GlassContext,
    x: f32,
    label_y: f32,
    total_w: f32,
    light_hex: u32,
    dark_hex: u32,
    light_rects: &mut [Rect; 8],
    dark_rects: &mut [Rect; 8],
) -> (Rect, Rect) {
    const SW: f32 = 22.0;
    const SG: f32 = 7.0;
    let col_w = (total_w - 24.0) * 0.5;
    let dark_x = x + col_w + 24.0;
    let text_y = label_y + 22.0;
    for (lx, hex, title) in [
        (x, light_hex, "浅色遮罩色"),
        (dark_x, dark_hex, "深色遮罩色"),
    ] {
        draw_text(
            engine,
            &format!("{}  #{:06X}", title, hex & 0xFFFFFF),
            Rect::new(lx, label_y, col_w, 16.0),
            10.5,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
    for i in 0..8 {
        let dx = i as f32 * (SW + SG);
        light_rects[i] = Rect::new(x + dx, text_y, SW, SW);
        dark_rects[i] = Rect::new(dark_x + dx, text_y, SW, SW);
    }
    let custom_dx = 8.0 * (SW + SG) + 4.0;
    (
        Rect::new(x + custom_dx, text_y, SW, SW),
        Rect::new(dark_x + custom_dx, text_y, SW, SW),
    )
}

/// Draws one row of circular mask-color swatches; the swatch matching `selected_hex` gets an accent ring.
fn draw_mask_swatch_row(
    engine: &GlassEngine,
    ctx: &GlassContext,
    rects: &[Rect; 8],
    selected_hex: u32,
) {
    for (i, &r) in rects.iter().enumerate() {
        let hex = MASK_PRESETS[i];
        let selected = (selected_hex & 0xFFFFFF) == hex;
        let rad = r.h * 0.5;
        fill_rrect(engine, r, rad, ColorF::from_hex(hex));
        if selected {
            stroke_rrect(
                engine,
                Rect::new(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0),
                rad + 2.0,
                ctx.accent,
                1.8,
            );
        } else {
            stroke_rrect(engine, r, rad, ctx.card_border(), 1.0);
        }
    }
}

/// Trailing "custom color" swatch: shows the role's actual color when it is not one of the eight
/// presets, otherwise a neutral picker button with a palette glyph. Accent ring = picker open.
fn draw_custom_mask_swatch(
    engine: &GlassEngine,
    ctx: &GlassContext,
    r: Rect,
    current_hex: u32,
    active: bool,
) {
    let hex = current_hex & 0xFFFFFF;
    let rad = r.h * 0.5;
    if MASK_PRESETS.contains(&hex) {
        fill_rrect(engine, r, rad, ctx.subtle_fill());
        if let Ok(b) = engine.brush(ctx.txt_secondary()) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::Palette,
                r.center_x(),
                r.center_y(),
                11.0,
                1.6,
                &b,
            );
        }
    } else {
        fill_rrect(engine, r, rad, ColorF::from_hex(hex));
    }
    if active {
        stroke_rrect(
            engine,
            Rect::new(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0),
            rad + 2.0,
            ctx.accent,
            1.8,
        );
    } else {
        stroke_rrect(engine, r, rad, ctx.card_border(), 1.0);
    }
}

fn render_tuning_glass(engine: &GlassEngine, ctx: &GlassContext, state: &AppState) {
    // 1. Master Global Clarity Slider + Export + Appearance + Accents + Toggles
    let clarity_label = format!(
        "{:.0}% {}",
        state.theme.glass_clarity * 100.0,
        if state.theme.reduce_transparency {
            "(降低透明度)"
        } else if state.theme.glass_clarity < 0.08 {
            "(极清)"
        } else if state.theme.glass_clarity > 0.88 {
            "(磨砂着色)"
        } else {
            "(均衡)"
        }
    );
    GlassSlider::draw(
        engine,
        ctx,
        state.tuning_clarity_rect,
        Some((
            "全局通透度（0% 最透明 ↔ 100% 磨砂着色）",
            clarity_label.as_str(),
        )),
        state.theme.glass_clarity,
        state.tuning_clarity_grab.value,
    );
    let exp_ps = state.press_scale_for(HitTarget::TuningExportSpecs);
    GlassButton::draw(
        engine,
        ctx,
        state.tuning_export_rect,
        "导出参数",
        Some(Icon::Copy),
        GlassButtonStyle::Prominent,
        exp_ps,
        state.hovered == HitTarget::TuningExportSpecs,
    );

    engine.begin_d2d(None, None);
    for (r, is_l, lbl) in [
        (state.tuning_theme_light_rect, true, "浅色 Light"),
        (state.tuning_theme_dark_rect, false, "深色 Dark"),
    ] {
        let active = is_l == !ctx.is_dark;
        fill_rrect(
            engine,
            r,
            8.0,
            if active {
                ctx.accent
            } else {
                ctx.subtle_fill()
            },
        );
        draw_text(
            engine,
            lbl,
            r,
            11.0,
            if active {
                DWRITE_FONT_WEIGHT_SEMI_BOLD
            } else {
                DWRITE_FONT_WEIGHT_MEDIUM
            },
            if active {
                ColorF::WHITE
            } else {
                ctx.txt_primary()
            },
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
    for i in 0..8 {
        let r = state.tuning_accent_rects[i];
        fill_rrect(engine, r, 12.0, ColorF::from_hex(ACCENT_PRESETS[i].hex));
        if state.selected_accent_idx == i {
            stroke_rrect(
                engine,
                Rect::new(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0),
                14.0,
                ctx.txt_primary(),
                1.6,
            );
            if let Ok(wb) = engine.brush(ColorF::WHITE) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    Icon::Check,
                    r.center_x(),
                    r.center_y(),
                    11.0,
                    2.0,
                    &wb,
                );
            }
        }
    }
    engine.end_d2d();

    for i in 0..4 {
        let r = state.tuning_toggle_rects[i];
        GlassToggle::draw(
            engine,
            ctx,
            r.x,
            r.y + 2.0,
            state.tuning_toggle_anim[i].value,
            state.tuning_toggle_press_anim[i].value,
        );
    }

    // 2. Role Selector Tabs + 5 Per-Role Sliders + Live Preview Box!
    engine.begin_d2d(None, None);
    for (i, role) in glass_core::GlassSurfaceRole::ALL.iter().enumerate() {
        let r = state.tuning_role_tab_rects[i];
        let active = i == state.selected_tuning_role;
        fill_rrect(
            engine,
            r,
            8.0,
            if active {
                ctx.accent
            } else {
                ctx.subtle_fill()
            },
        );
        draw_text(
            engine,
            role.label(),
            r,
            10.0,
            if active {
                DWRITE_FONT_WEIGHT_SEMI_BOLD
            } else {
                DWRITE_FONT_WEIGHT_MEDIUM
            },
            if active {
                ColorF::WHITE
            } else {
                ctx.txt_primary()
            },
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
    }
    engine.end_d2d();

    let sel_idx = state.selected_role() as usize;
    let sel_role = state.selected_role();
    let spec = state.theme.role_specs[sel_idx];
    let res = state.theme.resolve_role(sel_role, ctx.is_dark);

    let role_sliders: [(&str, String); TUNING_ROLE_SLIDER_COUNT] = [
        (
            "最小模糊 Blur Min (0%)",
            format!("{:.1} dp", spec.blur_min_dp),
        ),
        (
            "最大模糊 Blur Max (100%)",
            format!("{:.1} dp", spec.blur_max_dp),
        ),
        (
            "最小遮罩 Tint Min (0%)",
            format!("{:.0}%", spec.tint_min_light * 100.0),
        ),
        (
            "最大遮罩 Tint Max (100%)",
            format!("{:.0}%", spec.tint_max_light * 100.0),
        ),
        (
            "圆角半径 Corner Radius",
            format!("{:.1} dp", spec.corner_radius_dp),
        ),
        (
            "按压放大 Press Scale",
            format!("{:.2}×", state.theme.lens_press_scale),
        ),
        (
            "弹性回弹 Bounce",
            format!("{:.0}%", state.theme.lens_bounce * 100.0),
        ),
        (
            "果冻挤压 Squash",
            format!("{:.0}%", state.theme.lens_squash * 100.0),
        ),
        (
            "透镜深度 Lens Depth",
            format!("{:.1} dp", state.theme.lens_refraction_height_dp),
        ),
        (
            "透镜折射 Lens Refraction",
            format!("{:.1} dp", state.theme.lens_refraction_amount_dp),
        ),
        (
            "透镜色散 Lens Dispersion",
            format!("{:.0}%", state.theme.pill_chromatic_aberration * 100.0),
        ),
    ];
    for (i, (label, val)) in role_sliders.iter().enumerate() {
        let disabled_note = match (i, sel_role) {
            (4, GlassSurfaceRole::Sidebar) => Some("圆角半径 — 侧边栏贴边停靠，无圆角"),
            (5, role) if role != GlassSurfaceRole::ControlLens => {
                Some("按压放大 / 弹性 / 挤压 / 透镜光学 — 仅「按压透镜」角色生效")
            }
            (6.., role) if role != GlassSurfaceRole::ControlLens => continue,
            _ => None,
        };
        if let Some(note) = disabled_note {
            engine.begin_d2d(None, None);
            draw_text(
                engine,
                note,
                state.tuning_role_slider_rects[i],
                10.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                ctx.txt_secondary(),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            engine.end_d2d();
            continue;
        }
        GlassSlider::draw(
            engine,
            ctx,
            state.tuning_role_slider_rects[i],
            Some((*label, val.as_str())),
            state.role_slider_value(sel_idx, i),
            state.tuning_role_slider_grab[i].value,
        );
    }

    // Render the selected role's light & dark mask-color swatches
    engine.begin_d2d(None, None);
    draw_mask_swatch_row(
        engine,
        ctx,
        &state.tuning_role_light_swatch_rects,
        spec.tint_rgb_light,
    );
    draw_mask_swatch_row(
        engine,
        ctx,
        &state.tuning_role_dark_swatch_rects,
        spec.tint_rgb_dark,
    );
    let picker_row = state
        .mask_picker
        .filter(|m| m.target == MaskTarget::Role(sel_role))
        .map(|m| m.dark);
    draw_custom_mask_swatch(
        engine,
        ctx,
        state.mask_picker_custom_light_rect,
        spec.tint_rgb_light,
        picker_row == Some(false),
    );
    draw_custom_mask_swatch(
        engine,
        ctx,
        state.mask_picker_custom_dark_rect,
        spec.tint_rgb_dark,
        picker_row == Some(true),
    );
    engine.end_d2d();

    // Top blur bar mask-color swatches (light / dark presets + custom picker buttons)
    let tb_picker = state
        .mask_picker
        .filter(|m| m.target == MaskTarget::TopBlurBar)
        .map(|m| m.dark);
    engine.begin_d2d(None, None);
    draw_mask_swatch_row(
        engine,
        ctx,
        &state.top_blur_light_swatch_rects,
        state.theme.top_blur_tint_light,
    );
    draw_mask_swatch_row(
        engine,
        ctx,
        &state.top_blur_dark_swatch_rects,
        state.theme.top_blur_tint_dark,
    );
    draw_custom_mask_swatch(
        engine,
        ctx,
        state.top_blur_custom_light_rect,
        state.theme.top_blur_tint_light,
        tb_picker == Some(false),
    );
    draw_custom_mask_swatch(
        engine,
        ctx,
        state.top_blur_custom_dark_rect,
        state.theme.top_blur_tint_dark,
        tb_picker == Some(true),
    );
    engine.end_d2d();

    // Live optical preview card inside the stripe stage using the selected role's EXACT live blur/tint/radius!
    let (col_l, col_w) = content_metrics(state);
    let rw = col_w - 44.0;
    let slider_col_w = rw * 0.56;
    let prev_x = col_l + 22.0 + slider_col_w + 22.0;
    let prev_w = (rw - slider_col_w - 22.0).max(160.0);
    let ed_y = 68.0 - state.scroll_y + 210.0 + 16.0 + 60.0 + 78.0;
    let stage = Rect::new(prev_x, ed_y + 6.0, prev_w, 210.0);
    let prev_box = Rect::new(
        stage.x + 22.0,
        stage.y + 34.0,
        (stage.w - 44.0).max(80.0),
        stage.h - 68.0,
    );
    // Continuous exact blur pass into full-res `role_tmp` — ZERO jump at 0.25 / 5.0 / 11.0 dp!
    engine.blur_pass(
        &engine.pool.page,
        &engine.pool.blur_a,
        &engine.pool.role_tmp,
        res.blur_dp * engine.dpi_scale,
        res.saturation.min(1.25),
    );
    let prev_glass = ctx.theme.glass_for_role(sel_role, ctx.is_dark);
    engine.draw_glass_dp(
        &engine.pool.role_tmp,
        prev_box,
        spec.corner_radius_dp.max(0.0),
        &prev_glass,
        ctx.is_dark,
        ctx.appears_active,
        true,
        (0.0, 0.0),
        Some(res.tint_color),
    );
    engine.begin_d2d(None, None);
    draw_text(
        engine,
        sel_role.label(),
        Rect::new(prev_box.x + 8.0, prev_box.y + 24.0, prev_box.w - 16.0, 20.0),
        11.5,
        DWRITE_FONT_WEIGHT_SEMI_BOLD,
        ctx.txt_secondary(),
        DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    draw_text(
        engine,
        &format!("{:.1} dp", res.blur_dp),
        Rect::new(prev_box.x + 8.0, prev_box.y + 52.0, prev_box.w - 16.0, 34.0),
        22.0,
        DWRITE_FONT_WEIGHT_BOLD,
        ctx.txt_primary(),
        DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    draw_text(
        engine,
        &format!(
            "遮罩 {:.0}% · 圆角 {:.0} dp",
            res.tint_alpha * 100.0,
            spec.corner_radius_dp
        ),
        Rect::new(
            prev_box.x + 8.0,
            prev_box.bottom() - 32.0,
            prev_box.w - 16.0,
            20.0,
        ),
        10.0,
        DWRITE_FONT_WEIGHT_MEDIUM,
        ctx.txt_secondary(),
        DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    engine.end_d2d();

    // 3. Global Optical Base Presets & 9 Sliders
    let presets = [
        ("预览原版 100%", GlassButtonStyle::Prominent),
        ("模块预设", GlassButtonStyle::Glass),
        ("高透水晶", GlassButtonStyle::Glass),
        ("重置默认", GlassButtonStyle::Destructive),
    ];
    for (i, (label, style)) in presets.iter().enumerate() {
        let target = HitTarget::TuningPreset(i);
        let ps = state.press_scale_for(target);
        GlassButton::draw(
            engine,
            ctx,
            state.tuning_preset_rects[i],
            label,
            None,
            *style,
            ps,
            state.hovered == target,
        );
    }
    let slider_defs: [(&str, String); 9] = [
        (
            "折射强度 Refraction",
            format!("{:.0}", state.liquid.refraction),
        ),
        ("边缘深度 Depth", format!("{:.1} dp", state.liquid.depth)),
        (
            "色散强度 Dispersion",
            format!("{:.0}", state.liquid.dispersion),
        ),
        (
            "光照角度 Angle",
            format!("{:.0}°", state.liquid.light_angle),
        ),
        (
            "高光强度 Highlight",
            format!("{:.0}%", state.apple_edge.highlight_scale * 100.0),
        ),
        (
            "镜面亮边 Rim",
            format!("{:.0}%", state.apple_edge.rim_scale * 100.0),
        ),
        (
            "两侧压黑 EdgeBias",
            format!("{:.0}%", state.apple_edge.edge_bias_scale * 100.0),
        ),
        (
            "暗弧扩散 ArcSpread",
            format!("{:.0}%", state.apple_edge.arc_spread_scale * 100.0),
        ),
        (
            "内环弥散 Ring",
            format!("{:.0}%", state.apple_edge.ring_scale * 100.0),
        ),
    ];
    for (i, (label, val)) in slider_defs.iter().enumerate() {
        GlassSlider::draw(
            engine,
            ctx,
            state.tuning_slider_rects[i],
            Some((*label, val.as_str())),
            state.tuning_slider_value(i),
            state.tuning_slider_grab[i].value,
        );
    }
    let top_blur_defs: [(&str, String); TOP_BLUR_SLIDER_COUNT] = [
        (
            "顶部高度 Top Height",
            format!("{:.0} dp", state.theme.top_blur_height_dp),
        ),
        (
            "侧边栏高度 Sidebar Height",
            format!("{:.0} dp", state.theme.sidebar_blur_height_dp),
        ),
        (
            "模糊强度 Blur Strength",
            format!("{:.2}×", state.theme.top_blur_radius_scale),
        ),
        (
            "栏浓度 Opacity",
            format!("{:.0}%", state.theme.top_blur_strength * 100.0),
        ),
        (
            "蒙版浓度 Veil",
            format!("{:.0}%", state.theme.top_blur_veil_alpha * 100.0),
        ),
    ];
    for (i, (label, val)) in top_blur_defs.iter().enumerate() {
        GlassSlider::draw(
            engine,
            ctx,
            state.top_blur_slider_rects[i],
            Some((*label, val.as_str())),
            state.top_blur_slider_value(i),
            state.top_blur_slider_grab[i].value,
        );
    }
}

// =============================================================================
// Unified Top Header Bar
// =============================================================================
fn render_top_chrome(engine: &GlassEngine, ctx: &GlassContext, state: &AppState) {
    let title_rect = Rect::new(state.header_title_x, 12.0, 260.0, 28.0);
    if ctx.theme.auto_contrast_foreground {
        engine.begin_d2d(Some(&engine.pool.mask), Some([0.0, 0.0, 0.0, 0.0]));
        draw_text(
            engine,
            SidebarPage::ALL[state.active_tab].label(),
            title_rect,
            17.0,
            DWRITE_FONT_WEIGHT_BOLD,
            ColorF::WHITE,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
        engine.composite_auto_contrast_dp(
            ctx.crisp_backdrop,
            title_rect,
            ctx.tint,
            ctx.is_dark,
            0.94,
            false,
        );
    } else {
        engine.begin_d2d(None, None);
        draw_text(
            engine,
            SidebarPage::ALL[state.active_tab].label(),
            title_rect,
            17.0,
            DWRITE_FONT_WEIGHT_BOLD,
            ctx.txt_primary(),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        engine.end_d2d();
    }

    let tog_ps = state.press_scale_for(HitTarget::SidebarToggle);
    SidebarToggleCapsule::draw(
        engine,
        ctx,
        state.sidebar_toggle_rect,
        state.sidebar_open,
        tog_ps,
    );

    let nav_hov = match state.hovered {
        HitTarget::NavBack => Some(0),
        HitTarget::NavForward => Some(1),
        _ => None,
    };
    let nav_press = match state.pressed_target {
        HitTarget::NavBack => Some(0),
        HitTarget::NavForward => Some(1),
        _ => None,
    };
    HistoryNavCapsule::draw(
        engine,
        ctx,
        state.history_nav_rect,
        state.can_go_back(),
        state.can_go_forward(),
        nav_hov,
        nav_press,
        state.press_feedback.scale.value,
    );

    let theme_ps = state.press_scale_for(HitTarget::ThemeToggle);
    GlassIconButton::draw(
        engine,
        ctx,
        state.theme_toggle_rect,
        if ctx.is_dark { Icon::Sun } else { Icon::Moon },
        None,
        false,
        theme_ps,
        state.hovered == HitTarget::ThemeToggle,
        true,
    );

    let top_items: [ToolbarItem; 3] = [
        ToolbarItem {
            icon: Icon::Search,
            active: false,
            press_scale: state.press_scale_for(HitTarget::ToolbarSearch),
        },
        ToolbarItem {
            icon: Icon::Bell,
            active: false,
            press_scale: state.press_scale_for(HitTarget::ToolbarToast),
        },
        ToolbarItem {
            icon: Icon::Sliders,
            active: state.active_tab == 4,
            press_scale: state.press_scale_for(HitTarget::ToolbarInspector),
        },
    ];
    GlassToolbar::draw(engine, ctx, state.toolbar_rect, &top_items, false);

    let hover_group = state
        .traffic_group_rect
        .contains(state.pointer_dp.0, state.pointer_dp.1);
    TrafficLights::draw(
        engine,
        &state.traffic_rects,
        hover_group,
        ctx.appears_active,
        ctx.is_dark,
    );
}
