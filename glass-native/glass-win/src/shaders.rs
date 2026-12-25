//! HLSL shaders for the native Windows D3D11 Liquid Glass engine.
//!
//! Direct 1:1 port of the merged Liquid Glass AGSL/SkSL shaders (`LiquidTabShaders.kt`)
//! plus the 5-level top progressive Gaussian blur pyramid (`LiquidTopBlur.android.kt`)
//! and analytical G2 squircle ambient shadow.
//!
//! Note: D3D11 texture UV space matches AGSL/SkSL (top-left origin, Y downward).

/// Fullscreen triangle vertex shader using `SV_VertexID` (no vertex buffer required).
pub const FULLSCREEN_VS: &str = r#"
struct VSOut {
    float4 pos : SV_Position;
    float2 uv  : TEXCOORD0;
};

VSOut main(uint id : SV_VertexID) {
    VSOut o;
    float2 uv = float2((id << 1) & 2, id & 2);
    o.uv = uv;
    o.pos = float4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    return o;
}
"#;

/// Shared SDF helpers matching `LiquidTabShaders.kt` with optional inward G2 smoothing.
const SDF_HELPERS: &str = r#"
float radiusAt(float2 centered, float4 radii) {
    if (centered.x >= 0.0) {
        return (centered.y <= 0.0) ? radii.y : radii.z;
    } else {
        return (centered.y <= 0.0) ? radii.x : radii.w;
    }
}

float sdRoundedRect(float2 coord, float2 halfSize, float radius) {
    float2 cornerCoord = abs(coord) - (halfSize - float2(radius, radius));
    float outside = length(max(cornerCoord, float2(0.0, 0.0))) - radius;
    float inside = min(max(cornerCoord.x, cornerCoord.y), 0.0);
    return outside + inside;
}

// Smooth G2 continuous rounded-rect SDF:
// - Pure circular arc (p = 2.0) for ALL capsules & circles (radius near minHalf) — NO squarish "方圆" capsules!
// - Subtle smooth continuous rounding (p = 2.25) only on rectangular panels/menus/dialogs.
float sdLiquidSquircle(float2 coord, float2 halfSize, float radius, float smoothing) {
    float minHalf = max(min(halfSize.x, halfSize.y), 0.001);
    float capsuleMix = smoothstep(0.70, 0.95, radius / minHalf);
    if (abs(smoothing) < 0.01 || radius <= 0.5 || capsuleMix >= 0.999) {
        return sdRoundedRect(coord, halfSize, radius);
    }
    float pRect = (smoothing < 0.0) ? (2.0 + 0.25 * (-smoothing)) : (2.0 + 0.38 * smoothing);
    float p = lerp(pRect, 2.0, capsuleMix);
    float2 q = abs(coord) - (halfSize - float2(radius, radius));
    float2 c = max(q, float2(0.0, 0.0));
    float normP = pow(pow(c.x, p) + pow(c.y, p), 1.0 / p);
    float inside = min(max(q.x, q.y), 0.0);
    return normP + inside - radius;
}

float2 gradSdRoundedRect(float2 coord, float2 halfSize, float radius) {
    float2 cornerCoord = abs(coord) - (halfSize - float2(radius, radius));
    if (cornerCoord.x >= 0.0 || cornerCoord.y >= 0.0) {
        float2 clamped = max(cornerCoord, float2(0.0, 0.0));
        float len = length(clamped);
        return (len > 0.0001) ? sign(coord) * (clamped / len) : float2(0.0, 0.0);
    }
    float gradX = step(cornerCoord.y, cornerCoord.x);
    return sign(coord) * float2(gradX, 1.0 - gradX);
}

float circleMap(float x) {
    float clamped = clamp(x, 0.0, 1.0);
    return 1.0 - sqrt(max(1.0 - clamped * clamped, 0.0));
}

float3 unpremul(float4 c) {
    return (c.a > 0.0001) ? (c.rgb / c.a) : float3(0.0, 0.0, 0.0);
}
"#;

/// Pass 1: Vibrancy saturation boost (1.5x) + optional horizontal/vertical separable Gaussian blur.
pub const BLUR_VIBRANCY_PS: &str = r#"
Texture2D srcTex : register(t0);
SamplerState linSamp : register(s0);

