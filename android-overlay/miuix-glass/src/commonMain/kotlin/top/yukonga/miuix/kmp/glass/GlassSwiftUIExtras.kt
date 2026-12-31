// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.blur.BlurDefaults
import top.yukonga.miuix.kmp.blur.textureBlur
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.More
import top.yukonga.miuix.kmp.material.GlassSurfaceRole
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.material.LocalReduceTransparency
import top.yukonga.miuix.kmp.symbol.toImageVector
import top.yukonga.miuix.kmp.theme.MiuixTheme
import kotlin.math.roundToInt

/**
 * Mirrors SwiftUI 27 `GroupBox`: inset labeled card with optional leading icon & trailing action.
 */
@Composable
fun GlassGroupBox(
    label: String,
    modifier: Modifier = Modifier,
    icon: (@Composable (Color) -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val shape = LiquidSquircleShape(CornerSize(20.dp), LiquidGlassTokens.CornerSmoothing)
    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .border(0.6.dp, LiquidGlassTokens.hairline(isDark), shape)
            .padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                if (icon != null) icon(MiuixTheme.colorScheme.primary)
                Text(label, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = ink)
            }
            trailing?.invoke()
        }
        content()
    }
}

/**
 * Mirrors SwiftUI 27 `.contentTransition(.numericText())` rolling digit animation.
 */
@Composable
fun GlassNumericText(
    value: Int,
    modifier: Modifier = Modifier,
    prefix: String = "",
    suffix: String = "",
    color: Color = Color.Unspecified,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val resolvedColor = if (color != Color.Unspecified) color else LiquidGlassTokens.primaryInk(isDark)
    Row(modifier = modifier, verticalAlignment = Alignment.CenterVertically) {
        if (prefix.isNotEmpty()) Text(prefix, fontSize = 20.sp, fontWeight = FontWeight.SemiBold, color = resolvedColor)
        AnimatedContent(
            targetState = value,
            transitionSpec = {
                if (targetState >= initialState) {
                    (slideInVertically(GlassMotion.snappy(0.32f)) { it / 2 } + fadeIn(GlassMotion.contentFadeIn())) togetherWith
                        (slideOutVertically(GlassMotion.smooth(0.24f)) { -it / 2 } + fadeOut(GlassMotion.contentFadeOut()))
                } else {
                    (slideInVertically(GlassMotion.snappy(0.32f)) { -it / 2 } + fadeIn(GlassMotion.contentFadeIn())) togetherWith
                        (slideOutVertically(GlassMotion.smooth(0.24f)) { it / 2 } + fadeOut(GlassMotion.contentFadeOut()))
                }
            },
            label = "numericRoll",
        ) { v ->
            Text(v.toString(), fontSize = 22.sp, fontWeight = FontWeight.Bold, color = resolvedColor)
        }
        if (suffix.isNotEmpty()) Text(suffix, fontSize = 14.sp, color = resolvedColor.copy(alpha = 0.72f))
    }
}

enum class GlassStatusState { Online, Away, Busy, Offline }

/** Pulsing status indicator dot mirroring macOS/iOS presence badges. */
@Composable
fun GlassStatusDot(
    state: GlassStatusState,
    label: String? = null,
    modifier: Modifier = Modifier,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val color = when (state) {
        GlassStatusState.Online -> Color(0xFF34C759)
        GlassStatusState.Away -> Color(0xFFFF9F0A)
        GlassStatusState.Busy -> Color(0xFFFF3B30)
        GlassStatusState.Offline -> Color(0xFF8E8E93)
    }
    val inf = rememberInfiniteTransition(label = "statusPulse")
    val pulse by inf.animateFloat(
        initialValue = 1f,
        targetValue = 1.9f,
        animationSpec = infiniteRepeatable(tween(1500, easing = LinearEasing), RepeatMode.Restart),
        label = "pulseScale",
    )
    Row(modifier = modifier, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Box(Modifier.size(16.dp), contentAlignment = Alignment.Center) {
            if (state == GlassStatusState.Online) {
                Box(
                    Modifier
                        .size(8.dp)
                        .graphicsLayer {
                            scaleX = pulse
                            scaleY = pulse
                            alpha = (1.9f - pulse).coerceIn(0f, 0.45f)
                        }
                        .clip(CircleShape)
                        .background(color),
                )
            }
            Box(Modifier.size(8.dp).clip(CircleShape).background(color))
        }
        if (label != null) {
            Text(label, fontSize = 13.sp, color = LiquidGlassTokens.primaryInk(isDark))
        }
    }
}

