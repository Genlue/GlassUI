// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.window.internal

import top.yukonga.glassui.kmp.window.GlassWindowBackgroundType

internal interface WindowStyler {
    fun updateIsResizable(value: Boolean)
    fun updateBackground(type: GlassWindowBackgroundType, isDarkTheme: Boolean)
}
