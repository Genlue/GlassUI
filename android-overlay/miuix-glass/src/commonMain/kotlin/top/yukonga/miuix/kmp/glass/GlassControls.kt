// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredHeight
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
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
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import top.yukonga.miuix.kmp.basic.LocalSwitchContent
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.blur.drawBackdrop
import top.yukonga.miuix.kmp.blur.layerBackdrop
import top.yukonga.miuix.kmp.blur.liquidVibrancyBlur
import top.yukonga.miuix.kmp.blur.rememberLayerBackdrop
import top.yukonga.miuix.kmp.glass.internal.appleGlassEdgeEffect
import top.yukonga.miuix.kmp.glass.internal.liquidLensEffect
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.material.LocalAppearsActive
import top.yukonga.miuix.kmp.material.LocalReduceTransparency
import top.yukonga.miuix.kmp.material.isRuntimeShaderSupported
import top.yukonga.miuix.kmp.theme.MiuixTheme
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * Installs [GlassToggle] as the renderer for every `miuix-ui` `Switch` (and `SwitchPreference`)
 * in the subtree so all switches across Android share the exact iOS 27 press-to-glassify lens.
 */
@Composable
fun ProvideGlassSwitch(content: @Composable () -> Unit) {
    CompositionLocalProvider(
        LocalSwitchContent provides { checked, onCheckedChange, modifier, _, enabled ->
            GlassToggle(
                checked = checked,
                onCheckedChange = { next -> onCheckedChange?.invoke(next) },
                modifier = modifier,
                enabled = enabled && onCheckedChange != null,
            )
        },
        content = content,
    )
}

/**
 * iOS SwiftUI 27 Liquid Glass `Toggle(.switch)` matching Windows `glass-ui/controls.rs`.
 *
 * Rests with a crisp solid white pill thumb (`36 x 26 dp`); immediately on press/tap/drag the
 * thumb expands into a crystal-clear magnifying Liquid Glass droplet (`48 x 36 dp`) that
 * **genuinely refracts & chromatically disperses the track underneath** via a self-contained
 * `trackBackdrop` layer + verbatim `AppleGlass-17` specular highlight and side dark lines.
 */
