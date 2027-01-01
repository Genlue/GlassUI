// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

// GENERATED FILE — DO NOT EDIT.
// Source: windows/glass-core/src/tokens.rs
// Regenerate: python tools/sync_glass_tokens.py
// Verify: python tools/sync_glass_tokens.py --check

package top.yukonga.glassui.kmp.material.internal

/** Constants mirrored 1:1 from Windows glass-core/src/tokens.rs. */
internal object GlassTokensGenerated {
    const val AUTO_CONTRAST_DARK_HIGH: Float = 0.26f
    const val AUTO_CONTRAST_DARK_LOW: Float = 0.22f
    const val AUTO_CONTRAST_LIGHT_HIGH: Float = 0.19f
    const val AUTO_CONTRAST_LIGHT_LOW: Float = 0.16f
    const val BAR_HEIGHT_DP: Float = 56f
    const val BAR_INNER_PADDING_DP: Float = 4f
    const val CLEAR_BLUR_RADIUS_DP: Float = 2f
    const val CORNER_SMOOTHING: Float = -1f
    const val DARK_HIGHLIGHT_STRENGTH: Float = 0.58f
    const val DARK_PILL_HIGHLIGHT_STRENGTH: Float = 0.52f
    const val DARK_SHADOW_ALPHA: Float = 0.065f
    const val DEFAULT_BLUR_RADIUS_DP: Float = 4f
    const val DEFAULT_SATURATION: Float = 1.5f
    const val INACTIVE_SPECULAR_FACTOR: Float = 0.45f
    const val INACTIVE_TINT_FACTOR: Float = 0.85f
    const val INSPECTOR_WIDTH_DP: Float = 264f
    const val LIGHT_SHADOW_ALPHA: Float = 0.055f
    const val MAX_BAR_WIDTH_DP: Float = 380f
    const val MAX_TAB_WIDTH_DP: Float = 92f
    const val MIN_TAB_WIDTH_DP: Float = 64f
    const val OUTER_REFRACTION_AMOUNT_DP: Float = 10f
    const val OUTER_REFRACTION_HEIGHT_DP: Float = 12f
    const val OVERLAY_BLUR_RADIUS_DP: Float = 8f
    const val PANEL_STROKE_ROTATION_DEG: Float = 0f
    const val PILL_CHROMATIC_ABERRATION: Float = 0.5f
    const val PILL_PRESS_SCALE: Float = 1.392857f
    const val PILL_REFRACTION_AMOUNT_DP: Float = 14f
    const val PILL_REFRACTION_HEIGHT_DP: Float = 10f
    const val PILL_STROKE_ROTATION_DEG: Float = 0f
    const val RESTING_INDICATOR_ALPHA: Float = 0.1f
    const val SHADOW_BLUR_RADIUS_DP: Float = 7.5f
    const val SIDEBAR_LIGHT_VEIL_ALPHA: Float = 0.85f
    const val SIDEBAR_LOCKED_FROST_DP: Float = 18f
    const val SIDEBAR_LOCKED_VEIL_ALPHA: Float = 0.85f
    const val SIDEBAR_WIDTH_DP: Float = 232f
    const val STROKE_BASE_ALPHA: Float = 0.12f
    const val STROKE_WIDTH_DP: Float = 1f
    const val TAB_PRESS_SCALE: Float = 1.2f
    const val TAB_WIDTH_DP: Float = 76f
    const val DARK_TINT_R: Float = 0.129412f
    const val DARK_TINT_G: Float = 0.121569f
    const val DARK_TINT_B: Float = 0.14902f
    const val DARK_TINT_A: Float = 0.24f
    const val LIGHT_TINT_R: Float = 1f
    const val LIGHT_TINT_G: Float = 1f
    const val LIGHT_TINT_B: Float = 1f
    const val LIGHT_TINT_A: Float = 0.24f
}

/** Endpoint table for one semantic surface role (0f ultra-clear .. 1f tinted). */
data class GlassRoleRangeToken(
    val blurMinDp: Float,
    val blurMaxDp: Float,
    val tintMinLight: Float,
    val tintMaxLight: Float,
    val tintMinDark: Float,
    val tintMaxDark: Float,
    val refrClearDp: Float,
    val refrTintedDp: Float,
    val satClear: Float,
    val satTinted: Float,
    val cornerRadiusDp: Float,
    val tintRgbLight: Long,
    val tintRgbDark: Long,
)

