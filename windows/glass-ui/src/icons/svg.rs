//! SVG path-data (`d` attribute) parser feeding Direct2D path geometry.
//!
//! Lucide glyphs ship as SVG paths on a 24x24 grid using the full SVG path grammar
//! (`M L H V C S Q T A Z` in absolute and relative form, implicit repeated commands,
//! packed arc flags such as `a1 1 0 0 0-1-1`). [`build_geometry`] turns the flattened
//! path strings of one glyph into a single `ID2D1PathGeometry`:
//!
//! - lines / cubic Beziers / quadratic Beziers map to the matching sink primitives;
//! - SVG elliptical arcs are converted to cubic Bezier segments (<= 90 degrees each, the
//!   standard centre-parameterisation from SVG 1.1 appendix F.6), so rotated / elliptical
//!   arcs render exactly while staying on the portable `AddBezier` sink path;
//! - `Z` closes the current figure; a following command without a new `M` starts a new
//!   figure at the closed sub-path's start point (SVG behaviour).
//!
//! Stroking is done by the caller (`DrawGeometry` with round caps / joins), so all figures
//! are emitted hollow.

use windows::core::Interface;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Factory1, ID2D1Geometry, ID2D1GeometrySink, D2D1_QUADRATIC_BEZIER_SEGMENT,
};
use windows_numerics::Vector2;

#[inline]
fn v(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}

/// Builds one path geometry from a glyph's SVG path strings. Returns `None` when Direct2D
/// cannot open a geometry (lost / unsupported device) — callers simply skip the glyph.
pub(super) fn build_geometry(factory: &ID2D1Factory1, paths: &[&str]) -> Option<ID2D1Geometry> {
    unsafe {
        let geo = factory.CreatePathGeometry().ok()?;
        let sink = geo.Open().ok()?;
        for d in paths {
            parse_into(d, &sink);
        }
        let _ = sink.Close();
        // `ID2D1PathGeometry1` derives from `ID2D1PathGeometry` -> `ID2D1Geometry`; the base
        // geometry interface carries everything the renderer needs (bounds, transform, draw).
        geo.cast::<ID2D1Geometry>().ok()
    }
}

