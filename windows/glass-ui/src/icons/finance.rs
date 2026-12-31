//! `Icon` family: Lock, Wallet, CreditCard, Briefcase.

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
            _ => return false,
        }
    }
    true
}
