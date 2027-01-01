// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package component

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import top.yukonga.glassui.kmp.glass.GlassTopBarBackButton
import top.yukonga.glassui.kmp.theme.GlassTheme.colorScheme

/**
 * Canonical back chrome for secondary-page top bars. Delegates to
 * [GlassTopBarBackButton] so every back button in the app shares the same round Liquid Glass
 * surface, glyph size and touch target. The top bar leading slot is reserved for this back
 * chrome — never for a light/dark theme switch (theme selection lives in the Settings page).
 */
@Composable
fun BackNavigationIcon(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    GlassTopBarBackButton(
        onClick = onClick,
        modifier = modifier,
        contentDescription = "返回",
        tint = colorScheme.onSurface,
    )
}