cbuffer BlurCB : register(b0) {
    float4 dirAndTex; // dir_x, dir_y, inv_w, inv_h
    float4 params;    // sigma_px, radius_taps, saturation, max_coord_scale
};

float4 boostSaturation(float4 c, float sat) {
    if (abs(sat - 1.0) < 0.001) return c;
    float a = c.a;
    float3 rgb = (a > 0.0001) ? (c.rgb / a) : float3(0.0, 0.0, 0.0);
    float luma = dot(rgb, float3(0.2126, 0.7152, 0.0722));
    rgb = clamp(lerp(float3(luma, luma, luma), rgb, sat), 0.0, 1.0);
    return float4(rgb * a, a);
}

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {
    float sigma = max(params.x, 0.0);
    float sat = params.z;
    if (sigma < 0.15) {
        return boostSaturation(srcTex.SampleLevel(linSamp, uv, 0), sat);
    }

    int taps = (int)clamp(params.y, 1.0, 24.0);
    float2 stepUv = dirAndTex.xy * dirAndTex.zw;
    float invTwoSigmaSq = 0.5 / max(sigma * sigma, 0.01);

    float4 sum = srcTex.SampleLevel(linSamp, uv, 0);
    float wSum = 1.0;

    [loop]
    for (int i = 1; i <= 24; i++) {
        if (i > taps) break;
        float fi = (float)i;
        float w = exp(-fi * fi * invTwoSigmaSq);
        float2 off = stepUv * fi;
        sum += srcTex.SampleLevel(linSamp, clamp(uv + off, 0.0005, 0.9995), 0) * w;
        sum += srcTex.SampleLevel(linSamp, clamp(uv - off, 0.0005, 0.9995), 0) * w;
        wSum += 2.0 * w;
    }

    float4 blurred = sum / wSum;
    return boostSaturation(blurred, sat);
}
"#;

/// Pass 2: Simple linear copy / downsample (with optional saturation boost).
pub const COPY_BLIT_PS: &str = r#"
Texture2D srcTex : register(t0);
SamplerState linSamp : register(s0);

cbuffer BlurCB : register(b0) {
    float4 dirAndTex;
    float4 params; // _, _, saturation, opacity
};

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {
    float4 c = srcTex.SampleLevel(linSamp, uv, 0);
    float sat = params.z;
    if (abs(sat - 1.0) >= 0.001) {
        float a = c.a;
        float3 rgb = (a > 0.0001) ? (c.rgb / a) : float3(0.0, 0.0, 0.0);
        float luma = dot(rgb, float3(0.2126, 0.7152, 0.0722));
        rgb = clamp(lerp(float3(luma, luma, luma), rgb, sat), 0.0, 1.0);
        c = float4(rgb * a, a);
    }
    return c * params.w;
}
"#;

