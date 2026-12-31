//! `Icon` family: TrendUp, TrendDown, PieChart, Cloud.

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
            _ => return false,
        }
    }
    true
}
