// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.material.internal

/**
 * LiquidTab's AGSL/SkSL-compatible shaders for clear liquid glass refraction, 7-band chromatic
 * dispersion, and dual-peak gravity-rotated specular bloom strokes.
 *
 * Adapted from LiquidTab (Kyant0/AndroidLiquidGlass Apache 2.0 + KernelSU liquid-bar highlight).
 * Uses `uniform float4` instead of `layout(color)` for identical compilation on Android AGSL and
 * Desktop/Windows Skiko SkSL.
 */
object LiquidTabShaders {
    const val LENS_SHADER_KEY = "LiquidTabLens"
    const val DISPERSION_SHADER_KEY = "LiquidTabDispersion"
    const val BLOOM_STROKE_SHADER_KEY = "LiquidTabBloomStroke"
    const val AUTO_CONTRAST_SHADER_KEY = "LiquidTabAutoContrast"
    const val META_FUSION_SHADER_KEY = "LiquidTabMetaFusion"
    const val APPLE_GLASS_EDGE_SHADER_KEY = "AppleGlass17Edge"
    const val APPLE_GLASS_EDGE_OVERLAY_SHADER_KEY = "AppleGlass17EdgeOverlay"
    const val TINT_OVERLAY_SHADER_KEY = "LiquidTabTint"

