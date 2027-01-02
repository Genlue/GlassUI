// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

@file:OptIn(InternalGraphicsResourceApi::class)

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.boundsInParent
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.BackdropEffectScope
import top.yukonga.glassui.kmp.blur.BackdropPipeline
import top.yukonga.glassui.kmp.blur.backdropTextureOrigin
import top.yukonga.glassui.kmp.blur.drawBackdrop
import top.yukonga.glassui.kmp.blur.liquidVibrancyBlur
import top.yukonga.glassui.kmp.blur.runtimeShaderEffect
import top.yukonga.glassui.kmp.glass.internal.appleGlassEdgeEffect
import top.yukonga.glassui.kmp.glass.internal.liquidLensEffect
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalGlassClarity
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.material.internal.InternalGraphicsResourceApi
import top.yukonga.glassui.kmp.material.internal.LiquidTabShaders
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.material.resolveForEnvironment
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * Mirrors SwiftUI 27's `GlassEffectTransition`.
 */
enum class GlassEffectTransition {
    Identity,
    MatchedGeometry,
    Materialize,
}

/**
 * Recorded geometry for one member inside a GPU `smin` fusion container.
 */
@Immutable
data class GlassFusionMember(
    val id: Any,
    val boundsInContainer: Rect,
    val cornerRadiusPx: Float,
    val unionId: Any? = null,
)

/**
 * Shared container context mirroring SwiftUI 27's `GlassEffectContainer(spacing:)`.
 */
@Immutable
data class GlassEffectContainerState(
    val backdrop: Backdrop?,
    val spacing: Dp,
    val fusionRegistry: GlassFusionRegistry? = null,
)

/**
 * Tracks sibling glass member bounds in root coordinates so [GlassFusionContainer] can blend
 * them smoothly via [LiquidTabShaders.META_FUSION_SHADER] (polynomial `smin`).
 */
class GlassFusionRegistry {
    internal var containerCoords: LayoutCoordinates? = null
    internal val memberCoords = mutableMapOf<Any, Pair<LayoutCoordinates, Pair<Float, Any?>>>()
    internal val members = mutableStateMapOf<Any, GlassFusionMember>()

    fun updateContainerOrigin(coordinates: LayoutCoordinates) {
        containerCoords = coordinates
        recomputeAll()
    }

    fun updateMember(
        id: Any,
        coordinates: LayoutCoordinates,
        cornerRadiusPx: Float,
        unionId: Any? = null,
    ) {
        memberCoords[id] = coordinates to (cornerRadiusPx to unionId)
        val cCoords = containerCoords
        if (cCoords != null && cCoords.isAttached && coordinates.isAttached) {
            val rect = cCoords.localBoundingBoxOf(coordinates, clipBounds = false)
            members[id] = GlassFusionMember(id, rect, cornerRadiusPx, unionId)
        } else {
            val pos = coordinates.positionInRoot()
            members[id] = GlassFusionMember(
                id,
                Rect(pos.x, pos.y, pos.x + coordinates.size.width, pos.y + coordinates.size.height),
                cornerRadiusPx,
                unionId,
            )
        }
    }

    private fun recomputeAll() {
        val cCoords = containerCoords ?: return
        if (!cCoords.isAttached) return
        memberCoords.forEach { (id, pair) ->
            val (coords, meta) = pair
            if (coords.isAttached) {
                val rect = cCoords.localBoundingBoxOf(coords, clipBounds = false)
                members[id] = GlassFusionMember(id, rect, meta.first, meta.second)
            }
        }
    }

    fun removeMember(id: Any) {
        memberCoords.remove(id)
        members.remove(id)
    }
}

/** Current enclosing [GlassEffectContainer]'s backdrop and spacing, if any. */
val LocalGlassEffectContainer = compositionLocalOf<GlassEffectContainerState?> { null }

/**
 * Coordinates sibling floating liquid glass surfaces so they share a single [backdrop] sampling
 * context and consistent spacing metrics — directly mirroring SwiftUI 27's `GlassEffectContainer`.
 */
@Composable
fun GlassEffectContainer(
    modifier: Modifier = Modifier,
    spacing: Dp = 12.dp,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    content: @Composable BoxScope.() -> Unit,
) {
    val state = remember(backdrop, spacing) { GlassEffectContainerState(backdrop, spacing) }
    CompositionLocalProvider(LocalGlassEffectContainer provides state) {
        Box(modifier = modifier, content = content)
    }
}