@Composable
fun GlassToggle(
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    enabled: Boolean = true,
    accentColor: Color = MiuixTheme.colorScheme.primary,
    surfaceColor: Color = Color.Unspecified,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val appearsActive = LocalAppearsActive.current
    val reduceTransparency = LocalReduceTransparency.current
    val density = LocalDensity.current
    val currentChecked by rememberUpdatedState(checked)
    val currentOnCheckedChange by rememberUpdatedState(onCheckedChange)

    var pressing by remember { mutableStateOf(false) }
    var dragging by remember { mutableStateOf(false) }
    var dragFraction by remember { mutableFloatStateOf(Float.NaN) }
    var pulseToken by remember { mutableStateOf(0) }
    var pulseActive by remember { mutableStateOf(false) }

    LaunchedEffect(pulseToken) {
        if (pulseToken > 0) {
            pulseActive = true
            delay(260)
            pulseActive = false
        }
    }

    val active = (pressing || dragging || pulseActive) && enabled
    val resolvedSurface = if (surfaceColor != Color.Unspecified) surfaceColor else LiquidGlassTokens.cardBackground(isDark)

    val thumbProgress by animateFloatAsState(
        targetValue = if (!dragFraction.isNaN()) {
            dragFraction
        } else if (checked) {
            1f
        } else {
            0f
        },
        animationSpec = GlassMotion.toggleSwitch(),
        label = "glassToggleProgress",
    )
    val lensProgress by animateFloatAsState(
        targetValue = if (active) 1f else 0f,
        animationSpec = GlassMotion.pillPress(),
        label = "glassToggleLens",
    )

    val trackW = 60.dp
    val trackH = 32.dp
    val padX = 20.dp
    val padY = 20.dp
    val thumbIdleW = 36.dp
    val thumbIdleH = 26.dp
    val thumbW by animateDpAsState(
        targetValue = if (active) 48.dp else thumbIdleW,
        animationSpec = GlassMotion.pillPress(),
        label = "glassToggleThumbW",
    )
    val thumbH by animateDpAsState(
        targetValue = if (active) 36.dp else thumbIdleH,
        animationSpec = GlassMotion.pillPress(),
        label = "glassToggleThumbH",
    )

    val activeTrack = if (appearsActive) accentColor else accentColor.copy(alpha = 0.72f)
    val inactiveTrack = if (isDark) Color(0x5C767680) else Color(0x38787880)
    val trackColor by animateColorAsState(
        targetValue = if (checked) activeTrack else inactiveTrack,
        animationSpec = GlassMotion.smooth(0.22f),
        label = "glassToggleTrack",
    )

    val trackBackdrop = rememberLayerBackdrop()
    val useGpuLens = !reduceTransparency && isRuntimeShaderSupported()
    val trackWPx = with(density) { trackW.toPx() }
    val thumbIdleWPx = with(density) { thumbIdleW.toPx() }
    val insetPx = with(density) { 3.dp.toPx() }
    val travelPx = (trackWPx - thumbIdleWPx - insetPx * 2f).coerceAtLeast(1f)

    Box(
        modifier = modifier
            .alpha(if (enabled) 1f else 0.45f)
            .size(width = trackW, height = trackH)
            .semantics {
                role = Role.Switch
                toggleableState = ToggleableState(checked)
            }
            .pointerInput(enabled) {
                if (!enabled) return@pointerInput
                val touchSlop = viewConfiguration.touchSlop
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    pressing = true
                    pulseToken++
                    val startX = down.position.x
                    val initialFrac = if (currentChecked) 1f else 0f
                    var moved = false
                    try {
                        while (true) {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == down.id } ?: break
                            if (!change.pressed) {
                                if (!change.isConsumed) {
                                    val target = if (moved && !dragFraction.isNaN()) {
                                        dragFraction >= 0.5f
                                    } else {
                                        !currentChecked
                                    }
                                    if (target != currentChecked) {
                                        currentOnCheckedChange(target)
                                    }
                                    change.consume()
                                }
                                break
                            }
                            val dx = change.position.x - startX
                            if (!moved && abs(dx) > touchSlop) {
                                moved = true
                                dragging = true
                            }
                            if (moved) {
                                dragFraction = (initialFrac + dx / travelPx).coerceIn(0f, 1f)
                                change.consume()
                            }
                        }
                    } finally {
                        pressing = false
                        dragging = false
                        dragFraction = Float.NaN
                    }
                }
            },
        contentAlignment = Alignment.CenterStart,
    ) {
        // Hidden padded substrate capturing the exact track + card tint so the magnified lens
        // never hits transparent void or black fringe pixels (matches Windows CopyResource).
        if (useGpuLens) {
            Box(
                modifier = Modifier
                    .offset(x = -padX)
                    .requiredSize(width = trackW + padX * 2, height = trackH + padY * 2)
                    .alpha(0f)
                    .layerBackdrop(trackBackdrop)
                    .background(resolvedSurface),
                contentAlignment = Alignment.Center,
            ) {
                Box(
                    modifier = Modifier
                        .size(width = trackW, height = trackH)
                        .clip(CircleShape)
                        .background(trackColor),
                )
            }
        }

        // Visible track (transparent surrounding box — blends seamlessly on any surface)
        Box(
            modifier = Modifier
                .size(width = trackW, height = trackH)
                .clip(CircleShape)
                .background(trackColor)
                .border(
                    width = 0.6.dp,
                    color = if (checked) Color.White.copy(alpha = 0.20f) else Color.White.copy(alpha = if (isDark) 0.08f else 0.30f),
                    shape = CircleShape,
                ),
        )

        // Thumb: crisp solid white capsule at rest -> crystal-clear magnifying AppleGlass-17 lens when active
        val travelDp = trackW - thumbIdleW - 6.dp
        val xOffset = 3.dp + travelDp * thumbProgress - (thumbW - thumbIdleW) * 0.5f
        val lensModifier = if (lensProgress > 0.04f && useGpuLens) {
            val restVeil = if (isDark && !checked) 0.16f else 0.09f
            val clearVeilAlpha = (0.96f * (1f - lensProgress) + restVeil * lensProgress).coerceIn(0f, 1f)
            Modifier.drawBackdrop(
                backdrop = trackBackdrop,
                shape = { CircleShape },
                effects = {
                    liquidVibrancyBlur(radiusPx = 0f, saturation = 1.32f)
                    liquidLensEffect(
                        refractionHeightPx = 12.dp.toPx() * lensProgress,
                        refractionAmountPx = 15.dp.toPx() * lensProgress,
                        depthEffect = true,
                        chromaticAberration = 0.44f * lensProgress,
                    )
                    appleGlassEdgeEffect(
                        isDark = isDark,
                        edgeAlpha = lensProgress * (if (appearsActive) 1f else LiquidGlassTokens.InactiveSpecularFactor),
                    )
                },
                onDrawSurface = {
                    drawRect(Color.White.copy(alpha = clearVeilAlpha))
                    if (isDark && !checked) {
                        // Crisp cool-white internal specular lift so dark off-state lens gleams vividly
                        drawRect(
                            Brush.verticalGradient(
                                listOf(
                                    Color.White.copy(alpha = 0.14f * lensProgress),
                                    Color.Transparent,
                                    Color.White.copy(alpha = 0.08f * lensProgress),
                                ),
                            ),
                        )
                    }
                },
                onDrawFront = null,
            )
        } else {
            Modifier
                .clip(CircleShape)
                .background(
                    Brush.verticalGradient(
                        listOf(
                            Color.White,
                            Color(0xFFF6F7F9),
                        ),
                    ),
                )
                .border(
                    width = 0.55.dp,
                    color = Color.Black.copy(alpha = if (isDark) 0.20f else 0.07f),
                    shape = CircleShape,
                )
        }

        Box(
            modifier = Modifier
                .offset(x = xOffset)
                .size(width = thumbW, height = thumbH)
                .dropShadow(
                    shape = CircleShape,
                    shadow = Shadow(
                        radius = if (active) 9.dp else 4.dp,
                        color = Color.Black,
                        alpha = if (active) 0.16f else 0.11f,
                    ),
                )
                .then(lensModifier),
        )
    }
}

/**
 * iOS SwiftUI 27 Liquid Glass `Slider` matching Windows `glass-ui/controls.rs`.
 *
 * Thickened `8.dp` capsule track for crisp readability; resting solid white capsule thumb
 * (`38 x 26 dp`) smoothly expands on immediate touch/drag into a crystal-clear magnifying
 * Liquid Glass droplet (`52 x 38 dp`) that genuinely refracts & disperses the blue/gray track
 * underneath with verbatim `AppleGlass-17` highlight and side dark lines.
 */
