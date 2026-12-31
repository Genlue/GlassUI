// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.basic

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.fastCoerceIn
import androidx.compose.ui.util.fastRoundToInt
import kotlinx.coroutines.delay
import top.yukonga.glassui.kmp.anim.folmeSpring
import top.yukonga.glassui.kmp.theme.GlassTheme
import kotlin.math.abs

/**
 * Optional library hook allowing `glassui-glass` (`ProvideGlassSwitch`) to render every [Switch]
 * (and `SwitchPreference`) with the full GPU `AppleGlass-17` refracting `GlassToggle` lens.
 */
val LocalSwitchContent = compositionLocalOf<
    (
        @Composable (
            checked: Boolean,
            onCheckedChange: ((Boolean) -> Unit)?,
            modifier: Modifier,
            colors: SwitchColors,
            enabled: Boolean,
        ) -> Unit
    )?,
    > { null }

private val TrackWidth = 60.dp
private val TrackHeight = 32.dp
private val ThumbIdleWidth = 36.dp
private val ThumbIdleHeight = 26.dp
private val ThumbActiveWidth = 48.dp
private val ThumbActiveHeight = 36.dp
private val ThumbStart = 3.dp
private val ThumbTravel = TrackWidth - ThumbIdleWidth - 6.dp
private val ThumbPositionSpring = folmeSpring(damping = 0.72f, response = 0.30f, visibilityThreshold = 0.001f)
private val ThumbLensSpring = spring<Float>(dampingRatio = 0.56f, stiffness = 560f)
private val ThumbDpSpring = spring<androidx.compose.ui.unit.Dp>(dampingRatio = 0.56f, stiffness = 560f)
private val TrackColorSpring = spring<Color>(dampingRatio = 0.99f, stiffness = 438.6f)

/**
 * An iOS 27 capsule-pill [Switch] component with elongated white pill thumb at rest and
 * immediate press/drag expansion into a translucent highlight lens.
 *
 * When wrapped in `glassui-glass`'s `ProvideGlassSwitch`, automatically delegates to `GlassToggle`
 * for real-time GPU SDF track refraction and verbatim `AppleGlass-17` highlights.
 */
