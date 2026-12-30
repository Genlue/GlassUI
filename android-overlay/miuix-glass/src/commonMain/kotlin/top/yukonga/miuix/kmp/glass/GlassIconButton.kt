// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.unit.Dp
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.glass.internal.LocalGlassHeaderContext
import top.yukonga.miuix.kmp.material.GlassShadow
import top.yukonga.miuix.kmp.material.GlassShadows
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.theme.LocalContentColor
import top.yukonga.miuix.kmp.theme.MiuixTheme
import top.yukonga.miuix.kmp.utils.MiuixIndication

/**
 * Round AppleGlass icon button. Inside [GlassTopAppBar] / [GlassBottomSheet] it inherits the
 * header's backdrop, glass role, shape and material progress; elsewhere it renders standalone.
 */
@Composable
fun GlassIconButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    contentDescription: String? = null,
    inheritTopBarMaterial: Boolean = true,
    backdrop: Backdrop? = null,
    surfaceAlpha: Float = 1f,
    material: LiquidGlass? = null,
    size: Dp = LocalGlassHeaderContext.current?.size ?: GlassTopAppBarDefaults.ButtonSize,
    shape: LiquidSquircleShape = LocalGlassHeaderContext.current?.shape ?: remember(size) { LiquidSquircleShape(size / 2) },
    fill: Color = LocalGlassHeaderContext.current?.fill ?: GlassTopAppBarDefaults.buttonFill(),
    shadow: GlassShadow? = LocalGlassHeaderContext.current?.shadow ?: GlassShadows.Regular,
    content: @Composable () -> Unit,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val headerContext = LocalGlassHeaderContext.current
    val usesHeaderButtonBackdrop = headerContext?.onButtonBackdropConsumerChange != null &&
        (inheritTopBarMaterial || backdrop == null)
    DisposableEffect(headerContext, usesHeaderButtonBackdrop) {
        val callback = if (usesHeaderButtonBackdrop) headerContext.onButtonBackdropConsumerChange else null
        callback?.invoke(1)
        onDispose { callback?.invoke(-1) }
    }
    val materialContext = headerContext.takeIf { inheritTopBarMaterial }
    GlassButtonSurface(
        backdrop = materialContext?.buttonBackdrop ?: backdrop ?: headerContext?.buttonBackdrop,
        surfaceAlpha = surfaceAlpha * (headerContext?.alpha ?: 1f),
        material = material ?: materialContext?.material ?: GlassTopAppBarDefaults.buttonMaterial(),
        shape = shape,
        size = size,
        fill = fill,
        shadow = shadow,
        headerContext = headerContext,
        interactionSource = interactionSource,
        autoContrast = true,
        modifier = modifier
            .clickable(
                interactionSource = interactionSource,
                indication = null,
                onClick = onClick,
            )
            .clearAndSetSemantics {
                if (!contentDescription.isNullOrBlank()) this.contentDescription = contentDescription
                role = Role.Button
                onClick {
                    onClick()
                    true
                }
            },
        content = content,
    )
}

@Composable
internal fun GlassButtonSurface(
    backdrop: Backdrop?,
    surfaceAlpha: Float,
    material: LiquidGlass,
    fill: Color,
    shape: LiquidSquircleShape,
    size: Dp,
    shadow: GlassShadow?,
    modifier: Modifier = Modifier,
    interactionSource: InteractionSource? = null,
    pressScaleDepth: Float = 0.06f,
    headerContext: top.yukonga.miuix.kmp.glass.internal.GlassHeaderContext? = null,
    autoContrast: Boolean = false,
    content: @Composable () -> Unit,
) {
    // Every glass button is always fully present (AppleGlass edge, tint, refraction and airy shadow);
    // progressive chrome may dim the surrounding band, never the button material itself.
    val surfaceFactor = 1f
    val contrastProgress = headerContext?.materialProgress?.value ?: 1f
    val opacity = surfaceAlpha.coerceIn(0f, 1f)
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val pressedOverlay = GlassTopAppBarDefaults.buttonPressedOverlay()
    val pressProgress by rememberGlassPressProgress(
        interactionSource = interactionSource ?: remember { MutableInteractionSource() },
        enabled = interactionSource != null && pressScaleDepth > 0f,
    )
    val pressScale = 1f - pressScaleDepth * pressProgress
    Box(
        modifier = modifier
            .size(size)
            .graphicsLayer {
                scaleX = pressScale
                scaleY = pressScale
            }
            .glassShadow(shape, shadow) { opacity },
        contentAlignment = Alignment.Center,
    ) {
        if (backdrop != null) {
            Box(
                modifier = Modifier
                    .matchParentSize()
                    .glassPanel(
                        backdrop = backdrop,
                        shape = shape,
                        glass = material,
                        alpha = opacity,
                        shadow = null,
                        shading = true,
                        fallback = Modifier.clip(shape).background(fill.copy(alpha = fill.alpha * opacity)),
                    ),
            )
        } else {
            Box(
                modifier = Modifier
                    .matchParentSize()
                    .clip(shape)
                    .background(fill.copy(alpha = fill.alpha * opacity)),
            )
        }
        if (interactionSource != null) {
            val indication = remember(pressedOverlay) {
                MiuixIndication(
                    color = pressedOverlay.copy(alpha = 1f),
                    pressAlpha = pressedOverlay.alpha,
                    hoverAlpha = 0f,
                )
            }
            Box(
                modifier = Modifier
                    .matchParentSize()
                    .clip(shape)
                    .indication(interactionSource, indication),
            )
        }
        val resolvedTint = material.resolveTint(isDark)
        // Auto-contrast samples the scene behind the bar; at the unscrolled top the backdrop has no
        // content under the bar yet, so keep the normal localized ink instead of masking icons away.
        val useAutoContrast = autoContrast && backdrop != null && contrastProgress > 0.05f
        Box(
            modifier = Modifier.liquidAutoContrastContent(
                backdrop = backdrop,
                glassTint = resolvedTint.copy(alpha = resolvedTint.alpha * contrastProgress.coerceIn(0f, 1f)),
                enabled = useAutoContrast,
                alpha = 0.92f,
                isDarkTheme = isDark,
            ),
            contentAlignment = Alignment.Center,
        ) {
            if (useAutoContrast) {
                CompositionLocalProvider(LocalContentColor provides Color.White, content = content)
            } else {
                content()
            }
        }
    }
}