/// Pass 3: Liquid Glass SDF magnifying rim lens + optional 7-band chromatic dispersion + clean tint.
/// Direct port of `LENS_SHADER` and `DISPERSION_SHADER` in `LiquidTabShaders.kt`.
pub fn liquid_lens_ps() -> String {
    format!(
        r#"
Texture2D backdropTex : register(t0);
SamplerState linSamp : register(s0);

cbuffer GlassLensCB : register(b0) {{
    float4 rect;        // x, y, w, h (px)
    float4 texInfo;     // tex_w, tex_h, inv_tex_w, inv_tex_h
    float4 cornerRadii; // tl, tr, br, bl (px)
    float4 params;      // refraction_height, refraction_amount (neg), depth_effect, chromatic_aberration
    float4 tint;        // rgba (straight)
}};
{SDF_HELPERS}
float4 evalTex(float2 px) {{
    float2 uv = clamp(px * texInfo.zw, float2(0.0005, 0.0005), float2(0.9995, 0.9995));
    return backdropTex.SampleLevel(linSamp, uv, 0);
}}

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {{
    float2 px = pos.xy;
    float2 halfSize = max(rect.zw * 0.5, float2(0.5, 0.5));
    float2 centeredCoord = (px - rect.xy) - halfSize;
    float radius = min(radiusAt(centeredCoord, cornerRadii), min(halfSize.x, halfSize.y));

    float sd = sdLiquidSquircle(centeredCoord, halfSize, radius, -1.0);
    // Crisp 1px antialiased silhouette mask.
    float mask = clamp(0.5 - sd, 0.0, 1.0);
    if (mask <= 0.001) discard;

    float refractionHeight = params.x;
    float refractionAmount = params.y;
    float depthEffect = params.z;
    float chromatic = params.w;

    float4 color;
    if (refractionHeight <= 0.01 || abs(refractionAmount) <= 0.01 || -sd >= refractionHeight) {{
        color = evalTex(px);
    }} else {{
        float sdClamped = min(sd, 0.0);
        float d = circleMap(1.0 - (-sdClamped) / max(refractionHeight, 0.001)) * refractionAmount;
        float gradRadius = min(radius * 1.5, min(halfSize.x, halfSize.y));
        float2 baseGrad = gradSdRoundedRect(centeredCoord, halfSize, gradRadius);
        float cLen = length(centeredCoord);
        float2 centerDir = (cLen > 0.001) ? (centeredCoord / cLen) : float2(0.0, 0.0);
        float2 combinedGrad = baseGrad + depthEffect * centerDir;
        float gLen = length(combinedGrad);
        float2 grad = (gLen > 0.001) ? (combinedGrad / gLen) : float2(0.0, 0.0);
        float2 refractedCoord = px + d * grad;

        if (chromatic <= 0.001) {{
            color = evalTex(refractedCoord);
        }} else {{
            float dispIntensity = chromatic *
                ((centeredCoord.x * centeredCoord.y) / max(halfSize.x * halfSize.y, 1.0));
            float2 dispCoord = d * grad * dispIntensity;
            float4 acc = float4(0.0, 0.0, 0.0, 0.0);

            float4 red = evalTex(refractedCoord + dispCoord);
            acc.r += red.r / 3.5; acc.a += red.a / 7.0;

            float4 orange = evalTex(refractedCoord + dispCoord * (2.0 / 3.0));
            acc.r += orange.r / 3.5; acc.g += orange.g / 7.0; acc.a += orange.a / 7.0;

            float4 yellow = evalTex(refractedCoord + dispCoord * (1.0 / 3.0));
            acc.r += yellow.r / 3.5; acc.g += yellow.g / 3.5; acc.a += yellow.a / 7.0;

            float4 green = evalTex(refractedCoord);
            acc.g += green.g / 3.5; acc.a += green.a / 7.0;

            float4 cyan = evalTex(refractedCoord - dispCoord * (1.0 / 3.0));
            acc.g += cyan.g / 3.5; acc.b += cyan.b / 3.0; acc.a += cyan.a / 7.0;

            float4 blue = evalTex(refractedCoord - dispCoord * (2.0 / 3.0));
            acc.b += blue.b / 3.0; acc.a += blue.a / 7.0;

            float4 purple = evalTex(refractedCoord - dispCoord);
            acc.r += purple.r / 7.0; acc.b += purple.b / 3.0; acc.a += purple.a / 7.0;

            // Subtle iridescent Fresnel edge glint when dispersion lens is active.
            float rim = smoothstep(refractionHeight, 0.0, -sdClamped);
            float3 caustic = lerp(float3(0.24, 0.90, 1.0), float3(1.0, 0.36, 0.78),
                0.5 + 0.5 * clamp(dispIntensity * 2.8, -1.0, 1.0));
            acc.rgb += caustic * (rim * rim * 0.11 * chromatic);
            color = acc;
        }}
    }}

    // Clean single-layer translucent SrcOver tint composite.
    float3 dstRgb = unpremul(color);
    float ta = clamp(tint.a, 0.0, 1.0);
    float3 outRgb = lerp(dstRgb, tint.rgb, ta);
    float outA = max(color.a, ta);
    return float4(outRgb * outA * mask, outA * mask);
}}
"#
    )
}