@Composable
fun Switch(
    checked: Boolean,
    onCheckedChange: ((Boolean) -> Unit)?,
    modifier: Modifier = Modifier,
    colors: SwitchColors = SwitchDefaults.switchColors(),
    enabled: Boolean = true,
) {
    val override = LocalSwitchContent.current
    if (override != null) {
        override(checked, onCheckedChange, modifier, colors, enabled)
        return
    }

    val currentOnCheckedChange by rememberUpdatedState(onCheckedChange)
    val currentChecked by rememberUpdatedState(checked)
    val interactionSource = remember { MutableInteractionSource() }
    val isHovered by interactionSource.collectIsHoveredAsState()
    val currentHapticFeedback by rememberUpdatedState(LocalHapticFeedback.current)
    val isRtl = LocalLayoutDirection.current == LayoutDirection.Rtl
    val isDark = GlassTheme.colorScheme.background.luminance() < 0.5f
    val hasCallback = onCheckedChange != null
    val canInteract = enabled && hasCallback

    var isPressing by remember { mutableStateOf(false) }
    var isDragging by remember { mutableStateOf(false) }
    var dragPosition by remember { mutableFloatStateOf(Float.NaN) }
    var pulseToken by remember { mutableStateOf(0) }
    var pulseActive by remember { mutableStateOf(false) }

    LaunchedEffect(pulseToken) {
        if (pulseToken > 0) {
            pulseActive = true
            delay(240)
            pulseActive = false
        }
    }

    val active = canInteract && (isPressing || isDragging || pulseActive || isHovered)
    val density = LocalDensity.current
    val travelPx = with(density) { ThumbTravel.toPx() }.coerceAtLeast(1f)

    val thumbPosition = remember { Animatable(if (checked) 1f else 0f) }
    LaunchedEffect(checked, isDragging, dragPosition) {
        if (isDragging && !dragPosition.isNaN()) {
            thumbPosition.snapTo(dragPosition)
        } else {
            thumbPosition.animateTo(if (checked) 1f else 0f, ThumbPositionSpring)
        }
    }

    val lensProgress by animateFloatAsState(
        targetValue = if (active) 1f else 0f,
        animationSpec = ThumbLensSpring,
        label = "switchLens",
    )
    val thumbW by animateDpAsState(
        targetValue = if (active) ThumbActiveWidth else ThumbIdleWidth,
        animationSpec = ThumbDpSpring,
        label = "switchThumbW",
    )
    val thumbH by animateDpAsState(
        targetValue = if (active) ThumbActiveHeight else ThumbIdleHeight,
        animationSpec = ThumbDpSpring,
        label = "switchThumbH",
    )

    val backgroundColorState = animateColorAsState(
        targetValue = if (checked) colors.checkedTrackColor(enabled) else colors.uncheckedTrackColor(enabled),
        animationSpec = TrackColorSpring,
        label = "switchTrackColor",
    )

    val gestureMod = if (canInteract) {
        Modifier.pointerInput(isRtl) {
            val slop = viewConfiguration.touchSlop
            awaitEachGesture {
                val down = awaitFirstDown(requireUnconsumed = false)
                isPressing = true
                pulseToken++
                val startX = down.position.x
                val initial = if (currentChecked) 1f else 0f
                var moved = false
                try {
                    while (true) {
                        val event = awaitPointerEvent()
                        val change = event.changes.firstOrNull { it.id == down.id } ?: break
                        if (!change.pressed) {
                            if (!change.isConsumed) {
                                val target = if (moved && !dragPosition.isNaN()) {
                                    dragPosition >= 0.5f
                                } else {
                                    !currentChecked
                                }
                                if (target != currentChecked) {
                                    currentOnCheckedChange?.invoke(target)
                                    currentHapticFeedback.performHapticFeedback(
                                        if (target) HapticFeedbackType.ToggleOn else HapticFeedbackType.ToggleOff,
                                    )
                                }
                                change.consume()
                            }
                            break
                        }
                        val dx = (change.position.x - startX) * (if (isRtl) -1f else 1f)
                        if (!moved && abs(dx) > slop) {
                            moved = true
                            isDragging = true
                        }
                        if (moved) {
                            dragPosition = (initial + dx / travelPx).fastCoerceIn(0f, 1f)
                            change.consume()
                        }
                    }
                } finally {
                    isPressing = false
                    isDragging = false
                    dragPosition = Float.NaN
                }
            }
        }
    } else {
        Modifier
    }

    Box(
        modifier = modifier
            .wrapContentSize(Alignment.Center)
            .alpha(if (enabled) 1f else 0.45f)
            .size(TrackWidth, TrackHeight)
            .semantics {
                role = Role.Switch
                toggleableState = ToggleableState(checked)
                if (!enabled) disabled()
            }
            .hoverable(interactionSource = interactionSource, enabled = enabled)
            .then(gestureMod),
        contentAlignment = Alignment.CenterStart,
    ) {
        // Track pill
        Box(
            modifier = Modifier
                .size(TrackWidth, TrackHeight)
                .clip(CircleShape)
                .background(backgroundColorState.value)
                .border(
                    width = 0.6.dp,
                    color = if (checked) Color.White.copy(alpha = 0.20f) else Color.White.copy(alpha = if (isDark) 0.08f else 0.30f),
                    shape = CircleShape,
                ),
        )

        // Thumb pill (solid white at rest -> clear glossy capsule on press/drag)
        val pos = if (isDragging && !dragPosition.isNaN()) dragPosition else thumbPosition.value
        val xOffset = ThumbStart + ThumbTravel * pos - (thumbW - ThumbIdleWidth) * 0.5f
        val thumbAlpha = 1f - 0.66f * lensProgress
        Box(
            modifier = Modifier
                .offset { IntOffset(xOffset.toPx().fastRoundToInt(), 0) }
                .size(width = thumbW, height = thumbH)
                .dropShadow(
                    shape = CircleShape,
                    shadow = Shadow(
                        radius = if (active) 9.dp else 4.dp,
                        color = Color.Black,
                        alpha = if (active) 0.16f else 0.11f,
                    ),
                )
                .clip(CircleShape)
                .background(
                    Brush.verticalGradient(
                        listOf(
                            Color.White.copy(alpha = thumbAlpha + 0.12f * lensProgress),
                            Color(0xFFF3F4F6).copy(alpha = thumbAlpha),
                        ),
                    ),
                )
                .border(
                    width = 0.6.dp,
                    brush = Brush.verticalGradient(
                        listOf(
                            Color.White.copy(alpha = 0.85f * lensProgress + 0.06f),
                            Color.Black.copy(alpha = if (isDark) 0.30f else 0.10f),
                            Color.White.copy(alpha = 0.55f * lensProgress + 0.04f),
                        ),
                    ),
                    shape = CircleShape,
                ),
        )
    }
}

