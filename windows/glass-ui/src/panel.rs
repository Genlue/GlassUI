//! Generic floating glass panel: an arbitrary rect, radius and material role with a
//! composable content closure.
//!
//! `GlassPanel` is the low-level building block for free-form overlays that the dedicated
//! components (`GlassPopover`, `GlassSheet`, `GlassInspector`, ...) do not cover. It knows
//! nothing about windows, sidebars, maps or layout: the caller passes any rect in surface
//! coordinates and may draw any standard `glass-ui` controls inside the content closure.
//!
//! # Two ways to draw
//! - [`GlassPanel::draw`] / [`GlassPanel::draw_with_role`]: resolves the role and blurs the
//!   recorded page once for this panel, then draws surface + content. Convenient for a
//!   single panel.
//! - [`GlassPanel::prepare`] + [`GlassPanel::draw_prepared`]: run **one** role blur for a
//!   batch of panels, then draw every panel of that role against the shared backdrop without
//!   any further blur/overlay passes. Use this when a screen shows several panels of the
//!   same role (N panels = 1 role blur instead of N blur passes per frame).

use glass_core::{ColorF, GlassSurfaceRole, Rect, ResolvedGlassSurface};
use glass_win::GlassEngine;

use crate::primitives::GlassContext;

/// Opacity at or below which the panel surface and its content are skipped entirely
/// (matches the engine's own `draw_glass_dp_alpha` visibility cutoff).
const PANEL_VISIBILITY_EPSILON: f32 = 0.002;

/// Declarative options for [`GlassPanel::draw`], [`GlassPanel::draw_prepared`] and the
/// per-panel fields consumed by [`GlassPanel::prepare`].
///
/// Defaults: `Popover` role, role corner radius (`radius: None`), shadow enabled, role tint
/// (`tint: None`), fully opaque (`opacity: 1.0`), no content padding (`padding: 0.0`), and
/// role optics for the blur (`blur_dp: None`, `saturation: None`) and the material
/// (`glass: None`).
///
/// # Construction and forward compatibility
/// Build values with [`GlassPanelOptions::new`] / [`GlassPanelOptions::default`] plus the
/// chainable setters. Struct literal syntax also works but must include every field (use
/// `..GlassPanelOptions::default()` for the rest): because this struct may gain new optional
/// fields in additive releases, exhaustive struct literals outside this crate can break
/// when a field is added. Builders keep such additions source-compatible.
#[derive(Debug, Clone, Copy)]
pub struct GlassPanelOptions {
    /// Glass material role resolved through [`GlassContext::overlay`] (blur, tint, radius).
    pub role: GlassSurfaceRole,
    /// Explicit corner radius before clamping to half the panel's smaller side. `None` uses
    /// `ThemeConfig::corner_radius_for(role)`.
    pub radius: Option<f32>,
    /// Whether the engine draws the panel's ambient drop shadow.
    pub show_shadow: bool,
    /// Explicit surface tint override. `None` uses the resolved role tint.
    pub tint: Option<ColorF>,
    /// Overall premultiplied panel opacity in `0.0..=1.0` (clamped). At `<= 0.002` the
    /// surface and the content closure are both skipped; the returned geometry is still valid.
    pub opacity: f32,
    /// Inset applied to the panel rect to obtain the rect handed to the content closure.
    /// Negative values are treated as `0.0`.
    pub padding: f32,
    /// Overrides the blur radius in dp used for this panel's role backdrop when it is
    /// prepared through [`GlassPanel::draw`] or passed to [`GlassPanel::prepare`]. `None`
    /// (default) uses the role's resolved blur radius.
    ///
    /// Not used by [`GlassPanel::draw_prepared`], which never runs a blur pass: pass the
    /// value to [`GlassPanel::prepare`] instead. The value is passed through verbatim (the
    /// engine scales it by the DPI scale); negative values behave like a zero-radius blur.
    pub blur_dp: Option<f32>,
    /// Overrides the vibrancy saturation of this panel's role blur when prepared through
    /// [`GlassPanel::draw`] or passed to [`GlassPanel::prepare`]. `None` (default) uses the
    /// role's resolved saturation capped at `1.25`, matching [`GlassContext::overlay`].
    ///
    /// Not used by [`GlassPanel::draw_prepared`] (no blur pass). Explicit values are passed
    /// through verbatim, so `Some(1.6)` can request a punchier backdrop than the default cap.
    pub saturation: Option<f32>,
    /// Overrides the optical material used to paint the panel surface **and** forwarded to
    /// the content closure's context (`glass` / `overlay_glass`). `None` (default) uses the
    /// role's material from the prepared context. A material with `own_optics: true` uses
    /// its own refraction/chromatic parameters, exactly as in [`GlassEngine::draw_glass_dp`].
    pub glass: Option<ResolvedGlassSurface>,
}

