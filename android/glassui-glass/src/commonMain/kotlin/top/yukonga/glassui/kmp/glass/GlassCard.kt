// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.NonRestartableComposable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.CardColors
import top.yukonga.glassui.kmp.basic.CardDefaults
import top.yukonga.glassui.kmp.interfaces.HoldDownObserver
import top.yukonga.glassui.kmp.material.BorderRole
import top.yukonga.glassui.kmp.material.ContrastPreference
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.LocalColorEnvironment
import top.yukonga.glassui.kmp.squircle.squircleBorder
import top.yukonga.glassui.kmp.squircle.squircleSurface
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.LocalContentColor
import top.yukonga.glassui.kmp.utils.GlassIndication
import top.yukonga.glassui.kmp.utils.PressFeedbackType
import top.yukonga.glassui.kmp.utils.SinkFeedback
import top.yukonga.glassui.kmp.utils.TiltFeedback
import top.yukonga.glassui.kmp.utils.pressable

internal val LocalGlassSheetOpaqueCards = androidx.compose.runtime.compositionLocalOf { false }

/**
 * A solid content card placed in the page content flow or on a modal surface
 * (e.g. a [GlassBottomSheet] or [GlassAlert]).
 *
 * Defaults to [GlassSurfaceStyle.Solid]: an opaque theme card background
 * (`#FFFFFF` light / `#1B1C20` dark) with a hairline outline — no backdrop sampling, blur,
 * refraction, or highlight. Pass [GlassSurfaceStyle.Glass] only when the card itself is meant to
 * float as glass (rare; chrome and overlays already own the glass budget).
 *
 * The rounded silhouette is applied **only to the background layer**. Content is never clipped
 * to the card bounds, so press-swell buttons, glass lenses and drop shadows of children that sit
 * near a card edge stay complete.
 *
 * This [GlassCard] does not handle input events.
 *
 * @param modifier The modifier to be applied to the [GlassCard].
 * @param cornerRadius The corner radius of the [GlassCard].
 * @param insideMargin The margin inside the [GlassCard].
 * @param style [GlassSurfaceStyle.Solid] (default) or [GlassSurfaceStyle.Glass].
 * @param colors [CardColors] that will be used to resolve the color(s) used for the [GlassCard].
 * @param content The [Composable] content of the [GlassCard].
 */
@Composable
@NonRestartableComposable
fun GlassCard(
    modifier: Modifier = Modifier,
    cornerRadius: Dp = GlassCardDefaults.CornerRadius,
    insideMargin: PaddingValues = GlassCardDefaults.InsideMargin,
    style: GlassSurfaceStyle = GlassSurfaceStyle.Solid,
    colors: CardColors = GlassCardDefaults.colors(style),
    content: @Composable ColumnScope.() -> Unit,
) {
    GlassCardSurface(
        modifier = modifier,
        cornerRadius = cornerRadius,
        insideMargin = insideMargin,
        style = style,
        colors = colors,
        content = content,
    )
}

/**
 * A solid content card placed in the page content flow or on a modal surface
 * (e.g. a [GlassBottomSheet] or [GlassAlert]).
 *
 * Defaults to [GlassSurfaceStyle.Solid]: an opaque theme card background with a hairline outline.
 * The rounded silhouette is applied only to the background layer; child content is never clipped.
 * This [GlassCard] handles input events.
 *
 * @param modifier The modifier to be applied to the [GlassCard].
 * @param cornerRadius The corner radius of the [GlassCard].
 * @param insideMargin The margin inside the [GlassCard].
 * @param style [GlassSurfaceStyle.Solid] (default) or [GlassSurfaceStyle.Glass].
 * @param colors [CardColors] that will be used to resolve the color(s) used for the [GlassCard].
 * @param pressFeedbackType The press feedback type of the [GlassCard].
 * @param showIndication Whether to show indication of the [GlassCard].
 * @param holdDownState Whether the [GlassCard] is in a hold-down state.
 * @param onClick The callback to be invoked when the [GlassCard] is clicked.
 * @param onLongPress The callback to be invoked when the [GlassCard] is long pressed.
 * @param content The [Composable] content of the [GlassCard].
 */
