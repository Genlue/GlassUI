// Copyright 2027, GlassUI contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.material

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.material.internal.ContractPaletteToken
import top.yukonga.glassui.kmp.material.internal.DesignContractGenerated
import top.yukonga.glassui.kmp.material.internal.GlassTokensGenerated
import top.yukonga.glassui.kmp.material.internal.StandardMaterialTokenSpec
import kotlin.math.pow

/**
 * Canonical cross-platform default glass clarity from `design-contract/contract.v1.json`.
 * This is a GlassUI-owned visual parameter, not a SwiftUI public API (Charter 10.6).
 */
const val DefaultGlassClarity: Float = DesignContractGenerated.DEFAULT_GLASS_CLARITY

/** Accessibility contrast preference (Charter 9.5). */
enum class ContrastPreference {
    Standard,
    Increased,
}

/** System accessibility transparency preference, distinct from [LocalGlassClarity] (Charter 10.7). */
enum class TransparencyPreference {
    Normal,
    Reduced,
}

/** Accent source policy (Charter 9.3). Defaults to [AppDefined] to preserve follow_system_accent = false. */
@Immutable
sealed interface AccentPolicy {
    data object FollowPlatform : AccentPolicy

    @Immutable
    data class AppDefined(val color: Color = DesignContractGenerated.DEFAULT_ACCENT) : AccentPolicy

    @Immutable
    data class UserSelected(val color: Color) : AccentPolicy
}

/** Hierarchical foreground roles (Charter 9.2.A). */
enum class ForegroundRole {
    Primary,
    Secondary,
    Tertiary,
    Quaternary,
    Quinary,
}

/** Surface hierarchy roles (Charter 9.2.B). */
enum class SurfaceRole {
    Canvas,
    Surface,
    SecondarySurface,
    ElevatedSurface,
    InsetSurface,
    GroupedSurface,
}

/** Control fill roles (Charter 9.2.C). */
enum class ControlFillRole {
    PrimaryFill,
    SecondaryFill,
    SubtleFill,
    SelectionFill,
}

/** Border and separator roles (Charter 9.2.D). */
enum class BorderRole {
    Separator,
    SubtleBorder,
    StrongBorder,
    FocusIndicator,
}

/** Accent semantic roles (Charter 9.2.E). */
enum class AccentRole {
    Accent,
    AccentForeground,
    AccentContainer,
    AccentContainerForeground,
}

/** Semantic status roles (Charter 9.2.F). Status must never be communicated by color alone. */
enum class StatusRole {
    Success,
    Warning,
    Danger,
    Information,
}

/** Component interaction state (Charter 9.2.G) — input to [ComponentStyleResolver]. */
enum class ComponentInteractionState {
    Normal,
    Hovered,
    Pressed,
    Focused,
    Selected,
    Disabled,
}

/** Component semantic role (Charter 9.4). */
enum class ComponentSemantic {
    Prominent,
    Secondary,
    Plain,
    Bordered,
    Destructive,
    Tinted,
}

/** Platform material rendering backend (Charter 10.1.D). */
enum class MaterialBackend {
    WindowsD3D11D2D,
    AndroidAgslRenderEffect,
    MacOsNativeSwiftUi,
    SoftwareFallback,
}

/** Standard backdrop material, strictly separated from [LiquidGlassEffect] (Charter 10.1.A). */
enum class StandardMaterial {
    UltraThin,
    Thin,
    Regular,
    Thick,
    UltraThick,
    Bar,
    ;

    internal fun tokens(): StandardMaterialTokenSpec = when (this) {
        UltraThin -> DesignContractGenerated.STANDARD_MATERIAL_ULTRA_THIN
        Thin -> DesignContractGenerated.STANDARD_MATERIAL_THIN
        Regular -> DesignContractGenerated.STANDARD_MATERIAL_REGULAR
        Thick -> DesignContractGenerated.STANDARD_MATERIAL_THICK
        UltraThick -> DesignContractGenerated.STANDARD_MATERIAL_ULTRA_THICK
        Bar -> DesignContractGenerated.STANDARD_MATERIAL_BAR
    }

