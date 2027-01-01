//! Declarative text builder, measurement, line limiting and ellipsis truncation.
//!
//! `Text` is a value builder analogous to SwiftUI's `Text`: it owns content and typography,
//! can be measured before layout, and draws into a caller-supplied rect under the same
//! Direct2D recording rules as other primitives.

use glass_core::ColorF;
use glass_win::GlassEngine;
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;
use windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_CLIP;
use windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NO_SNAP;
use windows::Win32::Graphics::DirectWrite::{
    IDWriteTextLayout, DWRITE_FONT_WEIGHT, DWRITE_PARAGRAPH_ALIGNMENT,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_FAR,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TRIMMING,
    DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};
use windows_numerics::{Matrix3x2, Vector2};

/// Result of measuring text with `Text::measure`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextMetrics {
    /// Measured advance width (<= max width).
    pub width: f32,
    /// Measured height, including all produced lines.
    pub height: f32,
    /// Number of laid-out lines.
    pub line_count: u32,
}

/// Stable, backend-independent font weight for [`Text`] and the weighted helpers.
///
/// Mirrors SwiftUI / CSS weight names and converts to DirectWrite's numeric weight
/// internally, so callers never need the `windows` crate in their public typography API.
/// [`FontWeight::default`] is `Regular` (400).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FontWeight {
    Thin,
    ExtraLight,
    Light,
    #[default]
    Regular,
    Medium,
    SemiBold,
    Bold,
    ExtraBold,
    Black,
    ExtraBlack,
}

impl FontWeight {
    /// DirectWrite numeric weight (100..=950) for this variant.
    pub const fn to_dwrite(self) -> DWRITE_FONT_WEIGHT {
        let weight = match self {
            Self::Thin => 100,
            Self::ExtraLight => 200,
            Self::Light => 300,
            Self::Regular => 400,
            Self::Medium => 500,
            Self::SemiBold => 600,
            Self::Bold => 700,
            Self::ExtraBold => 800,
            Self::Black => 900,
            Self::ExtraBlack => 950,
        };
        DWRITE_FONT_WEIGHT(weight)
    }

    /// Maps any DirectWrite weight to the nearest stable variant. Values between standard
    /// steps round to the closest step (`350` maps to `Light`, `550` to `Medium`, ...).
    pub const fn from_dwrite(weight: DWRITE_FONT_WEIGHT) -> Self {
        let w = weight.0;
        if w <= 150 {
            Self::Thin
        } else if w <= 250 {
            Self::ExtraLight
        } else if w <= 350 {
            Self::Light
        } else if w <= 450 {
            Self::Regular
        } else if w <= 550 {
            Self::Medium
        } else if w <= 650 {
            Self::SemiBold
        } else if w <= 750 {
            Self::Bold
        } else if w <= 850 {
            Self::ExtraBold
        } else if w <= 925 {
            Self::Black
        } else {
            Self::ExtraBlack
        }
    }
}

impl From<FontWeight> for DWRITE_FONT_WEIGHT {
    fn from(weight: FontWeight) -> Self {
        weight.to_dwrite()
    }
}

impl From<DWRITE_FONT_WEIGHT> for FontWeight {
    fn from(weight: DWRITE_FONT_WEIGHT) -> Self {
        Self::from_dwrite(weight)
    }
}

/// SwiftUI-style value builder for single- or multi-line text.
#[derive(Debug, Clone)]
pub struct Text {
    content: String,
    size_dp: f32,
    weight: FontWeight,
    color: ColorF,
    h_align: DWRITE_TEXT_ALIGNMENT,
    v_align: DWRITE_PARAGRAPH_ALIGNMENT,
    wrap: bool,
    max_lines: Option<u32>,
    truncate: bool,
    /// Optional halo `(color, radius_dp)` painted around the glyphs before the text itself.
    halo: Option<(ColorF, f32)>,
    /// Clockwise rotation in degrees around the center of the draw rect (`0.0` = upright).
    rotation_deg: f32,
}

