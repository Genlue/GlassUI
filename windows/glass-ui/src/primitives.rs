//! Shared drawing primitives, typography helpers, render context, and SF-Symbols-style vector icons.

use std::mem::ManuallyDrop;

use glass_core::{ColorF, GlassSurfaceRole, PressFeedback, Rect, ResolvedGlassSurface, ThemeConfig};
use glass_win::{GlassEngine, GpuTarget};
use windows::core::{Interface, HSTRING};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, ID2D1Geometry, ID2D1Layer, ID2D1LinearGradientBrush,
    ID2D1RadialGradientBrush, ID2D1SolidColorBrush, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
    D2D1_BUFFER_PRECISION_8BPC_UNORM, D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED,
    D2D1_COLOR_SPACE_SRGB, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
    D2D1_EXTEND_MODE_CLAMP, D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT, DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT,
    DWRITE_TEXT_ALIGNMENT, DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows_numerics::{Matrix3x2, Vector2};

/// Alpha of the global selected-row block ("遮罩浓度 90%").
pub const SELECTION_BLOCK_ALPHA: f32 = 0.90;

/// Immutable per-frame visual context passed to every `glass-ui` component.
#[derive(Clone, Copy)]
pub struct GlassContext<'a> {
    pub theme: &'a ThemeConfig,
    pub is_dark: bool,
    pub accent: ColorF,
    pub appears_active: bool,
    pub reduce_transparency: bool,
    pub contrast: glass_core::ContrastPreference,
    pub glass: ResolvedGlassSurface,
    pub overlay_glass: ResolvedGlassSurface,
    pub tint: ColorF,
    pub backdrop: &'a GpuTarget,
    pub crisp_backdrop: &'a GpuTarget,
    pub overlay_backdrop: &'a GpuTarget,
}

impl<'a> GlassContext<'a> {
    /// Builds the standard page/chrome context after page content has been recorded.
    ///
    /// This runs the `Chrome`-role blur from `pool.page` into `pool.blur_b` and wires all
    /// three backdrop slots to engine-owned targets, so callers no longer fill nine fields
    /// by hand or guess which `role_tmp` belongs to which overlay.
    ///
    /// # Panics
    /// Panics when any Direct2D recording is still active (for example while `pool.page` is
    /// being recorded). Finish the page with `engine.end_d2d()`, blit/prepare the backdrop,
    /// then build the context. If you only need theme colors inside a page recording, use
    /// `ThemeConfig::text_primary` / `text_secondary` directly instead of a `GlassContext`.
    pub fn from_engine(
        engine: &'a GlassEngine,
        theme: &'a ThemeConfig,
        is_dark: bool,
        accent: ColorF,
    ) -> Self {
        assert!(
            engine.active_d2d_layer().is_none(),
            "GlassContext::from_engine() cannot run while a {:?} Direct2D recording is active: \
             call end_d2d() first, blit/prepare the backdrop, then build the glass context.",
            engine.active_d2d_layer().unwrap()
        );
        let res = theme.resolve_role(GlassSurfaceRole::Chrome, is_dark);
        let overlay_res = theme.resolve_role(GlassSurfaceRole::Popover, is_dark);
        engine.blur_pass(
            &engine.pool.page,
            &engine.pool.blur_a,
            &engine.pool.blur_b,
            res.blur_dp * engine.dpi_scale,
            res.saturation.min(1.25),
        );
        Self {
            theme,
            is_dark,
            accent,
            appears_active: theme.appears_active,
            reduce_transparency: theme.reduce_transparency,
            contrast: glass_core::ContrastPreference::Standard,
            glass: res,
            overlay_glass: overlay_res,
            tint: res.tint_color,
            backdrop: &engine.pool.blur_b,
            crisp_backdrop: &engine.pool.page,
            overlay_backdrop: &engine.pool.role_tmp,
        }
    }

    /// Builds a `GlassContext` without running any blur pass (used when an opaque
    /// `FullScreenCover` occludes the base page and will capture its own layered backdrop).
    pub fn from_engine_unblurred(
        engine: &'a GlassEngine,
        theme: &'a ThemeConfig,
        is_dark: bool,
        accent: ColorF,
    ) -> Self {
        let res = theme.resolve_role(GlassSurfaceRole::Chrome, is_dark);
        let overlay_res = theme.resolve_role(GlassSurfaceRole::Popover, is_dark);
        Self {
            theme,
            is_dark,
            accent,
            appears_active: theme.appears_active,
            reduce_transparency: theme.reduce_transparency,
            contrast: glass_core::ContrastPreference::Standard,
            glass: res,
            overlay_glass: overlay_res,
            tint: res.tint_color,
            backdrop: &engine.pool.blur_b,
            crisp_backdrop: &engine.pool.page,
            overlay_backdrop: &engine.pool.role_tmp,
        }
    }

    /// Snapshots the current backbuffer into `pool.combined`, runs a fast half-resolution
    /// `Chrome`-role blur into `pool.pyr_18` (~8× less GPU work than full-res, without trampling
    /// `pool.blur_b`'s page cache), and returns a `GlassContext` sampling the live backbuffer layer.
    pub fn from_backbuffer(
        engine: &'a GlassEngine,
        theme: &'a ThemeConfig,
        is_dark: bool,
        accent: ColorF,
    ) -> Self {
        assert!(
            engine.active_d2d_layer().is_none(),
            "GlassContext::from_backbuffer() cannot run while a {:?} Direct2D recording is active",
            engine.active_d2d_layer().unwrap()
        );
        let res = theme.resolve_role(GlassSurfaceRole::Chrome, is_dark);
        let has_snapshot = engine.snapshot_backbuffer_to_combined();
        if !has_snapshot {
            return Self::from_engine_unblurred(engine, theme, is_dark, accent);
        }
        // Half-resolution separable blur (`w/2 × h/2`, half radius) preserves identical visual
        // smoothness for Chrome frost while keeping 60fps animated covers lightweight on iGPUs.
        engine.blur_pass(
            &engine.pool.combined,
            &engine.pool.pyr_tmp_a,
            &engine.pool.pyr_18,
            res.blur_dp * engine.dpi_scale * 0.5,
            res.saturation.min(1.25),
        );
        Self {
            theme,
            is_dark,
            accent,
            appears_active: theme.appears_active,
            reduce_transparency: theme.reduce_transparency,
            contrast: glass_core::ContrastPreference::Standard,
            glass: res,
            overlay_glass: theme.resolve_role(GlassSurfaceRole::Popover, is_dark),
            tint: res.tint_color,
            backdrop: &engine.pool.pyr_18,
            crisp_backdrop: &engine.pool.combined,
            overlay_backdrop: &engine.pool.pyr_32,
        }
    }

