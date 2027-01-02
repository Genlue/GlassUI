// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.ChevronBackward
import top.yukonga.glassui.kmp.material.DesignContract
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LocalReduceTransparency
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter

/**
 * Material treatment for a surface that sits inside the page content flow.
 *
 * GlassUI's design language (SwiftUI 27): **content is solid, glass is chrome**.
 * - [Solid]: opaque card background + hairline border (the default for every embedded panel).
 * - [Glass]: Liquid Glass material, reserved for floating chrome and overlays only.
 */
enum class GlassSurfaceStyle {
    Solid,
    Glass,
}

/** Horizontal alignment of the inline title shown inside [GlassTopBar]. */
enum class GlassTopBarTitleAlignment {
    /** SwiftUI 27 default: title is horizontally centered between leading and trailing slots. */
    Center,
}

/**
 * SwiftUI 27 typography scale shared by every `Glass*` component, example, and documentation page.
 *
 * Large, heavy titles + bold section headers + bold control labels. Every `fontSize`/`fontWeight`
 * literal in the glass layer should reference these tokens so the design language stays coherent.
 */
object GlassType {

    /** Page large title (`NavigationStack` large title): contract `LargeTitle` (34 sp) ExtraBold. */
    val LargeTitle: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.LargeTitle,
        fontWeight = FontWeight.ExtraBold,
        lineHeight = 40.sp,
        letterSpacing = (-0.4).sp,
    )

    /** Hero / display title: contract `Title1` (28 sp) Bold. */
    val Title1: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Title1,
        fontWeight = FontWeight.Bold,
        lineHeight = 34.sp,
    )

    /** Modal / sheet title: contract `Title2` (22 sp) Bold. */
    val Title2: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Title2,
        fontWeight = FontWeight.Bold,
        lineHeight = 28.sp,
    )

    /** Card title: contract `Title3` (20 sp) Bold. */
    val Title3: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Title3,
        fontWeight = FontWeight.Bold,
        lineHeight = 26.sp,
    )

    /** Grouped-section header: contract `Title3` (20 sp) Bold. */
    val SectionHeader: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Title3,
        fontWeight = FontWeight.Bold,
        lineHeight = 26.sp,
    )

    /** Headline / emphasized row title: contract `Headline` (17 sp) Bold. */
    val Headline: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Headline,
        fontWeight = FontWeight.Bold,
        lineHeight = 23.sp,
    )

    /** Inline top-bar title, centered by default: contract `Title3` (20 sp) Bold. */
    val TopBarTitle: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Title3,
        fontWeight = FontWeight.Bold,
        lineHeight = 26.sp,
    )

    /** Body copy: contract `Body` (15 sp) Medium. */
    val Body: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Body,
        fontWeight = FontWeight.Medium,
        lineHeight = 21.sp,
    )

    /** Control label / list row title: contract `Body` (15 sp) SemiBold. */
    val ControlLabel: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Body,
        fontWeight = FontWeight.SemiBold,
        lineHeight = 20.sp,
    )

    /** Form value / trailing text: contract `Body` (15 sp) Medium. */
    val Value: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Body,
        fontWeight = FontWeight.Medium,
        lineHeight = 20.sp,
    )

    /** Button label: contract `Body` (15 sp) SemiBold. */
    val Button: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Body,
        fontWeight = FontWeight.SemiBold,
        lineHeight = 19.sp,
    )

    /** Subhead / compact control: contract `Callout` (14 sp) SemiBold. */
    val Subhead: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Callout,
        fontWeight = FontWeight.SemiBold,
        lineHeight = 19.sp,
    )

    /** Secondary caption / footnote: contract `Footnote` (12 sp) Medium. */
    val Footnote: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Footnote,
        fontWeight = FontWeight.Medium,
        lineHeight = 17.sp,
    )

    /** Caption: contract `Caption1` (11 sp) Medium. */
    val Caption: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Caption1,
        fontWeight = FontWeight.Medium,
        lineHeight = 15.sp,
    )

    /** Tab label: contract `Caption1` (11 sp) SemiBold. */
    val TabLabel: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Caption1,
        fontWeight = FontWeight.SemiBold,
        lineHeight = 14.sp,
    )

    /** Numeric / badge glyph: contract `Caption2` (10 sp) Bold. */
    val Badge: TextStyle = TextStyle(
        fontSize = DesignContract.Typography.Caption2,
        fontWeight = FontWeight.Bold,
        lineHeight = 13.sp,
    )

    val LargeTitleSize: TextUnit = DesignContract.Typography.LargeTitle
    val TitleSize: TextUnit = DesignContract.Typography.Title2
    val SectionSize: TextUnit = DesignContract.Typography.Title3
    val BodySize: TextUnit = DesignContract.Typography.Body
    val CaptionSize: TextUnit = DesignContract.Typography.Caption1
}

