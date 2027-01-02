//! 16-byte aligned GPU constant buffer structs shared with HLSL shaders in `glass-win`.

use crate::tokens::{primary_light_direction, LiquidGlassTokens};

/// HLSL `cbuffer RectCB` (64 bytes, 16-byte aligned).
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, Default)]
pub struct RectCB {
    pub rect: [f32; 4],         // x, y, w, h (physical px)
    pub viewport: [f32; 4],     // vp_w, vp_h, dpi_scale, time_sec
    pub corner_radii: [f32; 4], // top_left, top_right, bottom_right, bottom_left (px)
    pub color: [f32; 4],        // rgba (straight)
}

/// HLSL `cbuffer GlassLensCB` (144 bytes, 16-byte aligned).
/// Maps 1:1 to `LENS_SHADER` / `DISPERSION_SHADER` + verbatim `AppleGlass-17` edge highlight & side darkening.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, Default)]
pub struct GlassLensCB {
    pub rect: [f32; 4],         // x, y, w, h (px)
    pub tex_info: [f32; 4],     // tex_w, tex_h, inv_tex_w, inv_tex_h
    pub corner_radii: [f32; 4], // tl, tr, br, bl (px)
    pub params: [f32; 4],       // refraction_height, refraction_amount (negative!), depth_effect, chromatic_aberration
    pub tint: [f32; 4],         // rgba (straight), drawn over refracted backdrop
    pub apple_edge0: [f32; 4],  // density, edge_alpha, key_threshold, is_dark
    pub apple_edge1: [f32; 4],  // highlight_scale, ring_scale, edge_bias (-0.3 * scale), clear_fraction
    pub apple_edge2: [f32; 4],  // rim_scale, highlight_angle, enabled, use_smooth_optics
    pub opacity: [f32; 4],      // overall_opacity (0..1), pad, pad, pad
}

/// HLSL `cbuffer BloomStrokeCB` (96 bytes, 16-byte aligned).
/// Maps 1:1 to `BLOOM_STROKE_SHADER` uniforms in `LiquidTabShaders.kt`.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, Default)]
pub struct BloomStrokeCB {
    pub rect: [f32; 4],          // x, y, w, h (px)
    pub corner_radii: [f32; 4],  // tl, tr, br, bl (px)
    pub stroke_params: [f32; 4], // stroke_width_px, highlight_alpha, stroke_base_alpha, corner_smoothing
    pub light_dir1: [f32; 4],    // dx, dy, dz, intensity1
    pub light_dir2: [f32; 4],    // dx, dy, dz, intensity2
    pub viewport: [f32; 4],      // vp_w, vp_h, is_dark, pad
}

impl BloomStrokeCB {
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        rect: [f32; 4],
        corner_radii: [f32; 4],
        stroke_width_px: f32,
        highlight_alpha: f32,
        is_dark: bool,
        dark_strength: f32,
        rotation_deg: f32,
        gravity: (f32, f32),
        viewport: (f32, f32),
        corner_smoothing: f32,
    ) -> Self {
        let eff_alpha = if is_dark {
            (highlight_alpha * dark_strength.clamp(0.0, 1.7)).clamp(0.0, 1.0)
        } else {
            highlight_alpha.clamp(0.0, 1.0)
        };
        let (dx1, dy1) = primary_light_direction(gravity.0, gravity.1, rotation_deg);
        let dz1 = -0.05_f32;
        let len1 = (dx1 * dx1 + dy1 * dy1 + dz1 * dz1).sqrt().max(1e-5);
        let (dx2, dy2, dz2) = (0.0_f32, 0.1_f32, -0.5_f32);
        let len2 = (dx2 * dx2 + dy2 * dy2 + dz2 * dz2).sqrt().max(1e-5);

        Self {
            rect,
            corner_radii,
            stroke_params: [
                stroke_width_px.max(1.0),
                eff_alpha,
                LiquidGlassTokens::STROKE_BASE_ALPHA,
                // 0.0 for square shapes (perfect circle stroke), G2 squircle otherwise.
                corner_smoothing,
            ],
            light_dir1: [dx1 / len1, dy1 / len1, dz1 / len1, 1.0],
            light_dir2: [dx2 / len2, dy2 / len2, dz2 / len2, 0.4],
            viewport: [viewport.0, viewport.1, if is_dark { 1.0 } else { 0.0 }, 0.0],
        }
    }
}

/// HLSL `cbuffer AutoContrastCB` (64 bytes, 16-byte aligned).
/// Maps 1:1 to `AUTO_CONTRAST_SHADER` uniforms in `LiquidTabShaders.kt`.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, Default)]
pub struct AutoContrastCB {
    pub sample_rect: [f32; 4], // origin_x, origin_y, width, height (px)
    pub tex_info: [f32; 4],    // tex_w, tex_h, max_x, max_y (px)
    pub glass_tint: [f32; 4],  // rgba (straight)
    pub flags: [f32; 4],       // contrast_alpha, is_dark_mode, per_pixel, dpi_scale
}

/// HLSL `cbuffer BlurCB` (32 bytes, 16-byte aligned).
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, Default)]
pub struct BlurCB {
    pub dir_and_tex: [f32; 4], // dir_x, dir_y, inv_w, inv_h
    pub params: [f32; 4],      // sigma_px, radius_taps, saturation, max_coord_scale
}

/// HLSL `cbuffer ShadowCB` (64 bytes, 16-byte aligned).
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, Default)]
pub struct ShadowCB {
    pub rect: [f32; 4],         // x, y, w, h (px)
    pub corner_radii: [f32; 4], // tl, tr, br, bl (px)
    pub shadow: [f32; 4],       // blur_radius_px, offset_x, offset_y, alpha
    pub viewport: [f32; 4],     // vp_w, vp_h, corner_smoothing, pad
}

/// HLSL `cbuffer GlassUnionCB` (288 bytes, 16-byte aligned).
/// Fuses up to 4 rounded-rect / capsule glass surfaces via polynomial smooth-min (`smin`),
/// powering SwiftUI 27's `GlassEffectContainer(spacing:)` with verbatim `AppleGlass-17` edges.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, Default)]
pub struct GlassUnionCB {
    pub rects: [[f32; 4]; 4],    // x, y, w, h (px) for up to 4 sibling shapes
    pub radii: [f32; 4],         // corner radius (px) for each shape
    pub meta: [f32; 4],          // count, smooth_k_px, refraction_height_px, refraction_amount_px (neg)
    pub tex_info: [f32; 4],      // tex_w, tex_h, inv_w, inv_h
    pub tint: [f32; 4],          // rgba (straight)
    pub stroke_params: [f32; 4], // stroke_width_px, highlight_alpha, is_dark, shadow_alpha
    pub shadow_params: [f32; 4], // shadow_blur_px, shadow_offset_y_px, corner_smoothing, pad
    pub apple_edge0: [f32; 4],   // density, edge_alpha, key_threshold, is_dark
    pub apple_edge1: [f32; 4],   // highlight_scale, ring_scale, edge_bias (-0.3 * scale), clear_fraction
    pub apple_edge2: [f32; 4],   // rim_scale, highlight_angle, enabled, use_smooth_optics
    pub opacity: [f32; 4],       // overall_opacity (0..1), pad, pad, pad
}

/// HLSL `cbuffer TopPyramidCB` (32 bytes, 16-byte aligned).
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, Default)]
pub struct TopPyramidCB {
    pub params: [f32; 4], // veil_height_px, region_top_px, tex_h, scroll_strength
    pub flags: [f32; 4],  // tint_r, tint_g, tint_b, tint_a
}