/// Pass 4: Pure vertical TOP & BOTTOM specular bloom stroke (`BlendMode.Plus`) along exact G2 squircle silhouette.
/// Uses the true analytical SDF normal `gradSdRoundedRect` so left/right vertical sides receive ZERO side glow.
pub fn bloom_stroke_ps() -> String {
    format!(
        r#"
cbuffer BloomStrokeCB : register(b0) {{
    float4 rect;         // x, y, w, h (px)
    float4 cornerRadii;  // tl, tr, br, bl (px)
    float4 strokeParams; // stroke_width_px, highlight_alpha, stroke_base_alpha, corner_smoothing
    float4 lightDir1;    // dx, dy, dz, intensity1
    float4 lightDir2;    // dx, dy, dz, intensity2
    float4 viewport;     // vp_w, vp_h, is_dark, pad
}};
{SDF_HELPERS}
float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {{
    float2 px = pos.xy;
    float2 halfSize = max(rect.zw * 0.5, float2(0.5, 0.5));
    float2 delta = (px - rect.xy) - halfSize;
    float radius = min(radiusAt(delta, cornerRadii), min(halfSize.x, halfSize.y));
    float sd = sdLiquidSquircle(delta, halfSize, radius, strokeParams.w);

    float halfStroke = max(strokeParams.x, 1.0) * 0.5;
    float dist = abs(sd + halfStroke * 0.55);
    float strokeMask = clamp(1.0 - max(dist - halfStroke * 0.5, 0.0) / 1.0, 0.0, 1.0);
    if (strokeMask <= 0.002) discard;

    // True outward SDF normal: strictly (0, -1) on top edge, (0, +1) on bottom edge, (±1, 0) on sides.
    float2 n = gradSdRoundedRect(delta, halfSize, radius);
    // Pure vertical top/bottom highlight only — ZERO horizontal left/right glow!
    float topSpec = pow(max(-n.y, 0.0), 2.2) * lightDir1.w;
    float botSpec = pow(max(n.y, 0.0), 2.4) * 0.62;
    float spec = topSpec + botSpec;
    if (spec <= 0.004) discard;

    float isDark = viewport.z;
    float rimScale = lerp(0.88, 0.62, isDark);
    float a = clamp(strokeParams.y, 0.0, 1.0) * strokeMask;
    float3 rgb = clamp(float3(spec, spec, spec) * rimScale, 0.0, 1.0);
    return float4(rgb * a, a);
}}
"#
    )
}

/// Pass 5: Analytical soft ambient floating shadow (replaces expensive multi-pass blur shadow).
pub fn shadow_sdf_ps() -> String {
    format!(
        r#"
cbuffer ShadowCB : register(b0) {{
    float4 rect;        // x, y, w, h (px)
    float4 cornerRadii; // tl, tr, br, bl (px)
    float4 shadow;      // blur_radius_px, offset_x, offset_y, alpha
    float4 viewport;    // vp_w, vp_h, corner_smoothing, pad
}};
{SDF_HELPERS}
float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {{
    float2 px = pos.xy - shadow.yz;
    float2 halfSize = max(rect.zw * 0.5, float2(0.5, 0.5));
    float2 delta = (px - rect.xy) - halfSize;
    float radius = min(radiusAt(delta, cornerRadii), min(halfSize.x, halfSize.y));
    float sd = sdLiquidSquircle(delta, halfSize, radius, viewport.z);

    float blur = max(shadow.x, 1.0);
    if (sd > blur * 2.4) discard;
    // Smooth Gaussian-approximated falloff outside the glass silhouette.
    float t = clamp(sd / blur, -1.0, 3.0);
    float falloff = exp(-max(t + 0.15, 0.0) * max(t + 0.15, 0.0) * 1.15);
    if (sd < 0.0) {{
        falloff = lerp(falloff, 1.0, clamp(-sd / (blur * 0.5), 0.0, 1.0));
    }}
    float a = clamp(falloff * shadow.w, 0.0, 1.0);
    return float4(0.0, 0.0, 0.0, a);
}}
"#
    )
}