@Composable
fun GlassSlider(
    value: Float,
    onValueChange: (Float) -> Unit,
    modifier: Modifier = Modifier,
    valueRange: ClosedFloatingPointRange<Float> = 0f..1f,
    steps: Int = 0,
    enabled: Boolean = true,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = MiuixTheme.colorScheme.primary,
    onValueChangeFinished: (() -> Unit)? = null,
    trackHeight: Dp = 8.dp,
    surfaceColor: Color = Color.Unspecified,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val appearsActive = LocalAppearsActive.current
    val reduceTransparency = LocalReduceTransparency.current
    val density = LocalDensity.current
    val currentOnValueChange by rememberUpdatedState(onValueChange)
    val currentOnFinished by rememberUpdatedState(onValueChangeFinished)

    var pressing by remember { mutableStateOf(false) }
    var pulseToken by remember { mutableStateOf(0) }
    var pulseActive by remember { mutableStateOf(false) }
    var trackWidthPx by remember { mutableFloatStateOf(1f) }
    val thumbIdleW = 38.dp
    val thumbIdleH = 26.dp
    val thumbIdleWPx = with(density) { thumbIdleW.toPx() }
    val resolvedSurface = if (surfaceColor != Color.Unspecified) surfaceColor else LiquidGlassTokens.cardBackground(isDark)

    LaunchedEffect(pulseToken) {
        if (pulseToken > 0) {
            pulseActive = true
            delay(220)
            pulseActive = false
        }
    }

    val active = (pressing || pulseActive) && enabled
    val frac = ((value - valueRange.start) / (valueRange.endInclusive - valueRange.start).coerceAtLeast(1e-6f)).coerceIn(0f, 1f)
    val lensProgress by animateFloatAsState(
        targetValue = if (active) 1f else 0f,
        animationSpec = GlassMotion.pillPress(),
        label = "glassSliderLens",
    )
    val thumbW by animateDpAsState(
        targetValue = if (active) 52.dp else thumbIdleW,
        animationSpec = GlassMotion.pillPress(),
        label = "glassSliderThumbW",
    )
    val thumbH by animateDpAsState(
        targetValue = if (active) 38.dp else thumbIdleH,
        animationSpec = GlassMotion.pillPress(),
        label = "glassSliderThumbH",
    )

    fun updateFromX(x: Float) {
        val usable = (trackWidthPx - thumbIdleWPx).coerceAtLeast(1f)
        val rawFrac = ((x - thumbIdleWPx * 0.5f) / usable).coerceIn(0f, 1f)
        val stepped = if (steps > 0) {
            (rawFrac * (steps + 1)).roundToInt().toFloat() / (steps + 1).toFloat()
        } else {
            rawFrac
        }
        val mapped = valueRange.start + stepped.coerceIn(0f, 1f) * (valueRange.endInclusive - valueRange.start)
        currentOnValueChange(mapped)
    }

    val trackBg = if (isDark) Color.White.copy(alpha = 0.20f) else Color.Black.copy(alpha = 0.12f)
    val fillCol = if (appearsActive) accentColor else accentColor.copy(alpha = 0.65f)
    val trackBackdrop = rememberLayerBackdrop()
    val useGpuLens = !reduceTransparency && isRuntimeShaderSupported()
    val containerH = 44.dp

    val drawTrack: androidx.compose.ui.graphics.drawscope.DrawScope.() -> Unit = {
        val h = size.height
        val r = CornerRadius(h * 0.5f)
        drawRoundRect(color = trackBg, cornerRadius = r)
        val fillW = (size.width * frac).coerceAtLeast(h)
        drawRoundRect(color = fillCol, size = Size(fillW, h), cornerRadius = r)
        if (steps > 0) {
            val count = steps + 1
            for (i in 0..count) {
                val tx = size.width * (i.toFloat() / count.toFloat())
                val passed = i.toFloat() / count.toFloat() <= frac + 0.001f
                drawCircle(
                    color = if (passed) {
                        Color.White.copy(alpha = 0.78f)
                    } else if (isDark) {
                        Color.White.copy(alpha = 0.30f)
                    } else {
                        Color.Black.copy(alpha = 0.22f)
                    },
                    radius = 2.4.dp.toPx(),
                    center = Offset(tx, h * 0.5f),
                )
            }
        }
    }

    Box(
        modifier = modifier
            .alpha(if (enabled) 1f else 0.45f)
            .fillMaxWidth()
            .height(containerH)
            .onSizeChanged { trackWidthPx = it.width.toFloat().coerceAtLeast(1f) }
            .pointerInput(enabled, valueRange, steps) {
                if (!enabled) return@pointerInput
                val touchSlop = viewConfiguration.touchSlop
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    val startX = down.position.x
                    val startY = down.position.y
                    var locked = false
                    var cancelledForScroll = false
                    pressing = true
                    pulseToken++
                    try {
                        while (true) {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == down.id } ?: break
                            if (!change.pressed) {
                                if (!cancelledForScroll && !change.isConsumed) {
                                    updateFromX(change.position.x)
                                    currentOnFinished?.invoke()
                                }
                                break
                            }
                            if (!locked) {
                                val dx = abs(change.position.x - startX)
                                val dy = abs(change.position.y - startY)
                                if (dy > touchSlop && dy > dx * 1.15f) {
                                    cancelledForScroll = true
                                    break
                                }
                                if (dx > touchSlop && dx >= dy) {
                                    locked = true
                                }
                            }
                            if (locked) {
                                change.consume()
                                updateFromX(change.position.x)
                            }
                        }
                    } finally {
                        pressing = false
                    }
                }
            },
        contentAlignment = Alignment.CenterStart,
    ) {
        // Hidden padded track capture for crisp magnification & dispersion without black fringes
        if (useGpuLens) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .requiredHeight(containerH + 36.dp)
                    .alpha(0f)
                    .layerBackdrop(trackBackdrop)
                    .background(resolvedSurface),
                contentAlignment = Alignment.CenterStart,
            ) {
                Canvas(Modifier.fillMaxWidth().height(trackHeight), onDraw = drawTrack)
            }
        }

        // Visible thickened track
        Canvas(Modifier.fillMaxWidth().height(trackHeight), onDraw = drawTrack)

        // Thumb capsule
        val usablePx = (trackWidthPx - thumbIdleWPx).coerceAtLeast(0f)
        val thumbWPx = with(density) { thumbW.toPx() }
        val centerPx = thumbIdleWPx * 0.5f + usablePx * frac
        val leftPx = (centerPx - thumbWPx * 0.5f).roundToInt()

        val lensModifier = if (lensProgress > 0.04f && useGpuLens) {
            val clearVeilAlpha = (0.96f * (1f - lensProgress) + 0.08f * lensProgress).coerceIn(0f, 1f)
            Modifier.drawBackdrop(
                backdrop = trackBackdrop,
                shape = { CircleShape },
                effects = {
                    liquidVibrancyBlur(radiusPx = 0f, saturation = 1.28f)
                    liquidLensEffect(
                        refractionHeightPx = 13.dp.toPx() * lensProgress,
                        refractionAmountPx = 16.dp.toPx() * lensProgress,
                        depthEffect = true,
                        chromaticAberration = 0.48f * lensProgress,
                    )
                    appleGlassEdgeEffect(
                        isDark = isDark,
                        edgeAlpha = lensProgress * (if (appearsActive) 1f else LiquidGlassTokens.InactiveSpecularFactor),
                    )
                },
                onDrawSurface = {
                    drawRect(Color.White.copy(alpha = clearVeilAlpha))
                },
                onDrawFront = null,
            )
        } else {
            Modifier
                .clip(CircleShape)
                .background(
                    Brush.verticalGradient(
                        listOf(
                            Color.White,
                            Color(0xFFF6F7F9),
                        ),
                    ),
                )
                .border(
                    width = 0.55.dp,
                    color = Color.Black.copy(alpha = if (isDark) 0.22f else 0.08f),
                    shape = CircleShape,
                )
        }

        Box(
            modifier = Modifier
                .offset { IntOffset(leftPx, 0) }
                .size(width = thumbW, height = thumbH)
                .dropShadow(
                    shape = CircleShape,
                    shadow = Shadow(
                        radius = if (active) 10.dp else 4.5.dp,
                        color = Color.Black,
                        alpha = if (active) 0.16f else 0.11f,
                    ),
                )
                .then(lensModifier),
        )
    }
}

