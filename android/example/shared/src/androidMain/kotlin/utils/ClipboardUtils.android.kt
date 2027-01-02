// Copyright 2027, GlassUI contributors
// SPDX-License-Identifier: Apache-2.0

package utils

import android.content.ClipData
import androidx.compose.ui.platform.ClipEntry

actual fun textClipEntry(text: String): ClipEntry = ClipEntry(ClipData.newPlainText("text", text))
