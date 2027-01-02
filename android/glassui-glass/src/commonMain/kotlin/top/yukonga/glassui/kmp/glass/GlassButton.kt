// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.material.BorderRole
import top.yukonga.glassui.kmp.material.ComponentInteractionState
import top.yukonga.glassui.kmp.material.ComponentSemantic
import top.yukonga.glassui.kmp.material.ComponentStyleResolver
import top.yukonga.glassui.kmp.material.ContrastPreference
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LocalColorEnvironment
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.LocalContentColor

/**
 * Mirrors SwiftUI 27 `.buttonStyle(.glass / .glassProminent / .bordered / .plain)`.
 */
enum class GlassButtonStyle {
    /** Standard LiquidTab translucent capsule button (`.buttonStyle(.glass)`). */
    Glass,

    /** Accent-tinted prominent capsule button (`.buttonStyle(.glassProminent)`). */
    GlassProminent,

    /** Soft accent-washed capsule button (`.buttonStyle(.bordered)` tinted). */
    Tinted,

    /** Neutral bordered capsule button (`.buttonStyle(.bordered)`). */
    Bordered,

    /** Destructive red glass button (`role: .destructive`). */
    Destructive,

    /** Minimal borderless text/icon button (`.buttonStyle(.plain)`). */
    Plain,
}

/**
 * iOS SwiftUI 27 Liquid Glass capsule button powered by LiquidTab's clear optical pipeline.
 *
 * Includes SwiftUI 27 tactile press swell (`1.0 -> 1.085`) + elastic recovery back to `1.0`, specular
 * bloom stroke, optional auto-contrast ink for non-accent [GlassButtonStyle.Glass] buttons,
 * and automatic adherence to the app's in-app accent color (`GlassTheme.colorScheme.primary`).
 */
