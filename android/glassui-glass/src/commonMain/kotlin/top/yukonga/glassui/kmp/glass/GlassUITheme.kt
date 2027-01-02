// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import top.yukonga.glassui.kmp.material.AccentPolicy
import top.yukonga.glassui.kmp.material.ColorEnvironment
import top.yukonga.glassui.kmp.material.ContrastPreference
import top.yukonga.glassui.kmp.material.DefaultGlassClarity
import top.yukonga.glassui.kmp.material.LocalAppearsActive
import top.yukonga.glassui.kmp.material.LocalColorEnvironment
import top.yukonga.glassui.kmp.material.LocalGlassClarity
import top.yukonga.glassui.kmp.material.LocalIsDarkTheme
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.material.TransparencyPreference
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.darkColorScheme
import top.yukonga.glassui.kmp.theme.lightColorScheme

/**
 * Installs the global Liquid Glass appearance for the whole app — the KMP equivalent of Windows'
 * `ThemeConfig` (`set_glass_clarity` / `reduce_transparency` / `appears_active`).
 *
 * Automatically synchronizes the enclosing [GlassTheme] color scheme polarity when [isDark]
 * differs from the parent `GlassTheme` (preserving the active `primary` accent color, or applying
 * [accent] when supplied), so wrapping either a root OR a local preview island in
 * `GlassUITheme(isDark = ...)` flips every component cleanly without requiring a second
 * `GlassTheme(...)` wrapper.
 *
 * The composition structure is intentionally independent of [isDark] (the nested [GlassTheme]
 * wrapper is always present), so toggling dark mode never disposes child `remember` /
 * `ScrollState` / `TextFieldState` state.
 *
 * **Android system bars:** this composable only drives in-app Liquid Glass polarity. Status bar /
 * navigation bar icon tint (`SystemBarStyle`) is owned by the host Activity and is not changed
 * automatically. Mirror the same dark/light decision with `androidx.activity.enableEdgeToEdge`:
 * ```kotlin
 * enableEdgeToEdge(
 *     statusBarStyle = if (isDark) {
 *         SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)
 *     } else {
 *         SystemBarStyle.light(
 *             android.graphics.Color.TRANSPARENT,
 *             android.graphics.Color.TRANSPARENT,
 *         )
 *     },
 *     navigationBarStyle = /* same style */,
 * )
 * ```
 * See `example/android/src/main/kotlin/com/glassui/gallery/MainActivity.kt` for a complete
 * `systemBarStyle(colorMode)` implementation kept in sync with theme changes.
 *
 * @param clarity Global clarity, clamped to `0f..1f`.
 * @param reduceTransparency Mirrors macOS/iOS "Reduce Transparency": glass falls back to solid.
 * @param appearsActive Mirrors SwiftUI `@Environment(\.appearsActive)` (window focus state).
 * @param accent Optional app-wide accent color; when non-null it becomes the `primary` color of
 *   the resolved [GlassTheme] color scheme so the whole app switches accent without a manual
 *   nested `GlassTheme(colors = ...)`.
 * @param contrastPreference Accessibility contrast preference (`Standard` or `Increased`), propagated via [LocalColorEnvironment].
 * @param isDark Target dark/light polarity. Defaults to the enclosing [GlassTheme] polarity.
 */
@Composable
fun GlassUITheme(
    clarity: Float? = null,
    reduceTransparency: Boolean? = null,
    appearsActive: Boolean? = null,
    accent: Color? = null,
    accentPolicy: AccentPolicy? = null,
    isDark: Boolean = GlassTheme.colorScheme.background.luminance() < 0.5f,
    contrastPreference: ContrastPreference? = null,
    content: @Composable () -> Unit,
) {
    val parentColors = GlassTheme.colorScheme
    val parentIsDark = parentColors.background.luminance() < 0.5f
    val parentColorEnv = LocalColorEnvironment.current
    val resolvedClarity = (clarity ?: LocalGlassClarity.current).coerceIn(0f, 1f)
    val resolvedAppearsActive = appearsActive ?: parentColorEnv.windowActive
    val resolvedContrast = contrastPreference ?: parentColorEnv.contrast
    val resolvedColors = if (accent == null && isDark == parentIsDark) {
        parentColors
    } else {
        remember(isDark, accent, parentIsDark, parentColors.primary) {
            val primary = accent ?: parentColors.primary
            if (isDark == parentIsDark) {
                parentColors.copy(primary = primary)
            } else {
                val synced = if (isDark) darkColorScheme() else lightColorScheme()
                synced.copy(primary = primary)
            }
        }
    }
    val resolvedTransparency = when (reduceTransparency) {
        true -> TransparencyPreference.Reduced
        false -> TransparencyPreference.Normal
        null -> parentColorEnv.transparency
    }
    val resolvedReduceTransparency = resolvedTransparency == TransparencyPreference.Reduced
    val colorEnvironment = remember(
        parentColorEnv,
        isDark,
        resolvedContrast,
        resolvedTransparency,
        resolvedAppearsActive,
        accent,
        accentPolicy,
        resolvedColors.primary,
    ) {
        val nextPolicy = when {
            accentPolicy != null -> accentPolicy
            accent != null -> AccentPolicy.AppDefined(resolvedColors.primary)
            else -> parentColorEnv.accentPolicy
        }
        parentColorEnv.copy(
            isDark = isDark,
            contrast = resolvedContrast,
            transparency = resolvedTransparency,
            accentPolicy = nextPolicy,
            windowActive = resolvedAppearsActive,
        )
    }
    // Always keep the same structure (GlassTheme -> CompositionLocalProvider -> content) so
    // flipping isDark updates the theme in place instead of recreating the child subtree.
    GlassTheme(
        colors = resolvedColors,
        content = {
            CompositionLocalProvider(
                LocalGlassClarity provides resolvedClarity,
                LocalReduceTransparency provides resolvedReduceTransparency,
                LocalAppearsActive provides resolvedAppearsActive,
                LocalIsDarkTheme provides isDark,
                LocalColorEnvironment provides colorEnvironment,
                content = content,
            )
        },
    )
}

/** Resolves whether the current [GlassUITheme] / [GlassTheme] subtree is in dark mode. */
@Composable
@ReadOnlyComposable
fun isGlassDarkTheme(): Boolean = LocalIsDarkTheme.current ?: (GlassTheme.colorScheme.background.luminance() < 0.5f)

/**
 * Concise SwiftUI 27-style root entry point for new GlassUI Compose/KMP apps.
 *
 * Combines [GlassUITheme] (appearance, clarity, contrast, accessibility & [LocalColorEnvironment]),
 * [ProvideGlassSwitch], and a root [GlassScene] (overlay hoisting, Back stack & toast host)
 * in one call so app code stays minimal with zero manual backdrop or theme boilerplate.
 */
@Composable
fun GlassApp(
    modifier: Modifier = Modifier,
    isDark: Boolean = GlassTheme.colorScheme.background.luminance() < 0.5f,
    accent: Color? = null,
    clarity: Float = DefaultGlassClarity,
    reduceTransparency: Boolean = false,
    appearsActive: Boolean = true,
    contrastPreference: ContrastPreference = ContrastPreference.Standard,
    toastState: GlassToastState? = rememberGlassToastState(),
    overlayContent: @Composable BoxScope.() -> Unit = {},
    content: @Composable BoxScope.() -> Unit,
) {
    GlassUITheme(
        clarity = clarity,
        reduceTransparency = reduceTransparency,
        appearsActive = appearsActive,
        accent = accent,
        isDark = isDark,
        contrastPreference = contrastPreference,
    ) {
        ProvideGlassSwitch {
            GlassScene(
                modifier = modifier.fillMaxSize(),
                toastState = toastState,
                pageContent = content,
                overlayContent = overlayContent,
            )
        }
    }
}