/// Parses one SVG `d` string into the open geometry sink.
fn parse_into(d: &str, sink: &ID2D1GeometrySink) {
    unsafe {
    let mut lx = Lexer::new(d);
    let mut cx = 0.0f32; // current point
    let mut cy = 0.0f32;
    let mut sx = 0.0f32; // current sub-path start
    let mut sy = 0.0f32;
    let mut figure = false;
    // Last control point (absolute) of the most recent cubic / quadratic, for S / s / T / t.
    let mut last_ctrl: Option<(f32, f32)> = None;
    let mut last_cmd = 0u8;
    let mut cmd = 0u8;

    while let Some(c) = lx.next_command() {
        if c.is_ascii_alphabetic() {
            cmd = c;
        } else {
            lx.push_back(c);
            if cmd == 0 {
                break;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        let up = cmd.to_ascii_uppercase();
        let ox = if rel { cx } else { 0.0 };
        let oy = if rel { cy } else { 0.0 };
        match up {
            b'M' => {
                let Some(x) = lx.number() else { break };
                let Some(y) = lx.number() else { break };
                let (nx, ny) = (ox + x, oy + y);
                if figure {
                    end_figure(sink, false, cx, cy);
                }
                sink.BeginFigure(v(nx, ny), D2D1_FIGURE_BEGIN_HOLLOW);
                figure = true;
                cx = nx;
                cy = ny;
                sx = nx;
                sy = ny;
                last_ctrl = None;
                // Subsequent coordinate pairs are implicit LineTo.
                cmd = if rel { b'l' } else { b'L' };
            }
            b'Z' => {
                if figure {
                    end_figure(sink, true, cx, cy);
                    figure = false;
                    cx = sx;
                    cy = sy;
                }
                last_ctrl = None;
            }
            b'L' => {
                let Some(x) = lx.number() else { break };
                let Some(y) = lx.number() else { break };
                let (nx, ny) = (ox + x, oy + y);
                if ensure_open(sink, &mut figure, cx, cy) {
                    sink.AddLine(v(nx, ny));
                }
                cx = nx;
                cy = ny;
                last_ctrl = None;
            }
            b'H' => {
                let Some(x) = lx.number() else { break };
                let nx = ox + x;
                if ensure_open(sink, &mut figure, cx, cy) {
                    sink.AddLine(v(nx, cy));
                }
                cx = nx;
                last_ctrl = None;
            }
            b'V' => {
                let Some(y) = lx.number() else { break };
                let ny = oy + y;
                if ensure_open(sink, &mut figure, cx, cy) {
                    sink.AddLine(v(cx, ny));
                }
                cy = ny;
                last_ctrl = None;
            }
            b'C' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    lx.number(),
                    lx.number(),
                    lx.number(),
                    lx.number(),
                    lx.number(),
                    lx.number(),
                ) else {
                    break;
                };
                let (c1x, c1y, c2x, c2y, nx, ny) =
                    (ox + x1, oy + y1, ox + x2, oy + y2, ox + x, oy + y);
                if ensure_open(sink, &mut figure, cx, cy) {
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: v(c1x, c1y),
                        point2: v(c2x, c2y),
                        point3: v(nx, ny),
                    });
                }
                last_ctrl = Some((c2x, c2y));
                cx = nx;
                cy = ny;
            }
            b'S' => {
                let (Some(x2), Some(y2), Some(x), Some(y)) =
                    (lx.number(), lx.number(), lx.number(), lx.number())
                else {
                    break;
                };
                let (c1x, c1y) = match (last_cmd.to_ascii_uppercase(), last_ctrl) {
                    (b'C', Some((px, py))) => (2.0 * cx - px, 2.0 * cy - py),
                    (b'S', Some((px, py))) => (2.0 * cx - px, 2.0 * cy - py),
                    _ => (cx, cy),
                };
                let (c2x, c2y, nx, ny) = (ox + x2, oy + y2, ox + x, oy + y);
                if ensure_open(sink, &mut figure, cx, cy) {
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: v(c1x, c1y),
                        point2: v(c2x, c2y),
                        point3: v(nx, ny),
                    });
                }
                last_ctrl = Some((c2x, c2y));
                cx = nx;
                cy = ny;
            }
            b'Q' => {
                let (Some(qx), Some(qy), Some(x), Some(y)) =
                    (lx.number(), lx.number(), lx.number(), lx.number())
                else {
                    break;
                };
                let (qx, qy, nx, ny) = (ox + qx, oy + qy, ox + x, oy + y);
                if ensure_open(sink, &mut figure, cx, cy) {
                    sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT {
                        point1: v(qx, qy),
                        point2: v(nx, ny),
                    });
                }
                last_ctrl = Some((qx, qy));
                cx = nx;
                cy = ny;
            }
            b'T' => {
                let (Some(x), Some(y)) = (lx.number(), lx.number()) else {
                    break;
                };
                let (qx, qy) = match (last_cmd.to_ascii_uppercase(), last_ctrl) {
                    (b'Q', Some((px, py))) => (2.0 * cx - px, 2.0 * cy - py),
                    (b'T', Some((px, py))) => (2.0 * cx - px, 2.0 * cy - py),
                    _ => (cx, cy),
                };
                let (nx, ny) = (ox + x, oy + y);
                if ensure_open(sink, &mut figure, cx, cy) {
                    sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT {
                        point1: v(qx, qy),
                        point2: v(nx, ny),
                    });
                }
                last_ctrl = Some((qx, qy));
                cx = nx;
                cy = ny;
            }
            b'A' => {
                let (Some(rx), Some(ry), Some(rot), Some(large), Some(sweep), Some(x), Some(y)) = (
                    lx.number(),
                    lx.number(),
                    lx.number(),
                    lx.flag(),
                    lx.flag(),
                    lx.number(),
                    lx.number(),
                ) else {
                    break;
                };
                let (nx, ny) = (ox + x, oy + y);
                if ensure_open(sink, &mut figure, cx, cy) {
                    let mut beziers: Vec<[f32; 6]> = Vec::with_capacity(8);
                    arc_to_cubics(cx, cy, rx, ry, rot, large, sweep, nx, ny, &mut beziers);
                    if beziers.is_empty() {
                        // Degenerate arc (zero radius): SVG falls back to a straight line.
                        sink.AddLine(v(nx, ny));
                    } else {
                        for b in &beziers {
                            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                                point1: v(b[0], b[1]),
                                point2: v(b[2], b[3]),
                                point3: v(b[4], b[5]),
                            });
                        }
                    }
                }
                cx = nx;
                cy = ny;
                last_ctrl = None;
            }
            _ => {
                // Unknown command: stop parsing this sub-path instead of spinning forever.
                break;
            }
        }
        last_cmd = cmd;
    }
    if figure {
        end_figure(sink, false, cx, cy);
    }
    }
}

/// Ends the open figure, reporting whether it was closed with `Z`.
fn end_figure(sink: &ID2D1GeometrySink, closed: bool, _cx: f32, _cy: f32) {
    unsafe {
        let _ = sink.EndFigure(if closed {
            D2D1_FIGURE_END_CLOSED
        } else {
            D2D1_FIGURE_END_OPEN
        });
    }
}