impl Default for GlassPanelOptions {
    fn default() -> Self {
        Self {
            role: GlassSurfaceRole::Popover,
            radius: None,
            show_shadow: true,
            tint: None,
            opacity: 1.0,
            padding: 0.0,
            blur_dp: None,
            saturation: None,
            glass: None,
        }
    }
}

impl GlassPanelOptions {
    /// Same as [`GlassPanelOptions::default`], usable in `const` contexts.
    #[inline]
    pub const fn new() -> Self {
        Self {
            role: GlassSurfaceRole::Popover,
            radius: None,
            show_shadow: true,
            tint: None,
            opacity: 1.0,
            padding: 0.0,
            blur_dp: None,
            saturation: None,
            glass: None,
        }
    }

    /// Sets the material role (blur, tint, default radius).
    #[inline]
    pub const fn role(mut self, role: GlassSurfaceRole) -> Self {
        self.role = role;
        self
    }

    /// Sets an explicit corner radius in dp (clamped to `min(w, h) / 2`).
    #[inline]
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Enables or disables the ambient drop shadow.
    #[inline]
    pub const fn show_shadow(mut self, show_shadow: bool) -> Self {
        self.show_shadow = show_shadow;
        self
    }

    /// Overrides the surface tint colour (alpha included). The same tint is propagated to
    /// the content closure's context.
    #[inline]
    pub const fn tint(mut self, tint: ColorF) -> Self {
        self.tint = Some(tint);
        self
    }

    /// Sets the overall premultiplied panel opacity (`0.0..=1.0`).
    #[inline]
    pub const fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// Sets the content inset in dp. Negative values are treated as `0.0`.
    #[inline]
    pub const fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// Overrides the blur radius in dp for this panel's role blur. Pass the same options to
    /// [`GlassPanel::draw`] (which prepares the role automatically) or forward
    /// `options.blur_dp` to [`GlassPanel::prepare`] when batching.
    #[inline]
    pub const fn blur_dp(mut self, blur_dp: f32) -> Self {
        self.blur_dp = Some(blur_dp);
        self
    }

    /// Overrides the vibrancy saturation for this panel's role blur. Pass the same options to
    /// [`GlassPanel::draw`] or forward `options.saturation` to [`GlassPanel::prepare`].
    #[inline]
    pub const fn saturation(mut self, saturation: f32) -> Self {
        self.saturation = Some(saturation);
        self
    }

    /// Overrides the optical material used for the panel surface and forwarded to content
    /// children through the content context.
    #[inline]
    pub const fn glass(mut self, glass: ResolvedGlassSurface) -> Self {
        self.glass = Some(glass);
        self
    }
}

/// Geometry returned by [`GlassPanel::draw`] and [`GlassPanel::draw_prepared`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GlassPanelFrame {
    /// The panel rect passed by the caller (after clamping to nothing; it is returned as-is).
    pub panel: Rect,
    /// Rect handed to the content closure: `panel.inset(padding.max(0.0))`.
    pub content: Rect,
    /// Resolved corner radius in dp, clamped to `0.0..=min(w, h) / 2`.
    pub radius: f32,
}

/// Resolves the panel's corner radius from an optional explicit value, the role's theme
/// radius and the panel size. Shared by [`GlassPanel::draw`] and
/// [`GlassPanel::draw_prepared`] so both entry points always resolve the same radius. Pure
/// so it can be unit-tested without a GPU.
#[inline]
pub(crate) fn resolve_panel_radius(rect: Rect, radius: Option<f32>, role_radius: f32) -> f32 {
    let requested = radius.unwrap_or(role_radius).max(0.0);
    // R8 shape rule: a square panel is a perfect circle (radius = half the side) and drops
    // the continuous squircle; any other panel clamps to half the shorter side.
    glass_core::corner_radius_for_shape(rect, requested)
}

