// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassFormSection
import top.yukonga.glassui.kmp.glass.GlassScene
import top.yukonga.glassui.kmp.glass.GlassSectionHeader
import top.yukonga.glassui.kmp.glass.GlassTopBlurBar
import top.yukonga.glassui.kmp.glass.isGlassDarkTheme
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.LiquidSquircleShape
import top.yukonga.glassui.kmp.squircle.squircleBorder
import top.yukonga.glassui.kmp.theme.Colors
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.theme.darkColorScheme
import top.yukonga.glassui.kmp.theme.lightColorScheme

private val CamelCaseRegex = Regex("([A-Z])")
private val ColorBlockShape = LiquidSquircleShape(12.dp)
private val LightScheme = lightColorScheme()
private val DarkScheme = darkColorScheme()

@Immutable
private data class ColorBlockData(
    val name: String,
    val color: Color,
    val ink: Color,
)

@Composable
fun ColorPage(padding: PaddingValues) {
    val isDark = isGlassDarkTheme()
    val pageBg = LiquidGlassTokens.pageBackground(isDark)
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)

    val backdrop = rememberLayerBackdrop()
    val listState = rememberLazyListState()
    val currentColors = GlassTheme.colorScheme
    val currentRows = remember(currentColors) { buildColorRows(currentColors) }
    val lightRows = remember { buildColorRows(LightScheme) }
    val darkRows = remember { buildColorRows(DarkScheme) }

    val scrolled by remember {
        derivedStateOf { listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 8 }
    }
    val scrolledPastTitle by remember {
        derivedStateOf { listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 72 }
    }

    GlassScene(
        backdrop = backdrop,
        modifier = Modifier.fillMaxSize().background(pageBg),
        pageContent = {
            LazyColumn(
                state = listState,
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(
                    top = padding.calculateTopPadding() + 64.dp,
                    bottom = padding.calculateBottomPadding() + 28.dp,
                    start = 16.dp,
                    end = 16.dp,
                ),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                item(key = "large_title") {
                    Column(modifier = Modifier.padding(horizontal = 4.dp, vertical = 4.dp)) {
                        Text("色彩", fontSize = 32.sp, fontWeight = FontWeight.Bold, color = ink)
                        Text("系统语义色板与明暗对比度预览", fontSize = 13.sp, color = muted)
                    }
                }

                item(key = "current_title") { GlassSectionHeader("当前主题色彩") }
                item(key = "current_card") {
                    PaletteCard(rows = currentRows)
                }

                item(key = "light_title") { GlassSectionHeader("浅色主题色彩") }
                item(key = "light_card") {
                    PaletteCard(rows = lightRows)
                }

                item(key = "dark_title") { GlassSectionHeader("深色主题色彩") }
                item(key = "dark_card") {
                    PaletteCard(rows = darkRows)
                }
            }
        },
        overlayContent = {
            GlassTopBlurBar(
                backdrop = backdrop,
                modifier = Modifier.align(Alignment.TopCenter),
                blurRadius = 22f,
                showDivider = scrolled,
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = padding.calculateTopPadding() + 14.dp, bottom = 14.dp, start = 20.dp, end = 20.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = if (scrolledPastTitle) "色彩" else "",
                        fontSize = 17.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = ink,
                    )
                }
            }
        },
    )
}

@Composable
private fun PaletteCard(rows: List<List<ColorBlockData>>) {
    GlassFormSection(cornerRadius = 22.dp) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            rows.forEach { row ->
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    row.forEach { block ->
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .height(72.dp)
                                .clip(ColorBlockShape)
                                .background(block.color)
                                .squircleBorder(0.6.dp, Color.Gray.copy(alpha = 0.25f), 12.dp)
                                .padding(6.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = block.name,
                                style = GlassTheme.textStyles.footnote2,
                                color = block.ink,
                                textAlign = TextAlign.Center,
                            )
                        }
                    }
                    repeat((2 - row.size).coerceAtLeast(0)) {
                        Spacer(Modifier.weight(1f))
                    }
                }
            }
        }
    }
}

private fun formatName(raw: String): String = raw.replace(CamelCaseRegex, " $1").trim()

private fun inkFor(color: Color): Color = if (color.luminance() > 0.52f) Color(0xFF111114) else Color.White

private fun buildColorRows(colors: Colors): List<List<ColorBlockData>> {
    val items = listOf(
        "primary" to colors.primary,
        "onPrimary" to colors.onPrimary,
        "primaryVariant" to colors.primaryVariant,
        "primaryContainer" to colors.primaryContainer,
        "onPrimaryContainer" to colors.onPrimaryContainer,
        "secondary" to colors.secondary,
        "onSecondary" to colors.onSecondary,
        "secondaryContainer" to colors.secondaryContainer,
        "onSecondaryContainer" to colors.onSecondaryContainer,
        "tertiaryContainer" to colors.tertiaryContainer,
        "onTertiaryContainer" to colors.onTertiaryContainer,
        "background" to colors.background,
        "onBackground" to colors.onBackground,
        "surface" to colors.surface,
        "onSurface" to colors.onSurface,
        "surfaceVariant" to colors.surfaceVariant,
        "surfaceContainer" to colors.surfaceContainer,
        "surfaceContainerHigh" to colors.surfaceContainerHigh,
        "outline" to colors.outline,
        "dividerLine" to colors.dividerLine,
    ).map { (name, color) ->
        ColorBlockData(formatName(name), color, inkFor(color))
    }
    return items.chunked(2)
}