/**
 * SwiftUI 27 icon metrics: bigger glyphs inside unchanged (or larger) touch targets.
 */
object GlassIconSize {

    /** Icons placed in the top bar / toolbar capsules. */
    val Toolbar: Dp = 22.dp

    /** Leading (or trailing) icon of a list row or form row. */
    val ListRow: Dp = 24.dp

    /** Large icon button, empty state, hero illustration. */
    val Large: Dp = 30.dp

    /** Inline glyph paired with body text (chevrons, inline badges). */
    val Inline: Dp = 16.dp

    /** Tab bar / navigation bar glyph. */
    val Navigation: Dp = 26.dp

    /** Minimum tappable edge of every interactive control. */
    val TouchTarget: Dp = 48.dp

    /** Compact tappable edge for inline icon buttons inside dense rows. */
    val CompactTouchTarget: Dp = 44.dp
}

/**
 * Solid-surface helpers for embedded content panels. These are theme-token lookups only — no
 * backdrop sampling, blur, refraction, or specular highlight is involved.
 */
object GlassSolidSurface {

    /** Opaque card background for content panels (light `#FFFFFF` / dark `#1B1C20`). */
    @Composable
    @ReadOnlyComposable
    fun cardBackground(): Color = LiquidGlassTokens.cardBackground(isGlassDarkTheme())

    /** Hairline card outline for content panels. */
    @Composable
    @ReadOnlyComposable
    fun cardBorder(): Color = LiquidGlassTokens.cardBorder(isGlassDarkTheme())

    /** Slightly recessed solid surface for a panel nested inside a card (e.g. inline editors). */
    @Composable
    @ReadOnlyComposable
    fun nestedBackground(): Color = if (isGlassDarkTheme()) Color(0xFF232428) else Color(0xFFF5F5F7)

    /** Hairline used for dividers and nested outlines. */
    @Composable
    @ReadOnlyComposable
    fun hairline(): Color = LiquidGlassTokens.hairline(isGlassDarkTheme())
}

/**
 * Ink for text drawn directly on floating glass chrome / modal surfaces.
 *
 * Dark floating glass uses deep translucent charcoal (`#262629`), where crisp light ink (`#F5F5F7`)
 * achieves > 13:1 contrast and matches SwiftUI 27 dark mode aesthetics.
 */
@Composable
@ReadOnlyComposable
fun glassOnChromeInk(isDark: Boolean = isGlassDarkTheme()): Color =
    LiquidGlassTokens.primaryInk(isDark)

/** Secondary variant of [glassOnChromeInk] for captions/messages on floating glass. */
@Composable
@ReadOnlyComposable
fun glassOnChromeSecondaryInk(isDark: Boolean = isGlassDarkTheme()): Color =
    LiquidGlassTokens.secondaryInk(isDark)

/**
 * SwiftUI 27 top bar: frosted chrome bar with a **centered, large, bold inline title** flanked by
 * symmetric leading/trailing slots.
 *
 * The bar itself stays Liquid Glass (it is chrome floating above the solid page content). Embedded
 * content panels below it use [GlassSurfaceStyle.Solid].
 *
 * **Top bar slot contract**
 * - The `leading` slot is reserved for **navigation chrome**: the round glass back button on
 *   secondary (pushed) pages, or a menu button on a root page that owns a sidebar. Pass [onBack]
 *   and the canonical [GlassTopBarBackButton] is rendered for you.
 * - Root pages leave `leading` empty so the centered title stands alone.
 * - Never place global settings or a light/dark theme switch in the top bar. Theme mode
 *   (follow system / light / dark) belongs in the **Settings page content** (for example a
 *   [GlassSegmentedPicker] inside a [GlassFormSection]); the top bar's leading slot is too
 *   valuable for navigation and a theme toggle there is an anti-pattern.
 *
 * @param title Inline title text; may be blank while the page's own large title is on screen.
 * @param titleAlignment Defaults to [GlassTopBarTitleAlignment.Center].
 * @param titleStyle Defaults to [GlassType.TopBarTitle] (22 sp Bold).
 * @param titleAlpha Per-frame title opacity (e.g. fades in once the large title scrolls away).
 * @param applyDefaultInsets Adds status-bar top padding; pass `false` when the host already applies
 *   safe-area padding through `contentPadding`.
 * @param leading Leading navigation chrome slot (back button, menu button). Reserved for
 *   navigation only — never a theme switch or global settings. Prefer [onBack] for back chrome.
 * @param trailing Trailing slot (actions, overflow menu).
 * @param onBack When non-null, renders the canonical round glass back chrome
 *   ([GlassTopBarBackButton]) in the leading slot before any extra [leading] content. Secondary
 *   pages pass their back handler here; root pages leave it `null`.
 * @param backContentDescription Accessibility label for the automatic back button.
 */