    @Stable
    fun resolve(env: ColorEnvironment): ResolvedStandardMaterial {
        val palette = if (env.isDark) DesignContractGenerated.DARK_PALETTE else DesignContractGenerated.LIGHT_PALETTE
        if (env.transparency == TransparencyPreference.Reduced) {
            return ResolvedStandardMaterial(
                material = this,
                blurDp = 0f,
                tintColor = palette.reducedTransparencySurface,
                saturation = 1f,
                isReducedTransparencyFallback = true,
            )
        }
        val t = tokens()
        val base = if (env.isDark) palette.surfacePrimary else Color.White
        val alpha = if (env.isDark) t.tintAlphaDark else t.tintAlphaLight
        return ResolvedStandardMaterial(
            material = this,
            blurDp = t.blurDp,
            tintColor = base.copy(alpha = alpha),
            saturation = t.saturation,
            isReducedTransparencyFallback = false,
        )
    }
}

@Immutable
data class ResolvedStandardMaterial(
    val material: StandardMaterial,
    val blurDp: Float,
    val tintColor: Color,
    val saturation: Float,
    val isReducedTransparencyFallback: Boolean,
)

/** Liquid Glass base variant (Charter 10.1.B). */
enum class LiquidGlassVariant {
    Regular,
    Clear,
    Identity,
}

/**
 * Effective optical values after applying clarity, window focus, and Reduce Transparency.
 * Single output type consumed by the unified `LiquidGlassPipeline`.
 */
@Immutable
data class ResolvedGlassParams(
    val blurRadius: Dp,
    val saturation: Float,
    val tintColor: Color,
    val refractionHeight: Dp,
    val refractionAmount: Dp,
    val depthEffect: Boolean,
    val chromaticAberration: Float,
    val strokeEnabled: Boolean,
    val highlightFactor: Float,
    val isSolidFallback: Boolean,
)

/**
 * Unified, configurable Liquid Glass descriptor (Charter 10.1.B).
 *
 * Replaces the legacy `LiquidGlass` struct: `interactive`, `tint`, `role`, and low-level optical
 * overrides are configuration methods on this single type rather than a second parallel API.
 */