/**
 * SwiftUI 27 `GlassEffectContainer(spacing:)` with **real-time GPU polynomial `smin` metaball
 * fusion** rendered via [LiquidTabShaders.META_FUSION_SHADER].
 *
 * Child views marked with [Modifier.glassFusionMember] or [Modifier.glassEffectID] automatically
 * register their geometry and smoothly melt together with LiquidTab's crisp vibrancy blur,
 * magnifying rim refraction, 24% translucent veil, and pure `0°` vertical dual-peak highlights.
 *
 * Supports up to 8 simultaneously fused capsules/rounded-rects per container.
 */
@Composable
fun GlassFusionContainer(
    modifier: Modifier = Modifier,
    spacing: Dp = 20.dp,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    glass: LiquidGlass = LiquidGlass.Regular,
    content: @Composable BoxScope.() -> Unit,
) {
    val registry = remember { GlassFusionRegistry() }
    val density = LocalDensity.current
    val isDark = isGlassDarkTheme()
    val clarity = LocalGlassClarity.current
    val reduceTransparency = LocalReduceTransparency.current
    val appearsActive = LocalAppearsActive.current
    val resolved = remember(glass, isDark, clarity, appearsActive, reduceTransparency) {
        glass.resolveForEnvironment(isDark, clarity, appearsActive, reduceTransparency)
    }
    // Bare ad-hoc glass keeps the canonical AppleGlass-17 default face (tint.a == 0).
    val resolvedTint = if (glass.role != null || glass.tintColor != Color.Unspecified) {
        resolved.tintColor
    } else {
        Color.Transparent
    }
    val resolvedBlurPx = with(density) { resolved.blurRadius.toPx() }
    val smoothKPx = with(density) { spacing.coerceAtLeast(1.dp).toPx() }
    val highlightStrength = resolved.highlightFactor

    val containerState = remember(backdrop, spacing, registry) {
        GlassEffectContainerState(backdrop, spacing, registry)
    }
    var containerSize by remember { mutableStateOf(IntSize.Zero) }

    CompositionLocalProvider(LocalGlassEffectContainer provides containerState) {
        Box(
            modifier = modifier.onGloballyPositioned { coords ->
                containerSize = coords.size
                registry.updateContainerOrigin(coords)
            },
        ) {
            val activeMembers = registry.members.values.toList()
            if (backdrop != null && isRuntimeShaderSupported() && !resolved.isSolidFallback && activeMembers.isNotEmpty()) {
                val count = activeMembers.size.coerceAtMost(8)
                Box(
                    modifier = Modifier
                        .matchParentSize()
                        .drawBackdrop(
                            backdrop = backdrop,
                            shape = { RectangleShape },
                            effects = {
                                liquidVibrancyBlur(
                                    radiusPx = resolvedBlurPx,
                                    saturation = resolved.saturation,
                                )
                                val w = containerSize.width.toFloat().coerceAtLeast(1f)
                                val h = containerSize.height.toFloat().coerceAtLeast(1f)
                                val sf = downscaleFactor.coerceAtLeast(1f)
                                val rects = Array(8) { i ->
                                    activeMembers.getOrNull(i)?.boundsInContainer ?: Rect(-1000f, -1000f, -999f, -999f)
                                }
                                val radii = FloatArray(8) { i ->
                                    activeMembers.getOrNull(i)?.cornerRadiusPx ?: 0f
                                }
                                val unionIndexById = LinkedHashMap<Any, Float>()
                                var nextUnionIndex = 0f
                                val unionIds = FloatArray(8) { i ->
                                    val raw = activeMembers.getOrNull(i)?.unionId
                                    if (raw == null) {
                                        -1f
                                    } else {
                                        unionIndexById.getOrPut(raw) {
                                            val id = nextUnionIndex
                                            nextUnionIndex += 1f
                                            id
                                        }
                                    }
                                }
                                val origin = backdropTextureOrigin
                                runtimeShaderEffect(
                                    key = LiquidTabShaders.META_FUSION_SHADER_KEY,
                                    shaderString = LiquidTabShaders.META_FUSION_SHADER,
                                    uniformShaderName = "content",
                                ) {
                                    setFloatUniform("containerSize", w / sf, h / sf)
                                    setFloatUniform("offset", -origin.x, -origin.y)
                                    setFloatUniform("smoothK", smoothKPx / sf)
                                    setFloatUniform("count", count.toFloat())
                                    setFloatUniform("density", (density.density / sf).coerceAtLeast(0.25f))
                                    setFloatUniform("clarity", clarity.coerceIn(0f, 1f))
                                    setFloatUniform("rect0", rects[0].left / sf, rects[0].top / sf, rects[0].width / sf, rects[0].height / sf)
                                    setFloatUniform("rect1", rects[1].left / sf, rects[1].top / sf, rects[1].width / sf, rects[1].height / sf)
                                    setFloatUniform("rect2", rects[2].left / sf, rects[2].top / sf, rects[2].width / sf, rects[2].height / sf)
                                    setFloatUniform("rect3", rects[3].left / sf, rects[3].top / sf, rects[3].width / sf, rects[3].height / sf)
                                    setFloatUniform("rect4", rects[4].left / sf, rects[4].top / sf, rects[4].width / sf, rects[4].height / sf)
                                    setFloatUniform("rect5", rects[5].left / sf, rects[5].top / sf, rects[5].width / sf, rects[5].height / sf)
                                    setFloatUniform("rect6", rects[6].left / sf, rects[6].top / sf, rects[6].width / sf, rects[6].height / sf)
                                    setFloatUniform("rect7", rects[7].left / sf, rects[7].top / sf, rects[7].width / sf, rects[7].height / sf)
                                    setFloatUniform("radii03", radii[0] / sf, radii[1] / sf, radii[2] / sf, radii[3] / sf)
                                    setFloatUniform("radii47", radii[4] / sf, radii[5] / sf, radii[6] / sf, radii[7] / sf)
                                    setFloatUniform("unions03", unionIds[0], unionIds[1], unionIds[2], unionIds[3])
                                    setFloatUniform("unions47", unionIds[4], unionIds[5], unionIds[6], unionIds[7])
                                    setFloatUniform("tintColor", resolvedTint.red, resolvedTint.green, resolvedTint.blue, resolvedTint.alpha)
                                    setFloatUniform("refractionHeight", resolved.refractionHeight.toPx() / sf)
                                    setFloatUniform("refractionAmount", resolved.refractionAmount.toPx() / sf)
                                    setFloatUniform("highlightStrength", highlightStrength)
                                    setFloatUniform("isDarkMode", if (isDark) 1f else 0f)
                                }
                            },
                            enabled = true,
                        ),
                )
            }
            content()
        }
    }
}