/**
 * Dual-thumb interval slider mirroring Windows `GlassRangeSlider` with thickened `8.dp` track
 * and real track-refracting `AppleGlass-17` lens thumbs.
 */
@Composable
fun GlassRangeSlider(
    startValue: Float,
    endValue: Float,
    onRangeChange: (Float, Float) -> Unit,
    modifier: Modifier = Modifier,
    valueRange: ClosedFloatingPointRange<Float> = 0f..1f,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    accentColor: Color = MiuixTheme.colorScheme.primary,
    trackHeight: Dp = 8.dp,
    surfaceColor: Color = Color.Unspecified,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val reduceTransparency = LocalReduceTransparency.current
    val density = LocalDensity.current
    var trackWidthPx by remember { mutableFloatStateOf(1f) }
    var activeThumb by remember { mutableStateOf(0) } // 0 = none, 1 = start, 2 = end
    val span = (valueRange.endInclusive - valueRange.start).coerceAtLeast(1e-6f)
    val startF = ((startValue - valueRange.start) / span).coerceIn(0f, 1f)
    val endF = ((endValue - valueRange.start) / span).coerceIn(startF, 1f)
    val thumbIdleW = 32.dp
    val thumbIdleH = 24.dp
    val thumbIdleWPx = with(density) { thumbIdleW.toPx() }
    val resolvedSurface = if (surfaceColor != Color.Unspecified) surfaceColor else LiquidGlassTokens.cardBackground(isDark)
    val trackBackdrop = rememberLayerBackdrop()
    val useGpuLens = !reduceTransparency && isRuntimeShaderSupported()
    val startLens by animateFloatAsState(if (activeThumb == 1) 1f else 0f, GlassMotion.pillPress(), label = "rangeS")
    val endLens by animateFloatAsState(if (activeThumb == 2) 1f else 0f, GlassMotion.pillPress(), label = "rangeE")

    val drawTrack: androidx.compose.ui.graphics.drawscope.DrawScope.() -> Unit = {
        val r = CornerRadius(size.height * 0.5f)
        drawRoundRect(
            color = if (isDark) Color.White.copy(alpha = 0.20f) else Color.Black.copy(alpha = 0.12f),
            cornerRadius = r,
        )
        val left = size.width * startF
        val w = (size.width * (endF - startF)).coerceAtLeast(size.height)
        drawRoundRect(
            color = accentColor,
            topLeft = Offset(left, 0f),
            size = Size(w, size.height),
            cornerRadius = r,
        )
    }

    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(42.dp)
            .onSizeChanged { trackWidthPx = it.width.toFloat().coerceAtLeast(1f) }
            .pointerInput(startValue, endValue, valueRange) {
                val touchSlop = viewConfiguration.touchSlop
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    val startX = down.position.x
                    val startY = down.position.y
                    val usable = (trackWidthPx - thumbIdleWPx).coerceAtLeast(1f)
                    val sX = thumbIdleWPx * 0.5f + usable * startF
                    val eX = thumbIdleWPx * 0.5f + usable * endF
                    var locked = false
                    activeThumb = if (abs(down.position.x - sX) <= abs(down.position.x - eX)) 1 else 2
                    try {
                        while (true) {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == down.id } ?: break
                            if (!change.pressed) break
                            if (!locked) {
                                val dx = abs(change.position.x - startX)
                                val dy = abs(change.position.y - startY)
                                if (dy > touchSlop && dy > dx * 1.15f) {
                                    break
                                }
                                if (dx > touchSlop && dx >= dy) {
                                    locked = true
                                }
                            }
                            if (locked) {
                                change.consume()
                                val f = ((change.position.x - thumbIdleWPx * 0.5f) / usable).coerceIn(0f, 1f)
                                val v = valueRange.start + f * span
                                if (activeThumb == 1) {
                                    onRangeChange(v.coerceAtMost(endValue), endValue)
                                } else if (activeThumb == 2) {
                                    onRangeChange(startValue, v.coerceAtLeast(startValue))
                                }
                            }
                        }
                    } finally {
                        activeThumb = 0
                    }
                }
            },
        contentAlignment = Alignment.CenterStart,
    ) {
        if (useGpuLens) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .requiredHeight(76.dp)
                    .alpha(0f)
                    .layerBackdrop(trackBackdrop)
                    .background(resolvedSurface),
                contentAlignment = Alignment.CenterStart,
            ) {
                Canvas(Modifier.fillMaxWidth().height(trackHeight), onDraw = drawTrack)
            }
        }
        Canvas(Modifier.fillMaxWidth().height(trackHeight), onDraw = drawTrack)
        val usable = (trackWidthPx - thumbIdleWPx).coerceAtLeast(0f)
        listOf(startF to startLens, endF to endLens).forEach { (f, lens) ->
            val tw = thumbIdleW + 10.dp * lens
            val th = thumbIdleH + 8.dp * lens
            val twPx = with(density) { tw.toPx() }
            val centerPx = thumbIdleWPx * 0.5f + usable * f
            val leftPx = (centerPx - twPx * 0.5f).roundToInt()
            val mod = if (lens > 0.04f && useGpuLens) {
                val veilAlpha = (0.96f * (1f - lens) + 0.08f * lens).coerceIn(0f, 1f)
                Modifier.drawBackdrop(
                    backdrop = trackBackdrop,
                    shape = { CircleShape },
                    effects = {
                        liquidVibrancyBlur(radiusPx = 0f, saturation = 1.28f)
                        liquidLensEffect(12.dp.toPx() * lens, 14.dp.toPx() * lens, depthEffect = true, chromaticAberration = 0.44f * lens)
                        appleGlassEdgeEffect(isDark = isDark, edgeAlpha = lens)
                    },
                    onDrawSurface = { drawRect(Color.White.copy(alpha = veilAlpha)) },
                    onDrawFront = null,
                )
            } else {
                Modifier
                    .clip(CircleShape)
                    .background(Color.White)
                    .border(0.55.dp, Color.Black.copy(alpha = if (isDark) 0.22f else 0.08f), CircleShape)
            }
            Box(
                modifier = Modifier
                    .offset { IntOffset(leftPx, 0) }
                    .size(width = tw, height = th)
                    .dropShadow(CircleShape, Shadow(if (lens > 0.1f) 9.dp else 4.dp, Color.Black, alpha = if (lens > 0.1f) 0.16f else 0.11f))
                    .then(mod),
            )
        }
    }
}