    /// Returns this context resolved for another surface role (material, tint and corner
    /// radius inputs), without rerunning a blur. Useful for chrome (`Chrome`),
    /// `GlassInspector` (`Inspector`) or a custom solid-overlay slot.
    pub fn with_role(&self, role: GlassSurfaceRole) -> GlassContext<'a> {
        let res = self.theme.resolve_role_with_reduce(role, self.is_dark, self.reduce_transparency);
        GlassContext {
            glass: res,
            overlay_glass: res,
            tint: res.tint_color,
            ..*self
        }
    }

    /// Resolves `role`, blurs the recorded page into the engine's full-resolution
    /// `role_tmp` target for that role, and returns a context wired to it.
    ///
    /// Overlay components in this crate call this internally, so a normal caller only
    /// needs the base context. The returned context points **both** `backdrop` and
    /// `overlay_backdrop` (plus `crisp_backdrop`) at `role_tmp`, so glass children drawn
    /// inside a sheet/popover (for example a prominent action button) sample the role blur
    /// instead of the page's Chrome blur.
    ///
    /// # Panics
    /// Panics when any Direct2D recording is still active, because the role blur switches the
    /// render target. Call `end_d2d()` before resolving an overlay context.
    pub fn overlay<'b>(&self, engine: &'b GlassEngine, role: GlassSurfaceRole) -> GlassContext<'b>
    where
        'a: 'b,
    {
        assert!(
            engine.active_d2d_layer().is_none(),
            "GlassContext::overlay() cannot run while a {:?} Direct2D recording is active: \
             call end_d2d() before resolving the overlay backdrop.",
            engine.active_d2d_layer().unwrap()
        );
        let res = self.theme.resolve_role_with_reduce(role, self.is_dark, self.reduce_transparency);
        let is_live_combined = std::ptr::eq(self.crisp_backdrop, &engine.pool.combined);
        let target: &GpuTarget = if is_live_combined {
            engine.blur_pass(
                self.crisp_backdrop,
                &engine.pool.pyr_tmp_b,
                &engine.pool.pyr_32,
                res.blur_dp * engine.dpi_scale * 0.5,
                res.saturation.min(1.25),
            );
            &engine.pool.pyr_32
        } else {
            engine.blur_pass(
                self.crisp_backdrop,
                &engine.pool.blur_a,
                &engine.pool.role_tmp,
                res.blur_dp * engine.dpi_scale,
                res.saturation.min(1.25),
            );
            &engine.pool.role_tmp
        };
        GlassContext {
            theme: self.theme,
            is_dark: self.is_dark,
            accent: self.accent,
            appears_active: self.appears_active,
            reduce_transparency: self.reduce_transparency,
            contrast: self.contrast,
            glass: res,
            overlay_glass: res,
            tint: res.tint_color,
            backdrop: target,
            crisp_backdrop: if is_live_combined { self.crisp_backdrop } else { target },
            overlay_backdrop: target,
        }
    }

    #[inline]
    pub fn txt_primary(&self) -> ColorF {
        self.theme.text_primary(self.is_dark)
    }

    #[inline]
    pub fn txt_secondary(&self) -> ColorF {
        self.theme.text_secondary(self.is_dark)
    }

    #[inline]
    pub fn separator(&self) -> ColorF {
        self.theme.separator(self.is_dark)
    }

    #[inline]
    pub fn card_bg(&self) -> ColorF {
        self.theme.card_bg(self.is_dark)
    }

    #[inline]
    pub fn card_border(&self) -> ColorF {
        self.theme.card_border(self.is_dark)
    }

    /// Resolved corner radius for `role`, clamped to half the element's smaller side.
    #[inline]
    pub fn corner_radius(&self, role: GlassSurfaceRole, rect: Rect) -> f32 {
        // Role radius clamped to half the shorter side — and a square rect is always a
        // perfect circle (`glass_core::corner_radius_for_shape`, R8 shape rule).
        glass_core::corner_radius_for_shape(rect, self.theme.corner_radius_for(role).max(0.0))
    }

    /// Global selected-row block style shared by menus, pickers and the command palette:
    /// the accent color at 90% alpha, with a concentric corner radius
    /// (`container_radius − inset`, clamped to half the row height).
    #[inline]
    pub fn selection_block(&self, role: GlassSurfaceRole, row: Rect, inset: f32) -> (ColorF, f32) {
        let fill = self.accent.with_alpha(SELECTION_BLOCK_ALPHA);
        let radius = (self.theme.corner_radius_for(role) - inset).clamp(0.0, row.h * 0.5);
        (fill, radius)
    }

    /// Subtle neutral surface fill for non-glass hover / secondary states.
    #[inline]
    pub fn subtle_fill(&self) -> ColorF {
        if self.is_dark {
            ColorF::rgba(1.0, 1.0, 1.0, 0.08)
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.05)
        }
    }
}

#[inline]
pub fn d2d_rect(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x,
        top: r.y,
        right: r.right(),
        bottom: r.bottom(),
    }
}

#[inline]
pub fn d2d_rrect(r: Rect, radius: f32) -> D2D1_ROUNDED_RECT {
    // Shape rule (`glass_core::corner_radius_for_shape`): a square rect is a perfect circle
    // (radius = half the side) whatever radius was requested; any other rect clamps to
    // `0..=min(w, h) / 2`. Every D2D rounded rect (fills, strokes, clip masks) goes through
    // here, so D2D shapes always match the circular glass surface drawn by the engine.
    let rad = glass_core::corner_radius_for_shape(r, radius);
    D2D1_ROUNDED_RECT {
        rect: d2d_rect(r),
        radiusX: rad,
        radiusY: rad,
    }
}

#[inline]
pub fn color_f(c: ColorF) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: c.r,
        g: c.g,
        b: c.b,
        a: c.a,
    }
}

#[inline]
pub fn scale_about_center(r: Rect, s: f32) -> Rect {
    let nw = r.w * s;
    let nh = r.h * s;
    Rect::new(r.center_x() - nw * 0.5, r.center_y() - nh * 0.5, nw, nh)
}