impl Text {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            size_dp: glass_core::TypeScale::body_dp(),
            weight: FontWeight::Regular,
            color: ColorF::WHITE,
            h_align: DWRITE_TEXT_ALIGNMENT_LEADING,
            v_align: DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            wrap: false,
            max_lines: None,
            truncate: false,
            halo: None,
            rotation_deg: 0.0,
        }
    }

    pub fn size(mut self, size_dp: f32) -> Self {
        self.size_dp = size_dp.max(1.0);
        self
    }

    /// Sets the weight. Accepts [`FontWeight`] and, for backward compatibility, any
    /// DirectWrite weight (`DWRITE_FONT_WEIGHT` / `DWRITE_FONT_WEIGHT_BOLD`, ...).
    pub fn weight<W: Into<FontWeight>>(mut self, weight: W) -> Self {
        self.weight = weight.into();
        self
    }

    /// DirectWrite-interop alias for [`Text::weight`] that only accepts `DWRITE_FONT_WEIGHT`.
    pub fn weight_dw(mut self, weight: DWRITE_FONT_WEIGHT) -> Self {
        self.weight = FontWeight::from_dwrite(weight);
        self
    }

    pub fn color(mut self, color: ColorF) -> Self {
        self.color = color;
        self
    }

    /// Adds a halo (soft outline / glow) around the glyphs.
    ///
    /// At draw time the text layout is first painted in `color` at eight offsets around
    /// its normal origin (four cardinal + four diagonal directions, each `radius` dp away),
    /// and then the text itself is painted on top in its normal colour. A non-positive or
    /// non-finite `radius` disables the halo at draw time while keeping the stored value.
    /// The halo is painted before the main text, so the glyph interiors keep the text
    /// colour. Halos never affect [`Text::measure`] or truncation.
    pub fn halo(mut self, color: ColorF, radius: f32) -> Self {
        self.halo = Some((color, radius));
        self
    }

    /// Rotates the text clockwise by `angle` degrees (Direct2D's y-down convention) around
    /// the center of the `rect` passed to [`Text::draw`].
    ///
    /// `0.0` (the default) draws upright. The rotation is applied only for the duration of
    /// [`Text::draw`] (halo passes included) and composed on top of any transform the caller
    /// already set on the device context, which is restored afterwards. Non-finite angles
    /// are treated as `0.0`. Measurement and truncation always use the unrotated layout.
    pub fn rotation_deg(mut self, angle: f32) -> Self {
        self.rotation_deg = angle;
        self
    }

    pub fn leading(mut self) -> Self {
        self.h_align = DWRITE_TEXT_ALIGNMENT_LEADING;
        self
    }

    pub fn centered(mut self) -> Self {
        self.h_align = DWRITE_TEXT_ALIGNMENT_CENTER;
        self
    }

    pub fn trailing(mut self) -> Self {
        self.h_align = DWRITE_TEXT_ALIGNMENT_TRAILING;
        self
    }

    /// Sets horizontal alignment from a direct-write enum (interop friendly).
    pub fn align(mut self, alignment: DWRITE_TEXT_ALIGNMENT) -> Self {
        self.h_align = alignment;
        self
    }

    pub fn top(mut self) -> Self {
        self.v_align = DWRITE_PARAGRAPH_ALIGNMENT_NEAR;
        self
    }

    pub fn middle(mut self) -> Self {
        self.v_align = DWRITE_PARAGRAPH_ALIGNMENT_CENTER;
        self
    }

    pub fn bottom(mut self) -> Self {
        self.v_align = DWRITE_PARAGRAPH_ALIGNMENT_FAR;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Limits the layout to `lines` lines. Overflow is clipped and, when `truncate` is set,
    /// ends with a DirectWrite ellipsis.
    pub fn max_lines(mut self, lines: u32) -> Self {
        self.max_lines = Some(lines.max(1));
        self
    }

    /// Draws an ellipsis when content overflows the available width or `max_lines`.
    pub fn truncate(mut self, truncate: bool) -> Self {
        self.truncate = truncate;
        self
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    fn line_height(&self) -> f32 {
        self.size_dp * 1.34
    }

    fn limited_height(&self, max_height: f32) -> f32 {
        match self.max_lines {
            Some(lines) => max_height.min(self.line_height() * lines as f32),
            None => max_height,
        }
    }

    fn create_layout(
        &self,
        engine: &GlassEngine,
        max_width: f32,
        max_height: f32,
    ) -> Option<IDWriteTextLayout> {
        let fmt = engine
            .text_format(self.size_dp, self.weight.to_dwrite())
            .ok()?;
        let width = max_width.max(1.0);
        let height = self.limited_height(max_height.max(1.0));
        let utf16: Vec<u16> = self.content.encode_utf16().collect();
        let layout = unsafe {
            let _ = fmt.SetTextAlignment(self.h_align);
            let _ = fmt.SetParagraphAlignment(self.v_align);
            let _ = fmt.SetWordWrapping(if self.wrap {
                DWRITE_WORD_WRAPPING_WRAP
            } else {
                DWRITE_WORD_WRAPPING_NO_WRAP
            });
            engine
                .dwrite
                .CreateTextLayout(&utf16, &fmt, width, height)
                .ok()?
        };
        if self.truncate {
            unsafe {
                if let Ok(sign) = engine.dwrite.CreateEllipsisTrimmingSign(&fmt) {
                    let options = DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        delimiter: 0,
                        delimiterCount: 0,
                    };
                    let _ = layout.SetTrimming(&options, &sign);
                }
            }
        }
        Some(layout)
    }

    /// Measures the text at `max_width`; unlimited wrapping height unless `max_lines` is set.
    pub fn measure(&self, engine: &GlassEngine, max_width: f32) -> TextMetrics {
        let Some(layout) = self.create_layout(engine, max_width, 100_000.0) else {
            return TextMetrics {
                width: 0.0,
                height: 0.0,
                line_count: 0,
            };
        };
        let mut metrics = windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_METRICS::default();
        unsafe {
            if layout.GetMetrics(&mut metrics).is_err() {
                return TextMetrics {
                    width: 0.0,
                    height: 0.0,
                    line_count: 0,
                };
            }
        }
        TextMetrics {
            width: metrics.width,
            height: metrics.height,
            line_count: metrics.lineCount,
        }
    }

    /// Draws the text into `rect`. Requires the same active D2D layer as drawing primitives.
    ///
    /// With [`Text::halo`] set to a positive finite radius, the layout is first drawn at
    /// eight offsets around its origin in the halo colour, then once at `rect` in the text
    /// colour. With [`Text::rotation_deg`] set to a non-zero finite angle, all passes are
    /// rotated around `rect`'s center; the previous device transform is preserved (the
    /// rotation is composed in front of it) and restored when this call returns or unwinds.
    /// Empty text or a non-positive rect draws nothing.
    pub fn draw(&self, engine: &GlassEngine, rect: glass_core::Rect) {
        if self.content.is_empty() || rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        let Some(layout) = self.create_layout(engine, rect.w, rect.h) else {
            return;
        };
        let Ok(brush) = engine.brush(self.color) else {
            return;
        };
        let halo = self.halo.and_then(|(color, radius)| {
            if radius.is_finite() && radius > 0.0 {
                engine.brush(color).ok().map(|brush| (brush, radius))
            } else {
                None
            }
        });
        // Restores the caller's device transform on normal return and on unwind.
        let _transform = if self.rotation_deg.is_finite() && self.rotation_deg != 0.0 {
            let mut previous = Matrix3x2::default();
            unsafe { engine.d2d_dc.GetTransform(&mut previous) };
            let center = (rect.center_x(), rect.center_y());
            let rotation = rotation_matrix_about_center(self.rotation_deg, center);
            // Row-vector matrices: rotate about the rect center first, then apply the
            // caller's existing transform so a pre-set scale/translation is not lost.
            let combined = rotation * previous;
            unsafe { engine.d2d_dc.SetTransform(&combined) };
            Some(TextTransformGuard {
                dc: &engine.d2d_dc,
                previous,
            })
        } else {
            None
        };
        unsafe {
            if let Some((halo_brush, radius)) = halo.as_ref() {
                // Four cardinal + four diagonal offsets on a circle of `radius` dp.
                const DIAGONAL: f32 = std::f32::consts::FRAC_1_SQRT_2;
                let offsets = [
                    (-1.0, 0.0),
                    (1.0, 0.0),
                    (0.0, -1.0),
                    (0.0, 1.0),
                    (-DIAGONAL, -DIAGONAL),
                    (DIAGONAL, -DIAGONAL),
                    (-DIAGONAL, DIAGONAL),
                    (DIAGONAL, DIAGONAL),
                ];
                for (dx, dy) in offsets {
                    engine.d2d_dc.DrawTextLayout(
                        Vector2 {
                            X: rect.x + dx * *radius,
                            Y: rect.y + dy * *radius,
                        },
                        &layout,
                        halo_brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                    );
                }
            }
            engine.d2d_dc.DrawTextLayout(
                Vector2 {
                    X: rect.x,
                    Y: rect.y,
                },
                &layout,
                &brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
            );
        }
    }

    /// Measures at `width` and draws at `(x, y)`; returns the height consumed (auto height).
    pub fn draw_auto_height(&self, engine: &GlassEngine, x: f32, y: f32, width: f32) -> f32 {
        let m = self.measure(engine, width);
        let draw_h = match self.max_lines {
            Some(lines) => m.height.min(self.line_height() * lines as f32),
            None => m.height,
        };
        self.draw(engine, glass_core::Rect::new(x, y, width, draw_h.max(1.0)));
        draw_h
    }
}

