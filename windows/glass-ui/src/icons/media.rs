//! `Icon` family: Heart, Play, Star, Eyedropper, Undo, Layers, Hand.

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
            _ => return false,
        }
    }
    true
}
