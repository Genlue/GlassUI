// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.window.platform.macos

import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.window.DialogWindowScope
import top.yukonga.glassui.kmp.window.GlassWindowProperties
import top.yukonga.glassui.kmp.window.LocalGlassWindowInfo
import top.yukonga.glassui.kmp.window.LocalIsHitTestInCaptionBarState
import top.yukonga.glassui.kmp.window.internal.ProvideWindowComponentFrame

@Composable
internal fun DialogWindowScope.MacOSGlassDialogWindowFrame(
    properties: GlassWindowProperties,
    content: @Composable DialogWindowScope.() -> Unit,
) {
    val isHitTestInCaptionBar = remember { mutableStateOf(false) }
    val windowInfo = remember(properties.captionBarHeight) {
        macOSGlassWindowInfo(properties.captionBarHeight)
    }
    val nativeCaptionBarHeight = macOSCaptionBarHeightInWindowCoordinates(
        window = window,
        captionBarHeight = windowInfo.captionBarHeight,
    )
    CompositionLocalProvider(
        LocalGlassWindowInfo provides windowInfo,
        LocalIsHitTestInCaptionBarState provides isHitTestInCaptionBar,
    ) {
        val styler = remember(window) {
            MacOSGlassWindowStyler(window)
        }

        DisposableEffect(styler) {
            onDispose(styler::dispose)
        }

        LaunchedEffect(properties.backgroundType, properties.backgroundIsDarkTheme) {
            styler.updateBackground(
                type = properties.backgroundType,
                isDarkTheme = properties.backgroundIsDarkTheme == true,
            )
        }

        LaunchedEffect(styler, window.isUndecorated, nativeCaptionBarHeight) {
            if (!window.isUndecorated) {
                styler.updateTitleBar(nativeCaptionBarHeight)
            }
        }

        if (properties.moveable) {
            MacOSCaptionBarDragHandler(
                onDrag = styler::performWindowDrag,
                onDoubleClick = null,
                window = window,
                captionBarHeightInWindowCoordinates = nativeCaptionBarHeight,
                isHitTestInCaptionBar = isHitTestInCaptionBar.value,
            )
        }

        ProvideWindowComponentFrame(WindowInsets(0, 0, 0, 0)) { content() }
    }
}
