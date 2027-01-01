// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.internal.ScrimBackdrop
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalGlassClarity
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.material.resolveForEnvironment
import top.yukonga.glassui.kmp.theme.LocalContentColor

/**
 * Renders a floating Liquid Glass surface whose **composited output** (underlay + optional scrim +
 * blur + refraction + veil + AppleGlass-17 edge) is recorded into a child [Backdrop] and provided
 * to [content] via [LocalGlassEffectContainer], [LocalGlassSceneBackdrop], and
 * [LocalGlassChromeBackdrop].
 *
 * Any glass button, control, or nested overlay placed inside [content] therefore samples the
 * **already-processed lower glass layer** rather than bleeding raw unblurred page content through
 * the modal surface.
 *
 * Self-sampling safety: the surface layer is rendered as a sibling **before** [content] and samples
 * only [backdrop] (never the child [LayerBackdrop]).
 */
@Composable
fun GlassLayeredSurface(
    shape: Shape,
    glass: LiquidGlass,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    scrimColor: Color = Color.Transparent,
    showShadow: Boolean = true,
    containerSpacing: Dp = 12.dp,
    surfaceModifier: Modifier = Modifier,
    contentModifier: Modifier = Modifier,
    content: @Composable BoxScope.(nestedBackdrop: Backdrop?) -> Unit,
) {
    val isDark = isGlassDarkTheme()
    val appearsActive = LocalAppearsActive.current
    val clarity = LocalGlassClarity.current
    val reduceTransparency = LocalReduceTransparency.current
    val currentScrimState = rememberUpdatedState(scrimColor)
    val parentBackdrop = remember(backdrop, scrimColor.alpha > 0f) {
        if (backdrop != null && scrimColor.alpha > 0f) {
            ScrimBackdrop(backdrop, currentScrimState)
        } else {
            backdrop
        }
    }
    val resolvedGlass = remember(glass, isDark, clarity, appearsActive, reduceTransparency) {
        glass.resolveForEnvironment(isDark, clarity, appearsActive, reduceTransparency)
    }

    val recordLayer = parentBackdrop != null && !reduceTransparency && isRuntimeShaderSupported()
    var surfaceCoordinates by remember { mutableStateOf<LayoutCoordinates?>(null) }
    val compositedBackdrop = if (recordLayer) {
        rememberLayerBackdrop(
            onDrawUnderlay = {
                val coords = surfaceCoordinates?.takeIf { it.isAttached } ?: return@rememberLayerBackdrop
                with(parentBackdrop) { drawBackdrop(this@rememberLayerBackdrop, coords) }
            },
        )
    } else {
        null
    }

    val highlightFactor = if (appearsActive) 1f else LiquidGlassTokens.InactiveSpecularFactor
    val nestedBackdrop = compositedBackdrop ?: parentBackdrop
    val nestedContainer = remember(nestedBackdrop, containerSpacing) {
        GlassEffectContainerState(backdrop = nestedBackdrop, spacing = containerSpacing)
    }

    Box(modifier = modifier) {
        // Layer 1 (underneath): dropShadow stays OUTSIDE the captured LayerBackdrop so child glass
        // never samples darkened shadow fringe inside the panel bounds.
        val shadowMod = if (showShadow && !reduceTransparency && !glass.isIdentity) {
            Modifier.dropShadow(
                shape = shape,
                shadow = Shadow(
                    radius = LiquidGlassTokens.ShadowBlurRadius,
                    color = Color.Black,
                    alpha = LiquidGlassTokens.shadowAlpha(isDark) * highlightFactor,
                ),
            )
        } else {
            Modifier
        }
        val surfaceDrawMod = if (reduceTransparency) {
            Modifier
                .clip(shape)
                .background(LiquidGlassTokens.solidFallback(isDark))
        } else if (parentBackdrop == null) {
            // Without a live backdrop to blur: every floating surface falls back to its resolved
            // role tint (the same neutral grey family) instead of a hard-coded card / black slab.
            val roleTint = resolvedGlass.tintColor.takeIf { it != Color.Unspecified }
                ?: LiquidGlassTokens.defaultTint(isDark)
            val minFallbackAlpha = if (glass.role == top.yukonga.glassui.kmp.material.GlassSurfaceRole.Modal) {
                if (isDark) 0.78f else 0.78f
            } else {
                if (isDark) 0.56f else 0.52f
            }
            val fallbackFill = roleTint.copy(alpha = roleTint.alpha.coerceIn(minFallbackAlpha, 0.92f))
            Modifier
                .clip(shape)
                .background(fallbackFill)
                .glassFallbackEdge(shape, isDark, highlightFactor)
        } else {
            Modifier.glassEffect(
                glass = glass,
                shape = shape,
                backdrop = parentBackdrop,
                showShadow = false,
            )
        }
        Box(
            modifier = Modifier
                .matchParentSize()
                .then(shadowMod)
                .then(
                    if (compositedBackdrop != null) {
                        Modifier
                            .onGloballyPositioned { surfaceCoordinates = it }
                            .layerBackdrop(compositedBackdrop)
                    } else {
                        Modifier
                    },
                )
                .then(surfaceDrawMod)
                .then(surfaceModifier),
        )

        // Layer 2 (above): children sample the composited lower glass surface, never the raw page,
        // and automatically inherit WCAG-calibrated chrome ink on floating grey glass.
        val chromeInk = glassOnChromeInk(isDark)
        CompositionLocalProvider(
            LocalGlassEffectContainer provides nestedContainer,
            LocalGlassSceneBackdrop provides nestedBackdrop,
            LocalGlassChromeBackdrop provides nestedBackdrop,
            LocalContentColor provides chromeInk,
        ) {
            Box(modifier = contentModifier) {
                content(nestedBackdrop)
            }
        }
    }
}