/// Pass 6: Per-element 9-tap disc GPU auto-contrast ink shader masked by glyph alpha.
/// Direct port of `AUTO_CONTRAST_SHADER` in `LiquidTabShaders.kt`, fused with `DstIn` mask pass!
pub const AUTO_CONTRAST_PS: &str = r#"
Texture2D backdropTex : register(t0);
Texture2D glyphMaskTex : register(t1);
SamplerState linSamp : register(s0);

cbuffer AutoContrastCB : register(b0) {
    float4 sampleRect; // origin_x, origin_y, width, height (px)
    float4 texInfo;    // tex_w, tex_h, max_x, max_y (px)
    float4 glassTint;  // rgba (straight)
    float4 flags;      // contrast_alpha, is_dark_mode, per_pixel, dpi_scale
};

float3 sampleRgb(float2 px) {
    float2 clamped = clamp(px, float2(0.5, 0.5), texInfo.zw);
    float2 uv = clamped / texInfo.xy;
    float4 s = backdropTex.SampleLevel(linSamp, uv, 0);
    return (s.a > 0.001) ? (s.rgb / s.a) : float3(0.5, 0.5, 0.5);
}

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {
    float4 maskSample = glyphMaskTex.SampleLevel(linSamp, uv, 0);
    if (maskSample.a <= 0.004) discard;

    float2 center = lerp(sampleRect.xy + sampleRect.zw * 0.5, pos.xy, flags.z);
    float scale = lerp(1.0, 0.16, flags.z);
    float2 rx = float2(max(sampleRect.z * 0.34, 10.0 * flags.w) * scale, 0.0);
    float2 ry = float2(0.0, max(sampleRect.w * 0.34, 10.0 * flags.w) * scale);
    float2 d1 = float2(rx.x * 0.7071, ry.y * 0.7071);
    float2 d2 = float2(-rx.x * 0.7071, ry.y * 0.7071);

    float3 sum = sampleRgb(center) * 2.0;
    sum += sampleRgb(center + rx);
    sum += sampleRgb(center - rx);
    sum += sampleRgb(center + ry);
    sum += sampleRgb(center - ry);
    sum += sampleRgb(center + d1);
    sum += sampleRgb(center - d1);
    sum += sampleRgb(center + d2);
    sum += sampleRgb(center - d2);
    float3 bg = sum * 0.1;

    float3 effective = lerp(bg, glassTint.rgb, clamp(glassTint.a, 0.0, 1.0));
    // True WCAG linear-light relative luminance.
    float3 lin = pow(max(effective, float3(0.0, 0.0, 0.0)), float3(2.2, 2.2, 2.2));
    float lum = dot(lin, float3(0.2126, 0.7152, 0.0722));
    float isDark = flags.y;
    float lowEdge = lerp(0.16, 0.22, isDark);
    float highEdge = lerp(0.19, 0.26, isDark);
    float isLightBg = smoothstep(lowEdge, highEdge, lum);
    float3 ink = lerp(float3(0.99, 0.99, 0.99), float3(0.05, 0.05, 0.05), isLightBg);
    float a = clamp(flags.x, 0.0, 1.0) * maskSample.a;
    return float4(ink * a, a);
}
"#;