/// Computes [`GlassPanelFrame`] from a panel rect, resolved radius and content padding.
/// Pure so geometry can be unit-tested without a GPU.
#[inline]
pub(crate) fn panel_frame(rect: Rect, radius: f32, padding: f32) -> GlassPanelFrame {
    let pad = if padding.is_finite() {
        padding.max(0.0)
    } else {
        0.0
    };
    GlassPanelFrame {
        panel: rect,
        content: rect.inset(pad),
        radius,
    }
}

/// Resolves the effective material and tint for a panel: explicit option overrides win,
/// otherwise the prepared role's material/tint is used unchanged. Both the painted surface
/// and the content context consume this same pair, so surface and children always agree.
/// Pure so the override propagation can be unit-tested without a GPU.
#[inline]
pub(crate) fn resolve_panel_surface(
    options: &GlassPanelOptions,
    role_glass: ResolvedGlassSurface,
    role_tint: ColorF,
) -> (ResolvedGlassSurface, ColorF) {
    (
        options.glass.unwrap_or(role_glass),
        options.tint.unwrap_or(role_tint),
    )
}

/// Returns the clamped overall opacity.
#[inline]
fn panel_opacity(opacity: f32) -> f32 {
    if opacity.is_nan() {
        0.0
    } else {
        opacity.clamp(0.0, 1.0)
    }
}

/// Free-form floating glass panel.
pub struct GlassPanel;

impl GlassPanel {
    /// Resolves `role` and runs **one** role blur pass from `engine.pool.page` (scratch
    /// `engine.pool.blur_a`) into `engine.pool.role_tmp`, returning a context wired to that
    /// shared backdrop.
    ///
    /// This is the batching entry point for screens with several panels of the same role:
    /// call `prepare` once per role and frame, then call [`GlassPanel::draw_prepared`] once
    /// for every panel. Each `draw_prepared` samples the same already-blurred `role_tmp` and
    /// never runs a blur or overlay pass itself, so N panels of one role cost one role blur
    /// instead of N (for example, 6 popover panels + the Chrome backdrop = 2 blur passes per
    /// frame instead of 7).
    ///
    /// The returned context carries:
    /// - `theme`, `is_dark`, `accent`, `appears_active`: copied from `ctx`;
    /// - `glass` and `overlay_glass`: `theme.resolve_role_with_reduce(role, is_dark, ctx.reduce_transparency)`;
    /// - `tint`: the role's resolved tint colour (`theme.resolve_role(role, is_dark).tint_color`);
    /// - `backdrop`, `crisp_backdrop`, `overlay_backdrop`: all `&engine.pool.role_tmp`, so
    ///   glass children drawn inside a prepared panel sample the role blur.
    ///
    /// `blur_dp` overrides the blur radius in dp handed to the engine (`Some` wins; `None`
    /// uses `theme.resolve_role(role, is_dark).blur_dp`); the engine scales it by
    /// `engine.dpi_scale` exactly like [`GlassContext::overlay`]. `saturation` overrides the
    /// vibrancy saturation (`None` uses the role's resolved saturation capped at `1.25`,
    /// matching [`GlassContext::overlay`]). Both overrides are passed through verbatim.
    ///
    /// The returned context borrows `engine` through `role_tmp`. It stays valid until the
    /// next blur pass that writes `role_tmp` (another `prepare`, a [`GlassPanel::draw`],
    /// [`GlassContext::overlay`], or a component that resolves its own overlay role such as
    /// `GlassPopover` / `GlassSheet` / `GlassInspector`). Draw the whole batch before
    /// invoking such components, or prepare again afterwards.
    ///
    /// # Panics
    /// Panics when a Direct2D recording is still active at entry (finish it with
    /// `engine.end_d2d()` first): the blur pass switches the GPU render target and unbinds
    /// Direct2D.
    pub fn prepare<'a, 'b>(
        engine: &'b GlassEngine,
        ctx: &GlassContext<'a>,
        role: GlassSurfaceRole,
        blur_dp: Option<f32>,
        saturation: Option<f32>,
    ) -> GlassContext<'b>
    where
        'a: 'b,
    {
        assert!(
            engine.active_d2d_layer().is_none(),
            "GlassPanel::prepare must be called with no active Direct2D session: call engine.end_d2d() before preparing a role backdrop"
        );
        let res = ctx.theme.resolve_role(role, ctx.is_dark);
        let blur_dp = blur_dp.unwrap_or(res.blur_dp);
        let saturation = saturation.unwrap_or(res.saturation.min(1.25));
        let is_live_combined = std::ptr::eq(ctx.crisp_backdrop, &engine.pool.combined);
        let target: &glass_win::GpuTarget = if is_live_combined {
            engine.blur_pass(
                ctx.crisp_backdrop,
                &engine.pool.pyr_tmp_b,
                &engine.pool.pyr_32,
                blur_dp * engine.dpi_scale * 0.5,
                saturation,
            );
            &engine.pool.pyr_32
        } else {
            engine.blur_pass(
                ctx.crisp_backdrop,
                &engine.pool.blur_a,
                &engine.pool.role_tmp,
                blur_dp * engine.dpi_scale,
                saturation,
            );
            &engine.pool.role_tmp
        };
        let glass = ctx
            .theme
            .resolve_role_with_reduce(role, ctx.is_dark, ctx.reduce_transparency);
        GlassContext {
            theme: ctx.theme,
            is_dark: ctx.is_dark,
            accent: ctx.accent,
            appears_active: ctx.appears_active,
            reduce_transparency: ctx.reduce_transparency,
            contrast: ctx.contrast,
            glass,
            overlay_glass: glass,
            tint: res.tint_color,
            backdrop: target,
            crisp_backdrop: if is_live_combined { ctx.crisp_backdrop } else { target },
            overlay_backdrop: target,
        }
    }