    /**
     * Verbatim AGSL/SkSL port of `AppleGlass-17/webroot/glass-preview.js` highlight (高光),
     * side-darkening (两侧黑线 / 压黑), and ring shadow optical functions.
     */
    private const val APPLE_GLASS_EDGE_HELPERS = """
float2 agSafeNormal(float2 v) {
    return v / max(length(v), 0.000001);
}

float3 agRoundedField(float2 pt, float2 halfExtent, float2 radii, float normalMix) {
    if (min(abs(radii.x), abs(radii.y)) <= 0.000001) {
        float2 edge = abs(pt) - halfExtent;
        float2 signs = float2(pt.x < 0.0 ? -1.0 : 1.0, pt.y < 0.0 ? -1.0 : 1.0);
        float2 normal = signs * (edge.x > edge.y ? float2(1.0, 0.0) : float2(0.0, 1.0));
        float2 oval = agSafeNormal(float2(pt.x, pt.y * halfExtent.x / max(halfExtent.y, 0.000001)));
        return float3(max(edge.x, edge.y), agSafeNormal(mix(normal, oval, normalMix)));
    }
    float2 r = max(abs(radii), float2(0.001, 0.001));
    float radius = min(r.x, r.y);
    float2 inverseAxis = radius / r;
    float2 local = pt * inverseAxis;
    float2 extent = halfExtent * inverseAxis;

    float expandedRadius = radius * 1.5286649465560913;
    float2 curvature = clamp(2.8915570351735034 -
        1.4457785175867517 * (extent * 2.0) / expandedRadius, 0.0, 1.0);
    float baseRadius = mix(expandedRadius, radius, max(curvature.x, curvature.y));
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
    float corrected = mix(mix(raw, alternate, curvature.x), mix(raw, alternate, curvature.y), weight);
    float dist = interior + expandedRadius * (corrected - 1.0);

    float2 positiveNormal = agSafeNormal(max(circle, 0.0));
    if (positiveNormal.x + positiveNormal.y <= 0.0) {
        positiveNormal = circle.x > circle.y ? float2(1.0, 0.0) : float2(0.0, 1.0);
    }
    float2 normal = positiveNormal * float2(local.x < 0.0 ? -1.0 : 1.0, local.y < 0.0 ? -1.0 : 1.0);
    float2 oval = agSafeNormal(float2(local.x, local.y * extent.x / max(extent.y, 0.000001)));
    normal = agSafeNormal(mix(normal, oval, normalMix));
    return float3(dist, normal * inverseAxis);
}

float agGaussianTail(float value) {
    float x = clamp(value, -2.0, 2.0);
    float q = x * x;
    return (((0.00295448 * q - 0.03445430) * q + 0.168213) * q - 0.560546) * x + 0.5;
}

float agHighlightStrip(float depth, float height, float curvature, float aa) {
    float u = clamp(depth / max(height, 0.000001), 0.0, 1.0);
    float profile = mix(u < 1.0 ? 1.0 : 0.0, 1.0 - u, curvature);
    return profile * clamp(depth / aa + 0.5, 0.0, 1.0)
        * clamp((height - depth) / aa + 0.5, 0.0, 1.0);
}

float agHighlightAngular(float alignment, float threshold) {
    return clamp((alignment - threshold) / max(1.0 - threshold, 0.000001), 0.0, 1.0);
}

float agHighlightBias(float coverage, float bias) {
    return coverage / max(1.0 + bias * (1.0 - coverage), 0.000001);
}

float agGlassShapeCoverage(float3 field, float shapeAlpha) {
    float aa = max(abs(field.y) + abs(field.z), 0.0001);
    return clamp(0.5 - field.x / aa, 0.0, 1.0) * shapeAlpha;
}

float agGlassStrokeKeyFill(float3 field, float density, float shapeAlpha, float threshold) {
    float aa = max(abs(field.y) + abs(field.z), 0.0001);
    float coverage = agGlassShapeCoverage(field, shapeAlpha);
    float height = 0.5333333333333333 * density;
    float strip = (1.0 - coverage) * clamp((height - field.x) / aa + 0.5, 0.0, 1.0) * shapeAlpha;
    float key = strip * agHighlightAngular(field.y, threshold);
    float fill = strip * agHighlightAngular(-field.y, threshold);
    return agHighlightBias(key, 0.5) + agHighlightBias(fill, 0.5);
}

float agGlassRingCoverage(float shiftedDistance, float coverage, float density, float clearFrac) {
    float a = shiftedDistance / (5.0 * density) * 0.7071067811865476;
    float b = (shiftedDistance + 4.0 * density) / (5.0 * density) * 0.7071067811865476;
    return clamp(agGaussianTail(a) - agGaussianTail(b), 0.0, 1.0)
        * 0.06 * (1.0 - clearFrac) * coverage;
}

float agCasdfHighlightCoverage(float signedDistance, float2 gradient,
    float height, float angle, float curvature) {
    float depth = -signedDistance;
    if (depth < -5.0) return 0.0;
    float2 normal = normalize(gradient);
    float aa = max(abs(normal.x) + abs(normal.y), 0.0001);
    float alignment = dot(normal, float2(sin(angle), -cos(angle)));
    float direct = agHighlightStrip(depth, height, curvature, aa);
    float diffuse = agHighlightStrip(depth, height * 8.0, 1.0, aa);
    float spread = cos(1.3962634015954636);
    float diffuseSpread = cos(1.3962634015954636 * 0.65);
    float key = direct * agHighlightAngular(alignment, spread);
    float fill = direct * agHighlightAngular(-alignment, spread);
    float diffuseKey = diffuse * agHighlightAngular(alignment, diffuseSpread);
    float diffuseFill = diffuse * agHighlightAngular(-alignment, diffuseSpread);
    return key + fill + agHighlightBias(diffuseKey, 11.333333333333334)
        + agHighlightBias(diffuseFill, 11.333333333333334);
}

float4 agGlassBackgroundCompletion(float4 coveredFace, float3 original, float3 originalFace,
    float keyFill, float faceOpacity, float colorBias) {
    if (keyFill <= 0.000001) return coveredFace;
    float alpha = coveredFace.a;
    float3 color = coveredFace.rgb;
    if (alpha < 1.0) {
        float3 corrected = colorBias < 0.0 ? min(originalFace, original) : max(originalFace, original);
        float3 completion = mix(original, corrected, faceOpacity * keyFill);
        color += (1.0 - alpha) * completion;
    }
    color *= 1.0 + colorBias * keyFill * (3.0 - 2.0 * color);
    float extendedAlpha = alpha + (1.0 - alpha) * keyFill;
    if (alpha < 1.0) color -= (1.0 - extendedAlpha) * original;
    return float4(color, extendedAlpha);
}

float4 agVibrantColorMatrix(float4 mask, float4 sampledBackdrop) {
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
"""

