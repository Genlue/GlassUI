// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass.internal

/**
 * Cache key for the LiquidTab translucent surface tint shader.
 *
 * Miuix's original HyperOS frosted glass shader (`MiuixGlass` with Vogel-spiral wide blur,
 * `kShadowTint` violet shadow compression, cubic luminance curve, and 3-layer milky blend stack)
 * has been removed in favor of LiquidTab's clear optical pipeline in [LiquidTabShaders].
 */
internal const val GLASS_COLOR_BLEND_SHADER_KEY = "LiquidTabTint"

/**
 * Minimal clean single-layer translucent tint shader (`SrcOver` compositing of up to 3 optional
 * tint layers), keeping liquid backdrop vibrancy and refraction crystal clear.
 */
internal val GLASS_COLOR_BLEND_SHADER: String = """
uniform shader child;
uniform float4 in_blend0;
uniform float4 in_blend1;
uniform float4 in_blend2;
uniform float4 in_blendMode;

float3 compositeSrcOver(float3 dst, float4 src) {
    return mix(dst, src.rgb, clamp(src.a, 0.0, 1.0));
}

half4 main(float2 coord) {
    half4 src = child.eval(coord);
    float a = float(src.a);
    float3 d = (a > 0.0001) ? (float3(src.rgb) / a) : float3(0.0);
    d = compositeSrcOver(d, in_blend0);
    if (in_blendMode.w > 1.5) d = compositeSrcOver(d, in_blend1);
    if (in_blendMode.w > 2.5) d = compositeSrcOver(d, in_blend2);
    float outA = max(a, clamp(in_blend0.a, 0.0, 1.0));
    if (in_blendMode.w > 1.5) outA = max(outA, clamp(in_blend1.a, 0.0, 1.0));
    if (in_blendMode.w > 2.5) outA = max(outA, clamp(in_blend2.a, 0.0, 1.0));
    return half4(half3(d * outA), half(outA));
}
"""