@Immutable
data class LiquidGlassEffect(
    val variant: LiquidGlassVariant = LiquidGlassVariant.Regular,
    val interactive: Boolean = false,
    val tint: Color? = null,
    val role: GlassSurfaceRole? = null,
    val blurRadius: Dp? = null,
    val saturation: Float? = null,
    val refractionHeight: Dp? = null,
    val refractionAmount: Dp? = null,
    val depthEffect: Boolean = false,
    val chromaticAberration: Float = 0f,
    val strokeRotationDegrees: Float = GlassTokensGenerated.PANEL_STROKE_ROTATION_DEG,
    val darkHighlightStrength: Float = GlassTokensGenerated.DARK_HIGHLIGHT_STRENGTH,
) {
    val isIdentity: Boolean get() = variant == LiquidGlassVariant.Identity

    /** Marks this glass surface as touch/pointer reactive (mirrors SwiftUI `.interactive(_:)`). */
    @Stable
    fun interactive(enabled: Boolean = true): LiquidGlassEffect = copy(interactive = enabled)

    /** Applies a custom translucent tint color (mirrors SwiftUI `.tint(_:)`). */
    @Stable
    fun tint(color: Color): LiquidGlassEffect = copy(tint = color)

    /** Binds this effect to a canonical semantic role whose endpoint table drives resolution. */
    @Stable
    fun withRole(role: GlassSurfaceRole): LiquidGlassEffect = copy(role = role)

    /** Overrides the crisp Gaussian backdrop blur radius for ad-hoc surfaces. */
    @Stable
    fun blur(radius: Dp): LiquidGlassEffect = copy(blurRadius = radius)

    /** Overrides the SDF lens refraction parameters. */
    @Stable
    fun lens(
        refractionHeight: Dp? = this.refractionHeight,
        refractionAmount: Dp? = this.refractionAmount,
        depthEffect: Boolean = this.depthEffect,
        chromaticAberration: Float = this.chromaticAberration,
    ): LiquidGlassEffect = copy(
        refractionHeight = refractionHeight,
        refractionAmount = refractionAmount,
        depthEffect = depthEffect,
        chromaticAberration = chromaticAberration,
    )

    /** Overrides the primary specular highlight rotation (degrees, UV-clockwise). */
    @Stable
    fun strokeRotation(degrees: Float): LiquidGlassEffect = copy(strokeRotationDegrees = degrees)

    /** Resolves the tint fill for the current theme. */
    @Stable
    fun resolveTint(isDark: Boolean): Color = tint ?: LiquidGlassTokens.defaultTint(isDark)

    /**
     * Single resolution path shared by `Modifier.glassEffect`, `Modifier.glassPanel`, and
     * `GlassLayeredSurface`. Role-backed effects use the canonical 12-role endpoint table exactly
     * once; ad-hoc effects apply clarity scaling. `reduceTransparency` collapses every surface
     * to a solid matte.
     */
    @Stable
    fun resolveForEnvironment(
        isDark: Boolean,
        clarity: Float,
        appearsActive: Boolean,
        reduceTransparency: Boolean,
    ): ResolvedGlassParams {
        if (variant == LiquidGlassVariant.Identity) {
            return ResolvedGlassParams(
                blurRadius = 0.dp,
                saturation = 1f,
                tintColor = Color.Transparent,
                refractionHeight = 0.dp,
                refractionAmount = 0.dp,
                depthEffect = false,
                chromaticAberration = 0f,
                strokeEnabled = false,
                highlightFactor = 0f,
                isSolidFallback = false,
            )
        }
        val effectiveClarity = when (variant) {
            LiquidGlassVariant.Regular -> clarity.coerceIn(0f, 1f)
            LiquidGlassVariant.Clear -> (clarity * 0.45f).coerceIn(0f, 1f)
            LiquidGlassVariant.Identity -> 0f
        }
        val semanticRole = role
        if (semanticRole != null) {
            val s = semanticRole.resolve(effectiveClarity, isDark, appearsActive, reduceTransparency)
            val customTint = tint != null && tint != Color.Unspecified
            val resolvedTint = if (reduceTransparency) {
                LiquidGlassTokens.solidFallback(isDark)
            } else if (customTint) {
                LiquidGlassTokens.resolveClarityTint(tint!!, effectiveClarity, isDark).let {
                    if (appearsActive) it else it.copy(alpha = it.alpha * LiquidGlassTokens.InactiveTintFactor)
                }
            } else {
                s.tintColor
            }
            return ResolvedGlassParams(
                blurRadius = if (reduceTransparency) 0.dp else (blurRadius ?: s.blurDp.dp),
                saturation = if (reduceTransparency) 1f else (saturation ?: s.saturation),
                tintColor = resolvedTint,
                refractionHeight = if (reduceTransparency) 0.dp else (refractionHeight ?: s.refractionHeightDp.dp),
                refractionAmount = if (reduceTransparency) 0.dp else (refractionAmount ?: s.refractionAmountDp.dp),
                depthEffect = depthEffect && !reduceTransparency,
                chromaticAberration = if (reduceTransparency) 0f else chromaticAberration,
                strokeEnabled = !reduceTransparency,
                highlightFactor = if (appearsActive) 1f else LiquidGlassTokens.InactiveSpecularFactor,
                isSolidFallback = reduceTransparency,
            )
        }
        val defaultBlur = when (variant) {
            LiquidGlassVariant.Clear -> LiquidGlassTokens.ClearBlurRadius
            else -> LiquidGlassTokens.DefaultBlurRadius
        }
        val defaultSat = when (variant) {
            LiquidGlassVariant.Clear -> 1.35f
            else -> LiquidGlassTokens.DefaultSaturation
        }
        val defaultRefrH = when (variant) {
            LiquidGlassVariant.Clear -> 10.dp
            else -> LiquidGlassTokens.OuterRefractionHeight
        }
        val defaultRefrA = when (variant) {
            LiquidGlassVariant.Clear -> 10.dp
            else -> LiquidGlassTokens.OuterRefractionAmount
        }
        val baseTint = when {
            tint != null && tint != Color.Unspecified -> tint
            variant == LiquidGlassVariant.Clear -> Color.White.copy(alpha = 0.12f)
            else -> LiquidGlassTokens.defaultTint(isDark)
        }
        val resolvedTint = if (reduceTransparency) {
            if (tint != null && tint != Color.Unspecified) tint.copy(alpha = 1f) else Color.Unspecified
        } else {
            LiquidGlassTokens.resolveClarityTint(baseTint, effectiveClarity, isDark).let {
                if (appearsActive) it else it.copy(alpha = it.alpha * LiquidGlassTokens.InactiveTintFactor)
            }
        }
        return ResolvedGlassParams(
            blurRadius = if (reduceTransparency) 0.dp else LiquidGlassTokens.resolveClarityBlur(blurRadius ?: defaultBlur, effectiveClarity),
            saturation = if (reduceTransparency) 1f else (saturation ?: defaultSat),
            tintColor = resolvedTint,
            refractionHeight = if (reduceTransparency) 0.dp else (refractionHeight ?: defaultRefrH),
            refractionAmount = if (reduceTransparency) 0.dp else (refractionAmount ?: defaultRefrA),
            depthEffect = depthEffect && !reduceTransparency,
            chromaticAberration = if (reduceTransparency) 0f else chromaticAberration,
            strokeEnabled = !reduceTransparency,
            highlightFactor = if (appearsActive) 1f else LiquidGlassTokens.InactiveSpecularFactor,
            isSolidFallback = reduceTransparency,
        )
    }

    @Stable
    fun resolveSurface(
        role: GlassSurfaceRole,
        clarity: Float,
        env: ColorEnvironment,
    ): ResolvedGlassSurface {
        val reduce = env.transparency == TransparencyPreference.Reduced
        if (variant == LiquidGlassVariant.Identity) {
            return ResolvedGlassSurface(
                role = role,
                blurDp = 0f,
                tintAlpha = 0f,
                tintColor = Color.Transparent,
                refractionHeightDp = 0f,
                refractionAmountDp = 0f,
                saturation = 1f,
                cornerRadiusDp = role.cornerRadiusDp,
            )
        }
        val effectiveClarity = when (variant) {
            LiquidGlassVariant.Regular -> clarity.coerceIn(0f, 1f)
            LiquidGlassVariant.Clear -> (clarity * 0.45f).coerceIn(0f, 1f)
            LiquidGlassVariant.Identity -> 0f
        }
        val resolved = role.resolve(
            clarity = effectiveClarity,
            isDark = env.isDark,
            appearsActive = env.windowActive,
            reduceTransparency = reduce,
        )
        if (!reduce && tint != null) {
            val blended = mixColor(resolved.tintColor, tint.copy(alpha = resolved.tintAlpha), 0.35f)
            return resolved.copy(tintColor = blended)
        }
        return resolved
    }

    companion object {
        val Regular: LiquidGlassEffect = LiquidGlassEffect(LiquidGlassVariant.Regular)
        val Clear: LiquidGlassEffect = LiquidGlassEffect(LiquidGlassVariant.Clear)
        val Identity: LiquidGlassEffect = LiquidGlassEffect(LiquidGlassVariant.Identity)

        /** Prominent tinted liquid glass for primary floating actions (mirrors SwiftUI `.glassProminent`). */
        @Stable
        fun prominent(tint: Color): LiquidGlassEffect = Regular.copy(
            tint = tint.copy(alpha = 0.86f),
            refractionHeight = 18.dp,
            refractionAmount = 16.dp,
            interactive = true,
        )
    }
}