    private const val SDF = """
float radiusAt(float2 centered, float4 radii) {
    if (centered.x >= 0.0) {
        return (centered.y <= 0.0) ? radii.y : radii.z;
    } else {
        return (centered.y <= 0.0) ? radii.x : radii.w;
    }
}
float sdRoundedRect(float2 coord, float2 halfSize, float radius) {
    float2 cornerCoord = abs(coord) - (halfSize - float2(radius));
    float outside = length(max(cornerCoord, float2(0.0))) - radius;
    float inside = min(max(cornerCoord.x, cornerCoord.y), 0.0);
    return outside + inside;
}
float2 gradSdRoundedRect(float2 coord, float2 halfSize, float radius) {
    float2 cornerCoord = abs(coord) - (halfSize - float2(radius));
    if (cornerCoord.x >= 0.0 || cornerCoord.y >= 0.0) {
        float2 clamped = max(cornerCoord, float2(0.0));
        float len = length(clamped);
        return (len > 0.0001) ? sign(coord) * (clamped / len) : float2(0.0);
    }
    float gradX = step(cornerCoord.y, cornerCoord.x);
    return sign(coord) * float2(gradX, 1.0 - gradX);
}
float circleMap(float x) {
    float clamped = clamp(x, 0.0, 1.0);
    return 1.0 - sqrt(max(1.0 - clamped * clamped, 0.0));
}
"""

    /**
     * Outer rim magnifying refraction lens (`ROUNDED_RECT_REFRACTION_SHADER`).
     */
    val LENS_SHADER: String = """
uniform shader content;
uniform float2 size;
uniform float2 offset;
uniform float4 cornerRadii;
uniform float refractionHeight;
uniform float refractionAmount;
uniform float depthEffect;
$APPLE_GLASS_EDGE_HELPERS
$SDF
half4 main(float2 coord) {
    float2 halfSize = max(size * 0.5, float2(0.5));
    float2 centeredCoord = (coord + offset) - halfSize;
    float radius = min(radiusAt(centeredCoord, cornerRadii), min(halfSize.x, halfSize.y));
    // AppleGlass-17 corner field (same field as the edge pass): full-radius capsules collapse to true circles.
    float3 cornerField = agRoundedField(centeredCoord, halfSize, float2(radius), 0.0);
    float sd = cornerField.x;
    if (-sd >= refractionHeight) return content.eval(coord);
    sd = min(sd, 0.0);
    float d = circleMap(1.0 - -sd / max(refractionHeight, 0.001)) * refractionAmount;
    float2 baseGrad = cornerField.yz;
    float cLen = length(centeredCoord);
    float2 centerDir = (cLen > 0.001) ? (centeredCoord / cLen) : float2(0.0);
    float2 combinedGrad = baseGrad + depthEffect * centerDir;
    float gLen = length(combinedGrad);
    float2 grad = (gLen > 0.001) ? (combinedGrad / gLen) : float2(0.0);
    return content.eval(coord + d * grad);
}
"""

