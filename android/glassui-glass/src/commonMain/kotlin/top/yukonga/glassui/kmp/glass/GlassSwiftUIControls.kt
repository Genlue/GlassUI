// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Close1
import top.yukonga.glassui.kmp.icon.symbol.Info
import top.yukonga.glassui.kmp.icon.symbol.MagicWand
import top.yukonga.glassui.kmp.icon.symbol.Ok
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.BorderRole
import top.yukonga.glassui.kmp.material.ComponentStyleResolver
import top.yukonga.glassui.kmp.material.ContrastPreference
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.LocalColorEnvironment
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * SwiftUI 27 `Toggle(isOn:).toggleStyle(.checkbox)` aligned with Windows `glass-ui/src/forms.rs`.
 * Features animated checkmark reveal and SwiftUI 27 press swell (`> 1.0`).
 */
@Composable
fun GlassCheckbox(
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    label: String? = null,
    enabled: Boolean = true,
    accentColor: Color = Color.Unspecified,
) {
    val isDark = isGlassDarkTheme()
    val colorEnv = LocalColorEnvironment.current
    val highContrast = colorEnv.contrast == ContrastPreference.Increased
    val resolvedAccent = if (accentColor != Color.Unspecified) accentColor else colorEnv.effectiveTint()
    val checkInk = remember(resolvedAccent) { ComponentStyleResolver.bestContrastForeground(resolvedAccent) }
    val interactionSource = remember { MutableInteractionSource() }
    val pressed by interactionSource.collectIsPressedAsState()
    val boxScale by animateFloatAsState(
        targetValue = if (pressed && enabled) 1.06f else 1f,
        animationSpec = if (pressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
        label = "checkboxScale",
    )
    val checkProgress by animateFloatAsState(
        targetValue = if (checked) 1f else 0f,
        animationSpec = GlassMotion.snappy(0.24f),
        label = "checkboxProgress",
    )
    val boxBg by animateColorAsState(
        targetValue = if (checked) resolvedAccent else if (isDark) Color.White.copy(alpha = 0.06f) else Color.White,
        animationSpec = GlassMotion.smooth(0.16f),
        label = "checkboxBg",
    )
    val borderColor by animateColorAsState(
        targetValue = when {
            highContrast -> colorEnv.border(BorderRole.StrongBorder)
            checked -> resolvedAccent
            pressed && enabled -> resolvedAccent.copy(alpha = 0.65f)
            else -> LiquidGlassTokens.secondaryInk(isDark).copy(alpha = 0.38f)
        },
        animationSpec = GlassMotion.smooth(0.16f),
        label = "checkboxBorder",
    )
    val shape = remember { LiquidSquircleShape(CornerSize(6.dp), LiquidGlassTokens.CornerSmoothing) }

    Row(
        modifier = modifier
            .alpha(if (enabled) 1f else 0.45f)
            .clip(LiquidSquircleShape(CornerSize(10.dp), LiquidGlassTokens.CornerSmoothing))
            .toggleable(
                value = checked,
                enabled = enabled,
                role = Role.Checkbox,
                interactionSource = interactionSource,
                indication = null,
                onValueChange = onCheckedChange,
            )
            .padding(vertical = 4.dp, horizontal = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(20.dp)
                .graphicsLayer {
                    scaleX = boxScale
                    scaleY = boxScale
                }
                .clip(shape)
                .background(boxBg)
                .border(1.2.dp, borderColor, shape),
            contentAlignment = Alignment.Center,
        ) {
            if (checkProgress > 0.01f) {
                Canvas(
                    modifier = Modifier
                        .size(12.dp)
                        .graphicsLayer {
                            alpha = checkProgress
                            val s = 0.65f + 0.35f * checkProgress
                            scaleX = s
                            scaleY = s
                        },
                ) {
                    val path = Path().apply {
                        moveTo(size.width * 0.14f, size.height * 0.52f)
                        lineTo(size.width * 0.40f, size.height * 0.78f)
                        lineTo(size.width * 0.86f, size.height * 0.24f)
                    }
                    drawPath(
                        path = path,
                        color = checkInk,
                        style = Stroke(width = 2.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round),
                    )
                }
            }
        }
        if (!label.isNullOrEmpty()) {
            Spacer(Modifier.width(10.dp))
            Text(
                text = label,
                fontSize = 16.sp,
                fontWeight = FontWeight.Medium,
                color = LiquidGlassTokens.primaryInk(isDark),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

/**
 * SwiftUI 27 `Picker(.radioGroup)` aligned with Windows `glass-ui/src/forms.rs`.
 * Supports both vertical and horizontal layouts with animated inner dot and press swell (`> 1.0`).
 */
@Composable
fun GlassRadioGroup(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    horizontal: Boolean = false,
    enabled: Boolean = true,
    accentColor: Color = Color.Unspecified,
) {
    if (options.isEmpty()) return
    val isDark = isGlassDarkTheme()
    val colorEnv = LocalColorEnvironment.current
    val highContrast = colorEnv.contrast == ContrastPreference.Increased
    val resolvedAccent = if (accentColor != Color.Unspecified) accentColor else colorEnv.effectiveTint()
    val safeSelected = selectedIndex.coerceIn(0, options.lastIndex)

    @Composable
    fun RadioRow(index: Int, label: String, rowModifier: Modifier = Modifier) {
        val selected = index == safeSelected
        val interactionSource = remember { MutableInteractionSource() }
        val pressed by interactionSource.collectIsPressedAsState()
        val scale by animateFloatAsState(
            targetValue = if (pressed && enabled) 1.045f else 1f,
            animationSpec = if (pressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
            label = "radioScale$index",
        )
        val dotScale by animateFloatAsState(
            targetValue = if (selected) 1f else 0f,
            animationSpec = GlassMotion.snappy(0.24f),
            label = "radioDot$index",
        )
        val ringColor by animateColorAsState(
            targetValue = when {
                highContrast -> colorEnv.border(BorderRole.StrongBorder)
                selected -> resolvedAccent
                pressed && enabled -> resolvedAccent.copy(alpha = 0.6f)
                else -> LiquidGlassTokens.secondaryInk(isDark).copy(alpha = 0.4f)
            },
            animationSpec = GlassMotion.smooth(0.16f),
            label = "radioRing$index",
        )

        Row(
            modifier = rowModifier
                .alpha(if (enabled) 1f else 0.45f)
                .clip(LiquidSquircleShape(CornerSize(10.dp), LiquidGlassTokens.CornerSmoothing))
                .selectable(
                    selected = selected,
                    enabled = enabled,
                    role = Role.RadioButton,
                    interactionSource = interactionSource,
                    indication = null,
                    onClick = { onSelect(index) },
                )
                .padding(vertical = 6.dp, horizontal = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .size(20.dp)
                    .graphicsLayer {
                        scaleX = scale
                        scaleY = scale
                    }
                    .clip(CircleShape)
                    .background(if (isDark) Color.White.copy(alpha = 0.05f) else Color.White)
                    .border(if (selected) 1.8.dp else 1.2.dp, ringColor, CircleShape),
                contentAlignment = Alignment.Center,
            ) {
                if (dotScale > 0.01f) {
                    Box(
                        modifier = Modifier
                            .size(10.dp)
                            .graphicsLayer {
                                scaleX = dotScale
                                scaleY = dotScale
                            }
                            .clip(CircleShape)
                            .background(resolvedAccent),
                    )
                }
            }
            Spacer(Modifier.width(9.dp))
            Text(
                text = label,
                fontSize = 16.sp,
                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                color = LiquidGlassTokens.primaryInk(isDark),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }

    if (horizontal) {
        Row(
            modifier = modifier.selectableGroup(),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            options.forEachIndexed { idx, label -> RadioRow(idx, label) }
        }
    } else {
        Column(
            modifier = modifier.fillMaxWidth().selectableGroup(),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            options.forEachIndexed { idx, label -> RadioRow(idx, label, Modifier.fillMaxWidth()) }
        }
    }
}

/** Semantic severity tint and icon for [GlassToast] / [GlassToastHost]. */
enum class GlassToastKind {
    Info,
    Success,
    Warning,
    Error,
}

/** Immutable toast message payload matching Windows `glass-ui/src/overlays.rs`. */
@Immutable
data class GlassToastData(
    val id: Long,
    val message: String,
    val kind: GlassToastKind = GlassToastKind.Info,
    val actionLabel: String? = null,
    val onAction: (() -> Unit)? = null,
    val durationMillis: Long = 3_000L,
)

/** State holder driving [GlassToastHost] (or passed directly to [GlassScene]). */
@Stable
class GlassToastState {
    private var nextId = 1L
    var currentToast by mutableStateOf<GlassToastData?>(null)
        private set

    /**
     * Shows a toast. [onAction] is the last parameter so a trailing lambda binds to the action
     * (mirrors SwiftUI alert/toast button closures):
     * ```kotlin
     * toastState.show("Export queued", actionLabel = "Undo") { cancelExport() }
     * ```
     */
    fun show(
        message: String,
        kind: GlassToastKind = GlassToastKind.Info,
        actionLabel: String? = null,
        durationMillis: Long = 3_000L,
        onAction: (() -> Unit)? = null,
    ) {
        currentToast = GlassToastData(
            id = nextId++,
            message = message,
            kind = kind,
            actionLabel = actionLabel,
            onAction = onAction,
            durationMillis = durationMillis,
        )
    }

    fun dismiss() {
        currentToast = null
    }
}

/** Remembers a [GlassToastState] across recompositions. */
@Composable
fun rememberGlassToastState(): GlassToastState = remember { GlassToastState() }

/**
 * Floating Liquid Glass toast capsule mirroring Windows `GlassToast` (`overlays.rs`) and wired
 * to [GlassMotion.toastEnter] / [GlassMotion.toastExit] + [GlassSurfaceRole.Toast].
 */
@Composable
fun GlassToast(
    data: GlassToastData,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassSceneBackdrop.current,
) {
    val isDark = isGlassDarkTheme()
    val reduced = LocalReduceTransparency.current
    val ink = glassOnChromeInk(isDark)
    // High-contrast semantic accents calibrated against the neutral grey AppleGlass toast face
    // so icons & action pills always pass WCAG contrast over vivid/dark backdrops.
    val darkOnGrey = isDark && !reduced
    val accent = when (data.kind) {
        GlassToastKind.Info -> if (darkOnGrey) Color(0xFF0A4DA2) else GlassTheme.colorScheme.primary
        GlassToastKind.Success -> if (darkOnGrey) Color(0xFF14532D) else if (isDark) Color(0xFF34C759) else Color(0xFF15803D)
        GlassToastKind.Warning -> if (darkOnGrey) Color(0xFF92400E) else if (isDark) Color(0xFFFF9F0A) else Color(0xFFB45309)
        GlassToastKind.Error -> if (darkOnGrey) Color(0xFF991B1B) else if (isDark) Color(0xFFFF453A) else Color(0xFFDC2626)
    }
    val shape = remember {
        LiquidSquircleShape(CornerSize(GlassSurfaceRole.Toast.cornerRadiusDp.dp), LiquidGlassTokens.CornerSmoothing)
    }

    GlassLayeredSurface(
        backdrop = backdrop,
        shape = shape,
        glass = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Toast),
        modifier = modifier
            .widthIn(min = 200.dp, max = 380.dp)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onDismiss,
            ),
        contentModifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp),
    ) { nestedBackdrop ->
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            when (data.kind) {
                GlassToastKind.Info -> Icon(
                    painter = rememberSymbolPainter(GlassIcons.Symbol.MagicWand),
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier.size(16.dp),
                )
                GlassToastKind.Success -> Icon(
                    painter = rememberSymbolPainter(GlassIcons.Symbol.Ok),
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier.size(16.dp),
                )
                GlassToastKind.Warning -> Icon(
                    painter = rememberSymbolPainter(GlassIcons.Symbol.Info),
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier.size(16.dp),
                )
                GlassToastKind.Error -> Icon(
                    painter = rememberSymbolPainter(GlassIcons.Symbol.Close1),
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier.size(15.dp),
                )
            }
            Text(
                text = data.message,
                fontSize = 16.sp,
                fontWeight = FontWeight.Medium,
                color = ink,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f, fill = false),
            )
            if (!data.actionLabel.isNullOrEmpty() && data.onAction != null) {
                GlassButton(
                    text = data.actionLabel,
                    style = GlassButtonStyle.GlassProminent,
                    tint = accent,
                    backdrop = nestedBackdrop,
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                    onClick = {
                        data.onAction.invoke()
                        onDismiss()
                    },
                )
            }
        }
    }
}

/**
 * Animated host positioning [GlassToast] cleanly above the navigation bar with
 * [GlassMotion.toastEnter] / [GlassMotion.toastExit] spring transitions.
 */
@Composable
fun GlassToastHost(
    state: GlassToastState,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassSceneBackdrop.current,
) {
    val toast = state.currentToast
    LaunchedEffect(toast?.id) {
        if (toast != null && toast.durationMillis > 0L) {
            delay(toast.durationMillis)
            if (state.currentToast?.id == toast.id) {
                state.dismiss()
            }
        }
    }
    val navBottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
    Box(
        modifier = modifier
            .fillMaxSize()
            .padding(bottom = navBottom + 86.dp, start = 20.dp, end = 20.dp),
        contentAlignment = Alignment.BottomCenter,
    ) {
        AnimatedVisibility(
            visible = toast != null,
            enter = fadeIn(GlassMotion.contentFadeIn()) +
                slideInVertically(GlassMotion.toastEnter()) { it / 2 } +
                scaleIn(GlassMotion.toastEnter(), initialScale = 0.92f),
            exit = fadeOut(GlassMotion.contentFadeOut()) +
                slideOutVertically(GlassMotion.toastExit()) { it / 2 } +
                scaleOut(GlassMotion.toastExit(), targetScale = 0.95f),
        ) {
            if (toast != null) {
                AnimatedContent(
                    targetState = toast,
                    transitionSpec = {
                        fadeIn(GlassMotion.contentFadeIn()) togetherWith fadeOut(GlassMotion.contentFadeOut())
                    },
                    label = "toastContent",
                ) { active ->
                    GlassToast(
                        data = active,
                        onDismiss = state::dismiss,
                        backdrop = backdrop,
                    )
                }
            }
        }
    }
}