/** Mirrors SwiftUI 27 `TipKit` inline tip banner with dismiss button and sparkle SVG icon. */
@Composable
fun GlassTipView(
    visible: Boolean,
    title: String,
    message: String,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val accent = MiuixTheme.colorScheme.primary
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    val shape = LiquidSquircleShape(CornerSize(20.dp), LiquidGlassTokens.CornerSmoothing)
    AnimatedVisibility(
        visible = visible,
        enter = fadeIn(GlassMotion.contentFadeIn()) + scaleIn(GlassMotion.menuEnter(), initialScale = 0.94f),
        exit = fadeOut(GlassMotion.contentFadeOut()) + scaleOut(GlassMotion.menuExit(), targetScale = 0.94f),
    ) {
        Row(
            modifier = modifier
                .fillMaxWidth()
                .clip(shape)
                .background(accent.copy(alpha = if (isDark) 0.16f else 0.09f))
                .border(0.6.dp, accent.copy(alpha = 0.28f), shape)
                .padding(14.dp),
            verticalAlignment = Alignment.Top,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Box(
                modifier = Modifier.size(30.dp).clip(CircleShape).background(accent.copy(alpha = 0.20f)),
                contentAlignment = Alignment.Center,
            ) {
                GlassSymbols.Sparkles(color = accent, size = 16.dp)
            }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                Text(title, fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = ink)
                Text(message, fontSize = 12.sp, color = muted)
                if (actionLabel != null && onAction != null) {
                    Text(
                        text = actionLabel,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = accent,
                        modifier = Modifier.padding(top = 4.dp).clickable { onAction() },
                    )
                }
            }
            Box(
                modifier = Modifier.size(24.dp).clip(CircleShape).clickable { onDismiss() },
                contentAlignment = Alignment.Center,
            ) {
                GlassSymbols.Close(color = muted, size = 11.dp)
            }
        }
    }
}

/**
 * Mirrors iOS 27 Dynamic Island / Live Activity expandable pill.
 */
@Composable
fun GlassDynamicIslandBanner(
    expanded: Boolean,
    onToggle: () -> Unit,
    title: String,
    subtitle: String,
    modifier: Modifier = Modifier,
    progress: Float = 0.62f,
) {
    val accent = Color(0xFF34C759)
    val shape = LiquidSquircleShape(CornerSize(if (expanded) 28.dp else 50.dp), LiquidGlassTokens.CornerSmoothing)
    Column(
        modifier = modifier
            .fillMaxWidth(if (expanded) 1f else 0.62f)
            .clip(shape)
            .background(Color(0xFF0A0A0C))
            .border(0.6.dp, Color.White.copy(alpha = 0.14f), shape)
            .clickable { onToggle() }
            .padding(horizontal = if (expanded) 16.dp else 14.dp, vertical = if (expanded) 14.dp else 9.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(Modifier.size(8.dp).clip(CircleShape).background(accent))
                Text(title, fontSize = if (expanded) 14.sp else 12.sp, fontWeight = FontWeight.SemiBold, color = Color.White, maxLines = 1)
            }
            Text("${(progress * 100).roundToInt()}%", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = accent)
        }
        AnimatedVisibility(
            visible = expanded,
            enter = fadeIn(GlassMotion.contentFadeIn()),
            exit = fadeOut(GlassMotion.contentFadeOut()),
        ) {
            Column(Modifier.padding(top = 10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(subtitle, fontSize = 12.sp, color = Color.White.copy(alpha = 0.72f))
                GlassProgressView(progress = progress, accentColor = accent)
            }
        }
    }
}

/**
 * Mirrors iOS 27 top floating notification banner with smooth slide-in & swipe-up dismiss.
 */
