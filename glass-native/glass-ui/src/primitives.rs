//! Shared drawing primitives, typography helpers, render context, and SF-Symbols-style vector icons.

use glass_core::{ColorF, LiquidGlass, Rect, ThemeConfig};
use glass_win::{GlassEngine, GpuTarget};
use windows::core::{Interface, HSTRING};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN,
    D2D1_GRADIENT_STOP, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, ID2D1LinearGradientBrush, ID2D1RadialGradientBrush,
    ID2D1SolidColorBrush, ID2D1StrokeStyle, D2D1_BUFFER_PRECISION_8BPC_UNORM,
    D2D1_CAP_STYLE_ROUND, D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED, D2D1_COLOR_SPACE_SRGB,
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_LINE_JOIN_ROUND,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES1,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT, DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT,
    DWRITE_TEXT_ALIGNMENT, DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};
use windows_numerics::Vector2;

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
                    startPoint: Vector2 { X: start.0, Y: start.1 },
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
                    center: Vector2 { X: center.0, Y: center.1 },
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
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}

pub fn fill_rrect(engine: &GlassEngine, r: Rect, radius: f32, color: ColorF) {
    if let Ok(b) = engine.brush(color) {
        unsafe { engine.d2d_dc.FillRoundedRectangle(&d2d_rrect(r, radius), &b) };
    }
}

pub fn fill_rect(engine: &GlassEngine, r: Rect, color: ColorF) {
    if let Ok(b) = engine.brush(color) {
        unsafe { engine.d2d_dc.FillRectangle(&d2d_rect(r), &b) };
    }
}

