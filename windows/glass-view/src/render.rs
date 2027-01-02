//! Render bridge: turns the laid-out node arena into GlassUI draw calls following the
//! phase rules in `docs/GLASSUI_WINDOWS_API.md` §2 (page -> blit -> glass -> present).
//!
//! ## Clipping
//!
//! Layout computes a clip chain per node, but the *visual* clip is derived here from the
//! animated `visual` rects so it follows offsets, scale and the scroll spring:
//!
//! - `Scroll` clips its children to its own `visual` (the viewport — scroll offset is
//!   already baked into the children's `visual` rects by layout).
//! - `Panel` / `Card` clip their content closure to the panel's `visual` (outer) rect.
//! - Any node with `.clip(true)` clips its children to its `visual`.
//!
//! The chain is pushed onto [`GlassEngine`]'s clip stack (`GlassEngine::with_clip`). The
//! engine applies the clip to **both** render paths: D3D glass passes / shadows /
//! auto-contrast composites / blits go through a scissor rect on the backbuffer, and every
//! Direct2D session opened on the backbuffer (raw text, icons, shapes, badges *and* the
//! text/icons drawn inside glass controls) gets a matching `PushAxisAlignedClip`. Clips
//! are axis-aligned rectangles — rounded panel corners are not cut out (content sits inside
//! the panel padding).
//!
//! ## Overlay layer
//!
//! After the main tree, overlays (`OverlayRoot`s) are painted in presentation order in a
//! top-level layer that ignores ancestor clips: sheet scrim + content, anchored menus
//! (native glass panel), popovers and `.overlay` decorations. Tooltips and toasts (runtime
//! state) are painted last.

use std::collections::HashMap;

use glass_core::{ColorF, GlassSurfaceRole, MaskTarget, Rect};
use glass_ui::{
    d2d_session, draw_icon, fill_rect, fill_rrect, measure_text_weighted, raw_brush,
    raw_draw_text, raw_fill_rect, raw_fill_rrect, rounded_clip, stroke_rrect, vertical_fade_mask,
    ButtonContentAlign, ButtonOptions, FontWeight, GlassAreaChart, GlassBarChart, GlassButton,
    GlassCard, GlassCheckbox, GlassContext, GlassDonutChart, GlassGauge, GlassIconButton,
    GlassPanel, GlassPanelOptions, GlassPicker, GlassProgressView, GlassRadioGroup,
    GlassSearchField, GlassSecureField, GlassSparkline, GlassStepper, GlassTextField, GlassToast,
    Icon, IconButtonOptions, SearchFieldFrame, SidebarSurface, SidebarToggleCapsule, Text,
    TextInputState, TrafficLights,
};
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, ID2D1Factory1};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FONT_WEIGHT_REGULAR, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use glass_win::GlassEngine;

use crate::element::{BadgeSpec, Element, ElementKind, OverlayKind, TextAlign};
use crate::layout::{
    menu_columns, menu_row_rects, BADGE_DOT, BADGE_FONT_SIZE, BADGE_MIN_SIDE, BADGE_PAD_X,
    CHECKBOX_H, DISCLOSURE_HEADER_H, EDITOR_FONT_SIZE, EDITOR_LINE_HEIGHT, EDITOR_PAD_X,
    EDITOR_PAD_Y, EDITOR_RADIUS, MENU_INSET, menu_font_size, menu_icon_size, menu_shortcut_size,
    PROGRESS_LABEL_ROW,
};
use crate::runtime::{
    runtime_overlay_tag, ExitingOverlay, NodeState, Runtime, ToastKind, WidgetState, TOAST_FADE,
};
use crate::tree::{Node, OverlayRoot};

/// Solid rounded block (optional fill + optional inner stroke) without opening a Direct2D
/// session: for callers already inside a recording (the page-layer backdrop; `end_d2d` is
/// owned by the caller). See [`draw_solid_block`] for the self-contained variant.
fn paint_solid_block(
    engine: &GlassEngine,
    rect: Rect,
    fill: Option<ColorF>,
    radius: f32,
    stroke: Option<(ColorF, f32)>,
    alpha: f32,
) {
    if !rect.w.gt(&0.0) || !rect.h.gt(&0.0) {
        return;
    }
    let alpha = alpha.clamp(0.0, 1.0);
    let rad = radius.max(0.0).min(rect.w.min(rect.h) * 0.5);
    let fill = fill
        .map(|c| c.with_alpha((c.a * alpha).clamp(0.0, 1.0)))
        .filter(|c| c.a > 0.0);
    let stroke = stroke
        .map(|(c, w)| (c.with_alpha((c.a * alpha).clamp(0.0, 1.0)), w.min(rect.w.min(rect.h))))
        .filter(|(c, w)| c.a > 0.0 && *w > 0.0);
    if fill.is_none() && stroke.is_none() {
        return;
    }
    if let Some(c) = fill {
        if rad > 0.0 {
            fill_rrect(engine, rect, rad, c);
        } else {
            fill_rect(engine, rect, c);
        }
    }
    if let Some((c, w)) = stroke {
        // `DrawRoundedRectangle` strokes centered on the path: inset by half the width
        // so the stroke stays fully inside the block.
        let inset = w * 0.5;
        let inner = Rect::new(
            rect.x + inset,
            rect.y + inset,
            (rect.w - w).max(0.0),
            (rect.h - w).max(0.0),
        );
        let inner_rad = (rad - inset).max(0.0);
        stroke_rrect(engine, inner, inner_rad, c, w);
    }
}

/// Pill with a centered white 10dp SemiBold label without opening a Direct2D session (see
/// [`paint_solid_block`]); [`draw_badge_pill`] wraps it for the glass stage.
fn paint_badge_pill(engine: &GlassEngine, rect: Rect, text: &str, fill_color: ColorF, alpha: f32) {
    if !rect.w.gt(&0.0) || !rect.h.gt(&0.0) {
        return;
    }
    let alpha = alpha.clamp(0.0, 1.0);
    let fill = fill_color.with_alpha((fill_color.a * alpha).clamp(0.0, 1.0));
    let text_color = ColorF::WHITE.with_alpha(alpha);
    if fill.a > 0.0 {
        fill_rrect(engine, rect, rect.h * 0.5, fill);
    }
    if !text.is_empty() {
        Text::new(text)
            .size(BADGE_FONT_SIZE)
            .weight(FontWeight::SemiBold)
            .color(text_color)
            .truncate(false)
            .centered()
            .draw(engine, rect);
    }
}

// ------------------------------------------------------------------ raw leaves

/// Theme colours a raw (non-glass) painter needs: appearance + accent. Raw text / divider /
/// badge default colours come from the theme for `dark`; no blurred backdrop is involved,
/// so this works inside the page-layer recording where a `GlassContext` cannot exist.
#[derive(Clone, Copy)]
pub(crate) struct RawPaint<'a> {
    pub theme: &'a glass_core::ThemeConfig,
    pub dark: bool,
    pub accent: ColorF,
}

impl RawPaint<'_> {
    fn txt_primary(&self) -> ColorF {
        self.theme.text_primary(self.dark)
    }
    fn separator(&self) -> ColorF {
        self.theme.separator(self.dark)
    }
}

/// Raw-paints one non-container leaf element (`text` / `icon` / `rectangle` / `divider` /
/// `badge`) directly on `engine`'s bound Direct2D target — the caller owns the session.
/// Returns `false` (draws nothing) for every other kind (containers, glass controls,
/// runtime widgets). Shared by [`render_node`] and the page-layer backdrop painter.
fn paint_raw_leaf(
    engine: &GlassEngine,
    paint: &RawPaint,
    kind: &ElementKind,
    visual: Rect,
    alpha: f32,
) -> bool {
    match kind {
        ElementKind::Text(t) => {
            let base = t.color.unwrap_or_else(|| paint.txt_primary());
            let color = base.with_alpha(base.a * alpha);
            let mut tx = Text::new(t.content.clone())
                .size(t.size)
                .weight(t.weight)
                .color(color)
                .wrap(t.wrap)
                .truncate(t.truncate);
            tx = match t.align {
                TextAlign::Start => tx.leading(),
                TextAlign::Center => tx.centered(),
                TextAlign::End => tx.trailing(),
            };
            if let Some(lines) = t.lines {
                tx = tx.max_lines(lines);
            }
            tx.draw(engine, visual);
        }
        ElementKind::Icon(spec) => {
            let base = spec.color.unwrap_or_else(|| paint.txt_primary());
            let color = base.with_alpha(base.a * alpha);
            if let Ok(brush) = engine.brush(color) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    spec.icon,
                    visual.x + visual.w * 0.5,
                    visual.y + visual.h * 0.5,
                    spec.size,
                    spec.stroke,
                    &brush,
                );
            }
        }
        ElementKind::Shape(spec) => {
            paint_solid_block(engine, visual, spec.fill, spec.radius, spec.stroke, alpha);
        }
        ElementKind::Divider(spec) => {
            let base = spec.color.unwrap_or_else(|| paint.separator());
            let color = base.with_alpha((base.a * alpha).clamp(0.0, 1.0));
            let t = spec.thickness.min(visual.h.max(0.0));
            if color.a > 0.0 && visual.w > 0.0 && t > 0.0001 {
                let line = Rect::new(visual.x, visual.y + (visual.h - t) * 0.5, visual.w, t);
                if t > 1.0 {
                    fill_rrect(engine, line, t * 0.5, color);
                } else {
                    fill_rect(engine, line, color);
                }
            }
        }
        ElementKind::Badge(spec) => {
            let fill = spec.color.unwrap_or(paint.accent);
            paint_badge_pill(engine, visual, &spec.text, fill, alpha);
        }
        ElementKind::Image(spec) => {
            paint_image_bgra(engine, spec, visual, alpha, spec.rotation_deg);
        }
        _ => return false,
    }
    true
}

// ------------------------------------------------------------------ app-declared backdrop

/// Paints the app-declared window background (`App::backdrop`) into the page layer, on top
/// of the solid window background and below the docked sidebar / every glass surface.
/// `engine` must already be recording the page layer: this only issues raw Direct2D calls
/// and never opens a nested session. No-op when the app declares no backdrop.
pub(crate) fn render_backdrop_page(rt: &Runtime, engine: &GlassEngine) {
    let Some(bd) = &rt.backdrop else {
        return;
    };
    if bd.nodes.is_empty() {
        return;
    }
    let theme = *rt.theme();
    let dark = rt.dark();
    let paint = RawPaint {
        theme: &theme,
        dark,
        accent: theme.accent_color(),
    };
    paint_backdrop_node(&bd.nodes, &bd.states, engine, &paint, 0);
}

/// Backdrop walk over the private, pre-laid-out backdrop arena: the raw part of
/// [`render_node`] only (`zstack` / `vstack` / `hstack` / `scroll_view` recursion with
/// `.clip`, `.background(..)`, `.dark(bool)` local colours, and [`paint_raw_leaf`] for
/// `rectangle` / `divider` / `text` / `icon` / `badge`). Glass controls and runtime
/// widgets are skipped.
fn paint_backdrop_node(
    nodes: &[Node],
    states: &HashMap<u32, NodeState>,
    engine: &GlassEngine,
    paint: &RawPaint,
    idx: usize,
) {
    let node = &nodes[idx];
    let Some(st) = states.get(&node.id) else {
        return;
    };
    if st.eff_opacity <= 0.003 {
        return;
    }
    let visual = st.visual;
    let alpha = st.eff_opacity;
    let kind = &node.el.kind;
    let props = &node.el.props;
    // `.dark(bool)` on a backdrop subtree re-resolves the raw theme colours locally.
    let local;
    let paint = match props.dark {
        Some(d) if d != paint.dark => {
            local = RawPaint { dark: d, ..*paint };
            &local
        }
        _ => paint,
    };
    if let Some(bg) = &props.background {
        paint_solid_block(engine, visual, Some(bg.color), bg.radius, bg.stroke, alpha);
    }
    match kind {
        ElementKind::Stack(_)
        | ElementKind::Grid { .. }
        | ElementKind::Wrap
        | ElementKind::CustomLayout(_)
        | ElementKind::ListRow { .. }
        | ElementKind::Group
        | ElementKind::Scroll => {
            let clip = if props.clip || matches!(kind, ElementKind::Scroll) {
                Some(visual)
            } else {
                None
            };
            // Offscreen page recordings ignore the engine clip stack, so the clip is a
            // Direct2D geometric-mask layer on the active (page) target instead.
            let kids = || {
                for &c in &node.children {
                    paint_backdrop_node(nodes, states, engine, paint, c);
                }
            };
            match clip {
                Some(c) => rounded_clip(engine, c, 0.0, kids),
                None => kids(),
            }
        }
        ElementKind::Spacer => {}
        _ => {
            let _ = paint_raw_leaf(engine, paint, kind, visual, alpha);
        }
    }
}

pub(crate) fn render_frame(rt: &mut Runtime, engine: &mut GlassEngine, present: bool) {
    rt.use_engine_measure(engine);
    rt.sync();
    let mut theme = *rt.theme();
    if rt.environment.color.transparency == glass_core::TransparencyPreference::Reduced {
        theme.reduce_transparency = true;
    }
    let dark = rt.dark();
    let accent = rt.environment.color.effective_tint();
    let bg = theme.window_bg(dark);

    // 1) Backbuffer base fill (unclipped) + window-shell sidebar state.
    engine.clear_clips();

    // Occlusion culling: if a settled opaque `FullScreenCover` covers 100% of the viewport,
    // skip rebuilding `pool.page` and painting the hidden main tree & ghosts completely.
    let opaque_cover_start = rt.opaque_fullscreen_cover_index();

    if opaque_cover_start.is_none() {
        // A `window_shell` docks a full-height, high-concentration sidebar to the left edge.
        // It is painted into the page layer with `GlassSidebar`: the opaque macOS sidebar
        // surface (`#ECEEF2` / `#15161A`), or a high-concentration veil over the OS live-liquid
        // lens when the host has `SidebarLiquid` ready (interactive windows only; `--shot` and
        // headless hosts always use the opaque surface).
        let shell_paint = rt.shell_paint();
        let sidebar_visible = shell_paint
            .as_ref()
            .map(|p| p.split > 0.5 && p.shell_rect.h > 0.5)
            .unwrap_or(false);
        let use_live = engine.sidebar_liquid_ready && sidebar_visible;
        let transparent = [0.0f32, 0.0, 0.0, 0.0];
        let opaque = [bg.r, bg.g, bg.b, 1.0];
        let page_matches_bb =
            engine.pool.page.width == engine.width && engine.pool.page.height == engine.height;
        if !page_matches_bb {
            engine.clear_backbuffer(if use_live { transparent } else { opaque });
        }

        // 2) Page layer: solid window background + optional app-declared backdrop + sidebar.
        //    Skipped completely when nothing that affects `pool.page` changed since last frame,
        //    keeping `engine.page_gen` stable so `blur_b` / `role_tmp` full-res blurs stay cached.
        let (vw, vh) = rt.viewport();
        let sidebar_tint = if use_live {
            let res = theme.resolve_role(GlassSurfaceRole::Sidebar, dark);
            res.tint_color.with_alpha(res.tint_alpha.clamp(0.0, 1.0))
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.0)
        };
        let bits4 = |c: ColorF| [c.r.to_bits(), c.g.to_bits(), c.b.to_bits(), c.a.to_bits()];
        let fbits = |v: f32| if v == 0.0 { 0.0f32.to_bits() } else { v.to_bits() };
        let engine_page_gen = engine.page_gen();
        let cache_hit = rt.page_cache.as_ref().is_some_and(|k| {
            if k.engine_page_gen != engine_page_gen
                || k.engine_size != (engine.width, engine.height)
                || k.dpi_bits != fbits(engine.dpi_scale)
                || k.viewport_bits != (fbits(vw), fbits(vh))
                || k.ui_scale_bits != fbits(glass_core::ui_scale())
                || k.dark != dark
                || k.use_live != use_live
                || k.appears_active != theme.appears_active
                || k.bg_bits != bits4(bg)
                || k.accent_bits != bits4(accent)
                || k.sidebar_tint_bits != bits4(sidebar_tint)
                || k.backdrop_gen != rt.backdrop_gen
                || k.theme_gen != rt.theme_gen
            {
                return false;
            }
            match (&k.shell, &shell_paint, sidebar_visible) {
                (None, None, _) | (None, Some(_), false) => true,
                (Some(cs), Some(p), true) => {
                    cs.shell_rect_bits
                        == [
                            fbits(p.shell_rect.x),
                            fbits(p.shell_rect.y),
                            fbits(p.shell_rect.w),
                            fbits(p.shell_rect.h),
                        ]
                        && cs.split_bits == fbits(p.split)
                        && cs.scroll_bits == fbits(p.scroll)
                        && cs.hovered_item == p.hovered_item
                        && cs.pill_bits == [fbits(p.pill.0), fbits(p.pill.1)]
                        && cs.pill_ready == p.pill_ready
                        && cs.width_bits == fbits(p.spec.width)
                        && cs.brand == p.spec.brand
                        && cs.brand_image_key.as_deref()
                            == p.spec.brand_image.as_ref().map(|(k, _, _, _)| k.as_str())
                        && cs.section_title == p.spec.section_title
                        && cs.active == p.spec.active
                        && cs.footer == p.spec.footer
                        && cs.items.len() == p.spec.items.len()
                        && cs.items.iter().zip(p.spec.items.iter()).all(|(a, b)| {
                            a.icon == b.icon
                                && a.label == b.label
                                && a.tag == b.tag
                                && a.badge == b.badge
                        })
                }
                _ => false,
            }
        });

        if !cache_hit {
            engine.begin_d2d(
                Some(&engine.pool.page),
                Some(if use_live { transparent } else { opaque }),
            );
            if use_live {
                // Only the detail column gets an opaque background; the sidebar area stays
                // transparent so the live-liquid lens behind the window shows through the veil.
                if let Some(p) = &shell_paint {
                    let detail = crate::shell::shell_detail_rect(p.shell_rect, p.split);
                    fill_rect(engine, detail, bg);
                    // Backdrop content stays inside the detail column for the same reason.
                    rounded_clip(engine, detail, 0.0, || render_backdrop_page(rt, engine));
                }
            } else {
                fill_rect(engine, Rect::new(0.0, 0.0, vw.max(0.0), vh.max(0.0)), bg);
                render_backdrop_page(rt, engine);
            }
            if let Some(p) = &shell_paint {
                if sidebar_visible {
                    let panel = Rect::new(p.shell_rect.x, p.shell_rect.y, p.split, p.shell_rect.h);
                    let surface = if use_live {
                        SidebarSurface::Veil(sidebar_tint)
                    } else {
                        SidebarSurface::Solid
                    };
                    crate::shell::draw_shell_sidebar_page(
                        engine,
                        &theme,
                        dark,
                        accent,
                        &p.spec,
                        panel,
                        p.hovered_item,
                        if p.pill_ready { p.pill } else { (0.0, 0.0) },
                        p.scroll,
                        surface,
                        &*rt.measure,
                    );
                }
            }
            engine.end_d2d();

            let cached_shell = if sidebar_visible {
                shell_paint.as_ref().map(|p| crate::runtime::CachedShellPaint {
                    shell_rect_bits: [
                        fbits(p.shell_rect.x),
                        fbits(p.shell_rect.y),
                        fbits(p.shell_rect.w),
                        fbits(p.shell_rect.h),
                    ],
                    split_bits: fbits(p.split),
                    scroll_bits: fbits(p.scroll),
                    hovered_item: p.hovered_item,
                    pill_bits: [fbits(p.pill.0), fbits(p.pill.1)],
                    pill_ready: p.pill_ready,
                    width_bits: fbits(p.spec.width),
                    brand: p.spec.brand.clone(),
                    brand_image_key: p.spec.brand_image.as_ref().map(|(k, _, _, _)| k.clone()),
                    section_title: p.spec.section_title.clone(),
                    active: p.spec.active,
                    footer: p.spec.footer.clone(),
                    items: p
                        .spec
                        .items
                        .iter()
                        .map(|it| crate::runtime::CachedSidebarItem {
                            icon: it.icon,
                            label: it.label.clone(),
                            tag: it.tag.clone(),
                            badge: it.badge.clone(),
                        })
                        .collect(),
                })
            } else {
                None
            };
            rt.page_cache = Some(crate::runtime::PageCacheKey {
                engine_page_gen: engine.page_gen(),
                engine_size: (engine.width, engine.height),
                dpi_bits: fbits(engine.dpi_scale),
                viewport_bits: (fbits(vw), fbits(vh)),
                ui_scale_bits: fbits(glass_core::ui_scale()),
                dark,
                use_live,
                appears_active: theme.appears_active,
                bg_bits: bits4(bg),
                accent_bits: bits4(accent),
                sidebar_tint_bits: bits4(sidebar_tint),
                backdrop_gen: rt.backdrop_gen,
                theme_gen: rt.theme_gen,
                shell: cached_shell,
            });
        }
        engine.blit_to_backbuffer(&engine.pool.page, false);
    }

    // 2b) `.scroll_edge_blur()` frost pyramids are built lazily at composite time: the top-bar
    //     band blurs a backbuffer snapshot (the scrolling content beneath the bar), and the
    //     sidebar scroll frost builds from the page layer right where it is drawn. Nothing to
    //     pre-build here.

    // 3) Glass stage: Chrome role blur + all declarative panels / cards / controls.
    {
        let mut ctx = if opaque_cover_start.is_some() {
            GlassContext::from_engine_unblurred(engine, &theme, dark, accent)
        } else {
            GlassContext::from_engine(engine, &theme, dark, accent)
        };
        ctx.contrast = rt.environment.color.contrast;
        {
            let viewport = rt.viewport();
            let nodes = &rt.nodes;
            let states = &mut rt.states;
            let ghosts = &mut rt.ghosts;
            let focus = rt.focus;
            let overlays = &rt.overlays;
            let overlay_rects = &rt.overlay_rects;
            let menu_hover = rt.menu_hover;
            let menu_cursor = rt.menu_cursor;
            let alert_focus = rt.alert_focus;
            let root_env = &rt.environment;
            if !nodes.is_empty() {
                if opaque_cover_start.is_none() {
                    render_node(nodes, states, focus, engine, &ctx, root_env, 0, None);
                    // Exiting `.transition(..)` ghosts: painted above the main tree, below the
                    // overlay layer, from their own snapshot arena (never hit-tested).
                    for g in ghosts.iter_mut() {
                        render_node(&g.nodes, &mut g.states, None, engine, &ctx, root_env, 0, None);
                    }
                }
                render_overlays(
                    nodes,
                    states,
                    focus,
                    engine,
                    &ctx,
                    root_env,
                    overlays,
                    overlay_rects,
                    &rt.overlay_anims,
                    &rt.exiting_overlays,
                    viewport,
                    menu_hover,
                    menu_cursor,
                    alert_focus,
                    rt.external_menu,
                    &*rt.measure,
                    opaque_cover_start.unwrap_or(0),
                );
            }
        }
        // Open `picker` option popup: top-level, above the main tree and the overlay layer
        // (skipped when the live host owns it in an out-of-window OS-level `SmoothGlassPopup`).
        if !rt.external_picker {
            render_picker_popup(rt, engine, &ctx);
        }
        // The clip stack is balanced by `with_clip` (also on return from overlay content);
        // reset before runtime-drawn tooltip / toast / next frame's page blit.
        engine.clear_clips();
        let viewport = rt.viewport();
        let tooltip: Option<(Rect, String)> = rt
            .tooltip_state()
            .map(|(anchor, text)| (anchor, text.to_string()));
        let toasts: &[crate::runtime::ToastState] = &rt.toasts;
        if !rt.external_tooltip {
            render_tooltip(engine, viewport, tooltip.as_ref(), &ctx);
        }
        render_toasts(engine, viewport, toasts, &ctx);
        engine.clear_clips();
    }

    if present {
        engine.present(false);
    }
}