/**
 * Color & appearance environment context (Charter 9.1 & 9.5).
 * Distinct from Theme: inheritable and locally overridable per subtree.
 */
@Immutable
data class ColorEnvironment(
    val isDark: Boolean = false,
    val contrast: ContrastPreference = ContrastPreference.Standard,
    val transparency: TransparencyPreference = TransparencyPreference.Normal,
    val accentPolicy: AccentPolicy = AccentPolicy.AppDefined(),
    val platformAccent: Color? = null,
    val tintOverride: Color? = null,
    val surfaceContext: SurfaceRole = SurfaceRole.Surface,
    val windowActive: Boolean = true,
    val showBorders: Boolean = false,
    val dynamicTypeScale: Float = 1f,
) {
    fun withTint(tint: Color): ColorEnvironment = copy(tintOverride = tint)

    fun withSurface(surface: SurfaceRole): ColorEnvironment = copy(surfaceContext = surface)

    fun withContrast(contrast: ContrastPreference): ColorEnvironment = copy(contrast = contrast)

    fun withTransparency(transparency: TransparencyPreference): ColorEnvironment = copy(transparency = transparency)

    fun resolvedAccent(): Color = when (val policy = accentPolicy) {
        AccentPolicy.FollowPlatform -> platformAccent ?: DesignContractGenerated.DEFAULT_ACCENT
        is AccentPolicy.AppDefined -> policy.color
        is AccentPolicy.UserSelected -> policy.color
    }

    fun effectiveTint(): Color = tintOverride ?: resolvedAccent()

    private fun palette(): ContractPaletteToken =
        if (isDark) DesignContractGenerated.DARK_PALETTE else DesignContractGenerated.LIGHT_PALETTE

    fun foreground(role: ForegroundRole): Color = foregroundFrom(palette().foregroundBase, role)

    fun foregroundFrom(base: Color, role: ForegroundRole): Color {
        var alpha = when (role) {
            ForegroundRole.Primary -> DesignContractGenerated.FOREGROUND_ALPHA_PRIMARY
            ForegroundRole.Secondary -> DesignContractGenerated.FOREGROUND_ALPHA_SECONDARY
            ForegroundRole.Tertiary -> DesignContractGenerated.FOREGROUND_ALPHA_TERTIARY
            ForegroundRole.Quaternary -> DesignContractGenerated.FOREGROUND_ALPHA_QUATERNARY
            ForegroundRole.Quinary -> DesignContractGenerated.FOREGROUND_ALPHA_QUINARY
        }
        if (contrast == ContrastPreference.Increased) {
            alpha = (alpha + 0.18f).coerceAtMost(1f)
        }
        return base.copy(alpha = (base.alpha * alpha).coerceIn(0f, 1f))
    }

    fun surface(role: SurfaceRole): Color {
        val p = palette()
        return when (role) {
            SurfaceRole.Canvas -> p.surfaceCanvas
            SurfaceRole.Surface -> p.surfacePrimary
            SurfaceRole.SecondarySurface -> p.surfaceSecondary
            SurfaceRole.ElevatedSurface -> p.surfaceElevated
            SurfaceRole.InsetSurface -> p.surfaceInset
            SurfaceRole.GroupedSurface -> p.surfaceGrouped
        }
    }

    fun controlFill(role: ControlFillRole): Color {
        val p = palette()
        return when (role) {
            ControlFillRole.PrimaryFill -> p.fillPrimary
            ControlFillRole.SecondaryFill -> p.fillSecondary
            ControlFillRole.SubtleFill -> p.fillSubtle
            ControlFillRole.SelectionFill -> if (tintOverride != null) {
                effectiveTint().copy(alpha = p.fillSelection.alpha)
            } else {
                p.fillSelection
            }
        }
    }

    fun border(role: BorderRole): Color {
        val p = palette()
        return when (role) {
            BorderRole.Separator -> if (contrast == ContrastPreference.Increased) p.borderStrong else p.borderSeparator
            BorderRole.SubtleBorder -> if (contrast == ContrastPreference.Increased || showBorders) p.borderStrong else p.borderSubtle
            BorderRole.StrongBorder -> p.borderStrong
            BorderRole.FocusIndicator -> effectiveTint().copy(alpha = 0.95f)
        }
    }

    fun accent(role: AccentRole): Color {
        val accent = effectiveTint()
        return when (role) {
            AccentRole.Accent -> accent
            AccentRole.AccentForeground -> ComponentStyleResolver.bestContrastForeground(accent)
            AccentRole.AccentContainer -> accent.copy(alpha = if (isDark) 0.26f else 0.16f)
            AccentRole.AccentContainerForeground -> if (isDark) lightenColor(accent, 0.25f) else darkenColor(accent, 0.20f)
        }
    }

    fun status(role: StatusRole): Color {
        val p = palette()
        return when (role) {
            StatusRole.Success -> p.statusSuccess
            StatusRole.Warning -> p.statusWarning
            StatusRole.Danger -> p.statusDanger
            StatusRole.Information -> p.statusInformation
        }
    }
}