/**
 * Registers a child composable's silhouette with an enclosing [GlassFusionContainer] so it fuses
 * organically with nearby siblings using polynomial `smin` metaball blending.
 */
fun Modifier.glassFusionMember(
    id: Any,
    cornerRadius: Dp = 999.dp,
    unionId: Any? = null,
): Modifier = composed {
    val registry = LocalGlassEffectContainer.current?.fusionRegistry ?: return@composed this
    val density = LocalDensity.current
    DisposableEffect(registry, id) {
        onDispose { registry.removeMember(id) }
    }
    this.onGloballyPositioned { coords ->
        val maxR = minOf(coords.size.width, coords.size.height) * 0.5f
        val rPx = with(density) { cornerRadius.toPx() }.coerceAtMost(maxR)
        registry.updateMember(id, coords, rPx, unionId)
    }
}

/** Mirrors SwiftUI 27's `.glassEffectID(_:in:)`. */
fun Modifier.glassEffectID(
    id: Any?,
    namespace: Any = "default",
    cornerRadius: Dp = 999.dp,
): Modifier = if (id == null) this else glassFusionMember(id = namespace to id, cornerRadius = cornerRadius)

/** Mirrors SwiftUI 27's `.glassEffectUnion(id:namespace:)`. */
fun Modifier.glassEffectUnion(
    id: Any?,
    namespace: Any = "default",
    cornerRadius: Dp = 999.dp,
): Modifier = if (id == null) this else glassFusionMember(id = namespace to id, cornerRadius = cornerRadius, unionId = id)