    /**
     * Active floating pill 7-band chromatic dispersion lens (`ROUNDED_RECT_DISPERSION_SHADER`).
     */
    val DISPERSION_SHADER: String = """
uniform shader content;
uniform float2 size;
uniform float2 offset;
uniform float4 cornerRadii;
uniform float refractionHeight;
uniform float refractionAmount;
uniform float depthEffect;
uniform float chromaticAberration;
$APPLE_GLASS_EDGE_HELPERS
$SDF
half4 main(float2 coord) {
    float2 halfSize = max(size * 0.5, float2(0.5));
    float2 centeredCoord = (coord + offset) - halfSize;
    float radius = min(radiusAt(centeredCoord, cornerRadii), min(halfSize.x, halfSize.y));
    // AppleGlass-17 corner field (same field as the edge pass): full-radius capsules collapse to true circles.
    float3 cornerField = agRoundedField(centeredCoord, halfSize, float2(radius), 0.0);
    float sd = cornerField.x;
    if (-sd >= refractionHeight) return content.eval(coord);
    sd = min(sd, 0.0);
    float d = circleMap(1.0 - -sd / max(refractionHeight, 0.001)) * refractionAmount;
    float2 baseGrad = cornerField.yz;
    float cLen = length(centeredCoord);
    float2 centerDir = (cLen > 0.001) ? (centeredCoord / cLen) : float2(0.0);
    float2 combinedGrad = baseGrad + depthEffect * centerDir;
    float gLen = length(combinedGrad);
    float2 grad = (gLen > 0.001) ? (combinedGrad / gLen) : float2(0.0);
    float2 refractedCoord = coord + d * grad;
    float dispersionIntensity = chromaticAberration *
        ((centeredCoord.x * centeredCoord.y) / max(halfSize.x * halfSize.y, 1.0));
    float2 dispersedCoord = d * grad * dispersionIntensity;
    half4 color = half4(0.0);
    half4 red = content.eval(refractedCoord + dispersedCoord);
    color.r += red.r / 3.5;
    color.a += red.a / 7.0;
    half4 orange = content.eval(refractedCoord + dispersedCoord * (2.0 / 3.0));
    color.r += orange.r / 3.5;
    color.g += orange.g / 7.0;
    color.a += orange.a / 7.0;
    half4 yellow = content.eval(refractedCoord + dispersedCoord * (1.0 / 3.0));
    color.r += yellow.r / 3.5;
    color.g += yellow.g / 3.5;
    color.a += yellow.a / 7.0;
    half4 green = content.eval(refractedCoord);
    color.g += green.g / 3.5;
    color.a += green.a / 7.0;
    half4 cyan = content.eval(refractedCoord - dispersedCoord * (1.0 / 3.0));
    color.g += cyan.g / 3.5;
    color.b += cyan.b / 3.0;
    color.a += cyan.a / 7.0;
    half4 blue = content.eval(refractedCoord - dispersedCoord * (2.0 / 3.0));
    color.b += blue.b / 3.0;
    color.a += blue.a / 7.0;
    half4 purple = content.eval(refractedCoord - dispersedCoord);
    color.r += purple.r / 7.0;
    color.b += purple.b / 3.0;
    color.a += purple.a / 7.0;
    return color;
}
"""

    /**
     * Dual-peak moving specular highlight along an arbitrary stroked squircle `Path`
     * (`BLOOM_STROKE_DUAL_SHADER`).
     */
    val BLOOM_STROKE_SHADER: String = """
uniform float2 halfView;
uniform float highlightAlpha;
uniform float4 strokeColor;
uniform float strokeAlphaMul;
uniform float3 lightDir1;
uniform float4 lightColor1;
uniform float lightIntensity1;
uniform float3 lightDir2;
uniform float4 lightColor2;
uniform float lightIntensity2;

half4 main(float2 fragCoord) {
    float2 delta = fragCoord - halfView;
    float dLen = max(length(delta), 0.001);
    float2 n = delta / dLen;
    half3 rgb = half3(strokeColor.rgb) * half(strokeAlphaMul);
    float2 ld1 = lightDir1.xy;
    float ld1Len = max(length(ld1), 0.001);
    float l1 = dot(n, ld1 / ld1Len);
    rgb += half(l1 * l1 * lightIntensity1) * half3(lightColor1.rgb);
    float2 ld2 = lightDir2.xy;
    float ld2Len = max(length(ld2), 0.001);
    float l2 = dot(n, ld2 / ld2Len);
    rgb += half(l2 * l2 * lightIntensity2) * half3(lightColor2.rgb);
    float a = clamp(highlightAlpha, 0.0, 1.0);
    return half4(clamp(rgb * half(a), half3(0.0), half3(1.0)), half(a));
}
"""