@Composable
fun GlassButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    style: GlassButtonStyle = GlassButtonStyle.Glass,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    enabled: Boolean = true,
    loading: Boolean = false,
    tint: Color = Color.Unspecified,
    contentPadding: PaddingValues = PaddingValues(horizontal = 18.dp, vertical = 11.dp),
    minHeight: Dp = GlassIconSize.TouchTarget,
    interactionSource: MutableInteractionSource = remember { MutableInteractionSource() },
    content: @Composable RowScope.() -> Unit,
) {
    val isDark = isGlassDarkTheme()
    val appearsActive = LocalAppearsActive.current
    val reduceTransparency = LocalReduceTransparency.current
    val colorEnv = LocalColorEnvironment.current
    val highContrast = colorEnv.contrast == ContrastPreference.Increased
    val effectiveColorEnv = remember(colorEnv, tint) {
        if (tint != Color.Unspecified) colorEnv.withTint(tint) else colorEnv
    }
    val pressed by interactionSource.collectIsPressedAsState()
    val hovered by interactionSource.collectIsHoveredAsState()
    val focused by interactionSource.collectIsFocusedAsState()
    val componentSemantic = when (style) {
        GlassButtonStyle.GlassProminent -> ComponentSemantic.Prominent
        GlassButtonStyle.Destructive -> ComponentSemantic.Destructive
        GlassButtonStyle.Tinted -> ComponentSemantic.Tinted
        GlassButtonStyle.Bordered -> ComponentSemantic.Bordered
        GlassButtonStyle.Glass -> ComponentSemantic.Secondary
        GlassButtonStyle.Plain -> ComponentSemantic.Plain
    }
    val interactionState = when {
        !enabled -> ComponentInteractionState.Disabled
        pressed -> ComponentInteractionState.Pressed
        focused -> ComponentInteractionState.Focused
        hovered -> ComponentInteractionState.Hovered
        else -> ComponentInteractionState.Normal
    }
    val resolvedComponentStyle = remember(componentSemantic, interactionState, effectiveColorEnv) {
        ComponentStyleResolver.resolve(componentSemantic, interactionState, effectiveColorEnv)
    }
    val primary = effectiveColorEnv.effectiveTint()
    val destructiveRed = if (style == GlassButtonStyle.Destructive) {
        resolvedComponentStyle.background
    } else {
        colorEnv.status(top.yukonga.glassui.kmp.material.StatusRole.Danger)
    }
    val pressProgressState = rememberGlassPressProgress(
        interactionSource = interactionSource,
        enabled = enabled && !loading,
    )
    // SwiftUI 27 capsule button rule: pure circle when square, continuous capsule when wider.
    val surfaceShape = CircleShape

    val activeAlpha = if (appearsActive) 1f else 0.72f
    val contentColor = when (style) {
        GlassButtonStyle.GlassProminent, GlassButtonStyle.Destructive -> {
            resolvedComponentStyle.foreground
        }

        GlassButtonStyle.Tinted -> {
            val tintedInk = resolvedComponentStyle.foreground
            if (appearsActive) tintedInk else tintedInk.copy(alpha = 0.72f)
        }

        GlassButtonStyle.Glass, GlassButtonStyle.Bordered -> {
            if (enabled) resolvedComponentStyle.foreground else LiquidGlassTokens.primaryInk(isDark)
        }

        GlassButtonStyle.Plain -> if (appearsActive) primary else primary.copy(alpha = 0.65f)
    }

    val highContrastBorderModifier = if (highContrast && resolvedComponentStyle.border != null && style != GlassButtonStyle.Bordered) {
        Modifier.border(width = 1.25.dp, color = resolvedComponentStyle.border!!, shape = surfaceShape)
    } else {
        Modifier
    }
    val focusRingModifier = if (focused && resolvedComponentStyle.focusRing != null) {
        Modifier.border(width = 1.5.dp, color = resolvedComponentStyle.focusRing!!, shape = surfaceShape)
    } else {
        Modifier
    }

    val surfaceModifier = when (style) {
        GlassButtonStyle.Plain -> Modifier

        GlassButtonStyle.Bordered -> {
            val baseBg = resolvedComponentStyle.background
            val borderColor = resolvedComponentStyle.border ?: colorEnv.border(BorderRole.StrongBorder)
            Modifier
                .glassBackgroundFill(surfaceShape, baseBg.copy(alpha = baseBg.alpha * if (appearsActive) 1f else 0.82f))
                .border(
                    width = if (highContrast) 1.25.dp else 0.75.dp,
                    color = borderColor,
                    shape = surfaceShape,
                )
                .then(if (pressed) Modifier.background(LiquidGlassTokens.pressVeil(isDark), surfaceShape) else Modifier)
        }

        GlassButtonStyle.GlassProminent -> if (backdrop != null && !reduceTransparency) {
            Modifier
                .glassEffect(
                    glass = LiquidGlass.prominent(primary).copy(tintColor = primary.copy(alpha = 0.86f * activeAlpha)),
                    shape = surfaceShape,
                    backdrop = backdrop,
                    showShadow = true,
                    interactionSource = interactionSource,
                    applyPressScale = false,
                )
                .then(if (pressed) Modifier.background(Color.Black.copy(alpha = 0.10f), surfaceShape) else Modifier)
        } else {
            Modifier
                .glassBackgroundFill(surfaceShape, primary.copy(alpha = activeAlpha))
                .then(
                    if (!reduceTransparency) {
                        Modifier.glassFallbackEdge(surfaceShape, isDark, activeAlpha)
                    } else {
                        Modifier
                    },
                )
                .then(if (pressed) Modifier.background(Color.Black.copy(alpha = 0.08f), surfaceShape) else Modifier)
        }

        GlassButtonStyle.Destructive -> if (backdrop != null && !reduceTransparency) {
            Modifier
                .glassEffect(
                    glass = LiquidGlass.prominent(destructiveRed).copy(tintColor = destructiveRed.copy(alpha = 0.86f * activeAlpha)),
                    shape = surfaceShape,
                    backdrop = backdrop,
                    showShadow = true,
                    interactionSource = interactionSource,
                    applyPressScale = false,
                )
                .then(if (pressed) Modifier.background(Color.Black.copy(alpha = 0.10f), surfaceShape) else Modifier)
        } else {
            Modifier
                .glassBackgroundFill(surfaceShape, destructiveRed.copy(alpha = activeAlpha))
                .then(
                    if (!reduceTransparency) {
                        Modifier.glassFallbackEdge(surfaceShape, isDark, activeAlpha)
                    } else {
                        Modifier
                    },
                )
                .then(if (pressed) Modifier.background(Color.Black.copy(alpha = 0.08f), surfaceShape) else Modifier)
        }

        GlassButtonStyle.Tinted -> if (backdrop != null && !reduceTransparency) {
            Modifier
                .glassEffect(
                    glass = LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome).tint(primary.copy(alpha = (if (isDark) 0.28f else 0.16f) * activeAlpha)).interactive(),
                    shape = surfaceShape,
                    backdrop = backdrop,
                    showShadow = false,
                    interactionSource = interactionSource,
                    applyPressScale = false,
                )
                .then(if (pressed) Modifier.background(primary.copy(alpha = 0.10f), surfaceShape) else Modifier)
        } else {
            Modifier
                .glassBackgroundFill(surfaceShape, primary.copy(alpha = (if (isDark) 0.22f else 0.12f) * activeAlpha))
                .then(
                    if (!reduceTransparency) {
                        Modifier.glassFallbackEdge(surfaceShape, isDark, activeAlpha * 0.7f)
                    } else {
                        Modifier
                    },
                )
                .then(if (pressed) Modifier.background(primary.copy(alpha = 0.10f), surfaceShape) else Modifier)
        }

        GlassButtonStyle.Glass -> if (backdrop != null) {
            Modifier.glassEffect(
                glass = LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome).interactive(),
                shape = surfaceShape,
                backdrop = backdrop,
                showShadow = true,
                interactionSource = interactionSource,
                applyPressScale = false,
            )
        } else {
            Modifier
                .glassBackgroundFill(surfaceShape, LiquidGlassTokens.solidFallback(isDark))
                .then(
                    if (!reduceTransparency) {
                        Modifier.glassFallbackEdge(surfaceShape, isDark, if (appearsActive) 1f else LiquidGlassTokens.InactiveSpecularFactor)
                    } else {
                        Modifier
                    },
                )
                .then(if (pressed) Modifier.background(LiquidGlassTokens.pressVeil(isDark), surfaceShape) else Modifier)
        }
    }

    Box(
        modifier = modifier
            .alpha(if (enabled) 1f else 0.44f)
            .graphicsLayer {
                val scale = 1f + GlassMotion.PRESS_SCALE_DEPTH * pressProgressState.value
                scaleX = scale
                scaleY = scale
            }
            .defaultMinSize(minHeight = minHeight)
            .then(surfaceModifier)
            .then(highContrastBorderModifier)
            .then(focusRingModifier)
            .clickable(
                interactionSource = interactionSource,
                indication = null,
                enabled = enabled && !loading,
                role = Role.Button,
                onClick = onClick,
            )
            .padding(contentPadding),
        contentAlignment = Alignment.Center,
    ) {
        CompositionLocalProvider(LocalContentColor provides contentColor) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.Center,
            ) {
                if (loading) {
                    GlassProgressSpinner(
                        modifier = Modifier.size(16.dp),
                        color = contentColor,
                        strokeWidth = 2.dp,
                    )
                    Spacer(Modifier.width(8.dp))
                }
                content()
            }
        }
    }
}