// ------------------------------------------------------------------ clip chain

/// Intersects an optional clip with a new clip rect. An empty result stays `Some(empty)` so
/// a clipped-away subtree keeps clipping everything away (never falls back to unclipped).
fn intersect_clip(a: Option<Rect>, b: Option<Rect>) -> Option<Rect> {
    match (a, b) {
        (Some(a), Some(b)) => {
            let x0 = a.x.max(b.x);
            let y0 = a.y.max(b.y);
            let x1 = a.right().min(b.right());
            let y1 = a.bottom().min(b.bottom());
            Some(Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0)))
        }
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

/// Whether a node clips its children to its own visual rect (`Scroll` viewports, `Panel` /
/// `Card` bounds and `.clip(true)` nodes — the same rule as `layout.rs`'s `own_clip`).
fn clips_children(el: &Element) -> bool {
    el.props.clip
        || matches!(
            el.kind,
            ElementKind::Panel(_) | ElementKind::Card { .. } | ElementKind::Scroll
        )
}

/// Clip rectangle that applies when painting `target_id` (animated visual coordinates): the
/// intersection of every clipping ancestor's visual rect. `None` when no ancestor clips it.
/// This is the exact rule [`render_node`] pushes onto the engine clip stack, exposed
/// GPU-free via `Runtime::paint_clip_of_key`.
pub(crate) fn clip_for_node(
    nodes: &[Node],
    states: &HashMap<u32, NodeState>,
    target_id: u32,
) -> Option<Rect> {
    fn walk(
        nodes: &[Node],
        states: &HashMap<u32, NodeState>,
        idx: usize,
        clip: Option<Rect>,
        target_id: u32,
    ) -> Option<Option<Rect>> {
        let node = &nodes[idx];
        if node.id == target_id {
            return Some(clip);
        }
        let child_clip = if clips_children(&node.el) {
            match states.get(&node.id) {
                Some(st) => intersect_clip(clip, Some(st.visual)),
                None => clip,
            }
        } else {
            clip
        };
        for &c in &node.children {
            if let Some(found) = walk(nodes, states, c, child_clip, target_id) {
                return Some(found);
            }
        }
        None
    }
    if nodes.is_empty() {
        return None;
    }
    walk(nodes, states, 0, None, target_id).flatten()
}

fn with_children_clip<R>(engine: &GlassEngine, clip: Option<Rect>, f: impl FnOnce() -> R) -> R {
    match clip {
        Some(r) => engine.with_clip(Some(r), f),
        None => f(),
    }
}

/// Runs `f` with the engine clip detached (`None`) and restores the previous clip afterwards.
///
/// [`render_node`] pushes a node's **paint** clip around that node's own drawing, but that
/// clip is an allowance for the node itself (inherited viewport + press/shadow bleed), not a
/// ceiling for its descendants: a descendant that sits fully inside its viewport must be
/// able to use its own allowance even when an ancestor (e.g. a tall `vstack` inside a
/// scroll viewport, which by definition crosses the viewport and therefore gets the strict
/// clip) is being painted with the strict one. Every recursive step detaches the clip and
/// passes the inherited viewport down explicitly, so each node re-derives its own clip from
/// [`paint_clip_for`].
fn with_detached_clip<R>(engine: &GlassEngine, f: impl FnOnce() -> R) -> R {
    struct Restore<'a>(&'a GlassEngine, Option<Rect>);
    impl Drop for Restore<'_> {
        fn drop(&mut self) {
            self.0.set_clip(self.1);
        }
    }
    let saved = engine.clip();
    engine.set_clip(None);
    let _restore = Restore(engine, saved);
    f()
}

/// How far a node's **own** painting may grow beyond its layout rect in R8:
/// press swell (`PressFeedback` 1.085 on a 38–46 dp control is about 1.6–2 dp per side) plus
/// the glass drop shadow (`LiquidGlassTokens::SHADOW_BLUR_RADIUS_DP` 7.5 + 1.5 dp offset —
/// the visible skirt is ≈ 17 dp). A node that sits fully inside its clipping viewport gets
/// this allowance on top of the viewport clip, so pressing a button or casting a shadow at
/// a container / scroll edge is never sliced off.
pub(crate) const VISUAL_BLEED_DP: f32 = 20.0;

/// Paint clip for one node's own drawing, given the clip viewport inherited from its
/// clipping ancestors (`Scroll`, `.clip(true)`).
///
/// - The node is **fully inside** the viewport → the viewport grows by [`VISUAL_BLEED_DP`],
///   so the node's press swell / shadow can leave its layout box (and the viewport edge)
///   and still be painted whole.
/// - The node **crosses / is outside** the viewport (e.g. a row half scrolled out) → the
///   clip stays exactly at the viewport, so scrolled content never bleeds past it.
///
/// Container kinds (`Card` / `Panel` / plain stacks) no longer clip their children at all:
/// a container's rounded surface is drawn from its own geometry, and clipping is reserved
/// for real scrolling viewports and explicit `.clip(true)`. This is what fixes pressed
/// children and shadows being cut at card / panel edges.
pub(crate) fn paint_clip_for(clip: Option<Rect>, visual: Rect) -> Option<Rect> {
    let clip = clip?;
    const EPS: f32 = 0.5;
    let inside = visual.x >= clip.x - EPS
        && visual.y >= clip.y - EPS
        && visual.right() <= clip.right() + EPS
        && visual.bottom() <= clip.bottom() + EPS;
    if inside {
        Some(Rect::new(
            clip.x - VISUAL_BLEED_DP,
            clip.y - VISUAL_BLEED_DP,
            clip.w + VISUAL_BLEED_DP * 2.0,
            clip.h + VISUAL_BLEED_DP * 2.0,
        ))
    } else {
        Some(clip)
    }
}

// ------------------------------------------------------------------ scrollbar

/// Geometry of a `scroll_view`'s overlay scrollbar thumb: a 4dp capsule at the right inner
/// edge of `viewport`, proportional to `viewport.h / content_h`, positioned by
/// `scroll / scroll_max` along the inset track and at least 24dp tall. `None` when the
/// content fits (`scroll_max <= 0.01`) or the viewport is too small.
///
/// Pure function (no GPU) so the thumb math can be unit-tested directly.
pub fn scrollbar_thumb(viewport: Rect, content_h: f32, scroll: f32, scroll_max: f32) -> Option<Rect> {
    if !scroll_max.gt(&0.01) || viewport.w < 12.0 || viewport.h < 16.0 {
        return None;
    }
    const W: f32 = 4.0;
    const MARGIN: f32 = 3.0;
    const MIN_H: f32 = 24.0;
    let track_top = viewport.y + MARGIN;
    let track_h = (viewport.h - MARGIN * 2.0).max(0.0);
    let content_h = content_h.max(viewport.h).max(1.0);
    let thumb_h = (track_h * (viewport.h / content_h)).clamp(MIN_H.min(track_h), track_h);
    let t = (scroll / scroll_max).clamp(0.0, 1.0);
    let y = track_top + (track_h - thumb_h) * t;
    Some(Rect::new(viewport.right() - MARGIN - W, y, W, thumb_h))
}

/// Geometry of a horizontal `scroll_view(..).horizontal(true)` overlay scrollbar thumb: a
/// 4dp-tall capsule along the bottom inner edge of `viewport`, proportional to
/// `viewport.w / content_w`, positioned by `scroll_x / scroll_max_x` along the inset track
/// and at least 24dp wide. `None` when the content fits horizontally.
///
/// Pure function (no GPU) so the thumb math can be unit-tested directly.
pub fn h_scrollbar_thumb(
    viewport: Rect,
    content_w: f32,
    scroll_x: f32,
    scroll_max_x: f32,
) -> Option<Rect> {
    if !scroll_max_x.gt(&0.01) || viewport.w < 16.0 || viewport.h < 12.0 {
        return None;
    }
    const H: f32 = 4.0;
    const MARGIN: f32 = 3.0;
    const MIN_W: f32 = 24.0;
    let track_left = viewport.x + MARGIN;
    let track_w = (viewport.w - MARGIN * 2.0).max(0.0);
    let content_w = content_w.max(viewport.w).max(1.0);
    let thumb_w = (track_w * (viewport.w / content_w)).clamp(MIN_W.min(track_w), track_w);
    let t = (scroll_x / scroll_max_x).clamp(0.0, 1.0);
    let x = track_left + (track_w - thumb_w) * t;
    Some(Rect::new(x, viewport.bottom() - MARGIN - H, thumb_w, H))
}

/// Enlarged pointer hot zone of a vertical scrollbar thumb: at least 12dp wide (4dp thumb
/// grown by 6dp + 2dp) and +3dp vertically, so the thin capsule is easy to grab.
pub fn scrollbar_thumb_hit(thumb: Rect) -> Rect {
    Rect::new(thumb.x - 6.0, thumb.y - 3.0, thumb.w + 12.0, thumb.h + 6.0)
}

/// Enlarged pointer hot zone of a horizontal scrollbar thumb (>= 12dp tall).
pub fn h_scrollbar_thumb_hit(thumb: Rect) -> Rect {
    Rect::new(thumb.x - 3.0, thumb.y - 6.0, thumb.w + 6.0, thumb.h + 12.0)
}

/// New vertical scroll offset while dragging a thumb of height `thumb_h` grabbed at
/// `grab` dp below its top edge, with the pointer at `pointer_y` (same geometry as
/// [`scrollbar_thumb`]: 3dp margin, thumb travels the remaining track).
pub fn scrollbar_drag_vertical(
    viewport: Rect,
    thumb_h: f32,
    grab: f32,
    pointer_y: f32,
    max_scroll: f32,
) -> f32 {
    const MARGIN: f32 = 3.0;
    let track_top = viewport.y + MARGIN;
    let travel = (viewport.h - MARGIN * 2.0 - thumb_h).max(1.0);
    let frac = ((pointer_y - grab - track_top) / travel).clamp(0.0, 1.0);
    frac * max_scroll.max(0.0)
}

/// Horizontal counterpart of [`scrollbar_drag_vertical`] (thumb width `thumb_w`, pointer
/// `pointer_x`, same geometry as [`h_scrollbar_thumb`]).
pub fn scrollbar_drag_horizontal(
    viewport: Rect,
    thumb_w: f32,
    grab: f32,
    pointer_x: f32,
    max_scroll: f32,
) -> f32 {
    const MARGIN: f32 = 3.0;
    let track_left = viewport.x + MARGIN;
    let travel = (viewport.w - MARGIN * 2.0 - thumb_w).max(1.0);
    let frac = ((pointer_x - grab - track_left) / travel).clamp(0.0, 1.0);
    frac * max_scroll.max(0.0)
}

// ------------------------------------------------------------------ raw solid drawing

/// Paints a solid rounded block (optional fill + optional inner stroke) with raw Direct2D
/// only — no glass blur, no shadow, no D3D pass. `alpha` is the node's effective opacity;
/// clipping comes from the engine clip stack (D2D axis-aligned clip).
fn draw_solid_block(
    engine: &GlassEngine,
    rect: Rect,
    fill: Option<ColorF>,
    radius: f32,
    stroke: Option<(ColorF, f32)>,
    alpha: f32,
) {
    d2d_session(engine, |e| paint_solid_block(e, rect, fill, radius, stroke, alpha));
}

/// Pill with a centered white 10dp SemiBold label (`badge()` element and `.badge(..)`
/// overlay share this).
fn draw_badge_pill(engine: &GlassEngine, rect: Rect, text: &str, fill_color: ColorF, alpha: f32) {
    d2d_session(engine, |e| paint_badge_pill(e, rect, text, fill_color, alpha));
}

/// Overlay badge anchored to the node's top-right corner (`anchor` = the node's visual
/// rect). The capsule straddles the top-right corner by 2dp (it may slightly overflow the
/// node); only the enclosing ancestor clip — never the node's own clip — cuts it off.
fn draw_badge_overlay(
    engine: &GlassEngine,
    anchor: Rect,
    badge: &BadgeSpec,
    accent: ColorF,
    alpha: f32,
) {
    let fill_color = badge.color.unwrap_or(accent);
    if badge.dot {
        let d = BADGE_DOT;
        let rect = Rect::new(anchor.right() - d, anchor.y, d, d);
        draw_solid_block(engine, rect, Some(fill_color), d * 0.5, None, alpha);
        return;
    }
    let text_w = if badge.text.is_empty() {
        0.0
    } else {
        measure_text_weighted(
            engine,
            &badge.text,
            1.0e6,
            BADGE_FONT_SIZE,
            FontWeight::SemiBold,
            false,
        )
        .width
    };
    let h = BADGE_MIN_SIDE;
    let w = (text_w + BADGE_PAD_X).max(BADGE_MIN_SIDE);
    // Capsule straddles the node's top-right corner (2dp overflow each way).
    let rect = Rect::new(anchor.right() - w + 2.0, anchor.y - 2.0, w, h);
    draw_badge_pill(engine, rect, &badge.text, fill_color, alpha);
}

// ------------------------------------------------------------------ form / data widgets

/// Washes out a control that has no native disabled state (`.enabled(false)`): a translucent
/// window-background veil painted over the node's visual rect after its content.
fn draw_disabled_veil(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, radius: f32) {
    if !rect.w.gt(&0.0) || !rect.h.gt(&0.0) {
        return;
    }
    let bg = ctx.theme.window_bg(ctx.is_dark);
    draw_solid_block(engine, rect, Some(bg.with_alpha(0.62)), radius, None, 1.0);
}

/// Donut / multi-series chart palette: the override colour (or theme accent) first, then
/// five fixed complementary hues so slices and legend swatches stay distinguishable in both
/// light and dark appearance.
pub fn chart_palette(accent: ColorF, first: Option<ColorF>) -> [ColorF; 6] {
    [
        first.unwrap_or(accent),
        ColorF::from_hex(0x22C55E),
        ColorF::from_hex(0xF59E0B),
        ColorF::from_hex(0x8B5CF6),
        ColorF::from_hex(0x0EA5E9),
        ColorF::from_hex(0xEC4899),
    ]
}

fn format_chart_num(v: f32, unit: Option<&str>) -> String {
    let body = if !v.is_finite() {
        "0".to_string()
    } else if v.abs() >= 1000.0 {
        format!("{:.1}k", v / 1000.0)
    } else if (v - v.round()).abs() < 0.05 {
        format!("{:.0}", v.round())
    } else {
        format!("{:.1}", v)
    };
    match unit {
        Some(u) if !u.is_empty() => format!("{body}{u}"),
        _ => body,
    }
}