    /**
     * Per-element adaptive contrast ink shader for non-accent text & icons inside liquid glass.
     *
     * Samples a 9-tap disc over the element's backdrop footprint, composites the enclosing glass
     * layer's own translucent tint (`glassTint`), computes perceptual WCAG luminance, and outputs
     * uniform high-contrast near-black (`#0F0F0F`) or crisp white (`#FAFAFA`). Intended to be
     * masked by glyph alpha via `BlendMode.DstIn`.
     *
     * Unrolled 9 taps (no loops) for clean compilation on both Android AGSL and Desktop/Windows SkSL.
     */
    val AUTO_CONTRAST_SHADER: String = """
uniform shader content;
uniform float2 sampleOrigin;
uniform float2 sampleSize;
uniform float2 texMax;
uniform float4 glassTint;
uniform float contrastAlpha;
uniform float isDarkMode;
uniform float perPixel;

float3 sampleRgb(float2 uv) {
    float2 clamped = clamp(uv, float2(0.5), texMax);
    half4 s = content.eval(clamped);
    float a = float(s.a);
    return (a > 0.001) ? (float3(s.rgb) / a) : float3(0.5);
}

half4 main(float2 coord) {
    float2 center = mix(sampleOrigin + sampleSize * 0.5, coord, perPixel);
    float scale = mix(1.0, 0.16, perPixel);
    float2 rx = float2(max(sampleSize.x * 0.34, 10.0) * scale, 0.0);
    float2 ry = float2(0.0, max(sampleSize.y * 0.34, 10.0) * scale);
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

    float3 effective = mix(bg, glassTint.rgb, clamp(glassTint.a, 0.0, 1.0));
    // True WCAG linear-light relative luminance.
    float3 lin = pow(max(effective, float3(0.0)), float3(2.2));
    float lum = dot(lin, float3(0.2126, 0.7152, 0.0722));
    // Theme-mode-aware threshold calibrated for airy 24% liquid glass tint:
    // - Light mode: crisp equal-contrast midpoint (L ~ 0.175); dark cards stay cleanly white.
    // - Dark mode: mild white preference over dark & mid-tones (L < 0.24), flipping to crisp black when bright glare shines through.
    float lowEdge = mix(0.16, 0.22, isDarkMode);
    float highEdge = mix(0.19, 0.26, isDarkMode);
    float isLightBg = smoothstep(lowEdge, highEdge, lum);
    float3 ink = mix(float3(0.99), float3(0.05), isLightBg);
    float a = clamp(contrastAlpha, 0.0, 1.0);
    return half4(half3(ink * a), half(a));
}
"""

