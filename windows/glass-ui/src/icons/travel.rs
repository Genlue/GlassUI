//! `Icon` family: Map, Location, Pin, Bus, Bag, Compass.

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
            _ => return false,
        }
    }
    true
}