/// Pass 8: SwiftUI 27 `GlassEffectContainer(spacing:)` — polynomial smooth-min (`smin`) liquid glass fusion!
/// Fuses up to 4 rounded rects/capsules into ONE continuous optical surface with unified SDF refraction
/// and clean translucent tint.
pub fn glass_union_ps() -> String {
    format!(
        r#"
Texture2D backdropTex : register(t0);
SamplerState linSamp : register(s0);

cbuffer GlassUnionCB : register(b0) {{
    float4 rects[4];
    float4 radii;
    float4 meta;         // count, smooth_k_px, refraction_height_px, refraction_amount_px (neg)
    float4 texInfo;      // tex_w, tex_h, inv_w, inv_h
    float4 tint;         // rgba (straight)
    float4 strokeParams; // stroke_width_px, highlight_alpha, is_dark, shadow_alpha
    float4 shadowParams; // shadow_blur_px, shadow_offset_y_px, corner_smoothing, pad
}};
{SDF_HELPERS}
float smin(float a, float b, float k) {{
    if (k <= 0.01) return min(a, b);
    float h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}}

float unionSdf(float2 px) {{
    int count = (int)clamp(meta.x, 1.0, 4.0);
    float k = meta.y;
    float smoothing = shadowParams.z;
    float d = 1e6;
    [unroll]
    for (int i = 0; i < 4; i++) {{
        if (i < count) {{
            float4 rc = rects[i];
            float2 hs = max(rc.zw * 0.5, float2(0.5, 0.5));
            float2 c = (px - rc.xy) - hs;
            float rad = min(radii[i], min(hs.x, hs.y));
            float di = sdLiquidSquircle(c, hs, rad, smoothing);
            d = (i == 0) ? di : smin(d, di, k);
        }}
    }}
    return d;
}}

float4 evalTex(float2 px) {{
    float2 uv = clamp(px * texInfo.zw, float2(0.0005, 0.0005), float2(0.9995, 0.9995));
    return backdropTex.SampleLevel(linSamp, uv, 0);
}}

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {{
    float2 px = pos.xy;
    float sd = unionSdf(px);
    float mask = clamp(0.5 - sd, 0.0, 1.0);
    if (mask <= 0.001) discard;

    float refH = meta.z;
    float refA = meta.w;
    float4 color;
    if (refH <= 0.01 || abs(refA) <= 0.01 || -sd >= refH) {{
        color = evalTex(px);
    }} else {{
        float e = 1.0;
        float gx = unionSdf(px + float2(e, 0.0)) - unionSdf(px - float2(e, 0.0));
        float gy = unionSdf(px + float2(0.0, e)) - unionSdf(px - float2(0.0, e));
        float2 grad = float2(gx, gy);
        float gl = length(grad);
        grad = (gl > 0.0001) ? (grad / gl) : float2(0.0, 0.0);
        float sdClamped = min(sd, 0.0);
        float d = circleMap(1.0 - (-sdClamped) / max(refH, 0.001)) * refA;
        color = evalTex(px + d * grad);
    }}

    float3 dstRgb = unpremul(color);
    float ta = clamp(tint.a, 0.0, 1.0);
    float3 outRgb = lerp(dstRgb, tint.rgb, ta);
    float outA = max(color.a, ta);
    return float4(outRgb * outA * mask, outA * mask);
}}
"#
    )
}

/// Pass 9: Pure vertical TOP & BOTTOM specular highlight along the fused `smin` metaball glass silhouette!
pub fn bloom_union_ps() -> String {
    format!(
        r#"
cbuffer GlassUnionCB : register(b0) {{
    float4 rects[4];
    float4 radii;
    float4 meta;
    float4 texInfo;
    float4 tint;
    float4 strokeParams; // stroke_width_px, highlight_alpha, is_dark, shadow_alpha
    float4 shadowParams; // shadow_blur_px, shadow_offset_y_px, corner_smoothing, pad
}};
{SDF_HELPERS}
float smin(float a, float b, float k) {{
    if (k <= 0.01) return min(a, b);
    float h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}}

float unionSdf(float2 px) {{
    int count = (int)clamp(meta.x, 1.0, 4.0);
    float k = meta.y;
    float smoothing = shadowParams.z;
    float d = 1e6;
    [unroll]
    for (int i = 0; i < 4; i++) {{
        if (i < count) {{
            float4 rc = rects[i];
            float2 hs = max(rc.zw * 0.5, float2(0.5, 0.5));
            float2 c = (px - rc.xy) - hs;
            float rad = min(radii[i], min(hs.x, hs.y));
            float di = sdLiquidSquircle(c, hs, rad, smoothing);
            d = (i == 0) ? di : smin(d, di, k);
        }}
    }}
    return d;
}}

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {{
    float2 px = pos.xy;
    float sd = unionSdf(px);
    float halfStroke = max(strokeParams.x, 1.0) * 0.5;
    float dist = abs(sd + halfStroke * 0.55);
    float strokeMask = clamp(1.0 - max(dist - halfStroke * 0.5, 0.0) / 1.0, 0.0, 1.0);
    if (strokeMask <= 0.002) discard;

    float e = 1.2;
    float gx = unionSdf(px + float2(e, 0.0)) - unionSdf(px - float2(e, 0.0));
    float gy = unionSdf(px + float2(0.0, e)) - unionSdf(px - float2(0.0, e));
    float2 n = float2(gx, gy);
    float gl = length(n);
    n = (gl > 0.0001) ? (n / gl) : float2(0.0, -1.0);

    // Pure vertical top/bottom highlight only — flows seamlessly across fused liquid glass necks!
    float topSpec = pow(max(-n.y, 0.0), 2.2);
    float botSpec = pow(max(n.y, 0.0), 2.4) * 0.62;
    float spec = topSpec + botSpec;
    if (spec <= 0.004) discard;

    float isDark = strokeParams.z;
    float rimScale = lerp(0.88, 0.62, isDark);
    float a = clamp(strokeParams.y, 0.0, 1.0) * strokeMask;
    float3 rgb = clamp(float3(spec, spec, spec) * rimScale, 0.0, 1.0);
    return float4(rgb * a, a);
}}
"#
    )
}

