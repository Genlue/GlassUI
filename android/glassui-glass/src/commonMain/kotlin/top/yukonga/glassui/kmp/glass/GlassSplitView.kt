// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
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
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape

/** Layout constraints and geometry for [GlassSplitView]. */
@Immutable
data class GlassSplitLayout(
    val panelSpacing: Dp = 12.dp,
    val panelCornerRadius: Dp = 22.dp,
    val minSidebarWidth: Dp = 180.dp,
    val maxSidebarWidth: Dp = 380.dp,
    val minInspectorWidth: Dp = 220.dp,
    val maxInspectorWidth: Dp = 440.dp,
    val resizable: Boolean = true,
)

/**
 * Adaptive multi-column layout mirroring SwiftUI 27's `NavigationSplitView` + `.inspector`.
 *
 * Main content stays solid; the sidebar and inspector float as AppleGlass panes with live
 * drag handles (`GlassSplitHandle`) whose widths persist while collapsing via AnimatedVisibility.
 */
@Composable
fun GlassSplitView(
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    sidebarVisible: Boolean = true,
    sidebarWidth: Dp = LiquidGlassTokens.SidebarWidth,
    inspectorVisible: Boolean = false,
    inspectorWidth: Dp = LiquidGlassTokens.InspectorWidth,
    layout: GlassSplitLayout = GlassSplitLayout(),
    onSidebarWidthChange: ((Dp) -> Unit)? = null,
    onInspectorWidthChange: ((Dp) -> Unit)? = null,
    glass: LiquidGlass = LiquidGlass.Regular,
    sidebar: (@Composable ColumnScope.() -> Unit)? = null,
    inspector: (@Composable ColumnScope.() -> Unit)? = null,
    content: @Composable BoxScope.() -> Unit,
) {
    val panelSpacing = layout.panelSpacing
    val panelCornerRadius = layout.panelCornerRadius
    val minSidebarWidth = layout.minSidebarWidth
    val maxSidebarWidth = layout.maxSidebarWidth
    val minInspectorWidth = layout.minInspectorWidth
    val maxInspectorWidth = layout.maxInspectorWidth
    val resizable = layout.resizable
    val density = LocalDensity.current
    var resolvedSidebarWidth by remember { mutableStateOf(sidebarWidth.coerceIn(minSidebarWidth, maxSidebarWidth)) }
    var resolvedInspectorWidth by remember { mutableStateOf(inspectorWidth.coerceIn(minInspectorWidth, maxInspectorWidth)) }
    LaunchedEffect(sidebarWidth, minSidebarWidth, maxSidebarWidth) {
        resolvedSidebarWidth = sidebarWidth.coerceIn(minSidebarWidth, maxSidebarWidth)
    }
    LaunchedEffect(inspectorWidth, minInspectorWidth, maxInspectorWidth) {
        resolvedInspectorWidth = inspectorWidth.coerceIn(minInspectorWidth, maxInspectorWidth)
    }
    val panelShape = remember(panelCornerRadius) {
        LiquidSquircleShape(CornerSize(panelCornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    val sidebarGlass = if (glass.role == null) glass.withRole(GlassSurfaceRole.Sidebar) else glass
    val inspectorGlass = if (glass.role == null) {
        LiquidGlass.Overlay.tint(glass.tintColor).withRole(GlassSurfaceRole.Inspector)
    } else {
        glass
    }
    fun deltaDp(deltaPx: Float): Dp = with(density) { deltaPx.toDp() }

    Row(
        modifier = modifier
            .fillMaxSize()
            .padding(panelSpacing),
    ) {
        if (sidebar != null) {
            AnimatedVisibility(
                visible = sidebarVisible,
                enter = fadeIn(GlassMotion.contentFadeIn()) +
                    expandHorizontally(GlassMotion.panelToggle(), expandFrom = Alignment.Start),
                exit = fadeOut(GlassMotion.contentFadeOut()) +
                    shrinkHorizontally(GlassMotion.panelToggle(), shrinkTowards = Alignment.Start),
            ) {
                Column(
                    modifier = Modifier
                        .width(resolvedSidebarWidth)
                        .fillMaxHeight()
                        .glassEffect(
                            glass = sidebarGlass,
                            shape = panelShape,
                            backdrop = backdrop,
                        )
                        .padding(12.dp),
                    content = sidebar,
                )
            }
            if (sidebarVisible && resizable) {
                GlassSplitHandle(
                    onDragDelta = { delta ->
                        val next = (resolvedSidebarWidth + deltaDp(delta))
                            .coerceIn(minSidebarWidth, maxSidebarWidth)
                        if (next != resolvedSidebarWidth) {
                            resolvedSidebarWidth = next
                            onSidebarWidthChange?.invoke(next)
                        }
                    },
                    contentDescription = "Resize sidebar",
                    modifier = Modifier.padding(start = panelSpacing),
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
            if (inspectorVisible && resizable) {
                GlassSplitHandle(
                    onDragDelta = { delta ->
                        val next = (resolvedInspectorWidth - deltaDp(delta))
                            .coerceIn(minInspectorWidth, maxInspectorWidth)
                        if (next != resolvedInspectorWidth) {
                            resolvedInspectorWidth = next
                            onInspectorWidthChange?.invoke(next)
                        }
                    },
                    contentDescription = "Resize inspector",
                    modifier = Modifier.padding(end = panelSpacing),
                )
            }
            AnimatedVisibility(
                visible = inspectorVisible,
                enter = fadeIn(GlassMotion.contentFadeIn()) +
                    expandHorizontally(GlassMotion.panelToggle(), expandFrom = Alignment.End),
                exit = fadeOut(GlassMotion.contentFadeOut()) +
                    shrinkHorizontally(GlassMotion.panelToggle(), shrinkTowards = Alignment.End),
            ) {
                GlassInspector(
                    backdrop = backdrop,
                    modifier = Modifier
                        .width(resolvedInspectorWidth)
                        .fillMaxHeight(),
                    cornerRadius = panelCornerRadius,
                    glass = inspectorGlass,
                    content = inspector,
                )
            }
        }
    }
}

/** Standalone floating AppleGlass inspector pane (mirrors SwiftUI 27 `.inspector`). */
@Composable
fun GlassInspector(
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    cornerRadius: Dp = 22.dp,
    glass: LiquidGlass = LiquidGlass.Overlay.withRole(GlassSurfaceRole.Inspector),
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
