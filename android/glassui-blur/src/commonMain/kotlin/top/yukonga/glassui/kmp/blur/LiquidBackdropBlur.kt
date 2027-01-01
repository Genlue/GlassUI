// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.blur

import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.Shape

/**
 * Applies LiquidTab's crisp vibrancy + Gaussian blur material to this [BackdropEffectScope].
 *
 * Uses `glassui-blur`'s cross-platform AGSL/SkSL `colorControls` and separable Gaussian `blur`
 * pipeline on both Android (API 33+) and Skiko (Desktop/Windows/iOS/Web), keeping a single texture
 * for downstream SDF lens refraction and AppleGlass-17 edge shading.
 *
 * @param radiusPx Gaussian blur radius in pixels (0 disables blur while retaining vibrancy).
 * @param saturation Saturation multiplier (LiquidTab default = 1.5f).
 */
expect fun BackdropEffectScope.liquidVibrancyBlur(
    radiusPx: Float,
    saturation: Float = 1.5f,
)

/**
 * Applies a uniform frosted backdrop blur suitable for top bars and edge bands using the
 * cross-platform AGSL/SkSL Gaussian pipeline.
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
