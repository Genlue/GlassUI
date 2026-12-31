// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package component

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.CardDefaults
import top.yukonga.glassui.kmp.basic.SmallTitle
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.glass.GlassDialog
import top.yukonga.glassui.kmp.glass.GlassDialogButton
import top.yukonga.glassui.kmp.glass.GlassDialogButtonRole
import top.yukonga.glassui.kmp.theme.GlassTheme
import top.yukonga.glassui.kmp.utils.PressFeedbackType

fun LazyListScope.cardSection(backdrop: Backdrop? = null) {
    item(key = "card") {
        SmallTitle(text = "卡片")
        Card(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp)
                .padding(bottom = 12.dp),
            colors = CardDefaults.defaultColors(
                color = GlassTheme.colorScheme.primaryVariant,
            ),
            insideMargin = PaddingValues(16.dp),
            pressFeedbackType = PressFeedbackType.None,
            showIndication = true,
        ) {
            Text(
                color = GlassTheme.colorScheme.onPrimaryVariant,
                text = "卡片",
                fontSize = 19.sp,
                fontWeight = FontWeight.SemiBold,
            )
            Text(
                color = GlassTheme.colorScheme.onPrimaryVariant,
                text = "ShowIndication: true",
                fontSize = 17.sp,
                fontWeight = FontWeight.Normal,
            )
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp)
                .padding(bottom = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Card(
                modifier = Modifier.weight(1f),
                insideMargin = PaddingValues(16.dp),
                pressFeedbackType = PressFeedbackType.Sink,
                onClick = { println("Card click") },
                content = {
                    Text(
                        color = GlassTheme.colorScheme.onSurface,
                        text = "卡片",
                        fontSize = 18.sp,
                        fontWeight = FontWeight.Medium,
                    )
                    Text(
                        color = GlassTheme.colorScheme.onSurfaceVariantSummary,
                        text = "PressFeedback\nType: Sink",
                        style = GlassTheme.textStyles.paragraph,
                    )
                },
            )
            Card(
                modifier = Modifier.weight(1f),
                insideMargin = PaddingValues(16.dp),
                pressFeedbackType = PressFeedbackType.Tilt,
                onLongPress = { println("Card long press") },
                content = {
                    Text(
                        color = GlassTheme.colorScheme.onSurface,
                        text = "卡片",
                        fontSize = 18.sp,
                        fontWeight = FontWeight.Medium,
                    )
                    Text(
                        color = GlassTheme.colorScheme.onSurfaceVariantSummary,
                        text = "PressFeedback\nType: Tilt",
                        style = GlassTheme.textStyles.paragraph,
                    )
                },
            )
        }
        LongPressHoldDownCardDemo(backdrop = backdrop)
    }
}

@Composable
private fun LongPressHoldDownCardDemo(backdrop: Backdrop?) {
    var showDialog by rememberSaveable { mutableStateOf(false) }
    var holdDown by rememberSaveable { mutableStateOf(false) }

    Card(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp)
            .padding(bottom = 12.dp),
        insideMargin = PaddingValues(16.dp),
        pressFeedbackType = PressFeedbackType.Sink,
        showIndication = true,
        holdDownState = holdDown,
        onLongPress = {
            showDialog = true
            holdDown = true
        },
        content = {
            Text(
                color = GlassTheme.colorScheme.onSurface,
                text = "卡片",
                fontSize = 18.sp,
                fontWeight = FontWeight.Medium,
            )
            Text(
                color = GlassTheme.colorScheme.onSurfaceVariantSummary,
                text = "Long press to show dialog",
                style = GlassTheme.textStyles.paragraph,
            )
        },
    )

    val dismissDialog = {
        showDialog = false
        holdDown = false
    }

    GlassDialog(
        show = showDialog,
        backdrop = backdrop,
        title = "Long Press Action",
        summary = "Triggered by long pressing the card.",
        onDismissRequest = dismissDialog,
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            GlassDialogButton(
                onClick = dismissDialog,
                modifier = Modifier.weight(1f),
            ) {
                Text(text = "Cancel", style = GlassTheme.textStyles.button)
            }
            GlassDialogButton(
                onClick = dismissDialog,
                modifier = Modifier.weight(1f),
                role = GlassDialogButtonRole.Primary,
            ) {
                Text(text = "Confirm", style = GlassTheme.textStyles.button)
            }
        }
    }
}
