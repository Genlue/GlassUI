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

/// Verbatim HLSL port of `AppleGlass-17/webroot/glass-preview.js` highlight (高光)
/// and side-darkening (两侧压黑) optical functions — exact constants & math.
/// Shared verbatim with the Smooth-U liquid glass fragment shader in `smooth_liquid::gpu`
/// (single source of truth).
pub(crate) const NATIVE_GLASS_FIELD_HLSL: &str = r#"
float2 nativeGlassSafeNormal(float2 v) {
    return v / max(length(v), 0.000001);
}

float3 nativeGlassRoundedField(float2 pt, float2 halfExtent, float2 radii, float normalMix) {
    if (min(abs(radii.x), abs(radii.y)) <= 0.000001) {
        float2 edge = abs(pt) - halfExtent;
        float2 signs = float2(pt.x < 0.0 ? -1.0 : 1.0, pt.y < 0.0 ? -1.0 : 1.0);
        float2 normal = signs * (edge.x > edge.y ? float2(1.0, 0.0) : float2(0.0, 1.0));
        float2 oval = nativeGlassSafeNormal(float2(pt.x, pt.y * halfExtent.x / max(halfExtent.y, 0.000001)));
        return float3(max(edge.x, edge.y), nativeGlassSafeNormal(lerp(normal, oval, normalMix)));
    }
    float2 r = max(abs(radii), float2(0.001, 0.001));
    float radius = min(r.x, r.y);
    float2 inverseAxis = radius / r;
    float2 local = pt * inverseAxis;
    float2 extent = halfExtent * inverseAxis;

    float expandedRadius = radius * 1.5286649465560913;
    float2 curvature = clamp(2.8915570351735034 -
        1.4457785175867517 * (extent * 2.0) / expandedRadius, 0.0, 1.0);
    float baseRadius = lerp(expandedRadius, radius, max(curvature.x, curvature.y));
    float2 edge = abs(local) - extent;
    float2 circle = edge + baseRadius;
    float interior = min(max(circle.x, circle.y), 0.0);
    float2 z = max((edge + expandedRadius) / expandedRadius, 0.0);
    float largest = max(z.x, z.y);
    float t = largest > 0.0 ? clamp(min(z.x, z.y) / largest, 0.0, 1.0) : 0.0;
    float d = length(z);
    float polynomial = ((((-0.926054 * t + 3.15601) * t - 3.64122) * t +
        1.26803) * t + 0.268531) * t * t;
    float raw = d + 1.0 - 1.0 / (1.0 - polynomial * clamp(d, 0.0, 1.0));
    float alternate = 0.3458344340324402 +
        0.6541655659675598 * length(max(1.5286649465560913 * z - 0.528665, 0.0));
    float weight = clamp((z.y > z.x ? 1.0 : -1.0) * (t - 1.0) + 0.5, 0.0, 1.0);
    float corrected = lerp(lerp(raw, alternate, curvature.x), lerp(raw, alternate, curvature.y), weight);
    float dist = interior + expandedRadius * (corrected - 1.0);

    float2 positiveNormal = nativeGlassSafeNormal(max(circle, 0.0));
    if (positiveNormal.x + positiveNormal.y <= 0.0) {
        positiveNormal = circle.x > circle.y ? float2(1.0, 0.0) : float2(0.0, 1.0);
    }
    float2 normal = positiveNormal * float2(local.x < 0.0 ? -1.0 : 1.0, local.y < 0.0 ? -1.0 : 1.0);
    float2 oval = nativeGlassSafeNormal(float2(local.x, local.y * extent.x / max(extent.y, 0.000001)));
    normal = nativeGlassSafeNormal(lerp(normal, oval, normalMix));
    return float3(dist, normal * inverseAxis);
}

float nativeGaussianTail(float value) {
    float x = clamp(value, -2.0, 2.0);
    float q = x * x;
    return (((0.00295448 * q - 0.03445430) * q + 0.168213) * q - 0.560546) * x + 0.5;
}

float nativeHighlightStrip(float depth, float height, float curvature, float aa) {
    float u = clamp(depth / max(height, 0.000001), 0.0, 1.0);
    float profile = lerp(u < 1.0 ? 1.0 : 0.0, 1.0 - u, curvature);
    return profile * clamp(depth / aa + 0.5, 0.0, 1.0)
        * clamp((height - depth) / aa + 0.5, 0.0, 1.0);
}