/**
 * Discrete stepped tick slider with snap feedback (mirrors Windows `GlassTickSlider`).
 */
@Composable
fun GlassTickSlider(
    value: Int,
    stepsCount: Int,
    onValueChange: (Int) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    val maxIdx = (stepsCount - 1).coerceAtLeast(1)
    GlassSlider(
        value = value.coerceIn(0, maxIdx).toFloat(),
        onValueChange = { onValueChange(it.roundToInt().coerceIn(0, maxIdx)) },
        modifier = modifier,
        valueRange = 0f..maxIdx.toFloat(),
        steps = (stepsCount - 2).coerceAtLeast(0),
        backdrop = backdrop,
    )
}

/**
 * iOS SwiftUI 27 `Picker(.segmented)` with concentric sliding liquid glass capsule indicator.
 */
@Composable
fun GlassSegmentedPicker(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    height: Dp = 36.dp,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    if (options.isEmpty()) return
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val inset = 3.dp
    val safeIndex = selectedIndex.coerceIn(0, options.lastIndex)
    var dragIndex by remember { mutableFloatStateOf(Float.NaN) }
    val targetIdx = if (!dragIndex.isNaN()) dragIndex else safeIndex.toFloat()
    val animatedIndex by animateFloatAsState(
        targetValue = targetIdx,
        animationSpec = if (!dragIndex.isNaN()) GlassMotion.navDragFollow() else GlassMotion.segmentSlide(),
        label = "segmentedIndicator",
    )

    BoxWithConstraints(
        modifier = modifier
            .fillMaxWidth()
            .height(height)
            .clip(CircleShape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .padding(inset)
            .pointerInput(options.size) {
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    val slotW = (size.width.toFloat() / options.size.toFloat()).coerceAtLeast(1f)
                    var dragged = false
                    val startX = down.position.x
                    val startY = down.position.y
                    try {
                        while (true) {
                            val ev = awaitPointerEvent()
                            val ch = ev.changes.firstOrNull { it.id == down.id } ?: break
                            if (!ch.pressed) {
                                if (dragged) {
                                    val finalIdx = dragIndex.roundToInt().coerceIn(0, options.lastIndex)
                                    onSelect(finalIdx)
                                    ch.consume()
                                }
                                break
                            }
                            if (!dragged) {
                                val dx = abs(ch.position.x - startX)
                                val dy = abs(ch.position.y - startY)
                                if (dy > viewConfiguration.touchSlop && dy > dx * 1.15f) break
                                if (dx > viewConfiguration.touchSlop && dx >= dy) dragged = true
                            }
                            if (dragged) {
                                dragIndex = ((ch.position.x / slotW) - 0.5f).coerceIn(0f, options.lastIndex.toFloat())
                                ch.consume()
                            }
                        }
                    } finally {
                        dragIndex = Float.NaN
                    }
                }
            },
    ) {
        val itemW = maxWidth / options.size.toFloat()
        val indicatorColor = if (isDark) Color(0xFF3A3A3C) else Color.White
        Box(
            modifier = Modifier
                .offset(x = itemW * animatedIndex)
                .width(itemW)
                .fillMaxHeight()
                .dropShadow(
                    shape = CircleShape,
                    shadow = Shadow(3.dp, Color.Black, alpha = if (isDark) 0.16f else 0.08f),
                )
                .clip(CircleShape)
                .background(indicatorColor),
        )
        Row(Modifier.matchParentSize()) {
            options.forEachIndexed { idx, label ->
                val selected = idx == safeIndex
                val textColor by animateColorAsState(
                    targetValue = when {
                        selected -> if (isDark) Color.White else Color(0xFF111111)
                        else -> if (isDark) Color.White.copy(alpha = 0.68f) else Color(0xFF141414).copy(alpha = 0.64f)
                    },
                    animationSpec = GlassMotion.smooth(0.18f),
                    label = "segLabelColor",
                )
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight()
                        .clip(CircleShape)
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                            onClick = { onSelect(idx) },
                        ),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = label,
                        fontSize = 13.sp,
                        fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                        color = textColor,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
}

/**
 * Mirrors SwiftUI 27 `Toggle(.checkbox)` with animated checkmark scale-in.
 */
@Composable
fun GlassCheckbox(
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    label: String? = null,
    enabled: Boolean = true,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val checkProgress by animateFloatAsState(
        targetValue = if (checked) 1f else 0f,
        animationSpec = GlassMotion.snappy(0.22f),
        label = "glassCheckbox",
    )
    val boxBg by animateColorAsState(
        targetValue = if (checked) {
            accentColor
        } else if (isDark) {
            Color.White.copy(alpha = 0.12f)
        } else {
            Color.Black.copy(alpha = 0.06f)
        },
        animationSpec = GlassMotion.smooth(0.16f),
        label = "glassCheckboxBg",
    )
    val shape = RoundedCornerShape(7.dp)

    Row(
        modifier = modifier
            .alpha(if (enabled) 1f else 0.45f)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                enabled = enabled,
                role = Role.Checkbox,
                onClick = { onCheckedChange(!checked) },
            ),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(22.dp)
                .clip(shape)
                .background(boxBg)
                .border(
                    width = 1.dp,
                    color = if (checked) {
                        accentColor
                    } else if (isDark) {
                        Color.White.copy(alpha = 0.28f)
                    } else {
                        Color.Black.copy(alpha = 0.22f)
                    },
                    shape = shape,
                ),
            contentAlignment = Alignment.Center,
        ) {
            if (checkProgress > 0.01f) {
                Canvas(
                    Modifier
                        .size(13.dp)
                        .graphicsLayer {
                            scaleX = checkProgress
                            scaleY = checkProgress
                            alpha = checkProgress
                        },
                ) {
                    val path = Path().apply {
                        moveTo(size.width * 0.12f, size.height * 0.54f)
                        lineTo(size.width * 0.40f, size.height * 0.80f)
                        lineTo(size.width * 0.88f, size.height * 0.20f)
                    }
                    drawPath(
                        path = path,
                        color = if (accentColor.luminance() > 0.58f) Color(0xFF111111) else Color.White,
                        style = Stroke(width = 2.1.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round),
                    )
                }
            }
        }
        if (label != null) {
            Spacer(Modifier.width(10.dp))
            Text(
                text = label,
                fontSize = 14.sp,
                color = if (isDark) Color(0xFFF2F2F7) else Color(0xFF1C1C1E),
            )
        }
    }
}

