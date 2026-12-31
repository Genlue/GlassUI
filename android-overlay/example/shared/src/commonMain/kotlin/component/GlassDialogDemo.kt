// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package component

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.glass.GlassDialog
import top.yukonga.glassui.kmp.glass.GlassDialogButton
import top.yukonga.glassui.kmp.glass.GlassDialogButtonRole
import top.yukonga.glassui.kmp.glass.GlassDialogDefaults
import top.yukonga.glassui.kmp.glass.GlassTextField
import top.yukonga.glassui.kmp.material.LiquidGlass
import top.yukonga.glassui.kmp.theme.GlassTheme

@Composable
internal fun GlassDialogDemo(
    onDismissRequest: () -> Unit,
    show: Boolean,
    backdrop: Backdrop?,
    material: LiquidGlass = GlassDialogDefaults.material(),
    onDismissFinished: (() -> Unit)? = null,
) {
    GlassDialog(
        show = show,
        backdrop = backdrop,
        title = "Glass Dialog",
        summary = "Blurred background with the dialog's own three-layer material.",
        onDismissRequest = onDismissRequest,
        onDismissFinished = onDismissFinished,
        material = material,
    ) {
        var showNestedDialog by remember { mutableStateOf(false) }
        val dialogTextState = rememberTextFieldState()
        GlassTextField(
            state = dialogTextState,
            label = "Input something...",
            useLabelAsPlaceholder = true,
            modifier = Modifier.fillMaxWidth().padding(bottom = 12.dp),
        )
        GlassDialogButton(
            onClick = { showNestedDialog = true },
            modifier = Modifier.fillMaxWidth().padding(bottom = 12.dp),
        ) {
            Text(text = "Show Another Dialog", style = GlassTheme.textStyles.button)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            GlassDialogButton(
                onClick = onDismissRequest,
                modifier = Modifier.weight(1f),
            ) {
                Text(text = "Cancel", style = GlassTheme.textStyles.button)
            }
            GlassDialogButton(
                onClick = onDismissRequest,
                modifier = Modifier.weight(1f),
                role = GlassDialogButtonRole.Primary,
            ) {
                Text(text = "Confirm", style = GlassTheme.textStyles.button)
            }
        }
        GlassDialog(
            show = showNestedDialog,
            backdrop = backdrop,
            title = "Another Glass Dialog",
            summary = "Stacked over the first dialog.",
            onDismissRequest = { showNestedDialog = false },
            material = material,
        ) {
            GlassDialogButton(
                onClick = { showNestedDialog = false },
                modifier = Modifier.fillMaxWidth(),
                role = GlassDialogButtonRole.Primary,
            ) {
                Text(text = "Close", style = GlassTheme.textStyles.button)
            }
        }
    }
}