fn draw_chart_tooltip(
    engine: &GlassEngine,
    ctx: &GlassContext,
    anchor_x: f32,
    anchor_y: f32,
    bounds: Rect,
    text: &str,
) {
    if text.is_empty() {
        return;
    }
    let tw = measure_text_weighted(engine, text, 240.0, 10.5, FontWeight::SemiBold, false).width;
    let pw = (tw + 14.0).clamp(32.0, bounds.w.max(32.0));
    let ph = 20.0;
    let x = (anchor_x - pw * 0.5)
        .max(bounds.x + 2.0)
        .min((bounds.right() - pw - 2.0).max(bounds.x + 2.0));
    let y = (anchor_y - ph - 4.0)
        .max(bounds.y + 2.0)
        .min((bounds.bottom() - ph - 2.0).max(bounds.y + 2.0));
    let pill = Rect::new(x, y, pw, ph);
    let bg = if ctx.is_dark {
        ColorF::rgba(0.14, 0.15, 0.18, 0.94)
    } else {
        ColorF::rgba(0.99, 0.99, 1.0, 0.95)
    };
    let border = if ctx.is_dark {
        ColorF::rgba(1.0, 1.0, 1.0, 0.20)
    } else {
        ColorF::rgba(0.0, 0.0, 0.0, 0.14)
    };
    fill_rrect(engine, pill, 6.0, bg);
    stroke_rrect(engine, pill, 6.0, border, 1.0);
    Text::new(text)
        .size(10.5)
        .weight(FontWeight::SemiBold)
        .color(ctx.txt_primary())
        .centered()
        .draw(engine, pill);
}

fn draw_chart_legend_strip(
    engine: &GlassEngine,
    ctx: &GlassContext,
    area: Rect,
    labels: &[String],
    colors: &[ColorF],
    vertical: bool,
    hovered_idx: Option<usize>,
) {
    if labels.is_empty() || area.w <= 4.0 || area.h <= 4.0 {
        return;
    }
    if vertical {
        let row_h = 18.0;
        let max_rows = ((area.h / row_h).floor() as usize).max(1);
        let start_y = area.y + ((area.h - (labels.len().min(max_rows) as f32 * row_h)).max(0.0) * 0.5);
        for (i, label) in labels.iter().take(max_rows).enumerate() {
            let y = start_y + i as f32 * row_h;
            let active = hovered_idx == Some(i);
            let col = colors[i % colors.len()];
            let dot = Rect::new(area.x, y + (row_h - 7.0) * 0.5, 7.0, 7.0);
            fill_rrect(engine, dot, 3.5, col);
            let tr = Rect::new(area.x + 12.0, y, (area.w - 12.0).max(0.0), row_h);
            Text::new(label)
                .size(10.5)
                .weight(if active {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                })
                .color(if active {
                    ctx.txt_primary()
                } else {
                    ctx.txt_secondary()
                })
                .draw(engine, tr);
        }
    } else {
        let mut x = area.x;
        for (i, label) in labels.iter().enumerate() {
            let lw = measure_text_weighted(engine, label, 160.0, 10.5, FontWeight::Regular, false).width;
            let item_w = 11.0 + lw + 10.0;
            if x + 16.0 > area.right() {
                break;
            }
            let active = hovered_idx == Some(i);
            let col = colors[i % colors.len()];
            let dot = Rect::new(x, area.y + (area.h - 7.0) * 0.5, 7.0, 7.0);
            fill_rrect(engine, dot, 3.5, col);
            let tr = Rect::new(x + 11.0, area.y, (area.right() - x - 11.0).max(0.0), area.h);
            Text::new(label)
                .size(10.5)
                .weight(if active {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                })
                .color(if active {
                    ctx.txt_primary()
                } else {
                    ctx.txt_secondary()
                })
                .draw(engine, tr);
            x += item_w;
        }
    }
}

fn draw_chart_axes(
    engine: &GlassEngine,
    ctx: &GlassContext,
    plot: Rect,
    left_gutter: f32,
    lo: f32,
    hi: f32,
    unit: Option<&str>,
) {
    let grid_col = if ctx.is_dark {
        ColorF::rgba(1.0, 1.0, 1.0, 0.11)
    } else {
        ColorF::rgba(0.0, 0.0, 0.0, 0.09)
    };
    let span = (hi - lo).max(0.001);
    let mid = if lo < 0.0 && hi > 0.0 {
        0.0
    } else {
        lo + span * 0.5
    };
    let ticks = [hi, mid, lo];
    for &tv in &ticks {
        let frac = ((tv - lo) / span).clamp(0.0, 1.0);
        let y = plot.bottom() - frac * plot.h;
        fill_rect(engine, Rect::new(plot.x, y, plot.w, 1.0), grid_col);
        if left_gutter >= 18.0 {
            let lbl = format_chart_num(tv, unit);
            let tr = Rect::new(
                plot.x - left_gutter,
                (y - 7.0).max(plot.y - 4.0).min(plot.bottom() - 12.0),
                left_gutter - 4.0,
                14.0,
            );
            Text::new(&lbl)
                .size(9.5)
                .weight(FontWeight::Regular)
                .color(ctx.txt_secondary())
                .trailing()
                .draw(engine, tr);
        }
    }
}

fn draw_chart_x_labels(
    engine: &GlassEngine,
    ctx: &GlassContext,
    plot: Rect,
    labels: &[String],
    count: usize,
    is_bar: bool,
) {
    if labels.is_empty() || count == 0 || plot.w <= 4.0 {
        return;
    }
    let max_labels = ((plot.w / 34.0).floor() as usize).max(1);
    let step = (count + max_labels - 1) / max_labels;
    let y = plot.bottom() + 2.0;
    let gap = 5.0;
    let bw = ((plot.w - gap * count.saturating_sub(1) as f32) / count as f32).max(3.0);
    for i in (0..count).step_by(step.max(1)) {
        let Some(lbl) = labels.get(i) else {
            continue;
        };
        if lbl.is_empty() {
            continue;
        }
        let cx = if is_bar {
            plot.x + i as f32 * (bw + gap) + bw * 0.5
        } else if count <= 1 {
            plot.center_x()
        } else {
            plot.x + i as f32 * (plot.w / (count - 1) as f32)
        };
        let slot_w = (plot.w / (count.min(max_labels) as f32)).clamp(24.0, 64.0);
        let x = (cx - slot_w * 0.5)
            .max(plot.x - 4.0)
            .min((plot.right() - slot_w + 4.0).max(plot.x - 4.0));
        Text::new(lbl)
            .size(9.5)
            .weight(FontWeight::Regular)
            .color(ctx.txt_secondary())
            .centered()
            .draw(engine, Rect::new(x, y, slot_w, 15.0));
    }
}

/// Copies a chart series with non-finite samples replaced by `0.0`, duplicating a single
/// sample so line-based charts (`area_chart` / `sparkline`) render a flat line instead of
/// nothing.
fn chart_series(values: &[f32], duplicate_single: bool) -> Vec<f32> {
    let mut out: Vec<f32> = values
        .iter()
        .map(|&v| if v.is_finite() { v } else { 0.0 })
        .collect();
    if duplicate_single && out.len() == 1 {
        out.push(out[0]);
    }
    out
}

/// Current animated value of a `Progress` / `ProgressRing` node's value spring.
fn progress_value_of(states: &HashMap<u32, NodeState>, id: u32) -> f32 {
    match states.get(&id).map(|s| &s.widget) {
        Some(WidgetState::Progress { spring, .. }) if spring.value.is_finite() => {
            spring.value.clamp(0.0, 1.0)
        }
        _ => 0.0,
    }
}

/// Paints the open `picker` option popup above the main tree and the overlay layer:
/// `GlassPicker::draw_menu_aligned` anchored to the trigger's visual rect (the selected row
/// sits on the trigger's centre y), with the hovered / keyboard-cursor row highlighted.
fn render_picker_popup(rt: &Runtime, engine: &GlassEngine, ctx: &GlassContext) {
    let Some(id) = rt.open_picker_id() else {
        return;
    };
    let Some(idx) = rt.nodes.iter().position(|n| n.id == id) else {
        return;
    };
    let ElementKind::Picker { binding, options } = &rt.nodes[idx].el.kind else {
        return;
    };
    let Some(st) = rt.states.get(&id) else {
        return;
    };
    let n = options.len();
    let progress = if st.picker_open {
        st.picker_t.value.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if progress <= 0.004 || n == 0 {
        return;
    }
    let anchor = st.visual;
    let sel = binding.get().min(n - 1);
    let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
    let row_of = |r: Option<(u32, usize)>| r.and_then(|(h, i)| (h == id && i < n).then_some(i));
    let hover_row = row_of(rt.picker_hover).or_else(|| row_of(rt.picker_cursor));
    // Inherit the nearest `.dark(bool)` on the picker's ancestor chain (the trigger itself
    // included), matching the local appearance the trigger was painted with.
    let mut dark: Option<bool> = None;
    let mut cur = Some(idx);
    while let Some(p) = cur {
        if let Some(d) = rt.nodes[p].el.props.dark {
            dark = Some(d);
            break;
        }
        cur = rt.nodes[p].parent;
    }
    let local_ctx;
    let ctx: &GlassContext = match dark {
        Some(d) if d != ctx.is_dark => {
            local_ctx = resolve_dark_ctx(ctx, d);
            &local_ctx
        }
        _ => ctx,
    };
    GlassPicker::draw_menu_aligned(
        engine,
        ctx,
        anchor,
        &refs,
        sel,
        hover_row,
        rt.viewport().1,
        progress,
    );
}

// ------------------------------------------------------------------ multi-line editor

/// Draws a `text_editor`: rounded surface + focus ring, wrapped text clipped to the inner
/// box, internal vertical scrolling that keeps the caret line visible, placeholder, caret.
#[allow(clippy::too_many_arguments)]
fn draw_text_editor(
    engine: &GlassEngine,
    ctx: &GlassContext,
    rect: Rect,
    state: &mut TextInputState,
    placeholder: &str,
    focused: bool,
    hovered: bool,
    alpha: f32,
    editor_scroll: &mut f32,
) {
    if !rect.w.gt(&0.0) || !rect.h.gt(&0.0) {
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    let radius = EDITOR_RADIUS.min(rect.w.min(rect.h) * 0.5);
    let bg = if ctx.is_dark {
        if focused {
            ColorF::rgba(1.0, 1.0, 1.0, 0.08)
        } else {
            ColorF::rgba(1.0, 1.0, 1.0, 0.045)
        }
    } else if focused {
        ColorF::WHITE
    } else {
        ColorF::rgba(0.0, 0.0, 0.0, 0.028)
    };
    let border = if focused {
        ctx.accent
    } else if hovered {
        ctx.txt_secondary().with_alpha(0.35)
    } else {
        ctx.card_border()
    };
    let text_color = ctx.txt_primary();
    let placeholder_color = ctx.txt_secondary().with_alpha(0.75);
    let caret_color = ctx.accent;

    let inner = Rect::new(
        rect.x + EDITOR_PAD_X,
        rect.y + EDITOR_PAD_Y,
        (rect.w - EDITOR_PAD_X * 2.0).max(1.0),
        (rect.h - EDITOR_PAD_Y * 2.0).max(1.0),
    );
    let (full, caret, _comp_start, _comp_end) = state.render_string();
    let show_caret = focused && state.caret_visible();

    let line_h = measure_text_weighted(
        engine,
        "Ag",
        1.0e6,
        EDITOR_FONT_SIZE,
        FontWeight::Regular,
        false,
    )
    .height
    .max(EDITOR_FONT_SIZE * EDITOR_LINE_HEIGHT);
    // Per-frame DirectWrite probe: one cached layout per paragraph for the caret, the
    // selection rects and the wrapped height (exact advances + soft-wrap points).
    let probe = crate::editor::DwriteProbe::new(engine, line_h);
    let geo = crate::editor::editor_geometry(&full, inner.w, line_h, &probe);
    let text_h = if full.is_empty() { line_h } else { geo.height };

    // Caret line / x: measured from the prefix of the caret's wrapped paragraph (CJK-safe).
    let (caret_x_rel, caret_top) = crate::editor::editor_caret(&geo, &full, caret, inner.w, &probe);
    let caret_x = inner.x + caret_x_rel;

    // Selection highlight rects (one per visual line segment touched, accent translucent).
    // Painted whether or not the editor is focused: unfocused selections use a softer tint
    // so the selected text stays visible while keyboard focus is elsewhere. When an IME
    // preedit is composing, the selection (committed-value indices) is mapped past the
    // inserted preedit so the highlight stays aligned with the rendered glyphs.
    let sel_rects: Vec<Rect> = match state.selection_range() {
        Some(sel) => {
            let preedit_len = state.ime_composition.chars().count();
            let mapped = if preedit_len > 0 {
                glass_ui::map_selection_over_preedit(sel, state.cursor, preedit_len, state.char_len())
            } else {
                sel
            };
            crate::editor::editor_selection_rects(&geo, &full, mapped, inner.w, &probe)
        }
        None => Vec::new(),
    };

    // Internal scrolling: clamp then keep the caret line inside the inner box.
    let max_scroll = (text_h - inner.h).max(0.0);
    let mut scroll = (*editor_scroll).clamp(0.0, max_scroll);
    if focused {
        let caret_bottom = caret_top + line_h;
        if caret_top < scroll {
            scroll = caret_top;
        }
        if caret_bottom > scroll + inner.h {
            scroll = (caret_bottom - inner.h).min(max_scroll);
        }
        scroll = scroll.clamp(0.0, max_scroll);
    }
    *editor_scroll = scroll;

    let text_rect = Rect::new(
        inner.x,
        inner.y - scroll,
        inner.w,
        (text_h + 4.0).max(inner.h + scroll + 4.0),
    );
    let caret_y = inner.y - scroll + caret_top + 1.0;

    d2d_session(engine, |e| {
        if focused {
            stroke_rrect(
                e,
                Rect::new(rect.x - 2.0, rect.y - 2.0, rect.w + 4.0, rect.h + 4.0),
                radius + 2.0,
                ctx.accent.with_alpha(0.18 * a),
                2.5,
            );
        }
        fill_rrect(e, rect, radius, bg.with_alpha(bg.a * a));
        stroke_rrect(
            e,
            rect,
            radius,
            border.with_alpha(border.a * a),
            if focused { 1.35 } else { 1.0 },
        );
        // Clip the text layer to the inner box so scrolled lines never paint over the border.
        rounded_clip(e, inner, 0.0, || {
            // Selection highlight under the glyphs: one accent-translucent rounded rect per
            // visual line segment (split at hard newlines and soft wraps). Unfocused editors
            // keep painting the selection at a softer alpha.
            let focus_scale = if focused { 1.0 } else { 0.7 };
            let sel_alpha = (if ctx.is_dark { 0.34 } else { 0.22 }) * focus_scale * a;
            for r in &sel_rects {
                fill_rrect(
                    e,
                    Rect::new(inner.x + r.x, inner.y - scroll + r.y, r.w.max(2.0), r.h),
                    3.0,
                    ctx.accent.with_alpha(sel_alpha),
                );
            }
            if full.is_empty() {
                if !placeholder.is_empty() {
                    Text::new(placeholder)
                        .size(EDITOR_FONT_SIZE)
                        .color(placeholder_color.with_alpha(placeholder_color.a * a))
                        .wrap(true)
                        .top()
                        .draw(e, text_rect);
                }
            } else {
                Text::new(full.clone())
                    .size(EDITOR_FONT_SIZE)
                    .weight(FontWeight::Regular)
                    .color(text_color.with_alpha(text_color.a * a))
                    .wrap(true)
                    .top()
                    .draw(e, text_rect);
            }
            if show_caret && caret_y + line_h > inner.y && caret_y < inner.bottom() {
                fill_rect(
                    e,
                    Rect::new(caret_x, caret_y, 1.5, (line_h - 2.0).max(8.0)),
                    caret_color.with_alpha(a),
                );
            }
        });
    });
}

// ------------------------------------------------------------------ single-line fields

/// Text-interior rect of a single-line input, mirroring `glass-ui`'s renderer geometry
/// (`GlassTextField`: x+12 / w-24, `GlassSecureField`: x+12 / w-48, `GlassSearchField`:
/// `SearchFieldFrame::text_rect`).
fn single_line_text_rect(visual: Rect, t: &TextInputState, search: bool, secure: bool) -> Rect {
    if search {
        let frame = GlassSearchField::frame_for(visual, t);
        SearchFieldFrame::text_rect(visual, frame.clear_enabled, !t.ime_composition.is_empty())
    } else if secure {
        Rect::new(visual.x + 12.0, visual.y, (visual.w - 48.0).max(16.0), visual.h)
    } else {
        Rect::new(visual.x + 12.0, visual.y, (visual.w - 24.0).max(16.0), visual.h)
    }
}

/// Measured width (dp) of `prefix` at the single-line input font (12dp Regular), using the
/// same DirectWrite path as the renderer's caret measurements.
fn single_prefix_x(engine: &GlassEngine, prefix: &str) -> f32 {
    if prefix.is_empty() {
        return 0.0;
    }
    if let Ok(layout) = engine.text_layout(
        prefix,
        12.0,
        windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT_NORMAL,
        4096.0,
        512.0,
    ) {
        let mut m = windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_METRICS::default();
        if unsafe { layout.GetMetrics(&mut m) }.is_ok() {
            return m.widthIncludingTrailingWhitespace;
        }
    }
    measure_text_weighted(engine, prefix, 1.0e6, 12.0, FontWeight::Regular, false).width
}

/// Display string of a single-line input (masked for unrevealed secure fields).
fn single_display(t: &TextInputState) -> String {
    if t.secure && !t.revealed {
        "•".repeat(t.value.chars().count())
    } else {
        t.value.clone()
    }
}

/// Selection highlight of an **unfocused** single-line field (focused fields draw their own
/// selection inside `glass-ui`; the runtime keeps painting it at a softer accent alpha when
/// focus moved elsewhere).
#[allow(clippy::too_many_arguments)]
fn draw_single_line_selection(
    engine: &GlassEngine,
    ctx: &GlassContext,
    visual: Rect,
    t: &TextInputState,
    search: bool,
    secure: bool,
    h_scroll: f32,
    alpha: f32,
) {
    let Some((a, b)) = t.selection_range() else {
        return;
    };
    let display = single_display(t);
    let chars: Vec<char> = display.chars().collect();
    let n = chars.len();
    let (a, b) = (a.min(n), b.min(n));
    if a >= b {
        return;
    }
    let rect = single_line_text_rect(visual, t, search, secure);
    let pa: String = chars[..a].iter().collect();
    let pb: String = chars[..b].iter().collect();
    let x0 = single_prefix_x(engine, &pa);
    let x1 = single_prefix_x(engine, &pb);
    let sr = Rect::new(
        rect.x + x0 - h_scroll,
        rect.center_y() - 9.0,
        (x1 - x0).max(2.0),
        18.0,
    );
    let a = (if ctx.is_dark { 0.24 } else { 0.14 }) * alpha.clamp(0.0, 1.0);
    d2d_session(engine, |e| {
        rounded_clip(e, rect, 0.0, || {
            fill_rrect(e, sr, 4.0, ctx.accent.with_alpha(a));
        });
    });
}

/// Interior of a horizontally scrolled single-line field (`h_scroll > 0`): display text
/// shifted left by `h_scroll`, selection rects and (when focused) the caret, clipped to the
/// text box. The field shell (background / border / focus ring) is drawn by glass-ui.
fn draw_single_line_interior(
    engine: &GlassEngine,
    ctx: &GlassContext,
    visual: Rect,
    t: &TextInputState,
    h_scroll: f32,
    focused: bool,
    alpha: f32,
) {
    let rect = single_line_text_rect(visual, t, false, t.secure);
    let (full, caret_idx, _, _) = t.render_string();
    let a = alpha.clamp(0.0, 1.0);
    let sel_a = (if ctx.is_dark { 0.36 } else { 0.22 }) * if focused { 1.0 } else { 0.55 } * a;
    let text_color = ctx.txt_primary().with_alpha(a);
    let caret_color = ctx.accent.with_alpha(a);
    let prefix_of = |idx: usize| -> String { full.chars().take(idx).collect() };
    d2d_session(engine, |e| {
        rounded_clip(e, rect, 0.0, || {
            if let Some((sa, sb)) = t.selection_range() {
                let x0 = single_prefix_x(engine, &prefix_of(sa));
                let x1 = single_prefix_x(engine, &prefix_of(sb));
                fill_rrect(
                    e,
                    Rect::new(
                        rect.x + x0 - h_scroll,
                        rect.center_y() - 9.0,
                        (x1 - x0).max(2.0),
                        18.0,
                    ),
                    4.0,
                    ctx.accent.with_alpha(sel_a),
                );
            }
            Text::new(full.clone())
                .size(glass_core::TypeScale::callout_dp())
                .color(text_color)
                .truncate(false)
                .draw(
                    e,
                    Rect::new(rect.x - h_scroll, rect.y, 100_000.0, rect.h),
                );
            if focused && t.caret_visible() {
                let cx = rect.x + single_prefix_x(engine, &prefix_of(caret_idx)) - h_scroll;
                fill_rect(
                    e,
                    Rect::new(cx, rect.center_y() - 8.5, 1.5, 17.0),
                    caret_color,
                );
            }
        });
    });
}

// ------------------------------------------------------------------ overlays / tooltip / toast

/// Sheet scrim colour (behind the sheet content, over the whole viewport).
fn sheet_scrim_color(dark: bool) -> ColorF {
    if dark {
        ColorF::rgba(0.0, 0.0, 0.0, 0.42)
    } else {
        ColorF::rgba(0.05, 0.08, 0.16, 0.26)
    }
}

/// Appearance-dependent values a `GlassContext` resolves for a given `is_dark`: the glass
/// material, overlay glass, tint and text colours a subtree is painted with. Pure function so
/// the node-level `.dark(bool)` material selection can be tested without a GPU.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAppearance {
    pub is_dark: bool,
    pub glass: glass_core::LiquidGlass,
    pub overlay_glass: glass_core::LiquidGlass,
    pub tint: ColorF,
    pub text_primary: ColorF,
    pub text_secondary: ColorF,
}

/// Resolves the material / colour set a context uses for `dark` under `theme`. This is the
/// exact computation behind `GlassContext::from_engine` and the runtime's local
/// `.dark(bool)` override (`resolve_dark_ctx`), so a dark subtree gets the dark glass
/// material and tint (not just dark text) when the window is light, and vice versa.
pub fn resolve_appearance(
    theme: &glass_core::ThemeConfig,
    dark: bool,
    _accent: ColorF,
) -> ResolvedAppearance {
    let res = theme.resolve_role(GlassSurfaceRole::Chrome, dark);
    ResolvedAppearance {
        is_dark: dark,
        glass: theme.glass_for_role(GlassSurfaceRole::Chrome, dark),
        overlay_glass: theme.glass_for_role(GlassSurfaceRole::Popover, dark),
        tint: res.tint_color,
        text_primary: theme.text_primary(dark),
        text_secondary: theme.text_secondary(dark),
    }
}

/// Re-resolves `ctx` for a local light/dark appearance (`.dark(bool)` on a subtree or on an
/// overlay's anchor): glass material, overlay glass and tint are re-read from the theme for
/// the local `is_dark`; backdrops (already blurred GpuTargets) stay the same.
fn resolve_dark_ctx<'a>(ctx: &GlassContext<'a>, dark: bool) -> GlassContext<'a> {
    let app = resolve_appearance(ctx.theme, dark, ctx.accent);
    let mut c = *ctx;
    c.is_dark = app.is_dark;
    c.glass = app.glass;
    c.overlay_glass = app.overlay_glass;
    c.tint = app.tint;
    c
}

