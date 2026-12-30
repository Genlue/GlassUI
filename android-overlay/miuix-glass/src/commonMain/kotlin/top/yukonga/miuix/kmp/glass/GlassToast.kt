// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.spring
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.material.GlassSurfaceRole
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.theme.MiuixTheme

/**
 * Immutable data payload describing one floating liquid toast/snackbar message.
 */
@Immutable
data class GlassToastData(
    val message: String,
    val icon: ImageVector? = null,
    val actionLabel: String? = null,
    val durationMillis: Long = 2_800L,
    val onAction: (() -> Unit)? = null,
)

/**
 * State holder for [GlassToastHost], allowing imperative `show(...)` / `dismiss()` calls from
 * any coroutine or UI callback.
 */
@Stable
class GlassToastState {
    var current: GlassToastData? by mutableStateOf(null)
        private set

    fun show(
        message: String,
        icon: ImageVector? = null,
        actionLabel: String? = null,
        durationMillis: Long = 2_800L,
        onAction: (() -> Unit)? = null,
    ) {
        current = GlassToastData(
            message = message,
            icon = icon,
            actionLabel = actionLabel,
            durationMillis = durationMillis,
            onAction = onAction,
        )
    }

    fun show(data: GlassToastData) {
        current = data
    }

    fun dismiss() {
        current = null
    }
}

/** Remembers a [GlassToastState] across recompositions. */
@Composable
fun rememberGlassToastState(): GlassToastState = remember { GlassToastState() }

/**
 * Host composable that animates and auto-dismisses [GlassToast] pills managed by [state].
 */
@Composable
fun GlassToastHost(
    state: GlassToastState,
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    glass: LiquidGlass = LiquidGlass.Overlay.withRole(GlassSurfaceRole.Toast),
    maxWidth: Dp = 420.dp,
) {
    val data = state.current
    LaunchedEffect(data) {
        if (data != null && data.durationMillis > 0L) {
            delay(data.durationMillis)
            if (state.current == data) state.dismiss()
        }
    }
    Box(
        modifier = modifier.fillMaxWidth(),
        contentAlignment = Alignment.Center,
    ) {
        AnimatedVisibility(
            visible = data != null,
            enter = fadeIn(GlassMotion.contentFadeIn()) +
                slideInVertically(GlassMotion.toastEnter()) { it / 2 } +
                scaleIn(GlassMotion.toastEnter(), initialScale = 0.92f),
            exit = fadeOut(GlassMotion.contentFadeOut()) +
                slideOutVertically(GlassMotion.toastExit()) { it / 2 } +
                scaleOut(GlassMotion.toastExit(), targetScale = 0.94f),
        ) {
            if (data != null) {
                GlassToast(
                    message = data.message,
                    backdrop = backdrop,
                    icon = data.icon,
                    actionLabel = data.actionLabel,
                    onAction = {
                        data.onAction?.invoke()
                        state.dismiss()
                    },
                    glass = glass,
                    maxWidth = maxWidth,
                )
            }
        }
    }
}

/**
 * A floating LiquidTab glass toast / snackbar capsule.
 *
 * Non-accent icon and message text automatically invert using [Modifier.liquidAutoContrastContent];
 * the optional action label keeps the app's explicit accent color (`MiuixTheme.colorScheme.primary`).
 */
@Composable
fun GlassToast(
    message: String,
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    icon: ImageVector? = null,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
    glass: LiquidGlass = LiquidGlass.Overlay.withRole(GlassSurfaceRole.Toast),
    maxWidth: Dp = 420.dp,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val shape = remember { LiquidSquircleShape(CornerSize(50), LiquidGlassTokens.CornerSmoothing) }
    val resolvedTint = glass.resolveTint(isDark)
    val useAutoContrast = backdrop != null

    Box(
        modifier = modifier
            .widthIn(max = maxWidth)
            .glassEffect(
                glass = glass,
                shape = shape,
                backdrop = backdrop,
            )
            .padding(horizontal = 16.dp, vertical = 12.dp),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(
                modifier = Modifier
                    .weight(1f, fill = false)
                    .liquidAutoContrastContent(
                        backdrop = backdrop,
                        glassTint = resolvedTint,
                        enabled = useAutoContrast,
                        alpha = 0.92f,
                        isDarkTheme = isDark,
                    ),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                if (icon != null) {
                    Icon(
                        imageVector = icon,
                        contentDescription = null,
                        tint = if (useAutoContrast) Color.White else MiuixTheme.colorScheme.onSurface,
                        modifier = Modifier.size(18.dp),
                    )
                }
                Text(
                    text = message,
                    style = MiuixTheme.textStyles.body2,
                    color = if (useAutoContrast) Color.White else MiuixTheme.colorScheme.onSurface,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            if (actionLabel != null && onAction != null) {
                Spacer(Modifier.width(4.dp))
                Text(
                    text = actionLabel,
                    style = MiuixTheme.textStyles.body2.copy(fontWeight = FontWeight.SemiBold),
                    color = MiuixTheme.colorScheme.primary,
                    modifier = Modifier.clickable(onClick = onAction),
                )
            }
        }
    }
}
