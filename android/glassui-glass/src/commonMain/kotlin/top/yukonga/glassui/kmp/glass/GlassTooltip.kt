// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Popup
import kotlinx.coroutines.delay
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * A floating LiquidTab glass tooltip pill (mirrors SwiftUI `.help(_:)`).
 *
 * Works cross-platform: shows after a brief hover delay on Desktop/Windows or on long-press on
 * Android, and automatically adapts text contrast against the underlying [backdrop].
 */
@Composable
fun GlassTooltipBox(
    text: String,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    hoverDelayMillis: Long = 380L,
    glass: LiquidGlassEffect = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Popover),
    content: @Composable () -> Unit,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val hovered by interactionSource.collectIsHoveredAsState()
    var longPressed by remember { mutableStateOf(false) }
    var visible by remember { mutableStateOf(false) }
    var triggerBounds by remember { mutableStateOf<Rect?>(null) }
    val overlayHost = LocalGlassOverlayHost.current

    LaunchedEffect(hovered, longPressed) {
        if (hovered) {
            delay(hoverDelayMillis)
            visible = true
        } else if (longPressed) {
            visible = true
            delay(1_800L)
            longPressed = false
            visible = false
        } else {
            visible = false
        }
    }

    if (overlayHost != null) {
        val overlayKey = remember { Any() }
        GlassAnimatedOverlayRegistration(
            key = overlayKey,
            layer = GlassOverlayLayer.Toast,
            visible = visible && text.isNotBlank(),
        ) { compositedBackdrop ->
            AnchoredOverlayContainer(
                anchorBoundsInWindow = triggerBounds,
                preferredEdge = GlassAnchorEdge.Top,
                dismissContentDescription = "Dismiss tooltip",
                onDismissRequest = {
                    longPressed = false
                    visible = false
                },
            ) {
                GlassTooltip(
                    text = text,
                    backdrop = compositedBackdrop ?: backdrop,
                    visible = visible && text.isNotBlank(),
                    glass = glass,
                )
            }
        }
    }

    Box(
        modifier = modifier
            .onGloballyPositioned { coords ->
                if (coords.isAttached) triggerBounds = coords.boundsInWindow()
            }
            .semantics { if (text.isNotBlank()) contentDescription = text }
            .hoverable(interactionSource)
            .pointerInput(Unit) {
                detectTapGestures(
                    onLongPress = { longPressed = true },
                )
            },
    ) {
        content()
        if (overlayHost == null && visible) {
            Popup(
                alignment = Alignment.TopCenter,
                offset = IntOffset(0, -12),
                onDismissRequest = {
                    longPressed = false
                    visible = false
                },
            ) {
                GlassTooltip(
                    text = text,
                    backdrop = backdrop,
                    visible = visible,
                    glass = glass,
                )
            }
        }
    }
}

/** Standalone floating liquid glass tooltip capsule with real enter/exit spring transitions. */
@Composable
fun GlassTooltip(
    text: String,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    visible: Boolean = true,
    glass: LiquidGlassEffect = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Popover),
) {
    val isDark = isGlassDarkTheme()
    val shape = remember { LiquidSquircleShape(CornerSize(50), LiquidGlassTokens.CornerSmoothing) }
    val primaryInk = glassOnChromeInk(isDark)
    val transitionState = LocalGlassOverlayVisibleState.current ?: remember { MutableTransitionState(false) }.also {
        it.targetState = visible
    }

    AnimatedVisibility(
        visibleState = transitionState,
        enter = fadeIn(GlassMotion.tooltipEnter()) + scaleIn(GlassMotion.tooltipEnter(), initialScale = 0.92f),
        exit = fadeOut(GlassMotion.tooltipExit()) + scaleOut(GlassMotion.tooltipExit(), targetScale = 0.94f),
    ) {
        GlassLayeredSurface(
            backdrop = backdrop,
            shape = shape,
            glass = glass,
            modifier = modifier,
            contentModifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
        ) {
            Text(
                text = text,
                style = GlassTheme.textStyles.footnote1,
                color = primaryInk,
                maxLines = 1,
            )
        }
    }
}