float nativeHighlightAngular(float alignment, float threshold) {
    return clamp((alignment - threshold) / max(1.0 - threshold, 0.000001), 0.0, 1.0);
}

float nativeHighlightBias(float coverage, float bias) {
    return coverage / max(1.0 + bias * (1.0 - coverage), 0.000001);
}

float nativeGlassShapeCoverage(float3 field, float shapeAlpha) {
    float aa = max(abs(field.y) + abs(field.z), 0.0001);
    return clamp(0.5 - field.x / aa, 0.0, 1.0) * shapeAlpha;
}

float nativeGlassStrokeKeyFill(float3 field, float density, float shapeAlpha, float threshold) {
    float aa = max(abs(field.y) + abs(field.z), 0.0001);
    float coverage = nativeGlassShapeCoverage(field, shapeAlpha);
    float height = 0.5333333333333333 * density;
    float strip = (1.0 - coverage) * clamp((height - field.x) / aa + 0.5, 0.0, 1.0) * shapeAlpha;
    float key = strip * nativeHighlightAngular(field.y, threshold);
    float fill = strip * nativeHighlightAngular(-field.y, threshold);
    return nativeHighlightBias(key, 0.5) + nativeHighlightBias(fill, 0.5);
}

float nativeGlassRingCoverage(float shiftedDistance, float coverage, float density, float clearFrac) {
    float a = shiftedDistance / (5.0 * density) * 0.7071067811865476;
    float b = (shiftedDistance + 4.0 * density) / (5.0 * density) * 0.7071067811865476;
    return clamp(nativeGaussianTail(a) - nativeGaussianTail(b), 0.0, 1.0)
        * 0.06 * (1.0 - clearFrac) * coverage;
}

float nativeCasdfHighlightCoverage(float signedDistance, float2 gradient,
    float height, float angle, float curvature) {
    float depth = -signedDistance;
    if (depth < -5.0) return 0.0;
    float2 normal = normalize(gradient);
    float aa = max(abs(normal.x) + abs(normal.y), 0.0001);
    float alignment = dot(normal, float2(sin(angle), -cos(angle)));
    float direct = nativeHighlightStrip(depth, height, curvature, aa);
    float diffuse = nativeHighlightStrip(depth, height * 8.0, 1.0, aa);
    float spread = cos(1.3962634015954636);
    float diffuseSpread = cos(1.3962634015954636 * 0.65);
    float key = direct * nativeHighlightAngular(alignment, spread);
    float fill = direct * nativeHighlightAngular(-alignment, spread);
    float diffuseKey = diffuse * nativeHighlightAngular(alignment, diffuseSpread);
    float diffuseFill = diffuse * nativeHighlightAngular(-alignment, diffuseSpread);
    return key + fill + nativeHighlightBias(diffuseKey, 11.333333333333334)
        + nativeHighlightBias(diffuseFill, 11.333333333333334);
}

float4 nativeGlassBackgroundCompletion(float4 coveredFace, float3 original, float3 originalFace,
    float keyFill, float faceOpacity, float colorBias) {
    if (keyFill <= 0.000001) return coveredFace;
    float alpha = coveredFace.a;
    float3 color = coveredFace.rgb;
    if (alpha < 1.0) {
        float3 corrected = colorBias < 0.0 ? min(originalFace, original) : max(originalFace, original);
        float3 completion = lerp(original, corrected, faceOpacity * keyFill);
        color += (1.0 - alpha) * completion;
    }
    color *= 1.0 + colorBias * keyFill * (3.0 - 2.0 * color);
    float extendedAlpha = alpha + (1.0 - alpha) * keyFill;
    if (alpha < 1.0) color -= (1.0 - extendedAlpha) * original;
    return float4(color, extendedAlpha);
}