object SwitchDefaults {

    /**
     * The default iOS 27 colors for the [Switch].
     */
    @Composable
    fun switchColors(
        checkedThumbColor: Color = Color.White,
        uncheckedThumbColor: Color = Color.White,
        disabledCheckedThumbColor: Color = Color.White.copy(alpha = 0.72f),
        disabledUncheckedThumbColor: Color = Color.White.copy(alpha = 0.72f),
        checkedTrackColor: Color = GlassTheme.colorScheme.primary,
        uncheckedTrackColor: Color = if (GlassTheme.colorScheme.background.luminance() < 0.5f) {
            Color(0x5C767680)
        } else {
            Color(0x38787880)
        },
        disabledCheckedTrackColor: Color = GlassTheme.colorScheme.disabledPrimary,
        disabledUncheckedTrackColor: Color = GlassTheme.colorScheme.disabledSecondary,
    ): SwitchColors = remember(
        checkedThumbColor,
        uncheckedThumbColor,
        disabledCheckedThumbColor,
        disabledUncheckedThumbColor,
        checkedTrackColor,
        uncheckedTrackColor,
        disabledCheckedTrackColor,
        disabledUncheckedTrackColor,
    ) {
        SwitchColors(
            checkedThumbColor = checkedThumbColor,
            uncheckedThumbColor = uncheckedThumbColor,
            disabledCheckedThumbColor = disabledCheckedThumbColor,
            disabledUncheckedThumbColor = disabledUncheckedThumbColor,
            checkedTrackColor = checkedTrackColor,
            uncheckedTrackColor = uncheckedTrackColor,
            disabledCheckedTrackColor = disabledCheckedTrackColor,
            disabledUncheckedTrackColor = disabledUncheckedTrackColor,
        )
    }
}

@Immutable
data class SwitchColors(
    private val checkedThumbColor: Color,
    private val uncheckedThumbColor: Color,
    private val disabledCheckedThumbColor: Color,
    private val disabledUncheckedThumbColor: Color,
    private val checkedTrackColor: Color,
    private val uncheckedTrackColor: Color,
    private val disabledCheckedTrackColor: Color,
    private val disabledUncheckedTrackColor: Color,
) {
    @Stable
    internal fun checkedThumbColor(enabled: Boolean): Color = if (enabled) checkedThumbColor else disabledCheckedThumbColor

    @Stable
    internal fun uncheckedThumbColor(enabled: Boolean): Color = if (enabled) uncheckedThumbColor else disabledUncheckedThumbColor

    @Stable
    internal fun checkedTrackColor(enabled: Boolean): Color = if (enabled) checkedTrackColor else disabledCheckedTrackColor

    @Stable
    internal fun uncheckedTrackColor(enabled: Boolean): Color = if (enabled) uncheckedTrackColor else disabledUncheckedTrackColor
}