/// Paints the overlay layer in presentation order: sheet scrim + content, native context
/// menu, alert dialog, popover content, `.overlay` decorations. Overlay content is rendered
/// with a fresh clip stack (never clipped by ancestors of its anchor).
/// Scales `rect` about its center and applies a vertical entrance/exit slide (`slide_y` at `t = 0`).
fn animated_overlay_rect(rect: Rect, t: f32, slide_y: f32) -> Rect {
    let t = t.clamp(0.0, 1.0);
    let scale = 0.94 + 0.06 * t;
    let w = rect.w * scale;
    let h = rect.h * scale;
    let x = rect.x + (rect.w - w) * 0.5;
    let y = rect.y + (rect.h - h) * 0.5 + slide_y * (1.0 - t);
    Rect::new(x, y, w, h)
}

fn apply_overlay_anim(
    nodes: &[Node],
    states: &mut HashMap<u32, NodeState>,
    idx: usize,
    t: f32,
    slide_y: f32,
    saved: &mut Vec<(u32, f32, f32)>,
) {
    let id = nodes[idx].id;
    if let Some(st) = states.get_mut(&id) {
        saved.push((id, st.eff_opacity, st.visual.y));
        st.eff_opacity *= t;
        st.visual.y += slide_y;
    }
    for &c in &nodes[idx].children {
        apply_overlay_anim(nodes, states, c, t, slide_y, saved);
    }
}

