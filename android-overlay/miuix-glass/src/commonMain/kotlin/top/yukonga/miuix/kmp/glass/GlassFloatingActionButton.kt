// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.material.GlassShadow
import top.yukonga.miuix.kmp.material.GlassShadows
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.theme.LocalContentColor
import top.yukonga.miuix.kmp.theme.MiuixTheme

/** Default values for [GlassFloatingActionButton]. */
object GlassFloatingActionButtonDefaults {

    /** Diameter of the glass floating action button. */
    val Size: Dp = 56.dp

    /** LiquidTab prominent tinted glass material for primary floating actions. */
    @Composable
    fun material(): LiquidGlass {
        val base = GlassTopAppBarDefaults.buttonMaterial()
        val primary = MiuixTheme.colorScheme.primary
        return remember(base, primary) {
            base.tint(primary.copy(alpha = 0.86f))
        }
    }

    /** Primary colour fill when backdrop rendering is unavailable. */
    @Composable
    @ReadOnlyComposable
    fun fill(): Color = MiuixTheme.colorScheme.primary
}

/**
 * A round, primary-tinted glass floating action button that scales down on press.
 *
 * @param onClick Called when the button is tapped.
 * @param modifier Modifier applied to the button.
 * @param backdrop Optional backdrop sampled behind the button; `null` uses [fill].
 * @param surfaceAlpha Opacity multiplier for the glass colour layers and stroke.
 * @param style Glass style forwarded to the renderer.
 * @param material Glass material applied when [backdrop] is provided.
 * @param size Button diameter.
 * @param shape Button silhouette.
 * @param fill Fallback fill colour when backdrop rendering is unavailable.
 * @param shadow Shadow beneath the button; `null` disables it.
 * @param content Button content.
 */
@Composable
fun GlassFloatingActionButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = null,
    surfaceAlpha: Float = 1f,
    material: LiquidGlass = GlassFloatingActionButtonDefaults.material(),
    size: Dp = GlassFloatingActionButtonDefaults.Size,
    shape: LiquidSquircleShape = remember(size) { LiquidSquircleShape(size / 2) },
    fill: Color = GlassFloatingActionButtonDefaults.fill(),
    shadow: GlassShadow? = GlassShadows.Regular,
    content: @Composable () -> Unit,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val pressProgress by rememberGlassPressProgress(interactionSource = interactionSource)
    GlassButtonSurface(
        backdrop = backdrop,
        surfaceAlpha = surfaceAlpha,
        material = material,
        shape = shape,
        size = size,
        fill = fill,
        shadow = shadow,
        interactionSource = interactionSource,
        pressScaleDepth = 0f,
        modifier = modifier
            .semantics { role = Role.Button }
            .clickable(
                interactionSource = interactionSource,
                indication = null,
                onClick = onClick,
            )
            .graphicsLayer {
                val scale = 1f - 0.10f * pressProgress
                scaleX = scale
                scaleY = scale
            },
        content = {
            CompositionLocalProvider(LocalContentColor provides MiuixTheme.colorScheme.onPrimary) {
                content()
            }
        },
    )
}
