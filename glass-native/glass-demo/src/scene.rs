//! 4-page interactive showcase host powered by the reusable `glass-ui` component library.
//!
//! Pages:
//! - Page 0: 概览 Overview (SwiftUI 27 calm monochrome hierarchy + quick preview)
//! - Page 1: 组件库 Controls (COMPLETE button styles, IconButtons, Toolbar groups,
//!           LIVE GPU `smin` `GlassEffectContainer` liquid fusion lab, GlassToggle/Slider/Picker!)
//! - Page 2: 光学材质 Optics (Regular/Clear/Overlay/Prominent studies, high-contrast auto-contrast,
//!           pure vertical top/bottom highlight, 5-level top blur pyramid)
//! - Page 3: 三端映射 Mapping (1:1 SwiftUI 27 ↔ Android ↔ Windows table + live JSON contract!)

use glass_core::{ColorF, LiquidGlass, Rect, ACCENT_PRESETS};
use glass_ui::{
    draw_icon, draw_input_label, draw_text, fill_rect, fill_rrect, scale_about_center,
    stroke_rrect, CommandEntry, ContextMenuItem, DockedSidebar, GlassAlert, GlassBadge,
    GlassButton, GlassButtonStyle, GlassCard, GlassColorPicker, GlassCommandPalette, GlassContext,
    GlassContextMenu, GlassDisclosureGroup, GlassEffectContainer, GlassGauge, GlassIconButton,
    GlassPicker, GlassPopover, GlassProgressView, GlassScrollbar, GlassSearchField,
    GlassSectionHeader, GlassSecureField, GlassSegmentedPicker, GlassSheet, GlassSlider,
    GlassStepper, GlassTextField, GlassToast, GlassToggle, GlassToolbar, GlassTooltip,
    HistoryNavCapsule, Icon, SidebarNavItem, SidebarToggleCapsule, ToolbarItem, TrafficLights,
};
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows_numerics::Vector2;

use crate::app::{AppState, HitTarget, SidebarPage};

