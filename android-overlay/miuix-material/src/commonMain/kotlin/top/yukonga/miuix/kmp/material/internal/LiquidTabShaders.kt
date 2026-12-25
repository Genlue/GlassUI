// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.material.internal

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
$SDF
half4 main(float2 coord) {
    float2 halfSize = max(size * 0.5, float2(0.5));
    float2 centeredCoord = (coord + offset) - halfSize;
    float radius = min(radiusAt(centeredCoord, cornerRadii), min(halfSize.x, halfSize.y));
    float sd = sdRoundedRect(centeredCoord, halfSize, radius);
    if (-sd >= refractionHeight) return content.eval(coord);
    sd = min(sd, 0.0);
    float d = circleMap(1.0 - -sd / max(refractionHeight, 0.001)) * refractionAmount;
    float gradRadius = min(radius * 1.5, min(halfSize.x, halfSize.y));
    float2 baseGrad = gradSdRoundedRect(centeredCoord, halfSize, gradRadius);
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
$SDF
half4 main(float2 coord) {
    float2 halfSize = max(size * 0.5, float2(0.5));
    float2 centeredCoord = (coord + offset) - halfSize;
    float radius = min(radiusAt(centeredCoord, cornerRadii), min(halfSize.x, halfSize.y));
    float sd = sdRoundedRect(centeredCoord, halfSize, radius);
    if (-sd >= refractionHeight) return content.eval(coord);
    sd = min(sd, 0.0);
    float d = circleMap(1.0 - -sd / max(refractionHeight, 0.001)) * refractionAmount;
    float gradRadius = min(radius * 1.5, min(halfSize.x, halfSize.y));
    float2 baseGrad = gradSdRoundedRect(centeredCoord, halfSize, gradRadius);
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
}