/// Exact concentric inner corner radius for a nested pill/row/card inside a rounded container:
/// `inner_r = (outer_r - inset).clamp(0.0, inner.w.min(inner.h) * 0.5)`.
#[inline]
pub fn concentric_radius(outer_r: f32, inset: f32, inner: Rect) -> f32 {
    (outer_r - inset).clamp(0.0, inner.w.min(inner.h) * 0.5)
}

/// Converts a `press_scale` (rest = `1.0`) into normalized press intensity `0.0..=1.0`.
///
/// Press feedback *swells*: while held, `press_scale` is `> 1.0` (default `1.0 -> 1.085`), so
/// intensity is measured as `(press_scale - 1.0) / DEFAULT_SCALE_DEPTH`. Rest (`1.0`), the
/// brief elastic undershoot below `1.0` on release, and any out-of-range low value all clamp
/// to `0.0`, so pressed-state visuals (veil, highlight, `.pressed(..)`) fade out cleanly.
#[inline]
pub fn press_intensity(press_scale: f32) -> f32 {
    ((press_scale - 1.0) / PressFeedback::DEFAULT_SCALE_DEPTH).clamp(0.0, 1.0)
}

/// Subtle monochrome inner veil used when glass/bordered buttons are actively pressed.
#[inline]
pub fn press_veil(is_dark: bool, press_t: f32) -> ColorF {
    let t = press_t.clamp(0.0, 1.0);
    if is_dark {
        ColorF::rgba(1.0, 1.0, 1.0, 0.14 * t)
    } else {
        ColorF::rgba(0.0, 0.0, 0.0, 0.095 * t)
    }
}

pub fn make_linear_gradient(
    engine: &GlassEngine,
    start: (f32, f32),
    end: (f32, f32),
    stops: &[(f32, ColorF)],
) -> Option<ID2D1LinearGradientBrush> {
    let d2d_stops: Vec<D2D1_GRADIENT_STOP> = stops
        .iter()
        .map(|(pos, col)| D2D1_GRADIENT_STOP {
            position: *pos,
            color: color_f(*col),
        })
        .collect();
    unsafe {
        let coll = engine
            .d2d_dc
            .CreateGradientStopCollection(
                &d2d_stops,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_BUFFER_PRECISION_8BPC_UNORM,
                D2D1_EXTEND_MODE_CLAMP,
                D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED,
            )
            .ok()?;
        engine
            .d2d_dc
            .CreateLinearGradientBrush(
                &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                    startPoint: Vector2 {
                        X: start.0,
                        Y: start.1,
                    },
                    endPoint: Vector2 { X: end.0, Y: end.1 },
                },
                None,
                &coll,
            )
            .ok()
    }
}