@Composable
fun GlassTopBar(
    title: String,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassSceneBackdrop.current,
    showDivider: Boolean = true,
    blurRadius: Float = 22f,
    titleAlignment: GlassTopBarTitleAlignment = GlassTopBarTitleAlignment.Center,
    titleStyle: TextStyle = GlassType.TopBarTitle,
    titleColor: Color = LiquidGlassTokens.primaryInk(isGlassDarkTheme()),
    titleAlpha: () -> Float = { 1f },
    applyDefaultInsets: Boolean = true,
    contentPadding: PaddingValues = PaddingValues(horizontal = 12.dp, vertical = 8.dp),
    leading: (@Composable RowScope.() -> Unit)? = null,
    trailing: (@Composable RowScope.() -> Unit)? = null,
    onBack: (() -> Unit)? = null,
    backContentDescription: String = GlassTopBarDefaults.BackContentDescription,
) {
    val resolvedLeading: (@Composable RowScope.() -> Unit)? = if (onBack != null || leading != null) {
        {
            if (onBack != null) {
                GlassTopBarBackButton(
                    onClick = onBack,
                    contentDescription = backContentDescription,
                    tint = titleColor,
                )
            }
            leading?.invoke(this)
        }
    } else {
        null
    }
    GlassTopBlurBar(
        modifier = modifier.fillMaxWidth(),
        backdrop = backdrop,
        blurRadius = blurRadius,
        showDivider = showDivider,
    ) {
        val insetModifier = if (applyDefaultInsets) {
            Modifier.windowInsetsPadding(WindowInsets.statusBars.only(WindowInsetsSides.Top))
        } else {
            Modifier
        }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .then(insetModifier)
                .padding(contentPadding),
        ) {
            if (titleAlignment == GlassTopBarTitleAlignment.Center) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(min = GlassIconSize.TouchTarget),
                    contentAlignment = Alignment.Center,
                ) {
                    if (resolvedLeading != null) {
                        Row(
                            modifier = Modifier.align(Alignment.CenterStart),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            content = resolvedLeading,
                        )
                    }
                    Text(
                        text = title,
                        style = titleStyle,
                        color = titleColor,
                        textAlign = TextAlign.Center,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = GlassIconSize.TouchTarget + 12.dp)
                            .graphicsLayer { alpha = titleAlpha().coerceIn(0f, 1f) },
                    )
                    if (trailing != null) {
                        Row(
                            modifier = Modifier.align(Alignment.CenterEnd),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            content = trailing,
                        )
                    }
                }
            } else {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(min = GlassIconSize.TouchTarget),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    resolvedLeading?.invoke(this)
                    Text(
                        text = title,
                        style = titleStyle,
                        color = titleColor,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier
                            .weight(1f)
                            .graphicsLayer { alpha = titleAlpha().coerceIn(0f, 1f) },
                    )
                    if (trailing != null) trailing()
                }
            }
        }
    }
}

/** Defaults for [GlassTopBar] and its canonical navigation chrome. */
object GlassTopBarDefaults {

    /** Default accessibility label of the automatic back button ([GlassTopBarBackButton]). */
    const val BackContentDescription: String = "Back"
}

/**
 * Canonical back chrome for the leading slot of [GlassTopBar]: a round Liquid Glass icon button
 * with the chevron-back glyph and the standard `48 dp` touch target.
 *
 * Use it on every secondary (pushed) page — either implicitly through `GlassTopBar(onBack = ...)`
 * or directly when a page composes its own top bar with `AdaptiveTopAppBar(onBack = ...)`.
 * Root pages show no back button, and the leading slot must never be replaced by a theme
 * (light/dark) switch; theme mode lives in the Settings page content.
 *
 * @param onClick Invoked when the back chrome is activated (usually `navigator.pop()`).
 * @param modifier Modifier applied to the button.
 * @param contentDescription Accessibility label; localize it (for example "返回").
 * @param tint Glyph tint; defaults to the top bar's primary ink for the current polarity.
 */
@Composable
fun GlassTopBarBackButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    contentDescription: String = GlassTopBarDefaults.BackContentDescription,
    tint: Color = LiquidGlassTokens.primaryInk(isGlassDarkTheme()),
) {
    val layoutDirection = androidx.compose.ui.platform.LocalLayoutDirection.current
    GlassIconButton(
        onClick = onClick,
        modifier = modifier,
        contentDescription = contentDescription,
        size = GlassIconSize.TouchTarget,
    ) {
        Icon(
            painter = rememberSymbolPainter(GlassIcons.Symbol.ChevronBackward),
            contentDescription = null,
            tint = tint,
            modifier = Modifier
                .size(GlassIconSize.Toolbar)
                .graphicsLayer {
                    if (layoutDirection == androidx.compose.ui.unit.LayoutDirection.Rtl) scaleX = -1f
                },
        )
    }
}
