// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@file:OptIn(InternalGraphicsResourceApi::class)

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.computedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.BlurEffect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorProducer
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.TileMode
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.rememberVectorPainter
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.changedToUp
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.fastCoerceIn
import kotlinx.coroutines.delay
import top.yukonga.glassui.kmp.basic.BadgedBox
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.LayerBackdrop
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.liquidVibrancyBlur
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.internal.appleGlassEdgeEffect
import top.yukonga.glassui.kmp.glass.internal.liquidLensEffect
import top.yukonga.glassui.kmp.material.GlassShadow
import top.yukonga.glassui.kmp.material.GlassShadows
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalGlassClarity
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.material.addLiquidSquircle
import top.yukonga.glassui.kmp.material.drawLiquidBloomStroke
import top.yukonga.glassui.kmp.material.glassConcentricShape
import top.yukonga.glassui.kmp.material.internal.InternalGraphicsResourceApi
import top.yukonga.glassui.kmp.material.internal.rememberGraphicsResourceGeneration
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.material.resolveForEnvironment
import top.yukonga.glassui.kmp.theme.GlassTheme
import kotlin.math.abs
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.time.Duration.Companion.milliseconds

/**
 * One destination in a [GlassNavigationBar] or a [GlassNavigationRail].
 */
@Stable
data class GlassNavigationItem(
    val icon: ImageVector,
    val label: String? = null,
    val contentDescription: String? = null,
    val badge: (@Composable () -> Unit)? = null,
)

/** Default values for [GlassNavigationBar], aligned with LiquidTab & SwiftUI 27 `TabView`. */
object GlassNavigationBarDefaults {

    /** Floating capsule height (LiquidTab default = 56 dp). */
    val Height: Dp = LiquidGlassTokens.BarHeight

    /** Default width per tab slot (LiquidTab default = 76 dp, range 64..92 dp). */
    val TabWidth: Dp = LiquidGlassTokens.TabWidth

    /** Maximum floating capsule width (LiquidTab default = 380 dp). */
    val MaxBarWidth: Dp = LiquidGlassTokens.MaxBarWidth

    /** Space between the glass capsule and an optional trailing action. */
    val ActionSpacing: Dp = 12.dp

    /** Size of an icon. */
    val IconSize: Dp = 24.dp

    /** Caption size in dp. */
    val LabelSize: Dp = 11.dp

    /** Caption size used when the system font scale reaches 1.6. */
    val LargeLabelSize: Dp = 15.dp

    /** Space above and below each icon-and-caption group. */
    val ContentPaddingVertical: Dp = 4.dp

    /** Gap between an icon and its caption. */
    val LabelSpacing: Dp = 1.dp

    /** Inset between the outer capsule and the inner floating pill (LiquidTab = 4 dp). */
    val IndicatorPaddingVertical: Dp = LiquidGlassTokens.BarInnerPadding

    /** Horizontal inset inside the outer capsule (LiquidTab = 4 dp). */
    val ContentPaddingHorizontal: Dp = LiquidGlassTokens.BarInnerPadding

    /** Overhang kept at 0 dp so the pill aligns crisply with the LiquidTab 4 dp inset. */
    val IndicatorOverhang: Dp = 0.dp

    /** Opacity of the destination under the finger when lens refraction is unavailable. */
    val PressedAlpha: Float = 0.6f

    /** The capsule's liquid material (2 dp crisp blur, 40% tint). */
    @Composable
    fun material(): LiquidGlass = LiquidGlass.Regular.withRole(GlassSurfaceRole.TabBar)

    /** Resting indicator pill fill (Windows `navigation.rs` recessed dark well / light neutral). */
    @Composable
    @ReadOnlyComposable
    fun indicatorColor(): Color = LiquidGlassTokens.tabRestingPill(isGlassDarkTheme())

    /** Subtle pressed tint inside the chromatic dispersion lens. */
    @Composable
    @ReadOnlyComposable
    fun indicatorPressedColor(): Color = indicatorTint().copy(
        alpha = if (isGlassDarkTheme()) 0.26f else 0.16f,
    )

    @Composable
    @ReadOnlyComposable
    private fun indicatorTint(): Color = if (isGlassDarkTheme()) Color.White else Color.Black
}

