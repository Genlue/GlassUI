//! `Icon` family: Mail, Send, Reply, Archive, Paperclip, Pencil.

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
            Icon::Mail | Icon::MailUnread => {
                // Envelope outline with a V flap; MailUnread fills a dot in the centre.
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - 0.88 * s,
                            top: cy - 0.62 * s,
                            right: cx + 0.88 * s,
                            bottom: cy + 0.62 * s,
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
                            pt(cx - 0.70 * s, cy - 0.40 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx, cy + 0.10 * s));
                        sink.AddLine(pt(cx + 0.70 * s, cy - 0.40 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
                if matches!(icon, Icon::MailUnread) {
                    dc.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx, cy + 0.22 * s),
                            radiusX: s * 0.27,
                            radiusY: s * 0.27,
                        },
                        brush,
                    );
                }
            }
            Icon::Send => {
                // Paper plane: notched triangle with a short centre fold.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.86 * s, cy - 0.72 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.88 * s, cy));
                        sink.AddLine(pt(cx - 0.86 * s, cy + 0.72 * s));
                        sink.AddLine(pt(cx - 0.50 * s, cy));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        sink.BeginFigure(
                            pt(cx - 0.50 * s, cy),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.22 * s, cy));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Reply | Icon::Forward | Icon::ReplyAll => {
                // Left (Reply / ReplyAll) or right (Forward) arrow with a bent tail; ReplyAll
                // adds a second chevron behind the first.
                let left = !matches!(icon, Icon::Forward);
                let dir = if left { -1.0 } else { 1.0 };
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        // Head
                        sink.BeginFigure(
                            pt(cx + dir * 0.82 * s, cy - 0.26 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + dir * 0.38 * s, cy - 0.70 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        sink.BeginFigure(
                            pt(cx + dir * 0.82 * s, cy - 0.26 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + dir * 0.38 * s, cy + 0.18 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        // Tail
                        sink.BeginFigure(
                            pt(cx + dir * 0.82 * s, cy - 0.26 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + dir * 0.10 * s, cy - 0.26 * s));
                        sink.AddLine(pt(cx - dir * 0.36 * s, cy - 0.10 * s));
                        sink.AddLine(pt(cx - dir * 0.66 * s, cy + 0.24 * s));
                        sink.AddLine(pt(cx - dir * 0.66 * s, cy + 0.68 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        if matches!(icon, Icon::ReplyAll) {
                            // Second chevron tucked behind the first.
                            sink.BeginFigure(
                                pt(cx + dir * 0.42 * s, cy - 0.26 * s),
                                D2D1_FIGURE_BEGIN_HOLLOW,
                            );
                            sink.AddLine(pt(cx + dir * 0.02 * s, cy - 0.66 * s));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                            sink.BeginFigure(
                                pt(cx + dir * 0.42 * s, cy - 0.26 * s),
                                D2D1_FIGURE_BEGIN_HOLLOW,
                            );
                            sink.AddLine(pt(cx + dir * 0.02 * s, cy + 0.14 * s));
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Archive => {
                // Lid box on top of a body box with a centre handle slot.
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - 0.88 * s,
                            top: cy - 0.72 * s,
                            right: cx + 0.88 * s,
                            bottom: cy - 0.32 * s,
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
                            pt(cx - 0.74 * s, cy - 0.32 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - 0.74 * s, cy + 0.62 * s));
                        sink.AddLine(pt(cx + 0.74 * s, cy + 0.62 * s));
                        sink.AddLine(pt(cx + 0.74 * s, cy - 0.32 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        sink.BeginFigure(
                            pt(cx - 0.30 * s, cy + 0.12 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.30 * s, cy + 0.12 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Paperclip => {
                // Two nested U loops tilted slightly (classic paperclip silhouette).
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        // Outer loop: down the left side, around the bottom, up the right.
                        sink.BeginFigure(
                            pt(cx + 0.42 * s, cy - 0.24 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.42 * s, cy + 0.40 * s));
                        sink.AddArc(&arc_segment(
                            cx,
                            cy + 0.40 * s,
                            s * 0.42,
                            false,
                            false,
                        ));
                        sink.AddLine(pt(cx - 0.42 * s, cy - 0.36 * s));
                        sink.AddLine(pt(cx - 0.42 * s, cy + 0.22 * s));
                        sink.AddArc(&arc_segment(
                            cx,
                            cy + 0.22 * s,
                            s * 0.42,
                            true,
                            false,
                        ));
                        sink.AddLine(pt(cx + 0.42 * s, cy - 0.48 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        // Inner clip returning from the top-right.
                        sink.BeginFigure(
                            pt(cx - 0.10 * s, cy - 0.72 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - 0.10 * s, cy + 0.20 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                    }
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            Icon::Pencil => {
                // Diagonal pencil body with an eraser band and a pointed nib at bottom-left.
                if let Ok(geo) = factory.CreatePathGeometry() {
                    if let Ok(sink) = geo.Open() {
                        sink.BeginFigure(
                            pt(cx - 0.66 * s, cy + 0.24 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.36 * s, cy - 0.78 * s));
                        sink.AddLine(pt(cx + 0.80 * s, cy - 0.34 * s));
                        sink.AddLine(pt(cx - 0.22 * s, cy + 0.68 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        // Nib
                        sink.BeginFigure(
                            pt(cx - 0.66 * s, cy + 0.24 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx - 0.84 * s, cy + 0.82 * s));
                        sink.AddLine(pt(cx - 0.22 * s, cy + 0.68 * s));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        // Eraser band
                        sink.BeginFigure(
                            pt(cx + 0.06 * s, cy - 0.48 * s),
                            D2D1_FIGURE_BEGIN_HOLLOW,
                        );
                        sink.AddLine(pt(cx + 0.50 * s, cy - 0.04 * s));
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