pub fn make_radial_gradient(
    engine: &GlassEngine,
    center: (f32, f32),
    rx: f32,
    ry: f32,
    stops: &[(f32, ColorF)],
) -> Option<ID2D1RadialGradientBrush> {
    let d2d_stops: Vec<D2D1_GRADIENT_STOP> = stops
        .iter()
        .map(|(pos, col)| D2D1_GRADIENT_STOP {
            position: *pos,
            color: color_f(*col),
        })
        .collect();
    unsafe {
        let coll = engine
            .d2d_dc
            .CreateGradientStopCollection(
                &d2d_stops,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_BUFFER_PRECISION_8BPC_UNORM,
                D2D1_EXTEND_MODE_CLAMP,
                D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED,
            )
            .ok()?;
        engine
            .d2d_dc
            .CreateRadialGradientBrush(
                &D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                    center: Vector2 {
                        X: center.0,
                        Y: center.1,
                    },
                    gradientOriginOffset: Vector2 { X: 0.0, Y: 0.0 },
                    radiusX: rx,
                    radiusY: ry,
                },
                None,
                &coll,
            )
            .ok()
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_text(
    engine: &GlassEngine,
    text: &str,
    rect: Rect,
    size_dp: f32,
    weight: DWRITE_FONT_WEIGHT,
    color: ColorF,
    h_align: DWRITE_TEXT_ALIGNMENT,
    v_align: DWRITE_PARAGRAPH_ALIGNMENT,
    wrap: bool,
) {
    if let (Ok(fmt), Ok(brush)) = (
        engine.text_format_cached(size_dp, weight, h_align, v_align, wrap),
        engine.brush(color),
    ) {
        let ws = HSTRING::from(text);
        unsafe {
            engine.d2d_dc.DrawText(
                &ws,
                &fmt,
                &d2d_rect(rect),
                &brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}

pub fn fill_rrect(engine: &GlassEngine, r: Rect, radius: f32, color: ColorF) {
    if let Ok(b) = engine.brush(color) {
        unsafe {
            engine
                .d2d_dc
                .FillRoundedRectangle(&d2d_rrect(r, radius), &b)
        };
    }
}

pub fn fill_rect(engine: &GlassEngine, r: Rect, color: ColorF) {
    if let Ok(b) = engine.brush(color) {
        unsafe { engine.d2d_dc.FillRectangle(&d2d_rect(r), &b) };
    }
}

pub fn stroke_rrect(engine: &GlassEngine, r: Rect, radius: f32, color: ColorF, width: f32) {
    if let Ok(b) = engine.brush(color) {
        unsafe {
            engine
                .d2d_dc
                .DrawRoundedRectangle(&d2d_rrect(r, radius), &b, width, None)
        };
    }
}

/// Clamps a rounded-clip corner radius to what fits inside `rect`:
/// `0.0..=min(rect.w, rect.h) / 2`; **a square `rect` always resolves to a perfect circle**
/// (`min(w, h) / 2`, see `glass_core::corner_radius_for_shape`).
///
/// Empty (non-positive width or height) rects, non-positive radii and NaN all resolve to
/// `0.0`; infinite radii clamp to half the shorter side. Pure so it can be unit-tested
/// without a GPU.
#[inline]
pub fn rounded_clip_radius(rect: Rect, radius: f32) -> f32 {
    // Same shape rule as `d2d_rrect`: square clip rects become circular masks.
    glass_core::corner_radius_for_shape(rect, radius)
}

/// Pops the Direct2D layer pushed by [`rounded_clip`] when the closure returns **or unwinds**,
/// returning the layer to the engine's reusable pool so subsequent clips avoid COM allocations.
struct RoundedClipLayer<'a> {
    engine: &'a GlassEngine,
    layer: Option<ID2D1Layer>,
}

impl Drop for RoundedClipLayer<'_> {
    fn drop(&mut self) {
        // `ID2D1DeviceContext` reaches `PopLayer` through its `ID2D1RenderTarget` deref.
        unsafe { self.engine.d2d_dc.PopLayer() };
        if let Some(layer) = self.layer.take() {
            self.engine.release_layer(layer);
        }
    }
}

/// Clips subsequent Direct2D drawing in `f` to a rounded rectangle using a geometric-mask
/// layer (`PushLayer` with `D2D1_LAYER_PARAMETERS1`, `opacity: 1.0`).
///
/// Call this **inside an active Direct2D recording** (after `engine.begin_d2d(..)` /
/// [`d2d_session`] started a session, or while an offscreen layer is recording): the clip
/// applies to whatever render target is currently bound. The radius is clamped to
/// `min(rect.w, rect.h) / 2` (see [`rounded_clip_radius`]). Drawing inside `f` is ordinary
/// raw Direct2D / primitives code (`fill_rrect`, `draw_icon`, `Text::draw`, ...).
///
/// - `rect` with non-positive width or height: the closure runs **unclipped** (no layer is
///   pushed).
/// - `radius <= 0.0` or NaN (non-empty rect): an axis-aligned rectangle mask still clips to
///   `rect`.
/// - Geometry or layer creation failure (lost/unsupported device): degrades to running `f`
///   unclipped instead of losing the frame to a panic.
///
/// The pushed layer is popped when `f` returns, and also when `f` unwinds. `f` must not end
/// the Direct2D session it was called in (or otherwise unbalance layers): the pop happens
/// after `f` finishes.
///
/// ```ignore
/// // Inside a handler with no active Direct2D recording:
/// glass_ui::d2d_session(engine, |engine| {
///     glass_ui::rounded_clip(engine, card, 14.0, || {
///         glass_ui::fill_rect(engine, card, wallpaper_tint);
///         glass_ui::Text::new("Clipped to the card").draw(engine, label_rect);
///     });
/// });
/// ```
///
/// # Panics
/// Panics when no Direct2D recording is active at entry (there would be no render target to
/// clip).
pub fn rounded_clip<R>(engine: &GlassEngine, rect: Rect, radius: f32, f: impl FnOnce() -> R) -> R {
    assert!(
        engine.active_d2d_layer().is_some(),
        "rounded_clip() must be called inside an active Direct2D recording (begin_d2d() / d2d_session()); there is no bound render target to clip"
    );
    if !(rect.w > 0.0) || !(rect.h > 0.0) {
        // Degenerate rect: run the closure unclipped rather than pushing a degenerate mask.
        return f();
    }
    let rad = rounded_clip_radius(rect, radius);
    // Build the mask geometry. Both factories hand back a concrete geometry interface;
    // `cast` (via `windows::core::Interface`) yields the `ID2D1Geometry` the layer wants.
    let geometry: ID2D1Geometry = unsafe {
        let created: Result<ID2D1Geometry, windows::core::Error> = if rad > 0.0 {
            engine
                .d2d_factory
                .CreateRoundedRectangleGeometry(&d2d_rrect(rect, rad))
                .and_then(|geo| geo.cast().map_err(Into::into))
        } else {
            engine
                .d2d_factory
                .CreateRectangleGeometry(&d2d_rect(rect))
                .and_then(|geo| geo.cast().map_err(Into::into))
        };
        match created {
            Ok(geometry) => geometry,
            // A lost/unsupported device must not panic mid-frame: draw without the clip.
            Err(_) => return f(),
        }
    };
    let layer = match engine.acquire_layer() {
        Ok(layer) => layer,
        Err(_) => return f(),
    };
    let mut params = D2D1_LAYER_PARAMETERS1 {
        contentBounds: D2D_RECT_F {
            left: f32::NEG_INFINITY,
            top: f32::NEG_INFINITY,
            right: f32::INFINITY,
            bottom: f32::INFINITY,
        },
        geometricMask: ManuallyDrop::new(Some(geometry)),
        maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
        maskTransform: Matrix3x2::identity(),
        opacity: 1.0,
        opacityBrush: ManuallyDrop::new(None),
        layerOptions: D2D1_LAYER_OPTIONS1_NONE,
    };
    unsafe {
        engine.d2d_dc.PushLayer(&params, Some(&layer));
    }
    // `PushLayer` consumed the description synchronously; reclaim the mask reference so the
    // `ManuallyDrop` does not leak one COM ref per call. Declaration order matters: the
    // guard below drops first (popping the layer and returning it to the pool) and only then
    // is the geometry resource released.
    let _geometry: Option<ID2D1Geometry> = unsafe { ManuallyDrop::take(&mut params.geometricMask) };
    let _clip = RoundedClipLayer {
        engine,
        layer: Some(layer),
    };
    f()
}

/// Applies a smooth vertical alpha feather mask (`top_dp` fade-in, `bottom_dp` fade-out) to all
/// Direct2D drawing executed inside `f`, mirroring SwiftUI `.mask(LinearGradient(...))`.
/// Requires an active Direct2D session.
pub fn vertical_fade_mask<R>(
    engine: &GlassEngine,
    rect: Rect,
    top_dp: f32,
    bottom_dp: f32,
    f: impl FnOnce() -> R,
) -> R {
    if rect.w <= 1.0 || rect.h <= 2.0 || (top_dp <= 0.5 && bottom_dp <= 0.5) {
        return f();
    }
    let h = rect.h;
    let t0 = (top_dp.max(0.0) / h).clamp(0.0, 0.45);
    let t1 = (1.0 - (bottom_dp.max(0.0) / h)).clamp(0.55, 1.0);
    let stops = [
        (0.0, ColorF::rgba(1.0, 1.0, 1.0, if t0 > 0.001 { 0.0 } else { 1.0 })),
        (t0, ColorF::WHITE),
        (t1, ColorF::WHITE),
        (1.0, ColorF::rgba(1.0, 1.0, 1.0, if t1 < 0.999 { 0.0 } else { 1.0 })),
    ];
    let Some(grad) = make_linear_gradient(engine, (rect.x, rect.y), (rect.x, rect.bottom()), &stops)
    else {
        return f();
    };
    let Ok(brush) = grad.cast::<windows::Win32::Graphics::Direct2D::ID2D1Brush>() else {
        return f();
    };
    let Ok(layer) = engine.acquire_layer() else {
        return f();
    };
    let mut params = D2D1_LAYER_PARAMETERS1 {
        contentBounds: d2d_rect(rect),
        geometricMask: ManuallyDrop::new(None),
        maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
        maskTransform: Matrix3x2::identity(),
        opacity: 1.0,
        opacityBrush: ManuallyDrop::new(Some(brush)),
        layerOptions: D2D1_LAYER_OPTIONS1_NONE,
    };
    unsafe {
        engine.d2d_dc.PushLayer(&params, Some(&layer));
    }
    let _brush: Option<windows::Win32::Graphics::Direct2D::ID2D1Brush> =
        unsafe { ManuallyDrop::take(&mut params.opacityBrush) };
    let _guard = RoundedClipLayer {
        engine,
        layer: Some(layer),
    };
    f()
}

/// A normalized vector path command for caller-supplied icons. Coordinates are in
/// -1.0..=1.0 around the icon centre and are mapped to the requested render size.
#[derive(Debug, Clone, Copy)]
pub enum IconPathCommand {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    CubicTo(f32, f32, f32, f32, f32, f32),
    Close,
}

/// Static custom icon path. Define it as a static and pass a reference to Icon::Custom.
///
/// Paths are stroked (outline) by default. Build a filled path with [`IconPath::filled`]:
/// its figures are closed and rendered with `FillGeometry`, and the `stroke_w` argument
/// of [`draw_icon`] is ignored. Construct paths with [`IconPath::new`] / [`IconPath::filled`]
/// rather than struct literals so the fill mode stays an implementation detail.
#[derive(Debug, Clone, Copy)]
pub struct IconPath {
    pub commands: &'static [IconPathCommand],
    fill: bool,
}

impl IconPath {
    /// Creates a stroked (outline) custom icon.
    pub const fn new(commands: &'static [IconPathCommand]) -> Self {
        Self {
            commands,
            fill: false,
        }
    }

    /// Creates a filled custom icon. Figures that are not explicitly closed are closed
    /// implicitly; rendering uses `FillGeometry` instead of `DrawGeometry`.
    pub const fn filled(commands: &'static [IconPathCommand]) -> Self {
        Self {
            commands,
            fill: true,
        }
    }

    /// Returns `true` when this path renders in fill mode.
    pub const fn is_filled(&self) -> bool {
        self.fill
    }
}

// Static paths have a stable identity; comparing by pointer keeps Icon cheap and Copy.
impl PartialEq for IconPath {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for IconPath {}

/// Built-in vector icon set: the **Lucide** open-source icon library
/// (<https://lucide.dev>, ISC licence — see `windows/glass-ui/icons/LICENSE-LUCIDE.txt`).
///
/// Every variant maps to one Lucide glyph (`windows/glass-ui/src/icons/lucide_data.rs`,
/// generated from lucide-static; see `icons/gen_lucide.py`). Glyphs are rendered as
/// Direct2D stroked path geometry with Lucide's round-cap / round-join outline contract and
/// optically normalised to their ink bounding box, so any box size (12–32 dp) yields a
/// crisp glyph whose stroke weight scales with it. Sizes come from
/// [`glass_core::IconScale`]; see `crate::icons` for the rendering pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    Grid,
    Sparkle,
    Columns,
    Search,
    Bell,
    Sliders,
    Plus,
    Minimize,
    Close,
    Copy,
    Palette,
    Trash,
    Check,
    Share,
    Heart,
    Bookmark,
    Play,
    Star,
    Download,
    More,
    Folder,
    Link,
    Refresh,
    Minus,
    ChevronLeft,
    ChevronUp,
    ChevronDown,
    ChevronRight,
    Eye,
    EyeOff,
    Info,
    Warning,
    Eyedropper,
    Sun,
    Moon,
    Lock,
    Gear,
    SidebarLeft,
    SidebarRight,
    Wallet,
    CreditCard,
    Calendar,
    Tag,
    Flag,
    Filter,
    Sort,
    TrendUp,
    TrendDown,
    PieChart,
    Map,
    Location,
    Briefcase,
    Pin,
    Bus,
    Bag,
    Cloud,
    Compass,
    /// Arrow pointer (selection / design tools).
    Cursor,
    /// Counter-clockwise curved arrow (undo).
    Undo,
    /// Clockwise curved arrow (redo).
    Redo,
    /// Outlined rectangle tool.
    Rectangle,
    /// Outlined ellipse tool.
    Circle,
    /// Type / text tool (serifed T).
    Text,
    /// Sticky note with a folded bottom-right corner.
    Sticky,
    /// Diagonal line tool.
    Line,
    /// Picture frame with a sun and mountain ridge.
    Image,
    /// Stacked layers (three lozenges).
    Layers,
    /// Artboard / frame hash symbol.
    Frame,
    /// Open hand (pan / hand tool).
    Hand,
    /// Closed envelope (mail).
    Mail,
    /// Paper plane (send).
    Send,
    /// Left-pointing reply arrow.
    Reply,
    /// Double left-pointing reply-all arrow.
    ReplyAll,
    /// Right-pointing forward arrow.
    Forward,
    /// Archive box with lid and handle slot.
    Archive,
    /// Paperclip attachment.
    Paperclip,
    /// Closed envelope with a filled unread dot.
    MailUnread,
    /// Diagonal pencil (compose / edit).
    Pencil,
    /// Open book (docs / knowledge base).
    Book,
    /// Open book with pages splayed (documentation).
    BookOpen,
    /// Notebook with pen (notes).
    Note,
    /// Clock face (recent / history / time).
    Clock,
    /// Single user silhouette.
    User,
    /// Group of users.
    Users,
    /// Floppy disk (save).
    Save,
    /// Tray with up-arrow (upload / export).
    Upload,
    /// Box with out-arrow (open externally).
    ExternalLink,
    /// Angle-bracket source code.
    Code,
    /// Terminal prompt window.
    Terminal,
    /// Stacked database cylinders.
    Database,
    /// Wi-Fi signal arcs.
    Wifi,
    /// Speaker with sound waves (volume).
    Volume,
    /// Microphone.
    Mic,
    /// Camera.
    Camera,
    /// Printer.
    Printer,
    /// Lightning bolt (fast / automation).
    Zap,
    /// Pulse / activity line.
    Activity,
    /// Shopping cart.
    ShoppingCart,
    /// Wrapped gift.
    Gift,
    /// Musical note.
    Music,
    /// Security shield.
    Shield,
    /// Globe with meridians (language / region).
    Globe,
    /// Flame (trending / hot).
    Flame,
    /// Leaf (eco / nature).
    Leaf,
    /// Water droplet (liquid).
    Droplet,
    /// Coffee cup (break).
    Coffee,
    /// Smiling face (feedback).
    Smile,
    /// Speech bubble (messages / comments).
    MessageCircle,
    /// `@` mention.
    AtSign,
    /// `#` channel / hash.
    Hash,
    /// Aeroplane (travel).
    Plane,
    /// Open folder.
    FolderOpen,
    /// Caller-supplied vector path registered at compile time (no closed enum needed).
    Custom(&'static IconPath),
}

#[allow(clippy::too_many_arguments)]
pub fn draw_icon(
    dc: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    icon: Icon,
    cx: f32,
    cy: f32,
    size: f32,
    stroke_w: f32,
    brush: &ID2D1SolidColorBrush,
) {
    crate::icons::draw_icon(dc, factory, icon, cx, cy, size * 0.5, stroke_w, brush);
}

/// Closes a backbuffer Direct2D session even if the caller's closure unwinds.
struct D2dSessionGuard<'a> {
    engine: &'a GlassEngine,
}

impl Drop for D2dSessionGuard<'_> {
    fn drop(&mut self) {
        self.engine.end_d2d();
    }
}

/// Runs `f` inside a library-managed Direct2D drawing session on the swap-chain backbuffer.
///
/// This is the official helper for hosts and content closures (Sheet / Popover / Disclosure
/// bodies, raw+standard-control mixing, custom report panels, ...) that need raw
/// `engine.d2d_dc` painting without repeating [`GlassEngine::begin_d2d`] /
/// [`GlassEngine::end_d2d`] by hand. It calls `begin_d2d(None, None)`, runs `f`, closes the
/// session with `end_d2d()` (also when `f` panics), and returns `f`'s result.
///
/// Raw primitives such as [`fill_rect`], [`fill_rrect`], [`draw_text`], [`raw_brush`] and direct
/// `engine.d2d_dc` calls are valid inside `f`. Standard glass controls should be drawn after
/// this helper returns (see [`raw_then_controls`]), because glass compositing switches the
/// render target and requires no active Direct2D recording.
///
/// # Nesting and panics
/// - Inside an existing **backbuffer** session (for example a clipped `GlassScrollView`
///   closure) the engine nests by reference count: this pair only bumps the depth and leaves the
///   outer target/clip in place.
/// - Panics (via `begin_d2d`) when an **offscreen** page/mask/blur layer is still recording;
///   finish and end that recording first.
/// - `f` must not call `begin_d2d` / `end_d2d` itself in an unbalanced way. A mismatched
///   session makes `end_d2d()` panic (and would already be a render-phase bug).
///
/// ```ignore
/// let layout = glass_ui::primitives::d2d_session(engine, |engine| {
///     glass_ui::primitives::fill_rect(engine, row, accent);
///     row // return any value from the raw drawing block
/// });
/// // No Direct2D recording is active here: safe to draw glass controls next.
/// ```
pub fn d2d_session<R>(engine: &GlassEngine, f: impl FnOnce(&GlassEngine) -> R) -> R {
    engine.begin_d2d(None, None);
    let _guard = D2dSessionGuard { engine };
    f(engine)
}

/// Runs raw Direct2D drawing first, then standard control rendering with no active D2D.
///
/// `raw` is executed inside [`d2d_session`] and that session is **closed before** `controls`
/// runs, so a host can paint a custom chart / report block with `engine.d2d_dc` and then call
/// ordinary glass controls, content-closure hosts (Sheet / Popover / Disclosure) or a
/// `GlassContext::overlay` in the same handler. Results are returned together as
/// `(raw_result, controls_result)`.
///
/// This boundary is what glass compositing needs: standard glass controls switch the GPU
/// render target and therefore must start with no Direct2D recording active. Use
/// [`d2d_session`] directly when you are already inside an enclosing (backbuffer) clip and only
/// need the raw part; do not call `raw_then_controls` from inside another session.
///
/// # Panics
/// Panics when called while any Direct2D recording is already active (the `controls` closure
/// could not then run without an active session), and whenever [`d2d_session`] panics. If
/// `raw` panics, the raw session is closed on unwind and `controls` is never invoked.
pub fn raw_then_controls<R, C>(
    engine: &GlassEngine,
    raw: impl FnOnce(&GlassEngine) -> R,
    controls: impl FnOnce() -> C,
) -> (R, C) {
    assert!(
        engine.active_d2d_layer().is_none(),
        "raw_then_controls() must be called with no active Direct2D recording: end the outer \
         begin_d2d() session first. Inside an enclosing clip, use d2d_session() for the raw \
         block and draw controls only after the outer session ends."
    );
    let raw_result = d2d_session(engine, raw);
    debug_assert!(
        engine.active_d2d_layer().is_none(),
        "raw_then_controls(): the raw session unexpectedly left a Direct2D recording active"
    );
    let controls_result = controls();
    (raw_result, controls_result)
}

/// Shared Direct2D helpers for rendering `SmoothGlassPopup` overlays onto an arbitrary
/// `ID2D1DeviceContext` so out-of-window popups share 100% identical visuals with in-window ones.
pub fn raw_brush(dc: &ID2D1DeviceContext, c: ColorF) -> Option<ID2D1SolidColorBrush> {
    unsafe { dc.CreateSolidColorBrush(&color_f(c), None).ok() }
}

pub fn raw_fill_rrect(dc: &ID2D1DeviceContext, r: Rect, radius: f32, c: ColorF) {
    if let Some(b) = raw_brush(dc, c) {
        unsafe { dc.FillRoundedRectangle(&d2d_rrect(r, radius), &b) };
    }
}

pub fn raw_fill_rect(dc: &ID2D1DeviceContext, r: Rect, c: ColorF) {
    if let Some(b) = raw_brush(dc, c) {
        unsafe { dc.FillRectangle(&d2d_rect(r), &b) };
    }
}

#[allow(clippy::too_many_arguments)]
pub fn raw_draw_text(
    dc: &ID2D1DeviceContext,
    dwrite: &windows::Win32::Graphics::DirectWrite::IDWriteFactory,
    text: &str,
    rect: Rect,
    size_dp: f32,
    weight: DWRITE_FONT_WEIGHT,
    color: ColorF,
    h_align: DWRITE_TEXT_ALIGNMENT,
    v_align: DWRITE_PARAGRAPH_ALIGNMENT,
) {
    let family = HSTRING::from("Microsoft YaHei UI");
    let locale = HSTRING::from("zh-CN");
    let fmt = unsafe {
        dwrite.CreateTextFormat(
            &family,
            None,
            weight,
            windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STYLE_NORMAL,
            windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH_NORMAL,
            size_dp,
            &locale,
        )
    };
    if let (Ok(fmt), Some(b)) = (fmt, raw_brush(dc, color)) {
        let ws = HSTRING::from(text);
        unsafe {
            let _ = fmt.SetTextAlignment(h_align);
            let _ = fmt.SetParagraphAlignment(v_align);
            let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            dc.DrawText(
                &ws,
                &fmt,
                &d2d_rect(rect),
                &b,
                D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRIANGLE: [IconPathCommand; 4] = [
        IconPathCommand::MoveTo(0.0, -0.8),
        IconPathCommand::LineTo(0.8, 0.8),
        IconPathCommand::LineTo(-0.8, 0.8),
        IconPathCommand::Close,
    ];

    static OUTLINE_TRIANGLE: IconPath = IconPath::new(&TRIANGLE);
    static FILLED_TRIANGLE: IconPath = IconPath::filled(&TRIANGLE);

    #[test]
    fn press_intensity_measures_swell_above_rest() {
        // Rest: no press.
        assert_eq!(press_intensity(1.0), 0.0);
        // Elastic undershoot during the release rebound (scale < 1.0) is not a press.
        assert_eq!(press_intensity(0.991), 0.0);
        assert_eq!(press_intensity(0.915), 0.0);
        // Pressed: the control has swollen above 1.0 → intensity grows 0 → 1.
        let half = press_intensity(1.0 + PressFeedback::DEFAULT_SCALE_DEPTH * 0.5);
        assert!((half - 0.5).abs() < 1.0e-5, "half swell → press_t = 0.5, got {half}");
        let full = press_intensity(1.0 + PressFeedback::DEFAULT_SCALE_DEPTH);
        assert!((full - 1.0).abs() < 1.0e-5, "full swell → press_t = 1.0, got {full}");
        // Over-swell clamps instead of exceeding 1.0 (guards veil / tint alpha math).
        assert_eq!(press_intensity(1.2), 1.0);
        // A swollen tap clears the `.pressed(..)` threshold (> 0.05); rest does not.
        assert!(press_intensity(1.0 + PressFeedback::DEFAULT_SCALE_DEPTH * 0.06) > 0.05);
        assert!(press_intensity(1.0) <= 0.05);
        // Swell + release cycle through the real spring keeps the two consistent.
        let mut pf = PressFeedback::new();
        pf.press();
        for _ in 0..20 {
            pf.step(0.01);
        }
        let held = pf.scale_for_depth(PressFeedback::DEFAULT_SCALE_DEPTH);
        assert!(held > 1.0 && press_intensity(held) > 0.99, "held button is fully pressed: scale={held}");
        pf.release();
        for _ in 0..100 {
            pf.step(0.01);
        }
        let rest = pf.scale_for_depth(PressFeedback::DEFAULT_SCALE_DEPTH);
        assert!((rest - 1.0).abs() < 0.002, "released button returns to rest, got {rest}");
        assert_eq!(press_intensity(rest), 0.0);
    }

    #[test]
    fn icon_path_new_is_stroked_by_default() {
        let path = IconPath::new(&TRIANGLE);
        assert_eq!(path.commands.len(), 4);
        assert!(!path.is_filled());
    }

    #[test]
    fn icon_path_filled_sets_fill_mode_and_keeps_commands() {
        let path = IconPath::filled(&TRIANGLE);
        assert_eq!(path.commands.len(), TRIANGLE.len());
        assert!(matches!(
            path.commands[0],
            IconPathCommand::MoveTo(x, y) if x == 0.0 && y == -0.8
        ));
        assert!(path.is_filled());
        // const constructor usable in static/const context
        const CONST_FILLED: IconPath = IconPath::filled(&TRIANGLE);
        assert!(CONST_FILLED.is_filled());
    }

    #[test]
    fn icon_custom_keeps_static_path_identity_and_fill_flag() {
        assert_eq!(
            OUTLINE_TRIANGLE.commands.len(),
            FILLED_TRIANGLE.commands.len()
        );
        assert!(!OUTLINE_TRIANGLE.is_filled());
        assert!(FILLED_TRIANGLE.is_filled());
        assert_eq!(
            Icon::Custom(&OUTLINE_TRIANGLE),
            Icon::Custom(&OUTLINE_TRIANGLE)
        );
        assert_ne!(
            Icon::Custom(&OUTLINE_TRIANGLE),
            Icon::Custom(&FILLED_TRIANGLE)
        );
        assert_ne!(
            Icon::Custom(&FILLED_TRIANGLE),
            Icon::Custom(&OUTLINE_TRIANGLE)
        );
        assert_eq!(Icon::Lock, Icon::Lock);
        assert_ne!(Icon::Lock, Icon::Gear);
    }

    #[test]
    fn business_icons_are_copy_equality_comparable_and_distinct() {
        fn assert_traits<T: Copy + PartialEq + Eq + std::fmt::Debug>() {}
        assert_traits::<Icon>();
        let icons = [
            Icon::Wallet,
            Icon::CreditCard,
            Icon::Calendar,
            Icon::Tag,
            Icon::Flag,
            Icon::Filter,
            Icon::Sort,
            Icon::TrendUp,
            Icon::TrendDown,
            Icon::PieChart,
        ];
        for (i, a) in icons.iter().enumerate() {
            for (j, b) in icons.iter().enumerate() {
                assert_eq!(i == j, a == b, "variant {i} vs {j}");
            }
        }
        // Existing icons keep their identity next to the new variants, and Copy is intact.
        assert_ne!(Icon::Wallet, Icon::CreditCard);
        assert_ne!(Icon::TrendUp, Icon::TrendDown);
        assert_ne!(Icon::Calendar, Icon::Tag);
        assert_ne!(Icon::Lock, Icon::Calendar);
        let copied = icons[0];
        assert_eq!(copied, Icon::Wallet);
    }

    #[test]
    fn square_clip_rects_and_rrects_become_true_circles() {
        let square = Rect::new(10.0, 10.0, 38.0, 38.0);
        // Any requested radius resolves to the half side (19 dp) for a square clip mask.
        for requested in [0.0, 6.0, 12.0, 18.0, 19.0, 99.0, f32::NAN] {
            assert_eq!(rounded_clip_radius(square, requested), 19.0);
        }
        // D2D rounded rects use the same rule, so fills / strokes / clips agree.
        let rr = d2d_rrect(square, 12.0);
        assert_eq!((rr.radiusX, rr.radiusY), (19.0, 19.0));
        // A near-square 40 x 36 rect is not a square: it keeps its requested radius.
        let tallish = Rect::new(0.0, 0.0, 40.0, 36.0);
        assert_eq!(rounded_clip_radius(tallish, 12.0), 12.0);
        assert_eq!(d2d_rrect(tallish, 12.0).radiusX, 12.0);
    }

    #[test]
    fn rounded_clip_radius_clamps_to_half_the_shorter_side() {
        let r = Rect::new(10.0, 20.0, 300.0, 120.0);
        assert_eq!(rounded_clip_radius(r, 18.0), 18.0);
        assert_eq!(rounded_clip_radius(r, 0.0), 0.0);
        assert_eq!(rounded_clip_radius(r, -5.0), 0.0);
        assert_eq!(rounded_clip_radius(r, f32::NAN), 0.0);
        // Values above half the shorter side (including +inf) clamp to 60.
        assert_eq!(rounded_clip_radius(r, 500.0), 60.0);
        assert_eq!(rounded_clip_radius(r, f32::INFINITY), 60.0);
        // Degenerate / negative rects never produce a positive radius.
        assert_eq!(
            rounded_clip_radius(Rect::new(0.0, 0.0, 10.0, 0.0), 8.0),
            0.0
        );
        assert_eq!(
            rounded_clip_radius(Rect::new(0.0, 0.0, 0.0, 10.0), 8.0),
            0.0
        );
        assert_eq!(
            rounded_clip_radius(Rect::new(0.0, 0.0, -10.0, 30.0), 8.0),
            0.0
        );
        assert_eq!(
            rounded_clip_radius(Rect::new(0.0, 0.0, 10.0, -30.0), 8.0),
            0.0
        );
        // Square and nearly square rects clamp on the smaller side.
        assert_eq!(
            rounded_clip_radius(Rect::new(0.0, 0.0, 20.0, 20.0), 50.0),
            10.0
        );
        assert_eq!(
            rounded_clip_radius(Rect::new(0.0, 0.0, 20.0, 12.0), 9.0),
            6.0
        );
        // Matches the radius `d2d_rrect` itself would clamp to for the same inputs.
        let rr = d2d_rrect(r, 500.0);
        assert_eq!(rr.radiusX, rounded_clip_radius(r, 500.0));
        assert_eq!(rr.radiusY, rounded_clip_radius(r, 500.0));
    }

    #[test]
    fn map_and_travel_icons_are_copy_distinct_and_keep_existing_variants() {
        fn assert_traits<T: Copy + PartialEq + Eq + std::fmt::Debug>() {}
        assert_traits::<Icon>();
        let icons = [
            Icon::Map,
            Icon::Location,
            Icon::Briefcase,
            Icon::Pin,
            Icon::Bus,
            Icon::Bag,
            Icon::Cloud,
            Icon::Compass,
        ];
        for (i, a) in icons.iter().enumerate() {
            for (j, b) in icons.iter().enumerate() {
                assert_eq!(i == j, a == b, "variant {i} vs {j}");
            }
        }
        // New variants stay distinct from the closest pre-existing icons.
        assert_ne!(Icon::Map, Icon::Compass);
        assert_ne!(Icon::Location, Icon::Pin);
        assert_ne!(Icon::Briefcase, Icon::Bag);
        assert_ne!(Icon::Bus, Icon::Briefcase);
        assert_ne!(Icon::Cloud, Icon::Map);
        assert_ne!(Icon::Compass, Icon::Location);
        assert_ne!(Icon::Map, Icon::Wallet);
        assert_ne!(Icon::Location, Icon::Flag);
        assert_ne!(Icon::Briefcase, Icon::Calendar);
        assert_ne!(Icon::Pin, Icon::Tag);
        assert_ne!(Icon::Bus, Icon::Home);
        assert_ne!(Icon::Bag, Icon::Folder);
        assert_ne!(Icon::Cloud, Icon::Star);
        assert_ne!(Icon::Compass, Icon::Gear);
        // Copy semantics are intact.
        let copied = icons[4];
        assert_eq!(copied, Icon::Bus);
        assert_eq!(Icon::Lock, Icon::Lock);
    }

    #[test]
    fn design_and_file_icons_are_copy_equality_comparable_and_distinct() {
        fn assert_traits<T: Copy + PartialEq + Eq + std::fmt::Debug>() {}
        assert_traits::<Icon>();
        let icons = [
            Icon::Cursor,
            Icon::Undo,
            Icon::Redo,
            Icon::Rectangle,
            Icon::Circle,
            Icon::Text,
            Icon::Sticky,
            Icon::Line,
            Icon::Image,
            Icon::Grid,
            Icon::Layers,
            Icon::Frame,
            Icon::Hand,
        ];
        assert!(icons.len() >= 10);
        for (i, a) in icons.iter().enumerate() {
            for (j, b) in icons.iter().enumerate() {
                assert_eq!(i == j, a == b, "variant {i} vs {j}");
            }
        }
        // Undo/Redo, Rectangle/Circle and Image/Frame stay distinct, and the pre-existing
        // Grid variant is reused rather than duplicated.
        assert_ne!(Icon::Undo, Icon::Redo);
        assert_ne!(Icon::Rectangle, Icon::Circle);
        assert_ne!(Icon::Image, Icon::Frame);
        assert_ne!(Icon::Sticky, Icon::Line);
        assert_ne!(Icon::Layers, Icon::Frame);
        assert_ne!(Icon::Cursor, Icon::Hand);
        assert_ne!(Icon::Text, Icon::Grid);
        assert_ne!(Icon::Grid, Icon::Home);
        assert_ne!(Icon::Rectangle, Icon::Sticky);
        // Existing icons keep their identity next to the new variants.
        assert_eq!(Icon::Grid, Icon::Grid);
        let copied = icons[0];
        assert_eq!(copied, Icon::Cursor);
    }
}