/// Renders one complete frame using `glass-ui` components over `glass-win`.
pub fn render_frame(engine: &GlassEngine, state: &mut AppState) {
    let is_dark = state.is_dark();
    let accent = state.theme.accent_color();
    let appears_active = state.theme.appears_active;

    let bg = state.theme.window_bg(is_dark);
    let glass_tint = state.theme.glass_tint(is_dark, None);
    let chrome_glass = LiquidGlass::regular()
        .with_blur(state.theme.glass_blur_dp)
        .with_tint(glass_tint)
        .with_lens(
            state.theme.outer_refraction_height_dp,
            state.theme.outer_refraction_amount_dp,
            false,
            0.0,
        );
    let bar_glass = LiquidGlass {
        dark_highlight_strength: state.theme.dark_highlight_strength,
        stroke_rotation_deg: 0.0,
        ..chrome_glass
    };
    let overlay_glass = LiquidGlass::overlay()
        .with_blur((state.theme.glass_blur_dp * 2.2).max(10.0).min(16.0))
        .with_tint(state.theme.glass_tint(is_dark, Some(if is_dark { 0.62 } else { 0.72 })));

    state.reset_page_hit_rects();

    // STAGE 1: Clear swapchain to opaque window background (no Acrylic hole).
    engine.clear_backbuffer([bg.r, bg.g, bg.b, 1.0]);

    // STAGE 2: Record solid clean monochrome content layer AND opaque macOS sidebar into `pool.page`
    // so floating glass capsules (including SidebarToggleCapsule) refract exact real pixels!
    engine.begin_d2d(Some(&engine.pool.page), Some(bg.to_array()));
    match state.active_tab {
        0 => render_overview_solid(engine, state, is_dark, accent),
        1 => render_controls_solid(engine, state, is_dark, accent),
        2 => render_optics_solid(engine, state, is_dark, accent),
        _ => render_mapping_solid(engine, state, is_dark, accent),
    }
    if state.split.show_sidebar && state.split.sidebar.w > 2.0 {
        let theme_snap = state.theme;
        let sb_ctx = make_ctx_stub(engine, &theme_snap, is_dark, accent);
        let nav_items: [SidebarNavItem; 4] = [
            SidebarNavItem { icon: Icon::Home, label: "概览", label_en: "Overview" },
            SidebarNavItem { icon: Icon::Grid, label: "组件库", label_en: "Controls" },
            SidebarNavItem { icon: Icon::Sparkle, label: "光学材质", label_en: "Optics" },
            SidebarNavItem { icon: Icon::Columns, label: "三端映射", label_en: "Mapping" },
        ];
        let hovered_idx = match state.hovered {
            HitTarget::SidebarItem(i) => Some(i),
            _ => None,
        };
        let pressed_idx = match state.pressed_target {
            HitTarget::SidebarItem(i) => Some(i),
            _ => None,
        };
        state.sidebar_max_scroll = DockedSidebar::draw(
            engine,
            &sb_ctx,
            state.split.sidebar,
            "GlassUI",
            &nav_items,
            &state.sidebar_rects,
            state.active_tab,
            hovered_idx,
            pressed_idx,
            state.press_scale.value,
            state.sidebar_pill_top.value,
            state.sidebar_pill_bot.value,
            state.sidebar_scroll_y,
        );
    }
    engine.end_d2d();

    // Blit complete opaque scene (sidebar + content) to backbuffer.
    engine.blit_to_backbuffer(&engine.pool.page, false);

    // STAGE 3: Build GPU blur passes from `pool.page`.
    let blur_px = state.theme.glass_blur_dp * engine.dpi_scale;
    engine.blur_pass(&engine.pool.page, &engine.pool.blur_a, &engine.pool.blur_b, blur_px, 1.12);
    if state.theme.top_blur_pyramid_enabled {
        engine.build_top_blur_pyramid();
    } else if state.menu_anim.value > 0.01 || state.palette_anim.value > 0.01 || state.toast_anim.value > 0.01 {
        engine.blur_pass(&engine.pool.page, &engine.pool.blur_a, &engine.pool.pyr_8, 10.0 * engine.dpi_scale, 1.06);
    }

    let theme_snap = state.theme;
    let ctx = GlassContext {
        theme: &theme_snap,
        is_dark,
        accent,
        appears_active,
        glass: bar_glass,
        overlay_glass,
        tint: glass_tint,
        backdrop: &engine.pool.blur_b,
        crisp_backdrop: &engine.pool.page,
        overlay_backdrop: &engine.pool.pyr_8,
    };

    // STAGE 4: Render REAL GPU Liquid Glass interactive controls inside the active page!
    match state.active_tab {
        0 => render_overview_glass(engine, &ctx, state),
        1 => render_controls_glass(engine, &ctx, state),
        2 => render_optics_glass(engine, &ctx, state),
        _ => {}
    }

    // STAGE 5: macOS 27 / SwiftUI 27 `.scrollEdgeEffectStyle(.soft)` top blur bar.
    // Carries its own delicate light/dark veil even at start, intensifies on scroll,
    // and reveals an ultra-faint bottom hairline only when scrolled away from origin.
    if state.theme.top_blur_pyramid_enabled {
        let scroll_t = (state.scroll_y / 24.0).clamp(0.0, 1.0);
        let bar_strength = 0.50 + 0.50 * scroll_t;
        let bar_tint = if is_dark {
            ColorF::rgba(0.08, 0.08, 0.095, 0.68 + 0.14 * scroll_t)
        } else {
            ColorF::rgba(0.975, 0.975, 0.985, 0.68 + 0.14 * scroll_t)
        };
        engine.draw_top_blur_pyramid_in_rect(state.split.content, 64.0, bar_strength, bar_tint);

        if state.scroll_y > 1.0 {
            let line_a = (if is_dark { 0.09 } else { 0.065 }) * scroll_t;
            let line_col = if is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, line_a)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, line_a)
            };
            engine.begin_d2d(None, None);
            fill_rect(engine, Rect::new(state.split.content.x, 52.0, state.split.content.w, 1.0), line_col);
            engine.end_d2d();
        }
    }

    // STAGE 5b: Sidebar top progressive Gaussian blur pyramid (`[32, 18, 8, 2, 0] dp`)
    // Deep top shelf covering the entire traffic-light & capsule zone, cascading smoothly down to 88 dp!
    if state.split.show_sidebar && state.split.sidebar.w > 2.0 && state.sidebar_scroll_y > 0.5 {
        let sb_strength = (state.sidebar_scroll_y / 22.0).clamp(0.0, 1.0);
        let sb_bg = state.theme.sidebar_bg(is_dark);
        engine.draw_sidebar_pyramid_in_rect(
            state.split.sidebar,
            88.0,
            sb_strength,
            sb_bg.with_alpha(0.84),
        );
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

    // STAGE 6: Docked Right Inspector Drawer (sidebar is already composited into `pool.page`).
    if state.split.show_inspector && state.split.inspector.w > 120.0 {
        render_docked_inspector(engine, &ctx, state);
    }

    // STAGE 8: Unified Top Header Capsule System (exact centerline `y = 26 dp`, exact macOS traffic lights!).
    // Copy the composited backbuffer (including the SwiftUI 27 ScrollEdge top blur bar & sidebar pyramid)
    // into `pool.combined`, and apply the macOS 27 gray-tinted capsule glass matching the real captures:
    // - Dark: neutral graphite `#4A494E @ 0.64` (reads cleanly as `#424142` over `#18–#25` chrome)
    // - Light: subtle cool gray `#DFDFE4 @ 0.34` (reads cleanly off `#FFFFFF` with `#EAEAEA` rim!)
    if let Some(bb) = engine.backbuffer_tex.as_ref() {
        unsafe { engine.d3d_ctx.CopyResource(&engine.pool.combined.texture, bb); }
    }
    let header_tint = if is_dark {
        ColorF::rgba(0x4E as f32 / 255.0, 0x4D as f32 / 255.0, 0x52 as f32 / 255.0, 0.64)
    } else {
        ColorF::rgba(0xE8 as f32 / 255.0, 0xE8 as f32 / 255.0, 0xEC as f32 / 255.0, 0.38)
    };
    let chrome_ctx = GlassContext {
        backdrop: &engine.pool.combined,
        crisp_backdrop: &engine.pool.combined,
        tint: header_tint,
        glass: ctx.glass.with_tint(header_tint),
        ..ctx
    };
    render_top_chrome(engine, &chrome_ctx, state);

    // STAGE 9: Q弹 Overlays (Picker menu / Popover / Tooltip / Toast / Context Menu / Command Palette / Sheet / Alert).
    if state.picker_anim.value > 0.01 && state.picker_trigger_rect.w > 1.0 {
        let options = ["标准 Regular (4dp)", "极清 Clear (2dp)", "弹层 Overlay (8dp)", "无玻璃 Identity"];
        let phov = match state.hovered {
            HitTarget::PickerOption(i) => Some(i),
            _ => None,
        };
        state.picker_menu_rect = GlassPicker::draw_menu(
            engine,
            &ctx,
            state.picker_trigger_rect,
            &options,
            state.picker_selected,
            phov,
            state.picker_anim.value,
        );
    }

    if state.popover_anim.value > 0.01 && state.trigger_popover_rect.w > 1.0 {
        GlassPopover::draw(
            engine,
            &ctx,
            state.trigger_popover_rect,
            248.0,
            96.0,
            "GlassPopover · 锚定气泡",
            "带三角指示箭头的液态玻璃气泡，采样下方应用内模糊层并保持纯上下高光。",
            state.popover_anim.value,
        );
    }

    // Delayed hover tooltip (`.help(_:)`) on key chrome controls
    if state.hover_timer > 0.45 && !state.show_command_palette && !state.show_sheet && !state.show_alert {
        let tip = match state.hovered {
            HitTarget::SidebarToggle => Some((state.sidebar_toggle_rect.center_x(), state.sidebar_toggle_rect.bottom() + 42.0, "折叠 / 展开侧边栏 (Ctrl+B)")),
            HitTarget::ToolbarSearch => Some((state.toolbar_rect.x + 19.0, state.toolbar_rect.bottom() + 42.0, "命令面板 (Ctrl+K)")),
            HitTarget::ToolbarInspector => Some((state.toolbar_rect.right() - 19.0, state.toolbar_rect.bottom() + 42.0, "显示 / 隐藏检视器 (Ctrl+I)")),
            HitTarget::TriggerPopover => Some((state.trigger_popover_rect.center_x(), state.trigger_popover_rect.y, "切换带箭头的锚定气泡")),
            _ => None,
        };
        if let Some((ax, ay, text)) = tip {
            let op = ((state.hover_timer - 0.45) / 0.18).clamp(0.0, 1.0);
            GlassTooltip::draw(engine, &ctx, ax, ay, text, op);
        }
    }

    GlassToast::draw(engine, &ctx, state.toast_rect, state.toast_action_rect, state.toast_message, "知道了", state.toast_anim.value);

    let menu_items: [ContextMenuItem; 5] = [
        ContextMenuItem { icon: Icon::Copy, label: "复制主题 JSON", shortcut: "Ctrl+C", destructive: false, divider_before: false },
        ContextMenuItem { icon: Icon::Palette, label: "切换强调色", shortcut: "Ctrl+P", destructive: false, divider_before: false },
        ContextMenuItem { icon: Icon::Sliders, label: "折叠检视器", shortcut: "Ctrl+I", destructive: false, divider_before: false },
        ContextMenuItem { icon: Icon::Columns, label: "折叠侧边栏", shortcut: "Ctrl+B", destructive: false, divider_before: true },
        ContextMenuItem { icon: Icon::Trash, label: "重置默认参数", shortcut: "Del", destructive: true, divider_before: false },
    ];
    let menu_hover = match state.hovered { HitTarget::ContextMenuItem(i) => Some(i), _ => None };
    GlassContextMenu::draw(engine, &ctx, state.menu_rect, &menu_items, menu_hover, state.menu_anim.value);

    let cmd_entries: [CommandEntry; 5] = [
        CommandEntry { icon: Icon::Sparkle, label: "切换浅色 / 深色模式", hint: "Theme" },
        CommandEntry { icon: Icon::Palette, label: "循环切换强调色预设", hint: "Accent" },
        CommandEntry { icon: Icon::Grid, label: "前往组件库 (Controls)", hint: "Page 2" },
        CommandEntry { icon: Icon::Sliders, label: "显示 / 隐藏右侧检视器", hint: "Ctrl+I" },
        CommandEntry { icon: Icon::Columns, label: "折叠 / 展开左侧边栏", hint: "Ctrl+B" },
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

    engine.present(true);
}

fn content_metrics(state: &AppState) -> (f32, f32) {
    let pad = 32.0;
    (state.split.content.x + pad, (state.split.content.w - pad * 2.0).max(320.0))
}

fn make_ctx_stub<'a>(engine: &'a GlassEngine, theme: &'a glass_core::ThemeConfig, is_dark: bool, accent: ColorF) -> GlassContext<'a> {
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
fn render_overview_solid(engine: &GlassEngine, state: &mut AppState, is_dark: bool, accent: ColorF) {
    let theme_snap = state.theme;
    let ctx = make_ctx_stub(engine, &theme_snap, is_dark, accent);
    let (col_l, col_w) = content_metrics(state);
    let mut y = 68.0 - state.scroll_y;
    let txt_pri = ctx.txt_primary();
    let txt_sec = ctx.txt_secondary();

    // Hero card
    let hero = Rect::new(col_l, y, col_w, 180.0);
    GlassCard::draw(engine, &ctx, hero, 18.0);
    GlassBadge::draw(engine, &ctx, Rect::new(hero.x + 26.0, hero.y + 22.0, 178.0, 24.0), "原生 D3D11 · 纯上下高光", accent, true);
    draw_text(engine, "Liquid Glass · 桌面规范", Rect::new(hero.x + 26.0, hero.y + 54.0, hero.w - 134.0, 36.0), 22.5, DWRITE_FONT_WEIGHT_BOLD, txt_pri, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    draw_text(engine, "SwiftUI 27 干净黑白灰层级 · 实底 macOS 侧栏与像素级玻璃折射 · 统一 Rust 共享后端", Rect::new(hero.x + 26.0, hero.y + 92.0, hero.w - 134.0, 34.0), 12.0, DWRITE_FONT_WEIGHT_NORMAL, txt_sec, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
    state.primary_btn_rect = Rect::new(hero.x + 26.0, hero.y + 132.0, 114.0, 30.0);
    state.secondary_btn_rect = Rect::new(hero.x + 150.0, hero.y + 132.0, 122.0, 30.0);

    // Subtle monochrome lens ring graphic
    let ox = hero.right() - 68.0;
    let oy = hero.center_y();
    if let Ok(sb) = engine.brush(if is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.12) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.09) }) {
        unsafe {
            engine.d2d_dc.DrawEllipse(&D2D1_ELLIPSE { point: Vector2 { X: ox, Y: oy }, radiusX: 32.0, radiusY: 32.0 }, &sb, 1.0, None);
            engine.d2d_dc.DrawEllipse(&D2D1_ELLIPSE { point: Vector2 { X: ox, Y: oy }, radiusX: 18.0, radiusY: 18.0 }, &sb, 1.0, None);
        }
    }
    fill_rrect(engine, Rect::new(ox - 4.0, oy - 4.0, 8.0, 8.0), 4.0, accent);
    y += 196.0;

    // 3 Metric cards
    let mw = (col_w - 28.0) / 3.0;
    let metrics = [
        ("glass-ui 独立库", "独立组件 Crate", "按钮 / 工具栏 / 融合容器"),
        ("0° 纯上下高光", "SDF 解析法线", "左右垂直边缘零侧光"),
        ("实底 macOS 侧栏", "pool.page 合入", "侧栏上方胶囊精准折射"),
    ];
    for (i, (title, val, sub)) in metrics.iter().enumerate() {
        let mr = Rect::new(col_l + i as f32 * (mw + 14.0), y, mw, 96.0);
        GlassCard::draw(engine, &ctx, mr, 14.0);
        draw_text(engine, title, Rect::new(mr.x + 14.0, mr.y + 14.0, mr.w - 28.0, 18.0), 10.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, accent, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, val, Rect::new(mr.x + 14.0, mr.y + 38.0, mr.w - 28.0, 24.0), 13.0, DWRITE_FONT_WEIGHT_BOLD, txt_pri, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, sub, Rect::new(mr.x + 14.0, mr.y + 66.0, mr.w - 28.0, 18.0), 10.0, DWRITE_FONT_WEIGHT_NORMAL, txt_sec, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    }
    y += 112.0;

    // Quick controls card
    let qcard = Rect::new(col_l, y, col_w, 168.0);
    GlassCard::draw(engine, &ctx, qcard, 16.0);
    GlassSectionHeader::draw(engine, &ctx, Rect::new(qcard.x + 22.0, qcard.y + 16.0, qcard.w - 160.0, 42.0), "玻璃化基础控件预览", Some("点击侧栏「组件库」查看完整按钮与融合实验台"));
    GlassBadge::draw(engine, &ctx, Rect::new(qcard.right() - 134.0, qcard.y + 18.0, 52.0, 22.0), "已同步", ColorF::from_hex(0x22C55E), false);
    GlassBadge::draw(engine, &ctx, Rect::new(qcard.right() - 74.0, qcard.y + 18.0, 52.0, 22.0), "v0.2", ColorF::from_hex(0xF59E0B), false);

    state.seg_track_rect = Rect::new(qcard.x + 22.0, qcard.y + 72.0, 324.0_f32.min(qcard.w - 44.0), 34.0);
    let sw_labels = ["强调色豁免", "G2 连续圆角", "失焦保色相"];
    let sw_w = (qcard.w - 44.0) / 3.0;
    for (i, label) in sw_labels.iter().enumerate() {
        let sx = qcard.x + 22.0 + i as f32 * sw_w;
        let sy_row = qcard.y + 120.0;
        state.switch_rects[i] = Rect::new(sx, sy_row, sw_w - 8.0, 32.0);
        draw_text(engine, label, Rect::new(sx + 48.0, sy_row, sw_w - 56.0, 32.0), 12.0, DWRITE_FONT_WEIGHT_MEDIUM, txt_pri, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    }
    y += 184.0;

    // Footer tip card
    let foot = Rect::new(col_l, y, col_w, 56.0);
    GlassCard::draw(engine, &ctx, foot, 14.0);
    draw_text(engine, "点击左侧导航「组件库」→ 体验 GPU smin 液态玻璃融合容器", Rect::new(foot.x + 20.0, foot.y, foot.w - 40.0, foot.h), 11.5, DWRITE_FONT_WEIGHT_MEDIUM, txt_sec, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    y += 88.0;

    state.max_scroll = (y + state.scroll_y - state.win_h_dp + 24.0).max(80.0);
}

fn render_overview_glass(engine: &GlassEngine, ctx: &GlassContext, state: &mut AppState) {
    let p_s = if matches!(state.pressed_target, HitTarget::PrimaryAction) { state.press_scale.value } else { 1.0 };
    let s_s = if matches!(state.pressed_target, HitTarget::SecondaryAction) { state.press_scale.value } else { 1.0 };
    GlassButton::draw(engine, ctx, state.primary_btn_rect, "进入组件库", Some(Icon::Grid), GlassButtonStyle::Prominent, p_s, matches!(state.hovered, HitTarget::PrimaryAction));
    GlassButton::draw(engine, ctx, state.secondary_btn_rect, "命令面板 ⌘K", Some(Icon::Search), GlassButtonStyle::Glass, s_s, matches!(state.hovered, HitTarget::SecondaryAction));

    let seg_labels = ["标准 Regular", "极清 Clear", "弹层 Overlay"];
    GlassSegmentedPicker::draw(engine, ctx, state.seg_track_rect, &seg_labels, state.segmented_idx, state.seg_thumb_x.value, &mut state.segmented_rects);

    for i in 0..3 {
        GlassToggle::draw(engine, ctx, state.switch_rects[i].x, state.switch_rects[i].y + 5.0, state.demo_switch_anim[i].value, state.demo_switch_press_anim[i].value);
    }
}

// =============================================================================
// PAGE 1 — 组件库 Controls (STAR PAGE: Full SwiftUI 27 Glass Controls Suite!)
// =============================================================================
fn render_controls_solid(engine: &GlassEngine, state: &mut AppState, is_dark: bool, accent: ColorF) {
    let theme_snap = state.theme;
    let ctx = make_ctx_stub(engine, &theme_snap, is_dark, accent);
    let (col_l, col_w) = content_metrics(state);
    let mut y = 68.0 - state.scroll_y;

    // 1. ButtonStyle Matrix Card (responsive width fits symmetrically inside ANY column width!)
    let bcard = Rect::new(col_l, y, col_w, 134.0);
    GlassCard::draw(engine, &ctx, bcard, 16.0);
    GlassSectionHeader::draw(engine, &ctx, Rect::new(bcard.x + 22.0, bcard.y + 16.0, bcard.w - 44.0, 42.0), "按钮样式 · ButtonStyle", Some(".glass / .glassProminent / .bordered / .destructive（纯上下高光）"));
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
    GlassSectionHeader::draw(engine, &ctx, Rect::new(fcard.x + 22.0, fcard.y + 16.0, fcard.w - 150.0, 42.0), "液态融合容器 · GlassEffectContainer", Some("GPU smin 平滑并集 — 拖动下方滑块实时融合/分离"));
    state.fusion_toggle_rect = Rect::new(fcard.right() - 122.0, fcard.y + 18.0, 100.0, 30.0);

    // Subtle neutral stripe stage behind the fused glass buttons so refraction is super legible!
    let stage = Rect::new(fcard.x + 22.0, fcard.y + 70.0, fcard.w - 44.0, 86.0);
    fill_rrect(engine, stage, 12.0, if is_dark { ColorF::from_hex(0x131417) } else { ColorF::from_hex(0xF0F1F5) });
    let stripe_count = 14;
    let sw_step = stage.w / stripe_count as f32;
    for i in 0..stripe_count {
        if i % 2 == 0 {
            let sr = Rect::new(stage.x + i as f32 * sw_step + 6.0, stage.y + 8.0, sw_step * 0.48, stage.h - 16.0);
            fill_rrect(engine, sr, 4.0, if is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.06) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.055) });
        }
    }
    // Single refined accent band right behind center button to show crisp optical bending!
    fill_rrect(engine, Rect::new(stage.center_x() - 18.0, stage.y + 8.0, 36.0, stage.h - 16.0), 8.0, accent.with_alpha(if is_dark { 0.34 } else { 0.22 }));

    // Compute animated button positions based on `fusion_anim`!
    let t = state.fusion_anim.value.clamp(0.0, 1.0);
    let btn_d = 46.0;
    let gap_sep = 22.0; // separated clean circles
    let gap_fused = 4.0; // close enough for thick molten liquid glass necks!
    let gap = gap_sep + (gap_fused - gap_sep) * t;
    let total_w = btn_d * 4.0 + gap * 3.0;
    let start_x = stage.center_x() - total_w * 0.5;
    for i in 0..4 {
        state.fusion_item_rects[i] = Rect::new(start_x + i as f32 * (btn_d + gap), stage.center_y() - btn_d * 0.5, btn_d, btn_d);
    }

    state.fusion_slider_rect = Rect::new(fcard.x + 22.0, fcard.y + 178.0, fcard.w - 44.0, 22.0);
    y += 228.0;

    // 3. GlassIconButton & Grouped GlassToolbar (over half-light / half-dark auto-contrast strip!)
    let tcard = Rect::new(col_l, y, col_w, 168.0);
    GlassCard::draw(engine, &ctx, tcard, 16.0);
    GlassSectionHeader::draw(engine, &ctx, Rect::new(tcard.x + 22.0, tcard.y + 16.0, tcard.w - 44.0, 42.0), "图标按钮与分组工具栏 · GlassToolbar", Some("放置于黑白对比底带上 — 未选中图标自动反色，选中项保持应用强调色"));

    let tstage = Rect::new(tcard.x + 22.0, tcard.y + 70.0, tcard.w - 44.0, 76.0);
    let half_w = tstage.w * 0.5;
    fill_rrect(engine, Rect::new(tstage.x, tstage.y, half_w + 10.0, tstage.h), 12.0, if is_dark { ColorF::from_hex(0xFFFFFF) } else { ColorF::from_hex(0xF6F6F9) });
    fill_rrect(engine, Rect::new(tstage.x + half_w, tstage.y, half_w, tstage.h), 12.0, ColorF::from_hex(0x16171B));

    // Left half: 4 circular icon buttons (centered inside light half)
    let ib_d = 38.0;
    let ib_gap = 8.0;
    let ib_total = ib_d * 4.0 + ib_gap * 3.0;
    let ib_x0 = tstage.x + (half_w - ib_total).max(16.0) * 0.5;
    for i in 0..4 {
        state.showcase_icon_rects[i] = Rect::new(ib_x0 + i as f32 * (ib_d + ib_gap), tstage.center_y() - ib_d * 0.5, ib_d, ib_d);
    }
    // Right half: Grouped GlassToolbar capsule (centered inside dark half, zero overlap!)
    let tb_w = 168.0_f32.min((half_w - 20.0).max(120.0));
    state.showcase_toolbar_rect = Rect::new(tstage.x + half_w + (half_w - tb_w) * 0.5, tstage.center_y() - 20.0, tb_w, 40.0);
    y += 184.0;

    // 4. Glass Controls (Toggle + Glass Lens Slider + Segmented Picker)
    let ccard = Rect::new(col_l, y, col_w, 162.0);
    GlassCard::draw(engine, &ctx, ccard, 16.0);
    GlassSectionHeader::draw(engine, &ctx, Rect::new(ccard.x + 22.0, ccard.y + 16.0, ccard.w - 44.0, 42.0), "玻璃化调节控件 · Slider / Toggle / Picker", Some("滑块拖拽时圆点切换为折射放大透镜，开关拨片具备 Q 弹中程拉伸"));
    state.showcase_slider_rect = Rect::new(ccard.x + 22.0, ccard.y + 84.0, ccard.w - 44.0, 22.0);
    state.seg_track_rect = Rect::new(ccard.x + 22.0, ccard.y + 114.0, 310.0_f32.min(ccard.w - 44.0), 32.0);
    y += 178.0;

    // 5. Text Inputs & Win32 IMM32 Chinese IME
    let icard = Rect::new(col_l, y, col_w, 178.0);
    GlassCard::draw(engine, &ctx, icard, 16.0);
    GlassSectionHeader::draw(engine, &ctx, Rect::new(icard.x + 22.0, icard.y + 16.0, icard.w - 44.0, 42.0), "文本输入与中文 IME · TextField / Search / Secure", Some("支持光标、选区、Ctrl+C/X/V/A 剪贴板及 Win32 IMM32 候选窗精确定位"));
    let iw = ((icard.w - 44.0 - 12.0) * 0.5).max(120.0);
    state.text_field_rects[0] = Rect::new(icard.x + 22.0, icard.y + 84.0, iw, 34.0);
    state.text_field_rects[1] = Rect::new(icard.x + 22.0 + iw + 12.0, icard.y + 84.0, iw, 34.0);
    state.text_field_rects[2] = Rect::new(icard.x + 22.0, icard.y + 132.0, iw, 34.0);
    y += 194.0;

    // 6. Selectors, Stepper, Color Picker, Progress & Gauge
    let scard = Rect::new(col_l, y, col_w, 224.0);
    GlassCard::draw(engine, &ctx, scard, 16.0);
    GlassSectionHeader::draw(engine, &ctx, Rect::new(scard.x + 22.0, scard.y + 16.0, scard.w - 44.0, 42.0), "选择器与指示器 · Stepper / Picker / Color / Progress / Gauge", Some("下拉菜单、步进器、8 预设色盘及线性/环形/仪表进度反馈"));
    state.picker_trigger_rect = Rect::new(scard.x + 22.0, scard.y + 70.0, 178.0, 32.0);
    y += 240.0;

    // 7. Overlays & DisclosureGroup
    let ocard = Rect::new(col_l, y, col_w, 196.0 + state.disclosure_anim.value.clamp(0.0, 1.0) * 54.0);
    GlassCard::draw(engine, &ctx, ocard, 16.0);
    GlassSectionHeader::draw(engine, &ctx, Rect::new(ocard.x + 22.0, ocard.y + 16.0, ocard.w - 44.0, 42.0), "弹层与折叠容器 · Popover / Sheet / Alert / Disclosure", Some("点击下方按钮预览对应液态玻璃弹层，悬停按钮可触发延时 Tooltip"));
    let obw = ((ocard.w - 44.0 - 20.0) / 3.0).max(96.0);
    state.trigger_popover_rect = Rect::new(ocard.x + 22.0, ocard.y + 68.0, obw, 34.0);
    state.trigger_sheet_rect = Rect::new(ocard.x + 22.0 + obw + 10.0, ocard.y + 68.0, obw, 34.0);
    state.trigger_alert_rect = Rect::new(ocard.x + 22.0 + (obw + 10.0) * 2.0, ocard.y + 68.0, obw, 34.0);
    y += ocard.h + 36.0;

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
        let ps = if state.pressed_target == target { state.press_scale.value } else { 1.0 };
        GlassButton::draw(engine, ctx, state.showcase_btn_rects[i], label, *icon, *style, ps, state.hovered == target);
    }

    // 2. GlassEffectContainer LIVE Metaball Liquid Fusion!
    let f_label = if state.fusion_merged { "拆分按钮" } else { "融合液态" };
    let ft_ps = if state.pressed_target == HitTarget::FusionToggle { state.press_scale.value } else { 1.0 };
    GlassButton::draw(engine, ctx, state.fusion_toggle_rect, f_label, None, GlassButtonStyle::Glass, ft_ps, state.hovered == HitTarget::FusionToggle);

    let t = state.fusion_anim.value.clamp(0.0, 1.0);
    let smooth_k = t * 24.0;
    let shapes: [(Rect, f32); 4] = [
        (state.fusion_item_rects[0], state.fusion_item_rects[0].h * 0.5),
        (state.fusion_item_rects[1], state.fusion_item_rects[1].h * 0.5),
        (state.fusion_item_rects[2], state.fusion_item_rects[2].h * 0.5),
        (state.fusion_item_rects[3], state.fusion_item_rects[3].h * 0.5),
    ];
    let f_icons = [Icon::Heart, Icon::Bookmark, Icon::Star, Icon::Share];
    GlassEffectContainer::draw_fused_icons(engine, ctx, &shapes, &f_icons, Some(state.fusion_active_idx), smooth_k, true);

    let f_val_txt = format!("k = {:.1} dp", smooth_k);
    GlassSlider::draw(engine, ctx, state.fusion_slider_rect, Some(("融合平滑半径 (smin k)", &f_val_txt)), state.fusion_strength, state.fusion_slider_grab.value);

    // 3. GlassIconButtons + Grouped GlassToolbar
    let ib_icons = [Icon::Play, Icon::Heart, Icon::Bookmark, Icon::More];
    for (i, ic) in ib_icons.iter().enumerate() {
        let target = HitTarget::ShowcaseIconBtn(i);
        let ps = if state.pressed_target == target { state.press_scale.value } else { 1.0 };
        let is_prom = state.showcase_active_icon == i;
        GlassIconButton::draw(engine, ctx, state.showcase_icon_rects[i], *ic, None, is_prom, ps, state.hovered == target, true);
    }

    let tb_items: [ToolbarItem; 4] = [
        ToolbarItem { icon: Icon::Folder, active: state.showcase_toolbar_active == 0, press_scale: if state.pressed_target == HitTarget::ShowcaseToolbarItem(0) { state.press_scale.value } else { 1.0 } },
        ToolbarItem { icon: Icon::Link, active: state.showcase_toolbar_active == 1, press_scale: if state.pressed_target == HitTarget::ShowcaseToolbarItem(1) { state.press_scale.value } else { 1.0 } },
        ToolbarItem { icon: Icon::Sparkle, active: state.showcase_toolbar_active == 2, press_scale: if state.pressed_target == HitTarget::ShowcaseToolbarItem(2) { state.press_scale.value } else { 1.0 } },
        ToolbarItem { icon: Icon::Refresh, active: state.showcase_toolbar_active == 3, press_scale: if state.pressed_target == HitTarget::ShowcaseToolbarItem(3) { state.press_scale.value } else { 1.0 } },
    ];
    GlassToolbar::draw(engine, ctx, state.showcase_toolbar_rect, &tb_items, true);

    // 4. Glass Lens Slider (solid white at rest -> expands into refracting Liquid Glass droplet on press!) + Segmented Picker
    let sv_txt = format!("{:.0}%", state.showcase_slider_val * 100.0);
    GlassSlider::draw(engine, ctx, state.showcase_slider_rect, Some(("拇指滑块（按住拖拽后扩大并玻璃化折射）", &sv_txt)), state.showcase_slider_val, state.showcase_slider_grab.value);

    let seg_labels = ["标准 Regular", "极清 Clear", "弹层 Overlay"];
    GlassSegmentedPicker::draw(engine, ctx, state.seg_track_rect, &seg_labels, state.segmented_idx, state.seg_thumb_x.value, &mut state.segmented_rects);

    // 5. Text Inputs & Win32 IMM32 IME
    let (r0, r1, r2) = (state.text_field_rects[0], state.text_field_rects[1], state.text_field_rects[2]);
    draw_input_label(engine, ctx, Rect::new(r0.x, r0.y - 17.0, r0.w, 14.0), "标准输入框 GlassTextField");
    draw_input_label(engine, ctx, Rect::new(r1.x, r1.y - 17.0, r1.w, 14.0), "胶囊搜索框 GlassSearchField");
    GlassTextField::draw(engine, ctx, r0, &mut state.text_inputs[0], "输入文字（支持中文 IME）…", state.focused_input == Some(0), state.hovered == HitTarget::TextField(0));
    state.search_clear_rect = GlassSearchField::draw(engine, ctx, r1, &mut state.text_inputs[1], "搜索组件或关键词…", state.focused_input == Some(1));
    state.secure_eye_rect = GlassSecureField::draw(engine, ctx, r2, &mut state.text_inputs[2], "输入密码…", state.focused_input == Some(2), state.hovered == HitTarget::TextField(2));
    draw_input_label(engine, ctx, Rect::new(r2.right() + 14.0, r2.y, r2.w, r2.h), "点击右侧眼睛图标切换明文/密文");

    // 6. Stepper / Picker / ColorPicker / ProgressView / Gauge
    let (col_l, col_w) = content_metrics(state);
    let stepper_r = Rect::new(col_l + 22.0 + 196.0, state.picker_trigger_rect.y, (col_w - 44.0 - 196.0).min(210.0), 32.0);
    let step_txt = format!("层级数: {}", state.stepper_value);
    let step_side = if state.pressed_target == HitTarget::StepperMinus {
        Some(0)
    } else if state.pressed_target == HitTarget::StepperPlus {
        Some(1)
    } else {
        None
    };
    let (mr, pr) = GlassStepper::draw(engine, ctx, stepper_r, &step_txt, state.stepper_value > 1, state.stepper_value < 12, step_side, state.press_scale.value);
    state.stepper_minus_rect = mr;
    state.stepper_plus_rect = pr;

    let picker_opts = ["标准 Regular", "极清 Clear", "弹层 Overlay", "无玻璃 Identity"];
    GlassPicker::draw_trigger(
        engine,
        ctx,
        state.picker_trigger_rect,
        picker_opts[state.picker_selected.min(3)],
        state.picker_open,
        state.hovered == HitTarget::PickerTrigger,
    );

    let cp_rect = Rect::new(col_l + 22.0, state.picker_trigger_rect.bottom() + 20.0, (col_w - 150.0).max(296.0), 28.0);
    state.color_picker_rects = GlassColorPicker::draw(engine, ctx, cp_rect, state.selected_accent_idx, None);

    let prog_y = cp_rect.bottom() + 30.0;
    let prog_w = (col_w - 236.0).max(160.0);
    let det_txt = format!("{:.0}%", state.showcase_slider_val * 100.0);
    GlassProgressView::draw_linear(engine, ctx, Rect::new(col_l + 22.0, prog_y, prog_w, 12.0), Some(state.showcase_slider_val), state.progress_phase, Some(("同步进度", &det_txt)));
    GlassProgressView::draw_linear(engine, ctx, Rect::new(col_l + 22.0, prog_y + 22.0, prog_w, 12.0), None, state.progress_phase, None);

    // Indeterminate ring sits cleanly between the progress bars and the gauge — zero overlap!
    let gauge_cx = col_l + col_w - 64.0;
    let gauge_cy = cp_rect.bottom() + 28.0;
    GlassProgressView::draw_ring(engine, ctx, gauge_cx - 88.0, gauge_cy + 2.0, 15.0, 3.0, None, state.progress_phase);
    GlassGauge::draw(engine, ctx, gauge_cx, gauge_cy, 38.0, state.showcase_slider_val, &det_txt, "光学折射");

    // 7. Overlays triggers & DisclosureGroup
    let p_ps = if state.pressed_target == HitTarget::TriggerPopover { state.press_scale.value } else { 1.0 };
    let s_ps = if state.pressed_target == HitTarget::TriggerSheet { state.press_scale.value } else { 1.0 };
    let a_ps = if state.pressed_target == HitTarget::TriggerAlert { state.press_scale.value } else { 1.0 };
    GlassButton::draw(engine, ctx, state.trigger_popover_rect, "锚定气泡 Popover", Some(Icon::Info), GlassButtonStyle::Glass, p_ps, state.hovered == HitTarget::TriggerPopover);
    GlassButton::draw(engine, ctx, state.trigger_sheet_rect, "模态弹层 Sheet", Some(Icon::Columns), GlassButtonStyle::Prominent, s_ps, state.hovered == HitTarget::TriggerSheet);
    GlassButton::draw(engine, ctx, state.trigger_alert_rect, "警告弹窗 Alert", Some(Icon::Warning), GlassButtonStyle::Destructive, a_ps, state.hovered == HitTarget::TriggerAlert);

    let disc_y = state.trigger_popover_rect.bottom() + 18.0;
    let (dh, _) = GlassDisclosureGroup::draw(
        engine,
        ctx,
        col_l + 22.0,
        disc_y,
        col_w - 44.0,
        "GlassDisclosureGroup · 可折叠参数说明",
        if state.disclosure_open { "点击收起" } else { "点击展开" },
        "所有 SwiftUI 27 基础控件已统一封装至 glass-ui crate，共享 pure-vertical 0° SDF 法线高光与 9 点 GPU 自动反色管线，无需 WebView2 或 Skia。",
        state.disclosure_anim.value,
    );
    state.disclosure_header_rect = dh;
}