fn restore_overlay_anim(states: &mut HashMap<u32, NodeState>, saved: Vec<(u32, f32, f32)>) {
    for (id, op, y) in saved {
        if let Some(st) = states.get_mut(&id) {
            st.eff_opacity = op;
            st.visual.y = y;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_overlays(
    nodes: &[Node],
    states: &mut HashMap<u32, NodeState>,
    focus: Option<u32>,
    engine: &GlassEngine,
    ctx: &GlassContext,
    env: &crate::environment::Environment,
    overlays: &[OverlayRoot],
    rects: &[Rect],
    overlay_anims: &HashMap<(u32, u8), glass_core::SpringValue>,
    exiting_overlays: &[ExitingOverlay],
    viewport: (f32, f32),
    menu_hover: Option<(usize, usize)>,
    menu_cursor: Option<(usize, usize)>,
    alert_focus: Option<usize>,
    external_menu: bool,
    measure: &dyn crate::layout::TextMeasure,
    start_index: usize,
) {
    // Exiting runtime-drawn overlays fade/scale out underneath any newly opened live overlay.
    if start_index == 0 {
        for eo in exiting_overlays {
            let t = eo.progress.value.clamp(0.0, 1.0);
            if t <= 0.01 {
                continue;
            }
            let local_ctx;
            let ctx: &GlassContext = match eo.dark {
                Some(d) if d != ctx.is_dark => {
                    local_ctx = resolve_dark_ctx(ctx, d);
                    &local_ctx
                }
                _ => ctx,
            };
            match &eo.kind {
                OverlayKind::Menu { items, .. } if !external_menu => {
                    let r = animated_overlay_rect(eo.rect, t, 6.0);
                    render_menu(engine, ctx, r, items, usize::MAX, None, None, t);
                }
                OverlayKind::Menu { .. } => {}
                OverlayKind::Alert { options, .. } => {
                    let scrim = sheet_scrim_color(ctx.is_dark);
                    draw_solid_block(
                        engine,
                        Rect::new(0.0, 0.0, viewport.0.max(0.0), viewport.1.max(0.0)),
                        Some(scrim),
                        0.0,
                        None,
                        t,
                    );
                    let r = animated_overlay_rect(eo.rect, t, 6.0);
                    render_alert(engine, ctx, r, options, None, measure, t);
                }
                OverlayKind::ActionSheet { options, .. } => {
                    let scrim = sheet_scrim_color(ctx.is_dark);
                    draw_solid_block(
                        engine,
                        Rect::new(0.0, 0.0, viewport.0.max(0.0), viewport.1.max(0.0)),
                        Some(scrim),
                        0.0,
                        None,
                        t,
                    );
                    let r = animated_overlay_rect(eo.rect, t, 18.0);
                    render_action_sheet(engine, ctx, r, options, None, measure, t);
                }
                _ => {}
            }
        }
    }

    for (oi, ov) in overlays.iter().enumerate().skip(start_index) {
        let rect = rects.get(oi).copied().unwrap_or_default();
        let t = runtime_overlay_tag(&ov.kind)
            .and_then(|tag| nodes.get(ov.anchor).map(|n| (n.id, tag)))
            .and_then(|k| overlay_anims.get(&k))
            .map(|s| s.value.clamp(0.0, 1.0))
            .unwrap_or(1.0);
        // An overlay attached to a `.dark(bool)` node (or carrying `.dark(bool)` on its own root)
        // resolves its own materials locally.
        let root_dark = ov.root.and_then(|r| nodes.get(r)).and_then(|n| n.el.props.dark);
        let eff_dark = root_dark.or(ov.dark).unwrap_or(ctx.is_dark);
        let local_ctx;
        let ctx: &GlassContext = if eff_dark != ctx.is_dark {
            local_ctx = resolve_dark_ctx(ctx, eff_dark);
            &local_ctx
        } else {
            ctx
        };
        match &ov.kind {
            OverlayKind::Sheet { .. } => {
                let anim_t = t.clamp(0.0, 1.0);
                let fade = ov
                    .root
                    .and_then(|r| states.get(&nodes[r].id))
                    .map(|s| s.eff_opacity)
                    .unwrap_or(1.0)
                    * anim_t;
                let scrim = sheet_scrim_color(ctx.is_dark);
                draw_solid_block(
                    engine,
                    Rect::new(0.0, 0.0, viewport.0.max(0.0), viewport.1.max(0.0)),
                    Some(scrim),
                    0.0,
                    None,
                    fade,
                );
                let mut live_ctx =
                    GlassContext::from_backbuffer(engine, ctx.theme, ctx.is_dark, ctx.accent);
                live_ctx.contrast = ctx.contrast;
                if let Some(root) = ov.root {
                    let mut saved = Vec::new();
                    if anim_t < 0.999 {
                        let slide_y = (1.0 - anim_t) * 28.0;
                        apply_overlay_anim(nodes, states, root, anim_t, slide_y, &mut saved);
                    }
                    render_node(nodes, states, focus, engine, &live_ctx, env, root, None);
                    if !saved.is_empty() {
                        restore_overlay_anim(states, saved);
                    }
                }
            }
            OverlayKind::FullScreenCover { .. } => {
                let anim_t = t.clamp(0.0, 1.0);
                let fade = ov
                    .root
                    .and_then(|r| states.get(&nodes[r].id))
                    .map(|s| s.eff_opacity)
                    .unwrap_or(1.0)
                    * anim_t;
                let bg = ctx.theme.window_bg(ctx.is_dark);
                draw_solid_block(
                    engine,
                    Rect::new(0.0, 0.0, viewport.0.max(0.0), viewport.1.max(0.0)),
                    Some(bg),
                    0.0,
                    None,
                    fade,
                );
                if let Some(root) = ov.root {
                    let mut saved = Vec::new();
                    if anim_t < 0.999 {
                        let slide_y = (1.0 - anim_t) * (viewport.1 * 0.14).clamp(48.0, 120.0);
                        apply_overlay_anim(nodes, states, root, anim_t, slide_y, &mut saved);
                    }
                    // Layered backdrop capture for `FullScreenCover`:
                    // When the cover root is a `zstack([bg_layer, foreground...])`, paint the
                    // background layer first, snapshot + blur the backbuffer once, and hand the
                    // refreshed `GlassContext` to every foreground glass button / panel / slider.
                    if matches!(
                        nodes[root].el.kind,
                        ElementKind::Stack(crate::element::StackDir::Z)
                    ) && nodes[root].children.len() >= 2
                    {
                        let root_children = &nodes[root].children;
                        if let Some(bg_prop) = &nodes[root].el.props.background {
                            if let Some(st) = states.get(&nodes[root].id) {
                                draw_solid_block(
                                    engine,
                                    st.visual,
                                    Some(bg_prop.color),
                                    bg_prop.radius,
                                    bg_prop.stroke,
                                    st.eff_opacity,
                                );
                            }
                        }
                        render_node(nodes, states, focus, engine, ctx, env, root_children[0], None);
                        let mut live_ctx =
                            GlassContext::from_backbuffer(engine, ctx.theme, ctx.is_dark, ctx.accent);
                        live_ctx.contrast = ctx.contrast;
                        for &c in &root_children[1..] {
                            render_node(nodes, states, focus, engine, &live_ctx, env, c, None);
                        }
                    } else {
                        let mut live_ctx =
                            GlassContext::from_backbuffer(engine, ctx.theme, ctx.is_dark, ctx.accent);
                        live_ctx.contrast = ctx.contrast;
                        render_node(nodes, states, focus, engine, &live_ctx, env, root, None);
                    }
                    if !saved.is_empty() {
                        restore_overlay_anim(states, saved);
                    }
                }
            }
            OverlayKind::Menu { items, .. } => {
                if !external_menu {
                    let mut live_ctx =
                        GlassContext::from_backbuffer(engine, ctx.theme, ctx.is_dark, ctx.accent);
                    live_ctx.contrast = ctx.contrast;
                    let r = animated_overlay_rect(rect, t, 6.0);
                    render_menu(engine, &live_ctx, r, items, oi, menu_hover, menu_cursor, t);
                }
            }
            OverlayKind::Alert { options, .. } => {
                let scrim = sheet_scrim_color(ctx.is_dark);
                draw_solid_block(
                    engine,
                    Rect::new(0.0, 0.0, viewport.0.max(0.0), viewport.1.max(0.0)),
                    Some(scrim),
                    0.0,
                    None,
                    t,
                );
                let mut live_ctx =
                    GlassContext::from_backbuffer(engine, ctx.theme, ctx.is_dark, ctx.accent);
                live_ctx.contrast = ctx.contrast;
                let r = animated_overlay_rect(rect, t, 6.0);
                render_alert(engine, &live_ctx, r, options, alert_focus, measure, t);
            }
            OverlayKind::ActionSheet { options, .. } => {
                let scrim = sheet_scrim_color(ctx.is_dark);
                draw_solid_block(
                    engine,
                    Rect::new(0.0, 0.0, viewport.0.max(0.0), viewport.1.max(0.0)),
                    Some(scrim),
                    0.0,
                    None,
                    t,
                );
                let mut live_ctx =
                    GlassContext::from_backbuffer(engine, ctx.theme, ctx.is_dark, ctx.accent);
                live_ctx.contrast = ctx.contrast;
                let r = animated_overlay_rect(rect, t, 18.0);
                render_action_sheet(engine, &live_ctx, r, options, alert_focus, measure, t);
            }
            OverlayKind::Popover { .. } => {
                if let Some(root) = ov.root {
                    let mut live_ctx =
                        GlassContext::from_backbuffer(engine, ctx.theme, ctx.is_dark, ctx.accent);
                    live_ctx.contrast = ctx.contrast;
                    render_node(nodes, states, focus, engine, &live_ctx, env, root, None);
                }
            }
            OverlayKind::Overlay { .. } => {
                if let Some(root) = ov.root {
                    render_node(nodes, states, focus, engine, ctx, env, root, None);
                }
            }
        }
    }
}

/// Paints an `.alert(..)` dialog: viewport scrim (drawn by the caller region = full
/// viewport), centered glass panel with title, optional wrapped message and the button row
/// (Cancel neutral left, Destructive warning-red, Default accent prominent; the focused
/// button, initially the default one, gets an accent focus ring).
fn render_alert(
    engine: &GlassEngine,
    ctx: &GlassContext,
    panel: Rect,
    options: &crate::element::AlertOptions,
    alert_focus: Option<usize>,
    measure: &dyn crate::layout::TextMeasure,
    alpha: f32,
) {
    use crate::element::AlertButtonStyle;
    let alpha = alpha.clamp(0.0, 1.0);
    if panel.w <= 0.0 || panel.h <= 0.0 || alpha <= 0.01 {
        return;
    }
    let buttons = crate::layout::alert_display_buttons(options);
    let layout = crate::layout::alert_button_layout(panel, &buttons, measure);
    let opts = GlassPanelOptions::default()
        .role(GlassSurfaceRole::Popover)
        .radius(16.0)
        .show_shadow(true)
        .opacity(alpha)
        .padding(0.0);
    let title_rect = Rect::new(
        panel.x + crate::layout::ALERT_PAD,
        panel.y + crate::layout::ALERT_PAD,
        (panel.w - crate::layout::ALERT_PAD * 2.0).max(1.0),
        20.0,
    );
    GlassPanel::draw(engine, ctx, panel, opts, |engine, pctx, _| {
        d2d_session(engine, |e| {
            // Title (15dp SemiBold, primary) — wraps within the padded width.
            let tw = measure
                .measure(&crate::layout::TextRequest {
                    text: &options.title,
                    size: crate::layout::alert_title_size(),
                    weight: FontWeight::SemiBold,
                    wrap: true,
                    max_width: title_rect.w,
                })
                .height
                .max(20.0);
            let title_c = pctx.txt_primary();
            Text::new(options.title.clone())
                .size(crate::layout::alert_title_size())
                .weight(FontWeight::SemiBold)
                .color(title_c.with_alpha(title_c.a * alpha))
                .wrap(true)
                .top()
                .draw(e, title_rect);
            // Secondary message under the title.
            if let Some(msg) = options.message.as_deref().filter(|m| !m.is_empty()) {
                let m_rect = Rect::new(
                    title_rect.x,
                    title_rect.y + tw + crate::layout::ALERT_TITLE_GAP,
                    title_rect.w,
                    200.0,
                );
                let msg_c = pctx.txt_secondary();
                Text::new(msg)
                    .size(crate::layout::alert_message_size())
                    .color(msg_c.with_alpha(msg_c.a * alpha))
                    .wrap(true)
                    .top()
                    .draw(e, m_rect);
            }
        });
        // Buttons: macOS alert style, drawn with the same glass button component.
        for (bi, r) in &layout {
            let b = &buttons[*bi];
            let style = match b.style {
                AlertButtonStyle::Default => glass_ui::GlassButtonStyle::Prominent,
                AlertButtonStyle::Cancel => glass_ui::GlassButtonStyle::Glass,
                AlertButtonStyle::Destructive => glass_ui::GlassButtonStyle::Destructive,
            };
            let focused = alert_focus == Some(*bi);
            let bopts = ButtonOptions::new(&b.label)
                .style(style)
                .hovered(focused)
                .enabled(true)
                .opacity(alpha)
                .content_align(ButtonContentAlign::Center);
            let _ = GlassButton::draw_with(engine, pctx, *r, bopts);
            if focused {
                d2d_session(engine, |e| {
                    stroke_rrect(
                        e,
                        Rect::new(r.x - 2.5, r.y - 2.5, r.w + 5.0, r.h + 5.0),
                        (r.h.min(r.w) * 0.5) + 2.0,
                        pctx.accent.with_alpha(0.55 * alpha),
                        1.6,
                    );
                });
            }
        }
    });
}

/// Paints an `.action_sheet(..)`: bottom-centered glass panel with title, optional wrapped
/// message and a vertical stack of full-width buttons (non-Cancel first, Cancel group
/// separated at the bottom; focused button gets an accent ring).
fn render_action_sheet(
    engine: &GlassEngine,
    ctx: &GlassContext,
    panel: Rect,
    options: &crate::element::AlertOptions,
    alert_focus: Option<usize>,
    measure: &dyn crate::layout::TextMeasure,
    alpha: f32,
) {
    use crate::element::AlertButtonStyle;
    let alpha = alpha.clamp(0.0, 1.0);
    if panel.w <= 0.0 || panel.h <= 0.0 || alpha <= 0.01 {
        return;
    }
    let buttons = crate::layout::alert_display_buttons(options);
    let layout = crate::layout::action_sheet_button_layout(panel, options, measure);
    let (title_rect, msg_rect) = crate::layout::action_sheet_header_rects(panel, options, measure);
    let opts = GlassPanelOptions::default()
        .role(GlassSurfaceRole::Popover)
        .radius(20.0)
        .show_shadow(true)
        .opacity(alpha)
        .padding(0.0);
    GlassPanel::draw(engine, ctx, panel, opts, |engine, pctx, _| {
        d2d_session(engine, |e| {
            let title_c = pctx.txt_primary();
            Text::new(options.title.clone())
                .size(crate::layout::alert_title_size())
                .weight(FontWeight::SemiBold)
                .color(title_c.with_alpha(title_c.a * alpha))
                .wrap(true)
                .centered()
                .draw(e, title_rect);
            if let (Some(msg), Some(mr)) =
                (options.message.as_deref().filter(|m| !m.is_empty()), msg_rect)
            {
                let msg_c = pctx.txt_secondary();
                Text::new(msg)
                    .size(crate::layout::alert_message_size())
                    .color(msg_c.with_alpha(msg_c.a * alpha))
                    .wrap(true)
                    .centered()
                    .draw(e, mr);
            }
        });
        for (bi, r) in &layout {
            let b = &buttons[*bi];
            let style = match b.style {
                AlertButtonStyle::Default => glass_ui::GlassButtonStyle::Prominent,
                AlertButtonStyle::Cancel => glass_ui::GlassButtonStyle::Glass,
                AlertButtonStyle::Destructive => glass_ui::GlassButtonStyle::Destructive,
            };
            let focused = alert_focus == Some(*bi);
            let bopts = ButtonOptions::new(&b.label)
                .style(style)
                .hovered(focused)
                .enabled(true)
                .opacity(alpha)
                .content_align(ButtonContentAlign::Center);
            let _ = GlassButton::draw_with(engine, pctx, *r, bopts);
            if focused {
                d2d_session(engine, |e| {
                    stroke_rrect(
                        e,
                        Rect::new(r.x - 2.5, r.y - 2.5, r.w + 5.0, r.h + 5.0),
                        12.0,
                        pctx.accent.with_alpha(0.55 * alpha),
                        1.6,
                    );
                });
            }
        }
    });
}

/// Runtime-drawn context menu: a glass `ContextMenu` panel with 32dp rows, accent-tinted
/// selected row + checkmark, subtle hover / keyboard-cursor highlight.
#[allow(clippy::too_many_arguments)]
fn render_menu(
    engine: &GlassEngine,
    ctx: &GlassContext,
    rect: Rect,
    items: &[crate::element::MenuItem],
    oi: usize,
    menu_hover: Option<(usize, usize)>,
    menu_cursor: Option<(usize, usize)>,
    alpha: f32,
) {
    let alpha = alpha.clamp(0.0, 1.0);
    if items.is_empty() || rect.w <= 0.0 || rect.h <= 0.0 || alpha <= 0.01 {
        return;
    }
    let rows = menu_row_rects(rect, items);
    let cols = menu_columns(&crate::layout::EngineTextMeasure::new(engine), items);
    let opts = GlassPanelOptions::default()
        .role(GlassSurfaceRole::ContextMenu)
        .radius(12.0)
        .show_shadow(true)
        .opacity(alpha)
        .padding(0.0);
    let subtle = if ctx.is_dark {
        ColorF::rgba(1.0, 1.0, 1.0, 0.10 * alpha)
    } else {
        ColorF::rgba(0.0, 0.0, 0.0, 0.06 * alpha)
    };
    GlassPanel::draw(engine, ctx, rect, opts, |engine, mctx, _| {
        d2d_session(engine, |e| {
            for (i, item) in items.iter().enumerate() {
                let Some(row) = rows.get(i).copied() else {
                    continue;
                };
                if item.separator {
                    // Hairline divider inset from both ends of the row.
                    let sep = mctx.separator();
                    fill_rect(
                        e,
                        Rect::new(
                            row.x + 8.0,
                            row.center_y() - 0.5,
                            (row.w - 16.0).max(0.0),
                            1.0,
                        ),
                        sep.with_alpha(sep.a * alpha),
                    );
                    continue;
                }
                let hot = !item.disabled
                    && (menu_hover == Some((oi, i)) || menu_cursor == Some((oi, i)));
                if item.selected {
                    fill_rrect(
                        e,
                        row,
                        7.0,
                        mctx.accent
                            .with_alpha((if item.disabled { 0.08 } else { 0.16 }) * alpha),
                    );
                } else if hot {
                    fill_rrect(e, row, 7.0, subtle);
                }
                let color = if item.disabled {
                    mctx.txt_secondary().with_alpha(0.55 * alpha)
                } else if item.selected {
                    mctx.accent.with_alpha(mctx.accent.a * alpha)
                } else {
                    let p = mctx.txt_primary();
                    p.with_alpha(p.a * alpha)
                };
                // The row already carries MENU_PAD on its right edge, so the label only needs
                // the remainder of the panel inset reserved.
                let right_reserve = cols.shortcut_gap
                    + cols.shortcut_w
                    + (crate::layout::MENU_INSET - crate::layout::MENU_PAD).max(0.0);
                let label_rect = Rect::new(
                    row.x + cols.label_x,
                    row.y,
                    (row.w - cols.label_x - right_reserve).max(0.0),
                    row.h,
                );
                Text::new(item.label.clone())
                    .size(menu_font_size())
                    .color(color)
                    .truncate(true)
                    .draw(e, label_rect);
                // Checkmark in the left gutter (only the gutter exists when a row is selected).
                if item.selected {
                    let check_color = if item.disabled {
                        mctx.txt_secondary().with_alpha(0.6 * alpha)
                    } else {
                        mctx.accent.with_alpha(mctx.accent.a * alpha)
                    };
                    if let Ok(brush) = e.brush(check_color) {
                        draw_icon(
                            &e.d2d_dc,
                            &e.d2d_factory,
                            Icon::Check,
                            row.x + MENU_INSET + cols.check_w * 0.5,
                            row.center_y(),
                            13.0,
                            1.9,
                            &brush,
                        );
                    }
                }
                // Leading icon in the icon column.
                if let Some(icon) = item.icon {
                    let icon_color = if item.disabled {
                        mctx.txt_secondary().with_alpha(0.5 * alpha)
                    } else if item.selected {
                        mctx.accent.with_alpha(mctx.accent.a * alpha)
                    } else {
                        let p = mctx.txt_primary();
                        p.with_alpha(p.a * alpha)
                    };
                    if let Ok(brush) = e.brush(icon_color) {
                        draw_icon(
                            &e.d2d_dc,
                            &e.d2d_factory,
                            icon,
                            row.x + MENU_INSET + cols.check_w + 9.0,
                            row.center_y(),
                            menu_icon_size(),
                            1.7,
                            &brush,
                        );
                    }
                }
                // Right-aligned grey shortcut / hint column.
                if let Some(shortcut) = &item.shortcut {
                    if !shortcut.is_empty() && cols.shortcut_w > 0.0 {
                        let scolor = if item.disabled {
                            mctx.txt_secondary().with_alpha(0.4 * alpha)
                        } else {
                            mctx.txt_secondary().with_alpha(0.85 * alpha)
                        };
                        let srect = Rect::new(
                            row.right() - MENU_INSET - cols.shortcut_w,
                            row.y,
                            cols.shortcut_w,
                            row.h,
                        );
                        Text::new(shortcut.clone())
                            .size(menu_shortcut_size())
                            .color(scolor)
                            .trailing()
                            .truncate(true)
                            .draw(e, srect);
                    }
                }
            }
        });
    });
}

/// Shared Direct2D menu-item renderer for OS-level floating `SmoothGlassPopup` windows.
/// Uses the exact same row geometry, columns, icons, checkmarks and shortcut styling as
/// [`render_menu`], so out-of-window menus match in-window menus pixel-for-pixel.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_menu_items_raw(
    dc: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    dwrite: &IDWriteFactory,
    rect: Rect,
    items: &[crate::element::MenuItem],
    cols: crate::layout::MenuColumns,
    hovered_item_idx: Option<usize>,
    theme: &glass_core::ThemeConfig,
    is_dark: bool,
) {
    if items.is_empty() || rect.w <= 0.0 || rect.h <= 0.0 {
        return;
    }
    let rows = menu_row_rects(rect, items);
    let accent = theme.accent_color();
    let txt_primary = theme.text_primary(is_dark);
    let txt_secondary = theme.text_secondary(is_dark);
    let separator = theme.separator(is_dark);
    let subtle = if is_dark {
        ColorF::rgba(1.0, 1.0, 1.0, 0.10)
    } else {
        ColorF::rgba(0.0, 0.0, 0.0, 0.06)
    };
    let right_reserve = cols.shortcut_gap
        + cols.shortcut_w
        + (crate::layout::MENU_INSET - crate::layout::MENU_PAD).max(0.0);

    for (i, item) in items.iter().enumerate() {
        let Some(row) = rows.get(i).copied() else {
            continue;
        };
        if item.separator {
            raw_fill_rect(
                dc,
                Rect::new(
                    row.x + 8.0,
                    row.center_y() - 0.5,
                    (row.w - 16.0).max(0.0),
                    1.0,
                ),
                separator,
            );
            continue;
        }
        let hot = !item.disabled && hovered_item_idx == Some(i);
        if item.selected {
            raw_fill_rrect(
                dc,
                row,
                7.0,
                accent.with_alpha(if item.disabled { 0.08 } else { 0.16 }),
            );
        } else if hot {
            raw_fill_rrect(dc, row, 7.0, subtle);
        }
        let color = if item.disabled {
            txt_secondary.with_alpha(0.55)
        } else if item.selected {
            accent
        } else {
            txt_primary
        };
        let label_rect = Rect::new(
            row.x + cols.label_x,
            row.y,
            (row.w - cols.label_x - right_reserve).max(0.0),
            row.h,
        );
        raw_draw_text(
            dc,
            dwrite,
            &item.label,
            label_rect,
            menu_font_size(),
            DWRITE_FONT_WEIGHT_REGULAR,
            color,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        );
        if item.selected {
            let check_color = if item.disabled {
                txt_secondary.with_alpha(0.6)
            } else {
                accent
            };
            if let Some(brush) = raw_brush(dc, check_color) {
                draw_icon(
                    dc,
                    factory,
                    Icon::Check,
                    row.x + MENU_INSET + cols.check_w * 0.5,
                    row.center_y(),
                    13.0,
                    1.9,
                    &brush,
                );
            }
        }
        if let Some(icon) = item.icon {
            let icon_color = if item.disabled {
                txt_secondary.with_alpha(0.5)
            } else if item.selected {
                accent
            } else {
                txt_primary
            };
            if let Some(brush) = raw_brush(dc, icon_color) {
                draw_icon(
                    dc,
                    factory,
                    icon,
                    row.x + MENU_INSET + cols.check_w + 9.0,
                    row.center_y(),
                    menu_icon_size(),
                    1.7,
                    &brush,
                );
            }
        }
        if let Some(shortcut) = &item.shortcut {
            if !shortcut.is_empty() && cols.shortcut_w > 0.0 {
                let scolor = if item.disabled {
                    txt_secondary.with_alpha(0.4)
                } else {
                    txt_secondary.with_alpha(0.85)
                };
                let srect = Rect::new(
                    row.right() - MENU_INSET - cols.shortcut_w,
                    row.y,
                    cols.shortcut_w,
                    row.h,
                );
                raw_draw_text(
                    dc,
                    dwrite,
                    shortcut,
                    srect,
                    menu_shortcut_size(),
                    DWRITE_FONT_WEIGHT_REGULAR,
                    scolor,
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                );
            }
        }
    }
}

/// Shared Direct2D tooltip renderer for passive OS-level `SmoothGlassPopup` tooltips.
pub(crate) fn render_tooltip_raw(
    dc: &ID2D1DeviceContext,
    dwrite: &IDWriteFactory,
    rect: Rect,
    text: &str,
    theme: &glass_core::ThemeConfig,
    is_dark: bool,
) {
    if text.is_empty() || rect.w <= 0.0 || rect.h <= 0.0 {
        return;
    }
    let color = theme.text_primary(is_dark);
    raw_draw_text(
        dc,
        dwrite,
        text,
        rect,
        glass_core::TypeScale::caption_dp(),
        DWRITE_FONT_WEIGHT_SEMI_BOLD,
        color,
        DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    );
}

/// Hover tooltip: small dark capsule below the anchor (flips above when out of room).
fn render_tooltip(
    engine: &GlassEngine,
    viewport: (f32, f32),
    tooltip: Option<&(Rect, String)>,
    ctx: &GlassContext,
) {
    let Some((anchor, text)) = tooltip else {
        return;
    };
    if text.is_empty() {
        return;
    }
    let (vw, vh) = (viewport.0.max(0.0), viewport.1.max(0.0));
    let tw = measure_text_weighted(engine, text, 1.0e6, 11.0, FontWeight::Medium, false).width;
    let w = tw + 16.0;
    let h = 24.0;
    let x = (anchor.x + (anchor.w - w) * 0.5).clamp(4.0, (vw - w - 4.0).max(4.0));
    let mut y = anchor.bottom() + 6.0;
    if y + h > vh - 4.0 && anchor.y - 6.0 - h >= 4.0 {
        y = anchor.y - 6.0 - h;
    }
    y = y.clamp(4.0, (vh - h - 4.0).max(4.0));
    let r = Rect::new(x, y, w, h);
    let bg = if ctx.is_dark {
        ColorF::rgba(0.20, 0.21, 0.25, 0.96)
    } else {
        ColorF::rgba(0.12, 0.13, 0.16, 0.94)
    };
    d2d_session(engine, |e| {
        fill_rrect(e, r, 7.0, bg);
        Text::new(text.as_str())
            .size(glass_core::TypeScale::caption_dp())
            .weight(FontWeight::SemiBold)
            .color(ColorF::WHITE)
            .truncate(false)
            .centered()
            .draw(e, r);
    });
}

// ------------------------------------------------------------------ toast geometry

/// Toast height (dp).
pub const TOAST_HEIGHT: f32 = 46.0;
/// Gap between the bottom edge of the viewport and the newest toast.
pub const TOAST_BOTTOM_MARGIN: f32 = 26.0;
/// Vertical gap between stacked toasts.
pub const TOAST_STACK_GAP: f32 = 8.0;
/// Message font size (dp, Medium).
pub fn toast_font_size() -> f32 {
    glass_core::TypeScale::callout_dp()
}
/// Action label font size (dp, SemiBold).
pub fn toast_action_font_size() -> f32 {
    glass_core::TypeScale::caption_dp()
}
/// Leading inset (icon centre at `TOAST_LEAD - 16`, message starts at `TOAST_LEAD`).
pub const TOAST_LEAD: f32 = 36.0;
/// Trailing inset of the pill.
pub const TOAST_TRAIL: f32 = 14.0;
/// Height of the inline action button.
pub const TOAST_ACTION_HEIGHT: f32 = 32.0;
/// Horizontal padding inside the action button.
pub const TOAST_ACTION_PAD_X: f32 = 12.0;
/// Minimum action button width.
pub const TOAST_ACTION_MIN_W: f32 = 64.0;
/// Gap between message and action button.
pub const TOAST_ACTION_GAP: f32 = 12.0;
/// Extra hit slop around the action button (makes the pill easier to hit).
pub const TOAST_ACTION_HIT_PAD: f32 = 4.0;

/// Width of a toast action button for a label measured `label_w` wide.
pub fn toast_action_width(label_w: f32) -> f32 {
    (label_w + TOAST_ACTION_PAD_X * 2.0).max(TOAST_ACTION_MIN_W)
}

/// Natural pill width: lead + message + (gap + action) + trail.
pub fn toast_content_width(text_w: f32, action_w: Option<f32>) -> f32 {
    TOAST_LEAD
        + text_w
        + action_w.map(|w| TOAST_ACTION_GAP + w).unwrap_or(0.0)
        + TOAST_TRAIL
}

/// Bottom-centre pill rect of a toast, `stack_from_bottom` places above the bottom margin
/// (0 = the newest / bottom-most toast), clamped to the viewport width minus 12dp per side.
pub fn toast_base_rect(viewport: (f32, f32), stack_from_bottom: usize, content_w: f32) -> Rect {
    let vw = viewport.0.max(0.0);
    let vh = viewport.1.max(0.0);
    let w = content_w.max(40.0).min((vw - 24.0).max(40.0));
    let bottom = vh - TOAST_BOTTOM_MARGIN - stack_from_bottom as f32 * (TOAST_HEIGHT + TOAST_STACK_GAP);
    Rect::new((vw - w) * 0.5, bottom - TOAST_HEIGHT, w, TOAST_HEIGHT)
}

/// Message text rect inside a toast pill (leaves room for the action button when present).
pub fn toast_message_rect(base: Rect, action_w: Option<f32>) -> Rect {
    let right = TOAST_TRAIL + action_w.map(|w| TOAST_ACTION_GAP + w).unwrap_or(0.0);
    Rect::new(
        base.x + TOAST_LEAD,
        base.y,
        (base.w - TOAST_LEAD - right).max(1.0),
        base.h,
    )
}

/// Action button rect inside a toast pill (vertically centred, right aligned).
pub fn toast_action_rect(base: Rect, action_w: f32) -> Rect {
    let w = action_w.min((base.w - TOAST_LEAD - TOAST_TRAIL).max(1.0));
    Rect::new(
        base.right() - TOAST_TRAIL - w,
        base.y + (base.h - TOAST_ACTION_HEIGHT) * 0.5,
        w,
        TOAST_ACTION_HEIGHT,
    )
}

/// Clickable hit rect of the action button (the button rect grown by `TOAST_ACTION_HIT_PAD`).
pub fn toast_action_hit_rect(base: Rect, action_w: f32) -> Rect {
    let r = toast_action_rect(base, action_w);
    Rect::new(
        r.x - TOAST_ACTION_HIT_PAD,
        r.y - TOAST_ACTION_HIT_PAD,
        r.w + TOAST_ACTION_HIT_PAD * 2.0,
        r.h + TOAST_ACTION_HIT_PAD * 2.0,
    )
}

/// Leading glyph of a toast kind (`Info` → Info, `Success` → Check, `Warning` → Warning).
pub fn toast_kind_icon(kind: ToastKind) -> Icon {
    match kind {
        ToastKind::Info => Icon::Info,
        ToastKind::Success => Icon::Check,
        ToastKind::Warning => Icon::Warning,
    }
}

/// Theme-aware accent colour of a toast kind's leading glyph.
pub fn toast_kind_color(kind: ToastKind, dark: bool, accent: ColorF) -> ColorF {
    match kind {
        ToastKind::Info => accent,
        ToastKind::Success => {
            if dark {
                ColorF::rgba(0.36, 0.88, 0.60, 1.0)
            } else {
                ColorF::rgba(0.08, 0.62, 0.35, 1.0)
            }
        }
        ToastKind::Warning => {
            if dark {
                ColorF::rgba(1.0, 0.76, 0.30, 1.0)
            } else {
                ColorF::rgba(0.84, 0.49, 0.04, 1.0)
            }
        }
    }
}

/// Runtime-timed toasts stacked at the bottom center (slide in + fade, fade out at the end).
/// Each toast is a glass `GlassToast` pill with a kind-coloured leading glyph (Check / Info /
/// Warning) and an optional inline action button.
fn render_toasts(
    engine: &GlassEngine,
    viewport: (f32, f32),
    toasts: &[crate::runtime::ToastState],
    ctx: &GlassContext,
) {
    if toasts.is_empty() {
        return;
    }
    for (from_bottom, t) in toasts.iter().rev().enumerate() {
        let fade_in = (t.age / TOAST_FADE).clamp(0.0, 1.0);
        let fade_out = ((t.duration - t.age) / TOAST_FADE).clamp(0.0, 1.0);
        let p = fade_in.min(fade_out).clamp(0.0, 1.0);
        if p <= 0.001 {
            continue;
        }
        let text_w = measure_text_weighted(
            engine,
            &t.text,
            1.0e6,
            toast_font_size(),
            FontWeight::Medium,
            false,
        )
        .width;
        let action = t.action.as_ref().map(|(label, _)| {
            let lw = measure_text_weighted(
                engine,
                label,
                1.0e6,
                toast_action_font_size(),
                FontWeight::SemiBold,
                false,
            )
            .width;
            (label.as_str(), toast_action_width(lw))
        });
        let action_w = action.map(|(_, w)| w);
        let content_w = toast_content_width(text_w, action_w);
        let base = toast_base_rect(viewport, from_bottom, content_w);
        let msg_rect = toast_message_rect(base, action_w);
        let action_rect = match action_w {
            Some(w) => toast_action_rect(base, w),
            None => Rect::default(),
        };
        let action_label = action.map(|(l, _)| l).unwrap_or("");
        let icon = toast_kind_icon(t.kind);
        let icon_color = toast_kind_color(t.kind, ctx.is_dark, ctx.accent);
        GlassToast::draw_with(
            engine,
            ctx,
            base,
            msg_rect,
            action_rect,
            &t.text,
            action_label,
            p,
            Some((icon, icon_color)),
        );
    }
}

// ------------------------------------------------------------------ node walk

/// Renders node `idx` and its subtree. `clip` is the clip viewport inherited from clipping
/// ancestors (`None` at the root / inside the unclipped overlay layer); see
/// [`paint_clip_for`] for how the node's own painting uses it and why containers such as
/// `Card` / `Panel` never shrink it.
#[allow(clippy::too_many_arguments)]
fn render_node(
    nodes: &[Node],
    states: &mut HashMap<u32, NodeState>,
    focus: Option<u32>,
    engine: &GlassEngine,
    ctx: &GlassContext,
    env: &crate::environment::Environment,
    idx: usize,
    clip: Option<Rect>,
) {
    let node = &nodes[idx];
    let visual = {
        let Some(st) = states.get(&node.id) else {
            return;
        };
        if st.eff_opacity <= 0.003 {
            return;
        }
        st.visual
    };
    // Viewport culling: skip nodes (and pure subtrees) completely outside the active scroll clip
    // with a generous margin for shadows / press swell. Overlays are painted in their own pass.
    if let Some(c) = clip {
        const CULL_MARGIN: f32 = 40.0;
        let outside = visual.right() < c.x - CULL_MARGIN
            || visual.x > c.right() + CULL_MARGIN
            || visual.bottom() < c.y - CULL_MARGIN
            || visual.y > c.bottom() + CULL_MARGIN;
        if outside && node.el.overlays.is_empty() && !matches!(node.el.kind, ElementKind::Scroll) {
            return;
        }
    }
    // Only this node's own drawing runs under its paint clip; children are rendered by
    // `render_node_body` with the *inherited* viewport so their own allowance is not
    // clipped away by an ancestor's smaller one.
    let paint = paint_clip_for(clip, visual);
    with_children_clip(engine, paint, || {
        render_node_body(nodes, states, focus, engine, ctx, env, idx, clip)
    });
}

/// Returns `true` when every node in subtree `idx` is a pure raw-Direct2D primitive or plain
/// container (no glass shaders, offscreen masks, clips, dark overrides, or native widgets).
/// Safe to wrap in a single backbuffer `d2d_session`, collapsing dozens of GPU BeginDraw/EndDraw
/// flushes into one.
fn is_pure_raw_subtree(nodes: &[Node], idx: usize, parent_dark: bool) -> bool {
    let node = &nodes[idx];
    if node.el.props.dark.is_some_and(|d| d != parent_dark)
        || node.el.props.environment.is_some()
        || node.el.props.clip
        || node.el.props.scroll_edge_blur
    {
        return false;
    }
    let ok = match &node.el.kind {
        ElementKind::Stack(_)
        | ElementKind::Group
        | ElementKind::Spacer
        | ElementKind::Text(_)
        | ElementKind::Icon(_)
        | ElementKind::Shape(_)
        | ElementKind::Divider(_)
        | ElementKind::Badge(_)
        | ElementKind::ListRow { .. } => true,
        ElementKind::Image(spec) => spec.spin_deg_per_sec.abs() <= 1e-3,
        _ => false,
    };
    if !ok {
        return false;
    }
    node.children
        .iter()
        .all(|&c| is_pure_raw_subtree(nodes, c, parent_dark))
}

/// Body of [`render_node`]: paints node `idx`'s surface / content and recurses into its
/// children (each child gets `clip` plus any viewport this node itself introduces).
#[allow(clippy::too_many_arguments)]
fn render_node_body(
    nodes: &[Node],
    states: &mut HashMap<u32, NodeState>,
    focus: Option<u32>,
    engine: &GlassEngine,
    ctx: &GlassContext,
    env: &crate::environment::Environment,
    idx: usize,
    clip: Option<Rect>,
) {
    let node = &nodes[idx];
    let id = node.id;
    let Some(st) = states.get(&id) else {
        return;
    };
    if st.eff_opacity <= 0.003 {
        return;
    }
    let visual = st.visual;
    let alpha = st.eff_opacity;
    let hovered = st.hovered;
    let enabled = st.eff_enabled;
    let focused = focus == Some(id);
    let kind = &node.el.kind;
    let props = &node.el.props;
    let children = &node.children;

    // `.dark(bool)` & `.environment(..)`: subtree-local appearance/tint/accessibility override.
    // The nearest ancestor's value wins; the local context re-resolves glass material, overlay
    // glass, tint, and reduced-transparency from the theme for this subtree.
    let dark_ctx;
    let dark_env_owned;
    let (ctx, env) = match props.dark {
        Some(d) if d != ctx.is_dark => {
            dark_ctx = resolve_dark_ctx(ctx, d);
            dark_env_owned = env.clone().with_dark(d);
            (&dark_ctx, &dark_env_owned)
        }
        _ => (ctx, env),
    };
    let env_theme_owned: glass_core::ThemeConfig;
    let env_ctx_owned;
    let env_owned;
    let (ctx, env) = if let Some(ref modifier) = props.environment {
        let mut local_env = env.clone();
        modifier(&mut local_env);
        let eff_dark = local_env.color.is_dark();
        let eff_accent = local_env.color.effective_tint();
        let eff_reduce =
            local_env.color.transparency == glass_core::TransparencyPreference::Reduced;
        env_theme_owned = glass_core::ThemeConfig {
            reduce_transparency: ctx.theme.reduce_transparency || eff_reduce,
            ..*ctx.theme
        };
        let app = resolve_appearance(&env_theme_owned, eff_dark, eff_accent);
        let mut c = *ctx;
        c.theme = &env_theme_owned;
        c.is_dark = app.is_dark;
        c.accent = eff_accent;
        c.contrast = local_env.color.contrast;
        c.glass = app.glass;
        c.overlay_glass = app.overlay_glass;
        c.tint = app.tint;
        env_ctx_owned = c;
        env_owned = local_env;
        (&env_ctx_owned, &env_owned)
    } else {
        (ctx, env)
    };

    // `.background(color, radius)` / `.background_stroke(color, width)`: painted under the
    // node's own content, inside the enclosing clip, before any glass pass.
    if let Some(bg) = &props.background {
        draw_solid_block(engine, visual, Some(bg.color), bg.radius, bg.stroke, alpha);
    }

    // `.standard_material(material, radius)`: Charter 10.1.A standard backdrop material,
    // strictly separated from Liquid Glass specular/refraction optics.
    if let Some((mat, mat_radius)) = props.standard_material {
        let mut mat_env = env.color;
        if ctx.theme.reduce_transparency {
            mat_env.transparency = glass_core::TransparencyPreference::Reduced;
        }
        let resolved_mat = mat.resolve(&mat_env);
        if !resolved_mat.is_reduced_transparency_fallback
            && resolved_mat.blur_dp > 0.1
            && engine.active_d2d_layer().is_none()
            && visual.w > 1.0
            && visual.h > 1.0
            && engine.blur_backbuffer_region_to_role(
                visual,
                0.0,
                resolved_mat.blur_dp * engine.dpi_scale,
                resolved_mat.saturation,
            )
        {
            engine.blit_region_to_backbuffer(&engine.pool.role_tmp, visual);
        }
        let border = if mat_env.contrast == glass_core::ContrastPreference::Increased {
            Some((mat_env.border(glass_core::BorderRole::StrongBorder), 1.25))
        } else {
            Some((mat_env.border(glass_core::BorderRole::SubtleBorder), 0.75))
        };
        draw_solid_block(
            engine,
            visual,
            Some(resolved_mat.tint_color),
            mat_radius,
            border,
            alpha,
        );
    }

    // `.scroll_edge_blur()`: composite the scroll-edge frost band (progressive blur of what is
    // beneath the bar + `TopBlurBar` veil) over this node's top band *before* the node's own
    // content, so whatever was painted earlier (the scrolling page beneath the bar in a
    // `zstack`) ends up frosted under the bar while this node's title / buttons stay crisp.
    if props.scroll_edge_blur && ctx.theme.top_blur_pyramid_enabled && visual.w > 1.0 {
        let theme = ctx.theme;
        // Prefer scroll views that overlap this bar horizontally and sit under/adjacent to it,
        // so an unrelated side-panel scroll view doesn't spuriously intensify this top bar.
        let mut overlapped = false;
        let mut scrolled_overlap = 0.0f32;
        let mut scrolled_any = 0.0f32;
        for n in nodes.iter().filter(|n| matches!(n.el.kind, ElementKind::Scroll)) {
            if let Some(st) = states.get(&n.id) {
                scrolled_any = scrolled_any.max(st.scroll.value);
                let horiz_overlap = st.visual.right() > visual.x + 1.0
                    && st.visual.x < visual.right() - 1.0;
                let beneath_bar = st.visual.y <= visual.bottom() + 24.0
                    && st.visual.bottom() > visual.y + 1.0;
                if horiz_overlap && beneath_bar {
                    overlapped = true;
                    scrolled_overlap = scrolled_overlap.max(st.scroll.value);
                }
            }
        }
        let scrolled = if overlapped {
            scrolled_overlap
        } else {
            scrolled_any
        };
        // Frost intensifies once the page scrolls (SwiftUI 27 `.scrollEdgeEffectStyle(.soft)`:
        // delicate veil at rest → full frost + subtle bottom hairline after 24 dp of scrolling).
        let scroll_t = (scrolled / 24.0).clamp(0.0, 1.0);
        let strength = (0.55 + 0.45 * scroll_t) * theme.top_blur_strength;
        let veil = ((0.68 + 0.16 * scroll_t) * theme.top_blur_veil_alpha).clamp(0.0, 1.0);
        let tint = ColorF::from_hex(theme.mask_rgb(MaskTarget::TopBlurBar, ctx.is_dark))
            .with_alpha(veil);
        let ui_scale = glass_core::ui_scale();
        // Scale the blur band height with global `ui_scale` and ensure it always covers at least
        // the bar's own height plus a soft feathered tail beneath it.
        let band_h = (theme.top_blur_height_dp * ui_scale).max(visual.h + 10.0 * ui_scale);
        let band = Rect::new(visual.x, visual.y, visual.w, band_h);
        // The pyramid must sample the backbuffer content painted so far (the scrolling page
        // already composited under the bar), not the static page backdrop — the page layer
        // only holds the window background/backdrop, so blurring it would render the band as
        // a flat opaque strip. Snapshot the backbuffer and rebuild the pyramid from it.
        if engine.build_top_blur_pyramid_from_backbuffer_band(
            theme.top_blur_radius_scale,
            band.bottom(),
        ) {
            engine.draw_top_blur_pyramid_in_rect(band, band_h, strength, tint);
        }
        if scrolled > 1.0 {
            let line_a = (if ctx.is_dark { 0.10 } else { 0.07 }) * scroll_t;
            let line_col = if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, line_a)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, line_a)
            };
            let line_y = visual.bottom();
            d2d_session(engine, |e| {
                fill_rect(e, Rect::new(visual.x, line_y, visual.w, 1.0), line_col);
            });
        }
    }

    match kind {
        ElementKind::Stack(_)
        | ElementKind::Grid { .. }
        | ElementKind::Wrap
        | ElementKind::CustomLayout(_)
        | ElementKind::Group => {
            // `.clip(true)` on a stack clips its subtree to the stack's visual rect (an
            // explicit clip stays strict). Plain stacks never clip: children keep the
            // inherited viewport and paint their own growth (`paint_clip_for`).
            let child_clip = if props.clip {
                intersect_clip(clip, Some(visual))
            } else {
                clip
            };
            with_detached_clip(engine, || {
                // Batch contiguous runs of >= 2 pure-raw children into a single backbuffer
                // Direct2D session so headers/cards/sections flush once instead of N times.
                if engine.active_d2d_layer().is_some() || children.len() < 2 {
                    for &c in children {
                        render_node(nodes, states, focus, engine, ctx, env, c, child_clip);
                    }
                    return;
                }
                let child_clip_bleed =
                    |states: &HashMap<u32, NodeState>, c_idx: usize| -> (bool, Option<Rect>) {
                        if !is_pure_raw_subtree(nodes, c_idx, ctx.is_dark) {
                            return (false, None);
                        }
                        let Some(c_vis) = states.get(&nodes[c_idx].id).map(|s| s.visual) else {
                            return (true, child_clip);
                        };
                        (true, paint_clip_for(child_clip, c_vis))
                    };
                let mut i = 0usize;
                while i < children.len() {
                    let (raw0, clip0) = child_clip_bleed(states, children[i]);
                    if !raw0 {
                        render_node(nodes, states, focus, engine, ctx, env, children[i], child_clip);
                        i += 1;
                        continue;
                    }
                    let mut j = i + 1;
                    while j < children.len() {
                        let (rawj, clipj) = child_clip_bleed(states, children[j]);
                        if rawj && clipj == clip0 {
                            j += 1;
                        } else {
                            break;
                        }
                    }
                    if j - i >= 2 {
                        let run = &children[i..j];
                        with_children_clip(engine, clip0, || {
                            d2d_session(engine, |_| {
                                for &c in run {
                                    render_node(nodes, states, focus, engine, ctx, env, c, child_clip);
                                }
                            });
                        });
                    } else {
                        render_node(nodes, states, focus, engine, ctx, env, children[i], child_clip);
                    }
                    i = j;
                }
            });
        }
        ElementKind::ListRow { selected } => {
            let fill = if *selected {
                Some(ctx.accent.with_alpha(if ctx.is_dark {
                    if hovered { 0.28 } else { 0.22 }
                } else if hovered {
                    0.18
                } else {
                    0.13
                }))
            } else if hovered {
                Some(if ctx.is_dark {
                    ColorF::rgba(1.0, 1.0, 1.0, 0.07)
                } else {
                    ColorF::rgba(0.0, 0.0, 0.0, 0.05)
                })
            } else {
                None
            };
            let stroke = if *selected {
                Some((
                    ctx.accent.with_alpha(if ctx.is_dark { 0.45 } else { 0.28 }),
                    1.0,
                ))
            } else {
                None
            };
            if fill.is_some() || stroke.is_some() {
                draw_solid_block(engine, visual, fill, 10.0, stroke, alpha);
            }
            if focused {
                d2d_session(engine, |e| {
                    stroke_rrect(e, visual, 10.0, ctx.accent.with_alpha(0.70), 1.5);
                });
            }
            let child_clip = if props.clip {
                intersect_clip(clip, Some(visual))
            } else {
                clip
            };
            // Batch pure-raw rows (e.g. track list rows with cover/text/badges/flat icons)
            // inside one backbuffer D2D session so we flush once per row instead of 10-15x.
            let batch_raw = engine.active_d2d_layer().is_none()
                && children
                    .iter()
                    .all(|&c| is_pure_raw_subtree(nodes, c, ctx.is_dark))
                && clip.is_none_or(|c| {
                    visual.x >= c.x && visual.right() <= c.right() && visual.y >= c.y && visual.bottom() <= c.bottom()
                });
            if batch_raw {
                d2d_session(engine, |_| {
                    for &c in children {
                        render_node(nodes, states, focus, engine, ctx, env, c, child_clip);
                    }
                });
            } else {
                with_detached_clip(engine, || {
                    for &c in children {
                        render_node(nodes, states, focus, engine, ctx, env, c, child_clip);
                    }
                });
            }
            if !enabled {
                draw_disabled_veil(engine, ctx, visual, 10.0);
            }
        }
        ElementKind::Scroll => {
            // Scroll viewport: children (whose `visual` already includes the scroll offset)
            // are clipped to the Scroll node's own rect. Applies to raw content and to glass
            // controls inside the scroll alike. The scrollbar thumb is painted last, inside
            // the same viewport clip, above the content.
            let (scroll, scroll_max, scroll_x, scroll_x_max, dragging) = states
                .get(&id)
                .map(|s| {
                    (
                        s.scroll.value,
                        s.scroll_max,
                        s.scroll_x.value,
                        s.scroll_x_max,
                        s.scroll_dragging,
                    )
                })
                .unwrap_or((0.0, 0.0, 0.0, 0.0, false));
            let thumb = scrollbar_thumb(visual, visual.h + scroll_max, scroll, scroll_max);
            let h_thumb = if props.horizontal {
                h_scrollbar_thumb(visual, visual.w + scroll_x_max, scroll_x, scroll_x_max)
            } else {
                None
            };
            // Scroll viewport: the only real clip of the tree. `child_clip` is the viewport
            // intersected with any enclosing clip; every child decides its own bleed
            // (`paint_clip_for`): a child fully inside the viewport keeps its press swell /
            // shadow, a child that is crossing the edge is cut exactly at the viewport.
            let viewport = intersect_clip(clip, Some(visual));
            let fade = props.scroll_edge_fade;
            let use_fade_mask = fade > 0.5
                && engine.active_d2d_layer().is_none()
                && children
                    .iter()
                    .all(|&c| is_pure_raw_subtree(nodes, c, ctx.is_dark));
            if use_fade_mask {
                with_detached_clip(engine, || {
                    with_children_clip(engine, viewport, || {
                        d2d_session(engine, |e| {
                            vertical_fade_mask(e, visual, fade, fade, || {
                                for &c in children {
                                    render_node(nodes, states, focus, e, ctx, env, c, viewport);
                                }
                            });
                        });
                    });
                });
            } else {
                with_detached_clip(engine, || {
                    for &c in children {
                        render_node(nodes, states, focus, engine, ctx, env, c, viewport);
                    }
                });
            }
            with_children_clip(engine, Some(visual), || {
                // Overlay thumbs: the dragged one is painted thicker / stronger for feedback.
                let base_a = if ctx.is_dark { 0.34 } else { 0.30 };
                let col = if ctx.is_dark {
                    ColorF::rgba(1.0, 1.0, 1.0, if dragging { 0.62 } else { base_a })
                } else {
                    ColorF::rgba(0.0, 0.0, 0.0, if dragging { 0.56 } else { base_a })
                };
                if let Some(th) = thumb {
                    let (r, rad) = if dragging {
                        let w = th.w + 2.0;
                        (Rect::new(th.x - 2.0, th.y, w, th.h), w * 0.5)
                    } else {
                        (th, th.w * 0.5)
                    };
                    d2d_session(engine, |e| fill_rrect(e, r, rad, col));
                }
                if let Some(th) = h_thumb {
                    let (r, rad) = if dragging {
                        let h = th.h + 2.0;
                        (Rect::new(th.x, th.y - 2.0, th.w, h), h * 0.5)
                    } else {
                        (th, th.h * 0.5)
                    };
                    d2d_session(engine, |e| fill_rrect(e, r, rad, col));
                }
            });
        }
        ElementKind::Spacer => {}
        // Raw leaves (text / icon / rectangle / divider / badge): shared with the page-layer
        // backdrop painter via `paint_raw_leaf`, inside a nested backbuffer D2D session.
        ElementKind::Text(_)
        | ElementKind::Icon(_)
        | ElementKind::Shape(_)
        | ElementKind::Divider(_)
        | ElementKind::Badge(_) => {
            let paint = RawPaint {
                theme: ctx.theme,
                dark: ctx.is_dark,
                accent: ctx.accent,
            };
            d2d_session(engine, |e| {
                let _ = paint_raw_leaf(e, &paint, kind, visual, alpha);
            });
        }
        ElementKind::Image(spec) => {
            let spin_deg = match states.get(&id).map(|s| &s.widget) {
                Some(WidgetState::ImageSpin { angle_deg, .. }) => *angle_deg,
                _ => 0.0,
            };
            d2d_session(engine, |e| {
                paint_image_bgra(e, spec, visual, alpha, spec.rotation_deg + spin_deg);
            });
        }
        ElementKind::AmbientMesh(spec) => {
            let phase = match states.get(&id).map(|s| &s.widget) {
                Some(WidgetState::AmbientMesh { phase, .. }) => *phase,
                _ => 0.0,
            };
            engine.draw_ambient_mesh_dp(
                visual,
                phase,
                spec.mode,
                spec.intensity,
                alpha * spec.opacity,
                spec.colors,
            );
        }
        ElementKind::Button(spec) => {
            let press_scale = match states.get(&id).map(|s| &s.widget) {
                Some(WidgetState::Button(p)) => p.scale_for_depth(0.085),
                _ => 1.0,
            };
            let mut opts = ButtonOptions::new(&spec.label)
                .style(spec.style)
                .press_scale(press_scale)
                .hovered(hovered)
                .focused(focused)
                .enabled(enabled)
                .opacity(alpha)
                .content_align(if spec.leading {
                    ButtonContentAlign::Leading
                } else {
                    ButtonContentAlign::Center
                });
            if let Some(icon) = spec.icon {
                opts = opts.icon(icon);
            }
            if let Some(icon) = spec.trailing_icon {
                opts = opts.trailing_icon(icon);
            }
            let _ = GlassButton::draw_with(engine, ctx, visual, opts);
        }
        ElementKind::IconButton(spec) => {
            let press_scale = match states.get(&id).map(|s| &s.widget) {
                Some(WidgetState::IconButton(p)) => p.scale_for_depth(0.085),
                _ => 1.0,
            };
            let mut opts = IconButtonOptions::new(spec.icon)
                .prominent(spec.prominent)
                .hovered(hovered)
                .enabled(enabled)
                .draw_surface(spec.surface)
                .press_scale(press_scale);
            if let Some(r) = spec.radius {
                opts = opts.radius(r);
            }
            if let Some(sz) = spec.icon_size {
                opts = opts.icon_size(sz);
            }
            if let Some(c) = spec.accent {
                opts = opts.accent(c);
            }
            let _ = GlassIconButton::draw_with(engine, ctx, visual, opts);
        }
        ElementKind::Toggle { .. } => {
            if let Some(WidgetState::Toggle(t)) = states.get(&id).map(|s| &s.widget) {
                let kind_rect = Rect::new(visual.x, visual.y + (visual.h - 22.0) * 0.5, 40.0, 22.0);
                t.draw(engine, ctx, kind_rect);
            }
        }
        ElementKind::Slider { ref label, .. } => {
            if let Some(WidgetState::Slider(s)) = states.get(&id).map(|s| &s.widget) {
                let track = if label.is_some() {
                    Rect::new(visual.x, visual.y + 16.0, visual.w, 14.0)
                } else {
                    Rect::new(visual.x, visual.y + (visual.h - 14.0) * 0.5, visual.w, 14.0)
                };
                s.draw(engine, ctx, track, label.as_deref());
            }
        }
        ElementKind::Segmented {
            ref binding,
            ref labels,
        } => {
            let _ = binding;
            if let Some(WidgetState::Segmented(s)) = states.get(&id).map(|s| &s.widget) {
                let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
                let mut cells = vec![Rect::default(); refs.len()];
                s.draw(engine, ctx, visual, &refs, &mut cells);
            }
        }
        ElementKind::Picker {
            ref binding,
            ref options,
        } => {
            let n = options.len();
            let sel = if n == 0 {
                0
            } else {
                binding.get().min(n - 1)
            };
            let label = options.get(sel).map(|s| s.as_str()).unwrap_or("");
            let is_open = enabled
                && states
                    .get(&id)
                    .map(|s| s.picker_open)
                    .unwrap_or(false);
            GlassPicker::draw_trigger(engine, ctx, visual, label, is_open, hovered && enabled);
            if !enabled {
                let rad = ctx.corner_radius(GlassSurfaceRole::Chrome, visual);
                draw_disabled_veil(engine, ctx, visual, rad);
            }
        }
        ElementKind::Checkbox { ref label, .. } => {
            let checked_t = match states.get(&id).map(|s| &s.widget) {
                Some(WidgetState::Checkbox(s)) => s.value.clamp(0.0, 1.0),
                _ => 0.0,
            };
            let row_y = visual.y + (visual.h - CHECKBOX_H) * 0.5;
            let _ = GlassCheckbox::draw(
                engine,
                ctx,
                visual.x,
                row_y,
                visual.w,
                label,
                checked_t,
                hovered && enabled,
            );
            if !enabled {
                draw_disabled_veil(
                    engine,
                    ctx,
                    Rect::new(visual.x, row_y, visual.w, CHECKBOX_H),
                    6.0,
                );
            }
        }
        ElementKind::RadioGroup {
            ref binding,
            ref options,
        } => {
            let n = options.len();
            if n > 0 && visual.w > 0.0 && visual.h > 0.0 {
                let sel = binding.get().min(n - 1);
                let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
                let hover_idx = if enabled {
                    states.get(&id).and_then(|s| s.hover_pos).and_then(|(x, y)| {
                        crate::layout::radio_option_at(visual, n, props.horizontal, x, y)
                    })
                } else {
                    None
                };
                let mut cells = vec![Rect::default(); n];
                GlassRadioGroup::draw(
                    engine,
                    ctx,
                    visual.x,
                    visual.y,
                    visual.w,
                    &refs,
                    sel,
                    hover_idx,
                    props.horizontal,
                    &mut cells,
                );
                if !enabled {
                    draw_disabled_veil(engine, ctx, visual, 8.0);
                }
            }
        }
        ElementKind::Stepper {
            ref binding,
            min,
            max,
            step,
            ref label,
        } => {
            let raw = binding.get();
            let (min, max, step) = (*min, *max, *step);
            let (lo, hi) = (min.min(max), min.max(max));
            let cur = if raw.is_finite() && lo.is_finite() && hi.is_finite() {
                raw.clamp(lo, hi)
            } else if lo.is_finite() {
                lo
            } else {
                0.0
            };
            let minus_enabled = enabled && lo.is_finite() && cur > lo + 1e-6;
            let plus_enabled = enabled && hi.is_finite() && cur < hi - 1e-6;
            let (pressed_side, press_scale) = match states.get(&id) {
                Some(s) => {
                    let ps = if enabled { s.stepper_press } else { None };
                    let scale = match &s.widget {
                        WidgetState::Stepper(p) if ps.is_some() => p.scale_for_depth(0.07),
                        _ => 1.0,
                    };
                    (ps, scale)
                }
                None => (None, 1.0),
            };
            let text = crate::layout::stepper_text(cur, step, label.as_deref());
            let _ = GlassStepper::draw(
                engine,
                ctx,
                visual,
                &text,
                minus_enabled,
                plus_enabled,
                pressed_side,
                press_scale,
            );
            if !enabled {
                draw_disabled_veil(engine, ctx, visual, 14.0);
            }
        }
        ElementKind::Progress { ref label, .. } => {
            let v = progress_value_of(states, id);
            let pct = format!("{:.0}%", v * 100.0);
            let (track, lbl) = match label.as_deref().filter(|l| !l.is_empty()) {
                Some(l) => (
                    Rect::new(
                        visual.x,
                        visual.y + PROGRESS_LABEL_ROW,
                        visual.w,
                        (visual.h - PROGRESS_LABEL_ROW).max(1.0),
                    ),
                    Some((l, pct.as_str())),
                ),
                None => (visual, None),
            };
            GlassProgressView::draw_linear(engine, ctx, track, Some(v), 0.0, lbl);
            if !enabled {
                draw_disabled_veil(engine, ctx, visual, 6.0);
            }
        }
        ElementKind::ProgressRing { .. } => {
            let v = progress_value_of(states, id);
            let side = visual.w.min(visual.h);
            if side > 0.0 {
                let stroke_w = (side * 0.13).clamp(3.0, 7.0);
                let radius = ((side - stroke_w) * 0.5 - 1.0).max(1.0);
                GlassProgressView::draw_ring(
                    engine,
                    ctx,
                    visual.center_x(),
                    visual.center_y(),
                    radius,
                    stroke_w,
                    Some(v),
                    0.0,
                );
                if !enabled {
                    draw_disabled_veil(engine, ctx, visual, side * 0.5);
                }
            }
        }
        ElementKind::Gauge { value, ref label } => {
            let v = crate::layout::unit_value(*value);
            let (cx, cy, radius) = crate::layout::gauge_metrics(visual);
            let value_label = format!("{:.0}%", v * 100.0);
            let caption = label.as_deref().unwrap_or("");
            GlassGauge::draw(engine, ctx, cx, cy, radius, v, &value_label, caption);
            if !enabled {
                draw_disabled_veil(engine, ctx, visual, 14.0);
            }
        }
        ElementKind::BarChart {
            ref values,
            color,
            ref options,
        } => {
            let col = color.unwrap_or(ctx.accent);
            let hover_pos = states.get(&id).filter(|s| s.hovered).and_then(|s| s.hover_pos);
            let top_pad = if options.show_legend { 20.0 } else { 0.0 };
            let left_gutter = if options.show_axes { 36.0 } else { 0.0 };
            let bot_gutter = if !options.x_labels.is_empty() { 18.0 } else { 0.0 };
            let plot = Rect::new(
                visual.x + left_gutter,
                visual.y + top_pad,
                (visual.w - left_gutter).max(0.0),
                (visual.h - top_pad - bot_gutter).max(0.0),
            );
            d2d_session(engine, |e| {
                if options.show_legend {
                    let labels: Vec<String> = if !options.legend.is_empty() {
                        options.legend.clone()
                    } else {
                        vec!["Series".to_string()]
                    };
                    let pal = chart_palette(ctx.accent, *color);
                    draw_chart_legend_strip(
                        e,
                        ctx,
                        Rect::new(visual.x, visual.y, visual.w, 18.0),
                        &labels,
                        &pal,
                        false,
                        None,
                    );
                }
                if options.show_axes {
                    let mut lo = 0.0f32;
                    let mut hi = 0.0f32;
                    for &v in values {
                        if v.is_finite() {
                            lo = lo.min(v);
                            hi = hi.max(v);
                        }
                    }
                    if (hi - lo).abs() < 1e-4 {
                        hi = 1.0;
                    }
                    draw_chart_axes(e, ctx, plot, left_gutter, lo, hi, options.unit.as_deref());
                }
                GlassBarChart::draw_signed(e, ctx, plot, values, Some(col));
                if !options.x_labels.is_empty() {
                    draw_chart_x_labels(e, ctx, plot, &options.x_labels, values.len(), true);
                }
                if let Some((hx, hy)) = hover_pos {
                    if !values.is_empty()
                        && plot.w > 0.0
                        && plot.h > 0.0
                        && hx >= plot.x
                        && hx <= plot.right()
                        && hy >= plot.y
                        && hy <= plot.bottom()
                    {
                        let gap = 5.0;
                        let n = values.len();
                        let bw = ((plot.w - gap * n.saturating_sub(1) as f32) / n as f32).max(3.0);
                        let slot = bw + gap;
                        let idx = (((hx - plot.x) / slot).floor() as usize).min(n - 1);
                        let bx = plot.x + idx as f32 * slot;
                        let highlight_bg = if ctx.is_dark {
                            ColorF::rgba(1.0, 1.0, 1.0, 0.07)
                        } else {
                            ColorF::rgba(0.0, 0.0, 0.0, 0.05)
                        };
                        fill_rrect(e, Rect::new(bx - 1.0, plot.y, bw + 2.0, plot.h), 4.0, highlight_bg);
                        let val = values[idx];
                        let num = format_chart_num(val, options.unit.as_deref());
                        let tip = match options.x_labels.get(idx).filter(|s| !s.is_empty()) {
                            Some(lbl) => format!("{lbl}: {num}"),
                            None => num,
                        };
                        draw_chart_tooltip(e, ctx, bx + bw * 0.5, plot.y + 24.0, visual, &tip);
                    }
                }
            });
            if !enabled {
                draw_disabled_veil(engine, ctx, visual, 8.0);
            }
        }
        ElementKind::AreaChart {
            ref values,
            color,
            ref options,
        } => {
            let vals = chart_series(values, true);
            let col = color.unwrap_or(ctx.accent);
            let hover_pos = states.get(&id).filter(|s| s.hovered).and_then(|s| s.hover_pos);
            let top_pad = if options.show_legend { 20.0 } else { 0.0 };
            let left_gutter = if options.show_axes { 36.0 } else { 0.0 };
            let bot_gutter = if !options.x_labels.is_empty() { 18.0 } else { 0.0 };
            let plot = Rect::new(
                visual.x + left_gutter,
                visual.y + top_pad,
                (visual.w - left_gutter).max(0.0),
                (visual.h - top_pad - bot_gutter).max(0.0),
            );
            d2d_session(engine, |e| {
                if options.show_legend {
                    let labels: Vec<String> = if !options.legend.is_empty() {
                        options.legend.clone()
                    } else {
                        vec!["Series".to_string()]
                    };
                    let pal = chart_palette(ctx.accent, *color);
                    draw_chart_legend_strip(
                        e,
                        ctx,
                        Rect::new(visual.x, visual.y, visual.w, 18.0),
                        &labels,
                        &pal,
                        false,
                        None,
                    );
                }
                if vals.len() >= 2 && plot.w > 0.0 && plot.h > 0.0 {
                    let min_v = vals.iter().copied().fold(f32::INFINITY, f32::min);
                    let max_v = vals.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                    let span = (max_v - min_v).max(0.001);
                    if options.show_axes {
                        draw_chart_axes(
                            e,
                            ctx,
                            plot,
                            left_gutter,
                            min_v,
                            max_v,
                            options.unit.as_deref(),
                        );
                    }
                    GlassAreaChart::draw(e, ctx, plot, &vals, Some(col));
                    if !options.x_labels.is_empty() {
                        draw_chart_x_labels(e, ctx, plot, &options.x_labels, values.len(), false);
                    }
                    if let Some((hx, hy)) = hover_pos {
                        if hx >= plot.x && hx <= plot.right() && hy >= plot.y && hy <= plot.bottom() {
                            let step_x = plot.w / (vals.len() - 1) as f32;
                            let idx = (((hx - plot.x) / step_x).round() as isize)
                                .clamp(0, (vals.len() - 1) as isize) as usize;
                            let px = plot.x + idx as f32 * step_x;
                            let py = plot.bottom()
                                - ((vals[idx] - min_v) / span) * (plot.h - 4.0)
                                - 2.0;
                            let guide = col.with_alpha(0.35);
                            fill_rect(e, Rect::new(px - 0.5, plot.y, 1.0, plot.h), guide);
                            fill_rrect(e, Rect::new(px - 5.0, py - 5.0, 10.0, 10.0), 5.0, col.with_alpha(0.28));
                            fill_rrect(e, Rect::new(px - 3.0, py - 3.0, 6.0, 6.0), 3.0, col);
                            let val_idx = idx.min(values.len().saturating_sub(1));
                            let num = format_chart_num(vals[idx], options.unit.as_deref());
                            let tip = match options.x_labels.get(val_idx).filter(|s| !s.is_empty()) {
                                Some(lbl) => format!("{lbl}: {num}"),
                                None => num,
                            };
                            draw_chart_tooltip(e, ctx, px, py.min(plot.y + 30.0), visual, &tip);
                        }
                    }
                }
            });
            if !enabled {
                draw_disabled_veil(engine, ctx, visual, 8.0);
            }
        }
        ElementKind::DonutChart {
            ref values,
            color,
            ref options,
        } => {
            let palette = chart_palette(ctx.accent, *color);
            let hover_pos = states.get(&id).filter(|s| s.hovered).and_then(|s| s.hover_pos);
            let segments: Vec<(f32, ColorF)> = values
                .iter()
                .enumerate()
                .map(|(i, &v)| {
                    (
                        if v.is_finite() { v.max(0.0) } else { 0.0 },
                        palette[i % palette.len()],
                    )
                })
                .collect();
            let total: f32 = segments.iter().map(|(v, _)| *v).sum();
            let legend_labels: Vec<String> = if !options.legend.is_empty() {
                options.legend.clone()
            } else if !options.x_labels.is_empty() {
                options.x_labels.clone()
            } else {
                (0..values.len()).map(|i| format!("#{}", i + 1)).collect()
            };
            let side_legend = options.show_legend && visual.w >= visual.h + 64.0;
            let bottom_legend = options.show_legend && !side_legend;
            let donut_box = if side_legend {
                let s = visual.h;
                Rect::new(visual.x, visual.y, s, s)
            } else if bottom_legend {
                Rect::new(visual.x, visual.y, visual.w, (visual.h - 20.0).max(0.0))
            } else {
                visual
            };
            let side = donut_box.w.min(donut_box.h);
            if total > 0.0 && side > 0.0 {
                let radius = (side * 0.5 - 4.0).max(4.0);
                let thickness = (side * 0.16).clamp(6.0, 22.0);
                let (cx, cy) = (donut_box.center_x(), donut_box.center_y());
                let mut hovered_slice: Option<usize> = None;
                if let Some((hx, hy)) = hover_pos {
                    let dx = hx - cx;
                    let dy = hy - cy;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist >= (radius - thickness * 0.9).max(2.0) && dist <= radius + thickness * 0.9 {
                        let mut deg = dy.atan2(dx).to_degrees() + 90.0;
                        if deg < 0.0 {
                            deg += 360.0;
                        }
                        let mut acc = 0.0f32;
                        for (i, &(val, _)) in segments.iter().enumerate() {
                            let sweep = (val / total) * 356.0;
                            if deg >= acc && deg <= acc + sweep + 1.5 {
                                hovered_slice = Some(i);
                                break;
                            }
                            acc += sweep + 1.5;
                        }
                    } else if side_legend {
                        let lx = donut_box.right() + 10.0;
                        if hx >= lx && hx <= visual.right() {
                            let row_h = 18.0;
                            let max_rows = ((visual.h / row_h).floor() as usize).max(1);
                            let start_y = visual.y
                                + ((visual.h - (legend_labels.len().min(max_rows) as f32 * row_h))
                                    .max(0.0)
                                    * 0.5);
                            if hy >= start_y {
                                let idx = ((hy - start_y) / row_h).floor() as usize;
                                if idx < segments.len().min(max_rows) {
                                    hovered_slice = Some(idx);
                                }
                            }
                        }
                    }
                }
                d2d_session(engine, |e| {
                    let draw_segments: Vec<(f32, ColorF)> = segments
                        .iter()
                        .enumerate()
                        .map(|(i, &(v, c))| {
                            let col = match hovered_slice {
                                Some(hi) if hi != i => c.with_alpha(0.45),
                                _ => c,
                            };
                            (v, col)
                        })
                        .collect();
                    GlassDonutChart::draw(e, cx, cy, radius, thickness, &draw_segments);
                    if let Some(hi) = hovered_slice {
                        let (val, col) = segments[hi];
                        let pct = (val / total * 100.0).round();
                        let center_r = Rect::new(
                            cx - radius * 0.72,
                            cy - 18.0,
                            radius * 1.44,
                            36.0,
                        );
                        Text::new(&format!("{pct:.0}%"))
                            .size(13.0)
                            .weight(FontWeight::Bold)
                            .color(col)
                            .centered()
                            .draw(e, Rect::new(center_r.x, center_r.y, center_r.w, 19.0));
                        let sub = legend_labels
                            .get(hi)
                            .filter(|s| !s.is_empty())
                            .cloned()
                            .unwrap_or_else(|| format_chart_num(val, options.unit.as_deref()));
                        Text::new(&sub)
                            .size(9.5)
                            .weight(FontWeight::Regular)
                            .color(ctx.txt_secondary())
                            .centered()
                            .draw(e, Rect::new(center_r.x, center_r.y + 18.0, center_r.w, 15.0));
                    }
                    if side_legend {
                        let lx = donut_box.right() + 10.0;
                        draw_chart_legend_strip(
                            e,
                            ctx,
                            Rect::new(lx, visual.y, (visual.right() - lx).max(0.0), visual.h),
                            &legend_labels,
                            &palette,
                            true,
                            hovered_slice,
                        );
                    } else if bottom_legend {
                        draw_chart_legend_strip(
                            e,
                            ctx,
                            Rect::new(visual.x, donut_box.bottom() + 2.0, visual.w, 18.0),
                            &legend_labels,
                            &palette,
                            false,
                            hovered_slice,
                        );
                    }
                });
            }
            if !enabled {
                draw_disabled_veil(engine, ctx, visual, 12.0);
            }
        }
        ElementKind::Sparkline {
            ref values,
            color,
        } => {
            let vals = chart_series(values, true);
            if vals.len() >= 2 {
                let col = color.unwrap_or(ctx.accent);
                d2d_session(engine, |e| {
                    GlassSparkline::draw(e, ctx, visual, &vals, Some(col));
                });
            }
            if !enabled {
                draw_disabled_veil(engine, ctx, visual, 6.0);
            }
        }
        ElementKind::DisclosureHeader {
            ref title,
            ref binding,
        } => {
            let open = binding.get();
            let row = Rect::new(visual.x, visual.y, visual.w, visual.h.min(DISCLOSURE_HEADER_H));
            let radius = 9.0_f32.min(row.h * 0.5);
            let fill = if hovered && enabled {
                ctx.subtle_fill()
            } else if ctx.is_dark {
                ColorF::rgba(1.0, 1.0, 1.0, 0.04)
            } else {
                ColorF::rgba(0.0, 0.0, 0.0, 0.025)
            };
            let chev_col = if !enabled {
                ctx.txt_secondary().with_alpha(0.4)
            } else if open {
                ctx.accent
            } else {
                ctx.txt_secondary()
            };
            let title_col = if enabled {
                ctx.txt_primary()
            } else {
                ctx.txt_secondary().with_alpha(0.55)
            };
            let border = ctx.card_border();
            d2d_session(engine, |e| {
                fill_rrect(e, row, radius, fill);
                stroke_rrect(e, row, radius, border, 0.9);
                if let Ok(b) = e.brush(chev_col) {
                    draw_icon(
                        &e.d2d_dc,
                        &e.d2d_factory,
                        if open {
                            Icon::ChevronDown
                        } else {
                            Icon::ChevronRight
                        },
                        row.x + 14.0,
                        row.center_y(),
                        13.0,
                        1.8,
                        &b,
                    );
                }
                Text::new(title.clone())
                    .size(glass_core::TypeScale::callout_dp())
                    .weight(FontWeight::SemiBold)
                    .color(title_col)
                    .truncate(true)
                    .leading()
                    .draw(
                        e,
                        Rect::new(row.x + 28.0, row.y, (row.w - 38.0).max(0.0), row.h),
                    );
            });
        }
        ElementKind::TextInput {
            ref placeholder,
            secure,
            search,
            ..
        } => {
            let Some(st) = states.get_mut(&id) else {
                return;
            };
            let NodeState {
                widget, h_scroll, ..
            } = st;
            let h_scroll = *h_scroll;
            let WidgetState::Text(t) = widget else {
                return;
            };
            if *search {
                let _ = GlassSearchField::draw_frame(
                    engine,
                    ctx,
                    visual,
                    t,
                    placeholder,
                    focused,
                    hovered,
                );
                if !focused {
                    draw_single_line_selection(
                        engine, ctx, visual, t, true, false, h_scroll, alpha,
                    );
                }
            } else if *secure {
                if h_scroll > 0.004 {
                    // Scrolled single-line field: shell via glass-ui (no text / caret), then
                    // the shifted text, selection and caret painted here.
                    let mut shell = t.clone();
                    shell.value.clear();
                    shell.ime_composition.clear();
                    shell.cursor = 0;
                    shell.selection_anchor = None;
                    shell.blink_time = 1.0;
                    let _ = GlassSecureField::draw(
                        engine, ctx, visual, &mut shell, "", focused, hovered,
                    );
                    draw_single_line_interior(engine, ctx, visual, t, h_scroll, focused, alpha);
                } else {
                    let _ = GlassSecureField::draw(
                        engine, ctx, visual, t, placeholder, focused, hovered,
                    );
                    if !focused {
                        draw_single_line_selection(engine, ctx, visual, t, false, true, 0.0, alpha);
                    }
                }
            } else if h_scroll > 0.004 {
                let mut shell = t.clone();
                shell.value.clear();
                shell.ime_composition.clear();
                shell.cursor = 0;
                shell.selection_anchor = None;
                shell.blink_time = 1.0;
                GlassTextField::draw(engine, ctx, visual, &mut shell, "", focused, hovered);
                draw_single_line_interior(engine, ctx, visual, t, h_scroll, focused, alpha);
            } else {
                GlassTextField::draw(engine, ctx, visual, t, placeholder, focused, hovered);
                if !focused {
                    draw_single_line_selection(engine, ctx, visual, t, false, false, 0.0, alpha);
                }
            }
        }
        ElementKind::TextArea {
            ref placeholder, ..
        } => {
            let Some(st) = states.get_mut(&id) else {
                return;
            };
            let NodeState {
                widget,
                editor_scroll,
                ..
            } = st;
            let WidgetState::Text(t) = widget else {
                return;
            };
            draw_text_editor(
                engine,
                ctx,
                visual,
                t,
                placeholder,
                focused,
                hovered,
                alpha,
                editor_scroll,
            );
        }
        ElementKind::Panel(spec) => {
            if let Some(eff) = spec.effect {
                if eff.variant == glass_core::LiquidGlassVariant::Identity {
                    let st_mut = &mut *states;
                    with_detached_clip(engine, || {
                        for &c in children {
                            render_node(nodes, st_mut, focus, engine, ctx, env, c, clip);
                        }
                    });
                    return;
                }
            }
            let mut opts = GlassPanelOptions::default()
                .role(spec.role)
                .show_shadow(spec.shadow)
                .opacity(alpha)
                .padding(props.padding);
            if let Some(r) = spec.radius {
                opts = opts.radius(r);
            }
            if let Some(eff) = spec.effect {
                let resolved = eff.resolve_surface(spec.role, ctx.theme, &env.color);
                let mut g = ctx.theme.glass_for_role(spec.role, env.color.is_dark());
                g.blur_radius_dp = resolved.blur_dp;
                g.saturation = resolved.saturation;
                g.refraction_height_dp = resolved.refraction_height_dp;
                g.refraction_amount_dp = resolved.refraction_amount_dp;
                g.interactive = eff.interactive;
                let tint = spec.tint.unwrap_or(resolved.tint_color);
                g.tint_color = Some(tint);
                opts = opts.glass(g).tint(tint);
            } else if let Some(t) = spec.tint {
                opts = opts.tint(t);
            }
            let st_mut = &mut *states;
            // The panel surface + shadow and its content are painted inside the panel's own
            // paint clip (inherited viewport, grown when the panel sits fully inside it), so
            // the shadow is never sliced by the panel itself or by an enclosing card. The
            // panel does **not** clip its children: pressed buttons and their shadows at the
            // panel's edge stay complete.
            GlassPanel::draw(engine, ctx, visual, opts, |engine, pctx, _| {
                with_detached_clip(engine, || {
                    for &c in children {
                        render_node(nodes, st_mut, focus, engine, pctx, env, c, clip);
                    }
                });
            });
        }
        ElementKind::Card { radius } => {
            let st_mut = &mut *states;
            // A card is a solid surface, not a viewport: it never clips its children, so a
            // button pressed at the card's edge keeps its full press swell and its shadow.
            GlassCard::draw_composable(
                engine,
                ctx,
                visual,
                *radius,
                props.padding,
                |engine, cctx, _| {
                    with_detached_clip(engine, || {
                        for &c in children {
                            render_node(nodes, st_mut, focus, engine, cctx, env, c, clip);
                        }
                    });
                },
            );
        }
        ElementKind::WindowShell(spec) => {
            // Detail fills everything right of the docked sidebar (the sidebar itself was
            // painted into the page layer by `render_frame`).
            {
                let st_mut = &mut *states;
                with_detached_clip(engine, || {
                    for &c in children {
                        render_node(nodes, st_mut, focus, engine, ctx, env, c, clip);
                    }
                });
            }
            // Window chrome on the glass stage: macOS 27 traffic lights + sidebar toggle
            // capsule (glass pill gliding between the traffic lights and the sidebar edge).
            let info = states.get(&id).and_then(|s| s.shell.as_ref()).map(|s| {
                (
                    s.split.value,
                    s.collapsed,
                    s.hovered_chrome,
                    s.toggle_press.scale_for_depth(0.07),
                    s.scroll.value,
                )
            });
            if let Some((split, collapsed, hovered_chrome, press_scale, sidebar_scroll)) = info {
                // Sidebar scroll-edge frost: navigation rows scrolled under the traffic
                // lights / toggle capsule get the progressive sidebar blur pyramid (from the
                // scrolled sidebar recorded in the page layer), drawn before the chrome so
                // the beads and capsule stay crisp above it.
                if ctx.theme.top_blur_pyramid_enabled
                    && split > 2.0
                    && sidebar_scroll > 0.5
                    && visual.h > 0.0
                {
                    let theme = ctx.theme;
                    let strength =
                        (sidebar_scroll / 22.0).clamp(0.0, 1.0) * theme.top_blur_strength;
                    let veil = 0.84 * theme.top_blur_veil_alpha;
                    if veil > 0.005 {
                        let sidebar = Rect::new(visual.x, visual.y, split, visual.h);
                        let tint = theme.sidebar_bg(ctx.is_dark).with_alpha(veil);
                        // Sidebar rows live in the page layer, so build the pyramid from it
                        // right before compositing (a `.scroll_edge_blur()` top bar earlier in
                        // the tree may have rebuilt the pyramid textures from the backbuffer).
                        engine.build_top_blur_pyramid_band(
                            theme.top_blur_radius_scale,
                            sidebar.y + theme.sidebar_blur_height_dp,
                        );
                        engine.draw_sidebar_pyramid_in_rect(
                            sidebar,
                            theme.sidebar_blur_height_dp,
                            strength,
                            tint,
                        );
                    }
                }
                let frac = if spec.width > 0.5 {
                    (split / spec.width).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let metrics = crate::shell::shell_chrome_metrics(visual, spec.width, frac);
                let hover_group = matches!(hovered_chrome, Some(0..=2));
                TrafficLights::draw(
                    engine,
                    &metrics.traffic_lights(),
                    hover_group,
                    ctx.appears_active,
                    ctx.is_dark,
                );
                SidebarToggleCapsule::draw(
                    engine,
                    ctx,
                    metrics.sidebar_toggle(),
                    !collapsed,
                    press_scale,
                );
            }
        }
    }

    // `.badge(label)` / `.badge_dot()` overlay: painted after the node's content, anchored
    // to its top-right corner, inside the enclosing (ancestor) clip.
    if let Some(badge) = &props.badge {
        draw_badge_overlay(engine, visual, badge, ctx.accent, alpha);
    }
}

