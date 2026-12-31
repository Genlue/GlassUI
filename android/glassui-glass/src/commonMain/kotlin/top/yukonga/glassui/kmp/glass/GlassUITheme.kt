// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.graphics.luminance
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalGlassClarity
import top.yukonga.glassui.kmp.material.LocalIsDarkTheme
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.theme.GlassTheme

/**
 * Installs the global Liquid Glass appearance for the whole app — the KMP equivalent of Windows'
 * `ThemeConfig` (`set_glass_clarity` / `reduce_transparency` / `appears_active`).
 *
 * There is exactly one global clarity knob (`0f..1f`), applied by every liquid glass surface:
 * - `0.0f`: 最通透 — low veil, crisp light blur (blur scaled to `0.55x`)
 * - `0.5f`: Regular default (canonical blur + veil)
 * - `1.0f`: 最浓色 — higher veil opacity, heavier frost (`2.15x` blur)
 *
 * Clarity drives the glass **blur radius** and veil alpha via
 * `LiquidGlassTokens.resolveClarityBlur` / `LiquidGlassTokens.resolveClarityTint`.
 *
 * Wrap the app root once (like `GlassTheme`); individual components read it through
 * [LocalGlassClarity] automatically.
 *
 * @param clarity Global clarity, clamped to `0f..1f`.
 * @param reduceTransparency Mirrors macOS/iOS "Reduce Transparency": glass falls back to solid.
 * @param appearsActive Mirrors SwiftUI `@Environment(\.appearsActive)` (window focus state).
 */
@Composable
fun GlassUITheme(
    clarity: Float = 0.5f,
    reduceTransparency: Boolean = false,
    appearsActive: Boolean = true,
    isDark: Boolean = GlassTheme.colorScheme.background.luminance() < 0.5f,
    content: @Composable () -> Unit,
) {
    CompositionLocalProvider(
        LocalGlassClarity provides clarity.coerceIn(0f, 1f),
        LocalReduceTransparency provides reduceTransparency,
        LocalAppearsActive provides appearsActive,
        LocalIsDarkTheme provides isDark,
        content = content,
    )
}

/** Reads the active dark-theme polarity without recomputing luminance at every glass node. */
/** Resolves whether the current [GlassUITheme] / [GlassTheme] subtree is in dark mode. */
@Composable
@ReadOnlyComposable
fun isGlassDarkTheme(): Boolean = LocalIsDarkTheme.current ?: (GlassTheme.colorScheme.background.luminance() < 0.5f)
