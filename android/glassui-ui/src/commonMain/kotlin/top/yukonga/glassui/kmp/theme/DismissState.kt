// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.theme

import androidx.compose.runtime.staticCompositionLocalOf
import top.yukonga.glassui.kmp.overlay.OverlayBottomSheet
import top.yukonga.glassui.kmp.overlay.OverlayDialog
import top.yukonga.glassui.kmp.overlay.OverlayListPopup
import top.yukonga.glassui.kmp.window.WindowBottomSheet
import top.yukonga.glassui.kmp.window.WindowDialog
import top.yukonga.glassui.kmp.window.WindowListPopup

/**
 * CompositionLocal that provides a dismiss request function for overlay components.
 *
 * This is automatically provided by all overlay components ([OverlayDialog], [WindowDialog],
 * [OverlayBottomSheet], [WindowBottomSheet], [OverlayListPopup], [WindowListPopup]).
 *
 * Call the provided function to request dismissal from inside overlay content:
 * ```kotlin
 * val dismiss = LocalDismissState.current
 * Button(onClick = { dismiss?.invoke() }) { Text("Close") }
 * ```
 */
val LocalDismissState = staticCompositionLocalOf<(() -> Unit)?> { null }
