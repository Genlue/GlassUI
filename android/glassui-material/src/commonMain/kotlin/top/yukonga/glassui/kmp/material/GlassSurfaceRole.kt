// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.material

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.material.internal.DesignContractGenerated
import top.yukonga.glassui.kmp.material.internal.GlassRoleRangeToken
import top.yukonga.glassui.kmp.material.internal.GlassRoleRangesGenerated
import top.yukonga.glassui.kmp.material.internal.GlassTokensGenerated

/**
 * Resolved optical parameters for one [GlassSurfaceRole] at a concrete clarity/appearance state.
 * Mirrors Windows `glass_core::ResolvedGlassSurface`.
 */
@Immutable
data class ResolvedGlassSurface(
    val role: GlassSurfaceRole,
    val blurDp: Float,
    val tintAlpha: Float,
    val tintColor: Color,
    val refractionHeightDp: Float,
    val refractionAmountDp: Float,
    val saturation: Float,
    val cornerRadiusDp: Float,
)

/**
 * Semantic glass surface roles mirrored 1:1 from Windows `glass-core/src/tokens.rs`.
 * The endpoint ranges are generated from that Rust source; Android never keeps a second table.
 */
enum class GlassSurfaceRole(
    internal val range: GlassRoleRangeToken,
) {
    DesktopWidget(GlassRoleRangesGenerated.DesktopWidget),
    Chrome(GlassRoleRangesGenerated.Chrome),
    Sidebar(GlassRoleRangesGenerated.Sidebar),
    ContextMenu(GlassRoleRangesGenerated.ContextMenu),
    Popover(GlassRoleRangesGenerated.Popover),
    Modal(GlassRoleRangesGenerated.Modal),
    Toast(GlassRoleRangesGenerated.Toast),
    ControlLens(GlassRoleRangesGenerated.ControlLens),
    TabBar(GlassRoleRangesGenerated.TabBar),
    Toolbar(GlassRoleRangesGenerated.Toolbar),
    Inspector(GlassRoleRangesGenerated.Inspector),
    InputGlass(GlassRoleRangesGenerated.InputGlass),
    ;

    val cornerRadiusDp: Float get() = range.cornerRadiusDp
    val blurMinDp: Float get() = range.blurMinDp
    val blurMaxDp: Float get() = range.blurMaxDp
    val tintMinLight: Float get() = range.tintMinLight
    val tintMaxLight: Float get() = range.tintMaxLight
    val tintMinDark: Float get() = range.tintMinDark
    val tintMaxDark: Float get() = range.tintMaxDark
    val lightRgb: Long get() = range.tintRgbLight
    val darkRgb: Long get() = range.tintRgbDark
    val refrClearDp: Float get() = range.refrClearDp
    val refrTintedDp: Float get() = range.refrTintedDp
    val satClear: Float get() = range.satClear
    val satTinted: Float get() = range.satTinted

    /** Roles that opt into interactive Liquid Glass by default (SwiftUI `.interactive()`). */
    val interactiveByDefault: Boolean
        get() = this == Chrome || this == ControlLens || this == DesktopWidget || this == TabBar || this == Toolbar

    /** Resolves this role's blur, veil, refraction and saturation at [clarity] (`0f..1f`). */
    @Stable
    fun resolve(
        clarity: Float,
        isDark: Boolean,
        appearsActive: Boolean = true,
        reduceTransparency: Boolean = false,
    ): ResolvedGlassSurface = resolveWithRange(range, clarity, isDark, appearsActive, reduceTransparency)

    /** Resolves using an explicit endpoint range (used by token-parity tests and Windows tuning). */
    @Stable
    fun resolveWithRange(
        r: GlassRoleRangeToken,
        clarity: Float,
        isDark: Boolean,
        appearsActive: Boolean = true,
        reduceTransparency: Boolean = false,
    ): ResolvedGlassSurface {
        val rgb = if (isDark) r.tintRgbDark else r.tintRgbLight
        fun rgbColor(alpha: Float): Color = Color(0xFF000000L or rgb).copy(alpha = alpha.coerceIn(0f, 1f))
        if (reduceTransparency) {
            // Truly opaque matte surface sourced from design-contract/contract.v1.json.
            val solidColor = if (isDark) {
                DesignContractGenerated.DARK_PALETTE.reducedTransparencySurface
            } else {
                DesignContractGenerated.LIGHT_PALETTE.reducedTransparencySurface
            }
            return ResolvedGlassSurface(
                role = this,
                blurDp = 0f,
                tintAlpha = 1f,
                tintColor = solidColor,
                refractionHeightDp = 0f,
                refractionAmountDp = 0f,
                saturation = 1f,
                cornerRadiusDp = r.cornerRadiusDp,
            )
        }
        val t = clarity.coerceIn(0f, 1f)
        fun lerp(a: Float, b: Float): Float = a + (b - a) * t
        val blur = lerp(r.blurMinDp, maxOf(r.blurMaxDp, r.blurMinDp))
        val rawAlpha = if (isDark) {
            lerp(r.tintMinDark, maxOf(r.tintMaxDark, r.tintMinDark))
        } else {
            lerp(r.tintMinLight, maxOf(r.tintMaxLight, r.tintMinLight))
        }
        val alpha = (if (appearsActive) rawAlpha else rawAlpha * GlassTokensGenerated.INACTIVE_TINT_FACTOR)
            .coerceIn(0f, 1f)
        val refr = lerp(r.refrClearDp, r.refrTintedDp)
        return ResolvedGlassSurface(
            role = this,
            blurDp = blur,
            tintAlpha = alpha,
            tintColor = rgbColor(alpha),
            refractionHeightDp = maxOf(refr * 1.2f, 0f),
            refractionAmountDp = refr,
            saturation = lerp(r.satClear, r.satTinted),
            cornerRadiusDp = r.cornerRadiusDp,
        )
    }

    /**
     * Builds this role's canonical Liquid Glass descriptor at the Regular (`0.5`) point.
     * Runtime clarity / reduce-transparency / active-window resolution stays in the renderer.
     */
    @Stable
    fun toLiquidGlass(
        isDark: Boolean,
        interactive: Boolean = interactiveByDefault,
    ): LiquidGlass {
        val s = resolve(0.5f, isDark)
        return LiquidGlass(
            blurRadius = s.blurDp.dp,
            saturation = s.saturation,
            // Leave tint unspecified so runtime role resolution can apply clarity/appearance and
            // Reduce Transparency matte alpha exactly once; callers may still override via .tint().
            tintColor = Color.Unspecified,
            refractionHeight = s.refractionHeightDp.dp,
            refractionAmount = s.refractionAmountDp.dp,
            depthEffect = this == ControlLens,
            chromaticAberration = if (this == ControlLens) 0.38f else 0f,
            interactive = interactive,
            role = this,
        )
    }

    companion object {
        val all: List<GlassSurfaceRole> = entries
    }
}
