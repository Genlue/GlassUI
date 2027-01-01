// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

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
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.internal.LocalGlassHeaderContext
import top.yukonga.glassui.kmp.material.GlassShadow
import top.yukonga.glassui.kmp.material.GlassShadows
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.theme.LocalContentColor
import top.yukonga.glassui.kmp.utils.GlassIndication

/** Shared defaults for floating Liquid Glass chrome controls ([GlassIconButton], [GlassNavigationRail], etc.). */
object GlassChromeDefaults {
    /** Start/end inset of floating chrome controls, aligned with cards and tabs. */
    val HorizontalPadding: Dp = 12.dp

    /** Diameter of the circular glass pill behind an icon button. */
    val ButtonSize: Dp = 44.dp

    /**
     * Minimum optical blur floor for floating chrome icon buttons (declarative nav trailing
     * actions, toolbar buttons, header controls) so `clarity = 0` keeps underlying text legible.
     */
    val MinLegibilityBlur: Dp = 4.dp

    /** Opacity while an action-bar icon is held. */
    val PressedContentAlpha: Float = 0.6f

    /** Theme-aware fallback button fill when backdrop material is unavailable. */
    @Composable
    @ReadOnlyComposable
    fun buttonFill(): Color = LiquidGlassTokens.solidFallback(isGlassDarkTheme())

    /** Default material for floating chrome icon buttons. */
    @Composable
    fun buttonMaterial(): LiquidGlass = LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome)

    /** State overlay painted behind a held icon button. */
    @Composable
    @ReadOnlyComposable
    fun buttonPressedOverlay(): Color = LiquidGlassTokens.pressVeil(isGlassDarkTheme())
}

/**
 * Round AppleGlass icon button. Inside [GlassTopBlurBar] / [GlassBottomSheet] it inherits the
 * enclosing chrome backdrop, glass role, shape and dark/light polarity; elsewhere it renders
 * standalone with automatic fallback to [LocalGlassEffectContainer] / [LocalGlassSceneBackdrop].
 */
@Composable
fun GlassIconButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    contentDescription: String? = null,
    inheritTopBarMaterial: Boolean = true,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    surfaceAlpha: Float = 1f,
    material: LiquidGlass? = null,
    size: Dp = LocalGlassHeaderContext.current?.size ?: GlassChromeDefaults.ButtonSize,
    shape: LiquidSquircleShape = LocalGlassHeaderContext.current?.shape ?: remember(size) { LiquidSquircleShape(size / 2) },
    fill: Color = LocalGlassHeaderContext.current?.fill ?: GlassChromeDefaults.buttonFill(),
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
        material = material ?: materialContext?.material ?: GlassChromeDefaults.buttonMaterial(),
        minBlurRadius = headerContext?.minBlurRadius ?: GlassChromeDefaults.MinLegibilityBlur,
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
    pressScaleDepth: Float = GlassMotion.PRESS_SCALE_DEPTH,
    headerContext: top.yukonga.glassui.kmp.glass.internal.GlassHeaderContext? = null,
    autoContrast: Boolean = false,
    minBlurRadius: Dp = 0.dp,
    content: @Composable () -> Unit,
) {
    // Every glass button is always fully present (AppleGlass edge, tint, refraction and airy shadow);
    // progressive chrome may dim the surrounding band, never the button material itself.
    val contrastProgress = headerContext?.materialProgress?.value ?: 1f
    val opacity = surfaceAlpha.coerceIn(0f, 1f)
    val isDark = isGlassDarkTheme()
    val pressedOverlay = GlassChromeDefaults.buttonPressedOverlay()
    val pressProgress by rememberGlassPressProgress(
        interactionSource = interactionSource ?: remember { MutableInteractionSource() },
        enabled = interactionSource != null && pressScaleDepth > 0f,
    )
    val pressScale = 1f + pressScaleDepth * pressProgress
    val useAutoContrast = autoContrast && backdrop != null && contrastProgress > 0.05f
    // Record the button's own processed surface (post-blur, post-AppleGlass-face, post-tint,
    // post-fill) so adaptive contrast measures the actual layer beneath the icon/label.
    val buttonSurfaceBackdrop = if (useAutoContrast) rememberLayerBackdrop() else null
    var contentCoords by remember { mutableStateOf<LayoutCoordinates?>(null) }
    val autoInkColor by rememberAutoContrastInkColor(
        surfaceBackdrop = buttonSurfaceBackdrop,
        isDarkTheme = isDark,
        enabled = useAutoContrast,
        elementCoordinates = contentCoords,
    )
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
        // glassPanel also handles a missing backdrop (solid fallback) and keeps the AppleGlass edge.
        Box(
            modifier = Modifier
                .matchParentSize()
                .then(
                    if (buttonSurfaceBackdrop != null) {
                        Modifier.layerBackdrop(buttonSurfaceBackdrop)
                    } else {
                        Modifier
                    },
                )
                .glassPanel(
                    backdrop = backdrop,
                    shape = shape,
                    glass = material,
                    alpha = opacity,
                    shadow = null,
                    shading = true,
                    minBlurRadius = minBlurRadius,
                    fallback = Modifier.clip(shape).background(fill.copy(alpha = fill.alpha * opacity)),
                ),
        )
        if (interactionSource != null) {
            val indication = remember(pressedOverlay, shape) {
                GlassIndication(
                    color = pressedOverlay.copy(alpha = 1f),
                    pressAlpha = pressedOverlay.alpha,
                    hoverAlpha = 0f,
                    shape = shape,
                )
            }
            Box(
                modifier = Modifier
                    .matchParentSize()
                    .clip(shape)
                    .indication(interactionSource, indication),
            )
        }
        Box(
            modifier = Modifier.onGloballyPositioned { contentCoords = it },
            contentAlignment = Alignment.Center,
        ) {
            val resolvedInk = if (useAutoContrast) autoInkColor else LiquidGlassTokens.primaryInk(isDark)
            CompositionLocalProvider(LocalContentColor provides resolvedInk, content = content)
        }
    }
}
