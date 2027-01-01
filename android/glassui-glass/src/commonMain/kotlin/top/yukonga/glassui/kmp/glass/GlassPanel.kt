// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.material.GlassShadow
import top.yukonga.glassui.kmp.material.GlassShadows
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalGlassClarity
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.material.resolveForEnvironment
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * Applies a Liquid Glass surface and ambient shadow automatically sampling the enclosing
 * [GlassEffectContainer] or [GlassScene] backdrop.
 */
fun Modifier.glassPanel(
    shape: Shape,
    glass: LiquidGlass = LiquidGlass.Regular,
    alpha: Float = 1f,
    shadow: GlassShadow? = GlassShadows.Regular,
    shading: Boolean = true,
    minBlurRadius: Dp = 0.dp,
    fallback: Modifier? = null,
): Modifier = composed {
    val autoBackdrop = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current
    glassPanel(
        backdrop = autoBackdrop,
        shape = shape,
        glass = glass,
        alpha = alpha,
        shadow = shadow,
        shading = shading,
        minBlurRadius = minBlurRadius,
        fallback = fallback,
    )
}

/**
 * Applies a Liquid Glass surface and ambient shadow over [backdrop].
 *
 * When no backdrop/runtime shader is available, or when Reduce Transparency is enabled,
 * the surface falls back to the same solid matte used by `Modifier.glassEffect`.
 */
fun Modifier.glassPanel(
    backdrop: Backdrop?,
    shape: Shape,
    glass: LiquidGlass = LiquidGlass.Regular,
    alpha: Float = 1f,
    shadow: GlassShadow? = GlassShadows.Regular,
    shading: Boolean = true,
    minBlurRadius: Dp = 0.dp,
    fallback: Modifier? = null,
): Modifier = composed {
    if (glass.isIdentity) return@composed this
    val clarity = LocalGlassClarity.current
    val reduceTransparency = LocalReduceTransparency.current
    val appearsActive = LocalAppearsActive.current
    val isDark = isGlassDarkTheme()
    val resolved = remember(glass, clarity, reduceTransparency, appearsActive, isDark) {
        glass.resolveForEnvironment(isDark, clarity, appearsActive, reduceTransparency)
    }
    if (backdrop == null || !isRuntimeShaderSupported() || resolved.isSolidFallback) {
        val fill = if (resolved.isSolidFallback) {
            if (resolved.tintColor != Color.Unspecified) resolved.tintColor.copy(alpha = 1f)
            else if (isDark) Color(0xFF2C2C2E)
            else Color(0xFFE5E5EA)
        } else if (resolved.tintColor != Color.Unspecified) {
            resolved.tintColor.copy(alpha = (resolved.tintColor.alpha * alpha).coerceIn(0f, 1f))
        } else {
            GlassTheme.colorScheme.surfaceContainerHigh.copy(alpha = alpha.coerceIn(0f, 1f))
        }
        var result = this
            .graphicsLayer { this.alpha = alpha }
            .glassShadow(shape, if (resolved.isSolidFallback) null else shadow)
        result = if (resolved.isSolidFallback || fallback == null) {
            // Background-only fill: never clip the host's children (press swell, shadows).
            result.glassBackgroundFill(shape, fill)
        } else {
            result.then(fallback)
        }
        if (resolved.strokeEnabled) {
            // Even without a backdrop, glass keeps the mandatory AppleGlass-17 edge.
            result = result.glassFallbackEdge(shape, isDark, resolved.highlightFactor * alpha.coerceIn(0f, 1f))
        }
        result
    } else {
        this
            .glassShadow(shape, shadow, alpha)
            .glass(
                backdrop = backdrop,
                shape = shape,
                glass = glass,
                alpha = alpha,
                shading = shading,
                minBlurRadius = minBlurRadius,
            )
    }
}