    /// Draws a panel surface and its content against an already-prepared role context
    /// **without running any blur or overlay pass**.
    ///
    /// Use this after [`GlassPanel::prepare`] (or with any [`GlassContext`], for example one
    /// returned by [`GlassContext::overlay`] / [`GlassContext::with_role`]) to batch several
    /// panels onto one backdrop blur. Per-panel values are resolved as follows:
    ///
    /// - backdrop: `role_ctx.overlay_backdrop`;
    /// - radius: `options.radius.unwrap_or(theme.corner_radius_for(options.role))`, clamped
    ///   to `0.0..=min(w, h) / 2` through the same pure helper as [`GlassPanel::draw`];
    /// - material: `options.glass` if set, otherwise `role_ctx.glass` (a custom material,
    ///   including one with `own_optics: true`, is used verbatim by the surface painter);
    /// - tint: `options.tint` if set, otherwise `role_ctx.tint`; it is always handed to the
    ///   engine as an explicit tint override;
    /// - shadow, opacity, padding: from `options`, exactly like [`GlassPanel::draw`].
    ///
    /// The `content` closure receives a [`GlassContext`] derived from `role_ctx` with both
    /// `glass` and `overlay_glass` replaced by the resolved material and `tint` replaced by
    /// the resolved tint, so child glass controls inherit the panel's material and tint
    /// overrides. All other fields (theme, is_dark, accent, appears_active and the backdrop
    /// references) are copied from `role_ctx`.
    ///
    /// `options.blur_dp` and `options.saturation` are intentionally ignored here because
    /// this function never blurs: forward them to [`GlassPanel::prepare`], or use
    /// [`GlassPanel::draw`], which prepares and draws in one call.
    ///
    /// Like [`GlassPanel::draw`], `content` runs with **no active Direct2D session and no
    /// clip**. When the clamped `options.opacity` is at or below `0.002`, neither the surface
    /// nor `content` runs, but the returned [`GlassPanelFrame`] still carries the panel,
    /// content and radius geometry. `role_tmp` is a single shared target: finish all
    /// `draw_prepared` calls of a batch before drawing components that trigger their own
    /// overlay blur (they overwrite `role_tmp`), or call [`GlassPanel::prepare`] again.
    ///
    /// # Panics
    /// Panics when a Direct2D recording is still active at entry (finish it with
    /// `engine.end_d2d()` first).
    pub fn draw_prepared<F>(
        engine: &GlassEngine,
        role_ctx: &GlassContext,
        rect: Rect,
        options: GlassPanelOptions,
        content: F,
    ) -> GlassPanelFrame
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        assert!(
            engine.active_d2d_layer().is_none(),
            "GlassPanel::draw_prepared must be called with no active Direct2D session: call engine.end_d2d() before drawing a glass panel (its content closure also runs outside any Direct2D recording)"
        );
        let role_radius = role_ctx.theme.corner_radius_for(options.role);
        let radius = resolve_panel_radius(rect, options.radius, role_radius);
        let frame = panel_frame(rect, radius, options.padding);
        let opacity = panel_opacity(options.opacity);
        if opacity <= PANEL_VISIBILITY_EPSILON {
            return frame;
        }
        let (glass, tint) = resolve_panel_surface(&options, role_ctx.glass, role_ctx.tint);
        engine.draw_glass_dp_alpha(
            role_ctx.overlay_backdrop,
            rect,
            frame.radius,
            &glass,
            role_ctx.is_dark,
            role_ctx.appears_active,
            options.show_shadow,
            (0.0, 0.0),
            Some(tint),
            opacity,
        );
        debug_assert!(
            engine.active_d2d_layer().is_none(),
            "GlassPanel::draw_prepared must paint its surface before invoking the content closure and leave no Direct2D session active"
        );
        let content_ctx = GlassContext {
            glass,
            overlay_glass: glass,
            tint,
            ..*role_ctx
        };
        content(engine, &content_ctx, frame.content);
        frame
    }

    /// Draws a floating glass panel of arbitrary `rect`, radius and material role, then
    /// invokes `content` with the inner content rect.
    ///
    /// Equivalent to [`GlassPanel::prepare`] (with `options.role`, `options.blur_dp` and
    /// `options.saturation`) followed by [`GlassPanel::draw_prepared`] with the same
    /// arguments. Prefer `prepare` + N x `draw_prepared` when several panels share a role:
    /// that runs a single role blur for the whole batch instead of one per panel.
    ///
    /// Call this with **no active Direct2D session** (it resolves the role through a blur
    /// pass that fills `role_tmp` and switches `backdrop` / `crisp_backdrop` /
    /// `overlay_backdrop` to it). The panel surface is fully painted before `content` runs.
    /// `content` is invoked with **no active Direct2D session and no clip**, and receives a
    /// role-resolved [`GlassContext`] (with `options.glass` / `options.tint` overrides
    /// propagated) plus `panel.inset(options.padding.max(0.0))`.
    ///
    /// Inside the closure any standard glass control (buttons, sliders, segmented pickers,
    /// nested popovers, even another `GlassPanel`) can be called directly. Raw Direct2D work
    /// (`Text::draw`, `GlassBadge::draw`, `draw_text`, `fill_rect`, ...) must open its own
    /// `engine.begin_d2d(None, None)` / `engine.end_d2d()` pair inside the closure.
    ///
    /// When the clamped `options.opacity` is at or below `0.002` both the surface and the
    /// content closure are skipped (including the role blur), but the returned
    /// [`GlassPanelFrame`] still carries the panel, content and radius geometry. Callers
    /// should not rely on the closure running while the panel is fully transparent.
    ///
    /// # Panics
    /// Panics when a Direct2D recording is still active at entry (finish it with
    /// `engine.end_d2d()` first).
    pub fn draw<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        options: GlassPanelOptions,
        content: F,
    ) -> GlassPanelFrame
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        assert!(
            engine.active_d2d_layer().is_none(),
            "GlassPanel::draw must be called with no active Direct2D session: call engine.end_d2d() before drawing a glass panel (its content closure also runs outside any Direct2D recording)"
        );
        let role_radius = ctx.theme.corner_radius_for(options.role);
        let radius = resolve_panel_radius(rect, options.radius, role_radius);
        let frame = panel_frame(rect, radius, options.padding);
        if panel_opacity(options.opacity) <= PANEL_VISIBILITY_EPSILON {
            return frame;
        }
        // One role blur for this panel (N panels of one role prepared together need only
        // one `prepare` call; see `draw_prepared`).
        let role_ctx = Self::prepare(
            engine,
            ctx,
            options.role,
            options.blur_dp,
            options.saturation,
        );
        Self::draw_prepared(engine, &role_ctx, rect, options, content)
    }

    /// Convenience wrapper for [`GlassPanel::draw`] with default options and only the
    /// material `role` chosen. Equivalent to
    /// `GlassPanel::draw(engine, ctx, rect, GlassPanelOptions::default().role(role), content)`.
    ///
    /// It keeps the historical single-panel behavior: one role blur for this call. Batch
    /// several panels of the same role with [`GlassPanel::prepare`] +
    /// [`GlassPanel::draw_prepared`] instead.
    pub fn draw_with_role<F>(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        role: GlassSurfaceRole,
        content: F,
    ) -> GlassPanelFrame
    where
        F: FnOnce(&GlassEngine, &GlassContext, Rect),
    {
        Self::draw(
            engine,
            ctx,
            rect,
            GlassPanelOptions::default().role(role),
            content,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.0001
    }

    /// Compile-time contract for the batching API: `prepare` borrows `engine` through the
    /// returned context, and any number of `draw_prepared` calls can reuse that context while
    /// the content closure receives a `&GlassContext`. Never executed (needs a live GPU).
    #[allow(dead_code)]
    fn batching_api_type_contract<'e, 't: 'e>(
        engine: &'e GlassEngine,
        ctx: &GlassContext<'t>,
        panels: &[(Rect, GlassPanelOptions)],
    ) -> GlassPanelFrame {
        let role_ctx = GlassPanel::prepare(
            engine,
            ctx,
            GlassSurfaceRole::Popover,
            Some(20.0),
            Some(1.25),
        );
        let mut last = GlassPanelFrame::default();
        for (rect, options) in panels {
            last = GlassPanel::draw_prepared(
                engine,
                &role_ctx,
                *rect,
                *options,
                |_engine, child, content| {
                    let _: &GlassContext = child;
                    let _: ColorF = child.tint;
                    let _ = (
                        child.glass,
                        child.overlay_glass,
                        child.backdrop,
                        child.overlay_backdrop,
                        content,
                    );
                },
            );
        }
        // The legacy single-panel entry points still accept the same `GlassContext`.
        let _legacy = GlassPanel::draw(
            engine,
            ctx,
            Rect::default(),
            GlassPanelOptions::default(),
            |_, _, _| {},
        );
        let _legacy_role = GlassPanel::draw_with_role(
            engine,
            ctx,
            Rect::default(),
            GlassSurfaceRole::Popover,
            |_, _, _| {},
        );
        last
    }

    #[test]
    fn panel_options_defaults_match_documented_contract() {
        let o = GlassPanelOptions::default();
        assert_eq!(o.role, GlassSurfaceRole::Popover);
        assert_eq!(o.radius, None);
        assert!(o.show_shadow);
        assert_eq!(o.tint, None);
        assert_eq!(o.opacity, 1.0);
        assert_eq!(o.padding, 0.0);
        assert_eq!(o.blur_dp, None);
        assert_eq!(o.saturation, None);
        assert_eq!(o.glass, None);
        let n = GlassPanelOptions::new();
        assert_eq!(n.role, o.role);
        assert_eq!(n.radius, o.radius);
        assert_eq!(n.show_shadow, o.show_shadow);
        assert_eq!(n.tint, o.tint);
        assert_eq!(n.opacity, o.opacity);
        assert_eq!(n.padding, o.padding);
        assert_eq!(n.blur_dp, o.blur_dp);
        assert_eq!(n.saturation, o.saturation);
        assert_eq!(n.glass, o.glass);
    }

    #[test]
    fn panel_options_builder_overrides_every_field() {
        let tint = ColorF::rgba(0.2, 0.4, 0.6, 0.5);
        let glass = GlassSurfaceRole::Popover.resolve(0.5, false, true, false);
        let inspector_glass = GlassSurfaceRole::Inspector.resolve(0.5, false, true, false);
        let o = GlassPanelOptions::new()
            .role(GlassSurfaceRole::Inspector)
            .radius(18.0)
            .show_shadow(false)
            .tint(tint)
            .opacity(0.75)
            .padding(12.0)
            .blur_dp(24.0)
            .saturation(1.4)
            .glass(glass);
        assert_eq!(o.role, GlassSurfaceRole::Inspector);
        assert_eq!(o.radius, Some(18.0));
        assert!(!o.show_shadow);
        assert_eq!(o.tint, Some(tint));
        assert_eq!(o.opacity, 0.75);
        assert_eq!(o.padding, 12.0);
        assert_eq!(o.blur_dp, Some(24.0));
        assert_eq!(o.saturation, Some(1.4));
        assert_eq!(o.glass, Some(glass));
        // Copy + const builder usable in a const context.
        const CONST_PANEL: GlassPanelOptions = GlassPanelOptions::new()
            .role(GlassSurfaceRole::Toolbar)
            .radius(10.0)
            .opacity(0.5)
            .padding(4.0)
            .blur_dp(16.0)
            .saturation(1.2);
        let copied = o;
        assert_eq!(copied.radius, Some(18.0));
        assert_eq!(copied.blur_dp, Some(24.0));
        assert_eq!(copied.glass, Some(glass));
        assert_eq!(CONST_PANEL.role, GlassSurfaceRole::Toolbar);
        assert_eq!(CONST_PANEL.radius, Some(10.0));
        assert_eq!(CONST_PANEL.blur_dp, Some(16.0));
        assert_eq!(CONST_PANEL.saturation, Some(1.2));
        let with_glass = CONST_PANEL.glass(inspector_glass);
        assert_eq!(with_glass.glass, Some(inspector_glass));
        // Unset builder fields stay `None` (role defaults), never 0.0.
        let bare = GlassPanelOptions::new();
        assert_eq!(bare.blur_dp, None);
        assert_eq!(bare.saturation, None);
        assert_eq!(bare.glass, None);
    }

    #[test]
    fn panel_surface_resolution_prefers_options_and_falls_back_to_role() {
        let role_glass = GlassSurfaceRole::Modal.resolve(0.5, false, true, false);
        let role_tint = ColorF::rgba(0.1, 0.2, 0.3, 0.4);
        let custom_glass = GlassSurfaceRole::Popover.resolve(0.5, false, true, false);
        let custom_tint = ColorF::rgba(0.9, 0.8, 0.7, 0.6);

        // Defaults: the role's material and tint pass through unchanged.
        let (glass, tint) = resolve_panel_surface(&GlassPanelOptions::new(), role_glass, role_tint);
        assert_eq!(glass, role_glass);
        assert_eq!(tint, role_tint);

        // Explicit overrides win; a custom material keeps its own optics settings.
        let mut own = GlassSurfaceRole::Chrome.resolve(0.5, false, true, false);
        own.own_optics = true;
        own.refraction_height_dp = 21.0;
        own.refraction_amount_dp = 17.0;
        own.chromatic_aberration = 0.9;
        let options = GlassPanelOptions::new().glass(own).tint(custom_tint);
        let (glass, tint) = resolve_panel_surface(&options, role_glass, role_tint);
        assert_eq!(glass, own);
        assert!(glass.own_optics);
        assert_eq!(glass.refraction_height_dp, 21.0);
        assert_eq!(glass.refraction_amount_dp, 17.0);
        assert_eq!(glass.chromatic_aberration, 0.9);
        assert_eq!(tint, custom_tint);

        // Each override is independent: a tint-only or glass-only override keeps the other
        // value from the prepared role context.
        let (glass, tint) = resolve_panel_surface(
            &GlassPanelOptions::new().tint(custom_tint),
            role_glass,
            role_tint,
        );
        assert_eq!(glass, role_glass);
        assert_eq!(tint, custom_tint);
        let (glass, tint) = resolve_panel_surface(
            &GlassPanelOptions::new().glass(custom_glass),
            role_glass,
            role_tint,
        );
        assert_eq!(glass, custom_glass);
        assert_eq!(tint, role_tint);
    }

    #[test]
    fn panel_radius_uses_role_default_and_clamps_to_half_the_smaller_side() {
        let rect = Rect::new(10.0, 20.0, 300.0, 120.0);
        // No explicit radius: the role radius is used, clamped to 120 / 2 = 60.
        assert!(close(resolve_panel_radius(rect, None, 18.0), 18.0));
        assert!(close(resolve_panel_radius(rect, None, 500.0), 60.0));
        // Explicit radius wins over the role radius and is clamped to min(w, h) / 2.
        assert!(close(resolve_panel_radius(rect, Some(24.0), 18.0), 24.0));
        assert!(close(resolve_panel_radius(rect, Some(999.0), 18.0), 60.0));
        assert!(close(resolve_panel_radius(rect, Some(-5.0), 18.0), 0.0));
        assert!(close(resolve_panel_radius(rect, Some(f32::NAN), 18.0), 0.0));
        // Degenerate rects never produce a negative or oversized radius.
        assert!(close(
            resolve_panel_radius(Rect::new(0.0, 0.0, 10.0, 0.0), Some(8.0), 8.0),
            0.0
        ));
        // A square panel is always a perfect circle (radius = half the side), whatever the
        // requested / role radius is.
        assert!(close(
            resolve_panel_radius(Rect::new(0.0, 0.0, 20.0, 20.0), Some(8.0), 8.0),
            10.0
        ));
        assert!(close(
            resolve_panel_radius(Rect::new(0.0, 0.0, 20.0, 20.0), None, 8.0),
            10.0
        ));
        assert!(close(
            resolve_panel_radius(Rect::new(0.0, 0.0, 20.0, 20.0), Some(0.0), 8.0),
            10.0
        ));
        assert!(close(
            resolve_panel_radius(Rect::new(0.0, 0.0, 20.0, 20.0), Some(50.0), 8.0),
            10.0
        ));
        assert!(close(
            resolve_panel_radius(Rect::new(0.0, 0.0, -10.0, 30.0), Some(8.0), 8.0),
            0.0
        ));
    }

    #[test]
    fn draw_and_draw_prepared_share_the_same_radius_and_frame_contract() {
        // `draw` and `draw_prepared` both resolve geometry from `resolve_panel_radius` +
        // `panel_frame` before doing any GPU work, so the same options produce identical
        // frames through both entry points. This test pins the pure contract without a GPU.
        let rect = Rect::new(40.0, 50.0, 400.0, 80.0);
        let role_radius = 18.0;
        let options = GlassPanelOptions::new()
            .role(GlassSurfaceRole::Popover)
            .radius(999.0)
            .padding(6.0);
        let radius = resolve_panel_radius(rect, options.radius, role_radius);
        let frame = panel_frame(rect, radius, options.padding);
        assert!(close(frame.radius, 40.0)); // clamped to half the 80 dp height
        assert_eq!(frame.panel, rect);
        assert_eq!(frame.content, rect.inset(6.0));

        // `radius: None` falls back to the role radius supplied by the caller's theme; an
        // explicit small radius overrides it without being clamped.
        let default_radius = resolve_panel_radius(rect, None, role_radius);
        assert!(close(default_radius, 18.0));
        assert_eq!(panel_frame(rect, default_radius, 0.0).content, rect);
        let explicit = resolve_panel_radius(rect, Some(10.0), role_radius);
        assert!(close(explicit, 10.0));
    }

    #[test]
    fn panel_frame_insets_content_by_padding_and_keeps_panel_geometry() {
        let rect = Rect::new(40.0, 50.0, 240.0, 160.0);
        let frame = panel_frame(rect, 16.0, 12.0);
        assert_eq!(frame.panel, rect);
        assert_eq!(frame.content, Rect::new(52.0, 62.0, 216.0, 136.0));
        assert!(close(frame.radius, 16.0));

        let unpadded = panel_frame(rect, 16.0, 0.0);
        assert_eq!(unpadded.content, rect);

        // A huge padding collapses the content rect to zero size instead of going negative.
        let collapsed = panel_frame(rect, 16.0, 500.0);
        assert_eq!(collapsed.content.w, 0.0);
        assert_eq!(collapsed.content.h, 0.0);
        // Negative / non-finite padding is treated as zero rather than expanding the rect.
        assert_eq!(panel_frame(rect, 16.0, -8.0).content, rect);
        assert_eq!(panel_frame(rect, 16.0, f32::NAN).content, rect);
    }

    #[test]
    fn panel_frame_defaults_are_empty_and_frame_derives_equality() {
        let empty = GlassPanelFrame::default();
        assert_eq!(empty.panel, Rect::default());
        assert_eq!(empty.content, Rect::default());
        assert_eq!(empty.radius, 0.0);
        let frame = panel_frame(Rect::new(0.0, 0.0, 100.0, 80.0), 12.0, 8.0);
        assert_eq!(frame, frame);
        assert_ne!(frame, empty);
    }

    #[test]
    fn panel_opacity_clamps_and_hides_at_visibility_epsilon() {
        assert_eq!(panel_opacity(1.0), 1.0);
        assert_eq!(panel_opacity(1.5), 1.0);
        assert_eq!(panel_opacity(-1.0), 0.0);
        assert_eq!(panel_opacity(f32::NAN), 0.0);
        assert_eq!(panel_opacity(0.5), 0.5);
        assert!(panel_opacity(0.002) <= PANEL_VISIBILITY_EPSILON);
        assert!(panel_opacity(0.003) > PANEL_VISIBILITY_EPSILON);
    }
}
