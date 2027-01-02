// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.coerceAtLeast
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape

/** Mirrors SwiftUI 27 `NavigationSplitViewVisibility`. */
enum class GlassSplitVisibility {
    Automatic,
    DoubleColumn,
    All,
    DetailOnly,
}

/** Resolved pane visibility & clamped column widths produced by [resolveGlassSplitMode]. */
@Immutable
internal data class GlassSplitResolvedState(
    val isCompact: Boolean,
    val showSidebar: Boolean,
    val showDetail: Boolean,
    val showInspector: Boolean,
    val sidebarWidth: Dp,
    val inspectorWidth: Dp,
)

/**
 * Pure adaptive solver for [GlassSplitView]:
 * - Below [layout.compactBreakpoint], renders a single full-width pane (never crushing detail to
 *   0 dp or wrapping titles vertically).
 * - Above [layout.compactBreakpoint], reserves at least [layout.minDetailWidth] for the detail
 *   column by gracefully clamping sidebar/inspector widths (or collapsing inspector first).
 */
internal fun resolveGlassSplitMode(
    availableWidth: Dp,
    layout: GlassSplitLayout,
    visibility: GlassSplitVisibility,
    hasSidebar: Boolean,
    hasInspector: Boolean,
    sidebarVisible: Boolean,
    inspectorVisible: Boolean,
    desiredSidebarWidth: Dp,
    desiredInspectorWidth: Dp,
): GlassSplitResolvedState {
    val wantSidebar = hasSidebar && sidebarVisible && visibility != GlassSplitVisibility.DetailOnly
    val wantInspector = hasInspector && inspectorVisible && visibility != GlassSplitVisibility.DetailOnly && visibility != GlassSplitVisibility.DoubleColumn
    val isCompact = availableWidth < layout.compactBreakpoint
    if (isCompact) {
        return when {
            wantInspector -> GlassSplitResolvedState(true, false, false, true, availableWidth, availableWidth)
            wantSidebar -> GlassSplitResolvedState(true, true, false, false, availableWidth, 0.dp)
            else -> GlassSplitResolvedState(true, false, true, false, 0.dp, 0.dp)
        }
    }

    val handleOverhead = (if (layout.resizable) 12.dp + layout.panelSpacing else 0.dp)
    val contentBudget = (availableWidth - layout.panelSpacing * 2).coerceAtLeast(0.dp)
    var sWidth = if (wantSidebar) desiredSidebarWidth.coerceIn(layout.minSidebarWidth, layout.maxSidebarWidth) else 0.dp
    var iWidth = if (wantInspector) desiredInspectorWidth.coerceIn(layout.minInspectorWidth, layout.maxInspectorWidth) else 0.dp
    var showS = wantSidebar
    var showI = wantInspector

    fun required(): Dp =
        (if (showS) sWidth + handleOverhead else 0.dp) +
            (if (showI) iWidth + handleOverhead else 0.dp) +
            layout.minDetailWidth

    if (required() > contentBudget && showS && showI) {
        val excess = required() - contentBudget
        val shrinkI = excess.coerceAtMost((iWidth - layout.minInspectorWidth).coerceAtLeast(0.dp))
        iWidth -= shrinkI
        val rem = (excess - shrinkI).coerceAtLeast(0.dp)
        val shrinkS = rem.coerceAtMost((sWidth - layout.minSidebarWidth).coerceAtLeast(0.dp))
        sWidth -= shrinkS
        if (required() > contentBudget) {
            showI = false
            iWidth = 0.dp
        }
    }
    if (required() > contentBudget && showS) {
        val maxSide = (contentBudget - layout.minDetailWidth - handleOverhead).coerceAtLeast(0.dp)
        if (maxSide < layout.minSidebarWidth * 0.8f) {
            showS = false
            sWidth = 0.dp
        } else {
            sWidth = sWidth.coerceAtMost(maxSide)
        }
    }
    if (required() > contentBudget && showI) {
        val maxInsp = (contentBudget - layout.minDetailWidth - handleOverhead).coerceAtLeast(0.dp)
        if (maxInsp < layout.minInspectorWidth * 0.8f) {
            showI = false
            iWidth = 0.dp
        } else {
            iWidth = iWidth.coerceAtMost(maxInsp)
        }
    }

    return GlassSplitResolvedState(
        isCompact = false,
        showSidebar = showS,
        showDetail = true,
        showInspector = showI,
        sidebarWidth = sWidth,
        inspectorWidth = iWidth,
    )
}

/** Layout constraints and geometry for [GlassSplitView]. */
@Immutable
data class GlassSplitLayout(
    val panelSpacing: Dp = 12.dp,
    val panelCornerRadius: Dp = 22.dp,
    val minSidebarWidth: Dp = 180.dp,
    val maxSidebarWidth: Dp = 380.dp,
    val minInspectorWidth: Dp = 220.dp,
    val maxInspectorWidth: Dp = 440.dp,
    val minDetailWidth: Dp = 200.dp,
    val compactBreakpoint: Dp = 600.dp,
    val resizable: Boolean = true,
)

/**
 * Adaptive multi-column layout mirroring SwiftUI 27's `NavigationSplitView` + `.inspector`.
 *
 * Below [GlassSplitLayout.compactBreakpoint] (e.g. portrait phones), gracefully adapts to a
 * single full-width pane instead of crushing the detail column to `0.dp`.
 *
 * Sidebar and inspector are **embedded content panels** and therefore default to
 * [GlassSurfaceStyle.Solid] (opaque card surface + hairline outline). Pass
 * [GlassSurfaceStyle.Glass] to opt a pane back into floating Liquid Glass.
 */