/// Builds the Direct2D row-vector matrix that rotates `angle_deg` degrees **clockwise** on
/// screen (y points down) around `center`.
///
/// The matrix is built from `sin_cos` directly rather than through the numeric helper
/// `Matrix3x2::rotation_around` / `D2D1MakeRotateMatrix`, so the radian/degree conversion is
/// explicit and the mapping can be unit-tested without a GPU.
fn rotation_matrix_about_center(angle_deg: f32, center: (f32, f32)) -> Matrix3x2 {
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    let (cx, cy) = center;
    Matrix3x2 {
        M11: cos,
        M12: sin,
        M21: -sin,
        M22: cos,
        // Translate the center to the origin, rotate, translate back.
        M31: cx * (1.0 - cos) + cy * sin,
        M32: cy * (1.0 - cos) - cx * sin,
    }
}

/// Restores the device context transform after a rotated [`Text::draw`], including when a
/// drawing call unwinds.
struct TextTransformGuard<'a> {
    dc: &'a ID2D1DeviceContext,
    previous: Matrix3x2,
}

impl Drop for TextTransformGuard<'_> {
    fn drop(&mut self) {
        unsafe { self.dc.SetTransform(&self.previous) };
    }
}

/// Convenience free-function measurement using the same layout path as `Text`.
///
/// Legacy signature: `weight` is a DirectWrite weight. New backend-independent code can
/// use [`measure_text_weighted`] with a [`FontWeight`].
pub fn measure_text(
    engine: &GlassEngine,
    text: &str,
    max_width: f32,
    size_dp: f32,
    weight: DWRITE_FONT_WEIGHT,
    wrap: bool,
) -> TextMetrics {
    measure_text_weighted(
        engine,
        text,
        max_width,
        size_dp,
        FontWeight::from_dwrite(weight),
        wrap,
    )
}

