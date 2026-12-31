// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.blur

import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported

/**
 * Skiko implementation (Windows/Desktop, iOS, macOS, Web) matching LiquidTab's vibrancy + blur
 * pipeline using `glassui-blur`'s cross-platform SkSL `colorControls` and Gaussian `blur`.
 */
actual fun BackdropEffectScope.liquidVibrancyBlur(
    radiusPx: Float,
    saturation: Float,
) {
    if (!isRuntimeShaderSupported()) return
    if (saturation != 1f) {
        colorControls(brightness = 0f, contrast = 1f, saturation = saturation)
    }
    if (radiusPx > 0f) {
        blur(radiusPx)
    }
}