val LocalColorEnvironment = staticCompositionLocalOf { ColorEnvironment() }

@Immutable
data class ResolvedComponentStyle(
    val foreground: Color,
    val background: Color,
    val border: Color?,
    val focusRing: Color?,
    val usesTint: Boolean,
    val contrastRatio: Float,
)

object ComponentStyleResolver {
    fun relativeLuminance(c: Color): Float {
        fun lin(ch: Float): Float {
            val v = ch.coerceIn(0f, 1f)
            return if (v <= 0.03928f) v / 12.92f else ((v + 0.055f) / 1.055f).toDouble().pow(2.4).toFloat()
        }
        return 0.2126f * lin(c.red) + 0.7152f * lin(c.green) + 0.0722f * lin(c.blue)
    }

    fun compositeOver(fg: Color, bg: Color): Color {
        val a = fg.alpha.coerceIn(0f, 1f)
        return Color(
            red = fg.red * a + bg.red * (1f - a),
            green = fg.green * a + bg.green * (1f - a),
            blue = fg.blue * a + bg.blue * (1f - a),
            alpha = 1f,
        )
    }

    fun contrastRatio(fg: Color, bg: Color): Float {
        val effectiveFg = compositeOver(fg, bg)
        val l1 = relativeLuminance(effectiveFg)
        val l2 = relativeLuminance(bg)
        val hi = maxOf(l1, l2)
        val lo = minOf(l1, l2)
        return (hi + 0.05f) / (lo + 0.05f)
    }

