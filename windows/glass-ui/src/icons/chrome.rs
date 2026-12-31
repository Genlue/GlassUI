//! `Icon` family: Columns, SidebarLeft, SidebarRight, Calendar, Tag, Flag, Filter, Sort.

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
            _ => return false,
        }
    }
    true
}
