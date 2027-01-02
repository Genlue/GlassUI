// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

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
import top.yukonga.glassui.kmp.basic.LocalSwitchContent
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.liquidVibrancyBlur
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.internal.appleGlassEdgeEffect
import top.yukonga.glassui.kmp.glass.internal.liquidLensEffect
import top.yukonga.glassui.kmp.material.BorderRole
import top.yukonga.glassui.kmp.material.ContrastPreference
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalColorEnvironment
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.theme.GlassTheme
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * Installs [GlassToggle] as the renderer for every `glassui-ui` `Switch` (and `SwitchPreference`)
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
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    enabled: Boolean = true,
    accentColor: Color = Color.Unspecified,
    surfaceColor: Color = Color.Unspecified,
) {
    val isDark = isGlassDarkTheme()
    val appearsActive = LocalAppearsActive.current
    val reduceTransparency = LocalReduceTransparency.current
    val colorEnv = LocalColorEnvironment.current
    val highContrast = colorEnv.contrast == ContrastPreference.Increased
    val resolvedAccent = if (accentColor != Color.Unspecified) accentColor else colorEnv.effectiveTint()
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

    val activeTrack = if (appearsActive) resolvedAccent else resolvedAccent.copy(alpha = 0.72f)
    val inactiveTrack = LiquidGlassTokens.toggleInactiveTrack(isDark)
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
                    width = if (highContrast) 1.25.dp else 0.6.dp,
                    color = if (highContrast) {
                        colorEnv.border(BorderRole.StrongBorder)
                    } else if (checked) {
                        Color.White.copy(alpha = 0.20f)
                    } else {
                        Color.White.copy(alpha = if (isDark) 0.08f else 0.30f)
                    },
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
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    accentColor: Color = Color.Unspecified,
    onValueChangeFinished: (() -> Unit)? = null,
    trackHeight: Dp = 8.dp,
    surfaceColor: Color = Color.Unspecified,
) {
    val isDark = isGlassDarkTheme()
    val appearsActive = LocalAppearsActive.current
    val reduceTransparency = LocalReduceTransparency.current
    val colorEnv = LocalColorEnvironment.current
    val highContrast = colorEnv.contrast == ContrastPreference.Increased
    val resolvedAccent = if (accentColor != Color.Unspecified) accentColor else colorEnv.effectiveTint()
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

    val trackBg = LiquidGlassTokens.sliderTrack(isDark)
    val fillCol = if (appearsActive) resolvedAccent else resolvedAccent.copy(alpha = 0.65f)
    val highContrastBorder = if (highContrast) colorEnv.border(BorderRole.StrongBorder) else Color.Unspecified
    val trackBackdrop = rememberLayerBackdrop()
    val useGpuLens = !reduceTransparency && isRuntimeShaderSupported()
    val containerH = 44.dp

    val drawTrack: androidx.compose.ui.graphics.drawscope.DrawScope.() -> Unit = {
        val h = size.height
        val r = CornerRadius(h * 0.5f)
        drawRoundRect(color = trackBg, cornerRadius = r)
        val fillW = (size.width * frac).coerceAtLeast(h)
        drawRoundRect(color = fillCol, size = Size(fillW, h), cornerRadius = r)
        if (highContrast && highContrastBorder != Color.Unspecified) {
            drawRoundRect(
                color = highContrastBorder,
                cornerRadius = r,
                style = Stroke(width = 1.dp.toPx()),
            )
        }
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
 * iOS SwiftUI 27 `Picker(.segmented)` with concentric sliding liquid glass capsule indicator.
 */
@Composable
fun GlassSegmentedPicker(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    height: Dp = 40.dp,
    accentColor: Color = GlassTheme.colorScheme.primary,
) {
    if (options.isEmpty()) return
    val isDark = isGlassDarkTheme()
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
            .glassBackgroundFill(CircleShape, LiquidGlassTokens.segmentedTrack(isDark))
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
        val indicatorColor = LiquidGlassTokens.segmentedThumb(isDark)
        Box(
            modifier = Modifier
                .offset(x = itemW * animatedIndex)
                .width(itemW)
                .fillMaxHeight()
                .dropShadow(
                    shape = CircleShape,
                    shadow = Shadow(3.dp, Color.Black, alpha = if (isDark) 0.09f else 0.045f),
                )
                .clip(CircleShape)
                .background(indicatorColor)
                .border(0.75.dp, LiquidGlassTokens.cardBorder(isDark), CircleShape),
        )
        Row(Modifier.matchParentSize()) {
            options.forEachIndexed { idx, label ->
                val selected = idx == safeIndex
                val segInteraction = remember { MutableInteractionSource() }
                val segPress by rememberGlassPressProgress(segInteraction)
                val segScale = 1f + 0.04f * segPress
                val textColor by animateColorAsState(
                    targetValue = when {
                        selected -> LiquidGlassTokens.primaryInk(isDark)
                        else -> LiquidGlassTokens.secondaryInk(isDark)
                    },
                    animationSpec = GlassMotion.smooth(0.18f),
                    label = "segLabelColor",
                )
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight()
                        .graphicsLayer {
                            scaleX = segScale
                            scaleY = segScale
                        }
                        .clip(CircleShape)
                        .clickable(
                            interactionSource = segInteraction,
                            indication = null,
                            onClick = { onSelect(idx) },
                        ),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = label,
                        fontSize = 15.sp,
                        fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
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
 * Hairline adaptive divider matching iOS SwiftUI `Divider()`.
 */
@Composable
fun GlassDivider(
    modifier: Modifier = Modifier,
    thickness: Dp = 0.6.dp,
) {
    val isDark = isGlassDarkTheme()
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(thickness)
            .background(LiquidGlassTokens.hairline(isDark)),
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
    val isDark = isGlassDarkTheme()
    Row(modifier = modifier, verticalAlignment = Alignment.CenterVertically) {
        icon()
        Spacer(Modifier.width(10.dp))
        Column {
            Text(
                text = title,
                fontSize = 17.sp,
                fontWeight = FontWeight.SemiBold,
                color = LiquidGlassTokens.primaryInk(isDark),
            )
            if (!subtitle.isNullOrEmpty()) {
                Text(
                    text = subtitle,
                    fontSize = 13.sp,
                    fontWeight = FontWeight.Medium,
                    color = LiquidGlassTokens.secondaryInk(isDark),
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
    val isDark = isGlassDarkTheme()
    Row(
        modifier = modifier
            .fillMaxWidth()
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = label,
            fontSize = 17.sp,
            fontWeight = FontWeight.Medium,
            color = LiquidGlassTokens.primaryInk(isDark),
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        if (content != null) {
            Box(contentAlignment = Alignment.CenterEnd) {
                content()
            }
        } else if (value != null) {
            Text(
                text = value,
                fontSize = 16.sp,
                fontWeight = FontWeight.Medium,
                color = LiquidGlassTokens.secondaryInk(isDark),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

/**
 * Solid readable grouped section card mirroring iOS `Form { Section { ... } }`.
 *
 * Design language (SwiftUI 27): embedded content panels stay **solid** — opaque card background
 * (`#FFFFFF` / `#1B1C20`) plus a hairline outline — and never sample the backdrop. Glass is
 * reserved for floating chrome (top bar, navigation) and overlays.
 */
@Composable
fun GlassFormSection(
    title: String? = null,
    modifier: Modifier = Modifier,
    footer: String? = null,
    cornerRadius: Dp = LiquidGlassTokens.CardCornerRadius,
    content: @Composable ColumnScope.() -> Unit,
) {
    val isDark = isGlassDarkTheme()
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(CornerSize(cornerRadius), LiquidGlassTokens.CornerSmoothing)
    }
    Column(modifier = modifier.fillMaxWidth()) {
        if (!title.isNullOrEmpty()) {
            Text(
                text = title,
                style = GlassType.SectionHeader,
                color = LiquidGlassTokens.primaryInk(isDark),
                modifier = Modifier.padding(start = 16.dp, bottom = 8.dp),
            )
        }
        Column(
            modifier = Modifier
                .fillMaxWidth()
                // Background-only rounding: children (list rows, buttons, toggles) keep their
                // press swell, lens refraction and shadows even at the card's edges.
                .glassBackgroundFill(shape, LiquidGlassTokens.cardBackground(isDark))
                .border(0.6.dp, LiquidGlassTokens.cardBorder(isDark), shape)
                .padding(horizontal = 16.dp, vertical = 12.dp),
            content = content,
        )
        if (!footer.isNullOrEmpty()) {
            Text(
                text = footer,
                style = GlassType.Footnote,
                color = LiquidGlassTokens.secondaryInk(isDark),
                modifier = Modifier.padding(start = 16.dp, top = 8.dp),
            )
        }
    }
}