    /**
     * GPU polynomial `smin` metaball fusion shader for `GlassEffectContainer` (up to 8 capsules/rrects).
     *
     * Mirrors SwiftUI 27's `GlassEffectContainer(spacing:)` and Windows `glass-win` HLSL fusion core:
     * merges nearby rounded-rect/capsule SDFs smoothly, applies rim magnifying refraction over the
     * unified blurred backdrop, tints with LiquidTab's clean translucent veil, and renders pure `0°`
     * vertical dual-peak specular rim highlights along the fused silhouette.
     *
     * Unrolled for rock-solid compilation on both Android AGSL and Desktop/Windows SkSL.
     */
    val META_FUSION_SHADER: String = """
uniform shader content;
uniform float2 containerSize;
uniform float smoothK;
uniform float count;
uniform float4 rect0;
uniform float4 rect1;
uniform float4 rect2;
uniform float4 rect3;
uniform float4 rect4;
uniform float4 rect5;
uniform float4 rect6;
uniform float4 rect7;
uniform float4 radii03;
uniform float4 radii47;
uniform float4 tintColor;
uniform float refractionHeight;
uniform float refractionAmount;
uniform float highlightStrength;
uniform float isDarkMode;
$APPLE_GLASS_EDGE_HELPERS

float smin(float a, float b, float k) {
    float kk = max(k, 0.001);
    float h = max(kk - abs(a - b), 0.0) / kk;
    return min(a, b) - h * h * kk * 0.25;
}

float sdCap(float2 p, float4 r, float rad) {
    float2 hs = max(r.zw * 0.5, float2(0.5));
    float cr = min(rad, min(hs.x, hs.y));
    float2 q = abs(p - (r.xy + hs)) - (hs - float2(cr));
    return length(max(q, float2(0.0))) + min(max(q.x, q.y), 0.0) - cr;
}

float sceneSdf(float2 p) {
    float d = 1e6;
    if (count > 0.5) d = sdCap(p, rect0, radii03.x);
    if (count > 1.5) d = smin(d, sdCap(p, rect1, radii03.y), smoothK);
    if (count > 2.5) d = smin(d, sdCap(p, rect2, radii03.z), smoothK);
    if (count > 3.5) d = smin(d, sdCap(p, rect3, radii03.w), smoothK);
    if (count > 4.5) d = smin(d, sdCap(p, rect4, radii47.x), smoothK);
    if (count > 5.5) d = smin(d, sdCap(p, rect5, radii47.y), smoothK);
    if (count > 6.5) d = smin(d, sdCap(p, rect6, radii47.z), smoothK);
    if (count > 7.5) d = smin(d, sdCap(p, rect7, radii47.w), smoothK);
    return d;
}

half4 main(float2 coord) {
    float d = sceneSdf(coord);
    float coverage = clamp(0.5 - d, 0.0, 1.0);
    if (coverage <= 0.001) {
        return half4(0.0);
    }

    float eps = 1.0;
    float2 n = float2(
        sceneSdf(coord + float2(eps, 0.0)) - sceneSdf(coord - float2(eps, 0.0)),
        sceneSdf(coord + float2(0.0, eps)) - sceneSdf(coord - float2(0.0, eps))
    );
    float nLen = length(n);
    n = (nLen > 0.0001) ? (n / nLen) : float2(0.0, -1.0);

    float rimT = clamp(1.0 - max(-d, 0.0) / max(refractionHeight, 1.0), 0.0, 1.0);
    float lens = (1.0 - sqrt(max(1.0 - rimT * rimT, 0.0))) * refractionAmount;
    float2 sampleUv = clamp(coord - n * lens, float2(0.5), max(containerSize - float2(0.5), float2(0.5)));
    half4 bg = content.eval(sampleUv);
    float bgA = float(bg.a);
    float3 bgRgb = (bgA > 0.001) ? (float3(bg.rgb) / bgA) : float3(0.5);

    // Subtle crisp glass veil matching LiquidTab.
    float3 tinted = mix(bgRgb, tintColor.rgb, clamp(tintColor.a, 0.0, 1.0));

    // Verbatim AppleGlass-17 highlight (高光) + side-darkening (两侧黑线) + ring shadow!
    float density = 2.6;
    float3 field = float3(d, n);
    float angle = mix(1.8500490071139892, 1.3089969389957472, isDarkMode);
    float keyThreshold = cos(angle);
    float edgeAlpha = highlightStrength;
    float ring = 0.0;
    if (d >= -36.0 * density && edgeAlpha > 0.001) {
        float dShifted = sceneSdf(coord - float2(0.0, 8.0 * density));
        ring = agGlassRingCoverage(dShifted, 1.0, density, 0.0) * edgeAlpha;
    }
    float key = (d >= -0.5333333333333333 * density - 1.0 && edgeAlpha > 0.001)
        ? agGlassStrokeKeyFill(float3(-d, n), density, 1.0, keyThreshold) * edgeAlpha
        : 0.0;
    float highlightMask = (edgeAlpha > 0.001 && -d < 8.0 * density + 1.0)
        ? agCasdfHighlightCoverage(d, n, density, 0.0, 0.75) * edgeAlpha
        : 0.0;

    float4 covered = float4(tinted, 1.0);
    covered.rgb *= (1.0 - ring);
    covered.a = covered.a * (1.0 - ring) + ring;
    float4 completed = agGlassBackgroundCompletion(covered, bgRgb, bgRgb, key, 1.0, -0.3);
    if (highlightMask > 0.0) {
        float4 actual = float4(completed.rgb + (1.0 - completed.a) * bgRgb, 1.0);
        float4 light = agVibrantColorMatrix(float4(0.0, 0.0, 0.0, highlightMask), actual);
        completed = light + completed * (1.0 - light.a);
    }
    // Crisp dark side-lines (两侧黑线) right on the inner border rim for tactile thickness.
    float sideMask = smoothstep(keyThreshold, 1.0, abs(n.x));
    float borderLine = exp(-abs(d + 0.55) / 0.85) * sideMask * mix(0.28, 0.42, isDarkMode) * edgeAlpha;
    float3 outRgb = clamp(completed.rgb + (1.0 - completed.a) * bgRgb, float3(0.0), float3(1.0)) * (1.0 - borderLine);
    return half4(half3(outRgb * coverage), half(coverage));
}
"""

