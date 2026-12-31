// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.blur

import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.Shape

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

/**
 * Applies a high-resolution uniform frosted backdrop blur suitable for top bars and edge bands.
 *
 * Unlike [textureBlur] (which aggressively downscales large radii to a coarse pyramid grid),
 * this uses Android's native full-resolution `RenderEffect.createBlurEffect` (`downscaleFactor = 1f`)
 * with equivalent sigma (`radiusDp * density * BLUR_RADIUS_TO_SIGMA`), and falls back to the higher-
 * resolution SkSL Gaussian pipeline on Skiko.
 */
expect fun BackdropEffectScope.frostedBackdropBlur(
    radiusDp: Float,
    saturation: Float = 1f,
)

/**
 * Applies [BackdropEffectScope.frostedBackdropBlur] using a value-equal [BackdropPipeline] so
 * unchanged parameters preserve the underlying modifier node across recompositions.
 */
fun Modifier.frostedBackdropBlur(
    backdrop: Backdrop,
    shape: Shape = RectangleShape,
    blurRadius: Float = BlurDefaults.BlurRadius,
    saturation: Float = 1f,
    enabled: Boolean = true,
): Modifier = this.drawBackdrop(
    backdrop = backdrop,
    pipeline = FrostedBackdropBlurPipeline(
        shape = shape,
        blurRadiusDp = blurRadius,
        saturation = saturation,
    ),
    enabled = enabled,
)

private data class FrostedBackdropBlurPipeline(
    override val shape: Shape,
    val blurRadiusDp: Float,
    val saturation: Float,
) : BackdropPipeline {
    override fun configureEffects(scope: BackdropEffectScope) {
        scope.frostedBackdropBlur(
            radiusDp = blurRadiusDp,
            saturation = saturation,
        )
    }
}
