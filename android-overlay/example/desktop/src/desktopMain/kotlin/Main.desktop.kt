// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.WindowPlacement
import androidx.compose.ui.window.WindowPosition
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState
import dev.nucleusframework.darkmodedetector.isSystemInDarkMode
import org.jetbrains.compose.resources.painterResource
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.shared.generated.resources.Res
import top.yukonga.glassui.kmp.shared.generated.resources.icon
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.window.GlassCaptionBar
import top.yukonga.glassui.kmp.window.GlassWindow
import top.yukonga.glassui.kmp.window.GlassWindowBackgroundType
import top.yukonga.glassui.kmp.window.GlassWindowProperties
import top.yukonga.glassui.kmp.window.LocalGlassWindowInfo
import top.yukonga.glassui.kmp.window.LocalWindowState
import top.yukonga.glassui.kmp.window.WindowDraggableArea
import ui.AppTheme
import ui.keyColorFor

@OptIn(ExperimentalComposeUiApi::class)
fun main() = application {
    val state = rememberWindowState(
        size = DpSize(420.dp, 840.dp),
        position = WindowPosition.Aligned(Alignment.Center),
    )
    val isHotReloadMode = System.getProperty("app.mode") == "hot"
    var appState by remember { mutableStateOf(AppState()) }
    val updateAppState: ((AppState) -> AppState) -> Unit = remember {
        { transform -> appState = transform(appState) }
    }
    val systemIsDark = isSystemInDarkMode()

    AppTheme(
        colorMode = appState.colorMode,
        keyColor = keyColorFor(appState.seedIndex),
        isDark = systemIsDark,
    ) {
        val isDark = GlassTheme.colorScheme.surface.luminance() < 0.5f
        GlassWindow(
            state = state,
            onCloseRequest = ::exitApplication,
            alwaysOnTop = isHotReloadMode,
            title = "GlassUI",
            icon = painterResource(Res.drawable.icon),
            properties = GlassWindowProperties.default(
                minSize = DpSize(380.dp, 600.dp),
                captionButtonIsDarkTheme = isDark,
                backgroundIsDarkTheme = isDark,
                backgroundType = when {
                    GlassWindowBackgroundType.Vibrancy.isSupported() -> GlassWindowBackgroundType.Vibrancy
                    GlassWindowBackgroundType.Mica.isSupported() -> GlassWindowBackgroundType.Mica
                    else -> GlassWindowBackgroundType.None
                },
            ),
        ) {
            val isFullscreen = LocalWindowState.current.placement == WindowPlacement.Fullscreen
            val captionBarHeight = LocalGlassWindowInfo.current.captionBarHeight
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .background(GlassTheme.colorScheme.surface),
            ) {
                if (!isFullscreen && captionBarHeight > 0.dp) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(captionBarHeight)
                            .background(GlassTheme.colorScheme.surface),
                    ) {
                        WindowDraggableArea()
                        GlassCaptionBar {
                            Row(
                                modifier = Modifier.fillMaxSize(),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Spacer(Modifier.width(8.dp))
                                Image(
                                    painter = painterResource(Res.drawable.icon),
                                    contentDescription = "GlassUI",
                                    modifier = Modifier.size(18.dp),
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(
                                    text = "GlassUI",
                                    style = GlassTheme.textStyles.body2,
                                )
                            }
                        }
                    }
                }
                Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
                    App(
                        appState = appState,
                        onUpdateAppState = updateAppState,
                    )
                }
            }
        }
    }
}
