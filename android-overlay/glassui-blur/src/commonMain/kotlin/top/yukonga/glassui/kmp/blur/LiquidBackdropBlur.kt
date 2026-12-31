// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.blur

/**
 * Applies LiquidTab's crisp vibrancy + Gaussian blur material to this [BackdropEffectScope].
 *
 * - On Android: uses `android.graphics.RenderEffect` with `ColorMatrix.setSaturation` and
 *   `createBlurEffect(..., CLAMP)` at `downscaleFactor = 1f` (zero coarse downscale shimmer),
 *   mirroring LiquidTab's `NativeBackdropBlur.kt`.
 * - On Skiko (Desktop/Windows/iOS/Web): uses `colorControls` + `blur` for consistent clarity.
 *
 * @param radiusPx Gaussian blur radius in pixels (0 disables blur while retaining vibrancy).
 * @param saturation Saturation multiplier (LiquidTab default = 1.5f).
 */
expect fun BackdropEffectScope.liquidVibrancyBlur(
    radiusPx: Float,
    saturation: Float = 1.5f,
)
