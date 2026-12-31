//! Shared drawing primitives, typography helpers, render context, and SF-Symbols-style vector icons.

use std::mem::ManuallyDrop;

use glass_core::{ColorF, GlassSurfaceRole, LiquidGlass, PressFeedback, Rect, ThemeConfig};
use glass_win::{GlassEngine, GpuTarget};
use windows::core::{Interface, HSTRING};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED,
    D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP, D2D_RECT_F, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, ID2D1Geometry, ID2D1Layer, ID2D1LinearGradientBrush,
    ID2D1RadialGradientBrush, ID2D1SolidColorBrush, ID2D1StrokeStyle,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL,
    D2D1_BUFFER_PRECISION_8BPC_UNORM, D2D1_CAP_STYLE_ROUND,
    D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED, D2D1_COLOR_SPACE_SRGB,
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_NO_SNAP, D2D1_ELLIPSE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_LINE_JOIN_ROUND,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES1,
    D2D1_SWEEP_DIRECTION_CLOCKWISE, D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT, DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT,
    DWRITE_TEXT_ALIGNMENT, DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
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
    pub glass: LiquidGlass,
    pub overlay_glass: LiquidGlass,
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
            glass: theme.glass_for_role(GlassSurfaceRole::Chrome, is_dark),
            overlay_glass: theme.glass_for_role(GlassSurfaceRole::Popover, is_dark),
            tint: res.tint_color,
            backdrop: &engine.pool.blur_b,
            crisp_backdrop: &engine.pool.page,
            overlay_backdrop: &engine.pool.role_tmp,
        }
    }

    /// Returns this context resolved for another surface role (material, tint and corner
    /// radius inputs), without rerunning a blur. Useful for chrome (`Chrome`),
    /// `GlassInspector` (`Inspector`) or a custom solid-overlay slot.
    pub fn with_role(&self, role: GlassSurfaceRole) -> GlassContext<'a> {
        let res = self.theme.resolve_role(role, self.is_dark);
        GlassContext {
            glass: self.theme.glass_for_role(role, self.is_dark),
            overlay_glass: self.theme.glass_for_role(role, self.is_dark),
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
        let res = self.theme.resolve_role(role, self.is_dark);
        engine.blur_pass(
            &engine.pool.page,
            &engine.pool.blur_a,
            &engine.pool.role_tmp,
            res.blur_dp * engine.dpi_scale,
            res.saturation.min(1.25),
        );
        GlassContext {
            theme: self.theme,
            is_dark: self.is_dark,
            accent: self.accent,
            appears_active: self.appears_active,
            glass: self.theme.glass_for_role(role, self.is_dark),
            overlay_glass: self.theme.glass_for_role(role, self.is_dark),
            tint: res.tint_color,
            backdrop: &engine.pool.role_tmp,
            crisp_backdrop: &engine.pool.role_tmp,
            overlay_backdrop: &engine.pool.role_tmp,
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
        self.theme
            .corner_radius_for(role)
            .min(rect.w.min(rect.h) * 0.5)
            .max(0.0)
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
    let rad = radius.min(r.w.min(r.h) * 0.5).max(0.0);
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

/// Converts a `press_scale` (centered at `1.0`) into normalized press intensity `0.0..=1.0`.
/// Clamped so elastic rebound overshoots (`> 1.0`) animate scale without negative tint math.
#[inline]
pub fn press_intensity(press_scale: f32) -> f32 {
    ((1.0 - press_scale) / PressFeedback::DEFAULT_SCALE_DEPTH).clamp(0.0, 1.0)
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
    if let (Ok(fmt), Ok(brush)) = (engine.text_format(size_dp, weight), engine.brush(color)) {
        let ws = HSTRING::from(text);
        unsafe {
            let _ = fmt.SetTextAlignment(h_align);
            let _ = fmt.SetParagraphAlignment(v_align);
            let _ = fmt.SetWordWrapping(if wrap {
                DWRITE_WORD_WRAPPING_WRAP
            } else {
                DWRITE_WORD_WRAPPING_NO_WRAP
            });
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
/// `0.0..=min(rect.w, rect.h) / 2`.
///
/// Empty (non-positive width or height) rects, non-positive radii and NaN all resolve to
/// `0.0`; infinite radii clamp to half the shorter side. Pure so it can be unit-tested
/// without a GPU.
#[inline]
pub fn rounded_clip_radius(rect: Rect, radius: f32) -> f32 {
    if !(rect.w > 0.0) || !(rect.h > 0.0) || radius.is_nan() {
        return 0.0;
    }
    radius.clamp(0.0, rect.w.min(rect.h) * 0.5)
}

/// Pops the Direct2D layer pushed by [`rounded_clip`] when the closure returns **or unwinds**.
/// Holds the layer resource so it outlives the pushed layer until `PopLayer` runs.
struct RoundedClipLayer<'a> {
    dc: &'a ID2D1DeviceContext,
    _layer: ID2D1Layer,
}

impl Drop for RoundedClipLayer<'_> {
    fn drop(&mut self) {
        // `ID2D1DeviceContext` reaches `PopLayer` through its `ID2D1RenderTarget` deref.
        unsafe { self.dc.PopLayer() };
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
    let layer = match unsafe { engine.d2d_dc.CreateLayer(None) } {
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
    // guard below drops first (popping the layer) and only then are the geometry and layer
    // resources released.
    let _geometry: Option<ID2D1Geometry> = unsafe { ManuallyDrop::take(&mut params.geometricMask) };
    let _clip = RoundedClipLayer {
        dc: &engine.d2d_dc,
        _layer: layer,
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

/// Crisp SF-Symbols-inspired vector icon set drawn natively via Direct2D paths.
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
    /// Caller-supplied vector path registered at compile time (no closed enum needed).
    Custom(&'static IconPath),
}

fn round_stroke(factory: &ID2D1Factory1) -> Option<ID2D1StrokeStyle> {
    let props = D2D1_STROKE_STYLE_PROPERTIES1 {
        startCap: D2D1_CAP_STYLE_ROUND,
        endCap: D2D1_CAP_STYLE_ROUND,
        dashCap: D2D1_CAP_STYLE_ROUND,
        lineJoin: D2D1_LINE_JOIN_ROUND,
        miterLimit: 2.0,
        ..Default::default()
    };
    unsafe { factory.CreateStrokeStyle(&props, None).ok()?.cast().ok() }
}

fn pt(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}

/// Builds a Direct2D arc segment ending at `(x, y)` with the given circular radius.
/// `clockwise` follows Direct2D's screen-space sweep (y points down); `large` selects the
/// arc larger than 180 degrees between the current point and `(x, y)`.
fn arc_segment(x: f32, y: f32, radius: f32, clockwise: bool, large: bool) -> D2D1_ARC_SEGMENT {
    D2D1_ARC_SEGMENT {
        point: pt(x, y),
        size: D2D_SIZE_F {
            width: radius,
            height: radius,
        },
        rotationAngle: 0.0,
        sweepDirection: if clockwise {
            D2D1_SWEEP_DIRECTION_CLOCKWISE
        } else {
            D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE
        },
        arcSize: if large {
            D2D1_ARC_SIZE_LARGE
        } else {
            D2D1_ARC_SIZE_SMALL
        },
    }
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
    let s = size * 0.5;
    let style = round_stroke(factory);
    let st = style.as_ref();

    unsafe {
        match icon {
            Icon::Custom(path) => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    let fill = path.is_filled();
                    if let Ok(sink) = geo.Open() {
                        let mut figure_open = false;
                        for cmd in path.commands {
                            match *cmd {
                                IconPathCommand::MoveTo(x, y) => {
                                    if figure_open {
                                        sink.EndFigure(if fill {
                                            D2D1_FIGURE_END_CLOSED
                                        } else {
                                            D2D1_FIGURE_END_OPEN
                                        });
                                    }
                                    sink.BeginFigure(
                                        pt(cx + x * s, cy + y * s),
                                        if fill {
                                            D2D1_FIGURE_BEGIN_FILLED
                                        } else {
                                            D2D1_FIGURE_BEGIN_HOLLOW
                                        },
                                    );
                                    figure_open = true;
                                }
                                IconPathCommand::LineTo(x, y) => {
                                    if figure_open {
                                        sink.AddLine(pt(cx + x * s, cy + y * s));
                                    }
                                }
                                IconPathCommand::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                                    if figure_open {
                                        sink.AddBezier(&windows::Win32::Graphics::Direct2D::Common::D2D1_BEZIER_SEGMENT {
                                            point1: pt(cx + c1x * s, cy + c1y * s),
                                            point2: pt(cx + c2x * s, cy + c2y * s),
                                            point3: pt(cx + x * s, cy + y * s),
                                        });
                                    }
                                }
                                IconPathCommand::Close => {
                                    if figure_open {
                                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                                        figure_open = false;
                                    }
                                }
                            }
                        }
                        // Fill mode needs closed figures; stroke mode keeps an unterminated
                        // figure open, matching the previous implicit sink-close behavior.
                        if figure_open {
                            sink.EndFigure(if fill {
                                D2D1_FIGURE_END_CLOSED
                            } else {
                                D2D1_FIGURE_END_OPEN
                            });
                        }
                        let _ = sink.Close();
                    }
                    if fill {
                        dc.FillGeometry(&geo, brush, None);
                    } else {
                        dc.DrawGeometry(&geo, brush, stroke_w, st);
                    }
                }
            }
            Icon::Home => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx - s * 0.9, cy - s * 0.08), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx, cy - s * 0.85));
                        sink.AddLine(pt(cx + s * 0.9, cy - s * 0.08));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);

                        sink.BeginFigure(
                            pt(cx - s * 0.62, cy + s * 0.02),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.62, cy + s * 0.82));
                        sink.AddLine(pt(cx + s * 0.62, cy + s * 0.82));
                        sink.AddLine(pt(cx + s * 0.62, cy + s * 0.02));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Grid => {
                let b = s * 0.68;
                let g = s * 0.16;
                let r = s * 0.22;
                let coords = [
                    (cx - b - g * 0.5, cy - b - g * 0.5),
                    (cx + g * 0.5, cy - b - g * 0.5),
                    (cx - b - g * 0.5, cy + g * 0.5),
                    (cx + g * 0.5, cy + g * 0.5),
                ];
                for (rx, ry) in coords {
                    dc.DrawRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: rx,
                                top: ry,
                                right: rx + b,
                                bottom: ry + b,
                            },
                            radiusX: r,
                            radiusY: r,
                        },
                        brush,
                        stroke_w,
                        st,
                    );
                }
            }
            Icon::Sparkle => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        let k = s * 0.28;
                        sink.BeginFigure(pt(cx, cy - s * 0.92), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx + k, cy - k));
                        sink.AddLine(pt(cx + s * 0.92, cy));
                        sink.AddLine(pt(cx + k, cy + k));
                        sink.AddLine(pt(cx, cy + s * 0.92));
                        sink.AddLine(pt(cx - k, cy + k));
                        sink.AddLine(pt(cx - s * 0.92, cy));
                        sink.AddLine(pt(cx - k, cy - k));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Columns => {
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.88,
                            top: cy - s * 0.68,
                            right: cx + s * 0.88,
                            bottom: cy + s * 0.68,
                        },
                        radiusX: s * 0.24,
                        radiusY: s * 0.24,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.24, cy - s * 0.68),
                    pt(cx - s * 0.24, cy + s * 0.68),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Search => {
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx - s * 0.14, cy - s * 0.14),
                        radiusX: s * 0.58,
                        radiusY: s * 0.58,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.28, cy + s * 0.28),
                    pt(cx + s * 0.82, cy + s * 0.82),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Bell => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.72, cy + s * 0.42),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.52, cy + s * 0.1));
                        sink.AddLine(pt(cx - s * 0.52, cy - s * 0.25));
                        sink.AddLine(pt(cx, cy - s * 0.78));
                        sink.AddLine(pt(cx + s * 0.52, cy - s * 0.25));
                        sink.AddLine(pt(cx + s * 0.52, cy + s * 0.1));
                        sink.AddLine(pt(cx + s * 0.72, cy + s * 0.42));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.DrawLine(
                    pt(cx - s * 0.18, cy + s * 0.72),
                    pt(cx + s * 0.18, cy + s * 0.72),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Sliders => {
                let ys = [cy - s * 0.52, cy, cy + s * 0.52];
                let ks = [cx + s * 0.3, cx - s * 0.3, cx + s * 0.1];
                for (yy, kk) in ys.iter().zip(ks.iter()) {
                    dc.DrawLine(
                        pt(cx - s * 0.82, *yy),
                        pt(*kk - s * 0.24, *yy),
                        brush,
                        stroke_w,
                        st,
                    );
                    dc.DrawLine(
                        pt(*kk + s * 0.24, *yy),
                        pt(cx + s * 0.82, *yy),
                        brush,
                        stroke_w,
                        st,
                    );
                    dc.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(*kk, *yy),
                            radiusX: s * 0.22,
                            radiusY: s * 0.22,
                        },
                        brush,
                        stroke_w,
                        st,
                    );
                }
            }
            Icon::Plus => {
                dc.DrawLine(
                    pt(cx - s * 0.78, cy),
                    pt(cx + s * 0.78, cy),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx, cy - s * 0.78),
                    pt(cx, cy + s * 0.78),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Minimize => {
                dc.DrawLine(
                    pt(cx - s * 0.72, cy),
                    pt(cx + s * 0.72, cy),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Close => {
                dc.DrawLine(
                    pt(cx - s * 0.62, cy - s * 0.62),
                    pt(cx + s * 0.62, cy + s * 0.62),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.62, cy - s * 0.62),
                    pt(cx - s * 0.62, cy + s * 0.62),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Copy => {
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.28,
                            top: cy - s * 0.78,
                            right: cx + s * 0.78,
                            bottom: cy + s * 0.34,
                        },
                        radiusX: 2.0,
                        radiusY: 2.0,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.78,
                            top: cy - s * 0.28,
                            right: cx + s * 0.28,
                            bottom: cy + s * 0.78,
                        },
                        radiusX: 2.0,
                        radiusY: 2.0,
                    },
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Palette => {
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: s * 0.78,
                        radiusY: s * 0.78,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx - s * 0.26, cy - s * 0.22),
                        radiusX: s * 0.14,
                        radiusY: s * 0.14,
                    },
                    brush,
                );
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx + s * 0.24, cy - s * 0.22),
                        radiusX: s * 0.14,
                        radiusY: s * 0.14,
                    },
                    brush,
                );
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx - s * 0.18, cy + s * 0.28),
                        radiusX: s * 0.14,
                        radiusY: s * 0.14,
                    },
                    brush,
                );
            }
            Icon::Trash => {
                dc.DrawLine(
                    pt(cx - s * 0.72, cy - s * 0.45),
                    pt(cx + s * 0.72, cy - s * 0.45),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.55,
                            top: cy - s * 0.42,
                            right: cx + s * 0.55,
                            bottom: cy + s * 0.78,
                        },
                        radiusX: 2.0,
                        radiusY: 2.0,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.25, cy - s * 0.72),
                    pt(cx + s * 0.25, cy - s * 0.72),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Check => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.65, cy + s * 0.05),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.12, cy + s * 0.56));
                        sink.AddLine(pt(cx + s * 0.68, cy - s * 0.48));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Share => {
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.66,
                            top: cy - s * 0.12,
                            right: cx + s * 0.66,
                            bottom: cy + s * 0.80,
                        },
                        radiusX: 2.0,
                        radiusY: 2.0,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx, cy + s * 0.28),
                    pt(cx, cy - s * 0.82),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.34, cy - s * 0.48),
                    pt(cx, cy - s * 0.82),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.34, cy - s * 0.48),
                    pt(cx, cy - s * 0.82),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Heart => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx, cy + s * 0.76), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx - s * 0.76, cy - s * 0.06));
                        sink.AddLine(pt(cx - s * 0.52, cy - s * 0.62));
                        sink.AddLine(pt(cx, cy - s * 0.28));
                        sink.AddLine(pt(cx + s * 0.52, cy - s * 0.62));
                        sink.AddLine(pt(cx + s * 0.76, cy - s * 0.06));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Bookmark => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.54, cy - s * 0.78),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + s * 0.54, cy - s * 0.78));
                        sink.AddLine(pt(cx + s * 0.54, cy + s * 0.78));
                        sink.AddLine(pt(cx, cy + s * 0.34));
                        sink.AddLine(pt(cx - s * 0.54, cy + s * 0.78));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Play => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.45, cy - s * 0.72),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + s * 0.72, cy));
                        sink.AddLine(pt(cx - s * 0.45, cy + s * 0.72));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Star => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        for i in 0..10 {
                            let angle = -std::f32::consts::FRAC_PI_2
                                + i as f32 * std::f32::consts::PI / 5.0;
                            let rad = if i % 2 == 0 { s * 0.86 } else { s * 0.38 };
                            let p = pt(cx + angle.cos() * rad, cy + angle.sin() * rad);
                            if i == 0 {
                                sink.BeginFigure(p, D2D1_FIGURE_BEGIN_HOLLOW);
                            } else {
                                sink.AddLine(p);
                            }
                        }
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Download => {
                dc.DrawLine(
                    pt(cx, cy - s * 0.78),
                    pt(cx, cy + s * 0.36),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.38, cy - s * 0.02),
                    pt(cx, cy + s * 0.36),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.38, cy - s * 0.02),
                    pt(cx, cy + s * 0.36),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.72, cy + s * 0.74),
                    pt(cx + s * 0.72, cy + s * 0.74),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::More => {
                for ox in [-s * 0.56, 0.0, s * 0.56] {
                    dc.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx + ox, cy),
                            radiusX: s * 0.14,
                            radiusY: s * 0.14,
                        },
                        brush,
                    );
                }
            }
            Icon::Folder => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.80, cy - s * 0.54),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.22, cy - s * 0.54));
                        sink.AddLine(pt(cx - s * 0.04, cy - s * 0.30));
                        sink.AddLine(pt(cx + s * 0.80, cy - s * 0.30));
                        sink.AddLine(pt(cx + s * 0.80, cy + s * 0.64));
                        sink.AddLine(pt(cx - s * 0.80, cy + s * 0.64));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Link => {
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.82,
                            top: cy - s * 0.34,
                            right: cx + s * 0.08,
                            bottom: cy + s * 0.34,
                        },
                        radiusX: s * 0.34,
                        radiusY: s * 0.34,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.08,
                            top: cy - s * 0.34,
                            right: cx + s * 0.82,
                            bottom: cy + s * 0.34,
                        },
                        radiusX: s * 0.34,
                        radiusY: s * 0.34,
                    },
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Refresh => {
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: s * 0.62,
                        radiusY: s * 0.62,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.34, cy - s * 0.56),
                    pt(cx + s * 0.72, cy - s * 0.22),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Minus => {
                dc.DrawLine(
                    pt(cx - s * 0.72, cy),
                    pt(cx + s * 0.72, cy),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::ChevronLeft => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx + s * 0.24, cy - s * 0.62),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.36, cy));
                        sink.AddLine(pt(cx + s * 0.24, cy + s * 0.62));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::ChevronUp => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.62, cy + s * 0.24),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx, cy - s * 0.36));
                        sink.AddLine(pt(cx + s * 0.62, cy + s * 0.24));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::ChevronDown => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.62, cy - s * 0.24),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx, cy + s * 0.36));
                        sink.AddLine(pt(cx + s * 0.62, cy - s * 0.24));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::ChevronRight => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.24, cy - s * 0.62),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + s * 0.36, cy));
                        sink.AddLine(pt(cx - s * 0.24, cy + s * 0.62));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Eye => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx - s * 0.86, cy), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx - s * 0.34, cy - s * 0.50));
                        sink.AddLine(pt(cx + s * 0.34, cy - s * 0.50));
                        sink.AddLine(pt(cx + s * 0.86, cy));
                        sink.AddLine(pt(cx + s * 0.34, cy + s * 0.50));
                        sink.AddLine(pt(cx - s * 0.34, cy + s * 0.50));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: s * 0.22,
                        radiusY: s * 0.22,
                    },
                    brush,
                );
            }
            Icon::EyeOff => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx - s * 0.86, cy), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx - s * 0.34, cy - s * 0.48));
                        sink.AddLine(pt(cx + s * 0.34, cy - s * 0.48));
                        sink.AddLine(pt(cx + s * 0.86, cy));
                        sink.AddLine(pt(cx + s * 0.34, cy + s * 0.48));
                        sink.AddLine(pt(cx - s * 0.34, cy + s * 0.48));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.DrawLine(
                    pt(cx - s * 0.72, cy + s * 0.68),
                    pt(cx + s * 0.72, cy - s * 0.68),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Info => {
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: s * 0.80,
                        radiusY: s * 0.80,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx, cy - s * 0.08),
                    pt(cx, cy + s * 0.44),
                    brush,
                    stroke_w,
                    st,
                );
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy - s * 0.38),
                        radiusX: s * 0.11,
                        radiusY: s * 0.11,
                    },
                    brush,
                );
            }
            Icon::Warning => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx, cy - s * 0.78), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx + s * 0.82, cy + s * 0.68));
                        sink.AddLine(pt(cx - s * 0.82, cy + s * 0.68));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.DrawLine(
                    pt(cx, cy - s * 0.22),
                    pt(cx, cy + s * 0.22),
                    brush,
                    stroke_w,
                    st,
                );
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy + s * 0.44),
                        radiusX: s * 0.09,
                        radiusY: s * 0.09,
                    },
                    brush,
                );
            }
            Icon::Eyedropper => {
                // Pipette: diagonal shaft from bottom-left tip to top-right bulb.
                dc.DrawLine(
                    pt(cx - s * 0.74, cy + s * 0.74),
                    pt(cx + s * 0.34, cy - s * 0.34),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.74, cy + s * 0.74),
                    pt(cx - s * 0.44, cy + s * 0.44),
                    brush,
                    stroke_w * 1.6,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.16, cy + s * 0.16),
                    pt(cx + s * 0.16, cy - s * 0.16),
                    brush,
                    stroke_w,
                    st,
                );
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx + s * 0.46, cy - s * 0.46),
                        radiusX: s * 0.26,
                        radiusY: s * 0.26,
                    },
                    brush,
                );
            }
            Icon::Sun => {
                let r = s * 0.38;
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: r,
                        radiusY: r,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                for k in 0..8 {
                    let ang = (k as f32) * std::f32::consts::FRAC_PI_4;
                    let (sin_a, cos_a) = ang.sin_cos();
                    let r0 = s * 0.62;
                    let r1 = s * 0.86;
                    dc.DrawLine(
                        pt(cx + r0 * cos_a, cy + r0 * sin_a),
                        pt(cx + r1 * cos_a, cy + r1 * sin_a),
                        brush,
                        stroke_w,
                        st,
                    );
                }
            }
            Icon::Moon => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx + s * 0.12, cy - s * 0.78),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddArc(&windows::Win32::Graphics::Direct2D::D2D1_ARC_SEGMENT {
                            point: pt(cx + s * 0.72, cy + s * 0.26),
                            size: windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F { width: s * 0.78, height: s * 0.78 },
                            rotationAngle: 0.0,
                            sweepDirection: windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                            arcSize: windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_LARGE,
                        });
                        sink.AddArc(&windows::Win32::Graphics::Direct2D::D2D1_ARC_SEGMENT {
                            point: pt(cx + s * 0.12, cy - s * 0.78),
                            size: windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F {
                                width: s * 0.66,
                                height: s * 0.66,
                            },
                            rotationAngle: 0.0,
                            sweepDirection:
                                windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_CLOCKWISE,
                            arcSize: windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_SMALL,
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Lock => {
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.60,
                            top: cy - s * 0.10,
                            right: cx + s * 0.60,
                            bottom: cy + s * 0.78,
                        },
                        radiusX: s * 0.14,
                        radiusY: s * 0.14,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.36, cy - s * 0.10),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.36, cy - s * 0.40));
                        sink.AddArc(&windows::Win32::Graphics::Direct2D::D2D1_ARC_SEGMENT {
                            point: pt(cx + s * 0.36, cy - s * 0.40),
                            size: windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F {
                                width: s * 0.72,
                                height: s * 0.72,
                            },
                            rotationAngle: 0.0,
                            sweepDirection:
                                windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_CLOCKWISE,
                            arcSize: windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_SMALL,
                        });
                        sink.AddLine(pt(cx + s * 0.36, cy - s * 0.10));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy + s * 0.28),
                        radiusX: s * 0.12,
                        radiusY: s * 0.12,
                    },
                    brush,
                );
                dc.DrawLine(
                    pt(cx, cy + s * 0.34),
                    pt(cx, cy + s * 0.54),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Gear => {
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: s * 0.30,
                        radiusY: s * 0.30,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: s * 0.62,
                        radiusY: s * 0.62,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                for k in 0..8 {
                    let ang = k as f32 * std::f32::consts::PI / 4.0;
                    let (sin_a, cos_a) = ang.sin_cos();
                    dc.DrawLine(
                        pt(cx + cos_a * s * 0.62, cy + sin_a * s * 0.62),
                        pt(cx + cos_a * s * 0.88, cy + sin_a * s * 0.88),
                        brush,
                        stroke_w * 1.35,
                        st,
                    );
                }
            }
            Icon::SidebarLeft => {
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.86,
                            top: cy - s * 0.66,
                            right: cx + s * 0.86,
                            bottom: cy + s * 0.66,
                        },
                        radiusX: s * 0.22,
                        radiusY: s * 0.22,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.30, cy - s * 0.66),
                    pt(cx - s * 0.30, cy + s * 0.66),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::SidebarRight => {
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.86,
                            top: cy - s * 0.66,
                            right: cx + s * 0.86,
                            bottom: cy + s * 0.66,
                        },
                        radiusX: s * 0.22,
                        radiusY: s * 0.22,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.30, cy - s * 0.66),
                    pt(cx + s * 0.30, cy + s * 0.66),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Wallet => {
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.84,
                            top: cy - s * 0.52,
                            right: cx + s * 0.84,
                            bottom: cy + s * 0.68,
                        },
                        radiusX: s * 0.20,
                        radiusY: s * 0.20,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                // Fold-over lip and the clasp with its snap button.
                dc.DrawLine(
                    pt(cx - s * 0.84, cy - s * 0.04),
                    pt(cx + s * 0.84, cy - s * 0.04),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx + s * 0.34,
                            top: cy + s * 0.16,
                            right: cx + s * 0.84,
                            bottom: cy + s * 0.52,
                        },
                        radiusX: s * 0.12,
                        radiusY: s * 0.12,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx + s * 0.54, cy + s * 0.34),
                        radiusX: s * 0.075,
                        radiusY: s * 0.075,
                    },
                    brush,
                );
            }
            Icon::CreditCard => {
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.88,
                            top: cy - s * 0.60,
                            right: cx + s * 0.88,
                            bottom: cy + s * 0.60,
                        },
                        radiusX: s * 0.18,
                        radiusY: s * 0.18,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.88, cy - s * 0.24),
                    pt(cx + s * 0.88, cy - s * 0.24),
                    brush,
                    stroke_w * 1.7,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.62, cy + s * 0.30),
                    pt(cx - s * 0.08, cy + s * 0.30),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Calendar => {
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.82,
                            top: cy - s * 0.62,
                            right: cx + s * 0.82,
                            bottom: cy + s * 0.82,
                        },
                        radiusX: s * 0.18,
                        radiusY: s * 0.18,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.82, cy - s * 0.22),
                    pt(cx + s * 0.82, cy - s * 0.22),
                    brush,
                    stroke_w,
                    st,
                );
                for ox in [-s * 0.38, s * 0.38] {
                    dc.DrawLine(
                        pt(cx + ox, cy - s * 0.92),
                        pt(cx + ox, cy - s * 0.48),
                        brush,
                        stroke_w * 1.35,
                        st,
                    );
                }
                for oy in [s * 0.12, s * 0.46] {
                    for ox in [-s * 0.40, 0.0, s * 0.40] {
                        dc.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(cx + ox, cy + oy),
                                radiusX: s * 0.075,
                                radiusY: s * 0.075,
                            },
                            brush,
                        );
                    }
                }
            }
            Icon::Tag => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.68, cy - s * 0.66),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + s * 0.36, cy - s * 0.66));
                        sink.AddLine(pt(cx + s * 0.86, cy));
                        sink.AddLine(pt(cx + s * 0.36, cy + s * 0.66));
                        sink.AddLine(pt(cx - s * 0.68, cy + s * 0.66));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx - s * 0.34, cy),
                        radiusX: s * 0.10,
                        radiusY: s * 0.10,
                    },
                    brush,
                );
            }
            Icon::Flag => {
                dc.DrawLine(
                    pt(cx - s * 0.56, cy - s * 0.84),
                    pt(cx - s * 0.56, cy + s * 0.86),
                    brush,
                    stroke_w,
                    st,
                );
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.56, cy - s * 0.74),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + s * 0.82, cy - s * 0.74));
                        sink.AddLine(pt(cx + s * 0.48, cy - s * 0.34));
                        sink.AddLine(pt(cx + s * 0.82, cy + s * 0.06));
                        sink.AddLine(pt(cx - s * 0.56, cy + s * 0.06));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Filter => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.82, cy - s * 0.72),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + s * 0.82, cy - s * 0.72));
                        sink.AddLine(pt(cx + s * 0.18, cy - s * 0.02));
                        sink.AddLine(pt(cx + s * 0.18, cy + s * 0.72));
                        sink.AddLine(pt(cx - s * 0.18, cy + s * 0.44));
                        sink.AddLine(pt(cx - s * 0.18, cy - s * 0.02));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Sort => {
                // Left arrow points up, right arrow points down.
                dc.DrawLine(
                    pt(cx - s * 0.34, cy + s * 0.74),
                    pt(cx - s * 0.34, cy - s * 0.74),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.64, cy - s * 0.42),
                    pt(cx - s * 0.34, cy - s * 0.74),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.04, cy - s * 0.42),
                    pt(cx - s * 0.34, cy - s * 0.74),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.34, cy - s * 0.74),
                    pt(cx + s * 0.34, cy + s * 0.74),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.04, cy + s * 0.42),
                    pt(cx + s * 0.34, cy + s * 0.74),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.64, cy + s * 0.42),
                    pt(cx + s * 0.34, cy + s * 0.74),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::TrendUp => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.82, cy + s * 0.52),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.30, cy));
                        sink.AddLine(pt(cx + s * 0.02, cy + s * 0.28));
                        sink.AddLine(pt(cx + s * 0.80, cy - s * 0.50));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.DrawLine(
                    pt(cx + s * 0.36, cy - s * 0.50),
                    pt(cx + s * 0.80, cy - s * 0.50),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.80, cy - s * 0.50),
                    pt(cx + s * 0.80, cy - s * 0.06),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::TrendDown => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.82, cy - s * 0.52),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.30, cy));
                        sink.AddLine(pt(cx + s * 0.02, cy - s * 0.28));
                        sink.AddLine(pt(cx + s * 0.80, cy + s * 0.50));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.DrawLine(
                    pt(cx + s * 0.36, cy + s * 0.50),
                    pt(cx + s * 0.80, cy + s * 0.50),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.80, cy + s * 0.50),
                    pt(cx + s * 0.80, cy + s * 0.06),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::PieChart => {
                // Filled leading quarter plus the full-ring outline and its division radii.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx, cy), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddLine(pt(cx, cy - s * 0.80));
                        sink.AddArc(&windows::Win32::Graphics::Direct2D::D2D1_ARC_SEGMENT {
                            point: pt(cx + s * 0.80, cy),
                            size: windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F {
                                width: s * 0.80,
                                height: s * 0.80,
                            },
                            rotationAngle: 0.0,
                            sweepDirection:
                                windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_CLOCKWISE,
                            arcSize: windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_SMALL,
                        });
                        sink.AddLine(pt(cx, cy));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.FillGeometry(&geo, brush, None);
                }
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: s * 0.80,
                        radiusY: s * 0.80,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(pt(cx, cy), pt(cx, cy - s * 0.80), brush, stroke_w, st);
                dc.DrawLine(pt(cx, cy), pt(cx + s * 0.80, cy), brush, stroke_w, st);
            }
            Icon::Map => {
                // Three folded panels: zig-zag outline plus the two fold creases.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.86, cy - s * 0.44),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.30, cy - s * 0.66));
                        sink.AddLine(pt(cx + s * 0.28, cy - s * 0.44));
                        sink.AddLine(pt(cx + s * 0.86, cy - s * 0.66));
                        sink.AddLine(pt(cx + s * 0.86, cy + s * 0.34));
                        sink.AddLine(pt(cx + s * 0.28, cy + s * 0.56));
                        sink.AddLine(pt(cx - s * 0.30, cy + s * 0.34));
                        sink.AddLine(pt(cx - s * 0.86, cy + s * 0.56));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.DrawLine(
                    pt(cx - s * 0.30, cy - s * 0.66),
                    pt(cx - s * 0.30, cy + s * 0.34),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.28, cy - s * 0.44),
                    pt(cx + s * 0.28, cy + s * 0.56),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Location => {
                // Teardrop map marker: pointed bottom tip, round head and inner hole.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx, cy + s * 0.88), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx - s * 0.56, cy - s * 0.20));
                        sink.AddArc(&arc_segment(cx, cy - s * 0.76, s * 0.56, true, false));
                        sink.AddArc(&arc_segment(
                            cx + s * 0.56,
                            cy - s * 0.20,
                            s * 0.56,
                            true,
                            false,
                        ));
                        sink.AddLine(pt(cx, cy + s * 0.88));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy - s * 0.20),
                        radiusX: s * 0.22,
                        radiusY: s * 0.22,
                    },
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Briefcase => {
                // Rounded case body, top handle and the centre clasp sitting on the seam.
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.86,
                            top: cy - s * 0.34,
                            right: cx + s * 0.86,
                            bottom: cy + s * 0.72,
                        },
                        radiusX: s * 0.16,
                        radiusY: s * 0.16,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.32, cy - s * 0.34),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.32, cy - s * 0.70));
                        sink.AddLine(pt(cx + s * 0.32, cy - s * 0.70));
                        sink.AddLine(pt(cx + s * 0.32, cy - s * 0.34));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                // Seam split around the clasp so the line does not cross its interior.
                dc.DrawLine(
                    pt(cx - s * 0.86, cy + s * 0.10),
                    pt(cx - s * 0.14, cy + s * 0.10),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx + s * 0.14, cy + s * 0.10),
                    pt(cx + s * 0.86, cy + s * 0.10),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.14,
                            top: cy - s * 0.02,
                            right: cx + s * 0.14,
                            bottom: cy + s * 0.24,
                        },
                        radiusX: s * 0.05,
                        radiusY: s * 0.05,
                    },
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Pin => {
                // Pushpin: round head, collar bar and a needle pointing down.
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy - s * 0.32),
                        radiusX: s * 0.40,
                        radiusY: s * 0.40,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.48, cy + s * 0.10),
                    pt(cx + s * 0.48, cy + s * 0.10),
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx, cy + s * 0.08),
                    pt(cx, cy + s * 0.88),
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Bus => {
                // Front-facing bus: rounded body, window divider, two headlights and wheels.
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - s * 0.64,
                            top: cy - s * 0.80,
                            right: cx + s * 0.64,
                            bottom: cy + s * 0.34,
                        },
                        radiusX: s * 0.20,
                        radiusY: s * 0.20,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(
                    pt(cx - s * 0.64, cy - s * 0.24),
                    pt(cx + s * 0.64, cy - s * 0.24),
                    brush,
                    stroke_w,
                    st,
                );
                for ox in [-s * 0.36, s * 0.36] {
                    dc.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx + ox, cy + s * 0.12),
                            radiusX: s * 0.065,
                            radiusY: s * 0.065,
                        },
                        brush,
                    );
                    dc.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx + ox, cy + s * 0.52),
                            radiusX: s * 0.17,
                            radiusY: s * 0.17,
                        },
                        brush,
                        stroke_w,
                        st,
                    );
                }
            }
            Icon::Bag => {
                // Tapered shopping bag with a half-ring handle above the opening.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.60, cy - s * 0.08),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - s * 0.72, cy + s * 0.74));
                        sink.AddLine(pt(cx + s * 0.72, cy + s * 0.74));
                        sink.AddLine(pt(cx + s * 0.60, cy - s * 0.08));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        sink.BeginFigure(
                            pt(cx - s * 0.34, cy - s * 0.08),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddArc(&arc_segment(cx, cy - s * 0.42, s * 0.34, true, false));
                        sink.AddArc(&arc_segment(
                            cx + s * 0.34,
                            cy - s * 0.08,
                            s * 0.34,
                            true,
                            false,
                        ));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Cloud => {
                // Flat base plus three tangent bumps traced counter-clockwise: small right
                // bump (r 0.34), large top bump (r 0.50), left bump back to the base corner.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - s * 0.36, cy + s * 0.56),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + s * 0.42, cy + s * 0.56));
                        sink.AddArc(&arc_segment(
                            cx + s * 0.518,
                            cy - s * 0.104,
                            s * 0.34,
                            false,
                            false,
                        ));
                        sink.AddArc(&arc_segment(
                            cx - s * 0.473,
                            cy - s * 0.224,
                            s * 0.50,
                            false,
                            false,
                        ));
                        sink.AddArc(&arc_segment(
                            cx - s * 0.36,
                            cy + s * 0.56,
                            s * 0.40,
                            false,
                            false,
                        ));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Compass => {
                // Dial ring, diagonal diamond needle (NE / SW tips) and the centre pivot.
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: s * 0.82,
                        radiusY: s * 0.82,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx + s * 0.30, cy - s * 0.58),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + s * 0.18, cy + s * 0.09));
                        sink.AddLine(pt(cx - s * 0.30, cy + s * 0.58));
                        sink.AddLine(pt(cx - s * 0.18, cy - s * 0.09));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: s * 0.07,
                        radiusY: s * 0.07,
                    },
                    brush,
                );
            }

            Icon::Cursor => {
                // Classic arrow pointer outline tilted to the upper-left.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.44 * s, cy - 0.82 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.56 * s, cy + 0.12 * s));
                        sink.AddLine(pt(cx + 0.12 * s, cy + 0.18 * s));
                        sink.AddLine(pt(cx + 0.34 * s, cy + 0.76 * s));
                        sink.AddLine(pt(cx + 0.14 * s, cy + 0.84 * s));
                        sink.AddLine(pt(cx - 0.08 * s, cy + 0.26 * s));
                        sink.AddLine(pt(cx - 0.44 * s, cy + 0.52 * s));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Undo | Icon::Redo => {
                // Semicircular arrow over the top; Undo points left, Redo mirrors it right.
                let undo = matches!(icon, Icon::Undo);
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        if undo {
                            sink.BeginFigure(
                                pt(cx + 0.62 * s, cy + 0.24 * s),
                                D2D1_FIGURE_BEGIN_HOLLOW,
                            );
                            sink.AddArc(&arc_segment(
                                cx - 0.62 * s,
                                cy + 0.24 * s,
                                s * 0.62,
                                false,
                                false,
                            ));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                            sink.BeginFigure(
                                pt(cx - 0.34 * s, cy - 0.06 * s),
                                D2D1_FIGURE_BEGIN_HOLLOW,
                            );
                            sink.AddLine(pt(cx - 0.62 * s, cy + 0.24 * s));
                            sink.AddLine(pt(cx - 0.32 * s, cy + 0.50 * s));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        } else {
                            sink.BeginFigure(
                                pt(cx - 0.62 * s, cy + 0.24 * s),
                                D2D1_FIGURE_BEGIN_HOLLOW,
                            );
                            sink.AddArc(&arc_segment(
                                cx + 0.62 * s,
                                cy + 0.24 * s,
                                s * 0.62,
                                true,
                                false,
                            ));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                            sink.BeginFigure(
                                pt(cx + 0.34 * s, cy - 0.06 * s),
                                D2D1_FIGURE_BEGIN_HOLLOW,
                            );
                            sink.AddLine(pt(cx + 0.62 * s, cy + 0.24 * s));
                            sink.AddLine(pt(cx + 0.32 * s, cy + 0.50 * s));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Rectangle => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.78 * s, cy - 0.58 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.78 * s, cy - 0.58 * s));
                        sink.AddLine(pt(cx + 0.78 * s, cy + 0.58 * s));
                        sink.AddLine(pt(cx - 0.78 * s, cy + 0.58 * s));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Circle => {
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: s * 0.72,
                        radiusY: s * 0.72,
                    },
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Text => {
                // Capital T with a small foot serif.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.62 * s, cy - 0.64 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.62 * s, cy - 0.64 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        sink.BeginFigure(pt(cx, cy - 0.64 * s), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx, cy + 0.66 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        sink.BeginFigure(
                            pt(cx - 0.34 * s, cy + 0.66 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.34 * s, cy + 0.66 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Sticky => {
                // Note outline with a folded bottom-right corner.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.68 * s, cy - 0.72 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.68 * s, cy - 0.72 * s));
                        sink.AddLine(pt(cx + 0.68 * s, cy + 0.18 * s));
                        sink.AddLine(pt(cx + 0.18 * s, cy + 0.72 * s));
                        sink.AddLine(pt(cx - 0.68 * s, cy + 0.72 * s));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        sink.BeginFigure(
                            pt(cx + 0.68 * s, cy + 0.18 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.18 * s, cy + 0.18 * s));
                        sink.AddLine(pt(cx + 0.18 * s, cy + 0.72 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Line => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.64 * s, cy + 0.64 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.64 * s, cy - 0.64 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Image => {
                // Picture frame, sun dot and a mountain ridge.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.82 * s, cy - 0.64 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.82 * s, cy - 0.64 * s));
                        sink.AddLine(pt(cx + 0.82 * s, cy + 0.64 * s));
                        sink.AddLine(pt(cx - 0.82 * s, cy + 0.64 * s));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        sink.BeginFigure(
                            pt(cx - 0.66 * s, cy + 0.48 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - 0.20 * s, cy + 0.02 * s));
                        sink.AddLine(pt(cx + 0.08 * s, cy + 0.30 * s));
                        sink.AddLine(pt(cx + 0.32 * s, cy + 0.08 * s));
                        sink.AddLine(pt(cx + 0.70 * s, cy + 0.48 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                dc.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx - 0.38 * s, cy - 0.27 * s),
                        radiusX: s * 0.13,
                        radiusY: s * 0.13,
                    },
                    brush,
                    stroke_w,
                    st,
                );
            }
            Icon::Layers => {
                // Top lozenge plus two chevrons for the stacked sheets below it.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx, cy - 0.68 * s), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx + 0.72 * s, cy - 0.34 * s));
                        sink.AddLine(pt(cx, cy));
                        sink.AddLine(pt(cx - 0.72 * s, cy - 0.34 * s));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        sink.BeginFigure(
                            pt(cx - 0.72 * s, cy + 0.02 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx, cy + 0.34 * s));
                        sink.AddLine(pt(cx + 0.72 * s, cy + 0.02 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        sink.BeginFigure(
                            pt(cx - 0.72 * s, cy + 0.30 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx, cy + 0.62 * s));
                        sink.AddLine(pt(cx + 0.72 * s, cy + 0.30 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Frame => {
                // Artboard square crossed by four hash ticks (the design-tool frame glyph).
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.62 * s, cy - 0.64 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.62 * s, cy - 0.64 * s));
                        sink.AddLine(pt(cx + 0.62 * s, cy + 0.64 * s));
                        sink.AddLine(pt(cx - 0.62 * s, cy + 0.64 * s));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        for y in [-0.30 * s, 0.30 * s] {
                            sink.BeginFigure(pt(cx - 0.86 * s, cy + y), D2D1_FIGURE_BEGIN_HOLLOW);
                            sink.AddLine(pt(cx + 0.86 * s, cy + y));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        for x in [-0.30 * s, 0.30 * s] {
                            sink.BeginFigure(pt(cx + x, cy - 0.86 * s), D2D1_FIGURE_BEGIN_HOLLOW);
                            sink.AddLine(pt(cx + x, cy + 0.86 * s));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Hand => {
                // Four fingers over a rounded palm with a thumb angled to the left.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        for (x, top) in [
                            (-0.46 * s, -0.62 * s),
                            (-0.155 * s, -0.84 * s),
                            (0.155 * s, -0.76 * s),
                            (0.46 * s, -0.50 * s),
                        ] {
                            sink.BeginFigure(pt(cx + x, cy + top), D2D1_FIGURE_BEGIN_HOLLOW);
                            sink.AddLine(pt(cx + x, cy + 0.18 * s));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        sink.BeginFigure(
                            pt(cx - 0.46 * s, cy + 0.08 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - 0.46 * s, cy + 0.42 * s));
                        sink.AddArc(&arc_segment(
                            cx + 0.46 * s,
                            cy + 0.42 * s,
                            s * 0.46,
                            false,
                            false,
                        ));
                        sink.AddLine(pt(cx + 0.46 * s, cy + 0.08 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        sink.BeginFigure(
                            pt(cx - 0.78 * s, cy + 0.06 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - 0.46 * s, cy + 0.38 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Mail | Icon::MailUnread => {
                // Envelope outline with a V flap; MailUnread fills a dot in the centre.
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - 0.88 * s,
                            top: cy - 0.62 * s,
                            right: cx + 0.88 * s,
                            bottom: cy + 0.62 * s,
                        },
                        radiusX: s * 0.16,
                        radiusY: s * 0.16,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.70 * s, cy - 0.40 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx, cy + 0.10 * s));
                        sink.AddLine(pt(cx + 0.70 * s, cy - 0.40 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                if matches!(icon, Icon::MailUnread) {
                    dc.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx, cy + 0.22 * s),
                            radiusX: s * 0.27,
                            radiusY: s * 0.27,
                        },
                        brush,
                    );
                }
            }
            Icon::Send => {
                // Paper plane: notched triangle with a short centre fold.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.86 * s, cy - 0.72 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.88 * s, cy));
                        sink.AddLine(pt(cx - 0.86 * s, cy + 0.72 * s));
                        sink.AddLine(pt(cx - 0.50 * s, cy));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        sink.BeginFigure(
                            pt(cx - 0.50 * s, cy),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.22 * s, cy));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Reply | Icon::Forward | Icon::ReplyAll => {
                // Left (Reply / ReplyAll) or right (Forward) arrow with a bent tail; ReplyAll
                // adds a second chevron behind the first.
                let left = !matches!(icon, Icon::Forward);
                let dir = if left { -1.0 } else { 1.0 };
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        // Head
                        sink.BeginFigure(
                            pt(cx + dir * 0.82 * s, cy - 0.26 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + dir * 0.38 * s, cy - 0.70 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        sink.BeginFigure(
                            pt(cx + dir * 0.82 * s, cy - 0.26 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + dir * 0.38 * s, cy + 0.18 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        // Tail
                        sink.BeginFigure(
                            pt(cx + dir * 0.82 * s, cy - 0.26 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + dir * 0.10 * s, cy - 0.26 * s));
                        sink.AddLine(pt(cx - dir * 0.36 * s, cy - 0.10 * s));
                        sink.AddLine(pt(cx - dir * 0.66 * s, cy + 0.24 * s));
                        sink.AddLine(pt(cx - dir * 0.66 * s, cy + 0.68 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        if matches!(icon, Icon::ReplyAll) {
                            // Second chevron tucked behind the first.
                            sink.BeginFigure(
                                pt(cx + dir * 0.42 * s, cy - 0.26 * s),
                                D2D1_FIGURE_BEGIN_HOLLOW,
                            );
                            sink.AddLine(pt(cx + dir * 0.02 * s, cy - 0.66 * s));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                            sink.BeginFigure(
                                pt(cx + dir * 0.42 * s, cy - 0.26 * s),
                                D2D1_FIGURE_BEGIN_HOLLOW,
                            );
                            sink.AddLine(pt(cx + dir * 0.02 * s, cy + 0.14 * s));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Archive => {
                // Lid box on top of a body box with a centre handle slot.
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - 0.88 * s,
                            top: cy - 0.72 * s,
                            right: cx + 0.88 * s,
                            bottom: cy - 0.32 * s,
                        },
                        radiusX: s * 0.14,
                        radiusY: s * 0.14,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.74 * s, cy - 0.32 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - 0.74 * s, cy + 0.62 * s));
                        sink.AddLine(pt(cx + 0.74 * s, cy + 0.62 * s));
                        sink.AddLine(pt(cx + 0.74 * s, cy - 0.32 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        sink.BeginFigure(
                            pt(cx - 0.30 * s, cy + 0.12 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.30 * s, cy + 0.12 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Paperclip => {
                // Two nested U loops tilted slightly (classic paperclip silhouette).
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        // Outer loop: down the left side, around the bottom, up the right.
                        sink.BeginFigure(
                            pt(cx + 0.42 * s, cy - 0.24 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.42 * s, cy + 0.40 * s));
                        sink.AddArc(&arc_segment(
                            cx,
                            cy + 0.40 * s,
                            s * 0.42,
                            false,
                            false,
                        ));
                        sink.AddLine(pt(cx - 0.42 * s, cy - 0.36 * s));
                        sink.AddLine(pt(cx - 0.42 * s, cy + 0.22 * s));
                        sink.AddArc(&arc_segment(
                            cx,
                            cy + 0.22 * s,
                            s * 0.42,
                            true,
                            false,
                        ));
                        sink.AddLine(pt(cx + 0.42 * s, cy - 0.48 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        // Inner clip returning from the top-right.
                        sink.BeginFigure(
                            pt(cx - 0.10 * s, cy - 0.72 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - 0.10 * s, cy + 0.20 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Pencil => {
                // Diagonal pencil body with an eraser band and a pointed nib at bottom-left.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.66 * s, cy + 0.24 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.36 * s, cy - 0.78 * s));
                        sink.AddLine(pt(cx + 0.80 * s, cy - 0.34 * s));
                        sink.AddLine(pt(cx - 0.22 * s, cy + 0.68 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        // Nib
                        sink.BeginFigure(
                            pt(cx - 0.66 * s, cy + 0.24 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - 0.84 * s, cy + 0.82 * s));
                        sink.AddLine(pt(cx - 0.22 * s, cy + 0.68 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        // Eraser band
                        sink.BeginFigure(
                            pt(cx + 0.06 * s, cy - 0.48 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.50 * s, cy - 0.04 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
        }
    }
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
