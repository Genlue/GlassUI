//! `Icon` family: Cursor, Rectangle, Circle, Text, Sticky, Line, Image, Frame.

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    icon: Icon,
    dc: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    cx: f32,
    cy: f32,
    s: f32,
    stroke_w: f32,
    brush: &ID2D1SolidColorBrush,
    st: Option<&ID2D1StrokeStyle>,
) -> bool {
    unsafe {
        match icon {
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
            _ => return false,
        }
    }
    true
}