/**
 * Mirrors SwiftUI 27 `Picker(.radioGroup)` supporting vertical or horizontal layouts.
 */
@Composable
fun GlassRadioGroup(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    horizontal: Boolean = false,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val content: @Composable () -> Unit = {
        options.forEachIndexed { idx, label ->
            val selected = idx == selectedIndex
            val dotScale by animateFloatAsState(
                targetValue = if (selected) 1f else 0f,
                animationSpec = GlassMotion.snappy(0.22f),
                label = "radioDot",
            )
            val ringColor by animateColorAsState(
                targetValue = if (selected) {
                    accentColor
                } else if (isDark) {
                    Color.White.copy(alpha = 0.30f)
                } else {
                    Color.Black.copy(alpha = 0.24f)
                },
                animationSpec = GlassMotion.smooth(0.16f),
                label = "radioRing",
            )
            Row(
                modifier = Modifier
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        role = Role.RadioButton,
                        onClick = { onSelect(idx) },
                    )
                    .padding(vertical = 4.dp, horizontal = 2.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    modifier = Modifier
                        .size(20.dp)
                        .clip(CircleShape)
                        .border(1.6.dp, ringColor, CircleShape),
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
                                .background(accentColor),
                        )
                    }
                }
                Spacer(Modifier.width(8.dp))
                Text(
                    text = label,
                    fontSize = 14.sp,
                    color = if (isDark) Color(0xFFF2F2F7) else Color(0xFF1C1C1E),
                )
            }
        }
    }
    if (horizontal) {
        Row(modifier = modifier, horizontalArrangement = Arrangement.spacedBy(14.dp), content = { content() })
    } else {
        Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(8.dp), content = { content() })
    }
}

