// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.glass.internal.ScrimBackdrop
import top.yukonga.glassui.kmp.layout.BottomSheetDefaults
import top.yukonga.glassui.kmp.layout.BottomSheetSurfaceScope
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.theme.GlassTheme

/** Default values for [GlassBottomSheet] and [glassBottomSheetSurface]. */
object GlassBottomSheetDefaults {
    val ScrimColor: Color = GlassDialogDefaults.ScrimColor

    /** Default panel content padding for [GlassBottomSheet]. */
    val InsideMargin: DpSize = DpSize(12.dp, 0.dp)

    /** Extension of the progressive header band below the title row. */
    val ProgressiveBlurOverhang: Dp = 24.dp

    /** Diameter of the glass pill behind a bottom-sheet header button. */
    val ButtonSize: Dp = 44.dp

    /** LiquidTab bottom-sheet material for the current theme (4 dp crisp blur). */
    @Composable
    fun material(): LiquidGlassEffect = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Modal)

    /** Opaque fallback when no scene or runtime shader support is available. */
    @Composable
    @ReadOnlyComposable
    fun containerColor(): Color = BottomSheetDefaults.backgroundColor()

    /** Fallback fill for bottom-sheet header buttons when backdrop material is unavailable. */
    @Composable
    @ReadOnlyComposable
    fun buttonFill(): Color = GlassTheme.colorScheme.surfaceContainerHigh

    /** Default material for bottom-sheet header buttons. */
    @Composable
    fun buttonMaterial(): LiquidGlassEffect = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Chrome)
}

/**
 * A glass surface for OverlayBottomSheet's `surface` slot, with rounded top corners.
 *
 * The backdrop is dimmed before blur and sampled in the sheet's translated screen coordinates.
 * Upward overscroll extends the same AppleGlass material (including its mandatory edge). Content is not refracted, and no
 * additional drop shadow is drawn.
 *
 * @param backdrop Page recording including bars, excluding the sheet host and its scrim.
 *   Null or unavailable runtime shaders use the opaque [containerColor] fallback.
 * @param material Shared dialog/sheet blur and ordered blend layers.
 * @param containerColor Opaque fallback fill.
 */
@Composable
fun glassBottomSheetSurface(
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    material: LiquidGlassEffect = GlassBottomSheetDefaults.material(),
    containerColor: Color = GlassBottomSheetDefaults.containerColor(),
): @Composable BottomSheetSurfaceScope.() -> Modifier = {
    glassBottomSheetPanelSurface(backdrop, material, containerColor).invoke(this)
}

@Composable
internal fun glassBottomSheetPanelSurface(
    backdrop: Backdrop?,
    material: LiquidGlassEffect = GlassBottomSheetDefaults.material(),
    containerColor: Color = GlassBottomSheetDefaults.containerColor(),
): @Composable BottomSheetSurfaceScope.() -> Modifier = {
    val effectiveBackdrop = if (backdrop != null && isRuntimeShaderSupported()) {
        remember(backdrop, scrimColor) { ScrimBackdrop(backdrop, scrimColor) }
    } else {
        null
    }
    val shape = remember(cornerRadius) {
        LiquidSquircleShape(topStart = cornerRadius, topEnd = cornerRadius, bottomEnd = 0.dp, bottomStart = 0.dp)
    }
    Modifier.glassPanel(
        backdrop = effectiveBackdrop,
        shape = shape,
        glass = material,
        shadow = null,
        shading = false,
        fallback = if (effectiveBackdrop == null) Modifier.glassBackgroundFill(shape, containerColor) else null,
    )
}

/**
 * Foreground slot of a bottom sheet.
 *
 * Deliberately **does not clip** the sheet subtree: the rounded/AppleGlass silhouette is painted
 * by [glassBottomSheetPanelSurface] on the background layer only. Clipping the whole foreground
 * used to truncate press-swell controls, lenses and shadows of sheet content sitting near the
 * sheet edges; content is now free to overflow while the panel background stays rounded.
 */
@Composable
internal fun glassBottomSheetForegroundSurface(): @Composable BottomSheetSurfaceScope.() -> Modifier = {
    Modifier
}