// =============================================================================
// PAGE 2 — 光学材质 Optics
// =============================================================================
fn render_optics_solid(engine: &GlassEngine, state: &mut AppState, is_dark: bool, accent: ColorF) {
    let theme_snap = state.theme;
    let ctx = make_ctx_stub(engine, &theme_snap, is_dark, accent);
    let (col_l, col_w) = content_metrics(state);
    let mut y = 68.0 - state.scroll_y;

    let stage_card = Rect::new(col_l, y, col_w, 254.0);
    GlassCard::draw(engine, &ctx, stage_card, 16.0);
    GlassSectionHeader::draw(engine, &ctx, Rect::new(stage_card.x + 22.0, stage_card.y + 16.0, stage_card.w - 44.0, 42.0), "四档光学玻璃材质对比", Some("纯黑白几何纹理背景 + 强调色标线 — 清晰检验边缘折射、清晰度与纯上下高光"));

    let pattern = Rect::new(stage_card.x + 22.0, stage_card.y + 68.0, stage_card.w - 44.0, 164.0);
    fill_rrect(engine, pattern, 12.0, if is_dark { ColorF::from_hex(0x0D0E11) } else { ColorF::from_hex(0xF3F4F6) });
    for i in 0..22 {
        let px = pattern.x + i as f32 * (pattern.w / 22.0) + 4.0;
        let col = if i == 10 || i == 11 {
            accent.with_alpha(0.36)
        } else if i % 2 == 0 {
            if is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.08) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.075) }
        } else {
            ColorF::TRANSPARENT
        };
        if col.a > 0.001 {
            fill_rrect(engine, Rect::new(px, pattern.y + 10.0, 10.0, pattern.h - 20.0), 5.0, col);
        }
    }
    y += 270.0;

    // High-contrast monochrome cards
    let half_w = (col_w - 14.0) * 0.5;
    let lcard = Rect::new(col_l, y, half_w, 126.0);
    let dcard = Rect::new(col_l + half_w + 14.0, y, half_w, 126.0);
    fill_rrect(engine, lcard, 16.0, ColorF::WHITE);
    stroke_rrect(engine, lcard, 16.0, ctx.card_border(), 1.0);
    draw_text(engine, "亮白实体表面", Rect::new(lcard.x + 20.0, lcard.y + 18.0, lcard.w - 40.0, 24.0), 14.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, ColorF::from_hex(0x111114), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    draw_text(engine, "向上滚动穿过顶部玻璃栏，\n图标自动保持高对比近黑。", Rect::new(lcard.x + 20.0, lcard.y + 48.0, lcard.w - 40.0, 44.0), 11.5, DWRITE_FONT_WEIGHT_NORMAL, ColorF::rgba(0.11, 0.11, 0.14, 0.62), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
    draw_text(engine, "#FFFFFF · Light Surface", Rect::new(lcard.x + 20.0, lcard.bottom() - 28.0, lcard.w - 40.0, 18.0), 10.5, DWRITE_FONT_WEIGHT_MEDIUM, ColorF::rgba(0.11, 0.11, 0.14, 0.42), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);

    fill_rrect(engine, dcard, 16.0, ColorF::from_hex(0x18191D));
    stroke_rrect(engine, dcard, 16.0, ColorF::rgba(1.0, 1.0, 1.0, 0.08), 1.0);
    draw_text(engine, "深黑实体表面", Rect::new(dcard.x + 20.0, dcard.y + 18.0, dcard.w - 40.0, 24.0), 14.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, ColorF::WHITE, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    draw_text(engine, "即使浅色主题下滚动至此，\n非强调色图标也独立翻白。", Rect::new(dcard.x + 20.0, dcard.y + 48.0, dcard.w - 40.0, 44.0), 11.5, DWRITE_FONT_WEIGHT_NORMAL, ColorF::rgba(1.0, 1.0, 1.0, 0.68), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
    draw_text(engine, "#18191D · Dark Surface", Rect::new(dcard.x + 20.0, dcard.bottom() - 28.0, dcard.w - 40.0, 18.0), 10.5, DWRITE_FONT_WEIGHT_MEDIUM, ColorF::rgba(1.0, 1.0, 1.0, 0.45), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    y += 144.0;

    let pyr_card = Rect::new(col_l, y, col_w, 108.0);
    GlassCard::draw(engine, &ctx, pyr_card, 16.0);
    GlassSectionHeader::draw(engine, &ctx, Rect::new(pyr_card.x + 22.0, pyr_card.y + 16.0, pyr_card.w - 44.0, 42.0), "顶部 5 级渐进模糊金字塔（[32, 18, 8, 2, 0] dp）", Some("仅应用于顶部滚动边缘；底部渐变模糊保持关闭，符合糅合版规范"));
    let lvl_w = (pyr_card.w - 44.0 - 32.0) / 5.0;
    for (i, label) in ["L0 · 32dp", "L1 · 18dp", "L2 · 8dp", "L3 · 2dp", "L4 · 0dp"].iter().enumerate() {
        let lr = Rect::new(pyr_card.x + 22.0 + i as f32 * (lvl_w + 8.0), pyr_card.y + 66.0, lvl_w, 26.0);
        fill_rrect(engine, lr, 8.0, ctx.subtle_fill());
        draw_text(engine, label, lr, 10.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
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
    let sh = 120.0;
    let sy = pat_y + 22.0;

    let specs = [
        ("Regular", "4dp · 24%", LiquidGlass::regular().with_blur(4.0).with_tint(ctx.theme.glass_tint(ctx.is_dark, Some(0.24))), None),
        ("Clear", "2dp · 12%", LiquidGlass::clear(), None),
        ("Overlay", "8dp · 48%", LiquidGlass::overlay().with_tint(ctx.theme.glass_tint(ctx.is_dark, Some(0.48))), Some(&engine.pool.pyr_8)),
        ("Prominent", "强调色 84%", LiquidGlass::prominent(ctx.accent), None),
    ];
    for (i, (title, sub, glass, custom_bd)) in specs.iter().enumerate() {
        let r = Rect::new(pat_x + i as f32 * (sw + gap), sy, sw, sh);
        let bd = custom_bd.unwrap_or(ctx.backdrop);
        let tint_o = if i == 3 { Some(ctx.accent.with_alpha(0.84)) } else { None };
        engine.draw_glass_dp(bd, r, 18.0, glass, ctx.is_dark, ctx.appears_active, true, (0.0, 0.0), tint_o);
        engine.begin_d2d(None, None);
        let fg = if i == 3 { ColorF::WHITE } else { ctx.txt_primary() };
        let fgs = if i == 3 { ColorF::rgba(1.0, 1.0, 1.0, 0.85) } else { ctx.txt_secondary() };
        draw_text(engine, title, Rect::new(r.x, r.y + 38.0, r.w, 24.0), 14.0, DWRITE_FONT_WEIGHT_BOLD, fg, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, sub, Rect::new(r.x, r.y + 64.0, r.w, 18.0), 10.5, DWRITE_FONT_WEIGHT_MEDIUM, fgs, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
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
    draw_text(engine, "三端 1:1 映射矩阵 · SwiftUI 27 ↔ Android ↔ Windows", Rect::new(map_card.x + 22.0, map_card.y + 18.0, map_card.w - 44.0, 22.0), 14.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, txt_pri, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);

    let rows: [(&str, &str, &str, &str); 9] = [
        ("组件 / 能力", "macOS SwiftUI 27", "Android (miuix)", "Windows (glass-ui)"),
        ("融合容器", "GlassEffectContainer", "GlassContainer", "GPU smin 液态融合成形"),
        ("玻璃按钮", ".buttonStyle(.glass)", "GlassIconButton", "GlassButton::Glass"),
        ("主操作按钮", ".glassProminent", "GlassFAB", "GlassButton::Prominent"),
        ("工具栏", ".toolbar 胶囊组", "GlassToolbar", "GlassToolbar (自动反色)"),
        ("左侧栏", "NavigationSplitView", "NavigationRail", "实底侧栏 (#ECEEF2/#15161A)"),
        ("调节控件", "Toggle/Slider/Picker", "Miuix 玻璃控件", "玻璃拨片 / 透镜滑块"),
        ("高光方向", "纯上下边缘高光", "BLOOM 0°", "SDF 法线 |n.y| · 零侧光"),
        ("自动反色", "自适应液态前景", "AUTO_CONTRAST", "9点WCAG · 零CPU回读"),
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
            fill_rrect(engine, row_r, 8.0, if is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.025) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.022) });
        }
        let col_d = if is_hdr { txt_sec } else { accent };
        draw_text(engine, a, Rect::new(rx + 10.0, ry, c0 - 10.0, 32.0), 10.5, if is_hdr { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_MEDIUM }, if is_hdr { txt_sec } else { txt_pri }, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, b, Rect::new(rx + c0 + 2.0, ry, c1 - 6.0, 32.0), 10.0, DWRITE_FONT_WEIGHT_NORMAL, txt_sec, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, c, Rect::new(rx + c0 + c1 + 2.0, ry, c2 - 6.0, 32.0), 10.0, DWRITE_FONT_WEIGHT_NORMAL, txt_sec, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        draw_text(engine, d, Rect::new(rx + c0 + c1 + c2 + 2.0, ry, c3 - 8.0, 32.0), 10.0, if is_hdr { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_MEDIUM }, col_d, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        ry += 34.0;
    }
    y += 394.0;

    // Live JSON Contract Preview Card
    let jcard = Rect::new(col_l, y, col_w, 232.0);
    GlassCard::draw(engine, &ctx, jcard, 16.0);
    GlassSectionHeader::draw(engine, &ctx, Rect::new(jcard.x + 22.0, jcard.y + 16.0, jcard.w - 44.0, 42.0), "实时主题契约 JSON（glass-core 共享输出）", Some("在右侧检视器调节任何滑块或强调色，以下契约实时更新"));
    let code_box = Rect::new(jcard.x + 22.0, jcard.y + 66.0, jcard.w - 44.0, 146.0);
    fill_rrect(engine, code_box, 10.0, if is_dark { ColorF::from_hex(0x0F1013) } else { ColorF::from_hex(0xF5F6F8) });
    stroke_rrect(engine, code_box, 10.0, ctx.card_border(), 1.0);
    let json = state.theme.to_contract_json();
    draw_text(engine, &json, Rect::new(code_box.x + 14.0, code_box.y + 10.0, code_box.w - 28.0, code_box.h - 20.0), 11.0, DWRITE_FONT_WEIGHT_MEDIUM, txt_pri, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, true);
    y += 264.0;

    state.max_scroll = (y + state.scroll_y - state.win_h_dp + 24.0).max(80.0);
}

// =============================================================================
// Shared Inspector & Unified Top Header Bar
// =============================================================================
fn render_docked_inspector(engine: &GlassEngine, ctx: &GlassContext, state: &AppState) {
    let p = state.split.inspector;
    engine.begin_d2d(None, None);
    fill_rect(engine, p, state.theme.inspector_bg(ctx.is_dark));
    fill_rect(engine, Rect::new(p.x, 0.0, 1.0, p.h), ctx.separator());
    draw_text(engine, "检视器 Inspector", Rect::new(p.x + 18.0, 16.0, p.w - 36.0, 24.0), 13.5, DWRITE_FONT_WEIGHT_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    draw_text(engine, "应用内强调色 (禁用系统覆盖)", Rect::new(p.x + 18.0, 96.0, p.w - 36.0, 16.0), 10.5, DWRITE_FONT_WEIGHT_MEDIUM, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    engine.end_d2d();

    let slider_labels: [(HitTarget, &str, String); 5] = [
        (HitTarget::SliderSidebarVeil, "侧栏层次 Tone", format!("{:.0}%", state.theme.sidebar_veil_alpha * 100.0)),
        (HitTarget::SliderBlur, "玻璃模糊 Blur", format!("{:.1} dp", state.theme.glass_blur_dp)),
        (HitTarget::SliderTint, "玻璃底色 Tint", format!("{:.0}%", state.theme.glass_tint_alpha * 100.0)),
        (HitTarget::SliderRefraction, "边缘折射 Lens", format!("{:.1} dp", state.theme.outer_refraction_amount_dp)),
        (HitTarget::SliderDarkHighlight, "深色高光", format!("{:.0}%", state.theme.dark_highlight_strength * 100.0)),
    ];

    for (target, r) in &state.inspector_controls {
        match *target {
            HitTarget::ThemeLight | HitTarget::ThemeDark => {
                let is_light_btn = matches!(target, HitTarget::ThemeLight);
                let active = is_light_btn == !ctx.is_dark;
                engine.begin_d2d(None, None);
                fill_rrect(engine, *r, 8.0, if active { ctx.accent } else { ctx.subtle_fill() });
                draw_text(engine, if is_light_btn { "浅色 Light" } else { "深色 Dark" }, *r, 11.5, if active { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_MEDIUM }, if active { ColorF::WHITE } else { ctx.txt_primary() }, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
                engine.end_d2d();
            }
            HitTarget::AccentSwatch(i) => {
                let sw_color = ColorF::from_hex(ACCENT_PRESETS[i].hex);
                let selected = state.selected_accent_idx == i;
                let r_draw = if matches!(state.pressed_target, HitTarget::AccentSwatch(idx) if idx == i) { scale_about_center(*r, state.press_scale.value) } else { *r };
                engine.begin_d2d(None, None);
                fill_rrect(engine, r_draw, 12.0, sw_color);
                if selected {
                    stroke_rrect(engine, Rect::new(r_draw.x - 2.5, r_draw.y - 2.5, r_draw.w + 5.0, r_draw.h + 5.0), 14.5, ctx.txt_primary(), 1.8);
                    if let Ok(wb) = engine.brush(ColorF::WHITE) {
                        draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Check, r_draw.center_x(), r_draw.center_y(), 12.0, 2.2, &wb);
                    }
                } else if i == 0 {
                    draw_text(engine, "D", r_draw, 10.0, DWRITE_FONT_WEIGHT_BOLD, ColorF::WHITE, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
                }
                engine.end_d2d();
            }
            HitTarget::SliderSidebarVeil | HitTarget::SliderBlur | HitTarget::SliderTint | HitTarget::SliderRefraction | HitTarget::SliderDarkHighlight => {
                let si = AppState::slider_index(*target).unwrap_or(0);
                let lbl = slider_labels.iter().find(|(t, _, _)| t == target).map(|(_, l, v)| (*l, v.as_str()));
                GlassSlider::draw(engine, ctx, *r, lbl, state.slider_value(*target), state.slider_grab_anim[si].value);
            }
            HitTarget::ToggleAutoContrast | HitTarget::ToggleTopPyramid | HitTarget::ToggleAppearsActive => {
                let (lbl, ti) = match *target {
                    HitTarget::ToggleAutoContrast => ("自动反色 Auto Contrast", 0),
                    HitTarget::ToggleTopPyramid => ("顶部模糊栏 ScrollEdge", 1),
                    _ => ("窗口激活态 AppearsActive", 2),
                };
                engine.begin_d2d(None, None);
                draw_text(engine, lbl, Rect::new(r.x, r.y, r.w - 46.0, r.h), 11.5, DWRITE_FONT_WEIGHT_MEDIUM, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
                engine.end_d2d();
                GlassToggle::draw(engine, ctx, r.right() - 40.0, r.center_y() - 11.0, state.inspector_toggle_anim[ti].value, state.toggle_press_anim[ti].value);
            }
            HitTarget::ResetDefaults => {
                let r_draw = if matches!(state.pressed_target, HitTarget::ResetDefaults) { scale_about_center(*r, state.press_scale.value) } else { *r };
                engine.begin_d2d(None, None);
                fill_rrect(engine, r_draw, 10.0, ctx.subtle_fill());
                draw_text(engine, "恢复默认参数 (Reset)", r_draw, 11.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
                engine.end_d2d();
            }
            _ => {}
        }
    }
}

fn render_top_chrome(engine: &GlassEngine, ctx: &GlassContext, state: &AppState) {
    let title_rect = Rect::new(state.header_title_x, 12.0, 260.0, 28.0);
    if ctx.theme.auto_contrast_foreground {
        engine.begin_d2d(Some(&engine.pool.mask), Some([0.0, 0.0, 0.0, 0.0]));
        draw_text(engine, SidebarPage::ALL[state.active_tab].label(), title_rect, 17.0, DWRITE_FONT_WEIGHT_BOLD, ColorF::WHITE, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        engine.end_d2d();
        engine.composite_auto_contrast_dp(ctx.crisp_backdrop, title_rect, ctx.tint, ctx.is_dark, 0.94, false);
    } else {
        engine.begin_d2d(None, None);
        draw_text(engine, SidebarPage::ALL[state.active_tab].label(), title_rect, 17.0, DWRITE_FONT_WEIGHT_BOLD, ctx.txt_primary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
        engine.end_d2d();
    }

    let tog_ps = if state.pressed_target == HitTarget::SidebarToggle { state.press_scale.value } else { 1.0 };
    SidebarToggleCapsule::draw(engine, ctx, state.sidebar_toggle_rect, state.sidebar_open, tog_ps);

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
        state.press_scale.value,
    );

    let top_items: [ToolbarItem; 3] = [
        ToolbarItem { icon: Icon::Search, active: false, press_scale: if state.pressed_target == HitTarget::ToolbarSearch { state.press_scale.value } else { 1.0 } },
        ToolbarItem { icon: Icon::Bell, active: false, press_scale: if state.pressed_target == HitTarget::ToolbarToast { state.press_scale.value } else { 1.0 } },
        ToolbarItem { icon: Icon::Sliders, active: state.inspector_open, press_scale: if state.pressed_target == HitTarget::ToolbarInspector { state.press_scale.value } else { 1.0 } },
    ];
    GlassToolbar::draw(engine, ctx, state.toolbar_rect, &top_items, false);

    let hover_group = state.traffic_group_rect.contains(state.pointer_dp.0, state.pointer_dp.1);
    TrafficLights::draw(engine, &state.traffic_rects, hover_group, ctx.appears_active, ctx.is_dark);
}
