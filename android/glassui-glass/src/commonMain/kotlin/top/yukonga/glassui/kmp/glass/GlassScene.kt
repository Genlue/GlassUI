// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.Modifier
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.LayerBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop

/**
 * Unified scene-sampling source for one screen: page content records into this backdrop and every
 * AppleGlass surface inside [GlassScene] samples it automatically. Mirrors Windows' scene backbuffer.
 */
val LocalGlassSceneBackdrop = compositionLocalOf<Backdrop?> { null }

/**
 * Wraps a screen into one shared backdrop recording **without self-sampling chrome**.
 *
 * [pageContent] is recorded into [backdrop]. [overlayContent] (blur bars, floating toolbars, sheets,
 * popups) sits above the recorded layer and therefore never enters its own sampling source.
 * Glass surfaces inside can omit explicit `backdrop` arguments when placed inside a
 * [GlassEffectContainer] or reading [LocalGlassSceneBackdrop].
 */
@Composable
fun GlassScene(
    modifier: Modifier = Modifier,
    backdrop: LayerBackdrop = rememberLayerBackdrop(),
    pageContent: @Composable BoxScope.() -> Unit,
    overlayContent: @Composable BoxScope.() -> Unit = {},
) {
    Box(modifier = modifier) {
        CompositionLocalProvider(
            LocalGlassSceneBackdrop provides null,
            LocalGlassEffectContainer provides null,
        ) {
            Box(
                modifier = Modifier.matchParentSize().layerBackdrop(backdrop),
                content = pageContent,
            )
        }
        CompositionLocalProvider(LocalGlassSceneBackdrop provides backdrop) {
            overlayContent()
        }
    }
}
