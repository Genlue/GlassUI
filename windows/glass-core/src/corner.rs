//! Corner-shape resolution: **a square glass shape is a circle.**
//!
//! R8 shape rule (Rust core, shared by `glass-ui`, `glass-view` and the `glass-win`
//! renderer):
//!
//! - When a component's rect is a **square** (`w == h`, within [`SQUARE_EPS_DP`]) its corners
//!   are resolved to a full **perfect circle**: radius `min(w, h) / 2` and **no continuous
//!   squircle smoothing** ([`CIRCLE_SMOOTHING`], i.e. the shaders evaluate the exact
//!   circular-arc SDF — the same circle Direct2D draws for a fully-rounded rect).
//!   A square icon button, a square glass chip or a square floating panel is therefore
//!   always a true circle, never a rounded square ("方圆") or a superellipse.
//! - Any other rect keeps its requested radius (clamped to half the shorter side) and the
//!   default G2 continuous squircle smoothing [`LiquidGlassTokens::CORNER_SMOOTHING`].
//!
//! This module is pure arithmetic (no GPU, no platform deps) so every consumer resolves the
//! same radius and smoothing for hit-testing, D2D overlays and the glass shaders.

use crate::layout::Rect;
use crate::tokens::LiquidGlassTokens;

/// Tolerance (dp) for "this rect is a square". Layout uses fractional dp, so a 38 dp icon
/// button may be measured as `38.0001` after spring animation / rounding; half a dp still
/// keeps clearly rectangular chips (e.g. 40x28) on the rounded-rect path.
pub const SQUARE_EPS_DP: f32 = 0.5;

/// Corner smoothing used for circular shapes: `0.0` disables the continuous squircle and
/// makes the shaders use the plain rounded-rect SDF (an exact circle at radius `min/2`).
pub const CIRCLE_SMOOTHING: f32 = 0.0;

/// Returns `true` when `rect` is a square within [`SQUARE_EPS_DP`] (non-empty).
#[inline]
pub fn is_square(rect: Rect) -> bool {
    rect.w > 0.0 && rect.h > 0.0 && (rect.w - rect.h).abs() <= SQUARE_EPS_DP
}

/// Resolves the corner radius for a shape of `rect` with requested `radius`:
///
/// - square (within [`SQUARE_EPS_DP`]) → `min(w, h) / 2` (a perfect circle, whatever was
///   requested);
/// - otherwise `radius` clamped into `0.0..=min(w, h) / 2` (`NaN` → `0.0`);
/// - degenerate rect (`w <= 0` or `h <= 0`) → `0.0`.
///
/// Use this everywhere a component turns a design radius into pixels (glass surfaces,
/// icon / text buttons, panels, cards, D2D rounded rects and rounded clip masks) so the
/// circle rule is applied once and consistently.
#[inline]
pub fn corner_radius_for_shape(rect: Rect, radius: f32) -> f32 {
    if !(rect.w > 0.0) || !(rect.h > 0.0) {
        return 0.0;
    }
    let half = rect.w.min(rect.h) * 0.5;
    if is_square(rect) {
        return half;
    }
    if radius.is_nan() {
        return 0.0;
    }
    radius.clamp(0.0, half)
}

/// Corner smoothing parameter for a shape of `rect`: [`CIRCLE_SMOOTHING`] (`0.0`, exact
/// circular arcs) for squares and the G2 continuous squircle
/// [`LiquidGlassTokens::CORNER_SMOOTHING`] otherwise.
#[inline]
pub fn corner_smoothing_for(rect: Rect) -> f32 {
    if is_square(rect) {
        CIRCLE_SMOOTHING
    } else {
        LiquidGlassTokens::CORNER_SMOOTHING
    }
}

#[cfg(test)]
mod tests {
    use super::{
        corner_radius_for_shape, corner_smoothing_for, is_square, CIRCLE_SMOOTHING, SQUARE_EPS_DP,
    };
    use crate::layout::Rect;
use crate::tokens::LiquidGlassTokens;