/// Starts an implicit figure at the current point (a drawing command after `Z`).
fn ensure_open(sink: &ID2D1GeometrySink, figure: &mut bool, cx: f32, cy: f32) -> bool {
    if !*figure {
        unsafe { sink.BeginFigure(v(cx, cy), D2D1_FIGURE_BEGIN_HOLLOW) };
        *figure = true;
    }
    true
}

/// Converts an SVG elliptical arc to cubic Bezier segments (SVG 1.1 F.6.5 / F.6.6).
///
/// The arc is split into segments of at most 90 degrees; each segment uses the Hermite
/// tangent control points `P + k * P'` with `k = 4/3 * tan(delta / 4)`.
#[allow(clippy::too_many_arguments)]
fn arc_to_cubics(
    x1: f32,
    y1: f32,
    rx: f32,
    ry: f32,
    x_rotation_deg: f32,
    large_arc: bool,
    sweep: bool,
    x2: f32,
    y2: f32,
    out: &mut Vec<[f32; 6]>,
) {
    let mut rx = rx.abs() as f64;
    let mut ry = ry.abs() as f64;
    let (x1, y1, x2, y2) = (x1 as f64, y1 as f64, x2 as f64, y2 as f64);
    if rx <= 1e-9 || ry <= 1e-9 || (x1 - x2).abs() + (y1 - y2).abs() < 1e-12 {
        return;
    }
    let phi = (x_rotation_deg as f64).to_radians();
    let (sin_p, cos_p) = phi.sin_cos();
    let dx = (x1 - x2) * 0.5;
    let dy = (y1 - y2) * 0.5;
    // Step 1: transform to the ellipse-aligned frame.
    let x1p = cos_p * dx + sin_p * dy;
    let y1p = -sin_p * dx + cos_p * dy;
    // Step 2: correct out-of-range radii.
    let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }
    // Step 3: centre in the transformed frame.
    let (rx2, ry2) = (rx * rx, ry * ry);
    let (x1p2, y1p2) = (x1p * x1p, y1p * y1p);
    let num = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
    let den = rx2 * y1p2 + ry2 * x1p2;
    let coef = if den > 1e-12 {
        let sign = if large_arc != sweep { 1.0 } else { -1.0 };
        sign * (num / den).sqrt()
    } else {
        0.0
    };
    let cxp = coef * (rx * y1p / ry);
    let cyp = coef * (-ry * x1p / rx);
    let cx = cos_p * cxp - sin_p * cyp + (x1 + x2) * 0.5;
    let cy = sin_p * cxp + cos_p * cyp + (y1 + y2) * 0.5;
    // Step 4: start angle and sweep.
    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;
    let theta1 = uy.atan2(ux);
    let mut dtheta = (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    if !sweep && dtheta > 0.0 {
        dtheta -= std::f64::consts::TAU;
    } else if sweep && dtheta < 0.0 {
        dtheta += std::f64::consts::TAU;
    }
    let segments = (dtheta.abs() / std::f64::consts::FRAC_PI_2).ceil().max(1.0) as usize;
    let delta = dtheta / segments as f64;
    let alpha = 4.0 / 3.0 * (delta / 4.0).tan();
    // Ellipse-frame point -> user space (rotate by phi, then translate by the centre).
    let point = |px: f64, py: f64| -> (f32, f32) {
        (
            (cos_p * px - sin_p * py + cx) as f32,
            (sin_p * px + cos_p * py + cy) as f32,
        )
    };
    // Ellipse-frame direction -> user space (rotation only, no translation).
    let vector = |px: f64, py: f64| -> (f32, f32) {
        (
            (cos_p * px - sin_p * py) as f32,
            (sin_p * px + cos_p * py) as f32,
        )
    };
    let mut t = theta1;
    for _ in 0..segments {
        let t2 = t + delta;
        let (s1, c1) = t.sin_cos();
        let (s2, c2) = t2.sin_cos();
        let p1 = point(rx * c1, ry * s1);
        let p2 = point(rx * c2, ry * s2);
        // Derivative of the ellipse: (-rx sin t, ry cos t).
        let d1 = vector(rx * -s1 * alpha, ry * c1 * alpha);
        let d2 = vector(rx * -s2 * alpha, ry * c2 * alpha);
        out.push([
            p1.0 + d1.0,
            p1.1 + d1.1,
            p2.0 - d2.0,
            p2.1 - d2.1,
            p2.0,
            p2.1,
        ]);
        t = t2;
    }
}