/// Pass 10: Analytical ambient drop shadow for a fused `smin` metaball glass container.
pub fn shadow_union_ps() -> String {
    format!(
        r#"
cbuffer GlassUnionCB : register(b0) {{
    float4 rects[4];
    float4 radii;
    float4 meta;
    float4 texInfo;
    float4 tint;
    float4 strokeParams; // stroke_width_px, highlight_alpha, is_dark, shadow_alpha
    float4 shadowParams; // shadow_blur_px, shadow_offset_y_px, corner_smoothing, pad
}};
{SDF_HELPERS}
float smin(float a, float b, float k) {{
    if (k <= 0.01) return min(a, b);
    float h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}}

float unionSdf(float2 px) {{
    int count = (int)clamp(meta.x, 1.0, 4.0);
    float k = meta.y;
    float smoothing = shadowParams.z;
    float d = 1e6;
    [unroll]
    for (int i = 0; i < 4; i++) {{
        if (i < count) {{
            float4 rc = rects[i];
            float2 hs = max(rc.zw * 0.5, float2(0.5, 0.5));
            float2 c = (px - rc.xy) - hs;
            float rad = min(radii[i], min(hs.x, hs.y));
            float di = sdLiquidSquircle(c, hs, rad, smoothing);
            d = (i == 0) ? di : smin(d, di, k);
        }}
    }}
    return d;
}}

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {{
    float2 px = pos.xy - float2(0.0, shadowParams.y);
    float sd = unionSdf(px);
    float blur = max(shadowParams.x, 1.0);
    if (sd > blur * 2.4) discard;
    float t = clamp(sd / blur, -1.0, 3.0);
    float falloff = exp(-max(t + 0.15, 0.0) * max(t + 0.15, 0.0) * 1.15);
    if (sd < 0.0) {{
        falloff = lerp(falloff, 1.0, clamp(-sd / (blur * 0.5), 0.0, 1.0));
    }}
    float a = clamp(falloff * strokeParams.w, 0.0, 1.0);
    return float4(0.0, 0.0, 0.0, a);
}}
"#
    )
}

/// Pass 7: 5-level top progressive Gaussian blur pyramid (`[32, 18, 8, 2, 0] dp`).
/// Closes the Skiko gap identified in `LiquidTopBlur.skiko.kt`!
/// Pass 7: macOS 27 / SwiftUI 27 `.scrollEdgeEffectStyle(.soft)` top blur bar.
/// Renders a silky, uniform frosted header material across the top chrome band (0..72% height)
/// that smoothly feathers out beneath the toolbar (72..100%) with zero stepped banding.
pub const TOP_BLUR_PYRAMID_PS: &str = r#"
Texture2D level0 : register(t0); // 32 dp wide ambient frost
Texture2D level1 : register(t1); // 18 dp core SwiftUI 27 header frost
Texture2D level2 : register(t2); // 8 dp crisp edge detail
Texture2D level3 : register(t3); // 2 dp (unused in uniform bar)
Texture2D level4 : register(t4); // 0 dp (unused in uniform bar)
SamplerState linSamp : register(s0);

