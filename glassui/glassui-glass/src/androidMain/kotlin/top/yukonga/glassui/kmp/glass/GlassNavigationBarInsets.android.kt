// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import top.yukonga.glassui.kmp.internal.InternalNavigationBarApi
import top.yukonga.glassui.kmp.internal.navigationBarBottomPadding

@OptIn(InternalNavigationBarApi::class)
@Composable
internal actual fun glassNavigationBarBottomPadding(enabled: Boolean): Modifier = navigationBarBottomPadding(enabled)
