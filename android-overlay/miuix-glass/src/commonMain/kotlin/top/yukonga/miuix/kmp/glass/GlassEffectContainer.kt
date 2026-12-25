// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.blur.drawBackdrop
import top.yukonga.miuix.kmp.blur.liquidVibrancyBlur
import top.yukonga.miuix.kmp.glass.internal.liquidLensEffect
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LocalAppearsActive
import top.yukonga.miuix.kmp.material.drawLiquidBloomStroke
import top.yukonga.miuix.kmp.material.isRuntimeShaderSupported
import top.yukonga.miuix.kmp.material.sensor.DeviceTilt
import top.yukonga.miuix.kmp.material.sensor.rememberDeviceTilt
import top.yukonga.miuix.kmp.theme.MiuixTheme

/**
 * Shared container context mirroring SwiftUI 27's `GlassEffectContainer(spacing:)`.
 */
@Immutable
data class GlassEffectContainerState(
    val backdrop: Backdrop?,
    val spacing: Dp,
)

/** Current enclosing [GlassEffectContainer]'s backdrop and spacing, if any. */
val LocalGlassEffectContainer = compositionLocalOf<GlassEffectContainerState?> { null }

/**
 * Coordinates sibling floating liquid glass surfaces so they share a single [backdrop] sampling
 * context and consistent spacing metrics — directly mirroring SwiftUI 27's `GlassEffectContainer`.
 *
 * ```kotlin
 * GlassEffectContainer(spacing = 12.dp, backdrop = pageBackdrop) {
 *     Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
 *         IconButton(...).glassEffect(shape = CircleShape)
 *         FloatingToolbar(...).glassEffect(glass = LiquidGlass.Regular.interactive())
 *     }
 * }
 * ```
 */
@Composable
fun GlassEffectContainer(
    modifier: Modifier = Modifier,
    spacing: Dp = 12.dp,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    content: @Composable BoxScope.() -> Unit,
) {
    val state = remember(backdrop, spacing) { GlassEffectContainerState(backdrop, spacing) }
    CompositionLocalProvider(LocalGlassEffectContainer provides state) {
        Box(modifier = modifier, content = content)
    }
}

/**
 * Applies LiquidTab's clear liquid glass material directly to any composable, mirroring SwiftUI 27's
 * `.glassEffect(_:in:isEnabled:)` modifier.
 *
 * Uses the enclosing [GlassEffectContainer]'s backdrop if [backdrop] is not explicitly supplied.
 * Responds to [LocalAppearsActive] so unfocused Desktop/Windows windows gently soften highlights.
 */
fun Modifier.glassEffect(
    glass: LiquidGlass = LiquidGlass.Regular,
    shape: Shape = CircleShape,
    backdrop: Backdrop? = null,
    isEnabled: Boolean = true,
    showShadow: Boolean = true,
    interactionSource: MutableInteractionSource? = null,
): Modifier = composed {
    if (!isEnabled || glass.isIdentity) return@composed this

    val resolvedBackdrop = backdrop ?: LocalGlassEffectContainer.current?.backdrop
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val appearsActive = LocalAppearsActive.current
    val activeTint = glass.resolveTint(isDark).let { base ->
        if (appearsActive) base else base.copy(alpha = base.alpha * LiquidGlassTokens.InactiveTintFactor)
    }
    val highlightAlpha = if (appearsActive) 1f else LiquidGlassTokens.InactiveSpecularFactor
    val tiltState = if (glass.strokeEnabled) rememberDeviceTilt() else remember { androidx.compose.runtime.mutableStateOf(DeviceTilt.Zero) }

    val resolvedInteraction = if (glass.interactive) {
        interactionSource ?: remember { MutableInteractionSource() }
    } else {
        null
    }
    val pressed by if (resolvedInteraction != null) {
        resolvedInteraction.collectIsPressedAsState()
    } else {
        remember { androidx.compose.runtime.mutableStateOf(false) }
    }
    val pressProgress by animateFloatAsState(
        targetValue = if (pressed) 1f else 0f,
        animationSpec = spring(dampingRatio = 0.72f, stiffness = 380f),
        label = "liquidGlassEffectPress",
    )

    val shadowMod = if (showShadow) {
        Modifier.dropShadow(
            shape = shape,
            shadow = Shadow(
                radius = LiquidGlassTokens.ShadowBlurRadius,
                color = Color.Black,
                alpha = LiquidGlassTokens.shadowAlpha(isDark) * highlightAlpha,
            ),
        )
    } else {
        Modifier
    }

    val surfaceMod = if (resolvedBackdrop != null && isRuntimeShaderSupported()) {
        Modifier.drawBackdrop(
            backdrop = resolvedBackdrop,
            shape = { shape },
            effects = {
                if (glass.blurRadius.value > 0f || glass.saturation != 1f) {
                    liquidVibrancyBlur(
                        radiusPx = glass.blurRadius.toPx(),
                        saturation = glass.saturation,
                    )
                }
                val rH = glass.refractionHeight.toPx() * (if (glass.interactive && glass.chromaticAberration > 0f) pressProgress else 1f)
                val rA = glass.refractionAmount.toPx() * (if (glass.interactive && glass.chromaticAberration > 0f) pressProgress else 1f)
                if (rH > 0f && rA > 0f) {
                    liquidLensEffect(
                        refractionHeightPx = rH,
                        refractionAmountPx = rA,
                        depthEffect = glass.depthEffect,
                        chromaticAberration = glass.chromaticAberration,
                    )
                }
            },
            layerBlock = if (glass.interactive) {
                {
                    val scale = 1f + 0.04f * pressProgress
                    scaleX = scale
                    scaleY = scale
                }
            } else {
                null
            },
            onDrawSurface = {
                if (activeTint.alpha > 0f) {
                    drawRect(activeTint)
                }
                if (glass.interactive && pressProgress > 0.001f) {
                    drawRect(Color.White.copy(alpha = 0.06f * pressProgress))
                }
            },
            onDrawFront = if (glass.strokeEnabled) {
                {
                    drawLiquidBloomStroke(
                        shape = shape,
                        alpha = highlightAlpha,
                        isDark = isDark,
                        rotationDegrees = glass.strokeRotationDegrees,
                        darkHighlightStrength = glass.darkHighlightStrength,
                        tilt = tiltState.value,
                    )
                }
            } else {
                null
            },
        )
    } else {
        Modifier
            .clip(shape)
            .background(activeTint)
            .graphicsLayer {
                if (glass.interactive) {
                    val scale = 1f + 0.04f * pressProgress
                    scaleX = scale
                    scaleY = scale
                }
            }
    }

    this
        .then(shadowMod)
        .then(surfaceMod)
        .then(
            if (resolvedInteraction != null && interactionSource == null) {
                Modifier.clickable(
                    interactionSource = resolvedInteraction,
                    indication = null,
                    onClick = {},
                )
            } else {
                Modifier
            },
        )
}
