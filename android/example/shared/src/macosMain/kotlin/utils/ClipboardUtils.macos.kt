// Copyright 2027, GlassUI contributors
// SPDX-License-Identifier: Apache-2.0

package utils

import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.platform.ClipEntry

@OptIn(ExperimentalComposeUiApi::class)
actual fun textClipEntry(text: String): ClipEntry = ClipEntry.withPlainText(text)