    /**
     * Full verbatim `AppleGlass-17` post-processing shader for `BackdropEffectScope`
     * (applies exact `nativeGlassRoundedField` + side-darkening `colorBias = -0.3` + ring shadow +
     * `nativeCasdfHighlightCoverage` + `nativeVibrantColorMatrix` to EVERY Liquid Glass surface).
     */
    val APPLE_GLASS_EDGE_SHADER: String = """
uniform shader content;
uniform float2 size;
uniform float2 offset;
uniform float4 cornerRadii;
uniform float density;
uniform float edgeAlpha;
uniform float isDarkMode;
$APPLE_GLASS_EDGE_HELPERS
float radiusAt(float2 p) {
    return (p.y < size.y * 0.5)
        ? ((p.x < size.x * 0.5) ? cornerRadii.x : cornerRadii.y)
        : ((p.x < size.x * 0.5) ? cornerRadii.w : cornerRadii.z);
}
half4 main(float2 coord) {
    float2 p = coord + offset;
    float2 halfExtent = max(size * 0.5, float2(0.5));
    float r = min(radiusAt(p), min(halfExtent.x, halfExtent.y));
    float3 field = agRoundedField(p - halfExtent, halfExtent, float2(r), 0.0);

    half4 src = content.eval(coord);
    float srcA = float(src.a);
    float3 original = (srcA > 0.0001) ? (float3(src.rgb) / srcA) : float3(0.5);

    if (edgeAlpha <= 0.001) return src;
    float dens = max(density, 1.0);
    float angle = mix(1.8500490071139892, 1.3089969389957472, isDarkMode);
    float keyThreshold = cos(angle);

    float ring = 0.0;
    if (field.x >= -36.0 * dens) {
        float2 pShift = p - float2(0.0, 8.0 * dens);
        float rShift = min(radiusAt(pShift), min(halfExtent.x, halfExtent.y));
        float3 shifted = agRoundedField(pShift - halfExtent, halfExtent, float2(rShift), 0.0);
        ring = agGlassRingCoverage(shifted.x, 1.0, dens, 0.0) * edgeAlpha;
    }

    float key = (field.x >= -0.5333333333333333 * dens - 1.0)
        ? agGlassStrokeKeyFill(float3(-field.x, field.yz), dens, 1.0, keyThreshold) * edgeAlpha
        : 0.0;

    float highlightMask = (-field.x < 8.0 * dens + 1.0)
        ? agCasdfHighlightCoverage(field.x, field.yz, dens, 0.0, 0.75) * edgeAlpha
        : 0.0;

    float4 covered = float4(original, 1.0);
    covered.rgb *= (1.0 - ring);
    covered.a = covered.a * (1.0 - ring) + ring;
    float4 completed = agGlassBackgroundCompletion(covered, original, original, key, 1.0, -0.3);
    if (highlightMask > 0.0) {
        float4 actual = float4(completed.rgb + (1.0 - completed.a) * original, 1.0);
        float4 light = agVibrantColorMatrix(float4(0.0, 0.0, 0.0, highlightMask), actual);
        completed = light + completed * (1.0 - light.a);
    }

    // Crisp AppleGlass-17 inner side dark lines (两侧黑线) along left/right curvature.
    float sideMask = smoothstep(keyThreshold, 1.0, abs(field.y));
    float sideDark = exp(-abs(field.x + 0.55) / (0.45 * dens)) * sideMask * mix(0.28, 0.44, isDarkMode) * edgeAlpha;
    float3 resolved = clamp(completed.rgb + (1.0 - completed.a) * original, float3(0.0), float3(1.0)) * (1.0 - sideDark);
    return half4(half3(resolved * srcA), half(srcA));
}
"""