/** Mirrors SwiftUI 27's `.glassEffectTransition(_:)`. */
fun Modifier.glassEffectTransition(
    transition: GlassEffectTransition,
    visible: Boolean = true,
): Modifier = composed {
    val targetAlpha = if (visible || transition == GlassEffectTransition.Identity) 1f else 0f
    val targetScale = when {
        visible || transition == GlassEffectTransition.Identity -> 1f
        transition == GlassEffectTransition.MatchedGeometry -> 0.88f
        else -> 0.94f
    }
    val spec = if (transition == GlassEffectTransition.MatchedGeometry) {
        GlassMotion.glassMorph<Float>()
    } else {
        GlassMotion.smooth<Float>(0.22f)
    }
    val alpha by animateFloatAsState(targetAlpha, spec, label = "glassTransitionAlpha")
    val scale by animateFloatAsState(targetScale, spec, label = "glassTransitionScale")
    this.graphicsLayer {
        this.alpha = alpha
        scaleX = scale
        scaleY = scale
    }
}

/**
 * Applies LiquidTab's clear liquid glass material directly to any composable, mirroring SwiftUI 27's
 * `.glassEffect(_:in:isEnabled:)` modifier.
 *
 * Uses the enclosing [GlassEffectContainer]'s backdrop if [backdrop] is not explicitly supplied.
 * Responds to [LocalAppearsActive], [LocalGlassClarity] (iOS 27 appearance slider), and
 * [LocalReduceTransparency] (accessibility solid fallback).
 */
fun Modifier.glassEffect(
    glass: LiquidGlass = LiquidGlass.Regular,
    shape: Shape = CircleShape,
    backdrop: Backdrop? = null,
    isEnabled: Boolean = true,
    showShadow: Boolean = true,
    interactionSource: MutableInteractionSource? = null,
    applyPressScale: Boolean = interactionSource != null,
): Modifier = composed {
    if (!isEnabled || glass.isIdentity) return@composed this

    val resolvedBackdrop = backdrop ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current
    val isDark = isGlassDarkTheme()
    val appearsActive = LocalAppearsActive.current
    val clarity = LocalGlassClarity.current
    val reduceTransparency = LocalReduceTransparency.current
    val resolved = remember(glass, isDark, clarity, appearsActive, reduceTransparency) {
        glass.resolveForEnvironment(isDark, clarity, appearsActive, reduceTransparency)
    }
    val activeTint = resolved.tintColor
    // Bare ad-hoc glass keeps the canonical AppleGlass-17 default face (tint.a == 0).
    val faceTint = if (glass.role != null || glass.tintColor != Color.Unspecified) activeTint else Color.Transparent
    val effectiveBlurDp = resolved.blurRadius
    val highlightAlpha = resolved.highlightFactor

    val hasPressTracking = glass.interactive && interactionSource != null
    val fallbackPressSource = remember { MutableInteractionSource() }
    val pressSource = interactionSource ?: fallbackPressSource
    val pressProgressState = rememberGlassPressProgress(
        interactionSource = pressSource,
        enabled = hasPressTracking,
    )
    val lensTracksPress = hasPressTracking && glass.interactive && resolved.chromaticAberration > 0f
    val lensScale = if (lensTracksPress) pressProgressState.value else 1f
    val scalesOnPress = hasPressTracking && applyPressScale

    val shadowMod = if (showShadow && !reduceTransparency) {
        Modifier.dropShadow(
            shape = shape,
            shadow = Shadow(
                radius = LiquidGlassTokens.ShadowBlurRadius,
                color = Color.Black,
                alpha = LiquidGlassTokens.shadowAlpha(isDark) * highlightAlpha,
            ),
        )
    } else {
        Modifier
    }

    val surfaceMod = if (resolved.isSolidFallback) {
        val solidColor = if (resolved.tintColor != Color.Unspecified) {
            resolved.tintColor.copy(alpha = 1f)
        } else if (isDark) {
            Color(0xFF2C2C2E)
        } else {
            Color(0xFFE5E5EA)
        }
        Modifier
            .glassBackgroundFill(shape, solidColor)
            .then(
                if (scalesOnPress) {
                    Modifier.graphicsLayer {
                        val s = 1f + GlassMotion.PRESS_SCALE_DEPTH * pressProgressState.value
                        scaleX = s
                        scaleY = s
                    }
                } else {
                    Modifier
                },
            )
    } else if (resolvedBackdrop != null && isRuntimeShaderSupported()) {
        val pipeline = GlassEffectPipeline(
            shape = shape,
            effectiveBlurDp = effectiveBlurDp,
            saturation = resolved.saturation,
            refractionHeight = resolved.refractionHeight,
            refractionAmount = resolved.refractionAmount,
            depthEffect = resolved.depthEffect,
            chromaticAberration = resolved.chromaticAberration,
            strokeEnabled = resolved.strokeEnabled,
            isDark = isDark,
            highlightAlpha = highlightAlpha,
            clarity = clarity,
            faceTint = faceTint,
            lensScale = lensScale,
        )
        Modifier
            .then(
                if (scalesOnPress) {
                    Modifier.graphicsLayer {
                        val s = 1f + GlassMotion.PRESS_SCALE_DEPTH * pressProgressState.value
                        scaleX = s
                        scaleY = s
                    }
                } else {
                    Modifier
                },
            )
            .drawBackdrop(
                backdrop = resolvedBackdrop,
                pipeline = pipeline,
            )
            .then(
                if (hasPressTracking) {
                    Modifier.drawWithCache {
                        val outline = shape.createOutline(size, layoutDirection, this)
                        onDrawWithContent {
                            drawContent()
                            val p = pressProgressState.value
                            if (p > 0.001f) {
                                drawOutline(outline, Color.White.copy(alpha = 0.06f * p))
                            }
                        }
                    }
                } else {
                    Modifier
                },
            )
    } else {
        val fallbackFill = if (activeTint != Color.Unspecified) {
            activeTint
        } else if (isDark) {
            Color(0xFF262629).copy(alpha = 0.90f)
        } else {
            Color(0xFFFFFFFF).copy(alpha = 0.88f)
        }
        Modifier
            .glassBackgroundFill(shape, fallbackFill)
            .then(
                if (resolved.strokeEnabled) {
                    Modifier.glassFallbackEdge(shape, isDark, resolved.highlightFactor)
                } else {
                    Modifier
                },
            )
            .then(
                if (scalesOnPress) {
                    Modifier.graphicsLayer {
                        val s = 1f + GlassMotion.PRESS_SCALE_DEPTH * pressProgressState.value
                        scaleX = s
                        scaleY = s
                    }
                } else {
                    Modifier
                },
            )
    }

    this
        .then(shadowMod)
        .then(surfaceMod)
}