    #[test]
    fn square_rects_are_detected_within_tolerance() {
        assert!(is_square(Rect::new(10.0, 10.0, 38.0, 38.0)));
        assert!(is_square(Rect::new(0.0, 0.0, 24.0, 24.2)));
        assert!(is_square(Rect::new(0.0, 0.0, 24.0, 23.6)));
        // Clearly rectangular / degenerate rects are not squares.
        assert!(!is_square(Rect::new(0.0, 0.0, 38.0, 37.0)));
        assert!(!is_square(Rect::new(0.0, 0.0, 40.0, 24.0)));
        assert!(!is_square(Rect::new(0.0, 0.0, 0.0, 0.0)));
        assert!(!is_square(Rect::new(0.0, 0.0, -10.0, -10.0)));
        assert!(!is_square(Rect::new(0.0, 0.0, 38.0, 0.0)));
        assert!(!is_square(Rect::new(0.0, 0.0, f32::NAN, 38.0)));
    }

    #[test]
    fn square_shapes_always_resolve_to_a_perfect_circle() {
        let square = Rect::new(100.0, 40.0, 38.0, 38.0);
        // The requested radius is ignored: 12 dp (Chrome role), 0 dp or 999 all give 19.
        for requested in [0.0, 6.0, 12.0, 18.0, 19.0, 40.0, 999.0, f32::NAN, -4.0] {
            let r = corner_radius_for_shape(square, requested);
            assert!(
                (r - 19.0).abs() < 1e-6,
                "square requested {requested} → radius {r} (expected half side 19)"
            );
        }
        // Press-scaled squares stay circles (scale_about_center keeps w == h).
        let swollen = Rect::new(60.0, 24.0, 38.0 * 1.085, 38.0 * 1.085);
        assert!(is_square(swollen));
        assert!((corner_radius_for_shape(swollen, 12.0) - 38.0 * 1.085 * 0.5).abs() < 1e-4);
        // A 24 dp square chip: circle radius 12.
        assert!((corner_radius_for_shape(Rect::new(0.0, 0.0, 24.0, 24.0), 8.0) - 12.0).abs() < 1e-6);
    }

    #[test]
    fn square_shapes_disable_squircle_smoothing() {
        let square = Rect::new(0.0, 0.0, 38.0, 38.0);
        assert_eq!(corner_smoothing_for(square), CIRCLE_SMOOTHING);
        assert_eq!(corner_smoothing_for(square), 0.0);
        // Non-square rects keep the G2 continuous squircle smoothing.
        let wide = Rect::new(0.0, 0.0, 300.0, 120.0);
        assert_eq!(corner_smoothing_for(wide), LiquidGlassTokens::CORNER_SMOOTHING);
        assert_ne!(CIRCLE_SMOOTHING, LiquidGlassTokens::CORNER_SMOOTHING);
        assert_eq!(SQUARE_EPS_DP, 0.5);
    }

    #[test]
    fn non_square_rects_keep_their_radius_clamped_to_half_the_shorter_side() {
        let wide = Rect::new(10.0, 20.0, 300.0, 120.0);
        assert_eq!(corner_radius_for_shape(wide, 18.0), 18.0);
        assert_eq!(corner_radius_for_shape(wide, 0.0), 0.0);
        assert_eq!(corner_radius_for_shape(wide, -5.0), 0.0);
        assert_eq!(corner_radius_for_shape(wide, f32::NAN), 0.0);
        assert_eq!(corner_radius_for_shape(wide, 500.0), 60.0);
        assert_eq!(corner_radius_for_shape(wide, f32::INFINITY), 60.0);
        // Near-square but not square (40 x 36): normal rounded rect, radius clamped to 18.
        let tallish = Rect::new(0.0, 0.0, 40.0, 36.0);
        assert_eq!(corner_radius_for_shape(tallish, 12.0), 12.0);
        assert_eq!(corner_radius_for_shape(tallish, 999.0), 18.0);
        // Degenerate rects resolve to zero.
        assert_eq!(corner_radius_for_shape(Rect::new(0.0, 0.0, 0.0, 38.0), 12.0), 0.0);
        assert_eq!(corner_radius_for_shape(Rect::new(0.0, 0.0, 38.0, 0.0), 12.0), 0.0);
    }
}