/**
 * Convenience overload for text/icon capsule [GlassButton].
 */
@Composable
fun GlassButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    style: GlassButtonStyle = GlassButtonStyle.Glass,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    enabled: Boolean = true,
    loading: Boolean = false,
    tint: Color = Color.Unspecified,
    contentPadding: PaddingValues = PaddingValues(horizontal = 16.dp, vertical = 11.dp),
    leadingIcon: (@Composable () -> Unit)? = null,
    trailingIcon: (@Composable () -> Unit)? = null,
) {
    GlassButton(
        onClick = onClick,
        modifier = modifier,
        style = style,
        backdrop = backdrop,
        enabled = enabled,
        loading = loading,
        tint = tint,
        contentPadding = contentPadding,
    ) {
        if (leadingIcon != null && !loading) {
            leadingIcon()
            Spacer(Modifier.width(6.dp))
        }
        Text(
            text = text,
            fontSize = 16.sp,
            fontWeight = if (style == GlassButtonStyle.GlassProminent) FontWeight.Bold else FontWeight.SemiBold,
            color = LocalContentColor.current,
            maxLines = 1,
            softWrap = false,
            overflow = TextOverflow.Ellipsis,
        )
        if (trailingIcon != null) {
            Spacer(Modifier.width(6.dp))
            trailingIcon()
        }
    }
}

/**
 * Mirrors SwiftUI 27's `Menu { ... } label: { ... }` glass capsule trigger button.
 */