@Composable
@NonRestartableComposable
fun GlassCard(
    modifier: Modifier = Modifier,
    cornerRadius: Dp = GlassCardDefaults.CornerRadius,
    insideMargin: PaddingValues = GlassCardDefaults.InsideMargin,
    style: GlassSurfaceStyle = GlassSurfaceStyle.Solid,
    colors: CardColors = GlassCardDefaults.colors(style),
    pressFeedbackType: PressFeedbackType = PressFeedbackType.None,
    showIndication: Boolean = false,
    holdDownState: Boolean = false,
    onClick: (() -> Unit)? = null,
    onLongPress: (() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val hasOnClick = onClick != null
    val hasLongPress = onLongPress != null
    val isClickable = hasOnClick || hasLongPress
    val needsInteractionSource = isClickable || pressFeedbackType != PressFeedbackType.None || holdDownState
    val interactionSource = if (needsInteractionSource) remember { MutableInteractionSource() } else null
    val currentOnClick by rememberUpdatedState(onClick)
    val currentOnLongPress by rememberUpdatedState(onLongPress)

    if (interactionSource != null) {
        HoldDownObserver(holdDownState, interactionSource)
    }
    val pressFeedback = remember(pressFeedbackType) {
        when (pressFeedbackType) {
            PressFeedbackType.None -> null
            PressFeedbackType.Sink -> SinkFeedback()
            PressFeedbackType.Tilt -> TiltFeedback()
        }
    }
    val usedInteractionSource = if (pressFeedback != null) interactionSource else null
    val isDark = isGlassDarkTheme()
    val cardPressColor = LiquidGlassTokens.pressVeil(isDark)
    val indicationToUse = if (showIndication) {
        remember(cardPressColor, cornerRadius) {
            GlassIndication(
                color = cardPressColor.copy(alpha = 1f),
                pressAlpha = cardPressColor.alpha,
                shape = LiquidSquircleShape(cornerRadius),
            )
        }
    } else {
        null
    }
    val clickableModifier = remember(isClickable, hasLongPress, interactionSource, indicationToUse) {
        if (isClickable && interactionSource != null) {
            Modifier.combinedClickable(
                interactionSource = interactionSource,
                indication = indicationToUse,
                onClick = { currentOnClick?.invoke() },
                onLongClick = if (hasLongPress) {
                    { currentOnLongPress?.invoke() }
                } else {
                    null
                },
            )
        } else {
            Modifier
        }
    }

    GlassCardSurface(
        modifier = modifier.pressable(
            interactionSource = usedInteractionSource,
            indication = pressFeedback,
            delay = null,
        ),
        cornerRadius = cornerRadius,
        insideMargin = insideMargin,
        style = style,
        colors = colors,
        contentModifier = clickableModifier,
        content = content,
    )
}

/**
 * Shared card body: **background layer clipped to the squircle, content layer unclipped**.
 *
 * `squircleSurface` masks its whole subtree with an offscreen DstIn mask, so applying it to the
 * card container (as the basic `Card` does) clips every child press-scale / shadow at the card
 * silhouette. Here only the empty `matchParentSize()` background layer is masked; the content
 * `Column` is a sibling that can overflow visually while pressed.
 */
@Composable
private fun GlassCardSurface(
    modifier: Modifier,
    cornerRadius: Dp,
    insideMargin: PaddingValues,
    style: GlassSurfaceStyle,
    colors: CardColors,
    contentModifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    Box(
        modifier = modifier.semantics(mergeDescendants = false) {
            isTraversalGroup = true
        },
        propagateMinConstraints = true,
    ) {
        Box(
            modifier = Modifier
                .matchParentSize()
                .squircleSurface(color = colors.color, cornerRadius = cornerRadius)
                .glassCardOutline(style, cornerRadius),
        )
        CompositionLocalProvider(LocalContentColor provides colors.contentColor) {
            Column(
                modifier = Modifier.then(contentModifier).padding(insideMargin),
                content = content,
            )
        }
    }
}

/** Solid cards carry a hairline outline; increased-contrast mode upgrades to strong contract border. */
@Composable
private fun Modifier.glassCardOutline(style: GlassSurfaceStyle, cornerRadius: Dp): Modifier {
    val colorEnv = LocalColorEnvironment.current
    val highContrast = colorEnv.contrast == ContrastPreference.Increased
    if (style != GlassSurfaceStyle.Solid && !highContrast) return this
    val isDark = isGlassDarkTheme()
    return squircleBorder(
        width = if (highContrast) 1.25.dp else GlassCardDefaults.BorderWidth,
        color = if (highContrast) colorEnv.border(BorderRole.StrongBorder) else LiquidGlassTokens.cardBorder(isDark),
        cornerRadius = cornerRadius,
    )
}

/** Default values for [GlassCard]. */
object GlassCardDefaults {

    /** The default corner radius of the [GlassCard]. */
    val CornerRadius: Dp = LiquidGlassTokens.CardCornerRadius

    /** Hairline outline width of a solid [GlassCard]. */
    val BorderWidth: Dp = 0.6.dp

    /** The default margin inside the [GlassCard]. */
    val InsideMargin: PaddingValues = CardDefaults.InsideMargin

    private const val LIGHT_ALPHA: Float = 0x8C / 255f
    private const val DARK_ALPHA: Float = 0x14 / 255f

    /**
     * Fill for the current theme and [style].
     *
     * - [GlassSurfaceStyle.Solid]: opaque card background (`#FFFFFF` / `#1B1C20`), or the sheet
     *   container color when nested in an opaque sheet card.
     * - [GlassSurfaceStyle.Glass]: the legacy translucent veil so the glass underneath shows through.
     */
    @Composable
    @ReadOnlyComposable
    fun color(style: GlassSurfaceStyle = GlassSurfaceStyle.Solid): Color {
        val scheme = GlassTheme.colorScheme
        val isDark = isGlassDarkTheme()
        if (style == GlassSurfaceStyle.Solid && LocalGlassSheetOpaqueCards.current) {
            // Cards floating on a modal sheet keep an opaque solid surface: white in light mode,
            // elevated matte (#2C2C2E) in dark mode so they read above the grey glass sheet.
            return if (isDark) LiquidGlassTokens.solidFallback(true) else scheme.surfaceContainer
        }
        return when (style) {
            GlassSurfaceStyle.Solid -> LiquidGlassTokens.cardBackground(isDark)
            GlassSurfaceStyle.Glass -> if (isDark) {
                scheme.onSurfaceContainer.copy(alpha = DARK_ALPHA)
            } else {
                scheme.surfaceContainer.copy(alpha = LIGHT_ALPHA)
            }
        }
    }

    /** The default colors of the [GlassCard]. */
    @Composable
    fun colors(
        style: GlassSurfaceStyle = GlassSurfaceStyle.Solid,
        color: Color = color(style),
        contentColor: Color = if (style == GlassSurfaceStyle.Solid) {
            LiquidGlassTokens.primaryInk(isGlassDarkTheme())
        } else {
            GlassTheme.colorScheme.onSurfaceContainer
        },
    ): CardColors = CardDefaults.defaultColors(
        color = color,
        contentColor = contentColor,
    )
}
