// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.computedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.constrainHeight
import androidx.compose.ui.unit.constrainWidth
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import component.effect.BgEffectBackground
import misc.VersionInfo
import navigation.Route
import org.jetbrains.compose.resources.painterResource
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.glass.GlassCard
import top.yukonga.glassui.kmp.glass.GlassDivider
import top.yukonga.glassui.kmp.glass.GlassLabeledContent
import top.yukonga.glassui.kmp.glass.GlassListRow
import top.yukonga.glassui.kmp.glass.GlassPicker
import top.yukonga.glassui.kmp.glass.GlassScene
import top.yukonga.glassui.kmp.glass.GlassSheetDetent
import top.yukonga.glassui.kmp.glass.GlassToggle
import top.yukonga.glassui.kmp.glass.GlassTopBar
import top.yukonga.glassui.kmp.glass.glassSheet
import top.yukonga.glassui.kmp.glass.isGlassDarkTheme
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import top.yukonga.glassui.kmp.material.isRuntimeShaderSupported
import top.yukonga.glassui.kmp.nav.transition.NavTransitionCorners
import top.yukonga.glassui.kmp.nav.transition.navTransitionSource
import top.yukonga.glassui.kmp.shared.generated.resources.Res
import top.yukonga.glassui.kmp.shared.generated.resources.ic_launcher
import top.yukonga.glassui.kmp.squircle.squircleSurface
import top.yukonga.glassui.kmp.theme.GlassTheme