float4 nativeVibrantColorMatrix(float4 mask, float4 sampledBackdrop) {
    float4 row0 = float4(1.1201999187, -0.1894000024, -0.0189999994, 0.0);
    float4 row1 = float4(-0.0562999994, 0.9870999455, -0.0190999992, 0.0);
    float4 row2 = float4(-0.0562999994, -0.1893000007, 1.1574000120, 0.0);
    float4 row3 = float4(0.0, 0.0, 0.0, 1.0);
    float4 bias = float4(0.1471000016, 0.1471000016, 0.1471000016, 0.0);
    float2 vClamp = float2(1.2, 0.0);

    float4 inputColor = float4(sampledBackdrop.rgb / max(sampledBackdrop.a, 0.000001), sampledBackdrop.a);
    float4 transformed = float4(
        dot(row0, inputColor),
        dot(row1, inputColor),
        dot(row2, inputColor),
        dot(row3, inputColor)
    ) + bias;
    float matrixAlpha = clamp(transformed.a, 0.0, 1.0);
    float4 result = float4(transformed.rgb * matrixAlpha, matrixAlpha) * mask.a;
    if (vClamp.x > 0.0) {
        float3 straight = result.rgb / max(result.a, 0.000001);
        if (vClamp.y > 0.0) {
            float maximum = max(max(straight.r, straight.g), straight.b);
            if (maximum > vClamp.x) straight *= vClamp.x / maximum;
        } else {
            straight = clamp(straight, float3(-0.75, -0.75, -0.75), float3(vClamp.x, vClamp.x, vClamp.x));
        }
        result.rgb = straight * result.a;
    }
    return result;
}

"#;

/// Smooth-U meniscus refraction & neutral chromatic aberration helpers (native lens shaders).
const SMOOTH_OPTICS_HELPERS: &str = r#"// Verbatim Smooth-U Snell meniscus refraction & Apple iOS 26 neutral chromatic dispersion.
float smoothMeniscusDeflect(float u, float ior) {
    float sinA = clamp((1.0 - u) * 0.78, 0.0, 0.78);
    float cosA = sqrt(max(1.0 - sinA * sinA, 0.08));
    float sinB = sinA / ior;
    float cosB = sqrt(max(1.0 - sinB * sinB, 0.01));
    float raw = min((sinA / cosA) - (sinB / cosB), 1.5);
    float sm = pow(max(1.0 - u, 0.0), 1.55);
    return raw * sm;
}

float3 smoothAberrateSample(Texture2D tex, SamplerState samp, float2 uv, float2 off) {
    static const float fwd[3] = { 1.0, 2.0 / 3.0, 1.0 / 3.0 };
    static const float bwd[4] = { 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0 };
    float3 s = float3(0.0, 0.0, 0.0);
    [unroll]
    for (int i = 0; i < 3; ++i) {
        float t = fwd[i];
        float3 c = tex.SampleLevel(samp, clamp(uv + t * off, 0.0005, 0.9995), 0).rgb;
        s.r += c.r * t;
        s.g += c.g * (1.0 - t);
    }
    [unroll]
    for (int j = 0; j < 4; ++j) {
        float t = bwd[j];
        float3 c = tex.SampleLevel(samp, clamp(uv - t * off, 0.0005, 0.9995), 0).rgb;
        s.g += c.g * (1.0 - t);
        s.b += c.b * t;
    }
    return float3(s.r * 0.5, s.g * (1.0 / 3.0), s.b * 0.5);
}
"#;

