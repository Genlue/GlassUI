//! `Icon` family: Sparkle, Palette, Eye, EyeOff, Info, Warning, Sun, Moon, Gear.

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
            _ => return false,
        }
    }
    true
}