internal object GlassRoleRangesGenerated {
    val DesktopWidget: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 0f,
        blurMaxDp = 14f,
        tintMinLight = 0.04f,
        tintMaxLight = 0.66f,
        tintMinDark = 0.06f,
        tintMaxDark = 0.68f,
        refrClearDp = 14f,
        refrTintedDp = 6f,
        satClear = 1.12f,
        satTinted = 1.45f,
        cornerRadiusDp = 18f,
        tintRgbLight = 0x2C2C2EL,
        tintRgbDark = 0x000000L,
    )
    val Chrome: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 0f,
        blurMaxDp = 5f,
        tintMinLight = 0.8f,
        tintMaxLight = 0.8f,
        tintMinDark = 0.44f,
        tintMaxDark = 0.62f,
        refrClearDp = 12f,
        refrTintedDp = 6f,
        satClear = 1.2f,
        satTinted = 1.5f,
        cornerRadiusDp = 26f,
        tintRgbLight = 0xF2F2F7L,
        tintRgbDark = 0x262629L,
    )
    val Sidebar: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 10f,
        blurMaxDp = 18f,
        tintMinLight = 0.75f,
        tintMaxLight = 0.85f,
        tintMinDark = 0.56f,
        tintMaxDark = 0.74f,
        refrClearDp = 6f,
        refrTintedDp = 0f,
        satClear = 1.15f,
        satTinted = 1.15f,
        cornerRadiusDp = 0f,
        tintRgbLight = 0xF2F2F7L,
        tintRgbDark = 0x222225L,
    )
    val ContextMenu: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 7.5f,
        blurMaxDp = 18f,
        tintMinLight = 0.74f,
        tintMaxLight = 0.9f,
        tintMinDark = 0.54f,
        tintMaxDark = 0.76f,
        refrClearDp = 10f,
        refrTintedDp = 4f,
        satClear = 1.35f,
        satTinted = 1.55f,
        cornerRadiusDp = 21.8f,
        tintRgbLight = 0xF2F2F7L,
        tintRgbDark = 0x262629L,
    )
    val Popover: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 5f,
        blurMaxDp = 18f,
        tintMinLight = 0.74f,
        tintMaxLight = 0.9f,
        tintMinDark = 0.54f,
        tintMaxDark = 0.76f,
        refrClearDp = 10f,
        refrTintedDp = 4f,
        satClear = 1.3f,
        satTinted = 1.55f,
        cornerRadiusDp = 25f,
        tintRgbLight = 0xF2F2F7L,
        tintRgbDark = 0x262629L,
    )
    val Modal: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 16f,
        blurMaxDp = 30f,
        tintMinLight = 0.78f,
        tintMaxLight = 0.97f,
        tintMinDark = 0.62f,
        tintMaxDark = 0.84f,
        refrClearDp = 8f,
        refrTintedDp = 3f,
        satClear = 1.35f,
        satTinted = 1.5f,
        cornerRadiusDp = 20f,
        tintRgbLight = 0xF2F2F7L,
        tintRgbDark = 0x262629L,
    )
    val Toast: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 4f,
        blurMaxDp = 16f,
        tintMinLight = 0.64f,
        tintMaxLight = 0.86f,
        tintMinDark = 0.5f,
        tintMaxDark = 0.72f,
        refrClearDp = 10f,
        refrTintedDp = 5f,
        satClear = 1.3f,
        satTinted = 1.5f,
        cornerRadiusDp = 21f,
        tintRgbLight = 0xF2F2F7L,
        tintRgbDark = 0x262629L,
    )
    val ControlLens: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 0f,
        blurMaxDp = 0f,
        tintMinLight = 0.5f,
        tintMaxLight = 0.5f,
        tintMinDark = 0.24f,
        tintMaxDark = 0.34f,
        refrClearDp = 14f,
        refrTintedDp = 10f,
        satClear = 1.15f,
        satTinted = 1.35f,
        cornerRadiusDp = 32f,
        tintRgbLight = 0xF2F2F7L,
        tintRgbDark = 0x262629L,
    )
    val TabBar: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 0f,
        blurMaxDp = 10f,
        tintMinLight = 0.72f,
        tintMaxLight = 0.84f,
        tintMinDark = 0.46f,
        tintMaxDark = 0.66f,
        refrClearDp = 12f,
        refrTintedDp = 6f,
        satClear = 1.25f,
        satTinted = 1.5f,
        cornerRadiusDp = 26f,
        tintRgbLight = 0xF2F2F7L,
        tintRgbDark = 0x262629L,
    )
    val Toolbar: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 0f,
        blurMaxDp = 6f,
        tintMinLight = 0.78f,
        tintMaxLight = 0.82f,
        tintMinDark = 0.46f,
        tintMaxDark = 0.64f,
        refrClearDp = 10f,
        refrTintedDp = 5f,
        satClear = 1.2f,
        satTinted = 1.5f,
        cornerRadiusDp = 17f,
        tintRgbLight = 0xF2F2F7L,
        tintRgbDark = 0x262629L,
    )
    val Inspector: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 8f,
        blurMaxDp = 20f,
        tintMinLight = 0.78f,
        tintMaxLight = 0.9f,
        tintMinDark = 0.58f,
        tintMaxDark = 0.76f,
        refrClearDp = 4f,
        refrTintedDp = 0f,
        satClear = 1.15f,
        satTinted = 1.25f,
        cornerRadiusDp = 0f,
        tintRgbLight = 0xFAFAFCL,
        tintRgbDark = 0x1A1B1FL,
    )
    val InputGlass: GlassRoleRangeToken = GlassRoleRangeToken(
        blurMinDp = 0f,
        blurMaxDp = 6f,
        tintMinLight = 0.72f,
        tintMaxLight = 0.84f,
        tintMinDark = 0.42f,
        tintMaxDark = 0.62f,
        refrClearDp = 8f,
        refrTintedDp = 4f,
        satClear = 1.2f,
        satTinted = 1.45f,
        cornerRadiusDp = 17f,
        tintRgbLight = 0xFFFFFFL,
        tintRgbDark = 0x2A2A2EL,
    )
    val all: List<GlassRoleRangeToken> = listOf(
        DesktopWidget,
        Chrome,
        Sidebar,
        ContextMenu,
        Popover,
        Modal,
        Toast,
        ControlLens,
        TabBar,
        Toolbar,
        Inspector,
        InputGlass,
    )
}