/// Pass 3: Liquid Glass SDF magnifying rim lens + optional 7-band chromatic dispersion + clean tint
/// + verbatim AppleGlass-17 highlight (`nativeCasdfHighlightCoverage` + `nativeVibrantColorMatrix`)
/// + side darkening (`nativeGlassStrokeKeyFill` + `nativeGlassBackgroundCompletion` + `nativeGlassRingCoverage`).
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
    float4 appleEdge0;  // density, edge_alpha, key_threshold, is_dark
    float4 appleEdge1;  // highlight_scale, ring_scale, color_bias (-0.3 * edge_bias_scale), clear_fraction
    float4 appleEdge2;  // rim_scale, highlight_angle, enabled, use_smooth_optics
    float4 opacity;     // overall_opacity (0..1), force_circle (0/1), pad, pad
}};
{SDF_HELPERS}
{NATIVE_GLASS_FIELD_HLSL}{SMOOTH_OPTICS_HELPERS}
float4 evalTex(float2 px) {{
    float2 uv = clamp(px * texInfo.zw, float2(0.0005, 0.0005), float2(0.9995, 0.9995));
    return backdropTex.SampleLevel(linSamp, uv, 0);
}}

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {{
    float2 px = pos.xy;
    float2 halfSize = max(rect.zw * 0.5, float2(0.5, 0.5));
    float2 centeredCoord = (px - rect.xy) - halfSize;
    float radius = min(radiusAt(centeredCoord, cornerRadii), min(halfSize.x, halfSize.y));

    bool forceCircle = opacity.y > 0.5;
    bool useApple = appleEdge2.z > 0.5;
    float circleR = min(halfSize.x, halfSize.y);
    float circleLen = length(centeredCoord);
    float2 circleGrad = (circleLen > 0.0001) ? (centeredCoord / circleLen) : float2(0.0, -1.0);
    float3 field = forceCircle
        ? float3(circleLen - circleR, circleGrad)
        : (useApple
            ? nativeGlassRoundedField(centeredCoord, halfSize, float2(radius, radius), 0.0)
            : float3(sdLiquidSquircle(centeredCoord, halfSize, radius, -1.0), gradSdRoundedRect(centeredCoord, halfSize, radius)));
    float sd = field.x;
    float mask = useApple
        ? nativeGlassShapeCoverage(field, 1.0)
        : clamp(0.5 - sd, 0.0, 1.0);
    if (mask <= 0.001) discard;

    float refractionHeight = params.x;
    float refractionAmount = params.y;
    float depthEffect = params.z;
    float chromatic = params.w;
    bool useSmoothOptics = appleEdge2.w > 0.5;

    float4 color;
    if (useSmoothOptics) {{
        float depthPx = max(refractionHeight, 1.0);
        float refrAmp = abs(refractionAmount);
        float dispAmp = chromatic;
        float dispBase = (dispAmp > 0.01) ? max(refrAmp, depthPx * 0.16 * dispAmp) : refrAmp;
        float2 qS = abs(centeredCoord) - halfSize + radius;
        float2 sp = float2(centeredCoord.x >= 0.0 ? 1.0 : -1.0, centeredCoord.y >= 0.0 ? 1.0 : -1.0);
        float2 g;
        if (qS.x > 0.0 || qS.y > 0.0) {{
            float2 m = max(qS, 0.0);
            float len = max(length(m), 1e-5);
            g = (m / len) * sp;
        }} else {{
            float blendW = max(depthPx, radius) * 0.70;
            float t = saturate((qS.x - qS.y) / blendW * 0.5 + 0.5);
            float sm = t * t * (3.0 - 2.0 * t);
            float2 n = float2(sm * sp.x, (1.0 - sm) * sp.y);
            g = n / max(length(n), 1e-5);
        }}
        float u = saturate(-sd / depthPx);
        float bevelMask = pow(max(1.0 - u, 0.0), 1.10);
        float deflect = smoothMeniscusDeflect(u, 1.52);
        float shift = deflect * refrAmp;
        float2 baseUV = clamp((px - g * shift) * texInfo.zw, float2(0.0005, 0.0005), float2(0.9995, 0.9995));
        float4 baseSample = backdropTex.SampleLevel(linSamp, baseUV, 0);
        float bgA = clamp(baseSample.a, 0.0, 1.0);
        float3 srgb;
        if (dispAmp > 0.01 && dispBase > 0.05) {{
            float disp = deflect * dispBase * dispAmp;
            srgb = smoothAberrateSample(backdropTex, linSamp, baseUV, g * disp * texInfo.zw);
        }} else {{
            srgb = baseSample.rgb;
        }}
        if (bgA > 0.0001 && bgA < 0.999) {{
            srgb = saturate(srgb / bgA);
        }}
        float luma = dot(srgb, float3(0.2126, 0.7152, 0.0722));
        float sat = 1.0 + (appleEdge0.w > 0.5 ? 0.28 : 0.22) * bevelMask;
        srgb = saturate(lerp(float3(luma, luma, luma), srgb, sat));
        color = float4(srgb * bgA, bgA);
    }} else if (refractionHeight <= 0.01 || abs(refractionAmount) <= 0.01 || -sd >= refractionHeight) {{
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

    if (useApple && appleEdge0.y > 0.001) {{
        float density = max(appleEdge0.x, 0.5);
        float edgeAlpha = appleEdge0.y;
        float keyThreshold = appleEdge0.z;
        float highlightScale = appleEdge1.x;
        float ringScale = appleEdge1.y;
        float colorBias = appleEdge1.z;
        float clearFrac = appleEdge1.w;
        float rimScale = appleEdge2.x;
        float highlightAngle = appleEdge2.y;

        float3 original = unpremul(evalTex(px));
        float ring = 0.0;
        if (field.x >= -36.0 * density && ringScale > 0.001) {{
            float shiftedX = forceCircle
                ? (length(centeredCoord - float2(0.0, 8.0 * density)) - circleR)
                : nativeGlassRoundedField(centeredCoord - float2(0.0, 8.0 * density), halfSize, float2(radius, radius), 0.0).x;
            ring = nativeGlassRingCoverage(shiftedX, 1.0, density, clearFrac) * edgeAlpha * ringScale;
        }}
        float key = (field.x >= -0.5333333333333333 * density - 1.0 && rimScale > 0.001)
            ? nativeGlassStrokeKeyFill(float3(-field.x, field.yz), density, 1.0, keyThreshold) * edgeAlpha * rimScale
            : 0.0;
        float highlightMask = (highlightScale > 0.001 && -field.x < 8.0 * density + 1.0)
            ? nativeCasdfHighlightCoverage(field.x, field.yz, density, highlightAngle, 0.75) * edgeAlpha * highlightScale
            : 0.0;

        float4 covered = float4(outRgb * outA, outA);
        covered.rgb *= 1.0 - ring;
        covered.a = covered.a * (1.0 - ring) + ring;
        float4 completed = nativeGlassBackgroundCompletion(covered, original, original, key, 1.0, colorBias);
        if (highlightMask > 0.0) {{
            float4 actual = float4(completed.rgb + (1.0 - completed.a) * original, 1.0);
            float4 light = nativeVibrantColorMatrix(float4(0.0, 0.0, 0.0, highlightMask), actual);
            completed = light + completed * (1.0 - light.a);
        }}
        float3 resolved = clamp(completed.rgb + (1.0 - completed.a) * original, 0.0, 1.0);
        // Preserve translucency when drawn over a live-liquid transparent backdrop (e.g. docked
        // sidebar veil) so the glass button stays luminous instead of punching an opaque dark disc,
        // while keeping full alpha (1.0) on all opaque window surfaces.
        float baseAlpha = (color.a < 0.995)
            ? clamp(max(ta * 0.55, max(highlightMask * 0.90, key * 0.85)), 0.0, 1.0)
            : 1.0;
        float a = mask * clamp(opacity.x, 0.0, 1.0) * baseAlpha;
        return float4(resolved * a, a);
    }}

    float a = outA * mask * clamp(opacity.x, 0.0, 1.0);
    return float4(outRgb * a, a);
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
    float dist = abs(sd + halfStroke * 0.30);
    float strokeMask = clamp(1.0 - max(dist - halfStroke * 0.45, 0.0) / 0.85, 0.0, 1.0);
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
    float4 appleEdge0;   // density, edge_alpha, key_threshold, is_dark
    float4 appleEdge1;   // highlight_scale, ring_scale, color_bias (-0.3 * edge_bias_scale), clear_fraction
    float4 appleEdge2;   // rim_scale, highlight_angle, enabled, use_smooth_optics
    float4 opacity;      // overall_opacity (0..1), pad, pad, pad
}};
{SDF_HELPERS}
{NATIVE_GLASS_FIELD_HLSL}{SMOOTH_OPTICS_HELPERS}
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
    float e = 1.0;
    float gx = unionSdf(px + float2(e, 0.0)) - unionSdf(px - float2(e, 0.0));
    float gy = unionSdf(px + float2(0.0, e)) - unionSdf(px - float2(0.0, e));
    float2 grad = float2(gx, gy);
    float gl = length(grad);
    grad = (gl > 0.0001) ? (grad / gl) : float2(0.0, -1.0);

    bool useApple = appleEdge2.z > 0.5;
    float3 field = float3(sd, grad);
    float mask = useApple
        ? nativeGlassShapeCoverage(field, 1.0)
        : clamp(0.5 - sd, 0.0, 1.0);
    if (mask <= 0.001) discard;

    float refH = meta.z;
    float refA = meta.w;
    bool useSmoothOptics = appleEdge2.w > 0.5;
    float4 color;
    if (useSmoothOptics) {{
        float depthPx = max(refH, 1.0);
        float refrAmp = abs(refA);
        float dispAmp = shadowParams.w;
        float dispBase = (dispAmp > 0.01) ? max(refrAmp, depthPx * 0.16 * dispAmp) : refrAmp;
        float u = saturate(-sd / depthPx);
        float bevelMask = pow(max(1.0 - u, 0.0), 1.10);
        float deflect = smoothMeniscusDeflect(u, 1.52);
        float shift = deflect * refrAmp;
        float2 baseUV = clamp((px - grad * shift) * texInfo.zw, float2(0.0005, 0.0005), float2(0.9995, 0.9995));
        float3 srgb;
        if (dispAmp > 0.01 && dispBase > 0.05) {{
            float disp = deflect * dispBase * dispAmp;
            srgb = smoothAberrateSample(backdropTex, linSamp, baseUV, grad * disp * texInfo.zw);
        }} else {{
            srgb = backdropTex.SampleLevel(linSamp, baseUV, 0).rgb;
        }}
        float luma = dot(srgb, float3(0.2126, 0.7152, 0.0722));
        float sat = 1.0 + (appleEdge0.w > 0.5 ? 0.28 : 0.22) * bevelMask;
        srgb = saturate(lerp(float3(luma, luma, luma), srgb, sat));
        color = float4(srgb, 1.0);
    }} else if (refH <= 0.01 || abs(refA) <= 0.01 || -sd >= refH) {{
        color = evalTex(px);
    }} else {{
        float sdClamped = min(sd, 0.0);
        float d = circleMap(1.0 - (-sdClamped) / max(refH, 0.001)) * refA;
        color = evalTex(px + d * grad);
    }}

    float3 dstRgb = unpremul(color);
    float ta = clamp(tint.a, 0.0, 1.0);
    float3 outRgb = lerp(dstRgb, tint.rgb, ta);
    float outA = max(color.a, ta);

    if (useApple && appleEdge0.y > 0.001) {{
        float density = max(appleEdge0.x, 0.5);
        float edgeAlpha = appleEdge0.y;
        float keyThreshold = appleEdge0.z;
        float highlightScale = appleEdge1.x;
        float ringScale = appleEdge1.y;
        float colorBias = appleEdge1.z;
        float clearFrac = appleEdge1.w;
        float rimScale = appleEdge2.x;
        float highlightAngle = appleEdge2.y;

        float3 original = unpremul(evalTex(px));
        float ring = 0.0;
        if (field.x >= -36.0 * density && ringScale > 0.001) {{
            float shiftedD = unionSdf(px - float2(0.0, 8.0 * density));
            ring = nativeGlassRingCoverage(shiftedD, 1.0, density, clearFrac) * edgeAlpha * ringScale;
        }}
        float key = (field.x >= -0.5333333333333333 * density - 1.0 && rimScale > 0.001)
            ? nativeGlassStrokeKeyFill(float3(-field.x, field.yz), density, 1.0, keyThreshold) * edgeAlpha * rimScale
            : 0.0;
        float highlightMask = (highlightScale > 0.001 && -field.x < 8.0 * density + 1.0)
            ? nativeCasdfHighlightCoverage(field.x, field.yz, density, highlightAngle, 0.75) * edgeAlpha * highlightScale
            : 0.0;

        float4 covered = float4(outRgb * outA, outA);
        covered.rgb *= 1.0 - ring;
        covered.a = covered.a * (1.0 - ring) + ring;
        float4 completed = nativeGlassBackgroundCompletion(covered, original, original, key, 1.0, colorBias);
        if (highlightMask > 0.0) {{
            float4 actual = float4(completed.rgb + (1.0 - completed.a) * original, 1.0);
            float4 light = nativeVibrantColorMatrix(float4(0.0, 0.0, 0.0, highlightMask), actual);
            completed = light + completed * (1.0 - light.a);
        }}
        float3 resolved = clamp(completed.rgb + (1.0 - completed.a) * original, 0.0, 1.0);
        float a = mask * clamp(opacity.x, 0.0, 1.0);
        return float4(resolved * a, a);
    }}

    float a = outA * mask * clamp(opacity.x, 0.0, 1.0);
    return float4(outRgb * a, a);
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
    float dist = abs(sd + halfStroke * 0.30);
    float strokeMask = clamp(1.0 - max(dist - halfStroke * 0.45, 0.0) / 0.85, 0.0, 1.0);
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
    float4 params; // bar_total_height_px, region_top_px, tex_h, scroll_strength
    float4 tint;   // r, g, b, veil_alpha
};

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {
    float y = pos.y - params.y;
    if (y < 0.0 || y > params.x || params.w <= 0.001) discard;
    float t = clamp(y / max(params.x, 1.0), 0.0, 1.0);

    // Unified silky frosted blend (predominantly 18 dp + whisper of 32 dp & 8 dp).
    float4 wide = level0.SampleLevel(linSamp, uv, 0);
    float4 core = level1.SampleLevel(linSamp, uv, 0);
    float4 fine = level2.SampleLevel(linSamp, uv, 0);
    float4 acc = core * 0.58 + wide * 0.28 + fine * 0.14;
    float3 rgb = (acc.a > 0.0001) ? (acc.rgb / acc.a) : tint.rgb;

    // Slight vibrancy push so colors scrolling under the bar stay lively like macOS 27.
    float lum = dot(rgb, float3(0.2126, 0.7152, 0.0722));
    rgb = clamp(lerp(float3(lum, lum, lum), rgb, 1.12), 0.0, 1.0);

    // Uniform frosted header band across top 74%, then smooth ease-out feathered bottom tail.
    float edgeFade = 1.0 - smoothstep(0.74, 1.0, t);
    float strength = params.w;
    float alpha = edgeFade * strength;
    if (alpha <= 0.002) discard;

    // Distinct yet delicate macOS 27 white/black translucent veil right inside the blur bar.
    float veil = clamp(tint.a, 0.0, 0.94) * (0.68 + 0.32 * (1.0 - smoothstep(0.62, 1.0, t)));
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
    float4 params; // veil_height_px, region_top_px, tex_h, scroll_strength
    float4 tint;   // r, g, b, max_alpha
};

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {
    float y = pos.y - params.y;
    if (y < 0.0 || y > params.x || params.w <= 0.001) discard;
    float t = clamp(y / max(params.x, 1.0), 0.0, 1.0);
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


pub const AMBIENT_MESH_PS: &str = r#"
cbuffer AmbientMeshCB : register(b0) {
    float4 rect;   // x, y, w, h (px)
    float4 params; // phase_rad, mode (0=fluid,1=aurora,2=vortex,3=pulse,4=prism), intensity, opacity
    float4 c0;     // primary rgb, pad
    float4 c1;     // secondary rgb, pad
    float4 c2;     // tertiary rgb, pad
    float4 c3;     // base rgb, vignette
};

float ignDither(float2 p) {
    float3 magic = float3(0.06711056, 0.00583715, 52.9829189);
    return frac(magic.z * frac(dot(p, magic.xy))) - 0.5;
}

float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {
    float2 local = (pos.xy - rect.xy) / max(rect.zw, float2(1.0, 1.0));
    if (local.x < 0.0 || local.x > 1.0 || local.y < 0.0 || local.y > 1.0) discard;

    float phase = params.x;
    float mode = params.y;
    float inten = clamp(params.z, 0.15, 2.0);
    float op = clamp(params.w, 0.0, 1.0);
    if (op <= 0.002) discard;

    float aspect = rect.z / max(rect.w, 1.0);
    float2 p = local;
    float3 col = c3.rgb;

    if (mode < 0.5) {
        // 0: Fluid — Apple Music-style orbiting 4-blob organic liquid mesh (strict integer harmonics -> seamless 2pi loop)
        float2 o0 = float2(0.28 + 0.16 * sin(phase), 0.34 + 0.14 * cos(phase));
        float2 o1 = float2(0.72 + 0.15 * cos(phase + 1.4), 0.62 + 0.16 * sin(phase * 2.0 + 0.6));
        float2 o2 = float2(0.54 + 0.18 * sin(phase * 2.0 + 2.5), 0.24 + 0.15 * cos(phase + 1.9));
        float2 o3 = float2(0.30 + 0.14 * cos(phase + 3.8), 0.76 + 0.12 * sin(phase + 2.2));

        float2 sc = float2(aspect * 0.78, 1.0);
        float w0 = exp(-dot((p - o0) * sc, (p - o0) * sc) * 3.1);
        float w1 = exp(-dot((p - o1) * sc, (p - o1) * sc) * 2.8);
        float w2 = exp(-dot((p - o2) * sc, (p - o2) * sc) * 3.4);
        float w3 = exp(-dot((p - o3) * sc, (p - o3) * sc) * 3.0);

        float3 blend = c0.rgb * w0 + c1.rgb * w1 + c2.rgb * w2 + lerp(c0.rgb, c2.rgb, 0.5) * w3;
        float wSum = w0 + w1 + w2 + w3 + 0.42;
        col = lerp(c3.rgb, blend / wSum, clamp(0.72 * inten, 0.15, 0.92));
        col += (c0.rgb * w0 * 0.18 + c1.rgb * w1 * 0.14) * inten;
    } else if (mode < 1.5) {
        // 1: Aurora — flowing northern lights ribbons (strict integer harmonics -> seamless 2pi loop)
        float wave1 = 0.30 + 0.12 * sin(p.x * 3.6 + phase * 2.0) + 0.06 * cos(p.x * 6.2 - phase);
        float wave2 = 0.62 + 0.14 * cos(p.x * 2.9 - phase * 2.0 + 1.3);
        float b1 = exp(-pow((p.y - wave1) * 3.4, 2.0));
        float b2 = exp(-pow((p.y - wave2) * 2.9, 2.0));
        float shimmer = 0.80 + 0.20 * sin(p.x * 8.0 + phase * 3.0);
        float3 r1 = lerp(c0.rgb, c2.rgb, saturate(p.x + 0.15 * sin(phase)));
        float3 r2 = lerp(c1.rgb, c0.rgb, saturate(1.0 - p.x));
        col = c3.rgb + (r1 * b1 * 0.68 * shimmer + r2 * b2 * 0.52) * inten;
    } else if (mode < 2.5) {
        // 2: Vortex — smooth rotating conic swirl centered behind album art (seamless 2pi loop)
        float2 ctr = float2(0.35, 0.48);
        float2 d = (p - ctr) * float2(aspect, 1.0);
        float r = length(d);
        float ang = atan2(d.y, d.x) + phase - r * 2.2;
        float s1 = 0.5 + 0.5 * sin(ang * 2.0);
        float s2 = 0.5 + 0.5 * cos(ang * 3.0 - phase);
        float falloff = exp(-r * 1.25);
        float3 swirl = lerp(c0.rgb, c1.rgb, s1) * 0.65 + c2.rgb * s2 * 0.35;
        col = lerp(c3.rgb, swirl, clamp(falloff * 0.78 * inten, 0.0, 0.88));
    } else if (mode < 3.5) {
        // 3: Pulse — warm breathing radial spotlight behind cover (seamless 2pi loop)
        float beat = 0.5 + 0.5 * sin(phase * 4.0);
        float2 ctr = float2(0.32 + 0.03 * sin(phase), 0.48 + 0.02 * cos(phase));
        float2 d = (p - ctr) * float2(aspect * 0.85, 1.0);
        float r = length(d);
        float halo = exp(-r * r * (2.6 - 0.75 * beat));
        float ring = exp(-pow((r - (0.34 + 0.10 * beat)) * 6.0, 2.0)) * 0.35;
        col = c3.rgb + (c0.rgb * halo * (0.58 + 0.24 * beat) + c1.rgb * ring + c2.rgb * (1.0 - p.y) * 0.12) * inten;
    } else {
        // 4: Prism — drifting spectral caustic bands (seamless 2pi loop)
        float drift = 0.18 * sin(phase);
        float diag = p.x * 0.72 + p.y * 0.52 + drift;
        float b0 = exp(-pow((diag - 0.32) * 3.6, 2.0));
        float b1 = exp(-pow((diag - 0.64) * 3.4, 2.0));
        float b2 = exp(-pow((diag - 0.94) * 3.6, 2.0));
        col = c3.rgb + (c0.rgb * b0 * 0.60 + c1.rgb * b1 * 0.54 + c2.rgb * b2 * 0.52) * inten;
    }

    // Subtle cinema vignette & smooth vertical readability gradient
    float2 vc = p - float2(0.45, 0.46);
    float vig = 1.0 - clamp(dot(vc, vc) * c3.w, 0.0, 0.55);
    float vGrad = lerp(1.0, 0.74, smoothstep(0.55, 1.0, p.y));
    col = saturate(col * vig * vGrad + ignDither(pos.xy) * (1.5 / 255.0));
    return float4(col * op, op);
}
"#;

#[cfg(test)]
mod shared_hlsl_tests {
    use super::{NATIVE_GLASS_FIELD_HLSL, SMOOTH_OPTICS_HELPERS};

    fn fnv1a64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }

    /// The shared AppleGlass-17 field helpers must stay byte-identical to the pre-dedup copy
    /// embedded in the lens/stroke/shadow/union shaders (FNV-1a of the 8885-byte HLSL text).
    #[test]
    fn shared_field_helpers_match_the_pre_dedup_text() {
        let joined = format!("{NATIVE_GLASS_FIELD_HLSL}{SMOOTH_OPTICS_HELPERS}");
        assert_eq!(joined.len(), 8885);
        assert_eq!(fnv1a64(joined.as_bytes()), 0xc661_19f0_9c5c_d985);
        // The block lives in exactly one place: the shared constant below the SDF helpers.
        assert_eq!(NATIVE_GLASS_FIELD_HLSL.matches("float3 nativeGlassRoundedField").count(), 1);
        assert_eq!(NATIVE_GLASS_FIELD_HLSL.matches("nativeVibrantColorMatrix").count(), 1);
    }
}
