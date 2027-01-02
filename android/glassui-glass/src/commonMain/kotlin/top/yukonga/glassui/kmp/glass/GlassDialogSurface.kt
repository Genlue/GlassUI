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
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.glass.internal.ScrimBackdrop
import top.yukonga.glassui.kmp.layout.DialogSurfaceScope
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.theme.GlassTheme

/** Default values for [glassDialogSurface]. */
object GlassDialogDefaults {

    /** Scrim color before visibility and back-gesture progress are applied (Windows `popovers.rs` light default). */
    val ScrimColor: Color = Color(0x2E000000)

    /** LiquidTab dialog material for the current theme (4 dp crisp blur). */
    @Composable
    fun material(): LiquidGlassEffect = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.Modal)

    /** Opaque fill used when there is no backdrop or runtime shader support. */
    @Composable
    @ReadOnlyComposable
    fun containerColor(): Color = GlassTheme.colorScheme.background
}

/**
 * A glass surface for OverlayDialog's `surface` slot.
 *
 * The backdrop is dimmed before blur and remains screen-aligned as the dialog scales.
 * Dialog content is not refracted.
 *
 * @param backdrop Page recording, including bars but excluding the dialog host and its scrim.
 *   Null uses [containerColor]. Unsupported runtime shaders also use this opaque fallback.
 * @param material The dialog's blur input and ordered color layers.
 * @param containerColor Opaque fallback fill.
 */
@Composable
fun glassDialogSurface(
    backdrop: Backdrop? = LocalGlassCompositedBackdrop.current ?: LocalGlassEffectContainer.current?.backdrop ?: LocalGlassSceneBackdrop.current,
    material: LiquidGlassEffect = GlassDialogDefaults.material(),
    containerColor: Color = GlassDialogDefaults.containerColor(),
): @Composable DialogSurfaceScope.() -> Modifier = {
    val effectiveBackdrop = if (backdrop != null && isRuntimeShaderSupported()) {
        remember(backdrop, scrimColor, scale) { ScrimBackdrop(backdrop, scrimColor, scale) }
    } else {
        null
    }
    val shape = remember(cornerRadius) { LiquidSquircleShape(cornerRadius) }
    Modifier.glassPanel(
        backdrop = effectiveBackdrop,
        shape = shape,
        glass = material,
        shadow = null,
        shading = false,
        fallback = if (effectiveBackdrop == null) Modifier.glassBackgroundFill(shape, containerColor) else null,
    )
}