/// Cursor over an SVG path `d` string.
struct Lexer<'a> {
    s: &'a [u8],
    pos: usize,
    pushback: Option<u8>,
}

impl<'a> Lexer<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            s: s.as_bytes(),
            pos: 0,
            pushback: None,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.s.len() {
            match self.s[self.pos] {
                b' ' | b'\t' | b'\n' | b'\r' | b',' => self.pos += 1,
                _ => break,
            }
        }
    }

    /// Next command letter / the pushed-back byte, skipping whitespace and commas.
    fn next_command(&mut self) -> Option<u8> {
        if let Some(c) = self.pushback.take() {
            return Some(c);
        }
        self.skip_ws();
        if self.pos >= self.s.len() {
            return None;
        }
        let c = self.s[self.pos];
        self.pos += 1;
        Some(c)
    }

    fn push_back(&mut self, c: u8) {
        self.pushback = Some(c);
    }

    /// Rewinds the byte handed back by [`Self::next_command`] so `number` / `flag` start at
    /// the exact character the implicit command continues with (e.g. the `9` in `M20 6 9 17`).
    fn rewind_pushback(&mut self) {
        if self.pushback.take().is_some() {
            self.pos = self.pos.saturating_sub(1);
        }
    }

    /// Parses one number (`+`/`-`, digits, fraction, exponent).
    fn number(&mut self) -> Option<f32> {
        self.rewind_pushback();
        self.skip_ws();
        let start = self.pos;
        if self.pos < self.s.len() && (self.s[self.pos] == b'+' || self.s[self.pos] == b'-') {
            self.pos += 1;
        }
        let mut digits = false;
        while self.pos < self.s.len() && self.s[self.pos].is_ascii_digit() {
            self.pos += 1;
            digits = true;
        }
        if self.pos < self.s.len() && self.s[self.pos] == b'.' {
            self.pos += 1;
            while self.pos < self.s.len() && self.s[self.pos].is_ascii_digit() {
                self.pos += 1;
                digits = true;
            }
        }
        if !digits {
            self.pos = start;
            return None;
        }
        if self.pos < self.s.len() && (self.s[self.pos] == b'e' || self.s[self.pos] == b'E') {
            let save = self.pos;
            self.pos += 1;
            if self.pos < self.s.len() && (self.s[self.pos] == b'+' || self.s[self.pos] == b'-') {
                self.pos += 1;
            }
            let mut exp_digits = false;
            while self.pos < self.s.len() && self.s[self.pos].is_ascii_digit() {
                self.pos += 1;
                exp_digits = true;
            }
            if !exp_digits {
                self.pos = save;
            }
        }
        let text = std::str::from_utf8(&self.s[start..self.pos]).ok()?;
        text.parse::<f32>().ok()
    }

    /// Parses one arc flag: a single `0` or `1` (no separator required after it).
    fn flag(&mut self) -> Option<bool> {
        self.rewind_pushback();
        self.skip_ws();
        if self.pos >= self.s.len() {
            return None;
        }
        let c = self.s[self.pos];
        if c == b'0' || c == b'1' {
            self.pos += 1;
            Some(c == b'1')
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{build_geometry, Lexer};

    /// Builds a Direct2D factory1 without any GPU (path geometry creation is device-free).
    fn test_factory() -> windows::Win32::Graphics::Direct2D::ID2D1Factory1 {
        use windows::core::Interface;
        use windows::Win32::Graphics::Direct2D::{
            ID2D1Factory, ID2D1Factory1, D2D1_FACTORY_TYPE_SINGLE_THREADED,
        };
        unsafe {
            let f: ID2D1Factory =
                windows::Win32::Graphics::Direct2D::D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                    .unwrap();
            f.cast().unwrap()
        }
    }

    /// Ink bounds (stroke included) of a geometry using the authored 2-unit round stroke.
    fn ink_bounds(
        geo: &windows::Win32::Graphics::Direct2D::ID2D1Geometry,
        style: Option<&windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle>,
    ) -> windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F {
        let identity = windows_numerics::Matrix3x2::identity();
        unsafe { geo.GetWidenedBounds(2.0, style, Some(&identity), 0.05) }.unwrap()
    }

    #[test]
    fn parses_lucide_path_syntax_into_stroked_geometry() {
        use super::super::round_stroke;
        use windows::core::Interface;
        use windows::Win32::Graphics::Direct2D::{ID2D1PathGeometry, ID2D1PathGeometry1};
        let factory = test_factory();
        let geo = build_geometry(
            &factory,
            &[
                // arcs, relative commands, packed flags, implicit line-tos
                "M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
                "M20 3v4",
                "M22 5h-4",
            ],
        )
        .expect("geometry");
        let path: ID2D1PathGeometry1 = geo.cast().unwrap();
        let figures = unsafe { path.GetFigureCount() }.unwrap_or(0);
        assert_eq!(figures, 3, "two sub-paths + two short lines");
        let segments = unsafe { path.GetSegmentCount() }.unwrap_or(0);
        assert!(segments >= 12, "arcs + lines must emit segments, got {segments}");
        let style = round_stroke(&factory);
        let b = ink_bounds(&geo, style.as_ref());
        assert!(b.left >= 0.0 && b.right <= 24.0, "bounds inside the 24 grid: {b:?}");
        assert!(b.right - b.left > 15.0 && b.bottom - b.top > 15.0, "ink box {b:?}");
        // The path geometry is a real stroked outline, not a fill.
        let _: ID2D1PathGeometry = path.cast().unwrap();
    }

    #[test]
    fn circle_and_rect_converters_round_trip_on_the_grid() {
        use super::super::round_stroke;
        let factory = test_factory();
        let style = round_stroke(&factory);
        // circle cx=12 cy=12 r=10 -> ink 1..23 with the 2-unit stroke.
        let circle = build_geometry(&factory, &["M 2 12 C 2 6.477 6.477 2 12 2 C 17.523 2 22 6.477 22 12 C 22 17.523 17.523 22 12 22 C 6.477 22 2 17.523 2 12 Z"]).unwrap();
        let b = ink_bounds(&circle, style.as_ref());
        assert!((b.left - 1.0).abs() < 0.2 && (b.right - 23.0).abs() < 0.2, "{b:?}");
        // Rounded rect x=3 y=3 w=18 h=18 r=2 (the Lucide `square`) -> ink 2..22.
        let rect = build_geometry(&factory, &["M 5 3 H 19 A 2 2 0 0 1 21 5 V 19 A 2 2 0 0 1 19 21 H 5 A 2 2 0 0 1 3 19 V 5 A 2 2 0 0 1 5 3 Z"]).unwrap();
        let b = ink_bounds(&rect, style.as_ref());
        assert!((b.left - 2.0).abs() < 0.2 && (b.right - 22.0).abs() < 0.2, "{b:?}");
    }

    #[test]
    fn every_lucide_glyph_builds_non_empty_geometry() {
        use super::super::lucide_data::GLYPHS;
        use super::super::round_stroke;
        let factory = test_factory();
        let style = round_stroke(&factory);
        let mut bad = Vec::new();
        for g in GLYPHS {
            let Some(geo) = build_geometry(&factory, g.paths) else {
                bad.push(format!("{}: no geometry", g.lucide));
                continue;
            };
            let b = ink_bounds(&geo, style.as_ref());
            let finite = b.left.is_finite()
                && b.top.is_finite()
                && b.right.is_finite()
                && b.bottom.is_finite();
            if !finite || b.right - b.left < 1.0 || b.bottom - b.top < 1.0 {
                bad.push(format!("{}: ink=({},{},{},{})", g.lucide, b.left, b.top, b.right, b.bottom));
            }
            if b.left < -1.0 || b.top < -1.0 || b.right > 25.0 || b.bottom > 25.0 {
                bad.push(format!("{}: ink outside the 24 grid: ({},{},{},{})", g.lucide, b.left, b.top, b.right, b.bottom));
            }
        }
        assert!(bad.is_empty(), "glyphs without usable ink: {bad:#?}");
    }

    #[test]
    fn lexer_reads_numbers_flags_and_compact_syntax() {
        let mut lx = Lexer::new("M3 10a2 2 0 0 1 .709-1.528l7-5.999A2 2 0 0 1 21 10");
        assert_eq!(lx.next_command(), Some(b'M'));
        assert_eq!(lx.number(), Some(3.0));
        assert_eq!(lx.number(), Some(10.0));
        assert_eq!(lx.next_command(), Some(b'a'));
        assert_eq!(lx.number(), Some(2.0));
        assert_eq!(lx.number(), Some(2.0));
        assert_eq!(lx.number(), Some(0.0));
        assert_eq!(lx.flag(), Some(false));
        assert_eq!(lx.flag(), Some(true));
        assert!((lx.number().unwrap() - 0.709).abs() < 1e-6);
        assert!((lx.number().unwrap() + 1.528).abs() < 1e-6);
        // Packed negative numbers after a letter.
        assert_eq!(lx.next_command(), Some(b'l'));
        assert_eq!(lx.number(), Some(7.0));
        assert_eq!(lx.number(), Some(-5.999));
    }
}
