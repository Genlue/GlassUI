// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.material.DesignContract
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.darkColorScheme
import top.yukonga.glassui.kmp.theme.lightColorScheme
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/**
 * Guards the Android SwiftUI 27 design language: embedded content panels stay solid (glass is
 * chrome-only), and typography / icons / top-bar titles follow the large-bold-centered scale.
 */
@OptIn(ExperimentalTestApi::class)
class GlassDesignLanguageTest {

    @Test
    fun glassCardDefaultsToOpaqueSolidCardSurface() = runComposeUiTest {
        val dark = mutableStateOf(false)
        setContent {
            GlassTheme(colors = if (dark.value) darkColorScheme() else lightColorScheme()) {
                GlassUITheme(isDark = dark.value) {
                    Box(Modifier.size(320.dp).background(Color(0xFFFF0000))) {
                        GlassCard(Modifier.fillMaxWidth().height(120.dp).testTag("card")) {}
                    }
                }
            }
        }
        waitForIdle()
        val lightPx = onNodeWithTag("card").captureToImage().toPixelMap()
        assertColorNear(Color.White, lightPx[lightPx.width / 2, lightPx.height / 2], 0.01f)

        runOnIdle { dark.value = true }
        waitForIdle()
        val darkPx = onNodeWithTag("card").captureToImage().toPixelMap()
        assertColorNear(LiquidGlassTokens.DarkCardBg, darkPx[darkPx.width / 2, darkPx.height / 2], 0.01f)
    }

    @Test
    fun embeddedGroupBoxAndFormSectionAreSolidNotTranslucent() = runComposeUiTest {
        setContent {
            GlassTheme(colors = darkColorScheme()) {
                GlassUITheme(isDark = true) {
                    Column(
                        modifier = Modifier.size(360.dp, 480.dp).background(Color(0xFFFF0000)),
                    ) {
                        GlassFormSection(modifier = Modifier.testTag("form")) {
                            Text("内容")
                        }
                        GlassGroupBox(
                            label = "分组",
                            modifier = Modifier.testTag("group").align(Alignment.CenterHorizontally),
                        ) {
                            Text("字段")
                        }
                    }
                }
            }
        }
        waitForIdle()
        val formPx = onNodeWithTag("form").captureToImage().toPixelMap()
        val formSample = formPx[formPx.width / 2, formPx.height - 8]
        assertColorNear(LiquidGlassTokens.DarkCardBg, formSample, 0.01f)
        assertTrue(formSample.red < 0.2f, "Form section must not let red backdrop bleed through: $formSample")
    }