    /**
     * Standalone overlay version of `AppleGlass-17` highlight (高光) + side dark lines (两侧黑线)
     * used by `drawLiquidBloomStroke` so fallback/unbacked glass surfaces match identically.
     */
    val APPLE_GLASS_EDGE_OVERLAY_SHADER: String = """
uniform float2 size;
uniform float4 cornerRadii;
uniform float density;
uniform float edgeAlpha;
uniform float isDarkMode;
$APPLE_GLASS_EDGE_HELPERS
float radiusAt(float2 p) {
    return (p.y < size.y * 0.5)
        ? ((p.x < size.x * 0.5) ? cornerRadii.x : cornerRadii.y)
        : ((p.x < size.x * 0.5) ? cornerRadii.w : cornerRadii.z);
}
half4 main(float2 coord) {
    if (edgeAlpha <= 0.001) return half4(0.0);
    float2 halfExtent = max(size * 0.5, float2(0.5));
    float r = min(radiusAt(coord), min(halfExtent.x, halfExtent.y));
    float3 field = agRoundedField(coord - halfExtent, halfExtent, float2(r), 0.0);
    float dens = max(density, 1.0);
    float shapeCov = agGlassShapeCoverage(field, 1.0);
    float angle = mix(1.8500490071139892, 1.3089969389957472, isDarkMode);
    float keyThreshold = cos(angle);

    // AppleGlass-17 side dark line (两侧黑线) + subtle ring shadow.
    float key = (field.x >= -0.5333333333333333 * dens - 1.0)
        ? agGlassStrokeKeyFill(float3(-field.x, field.yz), dens, 1.0, keyThreshold) * edgeAlpha
        : 0.0;
    float sideMask = smoothstep(keyThreshold, 1.0, abs(field.y));
    float innerSideDark = exp(-abs(field.x + 0.55) / (0.48 * dens)) * sideMask * mix(0.26, 0.42, isDarkMode) * edgeAlpha * shapeCov;
    float darkA = clamp(key * mix(0.28, 0.40, isDarkMode) + innerSideDark, 0.0, 0.72);

    // AppleGlass-17 top & bottom specular highlight (高光).
    float hl = (-field.x < 8.0 * dens + 1.0)
        ? agCasdfHighlightCoverage(field.x, field.yz, dens, 0.0, 0.75) * edgeAlpha * shapeCov
        : 0.0;
    float lightA = clamp(hl * mix(0.55, 0.42, isDarkMode), 0.0, 0.90);

    float outA = clamp(lightA + darkA * (1.0 - lightA), 0.0, 1.0);
    float3 outRgb = (outA > 0.0001) ? float3(lightA / outA) : float3(0.0);
    return half4(half3(outRgb * outA), half(outA));
}
"""

    /**
     * Sources a translucent tint veil over the processed backdrop (premultiplied `SrcOver`).
     *
     * The veil is baked into the backdrop effect chain instead of being painted on top of the
     * composable's content, so dialogs, sheets and panels never dim or tint their own children.
     */
    val TINT_OVERLAY_SHADER: String = """
uniform shader content;
uniform float4 tintColor;
half4 main(float2 coord) {
    half4 src = content.eval(coord);
    float a = clamp(tintColor.a, 0.0, 1.0);
    float outA = a + float(src.a) * (1.0 - a);
    float3 outRgb = tintColor.rgb * a + float3(src.rgb) * (1.0 - a);
    return half4(half3(outRgb), half(outA));
}
"""
}