@Composable
fun GlassNotificationBanner(
    visible: Boolean,
    title: String,
    body: String,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    timestamp: String? = null,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    var dragY by remember { mutableFloatStateOf(0f) }
    val shape = LiquidSquircleShape(CornerSize(24.dp), LiquidGlassTokens.CornerSmoothing)

    AnimatedVisibility(
        visible = visible,
        modifier = modifier.fillMaxWidth().padding(horizontal = 16.dp),
        enter = slideInVertically(GlassMotion.toastEnter()) { -it } + fadeIn(GlassMotion.contentFadeIn()),
        exit = slideOutVertically(GlassMotion.toastExit()) { -it } + fadeOut(GlassMotion.contentFadeOut()),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .offset { IntOffset(0, dragY.roundToInt().coerceAtMost(0)) }
                .glassEffect(LiquidGlass.Overlay.withRole(GlassSurfaceRole.Toast), shape, backdrop)
                .pointerInput(onDismiss) {
                    detectVerticalDragGestures(
                        onDragEnd = {
                            if (dragY < -45f) onDismiss()
                            dragY = 0f
                        },
                        onVerticalDrag = { _, d -> dragY = (dragY + d).coerceAtMost(0f) },
                    )
                }
                .clickable { onDismiss() }
                .padding(horizontal = 14.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Box(
                modifier = Modifier.size(36.dp).clip(LiquidSquircleShape(CornerSize(10.dp), LiquidGlassTokens.CornerSmoothing)).background(MiuixTheme.colorScheme.primary),
                contentAlignment = Alignment.Center,
            ) {
                GlassSymbols.Bell(color = Color.White, size = 18.dp)
            }
            Column(Modifier.weight(1f)) {
                Text(title, fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = ink, maxLines = 1)
                Text(body, fontSize = 12.sp, color = muted, maxLines = 2, overflow = TextOverflow.Ellipsis)
            }
            if (!timestamp.isNullOrBlank()) {
                Text(timestamp, fontSize = 11.sp, color = muted)
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 horizontal snapping paging carousel (`.scrollTargetBehavior(.paging)`).
 */
@Composable
fun GlassCarousel(
    items: List<Pair<String, String>>,
    modifier: Modifier = Modifier,
) {
    if (items.isEmpty()) return
    var active by remember { mutableIntStateOf(0) }
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val colors = listOf(Color(0xFF007AFF), Color(0xFF34C759), Color(0xFFFF9500), Color(0xFF5856D6))
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        AnimatedContent(
            targetState = active,
            transitionSpec = {
                if (targetState >= initialState) {
                    (slideInHorizontally(GlassMotion.carouselSnap()) { it / 2 } + fadeIn(GlassMotion.contentFadeIn())) togetherWith
                        (slideOutHorizontally(GlassMotion.carouselSnap()) { -it / 2 } + fadeOut(GlassMotion.contentFadeOut()))
                } else {
                    (slideInHorizontally(GlassMotion.carouselSnap()) { -it / 2 } + fadeIn(GlassMotion.contentFadeIn())) togetherWith
                        (slideOutHorizontally(GlassMotion.carouselSnap()) { it / 2 } + fadeOut(GlassMotion.contentFadeOut()))
                }
            },
            label = "carouselCard",
        ) { idx ->
            val (title, sub) = items[idx]
            val c = colors[idx % colors.size]
            val shape = LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(92.dp)
                    .clip(shape)
                    .background(c.copy(alpha = if (isDark) 0.28f else 0.14f))
                    .border(0.6.dp, c.copy(alpha = 0.35f), shape)
                    .clickable { active = (active + 1) % items.size }
                    .padding(16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column {
                    Text(title, fontSize = 17.sp, fontWeight = FontWeight.Bold, color = LiquidGlassTokens.primaryInk(isDark))
                    Spacer(Modifier.height(4.dp))
                    Text(sub, fontSize = 12.sp, color = LiquidGlassTokens.secondaryInk(isDark))
                }
                GlassSymbols.ChevronRight(color = c, size = 18.dp)
            }
        }
        GlassPagination(pageCount = items.size, currentPage = active, onPageChange = { active = it })
    }
}

/**
 * Mirrors SwiftUI 27 `.refreshable` interactive spring pull-to-refresh strip.
 */
@Composable
fun GlassPullToRefreshButton(
    refreshing: Boolean,
    onRefresh: () -> Unit,
    modifier: Modifier = Modifier,
    idleLabel: String = "Pull to refresh",
    refreshingLabel: String = "Refreshing...",
) {
    val accent = MiuixTheme.colorScheme.primary
    GlassButton(
        text = if (refreshing) refreshingLabel else idleLabel,
        onClick = onRefresh,
        modifier = modifier,
        loading = refreshing,
        style = GlassButtonStyle.Tinted,
        leadingIcon = if (!refreshing) ({ GlassSymbols.Refresh(color = accent, size = 15.dp) }) else null,
    )
}

/**
 * Mirrors SwiftUI 27 `NavigationStack` + `NavigationLink` with smooth push/pop slide transition.
 */
@Composable
fun GlassNavigationStackDemo(
    rootTitle: String,
    items: List<Pair<String, String>>,
    modifier: Modifier = Modifier,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    var stack by remember { mutableStateOf<List<Pair<String, String>>>(emptyList()) }
    val shape = LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing)

    Box(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(LiquidGlassTokens.cardBackground(isDark))
            .padding(14.dp),
    ) {
        AnimatedContent(
            targetState = stack.lastOrNull(),
            transitionSpec = {
                if (targetState != null) {
                    (slideInHorizontally(GlassMotion.navStackPush()) { it / 2 } + fadeIn(GlassMotion.contentFadeIn())) togetherWith
                        (slideOutHorizontally(GlassMotion.navStackPush()) { -it / 3 } + fadeOut(GlassMotion.contentFadeOut()))
                } else {
                    (slideInHorizontally(GlassMotion.navStackPush()) { -it / 3 } + fadeIn(GlassMotion.contentFadeIn())) togetherWith
                        (slideOutHorizontally(GlassMotion.navStackPush()) { it / 2 } + fadeOut(GlassMotion.contentFadeOut()))
                }
            },
            label = "navStack",
        ) { current ->
            if (current == null) {
                Column {
                    Text(rootTitle, fontSize = 16.sp, fontWeight = FontWeight.Bold, color = ink, modifier = Modifier.padding(bottom = 6.dp))
                    items.forEachIndexed { idx, pair ->
                        GlassListRow(
                            title = pair.first,
                            subtitle = pair.second,
                            onClick = { stack = stack + pair },
                        )
                        if (idx < items.lastIndex) GlassDivider()
                    }
                }
            } else {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        modifier = Modifier
                            .clip(CircleShape)
                            .clickable { stack = stack.dropLast(1) }
                            .padding(vertical = 4.dp, horizontal = 2.dp),
                    ) {
                        GlassSymbols.ChevronLeft(color = MiuixTheme.colorScheme.primary, size = 15.dp)
                        Spacer(Modifier.width(4.dp))
                        Text(rootTitle, fontSize = 14.sp, fontWeight = FontWeight.Medium, color = MiuixTheme.colorScheme.primary)
                    }
                    Text(current.first, fontSize = 18.sp, fontWeight = FontWeight.Bold, color = ink)
                    Text(current.second, fontSize = 13.sp, color = muted)
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `ToolbarOverflowMenu` (`...` glass capsule menu button).
 *
 * @param backdrop Backdrop sampled by the capsule button itself.
 * @param menuBackdrop Backdrop sampled by the popup menu once expanded. Defaults to [backdrop];
 *   pass the raw page backdrop when the button uses a bar-composited backdrop such as
 *   [LocalGlassChromeBackdrop], because the menu is drawn outside the bar's own layer bounds.
 */

/**
 * Mirrors SwiftUI 27's responsive toolbar overflow: [actions] that fit stay inline as compact
 * AppleGlass icon capsules, the last [pinnedTailCount] are kept at the tail whenever possible, and
 * earlier actions automatically fold into the `...` overflow menu as width shrinks.
 *
 * [items] are always overflow-only entries (backwards compatible with the simple toolbar menu).
 * @param pinnedTailCount Number of trailing [actions] pinned to the bar tail (Windows `draw_responsive`).
 */
@Composable
fun GlassToolbarOverflowMenu(
    items: List<GlassContextMenuItem>,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    modifier: Modifier = Modifier,
    menuBackdrop: Backdrop? = backdrop,
    actions: List<GlassContextMenuItem> = emptyList(),
    pinnedTailCount: Int = 0,
    actionSize: Dp = 44.dp,
    actionSpacing: Dp = 6.dp,
    trigger: (@Composable (open: () -> Unit) -> Unit)? = null,
) {
    var expanded by remember { mutableStateOf(false) }
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    BoxWithConstraints(modifier = modifier) {
        val gapPx = with(LocalDensity.current) { actionSpacing.toPx() }
        val actionPx = with(LocalDensity.current) { actionSize.toPx() }
        val pinnedCount = pinnedTailCount.coerceIn(0, actions.size)
        val flexible = actions.dropLast(pinnedCount)
        val pinned = actions.takeLast(pinnedCount)
        val maxPx = constraints.maxWidth.toFloat()
        val flexibleFitNoOverflow = flexible.size * (actionPx + gapPx) <= maxPx - pinned.size * (actionPx + gapPx)
        val overflowNeeded: Boolean
        val visibleFlexibleCount: Int
        if (items.isEmpty() && flexibleFitNoOverflow) {
            overflowNeeded = false
            visibleFlexibleCount = flexible.size
        } else {
            overflowNeeded = items.isNotEmpty() || flexible.isNotEmpty()
            var used = actionPx + gapPx
            var fit = 0
            for (index in flexible.indices.reversed()) {
                if (used + actionPx + gapPx <= maxPx - pinned.size * (actionPx + gapPx)) {
                    used += actionPx + gapPx
                    fit++
                } else {
                    break
                }
            }
            visibleFlexibleCount = fit
        }
        val visibleFlexible = flexible.takeLast(visibleFlexibleCount)
        val collapsedFlexible = flexible.dropLast(visibleFlexibleCount)
        val overflowItems = remember(items, collapsedFlexible) { items + collapsedFlexible }
        val showOverflow = overflowNeeded && overflowItems.isNotEmpty()
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(actionSpacing),
        ) {
            (visibleFlexible + pinned).forEachIndexed { index, item ->
                val interactionSource = remember(item) { MutableInteractionSource() }
                Box(
                    modifier = Modifier
                        .size(actionSize)
                        .glassEffect(
                            glass = LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome).interactive(),
                            shape = CircleShape,
                            backdrop = backdrop,
                            interactionSource = interactionSource,
                        )
                        .clickable(
                            enabled = item.enabled,
                            role = Role.Button,
                            interactionSource = interactionSource,
                            indication = null,
                            onClick = item.onClick,
                        )
                        .semantics { contentDescription = item.label },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = item.icon ?: MiuixIcons.Symbol.More.toImageVector(),
                        contentDescription = null,
                        tint = if (item.enabled) ink else ink.copy(alpha = 0.38f),
                        modifier = Modifier.size(18.dp),
                    )
                }
            }
            if (showOverflow) {
                if (trigger != null) {
                    Box(modifier = Modifier.size(actionSize), contentAlignment = Alignment.Center) {
                        trigger { expanded = true }
                    }
                } else {
                    val interactionSource = remember { MutableInteractionSource() }
                    Box(
                        modifier = Modifier
                            .size(actionSize)
                            .glassEffect(
                                glass = LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome).interactive(),
                                shape = CircleShape,
                                backdrop = backdrop,
                                interactionSource = interactionSource,
                            )
                            .clickable(
                                role = Role.Button,
                                interactionSource = interactionSource,
                                indication = null,
                            ) { expanded = !expanded }
                            .semantics { contentDescription = "More" },
                        contentAlignment = Alignment.Center,
                    ) {
                        GlassSymbols.More(color = ink, size = 18.dp)
                    }
                }
            }
        }
        GlassContextMenu(
            expanded = expanded && showOverflow,
            items = overflowItems,
            onDismissRequest = { expanded = false },
            backdrop = menuBackdrop,
        )
    }
}

/**
 * Mirrors iOS 27 `TabView` `bottomAccessory` mini-player pill with interactive Play/Pause/Skip.
 */
@Composable
fun GlassTabBarAccessory(
    title: String,
    artist: String,
    playing: Boolean,
    onTogglePlay: () -> Unit,
    onNext: () -> Unit,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    modifier: Modifier = Modifier,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    val accessoryShape = remember { LiquidSquircleShape(GlassSurfaceRole.TabBar.cornerRadiusDp.dp) }
    val surfaceMod = if (backdrop != null) {
        Modifier.glassEffect(LiquidGlass.Regular.withRole(GlassSurfaceRole.TabBar), accessoryShape, backdrop)
    } else {
        Modifier
            .clip(accessoryShape)
            .background(LiquidGlassTokens.cardBackground(isDark))
            .border(0.6.dp, LiquidGlassTokens.hairline(isDark), accessoryShape)
    }
    Row(
        modifier = modifier
            .fillMaxWidth()
            .then(surfaceMod)
            .padding(horizontal = 12.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(CircleShape)
                .background(MiuixTheme.colorScheme.primary.copy(alpha = 0.85f)),
            contentAlignment = Alignment.Center,
        ) {
            GlassSymbols.Sparkles(color = Color.White, size = 16.dp)
        }
        Column(Modifier.weight(1f)) {
            Text(title, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(artist, fontSize = 11.sp, color = muted, maxLines = 1)
        }
        val playInteraction = remember { MutableInteractionSource() }
        val playProgress by rememberGlassPressProgress(playInteraction)
        val nextInteraction = remember { MutableInteractionSource() }
        val nextProgress by rememberGlassPressProgress(nextInteraction)
        Box(
            modifier = Modifier
                .size(34.dp)
                .graphicsLayer {
                    val scale = 1f - 0.12f * playProgress
                    scaleX = scale
                    scaleY = scale
                }
                .clip(CircleShape)
                .background(if (playProgress > 0.01f) ink.copy(alpha = 0.10f * playProgress) else Color.Transparent)
                .semantics { contentDescription = if (playing) "Pause" else "Play" }
                .clickable(interactionSource = playInteraction, indication = null) { onTogglePlay() },
            contentAlignment = Alignment.Center,
        ) {
            AnimatedContent(
                targetState = playing,
                transitionSpec = { fadeIn(GlassMotion.contentFadeIn()) togetherWith fadeOut(GlassMotion.contentFadeOut()) },
                label = "tabAccessoryPlay",
            ) { isPlaying ->
                if (isPlaying) GlassSymbols.Pause(color = ink, size = 15.dp) else GlassSymbols.Play(color = ink, size = 15.dp)
            }
        }
        Box(
            modifier = Modifier
                .size(34.dp)
                .graphicsLayer {
                    val scale = 1f - 0.12f * nextProgress
                    scaleX = scale
                    scaleY = scale
                }
                .clip(CircleShape)
                .background(if (nextProgress > 0.01f) ink.copy(alpha = 0.10f * nextProgress) else Color.Transparent)
                .semantics { contentDescription = "Next" }
                .clickable(interactionSource = nextInteraction, indication = null) { onNext() },
            contentAlignment = Alignment.Center,
        ) {
            GlassSymbols.SkipForward(color = ink, size = 15.dp)
        }
    }
}

/**
 * Mirrors iOS 27 `EditMode` selection bar for multi-select lists.
 */
@Composable
fun GlassEditModeBar(
    selectedCount: Int,
    onSelectAll: () -> Unit,
    onDelete: () -> Unit,
    modifier: Modifier = Modifier,
    selectedCountLabel: (Int) -> String = { "$it selected" },
    selectAllLabel: String = "Select All",
    deleteLabel: String = "Delete",
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(CircleShape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(selectedCountLabel(selectedCount), fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = LiquidGlassTokens.primaryInk(isDark))
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(selectAllLabel, fontSize = 13.sp, color = MiuixTheme.colorScheme.primary, modifier = Modifier.clickable { onSelectAll() })
            Box(
                modifier = Modifier.clip(CircleShape).background(Color(0xFFFF3B30).copy(alpha = if (selectedCount > 0) 0.16f else 0.06f)).clickable(enabled = selectedCount > 0) { onDelete() }.padding(horizontal = 10.dp, vertical = 4.dp),
            ) {
                Text(deleteLabel, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = Color(0xFFFF3B30).copy(alpha = if (selectedCount > 0) 1f else 0.4f))
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 Charts Heatmap matrix with tap-to-inspect cell intensity.
 */
@Composable
fun GlassHeatmapChart(
    matrix: List<List<Float>>,
    modifier: Modifier = Modifier,
    color: Color = MiuixTheme.colorScheme.primary,
) {
    var picked by remember { mutableStateOf<Pair<Int, Int>?>(null) }
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(5.dp)) {
        if (picked != null) {
            val (r, c) = picked!!
            val v = matrix.getOrNull(r)?.getOrNull(c) ?: 0f
            GlassBadge("R${r + 1}C${c + 1}: ${(v * 100).roundToInt()}%", color = color)
        }
        matrix.forEachIndexed { r, row ->
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                row.forEachIndexed { c, v ->
                    val isSel = picked == (r to c)
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(22.dp)
                            .clip(LiquidSquircleShape(CornerSize(6.dp), LiquidGlassTokens.CornerSmoothing))
                            .background(color.copy(alpha = (0.10f + v.coerceIn(0f, 1f) * 0.85f)))
                            .border(if (isSel) 1.5.dp else 0.dp, if (isSel) Color.White else Color.Transparent, LiquidSquircleShape(CornerSize(6.dp), LiquidGlassTokens.CornerSmoothing))
                            .clickable { picked = if (isSel) null else (r to c) },
                    )
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 Charts `PointMark` scatter plot.
 */
@Composable
fun GlassScatterChart(
    points: List<Pair<Float, Float>>,
    modifier: Modifier = Modifier,
    color: Color = MiuixTheme.colorScheme.primary,
    height: Dp = 100.dp,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    Canvas(modifier = modifier.fillMaxWidth().height(height)) {
        val grid = if (isDark) Color.White.copy(alpha = 0.08f) else Color.Black.copy(alpha = 0.06f)
        listOf(0.25f, 0.5f, 0.75f).forEach { f ->
            drawLine(grid, Offset(0f, size.height * f), Offset(size.width, size.height * f), 1.dp.toPx())
        }
        points.forEach { (x, y) ->
            val px = (x.coerceIn(0.05f, 0.95f)) * size.width
            val py = (1f - y.coerceIn(0.08f, 0.92f)) * size.height
            drawCircle(color.copy(alpha = 0.25f), 10.dp.toPx(), Offset(px, py))
            drawCircle(color, 5.dp.toPx(), Offset(px, py))
        }
    }
}

/**
 * Mirrors SwiftUI 27 `.scrollEdgeEffectStyle` uniform bottom blur bar.
 */
@Composable
fun GlassScrollEdgeBar(
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    blurRadius: Float = 20f,
    content: @Composable () -> Unit,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val reduceTransparency = LocalReduceTransparency.current
    val tint = if (isDark) {
        Color.Black.copy(alpha = if (reduceTransparency) 0.96f else 0.55f)
    } else {
        Color(0xFFF2F2F7).copy(alpha = if (reduceTransparency) 0.96f else 0.65f)
    }
    Box(
        modifier = modifier
            .fillMaxWidth()
            .then(
                if (backdrop != null && !reduceTransparency) {
                    Modifier.textureBlur(backdrop = backdrop, shape = RectangleShape, blurRadius = blurRadius, colors = BlurDefaults.blurColors()).background(tint)
                } else {
                    Modifier.background(tint)
                },
            ),
    ) {
        content()
    }
}

/** Compact horizontal section index strip (`A–Z` quick jump). */
@Composable
fun GlassSectionIndexBar(
    letters: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val accent = MiuixTheme.colorScheme.primary
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    Row(
        modifier = modifier
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState())
            .clip(CircleShape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .padding(horizontal = 6.dp, vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        letters.forEachIndexed { idx, ch ->
            val sel = idx == selectedIndex
            val bg by animateColorAsState(if (sel) accent else Color.Transparent, GlassMotion.smooth(0.18f), label = "idxBg")
            Box(
                modifier = Modifier
                    .size(26.dp)
                    .clip(CircleShape)
                    .background(bg)
                    .clickable { onSelect(idx) },
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = ch,
                    fontSize = 11.sp,
                    fontWeight = if (sel) FontWeight.Bold else FontWeight.Medium,
                    color = if (sel) Color.White else LiquidGlassTokens.secondaryInk(isDark),
                    textAlign = TextAlign.Center,
                )
            }
        }
    }
}
