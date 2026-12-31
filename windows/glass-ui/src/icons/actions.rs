//! `Icon` family: Trash, Share, Bookmark, Download, Folder, Link, Refresh, ChevronLeft, ChevronUp, ChevronDown, ChevronRight.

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
            _ => return false,
        }
    }
    true
}
