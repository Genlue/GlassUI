//! `Icon` family: Home, Grid, Search, Bell, Sliders, Plus, Minimize, Close, Copy, Check, More, Minus.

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
            Icon::Minus => {
                dc.DrawLine(
                    pt(cx - s * 0.72, cy),
                    pt(cx + s * 0.72, cy),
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