/// Backend-independent variant of [`measure_text`] taking a [`FontWeight`].
pub fn measure_text_weighted(
    engine: &GlassEngine,
    text: &str,
    max_width: f32,
    size_dp: f32,
    weight: FontWeight,
    wrap: bool,
) -> TextMetrics {
    Text::new(text)
        .size(size_dp)
        .weight(weight)
        .wrap(wrap)
        .measure(engine, max_width)
}

/// Returns the longest prefix of `text` that fits `max_width` with an ellipsis appended.
/// Fast-paths when the full string fits; otherwise binary-searches by Unicode scalar value.
///
/// Legacy signature: `weight` is a DirectWrite weight. New backend-independent code can
/// use [`truncate_text_weighted`] with a [`FontWeight`].
pub fn truncate_text(
    engine: &GlassEngine,
    text: &str,
    max_width: f32,
    size_dp: f32,
    weight: DWRITE_FONT_WEIGHT,
) -> String {
    truncate_text_weighted(
        engine,
        text,
        max_width,
        size_dp,
        FontWeight::from_dwrite(weight),
    )
}

/// Backend-independent variant of [`truncate_text`] taking a [`FontWeight`].
pub fn truncate_text_weighted(
    engine: &GlassEngine,
    text: &str,
    max_width: f32,
    size_dp: f32,
    weight: FontWeight,
) -> String {
    let single_line = |candidate: &str| -> f32 {
        Text::new(candidate)
            .size(size_dp)
            .weight(weight)
            .truncate(false)
            .measure(engine, 100_000.0)
            .width
    };
    if single_line(text) <= max_width {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let mut candidate: String = chars[..mid].iter().collect();
        candidate.push('…');
        if single_line(&candidate) <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut out: String = chars[..lo].iter().collect();
    out.push('…');
    out
}

// Keep these imports referenced so the alignment vocabulary stays documented in one place.
const _: [DWRITE_TEXT_ALIGNMENT; 3] = [
    DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
];
const _: [DWRITE_PARAGRAPH_ALIGNMENT; 3] = [
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_FAR,
];

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::DirectWrite::{
        DWRITE_FONT_WEIGHT_BLACK, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_EXTRA_BOLD,
        DWRITE_FONT_WEIGHT_EXTRA_LIGHT, DWRITE_FONT_WEIGHT_LIGHT, DWRITE_FONT_WEIGHT_MEDIUM,
        DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_FONT_WEIGHT_THIN,
    };

    #[test]
    fn font_weight_default_is_regular_and_maps_to_directwrite() {
        assert_eq!(FontWeight::default(), FontWeight::Regular);
        assert_eq!(FontWeight::Regular.to_dwrite(), DWRITE_FONT_WEIGHT_NORMAL);
        assert_eq!(FontWeight::Medium.to_dwrite(), DWRITE_FONT_WEIGHT_MEDIUM);
        assert_eq!(
            FontWeight::SemiBold.to_dwrite(),
            DWRITE_FONT_WEIGHT_SEMI_BOLD
        );
        assert_eq!(FontWeight::Bold.to_dwrite(), DWRITE_FONT_WEIGHT_BOLD);
        assert_eq!(FontWeight::Thin.to_dwrite(), DWRITE_FONT_WEIGHT_THIN);
        assert_eq!(
            FontWeight::ExtraLight.to_dwrite(),
            DWRITE_FONT_WEIGHT_EXTRA_LIGHT
        );
        assert_eq!(FontWeight::Light.to_dwrite(), DWRITE_FONT_WEIGHT_LIGHT);
        assert_eq!(
            FontWeight::ExtraBold.to_dwrite(),
            DWRITE_FONT_WEIGHT_EXTRA_BOLD
        );
        assert_eq!(FontWeight::Black.to_dwrite(), DWRITE_FONT_WEIGHT_BLACK);
        assert_eq!(FontWeight::ExtraBlack.to_dwrite().0, 950);
    }

    #[test]
    fn font_weight_converts_from_legacy_directwrite_values() {
        for (dw, stable) in [
            (DWRITE_FONT_WEIGHT_THIN, FontWeight::Thin),
            (DWRITE_FONT_WEIGHT_EXTRA_LIGHT, FontWeight::ExtraLight),
            (DWRITE_FONT_WEIGHT_LIGHT, FontWeight::Light),
            (DWRITE_FONT_WEIGHT_NORMAL, FontWeight::Regular),
            (DWRITE_FONT_WEIGHT_MEDIUM, FontWeight::Medium),
            (DWRITE_FONT_WEIGHT_SEMI_BOLD, FontWeight::SemiBold),
            (DWRITE_FONT_WEIGHT_BOLD, FontWeight::Bold),
            (DWRITE_FONT_WEIGHT_EXTRA_BOLD, FontWeight::ExtraBold),
            (DWRITE_FONT_WEIGHT_BLACK, FontWeight::Black),
        ] {
            assert_eq!(FontWeight::from(dw), stable);
            assert_eq!(FontWeight::from_dwrite(dw), stable);
            assert_eq!(DWRITE_FONT_WEIGHT::from(stable), dw);
            // Every standard step round-trips numerically.
            assert_eq!(FontWeight::from_dwrite(stable.to_dwrite()), stable);
        }
        // In-between legacy values snap to the nearest documented step instead of failing.
        assert_eq!(
            FontWeight::from_dwrite(DWRITE_FONT_WEIGHT(550)),
            FontWeight::Medium
        );
        assert_eq!(
            FontWeight::from_dwrite(DWRITE_FONT_WEIGHT(650)),
            FontWeight::SemiBold
        );
        assert_eq!(
            FontWeight::from_dwrite(DWRITE_FONT_WEIGHT(1000)),
            FontWeight::ExtraBlack
        );
    }

    #[test]
    fn text_defaults_are_stable() {
        let text = Text::new("Hello");
        assert_eq!(text.text(), "Hello");
        assert_eq!(text.size_dp, glass_core::TypeScale::body_dp());
        assert_eq!(text.weight, FontWeight::Regular);
        assert_eq!(text.color, ColorF::WHITE);
        assert_eq!(text.h_align, DWRITE_TEXT_ALIGNMENT_LEADING);
        assert_eq!(text.v_align, DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        assert!(!text.wrap);
        assert!(!text.truncate);
        assert_eq!(text.max_lines, None);
        assert_eq!(text.halo, None);
        assert_eq!(text.rotation_deg, 0.0);
        assert!(matches!(Text::new("x"), t if t.text() == "x"));
    }

    #[test]
    fn text_weight_accepts_stable_enum_and_legacy_directwrite() {
        let stable = Text::new("a").weight(FontWeight::SemiBold);
        assert_eq!(stable.weight, FontWeight::SemiBold);
        assert_eq!(stable.weight.to_dwrite(), DWRITE_FONT_WEIGHT_SEMI_BOLD);

        let legacy = Text::new("a").weight(DWRITE_FONT_WEIGHT_BOLD);
        assert_eq!(legacy.weight, FontWeight::Bold);
        assert_eq!(legacy.weight.to_dwrite(), DWRITE_FONT_WEIGHT_BOLD);

        let direct = Text::new("a").weight_dw(DWRITE_FONT_WEIGHT_MEDIUM);
        assert_eq!(direct.weight, FontWeight::Medium);
        assert_eq!(direct.weight, FontWeight::from(DWRITE_FONT_WEIGHT_MEDIUM));
    }

    #[test]
    fn text_size_and_builder_flags_stay_bounded() {
        let text = Text::new("a").size(0.0);
        assert_eq!(text.size_dp, 1.0);
        let text = Text::new("a")
            .centered()
            .bottom()
            .wrap(true)
            .max_lines(0)
            .truncate(true);
        assert_eq!(text.h_align, DWRITE_TEXT_ALIGNMENT_CENTER);
        assert_eq!(text.v_align, DWRITE_PARAGRAPH_ALIGNMENT_FAR);
        assert!(text.wrap);
        assert_eq!(text.max_lines, Some(1));
        assert!(text.truncate);
    }

    #[test]
    fn text_halo_and_rotation_builders_store_options_without_touching_defaults() {
        let halo = ColorF::rgba(0.0, 0.0, 0.0, 0.65);
        let text = Text::new("Map")
            .size(13.0)
            .weight(FontWeight::SemiBold)
            .color(ColorF::WHITE)
            .centered()
            .halo(halo, 2.5)
            .rotation_deg(-30.0);
        assert_eq!(text.halo, Some((halo, 2.5)));
        assert_eq!(text.rotation_deg, -30.0);
        // The new builders compose with, and do not disturb, the existing typography.
        assert_eq!(text.text(), "Map");
        assert_eq!(text.size_dp, 13.0);
        assert_eq!(text.weight, FontWeight::SemiBold);
        assert_eq!(text.color, ColorF::WHITE);
        assert_eq!(text.h_align, DWRITE_TEXT_ALIGNMENT_CENTER);
        assert!(!text.wrap);
        assert!(!text.truncate);
        assert_eq!(text.max_lines, None);

        // Last call wins, and the builders can be chained in any order.
        let other = ColorF::rgba(1.0, 0.9, 0.4, 0.8);
        let retuned = text.clone().halo(other, 4.0).rotation_deg(45.0);
        assert_eq!(retuned.halo, Some((other, 4.0)));
        assert_eq!(retuned.rotation_deg, 45.0);
        // Cloning keeps the options independent.
        assert_eq!(text.halo, Some((halo, 2.5)));
        assert_eq!(text.rotation_deg, -30.0);

        // Rotation alone and halo alone are both valid; defaults stay untouched.
        let rotated = Text::new("x").rotation_deg(12.0);
        assert_eq!(rotated.halo, None);
        assert_eq!(rotated.rotation_deg, 12.0);
        let haloed = Text::new("x").halo(halo, 1.0);
        assert_eq!(haloed.halo, Some((halo, 1.0)));
        assert_eq!(haloed.rotation_deg, 0.0);
    }

    #[test]
    fn rotation_matrix_about_center_is_clockwise_and_keeps_the_center_fixed() {
        fn transform(m: Matrix3x2, x: f32, y: f32) -> (f32, f32) {
            (x * m.M11 + y * m.M21 + m.M31, x * m.M12 + y * m.M22 + m.M32)
        }
        let center = (50.0_f32, 20.0_f32);
        // 0 degrees is the identity transform.
        let identity = rotation_matrix_about_center(0.0, center);
        assert!((identity.M11 - 1.0).abs() < 1e-6);
        assert!(identity.M12.abs() < 1e-6);
        assert!(identity.M21.abs() < 1e-6);
        assert!((identity.M22 - 1.0).abs() < 1e-6);
        assert!(identity.M31.abs() < 1e-6);
        assert!(identity.M32.abs() < 1e-6);
        // 90 degrees clockwise (y down): the center stays put and a point to its right moves
        // ten units below it.
        let quarter = rotation_matrix_about_center(90.0, center);
        let (cx, cy) = transform(quarter, center.0, center.1);
        assert!((cx - center.0).abs() < 1e-4);
        assert!((cy - center.1).abs() < 1e-4);
        let (rx, ry) = transform(quarter, center.0 + 10.0, center.1);
        assert!((rx - center.0).abs() < 1e-4);
        assert!((ry - (center.1 + 10.0)).abs() < 1e-4);
        // -90 degrees rotates the other way (right of the center goes above it).
        let ccw = rotation_matrix_about_center(-90.0, center);
        let (ux, uy) = transform(ccw, center.0 + 10.0, center.1);
        assert!((ux - center.0).abs() < 1e-4);
        assert!((uy - (center.1 - 10.0)).abs() < 1e-4);
        // 180 degrees maps a point through the center.
        let half = rotation_matrix_about_center(180.0, center);
        let (hx, hy) = transform(half, center.0 + 7.0, center.1 - 3.0);
        assert!((hx - (center.0 - 7.0)).abs() < 1e-4);
        assert!((hy - (center.1 + 3.0)).abs() < 1e-4);
    }
}