@Composable
fun GlassSplitView(
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    style: GlassSurfaceStyle = GlassSurfaceStyle.Solid,
    visibility: GlassSplitVisibility = GlassSplitVisibility.Automatic,
    sidebarVisible: Boolean = true,
    sidebarWidth: Dp = LiquidGlassTokens.SidebarWidth,
    inspectorVisible: Boolean = false,
    inspectorWidth: Dp = LiquidGlassTokens.InspectorWidth,
    layout: GlassSplitLayout = GlassSplitLayout(),
    onSidebarWidthChange: ((Dp) -> Unit)? = null,
    onInspectorWidthChange: ((Dp) -> Unit)? = null,
    glass: LiquidGlassEffect = LiquidGlassEffect.Regular,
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
        val base = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Inspector)
        glass.tint?.let { base.tint(it) } ?: base
    } else {
        glass
    }
    fun deltaDp(deltaPx: Float): Dp = with(density) { deltaPx.toDp() }

    BoxWithConstraints(
        modifier = modifier
            .fillMaxSize()
            .padding(panelSpacing),
    ) {
        val state = resolveGlassSplitMode(
            availableWidth = maxWidth + panelSpacing * 2,
            layout = layout,
            visibility = visibility,
            hasSidebar = sidebar != null,
            hasInspector = inspector != null,
            sidebarVisible = sidebarVisible,
            inspectorVisible = inspectorVisible,
            desiredSidebarWidth = resolvedSidebarWidth,
            desiredInspectorWidth = resolvedInspectorWidth,
        )

        if (state.isCompact) {
            when {
                state.showInspector && inspector != null -> GlassInspector(
                    backdrop = backdrop,
                    modifier = Modifier.fillMaxSize(),
                    cornerRadius = panelCornerRadius,
                    style = style,
                    glass = inspectorGlass,
                    content = inspector,
                )
                state.showSidebar && sidebar != null -> Column(
                    modifier = Modifier
                        .fillMaxSize()
                        .then(Modifier.glassSplitPanel(style, panelShape, backdrop, sidebarGlass))
                        .padding(12.dp),
                    content = sidebar,
                )
                else -> Box(modifier = Modifier.fillMaxSize(), content = content)
            }
        } else {
            Row(modifier = Modifier.fillMaxSize()) {
                if (sidebar != null) {
                    AnimatedVisibility(
                        visible = state.showSidebar,
                        enter = fadeIn(GlassMotion.contentFadeIn()) +
                            expandHorizontally(GlassMotion.panelToggle(), expandFrom = Alignment.Start),
                        exit = fadeOut(GlassMotion.contentFadeOut()) +
                            shrinkHorizontally(GlassMotion.panelToggle(), shrinkTowards = Alignment.Start),
                    ) {
                        Column(
                            modifier = Modifier
                                .width(state.sidebarWidth)
                                .fillMaxHeight()
                                .then(Modifier.glassSplitPanel(style, panelShape, backdrop, sidebarGlass))
                                .padding(12.dp),
                            content = sidebar,
                        )
                    }
                    if (state.showSidebar && resizable) {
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

                if (state.showDetail) {
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight(),
                        content = content,
                    )
                }

                if (inspector != null) {
                    if (state.showInspector && resizable) {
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
                        visible = state.showInspector,
                        enter = fadeIn(GlassMotion.contentFadeIn()) +
                            expandHorizontally(GlassMotion.panelToggle(), expandFrom = Alignment.End),
                        exit = fadeOut(GlassMotion.contentFadeOut()) +
                            shrinkHorizontally(GlassMotion.panelToggle(), shrinkTowards = Alignment.End),
                    ) {
                        GlassInspector(
                            backdrop = backdrop,
                            modifier = Modifier
                                .width(state.inspectorWidth)
                                .fillMaxHeight(),
                            cornerRadius = panelCornerRadius,
                            style = style,
                            glass = inspectorGlass,
                            content = inspector,
                        )
                    }
                }
            }
        }
    }
}

/**
 * Inspector pane (mirrors SwiftUI 27 `.inspector`).
 *
 * Defaults to [GlassSurfaceStyle.Solid]: the inspector is an embedded content panel, so it draws an
 * opaque card surface + hairline outline rather than glass. Pass [GlassSurfaceStyle.Glass] to make
 * it a floating Liquid Glass pane.
 */
@Composable
fun GlassInspector(
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    cornerRadius: Dp = 22.dp,
    style: GlassSurfaceStyle = GlassSurfaceStyle.Solid,
    glass: LiquidGlassEffect = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Inspector),
    content: @Composable ColumnScope.() -> Unit,
) {
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    Column(
        modifier = modifier
            .then(Modifier.glassSplitPanel(style, shape, backdrop, glass))
            .padding(16.dp),
        content = content,
    )
}

/** Solid (default) or glass treatment for an embedded split-view pane. */
@Composable
private fun Modifier.glassSplitPanel(
    style: GlassSurfaceStyle,
    shape: Shape,
    backdrop: Backdrop?,
    glass: LiquidGlassEffect,
): Modifier {
    if (style == GlassSurfaceStyle.Glass) {
        return glassEffect(
            effect = glass,
            shape = shape,
            backdrop = backdrop,
        )
    }
    val isDark = isGlassDarkTheme()
    return clip(shape)
        .background(LiquidGlassTokens.cardBackground(isDark))
        .border(0.6.dp, LiquidGlassTokens.cardBorder(isDark), shape)
}
