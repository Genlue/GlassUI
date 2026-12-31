// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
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
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.glass.GlassDivider
import top.yukonga.glassui.kmp.glass.GlassFormSection
import top.yukonga.glassui.kmp.glass.GlassScene
import top.yukonga.glassui.kmp.glass.GlassSectionHeader
import top.yukonga.glassui.kmp.glass.GlassTopBlurBar
import top.yukonga.glassui.kmp.glass.isGlassDarkTheme
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.theme.GlassTheme

@Immutable
private data class TextStyleEntry(
    val name: String,
    val style: TextStyle,
    val description: String,
)

private const val SAMPLE_TEXT_CN = "天地玄黄 宇宙洪荒"
private const val SAMPLE_TEXT_SUB = "液态玻璃排版示例"
private const val SAMPLE_TEXT_NUM = "0123456789 !@#$%&"

@Composable
fun TextStylePage(padding: PaddingValues) {
    val isDark = isGlassDarkTheme()
    val pageBg = LiquidGlassTokens.pageBackground(isDark)
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)

    val textStyles = GlassTheme.textStyles
    val styleEntries = remember(textStyles) {
        listOf(
            TextStyleEntry("title1", textStyles.title1, "32sp"),
            TextStyleEntry("title2", textStyles.title2, "24sp"),
            TextStyleEntry("title3", textStyles.title3, "20sp"),
            TextStyleEntry("title4", textStyles.title4, "18sp"),
            TextStyleEntry("headline1", textStyles.headline1, "17sp"),
            TextStyleEntry("headline2", textStyles.headline2, "16sp"),
            TextStyleEntry("subtitle", textStyles.subtitle, "14sp · 粗体"),
            TextStyleEntry("main", textStyles.main, "17sp"),
            TextStyleEntry("paragraph", textStyles.paragraph, "17sp · 行高 1.2"),
            TextStyleEntry("body1", textStyles.body1, "16sp"),
            TextStyleEntry("body2", textStyles.body2, "14sp"),
            TextStyleEntry("button", textStyles.button, "17sp"),
            TextStyleEntry("footnote1", textStyles.footnote1, "13sp"),
            TextStyleEntry("footnote2", textStyles.footnote2, "11sp"),
        )
    }

    val backdrop = rememberLayerBackdrop()
    val listState = rememberLazyListState()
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
                        Text("排版", fontSize = 32.sp, fontWeight = FontWeight.Bold, color = ink)
                        Text("字号阶梯、字重与行高规范", fontSize = 13.sp, color = muted)
                    }
                }
                item(key = "title_hdr") { GlassSectionHeader("标题样式") }
                item(key = "title_sec") { StyleSectionCard(styleEntries.subList(0, 4), ink, muted) }
                item(key = "headline_hdr") { GlassSectionHeader("小标题样式") }
                item(key = "headline_sec") { StyleSectionCard(styleEntries.subList(4, 6), ink, muted) }
                item(key = "body_hdr") { GlassSectionHeader("正文样式") }
                item(key = "body_sec") { StyleSectionCard(styleEntries.subList(6, 12), ink, muted) }
                item(key = "footnote_hdr") { GlassSectionHeader("注释样式") }
                item(key = "footnote_sec") { StyleSectionCard(styleEntries.subList(12, 14), ink, muted) }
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
                        text = if (scrolledPastTitle) "排版" else "",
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
private fun StyleSectionCard(
    entries: List<TextStyleEntry>,
    ink: androidx.compose.ui.graphics.Color,
    muted: androidx.compose.ui.graphics.Color,
) {
    GlassFormSection(cornerRadius = 22.dp) {
        Column {
            entries.forEachIndexed { idx, entry ->
                if (idx > 0) GlassDivider()
                Column(modifier = Modifier.fillMaxWidth().padding(vertical = 10.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(entry.name, style = GlassTheme.textStyles.subtitle, color = GlassTheme.colorScheme.primary)
                        Text(entry.description, style = GlassTheme.textStyles.footnote1, color = muted)
                    }
                    Spacer(Modifier.height(6.dp))
                    Text(SAMPLE_TEXT_CN, style = entry.style, color = ink)
                    Text(SAMPLE_TEXT_SUB, style = entry.style, color = ink)
                    Text(SAMPLE_TEXT_NUM, style = entry.style, color = muted)
                }
            }
        }
    }
}