/**
 * Hairline adaptive divider matching iOS SwiftUI `Divider()`.
 */
@Composable
fun GlassDivider(
    modifier: Modifier = Modifier,
    thickness: Dp = 0.6.dp,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(thickness)
            .background(if (isDark) Color.White.copy(alpha = 0.12f) else Color.Black.copy(alpha = 0.08f)),
    )
}

/**
 * Icon + title primitive mirroring SwiftUI `Label(_:systemImage:)`.
 */
@Composable
fun GlassLabel(
    title: String,
    icon: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    Row(modifier = modifier, verticalAlignment = Alignment.CenterVertically) {
        icon()
        Spacer(Modifier.width(10.dp))
        Column {
            Text(
                text = title,
                fontSize = 14.sp,
                fontWeight = FontWeight.Medium,
                color = if (isDark) Color(0xFFF2F2F7) else Color(0xFF1C1C1E),
            )
            if (!subtitle.isNullOrEmpty()) {
                Text(
                    text = subtitle,
                    fontSize = 12.sp,
                    color = if (isDark) Color.White.copy(alpha = 0.60f) else Color.Black.copy(alpha = 0.54f),
                )
            }
        }
    }
}

/**
 * Key-value row mirroring SwiftUI `LabeledContent`.
 */
@Composable
fun GlassLabeledContent(
    label: String,
    modifier: Modifier = Modifier,
    value: String? = null,
    content: (@Composable () -> Unit)? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    Row(
        modifier = modifier
            .fillMaxWidth()
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(
            text = label,
            fontSize = 14.sp,
            color = if (isDark) Color(0xFFF2F2F7) else Color(0xFF1C1C1E),
        )
        if (content != null) {
            content()
        } else if (value != null) {
            Text(
                text = value,
                fontSize = 14.sp,
                color = if (isDark) Color.White.copy(alpha = 0.58f) else Color.Black.copy(alpha = 0.52f),
            )
        }
    }
}

/**
 * Solid readable grouped section card mirroring iOS `Form { Section { ... } }`
 * (follows Apple HIG: content stays solid/readable beneath liquid glass chrome).
 */
@Composable
fun GlassFormSection(
    title: String? = null,
    modifier: Modifier = Modifier,
    footer: String? = null,
    cornerRadius: Dp = LiquidGlassTokens.CardCornerRadius,
    content: @Composable ColumnScope.() -> Unit,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    Column(modifier = modifier.fillMaxWidth()) {
        if (!title.isNullOrEmpty()) {
            Text(
                text = title,
                fontSize = 13.sp,
                fontWeight = FontWeight.Medium,
                color = LiquidGlassTokens.secondaryInk(isDark),
                modifier = Modifier.padding(start = 16.dp, bottom = 6.dp),
            )
        }
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(shape)
                .background(LiquidGlassTokens.cardBackground(isDark))
                .padding(horizontal = 16.dp, vertical = 10.dp),
            content = content,
        )
        if (!footer.isNullOrEmpty()) {
            Text(
                text = footer,
                fontSize = 12.sp,
                color = LiquidGlassTokens.secondaryInk(isDark),
                modifier = Modifier.padding(start = 16.dp, top = 6.dp),
            )
        }
    }
}

/**
 * Keyboard shortcut keycap badge mirroring Windows `GlassKeyHint`.
 */