@Composable
fun GlassMenuButton(
    label: String,
    items: List<GlassContextMenuItem>,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    style: GlassButtonStyle = GlassButtonStyle.Glass,
    enabled: Boolean = true,
) {
    var expanded by remember { mutableStateOf(false) }
    var triggerBounds by remember { mutableStateOf<Rect?>(null) }
    Box(
        modifier = modifier.onGloballyPositioned { coords ->
            if (coords.isAttached) triggerBounds = coords.boundsInWindow()
        },
    ) {
        GlassButton(
            text = label,
            onClick = { expanded = !expanded },
            style = style,
            backdrop = backdrop,
            enabled = enabled,
            trailingIcon = {
                val color = LocalContentColor.current
                val rotation by animateFloatAsState(
                    targetValue = if (expanded) 180f else 0f,
                    animationSpec = GlassMotion.smooth(0.20f),
                    label = "menuChevron",
                )
                Canvas(
                    Modifier
                        .size(12.dp)
                        .graphicsLayer { rotationZ = rotation },
                ) {
                    val p = Path().apply {
                        moveTo(size.width * 0.18f, size.height * 0.34f)
                        lineTo(size.width * 0.5f, size.height * 0.68f)
                        lineTo(size.width * 0.82f, size.height * 0.34f)
                    }
                    drawPath(p, color, style = Stroke(width = 1.6.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
                }
            },
        )
        GlassContextMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
            items = items,
            backdrop = backdrop,
            anchorBoundsInWindow = triggerBounds,
        )
    }
}

/**
 * Mirrors SwiftUI 27's `Link` text control using the in-app accent color with spring press swell.
 */
@Composable
fun GlassLink(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    color: Color = GlassTheme.colorScheme.primary,
    enabled: Boolean = true,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val pressed by interactionSource.collectIsPressedAsState()
    val pressProgress by rememberGlassPressProgress(
        interactionSource = interactionSource,
        enabled = enabled,
    )
    val pressScale = 1f + GlassMotion.PRESS_SCALE_DEPTH * pressProgress
    val alpha by animateFloatAsState(
        targetValue = when {
            !enabled -> 0.4f
            pressed -> 0.68f
            else -> 1f
        },
        animationSpec = GlassMotion.smooth(0.14f),
        label = "glassLinkAlpha",
    )
    Row(
        modifier = modifier
            .graphicsLayer {
                scaleX = pressScale
                scaleY = pressScale
            }
            .alpha(alpha)
            .clickable(
                interactionSource = interactionSource,
                indication = null,
                enabled = enabled,
                role = Role.Button,
                onClick = onClick,
            )
            .padding(vertical = 4.dp, horizontal = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = text,
            fontSize = 16.sp,
            fontWeight = FontWeight.SemiBold,
            color = color,
        )
        Spacer(Modifier.width(4.dp))
        Canvas(Modifier.size(14.dp)) {
            val s = 1.4.dp.toPx()
            drawLine(color, Offset(size.width * 0.25f, size.height * 0.75f), Offset(size.width * 0.78f, size.height * 0.22f), s, StrokeCap.Round)
            drawLine(color, Offset(size.width * 0.42f, size.height * 0.22f), Offset(size.width * 0.78f, size.height * 0.22f), s, StrokeCap.Round)
            drawLine(color, Offset(size.width * 0.78f, size.height * 0.22f), Offset(size.width * 0.78f, size.height * 0.58f), s, StrokeCap.Round)
        }
    }
}

/**
 * Mirrors SwiftUI 27 `ControlGroup`: fused capsule toolbar of equal-width tightly related actions
 * separated by subtle hairlines, sharing unified tactile press feedback per segment.
 */
@Composable
fun GlassControlGroup(
    actions: List<Pair<String, () -> Unit>>,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
) {
    if (actions.isEmpty()) return
    val isDark = isGlassDarkTheme()
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val groupShape = remember { LiquidSquircleShape(GlassSurfaceRole.Chrome.cornerRadiusDp.dp) }
    val surfaceMod = if (backdrop != null) {
        Modifier.glassEffect(LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome), groupShape, backdrop, showShadow = true)
    } else {
        Modifier
            // Background-only fill: the fused segments keep their press scale past the group edge.
            .glassBackgroundFill(groupShape, LiquidGlassTokens.inputFill(isDark))
            .border(0.6.dp, LiquidGlassTokens.hairline(isDark), groupShape)
            .glassFallbackEdge(groupShape, isDark, 1f)
    }
    Row(
        modifier = modifier
            .defaultMinSize(minHeight = GlassIconSize.TouchTarget)
            .then(surfaceMod),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        actions.forEachIndexed { idx, (label, onClick) ->
            val interactionSource = remember { MutableInteractionSource() }
            val pressed by interactionSource.collectIsPressedAsState()
            val segPress by rememberGlassPressProgress(interactionSource)
            val segScale = 1f + 0.045f * segPress
            Box(
                modifier = Modifier
                    .weight(1f)
                    .graphicsLayer {
                        scaleX = segScale
                        scaleY = segScale
                    }
                    // Pressed fill only: never clip the label so the segment's press swell is
                    // complete even at the fused group's first/last edge.
                    .glassBackgroundFill(groupShape, if (pressed) LiquidGlassTokens.pressVeil(isDark) else Color.Transparent)
                    .clickable(interactionSource = interactionSource, indication = null, role = Role.Button, onClick = onClick)
                    .padding(horizontal = 12.dp, vertical = 9.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = label,
                    fontSize = 15.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = ink,
                    maxLines = 1,
                    softWrap = false,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            if (idx < actions.lastIndex) {
                Box(
                    modifier = Modifier
                        .size(width = 0.6.dp, height = 18.dp)
                        .background(LiquidGlassTokens.hairline(isDark)),
                )
            }
        }
    }
}