    fun bestContrastForeground(bg: Color): Color {
        val darkInk = Color(0xFF111114L)
        return if (contrastRatio(Color.White, bg) >= contrastRatio(darkInk, bg)) Color.White else darkInk
    }

    @Stable
    fun resolve(
        semantic: ComponentSemantic,
        state: ComponentInteractionState,
        env: ColorEnvironment,
    ): ResolvedComponentStyle {
        val surfaceBg = env.surface(env.surfaceContext)
        val tint = env.effectiveTint()
        val danger = env.status(StatusRole.Danger)

        var fg: Color
        var bg: Color
        var border: Color?
        val usesTint: Boolean

        when (semantic) {
            ComponentSemantic.Prominent -> {
                bg = tint
                fg = bestContrastForeground(bg)
                border = null
                usesTint = true
            }
            ComponentSemantic.Tinted -> {
                bg = env.accent(AccentRole.AccentContainer)
                fg = env.accent(AccentRole.AccentContainerForeground)
                border = null
                usesTint = true
            }
            ComponentSemantic.Secondary -> {
                fg = env.foreground(ForegroundRole.Primary)
                bg = env.controlFill(ControlFillRole.PrimaryFill)
                border = env.border(BorderRole.SubtleBorder)
                usesTint = false
            }
            ComponentSemantic.Plain -> {
                fg = env.foreground(ForegroundRole.Primary)
                bg = Color.Transparent
                border = null
                usesTint = false
            }
            ComponentSemantic.Bordered -> {
                fg = env.foreground(ForegroundRole.Primary)
                bg = env.controlFill(ControlFillRole.SubtleFill)
                border = env.border(BorderRole.StrongBorder)
                usesTint = false
            }
            ComponentSemantic.Destructive -> {
                // Destructive semantics MUST NOT be overridden by local tint (Charter 9.3).
                bg = danger
                fg = bestContrastForeground(danger)
                border = null
                usesTint = false
            }
        }

        when (state) {
            ComponentInteractionState.Normal, ComponentInteractionState.Focused -> Unit
            ComponentInteractionState.Hovered -> {
                bg = if (bg.alpha <= 0.01f) {
                    env.controlFill(ControlFillRole.SubtleFill)
                } else if (env.isDark) {
                    lightenColor(bg, 0.08f)
                } else {
                    darkenColor(bg, 0.06f)
                }
            }
            ComponentInteractionState.Pressed -> {
                bg = if (bg.alpha <= 0.01f) {
                    env.controlFill(ControlFillRole.PrimaryFill)
                } else if (env.isDark) {
                    lightenColor(bg, 0.14f)
                } else {
                    darkenColor(bg, 0.12f)
                }
            }
            ComponentInteractionState.Selected -> {
                if (semantic == ComponentSemantic.Plain || semantic == ComponentSemantic.Secondary) {
                    bg = env.controlFill(ControlFillRole.SelectionFill)
                    fg = tint
                }
            }
            ComponentInteractionState.Disabled -> {
                fg = fg.copy(alpha = fg.alpha * 0.38f)
                bg = bg.copy(alpha = bg.alpha * 0.45f)
                border = border?.copy(alpha = border.alpha * 0.45f)
            }
        }

        if (env.contrast == ContrastPreference.Increased || env.showBorders) {
            border = border ?: env.border(BorderRole.StrongBorder)
        }
        val focusRing = if (state == ComponentInteractionState.Focused) {
            env.border(BorderRole.FocusIndicator)
        } else {
            null
        }

        val compositedBg = compositeOver(bg, surfaceBg)
        val minTarget = if (env.contrast == ContrastPreference.Increased) {
            DesignContractGenerated.HIGH_CONTRAST_MIN_CONTRAST
        } else {
            DesignContractGenerated.BODY_TEXT_MIN_CONTRAST
        }
        var ratio = contrastRatio(fg, compositedBg)
        if (state != ComponentInteractionState.Disabled && ratio < minTarget) {
            val fallbackFg = bestContrastForeground(compositedBg)
            val fallbackRatio = contrastRatio(fallbackFg, compositedBg)
            if (fallbackRatio > ratio) {
                fg = fallbackFg
                ratio = fallbackRatio
            }
        }

        return ResolvedComponentStyle(
            foreground = fg,
            background = bg,
            border = border,
            focusRing = focusRing,
            usesTint = usesTint,
            contrastRatio = ratio,
        )
    }
}

private fun mixColor(a: Color, b: Color, t: Float): Color {
    val k = t.coerceIn(0f, 1f)
    return Color(
        red = a.red + (b.red - a.red) * k,
        green = a.green + (b.green - a.green) * k,
        blue = a.blue + (b.blue - a.blue) * k,
        alpha = a.alpha + (b.alpha - a.alpha) * k,
    )
}

private fun lightenColor(c: Color, amount: Float): Color =
    mixColor(c, Color.White.copy(alpha = c.alpha), amount)

private fun darkenColor(c: Color, amount: Float): Color =
    mixColor(c, Color.Black.copy(alpha = c.alpha), amount)