@Composable
fun GlassKeyHint(
    shortcut: String,
    modifier: Modifier = Modifier,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val shape = RoundedCornerShape(6.dp)
    Box(
        modifier = modifier
            .clip(shape)
            .background(if (isDark) Color.White.copy(alpha = 0.12f) else Color.Black.copy(alpha = 0.06f))
            .border(0.6.dp, if (isDark) Color.White.copy(alpha = 0.18f) else Color.Black.copy(alpha = 0.10f), shape)
            .padding(horizontal = 6.dp, vertical = 2.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = shortcut,
            fontSize = 11.sp,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.Medium,
            color = if (isDark) Color.White.copy(alpha = 0.78f) else Color.Black.copy(alpha = 0.68f),
        )
    }
}

/**
 * Mirrors SwiftUI 27 `Toggle(.button)` capsule button with spring accent transition & press bounce.
 */
@Composable
fun GlassToggleButton(
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    icon: (@Composable (Color) -> Unit)? = null,
    accentColor: Color = MiuixTheme.colorScheme.primary,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val interactionSource = remember { MutableInteractionSource() }
    var pressing by remember { mutableStateOf(false) }
    val scale by animateFloatAsState(
        targetValue = if (pressing) 0.94f else 1f,
        animationSpec = if (pressing) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
        label = "toggleBtnScale",
    )
    val bg by animateColorAsState(
        targetValue = if (checked) accentColor else LiquidGlassTokens.inputFill(isDark),
        animationSpec = GlassMotion.smooth(0.26f),
        label = "toggleBtnBg",
    )
    val fg = if (checked) {
        if (accentColor.luminance() > 0.58f) Color(0xFF111111) else Color.White
    } else {
        LiquidGlassTokens.primaryInk(isDark)
    }
    Row(
        modifier = modifier
            .graphicsLayer {
                scaleX = scale
                scaleY = scale
            }
            .height(36.dp)
            .clip(CircleShape)
            .background(bg)
            .border(
                width = 0.6.dp,
                color = if (checked) Color.White.copy(alpha = 0.26f) else LiquidGlassTokens.hairline(isDark),
                shape = CircleShape,
            )
            .pointerInput(checked) {
                awaitEachGesture {
                    awaitFirstDown(requireUnconsumed = false)
                    pressing = true
                    try {
                        while (true) {
                            val ev = awaitPointerEvent()
                            val ch = ev.changes.firstOrNull() ?: break
                            if (!ch.pressed) {
                                if (!ch.isConsumed) onCheckedChange(!checked)
                                break
                            }
                        }
                    } finally {
                        pressing = false
                    }
                }
            }
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        if (icon != null) icon(fg)
        Text(
            text = label,
            fontSize = 13.sp,
            fontWeight = if (checked) FontWeight.SemiBold else FontWeight.Medium,
            color = fg,
        )
    }
}

/**
 * Mirrors iOS 27 Control Center vertical capsule slider (volume / brightness).
 */
@Composable
fun GlassVerticalSlider(
    value: Float,
    onValueChange: (Float) -> Unit,
    modifier: Modifier = Modifier,
    width: Dp = 56.dp,
    height: Dp = 148.dp,
    accentColor: Color = Color.White,
    icon: (@Composable (Color) -> Unit)? = null,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    var pressing by remember { mutableStateOf(false) }
    val scale by animateFloatAsState(
        targetValue = if (pressing) 1.045f else 1f,
        animationSpec = if (pressing) GlassMotion.pillPress() else GlassMotion.controlPressUp(),
        label = "vSliderScale",
    )
    val clamped = value.coerceIn(0f, 1f)
    val shape = LiquidSquircleShape(CornerSize(22.dp), LiquidGlassTokens.CornerSmoothing)
    val fillCol = if (isDark) accentColor.copy(alpha = 0.90f) else Color.White

    Box(
        modifier = modifier
            .size(width = width, height = height)
            .graphicsLayer {
                scaleX = scale
                scaleY = scale
            }
            .dropShadow(shape, Shadow(if (pressing) 8.dp else 3.dp, Color.Black, alpha = if (isDark) 0.20f else 0.08f))
            .clip(shape)
            .background(if (isDark) Color.White.copy(alpha = 0.16f) else Color.Black.copy(alpha = 0.12f))
            .border(0.6.dp, if (isDark) Color.White.copy(alpha = 0.14f) else Color.Black.copy(alpha = 0.06f), shape)
            .pointerInput(Unit) {
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    pressing = true
                    onValueChange((1f - down.position.y / size.height.toFloat()).coerceIn(0f, 1f))
                    try {
                        while (true) {
                            val ev = awaitPointerEvent()
                            val ch = ev.changes.firstOrNull { it.id == down.id } ?: break
                            if (!ch.pressed) break
                            ch.consume()
                            onValueChange((1f - ch.position.y / size.height.toFloat()).coerceIn(0f, 1f))
                        }
                    } finally {
                        pressing = false
                    }
                }
            },
        contentAlignment = Alignment.BottomCenter,
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .fillMaxHeight(clamped)
                .background(fillCol),
        )
        if (icon != null) {
            Box(
                modifier = Modifier.padding(bottom = 14.dp),
                contentAlignment = Alignment.Center,
            ) {
                val iconTint = if (clamped > 0.22f) {
                    Color(0xFF1C1C1E)
                } else if (isDark) {
                    Color.White.copy(alpha = 0.78f)
                } else {
                    Color(0xFF3A3A3C)
                }
                icon(iconTint)
            }
        }
    }
}
