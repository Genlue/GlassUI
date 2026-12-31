//! SF-Symbols-style vector icon drawing, split into family modules.
//!
//! [`draw_icon`] keeps the original signature (`primitives::draw_icon`) and dispatches to
//! one module per icon family; every family's drawing commands are unchanged.

use crate::primitives::{Icon, IconPathCommand};
use windows::core::Interface;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED,
    D2D1_FIGURE_END_OPEN, D2D_RECT_F, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext,
    ID2D1Factory1,
    ID2D1SolidColorBrush,
    ID2D1StrokeStyle,
    D2D1_ARC_SEGMENT,
    D2D1_ARC_SIZE_LARGE,
    D2D1_ARC_SIZE_SMALL,
    D2D1_CAP_STYLE_ROUND,
    D2D1_LINE_JOIN_ROUND,
    D2D1_STROKE_STYLE_PROPERTIES1,
    D2D1_SWEEP_DIRECTION_CLOCKWISE,
    D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
    D2D1_ELLIPSE,
    D2D1_ROUNDED_RECT,
};
use windows_numerics::Vector2;

mod system;
mod chrome;
mod actions;
mod status;
mod tools;
mod media;
mod finance;
mod travel;
mod data;
mod mail;

/// Rounded-cap / rounded-join stroke style shared by every stroked icon glyph.
pub(super) fn round_stroke(factory: &ID2D1Factory1) -> Option<ID2D1StrokeStyle> {
    let props = D2D1_STROKE_STYLE_PROPERTIES1 {
        startCap: D2D1_CAP_STYLE_ROUND,
        endCap: D2D1_CAP_STYLE_ROUND,
        dashCap: D2D1_CAP_STYLE_ROUND,
        lineJoin: D2D1_LINE_JOIN_ROUND,
        miterLimit: 2.0,
        ..Default::default()
    };
    unsafe { factory.CreateStrokeStyle(&props, None).ok()?.cast().ok() }
}

/// Point helper for Direct2D geometry sink calls.
pub(super) fn pt(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}

/// Builds a Direct2D arc segment ending at `(x, y)` with the given circular radius.
/// `clockwise` follows Direct2D's screen-space sweep (y points down); `large` selects the
/// arc larger than 180 degrees between the current point and `(x, y)`.
pub(super) fn arc_segment(x: f32, y: f32, radius: f32, clockwise: bool, large: bool) -> D2D1_ARC_SEGMENT {
    D2D1_ARC_SEGMENT {
        point: pt(x, y),
        size: D2D_SIZE_F {
            width: radius,
            height: radius,
        },
        rotationAngle: 0.0,
        sweepDirection: if clockwise {
            D2D1_SWEEP_DIRECTION_CLOCKWISE
        } else {
            D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE
        },
        arcSize: if large {
            D2D1_ARC_SIZE_LARGE
        } else {
            D2D1_ARC_SIZE_SMALL
        },
    }
}

/// Draws `icon` centred at `(cx, cy)` with half-size `s` (stroke width `stroke_w`).
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_icon(
    dc: &ID2D1DeviceContext,
    factory: &ID2D1Factory1,
    icon: Icon,
    cx: f32,
    cy: f32,
    s: f32,
    stroke_w: f32,
    brush: &ID2D1SolidColorBrush,
) {
    let style = round_stroke(factory);
    let st = style.as_ref();

    unsafe {
        if let Icon::Custom(path) = icon {
            if let Ok(geo) = factory.CreatePathGeometry() {
                let fill = path.is_filled();
                if let Ok(sink) = geo.Open() {
                    let mut figure_open = false;
                    for cmd in path.commands {
                        match *cmd {
                            IconPathCommand::MoveTo(x, y) => {
                                if figure_open {
                                    sink.EndFigure(if fill {
                                        D2D1_FIGURE_END_CLOSED
                                    } else {
                                        D2D1_FIGURE_END_OPEN
                                    });
                                }
                                sink.BeginFigure(
                                    pt(cx + x * s, cy + y * s),
                                    if fill {
                                        D2D1_FIGURE_BEGIN_FILLED
                                    } else {
                                        D2D1_FIGURE_BEGIN_HOLLOW
                                    },
                                );
                                figure_open = true;
                            }
                            IconPathCommand::LineTo(x, y) => {
                                if figure_open {
                                    sink.AddLine(pt(cx + x * s, cy + y * s));
                                }
                            }
                            IconPathCommand::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                                if figure_open {
                                    sink.AddBezier(&windows::Win32::Graphics::Direct2D::Common::D2D1_BEZIER_SEGMENT {
                                        point1: pt(cx + c1x * s, cy + c1y * s),
                                        point2: pt(cx + c2x * s, cy + c2y * s),
                                        point3: pt(cx + x * s, cy + y * s),
                                    });
                                }
                            }
                            IconPathCommand::Close => {
                                if figure_open {
                                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                                    figure_open = false;
                                }
                            }
                        }
                    }
                    // Fill mode needs closed figures; stroke mode keeps an unterminated
                    // figure open, matching the previous implicit sink-close behavior.
                    if figure_open {
                        sink.EndFigure(if fill {
                            D2D1_FIGURE_END_CLOSED
                        } else {
                            D2D1_FIGURE_END_OPEN
                        });
                    }
                    let _ = sink.Close();
                }
                if fill {
                    dc.FillGeometry(&geo, brush, None);
                } else {
                    dc.DrawGeometry(&geo, brush, stroke_w, st);
                }
            }
            return;
        }
    }

    let _ = system::draw(icon, dc, factory, cx, cy, s, stroke_w, brush, st)
        || chrome::draw(icon, dc, factory, cx, cy, s, stroke_w, brush, st)
        || actions::draw(icon, dc, factory, cx, cy, s, stroke_w, brush, st)
        || status::draw(icon, dc, factory, cx, cy, s, stroke_w, brush, st)
        || tools::draw(icon, dc, factory, cx, cy, s, stroke_w, brush, st)
        || media::draw(icon, dc, factory, cx, cy, s, stroke_w, brush, st)
        || finance::draw(icon, dc, factory, cx, cy, s, stroke_w, brush, st)
        || travel::draw(icon, dc, factory, cx, cy, s, stroke_w, brush, st)
        || data::draw(icon, dc, factory, cx, cy, s, stroke_w, brush, st)
        || mail::draw(icon, dc, factory, cx, cy, s, stroke_w, brush, st);
}