/**
 * A floating LiquidTab glass bottom bar aligned with SwiftUI 27's floating `TabView`.
 *
 * Features:
 * - Detached floating capsule (`56 dp` height, `items.size * 76 dp` width capped at `380 dp`,
 *   continuous inward squircle curve, `10 dp` soft ambient shadow)
 * - Outer optical pipeline: `1.5x` vibrancy → `2 dp` crisp GPU blur (`downscaleFactor = 1f`) →
 *   `24/24 dp` SDF rim refraction → `40%` liquid tint → `-45°` dual-peak gravity bloom stroke
 * - Combined-backdrop active indicator pill that scales up (`78/56 ≈ 1.39x`) on press/drag and
 *   refracts + chromatically disperses the tab icons and labels underneath it (`10/14 dp`, `0.5`
 *   7-band dispersion, cyan/pink caustics, `+90°` gravity-rotated bloom stroke)
 * - Responds to [LocalAppearsActive] so inactive windows gently soften highlights
 */
@Composable
fun GlassNavigationBar(
    items: List<GlassNavigationItem>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    backdrop: Backdrop?,
    modifier: Modifier = Modifier,
    defaultWindowInsetsPadding: Boolean = true,
    shape: LiquidSquircleShape = LiquidSquircleShape(GlassSurfaceRole.TabBar.cornerRadiusDp.dp),
    alpha: Float = 1f,
    visible: Boolean = true,
    shadow: GlassShadow? = GlassShadows.Float,
    height: Dp = GlassNavigationBarDefaults.Height,
    material: LiquidGlass? = GlassNavigationBarDefaults.material(),
    indicatorColor: Color = GlassNavigationBarDefaults.indicatorColor(),
    indicatorPressedColor: Color = GlassNavigationBarDefaults.indicatorPressedColor(),
    selectedColor: Color = GlassTheme.colorScheme.primary,
    unselectedColor: Color = GlassTheme.colorScheme.onBackground,
    trailingAction: (@Composable () -> Unit)? = null,
) {
    if (items.isEmpty()) return
    val index = selectedIndex.coerceIn(0, items.lastIndex)
    val iconGeneration = rememberGraphicsResourceGeneration()
    val density = LocalDensity.current
    val layoutDirection = LocalLayoutDirection.current
    val isDark = isGlassDarkTheme()
    val appearsActive = LocalAppearsActive.current
    val clarity = LocalGlassClarity.current
    val reduceTransparency = LocalReduceTransparency.current
    val activeFactor = if (appearsActive) 1f else LiquidGlassTokens.InactiveSpecularFactor
    val clampedAlpha = alpha.fastCoerceIn(0f, 1f)

    val labelSize = with(density) {
        if (fontScale >= 1.6f) GlassNavigationBarDefaults.LargeLabelSize.toSp() else GlassNavigationBarDefaults.LabelSize.toSp()
    }
    val innerPad = GlassNavigationBarDefaults.ContentPaddingHorizontal
    val innerPadPx = with(density) { innerPad.toPx() }
    val barHeight = height.coerceAtLeast(48.dp)
    val indicatorHeight = (barHeight - GlassNavigationBarDefaults.IndicatorPaddingVertical * 2).coerceAtLeast(36.dp)
    val targetBarWidth = (items.size * GlassNavigationBarDefaults.TabWidth.value).dp
        .coerceAtMost(GlassNavigationBarDefaults.MaxBarWidth)
    val resolvedMaterial = material ?: GlassNavigationBarDefaults.material()
    val resolved = remember(resolvedMaterial, clarity, appearsActive, reduceTransparency, isDark) {
        resolvedMaterial.resolveForEnvironment(isDark, clarity, appearsActive, reduceTransparency)
    }
    val blurRadiusPx = with(density) { resolved.blurRadius.toPx() }
    val configuredFill = resolved.tintColor.takeIf { it != Color.Unspecified } ?: Color.Transparent

    val barShape = shape
    // Windows TabBar: outer radius is the TabBar role radius; the resting lens uses the exact
    // concentric radius (outer - inset), and the pressed lens expands toward the ControlLens radius.
    val outerBarRadius = GlassSurfaceRole.TabBar.cornerRadiusDp.dp
    val pillShape = remember(outerBarRadius, innerPad) { glassConcentricShape(outerBarRadius, innerPad) }
    val pressShape = remember(indicatorHeight, outerBarRadius) {
        val pressRadius = minOf(indicatorHeight / 2, GlassSurfaceRole.ControlLens.cornerRadiusDp.dp)
        LiquidSquircleShape(pressRadius)
    }
    val pressRadiusPx = with(density) { minOf(indicatorHeight / 2, GlassSurfaceRole.ControlLens.cornerRadiusDp.dp).toPx() }

    val useLiquidShader = backdrop != null && isRuntimeShaderSupported() && !resolved.isSolidFallback
    val useAppleFace = resolvedMaterial.tintColor == Color.Unspecified
    val tabsBackdrop = rememberLayerBackdrop()
    // Records the processed outer glass capsule (post-vibrancy, blur, lens, AppleGlass face, tint)
    // so unselected tab labels/icons sample the real layer beneath them instead of the raw page.
    val navSurfaceBackdrop = if (useLiquidShader) rememberLayerBackdrop() else null
    val combinedBackdrop = remember(backdrop, tabsBackdrop) {
        backdrop?.let { CombinedBackdrop(it, tabsBackdrop) }
    }

    var tabWidthPx by remember { mutableFloatStateOf(0f) }
    var dragIndex by remember { mutableFloatStateOf(index.toFloat()) }
    var dragging by remember { mutableStateOf(false) }
    var pressedIndex by remember { mutableStateOf<Int?>(null) }

    LaunchedEffect(index) {
        if (!dragging) dragIndex = index.toFloat()
    }

    val isInteracting = dragging || pressedIndex != null
    val pressProgress by animateFloatAsState(
        targetValue = if (useLiquidShader && isInteracting) 1f else 0f,
        animationSpec = GlassMotion.pillPress(),
        label = "liquidNavPress",
    )
    val settledIndex by animateFloatAsState(
        targetValue = if (dragging) dragIndex else (pressedIndex ?: index).toFloat(),
        animationSpec = GlassMotion.navIndicator(),
        label = "liquidNavSelection",
    )

    val showScale = remember { Animatable(if (visible) 1f else GlassMotion.NAV_HIDE_SCALE) }
    var interactionEnabled by remember { mutableStateOf(visible) }
    LaunchedEffect(visible) {
        if (visible) {
            interactionEnabled = true
            delay(GlassMotion.NAV_SHOW_DELAY_MS.milliseconds)
            showScale.animateTo(1f, GlassMotion.navShowHide())
        } else {
            showScale.animateTo(GlassMotion.NAV_HIDE_SCALE, GlassMotion.navShowHide())
            interactionEnabled = false
        }
    }

    val onSelectState by rememberUpdatedState(onSelect)
    val horizontalInsetsModifier = if (defaultWindowInsetsPadding) {
        val cutout = WindowInsets.displayCutout
        val navBars = WindowInsets.navigationBars
        val horizontalInsets = remember(cutout, navBars) {
            cutout.union(navBars).only(WindowInsetsSides.Horizontal)
        }
        Modifier.windowInsetsPadding(horizontalInsets)
    } else {
        Modifier
    }

    val wrappedTrailingAction: (@Composable () -> Unit)? = remember(trailingAction, interactionEnabled) {
        trailingAction?.let { action ->
            {
                Box(
                    modifier = Modifier
                        .then(if (interactionEnabled) Modifier else Modifier.clearAndSetSemantics { })
                        .layout { measurable, constraints ->
                            val placeable = measurable.measure(constraints)
                            layout(placeable.width, placeable.height) {
                                if (interactionEnabled) placeable.placeRelative(0, 0)
                            }
                        },
                ) { action() }
            }
        }
    }

    val heightScale = (barHeight.value / 64f).coerceIn(0.84f, 1.05f)

    GlassNavigationBarLayout(
        modifier = Modifier
            .then(horizontalInsetsModifier)
            .then(modifier)
            .fillMaxWidth()
            .then(glassNavigationBarBottomPadding(defaultWindowInsetsPadding))
            .graphicsLayer {
                val show = showScale.value
                val visibility = ((show - GlassMotion.NAV_HIDE_SCALE) / (1f - GlassMotion.NAV_HIDE_SCALE))
                    .coerceIn(0f, 1f)
                scaleX = show
                scaleY = show
                this.alpha = visibility * clampedAlpha
                val blurPx = ((1f - visibility) * GlassMotion.NAV_HIDE_BLUR_DP).dp.toPx()
                renderEffect = if (blurPx > 0.5f) BlurEffect(blurPx, blurPx, TileMode.Decal) else null
            },
        trailingAction = wrappedTrailingAction,
    ) {
        Box(
            modifier = Modifier
                .width(targetBarWidth)
                .widthIn(max = GlassNavigationBarDefaults.MaxBarWidth)
                .heightIn(min = barHeight)
                .height(barHeight)
                .selectableGroup()
                .onSizeChanged { size ->
                    tabWidthPx = ((size.width - innerPadPx * 2f) / items.size.toFloat()).coerceAtLeast(0f)
                }
                .then(
                    if (shadow != null) {
                        Modifier.dropShadow(
                            shape = barShape,
                            shadow = Shadow(
                                radius = LiquidGlassTokens.ShadowBlurRadius,
                                color = Color.Black,
                                alpha = LiquidGlassTokens.shadowAlpha(isDark) * activeFactor,
                            ),
                        )
                    } else {
                        Modifier
                    },
                ),
            contentAlignment = Alignment.CenterStart,
        ) {
            // Layer 1: Outer liquid glass capsule backdrop (vibrancy → blur → rim lens → tint → bloom stroke).
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .then(
                        if (navSurfaceBackdrop != null) {
                            Modifier.layerBackdrop(navSurfaceBackdrop)
                        } else {
                            Modifier
                        },
                    )
                    .then(
                        if (useLiquidShader) {
                            Modifier.drawBackdrop(
                                backdrop = backdrop,
                                shape = { barShape },
                                effects = {
                                    liquidVibrancyBlur(
                                        radiusPx = blurRadiusPx,
                                        saturation = resolved.saturation,
                                    )
                                    liquidLensEffect(
                                        refractionHeightPx = resolved.refractionHeight.toPx(),
                                        refractionAmountPx = resolved.refractionAmount.toPx(),
                                        depthEffect = resolved.depthEffect,
                                        chromaticAberration = resolved.chromaticAberration,
                                    )
                                    appleGlassEdgeEffect(
                                        isDark = isDark,
                                        edgeAlpha = clampedAlpha * activeFactor,
                                        clarity = clarity,
                                        useAppleFace = useAppleFace,
                                    )
                                },
                                onDrawSurface = if (!useAppleFace && configuredFill.alpha > 0.001f) {
                                    {
                                        drawRect(configuredFill.copy(alpha = configuredFill.alpha * clampedAlpha))
                                    }
                                } else {
                                    null
                                },
                                onDrawFront = null,
                            )
                        } else {
                            Modifier
                                .clip(barShape)
                                .background(
                                    if (resolved.isSolidFallback) {
                                        configuredFill.copy(alpha = 1f)
                                    } else {
                                        GlassTheme.colorScheme.surfaceContainer
                                    },
                                )
                                .then(
                                    if (resolved.strokeEnabled) {
                                        Modifier.glassFallbackEdge(barShape, isDark, activeFactor * clampedAlpha)
                                    } else {
                                        Modifier
                                    },
                                )
                        },
                    ),
            )

            // Layer 2: Resting indicator pill sits BEHIND the crisp icons & labels so selected colors
            // never dim at rest, while still gliding smoothly with the spring.
            val shaderPressPill = useLiquidShader && combinedBackdrop != null
            if (tabWidthPx > 0f && (if (shaderPressPill) pressProgress < 0.999f else !isInteracting)) {
                val pillWidthDp = with(density) { tabWidthPx.toDp() }
                Box(
                    modifier = Modifier
                        .padding(horizontal = innerPad)
                        .graphicsLayer {
                            val dir = if (layoutDirection == LayoutDirection.Rtl) -1f else 1f
                            translationX = dir * settledIndex * tabWidthPx
                            this.alpha = if (shaderPressPill) (1f - pressProgress).coerceIn(0f, 1f) else 1f
                        }
                        .height(indicatorHeight)
                        .width(pillWidthDp)
                        .clip(pillShape)
                        .background(indicatorColor),
                )
            }
            // Layer 2b: Without a chromatic-dispersion sheet the pressed fill still needs a pill:
            // swap the resting indicator for [indicatorPressedColor] behind the tabs while touching.
            if (tabWidthPx > 0f && !shaderPressPill && isInteracting) {
                val pillWidthDp = with(density) { tabWidthPx.toDp() }
                Box(
                    modifier = Modifier
                        .padding(horizontal = innerPad)
                        .graphicsLayer {
                            val dir = if (layoutDirection == LayoutDirection.Rtl) -1f else 1f
                            translationX = dir * settledIndex * tabWidthPx
                        }
                        .height(indicatorHeight)
                        .width(pillWidthDp)
                        .clip(pressShape)
                        .background(indicatorPressedColor),
                )
            }

            // Layer 3: Interactive tabs Row (razor-sharp icons & labels on top of resting pill).
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .then(
                        if (interactionEnabled) {
                            Modifier.pointerInput(items.size, innerPadPx, layoutDirection) {
                                awaitEachGesture {
                                    val down = awaitFirstDown(requireUnconsumed = false)
                                    val totalW = size.width.toFloat()
                                    val slotW = ((totalW - innerPadPx * 2f) / items.size.toFloat()).coerceAtLeast(1f)
                                    fun logicalX(x: Float) = if (layoutDirection == LayoutDirection.Rtl) totalW - x else x
                                    fun indexAt(x: Float): Int = ((x - innerPadPx) / slotW)
                                        .toInt()
                                        .coerceIn(0, items.lastIndex)

                                    val downX = logicalX(down.position.x)
                                    val currentIdx = indexAt(downX)
                                    pressedIndex = currentIdx
                                    dragIndex = currentIdx.toFloat()
                                    var hasDragged = false
                                    try {
                                        while (true) {
                                            val event = awaitPointerEvent()
                                            val change = event.changes.firstOrNull { it.id == down.id } ?: break
                                            if (change.isConsumed) break
                                            if (!change.pressed) {
                                                if (change.changedToUp()) {
                                                    val finalIdx = if (hasDragged) {
                                                        dragIndex.roundToInt().coerceIn(0, items.lastIndex)
                                                    } else {
                                                        currentIdx
                                                    }
                                                    onSelectState(finalIdx)
                                                    change.consume()
                                                }
                                                break
                                            }
                                            val lx = logicalX(change.position.x)
                                            if (!hasDragged && abs(lx - downX) > viewConfiguration.touchSlop) {
                                                hasDragged = true
                                                dragging = true
                                            }
                                            if (hasDragged) {
                                                val target = ((lx - innerPadPx) / slotW - 0.5f)
                                                    .fastCoerceIn(0f, items.lastIndex.toFloat())
                                                dragIndex = target
                                                pressedIndex = target.roundToInt().coerceIn(0, items.lastIndex)
                                                change.consume()
                                            }
                                        }
                                    } finally {
                                        dragging = false
                                        pressedIndex = null
                                    }
                                }
                            }
                        } else {
                            Modifier
                        },
                    )
                    .padding(innerPad),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                items.forEachIndexed { position, item ->
                    key(item) {
                        LiquidNavTabContent(
                            item = item,
                            position = position,
                            selected = position == index,
                            selectedColor = selectedColor,
                            unselectedColor = unselectedColor,
                            surfaceBackdrop = navSurfaceBackdrop,
                            isDarkTheme = isDark,
                            autoContrastEnabled = useLiquidShader,
                            labelSize = labelSize,
                            tabScale = heightScale,
                            interactionEnabled = interactionEnabled,
                            onSelect = onSelectState,
                            iconGeneration = iconGeneration,
                        )
                    }
                }
            }

            // Layer 4: Invisible tinted tabs layer sampled together with the page backdrop so the
            // pressed active pill refracts and chromatically disperses icons & labels underneath.
            if (useLiquidShader) {
                Row(
                    modifier = Modifier
                        .alpha(0f)
                        .fillMaxWidth()
                        .height(indicatorHeight)
                        .layerBackdrop(tabsBackdrop)
                        .drawBackdrop(
                            backdrop = backdrop,
                            shape = { barShape },
                            effects = {
                                liquidVibrancyBlur(
                                    radiusPx = blurRadiusPx,
                                    saturation = LiquidGlassTokens.DefaultSaturation,
                                )
                                liquidLensEffect(
                                    refractionHeightPx = LiquidGlassTokens.OuterRefractionHeight.toPx(),
                                    refractionAmountPx = LiquidGlassTokens.OuterRefractionAmount.toPx(),
                                )
                            },
                            onDrawSurface = { drawRect(configuredFill) },
                        )
                        .padding(horizontal = innerPad),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    val magnify = heightScale * (1f + (LiquidGlassTokens.TabPressScale - 1f) * pressProgress)
                    items.forEach { item ->
                        LiquidNavTabGlyph(
                            item = item,
                            tint = selectedColor,
                            labelSize = labelSize,
                            tabScale = magnify,
                            bold = true,
                            iconGeneration = iconGeneration,
                        )
                    }
                }
            }

            // Floating active indicator pill with 7-band chromatic dispersion & caustics,
            // drawn ON TOP only while pressed/dragging so resting icons stay razor-sharp.
            if (tabWidthPx > 0f && useLiquidShader && combinedBackdrop != null && pressProgress > 0.001f) {
                val pillWidthDp = with(density) { tabWidthPx.toDp() }
                Box(
                    modifier = Modifier
                        .padding(horizontal = innerPad)
                        .graphicsLayer {
                            val dir = if (layoutDirection == LayoutDirection.Rtl) -1f else 1f
                            translationX = dir * settledIndex * tabWidthPx
                        }
                        .drawBackdrop(
                            backdrop = combinedBackdrop,
                            shape = { pressShape },
                            effects = {
                                liquidLensEffect(
                                    refractionHeightPx = LiquidGlassTokens.PillRefractionHeight.toPx() * pressProgress,
                                    refractionAmountPx = LiquidGlassTokens.PillRefractionAmount.toPx() * pressProgress,
                                    depthEffect = true,
                                    chromaticAberration = LiquidGlassTokens.PillChromaticAberration,
                                )
                                appleGlassEdgeEffect(
                                    isDark = isDark,
                                    edgeAlpha = pressProgress * activeFactor,
                                    clarity = clarity,
                                    useAppleFace = false,
                                )
                            },
                            layerBlock = {
                                val scale = 1f + (LiquidGlassTokens.PillPressScale - 1f) * pressProgress
                                scaleX = scale
                                scaleY = scale
                            },
                            onDrawSurface = {
                                drawRect(indicatorPressedColor.copy(alpha = indicatorPressedColor.alpha * pressProgress))
                                val liftAlpha = (if (isDark) 0.012f else 0.008f) + 0.022f * pressProgress
                                drawRect(Color.White.copy(alpha = liftAlpha), blendMode = BlendMode.Plus)
                                val causticPath = Path().apply {
                                    addLiquidSquircle(
                                        width = size.width,
                                        height = size.height,
                                        radius = pressRadiusPx,
                                        smoothing = LiquidGlassTokens.CornerSmoothing,
                                    )
                                }
                                val offsetPx = (0.3f + 0.7f * pressProgress) * this.density
                                drawContext.canvas.save()
                                drawContext.canvas.translate(-offsetPx, -offsetPx * 0.5f)
                                drawPath(
                                    causticPath,
                                    color = Color(0xFF64C8FF).copy(alpha = (0.02f + 0.035f * pressProgress) * activeFactor),
                                    blendMode = BlendMode.Plus,
                                )
                                drawContext.canvas.translate(offsetPx * 1.9f, offsetPx * 0.25f)
                                drawPath(
                                    causticPath,
                                    color = Color(0xFFFFA0D8).copy(alpha = (0.016f + 0.03f * pressProgress) * activeFactor),
                                    blendMode = BlendMode.Plus,
                                )
                                drawContext.canvas.restore()
                            },
                            onDrawFront = null,
                        )
                        .height(indicatorHeight)
                        .width(pillWidthDp),
                )
            }
        }
    }
}