@Composable
fun AboutPage(
    padding: PaddingValues,
) {
    val isDark = isGlassDarkTheme()
    val pageBg = LiquidGlassTokens.pageBackground(isDark)
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val muted = LiquidGlassTokens.secondaryInk(isDark)
    val navigator = LocalNavigator.current
    val uriHandler = LocalUriHandler.current
    val shaderSupported = isRuntimeShaderSupported()
    val lazyListState = rememberLazyListState()

    var isOs3Effect by remember { mutableStateOf(true) }
    var showTextureSet by remember { mutableStateOf(false) }
    var dynamicBackground by remember { mutableStateOf(shaderSupported) }
    var isFullScreenBackground by remember { mutableStateOf(true) }
    val logoHeightPx = remember { mutableIntStateOf(0) }

    val scrollProgress by remember {
        computedStateOf {
            when {
                lazyListState.firstVisibleItemIndex > 0 -> 1f
                else -> {
                    val spacer = lazyListState.layoutInfo.visibleItemsInfo.firstOrNull { it.key == "logoSpacer" }
                    if (spacer != null && spacer.size > 0) {
                        (lazyListState.firstVisibleItemScrollOffset.toFloat() / spacer.size).coerceIn(0f, 1f)
                    } else {
                        0f
                    }
                }
            }
        }
    }
    val showTitle by remember { computedStateOf { scrollProgress >= 0.45f } }
    val titleAlpha by animateFloatAsState(
        targetValue = if (showTitle) 1f else 0f,
        animationSpec = tween(durationMillis = 200),
    )

    GlassScene(
        modifier = Modifier.fillMaxSize().background(pageBg),
        pageContent = {
            BgEffectBackground(
                dynamicBackground = dynamicBackground,
                isOs3Effect = isOs3Effect,
                isFullSize = isFullScreenBackground,
                modifier = Modifier
                    .fillMaxSize()
                    .glassSheet(
                        visible = shaderSupported && showTextureSet,
                        onDismissRequest = { showTextureSet = false },
                        title = "背景效果",
                        detent = GlassSheetDetent.Medium,
                        doneLabel = "完成",
                    ) {
                        GlassCard(cornerRadius = 20.dp, insideMargin = PaddingValues(horizontal = 16.dp, vertical = 6.dp)) {
                            val effectVariantOptions = listOf("OS2", "OS3")
                            GlassLabeledContent(label = "效果样式") {
                                GlassPicker(
                                    options = effectVariantOptions,
                                    selectedIndex = if (isOs3Effect) 1 else 0,
                                    onSelect = { isOs3Effect = (it == 1) },
                                )
                            }
                            GlassDivider()
                            GlassLabeledContent(label = "动态背景") {
                                GlassToggle(
                                    checked = dynamicBackground,
                                    onCheckedChange = { dynamicBackground = it },
                                )
                            }
                            GlassDivider()
                            GlassLabeledContent(label = "全屏背景") {
                                GlassToggle(
                                    checked = isFullScreenBackground,
                                    onCheckedChange = { isFullScreenBackground = it },
                                )
                            }
                        }
                    },
                alpha = { 1f - scrollProgress },
            ) {
                Layout(
                    modifier = Modifier.fillMaxSize(),
                    content = {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(
                                    top = padding.calculateTopPadding() + 92.dp,
                                    start = 16.dp,
                                    end = 16.dp,
                                ),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            Box(
                                contentAlignment = Alignment.Center,
                                modifier = Modifier
                                    .size(88.dp)
                                    .graphicsLayer {
                                        val iconProgress = ((scrollProgress - 0.35f) / 0.15f).coerceIn(0f, 1f)
                                        alpha = 1f - iconProgress
                                        scaleX = 1f - (iconProgress * 0.05f)
                                        scaleY = 1f - (iconProgress * 0.05f)
                                    }
                                    .squircleSurface(Color.White, cornerRadius = 24.dp),
                            ) {
                                Image(
                                    modifier = Modifier.size(74.dp),
                                    painter = painterResource(Res.drawable.ic_launcher),
                                    contentDescription = null,
                                )
                            }
                            Text(
                                modifier = Modifier
                                    .padding(top = 12.dp, bottom = 5.dp)
                                    .graphicsLayer {
                                        val projectNameProgress = ((scrollProgress - 0.20f) / 0.15f).coerceIn(0f, 1f)
                                        alpha = 1f - projectNameProgress
                                        scaleX = 1f - (projectNameProgress * 0.05f)
                                        scaleY = 1f - (projectNameProgress * 0.05f)
                                    },
                                text = "GlassUI for Compose",
                                color = ink,
                                fontWeight = FontWeight.Bold,
                                fontSize = 35.sp,
                            )
                            Text(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .graphicsLayer {
                                        val versionCodeProgress = ((scrollProgress - 0.05f) / 0.15f).coerceIn(0f, 1f)
                                        alpha = 1f - versionCodeProgress
                                        scaleX = 1f - (versionCodeProgress * 0.05f)
                                        scaleY = 1f - (versionCodeProgress * 0.05f)
                                    },
                                color = muted,
                                text = "v${VersionInfo.VERSION_NAME} (${VersionInfo.VERSION_CODE})",
                                fontSize = 14.sp,
                                textAlign = TextAlign.Center,
                            )
                        }

                        LazyColumn(
                            state = lazyListState,
                            modifier = Modifier.fillMaxSize(),
                            contentPadding = PaddingValues(
                                top = padding.calculateTopPadding() + 56.dp,
                                bottom = padding.calculateBottomPadding() + 24.dp,
                                start = 16.dp,
                                end = 16.dp,
                            ),
                            verticalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            item(key = "logoSpacer") {
                                Box(
                                    Modifier
                                        .fillMaxWidth()
                                        .layout { measurable, constraints ->
                                            val totalHeight = (
                                                logoHeightPx.intValue -
                                                    padding.calculateTopPadding().roundToPx() +
                                                    48.dp.roundToPx()
                                                ).coerceAtLeast(0)
                                            val placeable = measurable.measure(
                                                constraints.copy(minHeight = totalHeight, maxHeight = totalHeight),
                                            )
                                            layout(placeable.width, placeable.height) {
                                                placeable.place(0, 0)
                                            }
                                        }
                                        .then(
                                            if (shaderSupported) {
                                                Modifier.pointerInput(Unit) {
                                                    detectTapGestures { showTextureSet = true }
                                                }
                                            } else {
                                                Modifier
                                            },
                                        ),
                                )
                            }

                            item(key = "links") {
                                GlassCard(cornerRadius = 20.dp, insideMargin = PaddingValues(horizontal = 16.dp, vertical = 4.dp)) {
                                    GlassListRow(
                                        title = "查看源代码",
                                        trailingText = "GitHub",
                                        onClick = { uriHandler.openUri("https://github.com/Genlue/GlassUI") },
                                    )
                                    GlassDivider()
                                    GlassListRow(
                                        title = "加入群组",
                                        trailingText = "Telegram",
                                        onClick = { uriHandler.openUri("https://t.me/YuKongA13579") },
                                    )
                                }
                            }

                            item(key = "legal") {
                                GlassCard(cornerRadius = 20.dp, insideMargin = PaddingValues(horizontal = 16.dp, vertical = 4.dp)) {
                                    GlassListRow(
                                        title = "开源协议",
                                        trailingText = "Apache-2.0",
                                        onClick = { uriHandler.openUri("https://www.apache.org/licenses/LICENSE-2.0.txt") },
                                    )
                                    GlassDivider()
                                    GlassListRow(
                                        title = "第三方许可",
                                        modifier = Modifier.navTransitionSource(
                                            Route.License,
                                            containerColor = GlassTheme.colorScheme.surfaceContainer,
                                            corners = NavTransitionCorners(0.dp, 0.dp, 16.dp, 16.dp),
                                            sourceKey = "license",
                                        ),
                                        onClick = { navigator.push(Route.License) },
                                    )
                                }
                            }

                            item { Spacer(modifier = Modifier.height(12.dp)) }
                        }
                    },
                ) { measurables, constraints ->
                    val relaxed = constraints.copy(minWidth = 0, minHeight = 0)
                    val logoPlaceable = measurables[0].measure(relaxed)
                    if (logoHeightPx.intValue != logoPlaceable.height) {
                        logoHeightPx.intValue = logoPlaceable.height
                    }
                    val listPlaceable = measurables[1].measure(relaxed)
                    val width = constraints.constrainWidth(maxOf(logoPlaceable.width, listPlaceable.width))
                    val height = constraints.constrainHeight(maxOf(logoPlaceable.height, listPlaceable.height))
                    layout(width, height) {
                        logoPlaceable.placeRelative(0, 0)
                        listPlaceable.placeRelative(0, 0)
                    }
                }
            }
        },
        overlayContent = {
            GlassTopBar(
                title = "关于",
                modifier = Modifier.align(Alignment.TopCenter),
                blurRadius = 22f,
                showDivider = scrollProgress >= 0.45f,
                titleAlpha = { titleAlpha },
                applyDefaultInsets = false,
                contentPadding = PaddingValues(
                    start = 12.dp,
                    end = 12.dp,
                    top = padding.calculateTopPadding() + 6.dp,
                    bottom = 8.dp,
                ),
                onBack = { navigator.pop() },
            )
        },
    )
}
