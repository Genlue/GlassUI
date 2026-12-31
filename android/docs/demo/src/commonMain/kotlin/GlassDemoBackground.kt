// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import top.yukonga.glassui.kmp.blur.LayerBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.theme.GlassTheme

@Composable
internal fun GlassDemoBackground(
    backdrop: LayerBackdrop,
    modifier: Modifier = Modifier,
    content: @Composable BoxScope.() -> Unit = {},
) {
    Box(
        modifier = modifier
            .fillMaxSize()
            .layerBackdrop(backdrop)
            .background(GlassTheme.colorScheme.surface),
    ) {
        content()
    }
}
