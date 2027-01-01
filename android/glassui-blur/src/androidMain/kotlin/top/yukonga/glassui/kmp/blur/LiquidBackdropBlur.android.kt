// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@file:OptIn(InternalGraphicsResourceApi::class)

package top.yukonga.glassui.kmp.blur

import android.os.Build
import androidx.compose.ui.util.fastCoerceIn
import top.yukonga.glassui.kmp.material.internal.InternalGraphicsResourceApi
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported

/**
 * Android vibrancy + separable AGSL Gaussian blur implementation.
 *
 * Uses `glassui-blur`'s cross-platform AGSL `colorControls` + separable Gaussian `blur` pipeline
 * instead of HWUI's `RenderEffect.createBlurEffect`, which on Adreno 640 / GLES 3.2 (including
 * MuMu API 35) zeroes RGB channels while keeping alpha whenever blur radius > 0.
 *
 * `blurWithFullBackdrop` keeps the blurred backdrop in a single texture so downstream SDF lens
 * refraction and AppleGlass-17 edge shaders always sample consistent coordinates without tiling.
 */
actual fun BackdropEffectScope.liquidVibrancyBlur(
    radiusPx: Float,
    saturation: Float,
) {
    if (!isRuntimeShaderSupported()) return
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
    val clampedRadius = if (radiusPx.isFinite()) radiusPx.coerceIn(0f, 180f) else 0f
    val clampedSat = if (saturation.isFinite()) saturation.coerceIn(0f, 3f) else 1f
    if (clampedRadius <= 0f && clampedSat == 1f) return
    if (clampedSat != 1f) {
        colorControls(brightness = 0f, contrast = 1f, saturation = clampedSat)
    }
    if (clampedRadius > 0f) {
        blurWithFullBackdrop(clampedRadius)
    }
}

actual fun BackdropEffectScope.frostedBackdropBlur(
    radiusDp: Float,
    saturation: Float,
) {
    if (!isRuntimeShaderSupported()) return
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
    val clampedDp = if (radiusDp.isFinite()) radiusDp.fastCoerceIn(0f, BlurDefaults.MaxBlurRadius) else 0f
    val clampedSat = if (saturation.isFinite()) saturation.coerceIn(0f, 3f) else 1f
    if (clampedDp <= 0f && clampedSat == 1f) return
    if (clampedSat != 1f) {
        colorControls(brightness = 0f, contrast = 1f, saturation = clampedSat)
    }
    if (clampedDp > 0f) {
        blur(clampedDp * density)
    }
}