@Composable
private fun RowScope.LiquidNavTabContent(
    item: GlassNavigationItem,
    position: Int,
    selected: Boolean,
    selectedColor: Color,
    unselectedColor: Color,
    surfaceBackdrop: LayerBackdrop?,
    isDarkTheme: Boolean,
    autoContrastEnabled: Boolean,
    labelSize: androidx.compose.ui.unit.TextUnit,
    tabScale: Float,
    interactionEnabled: Boolean,
    onSelect: (Int) -> Unit,
    iconGeneration: Any?,
) {
    val useAutoContrast = !selected && autoContrastEnabled && surfaceBackdrop != null
    var tabCoords by remember { mutableStateOf<LayoutCoordinates?>(null) }
    val autoInkColor by rememberAutoContrastInkColor(
        surfaceBackdrop = surfaceBackdrop,
        isDarkTheme = isDarkTheme,
        enabled = useAutoContrast,
        elementCoordinates = tabCoords,
        darkInk = LiquidGlassTokens.primaryInk(isDark = false).copy(alpha = 0.86f),
        lightInk = LiquidGlassTokens.primaryInk(isDark = true).copy(alpha = 0.88f),
    )
    val tintState = animateColorAsState(
        targetValue = when {
            selected -> selectedColor
            useAutoContrast -> autoInkColor
            else -> unselectedColor
        },
        animationSpec = GlassMotion.navContent(),
        label = "liquidNavTint",
    )
    val tintProducer = remember { ColorProducer { tintState.value } }
    Box(
        modifier = Modifier
            .weight(1f)
            .fillMaxHeight()
            .onGloballyPositioned { tabCoords = it }
            .then(
                if (interactionEnabled) {
                    Modifier
                        .semantics(mergeDescendants = true) {
                            this.role = Role.Tab
                            this.selected = selected
                            (item.contentDescription ?: item.label)?.let {
                                this.contentDescription = it
                            }
                            onClick {
                                onSelect(position)
                                true
                            }
                        }
                        .onKeyEvent { event ->
                            val activationKey = event.key == Key.Enter ||
                                event.key == Key.NumPadEnter ||
                                event.key == Key.Spacebar
                            if (activationKey) {
                                if (event.type == KeyEventType.KeyUp) onSelect(position)
                                true
                            } else {
                                false
                            }
                        }
                        .focusable()
                } else {
                    Modifier.clearAndSetSemantics { }
                },
            ),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            modifier = Modifier.graphicsLayer {
                scaleX = tabScale
                scaleY = tabScale
            },
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(GlassNavigationBarDefaults.LabelSpacing, Alignment.CenterVertically),
        ) {
            BadgedBox(badge = { item.badge?.invoke() }) {
                key(iconGeneration) {
                    Icon(
                        painter = rememberVectorPainter(item.icon),
                        tint = tintProducer,
                        contentDescription = null,
                        modifier = Modifier.size(GlassNavigationBarDefaults.IconSize),
                    )
                }
            }
            if (item.label != null) {
                val baseLabelStyle = GlassTheme.textStyles.footnote2
                val labelTextStyle = remember(baseLabelStyle, labelSize, selected) {
                    baseLabelStyle.copy(
                        fontSize = labelSize,
                        fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                    )
                }
                Text(
                    text = item.label,
                    color = tintProducer,
                    style = labelTextStyle,
                    textAlign = TextAlign.Center,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
private fun RowScope.LiquidNavTabGlyph(
    item: GlassNavigationItem,
    tint: Color,
    labelSize: androidx.compose.ui.unit.TextUnit,
    tabScale: Float,
    bold: Boolean,
    iconGeneration: Any?,
) {
    Column(
        modifier = Modifier
            .weight(1f)
            .fillMaxHeight()
            .graphicsLayer {
                scaleX = tabScale
                scaleY = tabScale
            },
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(GlassNavigationBarDefaults.LabelSpacing, Alignment.CenterVertically),
    ) {
        key(iconGeneration) {
            Icon(
                painter = rememberVectorPainter(item.icon),
                tint = tint,
                contentDescription = null,
                modifier = Modifier.size(GlassNavigationBarDefaults.IconSize),
            )
        }
        if (item.label != null) {
            val baseLabelStyle = GlassTheme.textStyles.footnote2
            val labelTextStyle = remember(baseLabelStyle, labelSize, bold) {
                baseLabelStyle.copy(
                    fontSize = labelSize,
                    fontWeight = if (bold) FontWeight.SemiBold else FontWeight.Normal,
                )
            }
            Text(
                text = item.label,
                color = tint,
                style = labelTextStyle,
                textAlign = TextAlign.Center,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
internal expect fun glassNavigationBarBottomPadding(enabled: Boolean): Modifier