/** Value-equal [BackdropPipeline] for [Modifier.glassEffect] so cached RenderEffects survive recomposition. */
@Immutable
private data class GlassEffectPipeline(
    override val shape: Shape,
    private val effectiveBlurDp: Dp,
    private val saturation: Float,
    private val refractionHeight: Dp,
    private val refractionAmount: Dp,
    private val depthEffect: Boolean,
    private val chromaticAberration: Float,
    private val strokeEnabled: Boolean,
    private val isDark: Boolean,
    private val highlightAlpha: Float,
    private val clarity: Float,
    private val faceTint: Color,
    private val lensScale: Float,
) : BackdropPipeline {
    override fun configureEffects(scope: BackdropEffectScope) {
        with(scope) {
            val blurPx = effectiveBlurDp.toPx()
            if (effectiveBlurDp.value > 0f || saturation != 1f) {
                liquidVibrancyBlur(
                    radiusPx = blurPx,
                    saturation = saturation,
                )
            }
            val rH = refractionHeight.toPx() * lensScale
            val rA = refractionAmount.toPx() * lensScale
            if (rH > 0f && rA > 0f) {
                liquidLensEffect(
                    refractionHeightPx = rH,
                    refractionAmountPx = rA,
                    depthEffect = depthEffect,
                    chromaticAberration = chromaticAberration,
                    blurRadiusPx = blurPx,
                )
            }
            if (strokeEnabled) {
                appleGlassEdgeEffect(
                    isDark = isDark,
                    edgeAlpha = highlightAlpha,
                    clarity = clarity,
                    tintColor = faceTint,
                )
            }
        }
    }

    override fun requiresOffscreenCompositing(size: androidx.compose.ui.geometry.Size, density: androidx.compose.ui.unit.Density): Boolean = false

    override fun hasSameBackdropEffects(other: BackdropPipeline): Boolean = other == this
}
