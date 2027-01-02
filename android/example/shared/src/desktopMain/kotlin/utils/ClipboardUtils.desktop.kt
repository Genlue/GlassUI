// Copyright 2027, GlassUI contributors
// SPDX-License-Identifier: Apache-2.0

package utils

import androidx.compose.ui.platform.ClipEntry
import java.awt.datatransfer.StringSelection

actual fun textClipEntry(text: String): ClipEntry = ClipEntry(StringSelection(text))