    @Test
    fun inspectorDefaultsToSolidPanel() = runComposeUiTest {
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    Box(Modifier.size(260.dp, 320.dp).background(Color(0xFFFF0000))) {
                        GlassInspector(
                            modifier = Modifier.fillMaxSize().testTag("inspector"),
                            backdrop = null,
                        ) {}
                    }
                }
            }
        }
        waitForIdle()
        val px = onNodeWithTag("inspector").captureToImage().toPixelMap()
        val sample = px[px.width / 2, px.height / 2]
        assertColorNear(Color.White, sample, 0.01f)
    }

    @Test
    fun topBarTitleIsHorizontallyCenteredBetweenSymmetricSlots() = runComposeUiTest {
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    Box(Modifier.size(360.dp, 120.dp).testTag("bar")) {
                        GlassTopBar(
                            title = "组件",
                            backdrop = null,
                            showDivider = false,
                            applyDefaultInsets = false,
                            leading = { Box(Modifier.size(48.dp)) },
                            trailing = { Box(Modifier.size(48.dp)) },
                        )
                    }
                }
            }
        }
        waitForIdle()
        val root = onNodeWithTag("bar").fetchSemanticsNode().boundsInRoot
        val title = onNodeWithText("组件").fetchSemanticsNode().boundsInRoot
        val rootCenter = (root.left + root.right) / 2f
        val titleCenter = (title.left + title.right) / 2f
        assertTrue(
            abs(titleCenter - rootCenter) < 1.5f,
            "Top bar title must be horizontally centered: titleCenter=$titleCenter rootCenter=$rootCenter",
        )
    }

    @Test
    fun topBarLeadingSlotRendersBackChromeOnlyWhenOnBackIsProvided() = runComposeUiTest {
        val hasBack = mutableStateOf(true)
        var backClicks = 0
        setContent {
            GlassTheme(colors = lightColorScheme()) {
                GlassUITheme(isDark = false) {
                    Box(Modifier.size(360.dp, 120.dp).background(Color(0xFFFF0000)).testTag("bar")) {
                        GlassTopBar(
                            title = "设置",
                            backdrop = null,
                            showDivider = false,
                            applyDefaultInsets = false,
                            onBack = if (hasBack.value) ({ backClicks++ }) else null,
                            trailing = { Box(Modifier.size(48.dp)) },
                        )
                    }
                }
            }
        }
        waitForIdle()
        val back = onNodeWithContentDescription("Back").fetchSemanticsNode().boundsInRoot
        val title = onNodeWithText("设置").fetchSemanticsNode().boundsInRoot
        assertTrue(back.left < title.left, "Back chrome must sit in the leading slot before the centered title")
        onNodeWithContentDescription("Back").performClick()
        assertEquals(1, backClicks, "Back chrome must invoke onBack")

        // Root page: no onBack → no back chrome in the leading slot, title stays centered.
        runOnIdle { hasBack.value = false }
        waitForIdle()
        onNodeWithContentDescription("Back").assertDoesNotExist()
        val rootTitle = onNodeWithText("设置").fetchSemanticsNode().boundsInRoot
        val root = onNodeWithTag("bar").fetchSemanticsNode().boundsInRoot
        assertTrue(
            abs((rootTitle.left + rootTitle.right) / 2f - (root.left + root.right) / 2f) < 2f,
            "Root top bar keeps a centered title with no leading controls",
        )
    }

    @Test
    fun typographyAndIconTokensMatchSwiftUI27Scale() {
        assertEquals(DesignContract.Typography.LargeTitle, GlassType.LargeTitle.fontSize)
        assertEquals(FontWeight.ExtraBold, GlassType.LargeTitle.fontWeight)
        assertEquals(DesignContract.Typography.Title3, GlassType.SectionHeader.fontSize)
        assertEquals(FontWeight.Bold, GlassType.SectionHeader.fontWeight)
        assertEquals(DesignContract.Typography.Body, GlassType.Body.fontSize)
        assertEquals(FontWeight.SemiBold, GlassType.ControlLabel.fontWeight)
        assertEquals(DesignContract.Typography.Title3, GlassType.TopBarTitle.fontSize)
        assertEquals(FontWeight.Bold, GlassType.TopBarTitle.fontWeight)
        assertEquals(DesignContract.Typography.Caption1, GlassType.Caption.fontSize)

        assertTrue(GlassIconSize.Toolbar >= 22.dp, "Toolbar icons must be at least 22dp")
        assertTrue(GlassIconSize.ListRow >= 24.dp, "List row leading icons must be at least 24dp")
        assertTrue(GlassIconSize.Large >= 28.dp, "Large icon buttons / empty state icons must be 28-32dp")
        assertTrue(GlassIconSize.TouchTarget >= 44.dp, "Touch targets must stay at least 44dp")
    }

    @Test
    fun inkColorsMeetContrastOnSolidPanelsAndGreyGlass() {
        fun contrast(fg: Color, bg: Color): Float {
            val a = maxOf(fg.luminance(), bg.luminance())
            val b = minOf(fg.luminance(), bg.luminance())
            return (a + 0.05f) / (b + 0.05f)
        }
        val darkCard = LiquidGlassTokens.DarkCardBg
        val lightCard = LiquidGlassTokens.LightCardBg
        val darkCharcoalGlass = Color(0xFF262629)

        assertTrue(contrast(LiquidGlassTokens.primaryInk(false), lightCard) >= 4.5f, "Light primary ink on solid card")
        assertTrue(contrast(LiquidGlassTokens.primaryInk(true), darkCard) >= 4.5f, "Dark primary ink on solid card")
        val darkSecondaryOnCard = LiquidGlassTokens.secondaryInk(true).compositeOver(darkCard)
        assertTrue(contrast(darkSecondaryOnCard, darkCard) >= 4.5f, "Dark secondary ink on solid card")
        assertTrue(contrast(LiquidGlassTokens.primaryInk(true), darkCharcoalGlass) >= 4.5f, "Light ink on dark charcoal glass")
        assertTrue(
            contrast(LiquidGlassTokens.primaryInk(true), darkCharcoalGlass) > contrast(Color(0xFF111114), darkCharcoalGlass),
            "Near-white ink must beat near-black ink on dark charcoal glass",
        )
        val chromeSecondary = LiquidGlassTokens.secondaryInk(true).compositeOver(darkCharcoalGlass)
        assertTrue(contrast(chromeSecondary, darkCharcoalGlass) >= 4.5f, "Chrome secondary ink on dark charcoal glass")
    }

    @Test
    fun themeTextStylesAreLargeAndBold() {
        val styles = top.yukonga.glassui.kmp.theme.defaultTextStyles()
        assertEquals(34.sp, styles.title1.fontSize)
        assertEquals(FontWeight.ExtraBold, styles.title1.fontWeight)
        assertEquals(FontWeight.Bold, styles.headline1.fontWeight)
        assertEquals(FontWeight.SemiBold, styles.main.fontWeight)
        assertEquals(FontWeight.Bold, styles.button.fontWeight)
    }
}