pub fn stroke_rrect(engine: &GlassEngine, r: Rect, radius: f32, color: ColorF, width: f32) {
    if let Ok(b) = engine.brush(color) {
        unsafe { engine.d2d_dc.DrawRoundedRectangle(&d2d_rrect(r, radius), &b, width, None) };
    }
}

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
    ChevronDown,
    ChevronRight,
    Eye,
    EyeOff,
    Info,
    Warning,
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
            Icon::Home => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx - s * 0.9, cy - s * 0.08), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx, cy - s * 0.85));
                        sink.AddLine(pt(cx + s * 0.9, cy - s * 0.08));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);

                        sink.BeginFigure(pt(cx - s * 0.62, cy + s * 0.02), D2D1_FIGURE_BEGIN_HOLLOW);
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
                            rect: D2D_RECT_F { left: rx, top: ry, right: rx + b, bottom: ry + b },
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
                        rect: D2D_RECT_F { left: cx - s * 0.88, top: cy - s * 0.68, right: cx + s * 0.88, bottom: cy + s * 0.68 },
                        radiusX: s * 0.24,
                        radiusY: s * 0.24,
                    },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(pt(cx - s * 0.24, cy - s * 0.68), pt(cx - s * 0.24, cy + s * 0.68), brush, stroke_w, st);
            }
            Icon::Search => {
                dc.DrawEllipse(
                    &D2D1_ELLIPSE { point: pt(cx - s * 0.14, cy - s * 0.14), radiusX: s * 0.58, radiusY: s * 0.58 },
                    brush,
                    stroke_w,
                    st,
                );
                dc.DrawLine(pt(cx + s * 0.28, cy + s * 0.28), pt(cx + s * 0.82, cy + s * 0.82), brush, stroke_w, st);
            }
            Icon::Bell => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx - s * 0.72, cy + s * 0.42), D2D1_FIGURE_BEGIN_HOLLOW);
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
                dc.DrawLine(pt(cx - s * 0.18, cy + s * 0.72), pt(cx + s * 0.18, cy + s * 0.72), brush, stroke_w, st);
            }
            Icon::Sliders => {
                let ys = [cy - s * 0.52, cy, cy + s * 0.52];
                let ks = [cx + s * 0.3, cx - s * 0.3, cx + s * 0.1];
                for (yy, kk) in ys.iter().zip(ks.iter()) {
                    dc.DrawLine(pt(cx - s * 0.82, *yy), pt(*kk - s * 0.24, *yy), brush, stroke_w, st);
                    dc.DrawLine(pt(*kk + s * 0.24, *yy), pt(cx + s * 0.82, *yy), brush, stroke_w, st);
                    dc.DrawEllipse(&D2D1_ELLIPSE { point: pt(*kk, *yy), radiusX: s * 0.22, radiusY: s * 0.22 }, brush, stroke_w, st);
                }
            }
            Icon::Plus => {
                dc.DrawLine(pt(cx - s * 0.78, cy), pt(cx + s * 0.78, cy), brush, stroke_w, st);
                dc.DrawLine(pt(cx, cy - s * 0.78), pt(cx, cy + s * 0.78), brush, stroke_w, st);
            }
            Icon::Minimize => {
                dc.DrawLine(pt(cx - s * 0.72, cy), pt(cx + s * 0.72, cy), brush, stroke_w, st);
            }
            Icon::Close => {
                dc.DrawLine(pt(cx - s * 0.62, cy - s * 0.62), pt(cx + s * 0.62, cy + s * 0.62), brush, stroke_w, st);
                dc.DrawLine(pt(cx + s * 0.62, cy - s * 0.62), pt(cx - s * 0.62, cy + s * 0.62), brush, stroke_w, st);
            }
            Icon::Copy => {
                dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: cx - s * 0.28, top: cy - s * 0.78, right: cx + s * 0.78, bottom: cy + s * 0.34 }, radiusX: 2.0, radiusY: 2.0 }, brush, stroke_w, st);
                dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: cx - s * 0.78, top: cy - s * 0.28, right: cx + s * 0.28, bottom: cy + s * 0.78 }, radiusX: 2.0, radiusY: 2.0 }, brush, stroke_w, st);
            }
            Icon::Palette => {
                dc.DrawEllipse(&D2D1_ELLIPSE { point: pt(cx, cy), radiusX: s * 0.78, radiusY: s * 0.78 }, brush, stroke_w, st);
                dc.FillEllipse(&D2D1_ELLIPSE { point: pt(cx - s * 0.26, cy - s * 0.22), radiusX: s * 0.14, radiusY: s * 0.14 }, brush);
                dc.FillEllipse(&D2D1_ELLIPSE { point: pt(cx + s * 0.24, cy - s * 0.22), radiusX: s * 0.14, radiusY: s * 0.14 }, brush);
                dc.FillEllipse(&D2D1_ELLIPSE { point: pt(cx - s * 0.18, cy + s * 0.28), radiusX: s * 0.14, radiusY: s * 0.14 }, brush);
            }
            Icon::Trash => {
                dc.DrawLine(pt(cx - s * 0.72, cy - s * 0.45), pt(cx + s * 0.72, cy - s * 0.45), brush, stroke_w, st);
                dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: cx - s * 0.55, top: cy - s * 0.42, right: cx + s * 0.55, bottom: cy + s * 0.78 }, radiusX: 2.0, radiusY: 2.0 }, brush, stroke_w, st);
                dc.DrawLine(pt(cx - s * 0.25, cy - s * 0.72), pt(cx + s * 0.25, cy - s * 0.72), brush, stroke_w, st);
            }
            Icon::Check => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx - s * 0.65, cy + s * 0.05), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx - s * 0.12, cy + s * 0.56));
                        sink.AddLine(pt(cx + s * 0.68, cy - s * 0.48));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Share => {
                dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: cx - s * 0.66, top: cy - s * 0.12, right: cx + s * 0.66, bottom: cy + s * 0.80 }, radiusX: 2.0, radiusY: 2.0 }, brush, stroke_w, st);
                dc.DrawLine(pt(cx, cy + s * 0.28), pt(cx, cy - s * 0.82), brush, stroke_w, st);
                dc.DrawLine(pt(cx - s * 0.34, cy - s * 0.48), pt(cx, cy - s * 0.82), brush, stroke_w, st);
                dc.DrawLine(pt(cx + s * 0.34, cy - s * 0.48), pt(cx, cy - s * 0.82), brush, stroke_w, st);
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
                        sink.BeginFigure(pt(cx - s * 0.54, cy - s * 0.78), D2D1_FIGURE_BEGIN_HOLLOW);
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
                        sink.BeginFigure(pt(cx - s * 0.45, cy - s * 0.72), D2D1_FIGURE_BEGIN_HOLLOW);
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
                            let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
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
                dc.DrawLine(pt(cx, cy - s * 0.78), pt(cx, cy + s * 0.36), brush, stroke_w, st);
                dc.DrawLine(pt(cx - s * 0.38, cy - s * 0.02), pt(cx, cy + s * 0.36), brush, stroke_w, st);
                dc.DrawLine(pt(cx + s * 0.38, cy - s * 0.02), pt(cx, cy + s * 0.36), brush, stroke_w, st);
                dc.DrawLine(pt(cx - s * 0.72, cy + s * 0.74), pt(cx + s * 0.72, cy + s * 0.74), brush, stroke_w, st);
            }
            Icon::More => {
                for ox in [-s * 0.56, 0.0, s * 0.56] {
                    dc.FillEllipse(&D2D1_ELLIPSE { point: pt(cx + ox, cy), radiusX: s * 0.14, radiusY: s * 0.14 }, brush);
                }
            }
            Icon::Folder => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx - s * 0.80, cy - s * 0.54), D2D1_FIGURE_BEGIN_HOLLOW);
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
                dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: cx - s * 0.82, top: cy - s * 0.34, right: cx + s * 0.08, bottom: cy + s * 0.34 }, radiusX: s * 0.34, radiusY: s * 0.34 }, brush, stroke_w, st);
                dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: cx - s * 0.08, top: cy - s * 0.34, right: cx + s * 0.82, bottom: cy + s * 0.34 }, radiusX: s * 0.34, radiusY: s * 0.34 }, brush, stroke_w, st);
            }
            Icon::Refresh => {
                dc.DrawEllipse(&D2D1_ELLIPSE { point: pt(cx, cy), radiusX: s * 0.62, radiusY: s * 0.62 }, brush, stroke_w, st);
                dc.DrawLine(pt(cx + s * 0.34, cy - s * 0.56), pt(cx + s * 0.72, cy - s * 0.22), brush, stroke_w, st);
            }
            Icon::Minus => {
                dc.DrawLine(pt(cx - s * 0.72, cy), pt(cx + s * 0.72, cy), brush, stroke_w, st);
            }
            Icon::ChevronLeft => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx + s * 0.24, cy - s * 0.62), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(pt(cx - s * 0.36, cy));
                        sink.AddLine(pt(cx + s * 0.24, cy + s * 0.62));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::ChevronDown => {
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(pt(cx - s * 0.62, cy - s * 0.24), D2D1_FIGURE_BEGIN_HOLLOW);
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
                        sink.BeginFigure(pt(cx - s * 0.24, cy - s * 0.62), D2D1_FIGURE_BEGIN_HOLLOW);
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
                dc.FillEllipse(&D2D1_ELLIPSE { point: pt(cx, cy), radiusX: s * 0.22, radiusY: s * 0.22 }, brush);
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
                dc.DrawLine(pt(cx - s * 0.72, cy + s * 0.68), pt(cx + s * 0.72, cy - s * 0.68), brush, stroke_w, st);
            }
            Icon::Info => {
                dc.DrawEllipse(&D2D1_ELLIPSE { point: pt(cx, cy), radiusX: s * 0.80, radiusY: s * 0.80 }, brush, stroke_w, st);
                dc.DrawLine(pt(cx, cy - s * 0.08), pt(cx, cy + s * 0.44), brush, stroke_w, st);
                dc.FillEllipse(&D2D1_ELLIPSE { point: pt(cx, cy - s * 0.38), radiusX: s * 0.11, radiusY: s * 0.11 }, brush);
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
                dc.DrawLine(pt(cx, cy - s * 0.22), pt(cx, cy + s * 0.22), brush, stroke_w, st);
                dc.FillEllipse(&D2D1_ELLIPSE { point: pt(cx, cy + s * 0.44), radiusX: s * 0.09, radiusY: s * 0.09 }, brush);
            }
        }
    }
}
