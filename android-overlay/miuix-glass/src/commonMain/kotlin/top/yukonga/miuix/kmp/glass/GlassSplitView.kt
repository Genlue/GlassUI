// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.spring
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape

/**
 * Adaptive multi-column layout mirroring SwiftUI 27's `NavigationSplitView` + `.inspector`.
 *
 * Keeps the main content surface solid for legibility while floating the optional [sidebar]
 * (leading) and [inspector] (trailing) panels as detached LiquidTab glass panes.
 *
 * Designed for Windows/Desktop (Skiko) and wide-screen Android tablets; on compact widths
 * callers may pass `sidebarVisible = false` and drive navigation with [GlassNavigationBar].
 */
@Composable
fun GlassSplitView(
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    sidebarVisible: Boolean = true,
    sidebarWidth: Dp = 240.dp,
    inspectorVisible: Boolean = false,
    inspectorWidth: Dp = 280.dp,
    panelSpacing: Dp = 12.dp,
    panelCornerRadius: Dp = 22.dp,
    glass: LiquidGlass = LiquidGlass.Regular,
    sidebar: (@Composable ColumnScope.() -> Unit)? = null,
    inspector: (@Composable ColumnScope.() -> Unit)? = null,
    content: @Composable BoxScope.() -> Unit,
) {
    val panelShape = remember(panelCornerRadius) {
        LiquidSquircleShape(CornerSize(panelCornerRadius), LiquidGlassTokens.CornerSmoothing)
    }

    Row(
        modifier = modifier
            .fillMaxSize()
            .padding(panelSpacing),
    ) {
        if (sidebar != null) {
            AnimatedVisibility(
                visible = sidebarVisible,
                enter = fadeIn(spring(stiffness = 420f)) +
                    expandHorizontally(spring(dampingRatio = 0.85f, stiffness = 420f), expandFrom = Alignment.Start),
                exit = fadeOut(spring(stiffness = 420f)) +
                    shrinkHorizontally(spring(stiffness = 420f), shrinkTowards = Alignment.Start),
            ) {
                Column(
                    modifier = Modifier
                        .padding(end = panelSpacing)
                        .width(sidebarWidth)
                        .fillMaxHeight()
                        .glassEffect(
                            glass = glass,
                            shape = panelShape,
                            backdrop = backdrop,
                        )
                        .padding(12.dp),
                    content = sidebar,
                )
            }
        }

        Box(
            modifier = Modifier
                .weight(1f)
                .fillMaxHeight(),
            content = content,
        )

        if (inspector != null) {
            AnimatedVisibility(
                visible = inspectorVisible,
                enter = fadeIn(spring(stiffness = 420f)) +
                    expandHorizontally(spring(dampingRatio = 0.85f, stiffness = 420f), expandFrom = Alignment.End),
                exit = fadeOut(spring(stiffness = 420f)) +
                    shrinkHorizontally(spring(stiffness = 420f), shrinkTowards = Alignment.End),
            ) {
                GlassInspector(
                    backdrop = backdrop,
                    modifier = Modifier
                        .padding(start = panelSpacing)
                        .width(inspectorWidth)
                        .fillMaxHeight(),
                    cornerRadius = panelCornerRadius,
                    glass = glass,
                    content = inspector,
                )
            }
        }
    }
}

/**
 * Standalone floating LiquidTab glass inspector pane (mirrors SwiftUI 27 `.inspector`).
 */
@Composable
fun GlassInspector(
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    cornerRadius: Dp = 22.dp,
    glass: LiquidGlass = LiquidGlass.Overlay,
    content: @Composable ColumnScope.() -> Unit,
) {
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    Column(
        modifier = modifier
            .glassEffect(
                glass = glass,
                shape = shape,
                backdrop = backdrop,
            )
            .padding(14.dp),
        content = content,
    )
}
