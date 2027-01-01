// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.layout.LazyLayoutCacheWindow
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import top.yukonga.glassui.kmp.glass.GlassCard
import top.yukonga.glassui.kmp.glass.GlassListRow
import top.yukonga.glassui.kmp.glass.GlassScene
import top.yukonga.glassui.kmp.glass.GlassTopBar
import top.yukonga.glassui.kmp.glass.isGlassDarkTheme
import top.yukonga.glassui.kmp.material.LiquidGlassTokens
import utils.Library
import utils.LocalAboutLibrariesJsonLoader
import utils.SimpleJsonParser
import utils.rememberAboutLibrariesJsonLoader

@Composable
fun LicensePage(
    padding: PaddingValues,
) {
    val isDark = isGlassDarkTheme()
    val pageBg = LiquidGlassTokens.pageBackground(isDark)
    val navigator = LocalNavigator.current
    val uriHandler = LocalUriHandler.current
    val lazyListState = rememberLazyListState()
    val scrolled by remember {
        derivedStateOf { lazyListState.firstVisibleItemIndex > 0 || lazyListState.firstVisibleItemScrollOffset > 8 }
    }

    val fallbackLoader = rememberAboutLibrariesJsonLoader()
    val loadAboutLibrariesJson = LocalAboutLibrariesJsonLoader.current ?: fallbackLoader
    val libraries by produceState<List<Library>?>(initialValue = null, loadAboutLibrariesJson) {
        try {
            val jsonString = loadAboutLibrariesJson()
            val libs = withContext(Dispatchers.Default) { SimpleJsonParser(jsonString).parseLibs() }
            value = libs.libraries
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            e.printStackTrace()
        }
    }

    GlassScene(
        modifier = Modifier.fillMaxSize().background(pageBg),
        pageContent = {
            LazyColumn(
                state = lazyListState,
                cacheWindow = remember { LazyLayoutCacheWindow(aheadFraction = 0.5f, behindFraction = 0.25f) },
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(
                    top = padding.calculateTopPadding() + 64.dp,
                    bottom = padding.calculateBottomPadding() + 24.dp,
                    start = 16.dp,
                    end = 16.dp,
                ),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                libraries?.let { libs ->
                    items(libs, key = { it.uniqueId }, contentType = { "license_item" }) { library ->
                        GlassCard(cornerRadius = 20.dp, insideMargin = PaddingValues(horizontal = 16.dp, vertical = 4.dp)) {
                            GlassListRow(
                                title = library.name,
                                subtitle = "${library.artifactVersion}, ${library.licenses.firstOrNull().orEmpty()}",
                                onClick = {
                                    library.website?.let { url -> uriHandler.openUri(url) }
                                },
                            )
                        }
                    }
                }
                item { Spacer(modifier = Modifier.height(12.dp)) }
            }
        },
        overlayContent = {
            GlassTopBar(
                title = "第三方许可",
                modifier = Modifier.align(Alignment.TopCenter),
                blurRadius = 22f,
                showDivider = scrolled,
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