/// Renders a cached premultiplied BGRA8 image inside `rect` with exact rounded corners
/// and optional clockwise center rotation (`rotation_deg`, aspect-fill centered).
fn paint_image_bgra(
    engine: &GlassEngine,
    spec: &crate::element::ImageSpec,
    rect: Rect,
    alpha: f32,
    rotation_deg: f32,
) {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use windows::core::Interface;
    use windows::Win32::Graphics::Direct2D::Common::{
        D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U,
    };
    use windows::Win32::Graphics::Direct2D::{
        ID2D1Bitmap1, D2D1_BITMAP_BRUSH_PROPERTIES1, D2D1_BITMAP_OPTIONS_NONE,
        D2D1_BITMAP_PROPERTIES1, D2D1_BRUSH_PROPERTIES, D2D1_EXTEND_MODE_CLAMP,
        D2D1_INTERPOLATION_MODE_LINEAR, D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

    if spec.width == 0 || spec.height == 0 || rect.w <= 0.5 || rect.h <= 0.5 {
        return;
    }
    let expected = (spec.width as usize).saturating_mul(spec.height as usize).saturating_mul(4);
    if spec.pixels.len() < expected || alpha <= 0.005 {
        return;
    }

    thread_local! {
        static BMP_CACHE: RefCell<HashMap<(usize, String), ID2D1Bitmap1>> = RefCell::new(HashMap::new());
    }

    let dc = &engine.d2d_dc;
    let cache_key = (dc.as_raw() as usize, spec.key.clone());
    let bmp = BMP_CACHE.with(|cache| {
        let mut map = cache.borrow_mut();
        if let Some(existing) = map.get(&cache_key) {
            return Some(existing.clone());
        }
        if map.len() > 220 {
            map.clear();
        }
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        let size = D2D_SIZE_U {
            width: spec.width,
            height: spec.height,
        };
        let pitch = spec.width * 4;
        let created = unsafe {
            dc.CreateBitmap(size, Some(spec.pixels.as_ptr() as *const _), pitch, &props)
        }
        .ok()?;
        map.insert(cache_key, created.clone());
        Some(created)
    });

    let Some(bmp) = bmp else { return };

    // Aspect-fill (cover) transform centered in `rect`, with optional smooth center rotation.
    let sw = spec.width as f32;
    let sh = spec.height as f32;
    let scale = (rect.w / sw).max(rect.h / sh);
    let cx = rect.x + rect.w * 0.5;
    let cy = rect.y + rect.h * 0.5;
    let rad_ang = rotation_deg.to_radians();
    let (sin_a, cos_a) = rad_ang.sin_cos();

    let bmp_props = D2D1_BITMAP_BRUSH_PROPERTIES1 {
        extendModeX: D2D1_EXTEND_MODE_CLAMP,
        extendModeY: D2D1_EXTEND_MODE_CLAMP,
        interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
    };
    let mut brush_props = D2D1_BRUSH_PROPERTIES::default();
    brush_props.opacity = alpha.clamp(0.0, 1.0);
    // Map bitmap center (sw/2, sh/2) -> scale -> rotate -> rect center (cx, cy).
    let half_w = sw * 0.5;
    let half_h = sh * 0.5;
    let m11 = scale * cos_a;
    let m12 = scale * sin_a;
    let m21 = -scale * sin_a;
    let m22 = scale * cos_a;
    brush_props.transform.M11 = m11;
    brush_props.transform.M12 = m12;
    brush_props.transform.M21 = m21;
    brush_props.transform.M22 = m22;
    brush_props.transform.M31 = cx - (half_w * m11 + half_h * m21);
    brush_props.transform.M32 = cy - (half_w * m12 + half_h * m22);

    let Ok(brush) = (unsafe { dc.CreateBitmapBrush(&bmp, Some(&bmp_props), Some(&brush_props)) })
    else {
        return;
    };
    let r = spec.radius.clamp(0.0, rect.w.min(rect.h) * 0.5);
    let d2d_r = D2D_RECT_F {
        left: rect.x,
        top: rect.y,
        right: rect.x + rect.w,
        bottom: rect.y + rect.h,
    };
    if r > 0.2 {
        let rr = D2D1_ROUNDED_RECT {
            rect: d2d_r,
            radiusX: r,
            radiusY: r,
        };
        unsafe { dc.FillRoundedRectangle(&rr, &brush) };
    } else {
        unsafe { dc.FillRectangle(&d2d_r, &brush) };
    }
}