cbuffer TopPyramidCB : register(b0) {
    float4 params; // bar_total_height_px, tex_w, tex_h, scroll_strength
    float4 tint;   // r, g, b, veil_alpha
};

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {
    if (pos.y > params.x || params.w <= 0.001) discard;
    float t = clamp(pos.y / max(params.x, 1.0), 0.0, 1.0);

    // Unified silky frosted blend (predominantly 18 dp + whisper of 32 dp & 8 dp).
    float4 wide = level0.SampleLevel(linSamp, uv, 0);
    float4 core = level1.SampleLevel(linSamp, uv, 0);
    float4 fine = level2.SampleLevel(linSamp, uv, 0);
    float4 acc = core * 0.58 + wide * 0.28 + fine * 0.14;
    float3 rgb = (acc.a > 0.0001) ? (acc.rgb / acc.a) : tint.rgb;

    // Slight vibrancy push so colors scrolling under the bar stay lively like macOS 27.
    float lum = dot(rgb, float3(0.2126, 0.7152, 0.0722));
    rgb = clamp(lerp(float3(lum, lum, lum), rgb, 1.12), 0.0, 1.0);

    // Uniform frosted header band across top 76%, then smooth ease-out feathered bottom tail.
    float edgeFade = 1.0 - smoothstep(0.76, 1.0, t);
    float strength = params.w;
    float alpha = edgeFade * strength;
    if (alpha <= 0.002) discard;

    // Distinct yet delicate macOS 27 white/black translucent veil right inside the blur bar.
    float veil = clamp(tint.a, 0.0, 0.94) * (0.62 + 0.38 * (1.0 - smoothstep(0.65, 1.0, t)));
    rgb = lerp(rgb, tint.rgb, veil);
    return float4(rgb * alpha, alpha);
}
"#;

/// Pass 7b: 5-level progressive Gaussian blur pyramid strictly for the scrolled sidebar top edge
/// (`[32, 18, 8, 2, 0] dp`), sitting cleanly underneath the macOS 27 traffic lights & toggle capsule.
pub const SIDEBAR_PYRAMID_PS: &str = r#"
Texture2D level0 : register(t0); // 32 dp
Texture2D level1 : register(t1); // 18 dp
Texture2D level2 : register(t2); // 8 dp
Texture2D level3 : register(t3); // 2 dp
Texture2D level4 : register(t4); // 0 dp (crisp)
SamplerState linSamp : register(s0);

cbuffer TopPyramidCB : register(b0) {
    float4 params; // veil_height_px, tex_w, tex_h, scroll_strength
    float4 tint;   // r, g, b, max_alpha
};

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {
    if (pos.y > params.x || params.w <= 0.001) discard;
    float t = clamp(pos.y / max(params.x, 1.0), 0.0, 1.0);
    // Hold full heavy 32 dp frost across the top chrome zone (0..38%, behind traffic lights & capsule)
    // before smoothly cascading through the 5-level pyramid down to crisp content at t = 1.0.
    float pyramidT = smoothstep(0.36, 1.0, t);
    float position = pyramidT * 4.0;

    float w0 = max(1.0 - abs(position - 0.0), 0.0);
    float w1 = max(1.0 - abs(position - 1.0), 0.0);
    float w2 = max(1.0 - abs(position - 2.0), 0.0);
    float w3 = max(1.0 - abs(position - 3.0), 0.0);
    float w4 = max(1.0 - abs(position - 4.0), 0.0);

    float4 acc = level0.SampleLevel(linSamp, uv, 0) * w0
               + level1.SampleLevel(linSamp, uv, 0) * w1
               + level2.SampleLevel(linSamp, uv, 0) * w2
               + level3.SampleLevel(linSamp, uv, 0) * w3
               + level4.SampleLevel(linSamp, uv, 0) * w4;

    float fade = (1.0 - smoothstep(0.32, 1.0, t)) * params.w;
    float3 rgb = (acc.a > 0.0001) ? (acc.rgb / acc.a) : tint.rgb;
    float veilA = tint.a * fade;
    rgb = lerp(rgb, tint.rgb, veilA);
    return float4(rgb * fade, fade);
}
"#;
