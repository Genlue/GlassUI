// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package component

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.BasicComponent
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.SmallTitle
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.theme.GlassTheme

fun LazyListScope.basicComponentSection() {
    item(key = "basicComponent") {
        SmallTitle(text = "基础组件")
        Card(
            modifier = Modifier
                .padding(horizontal = 12.dp)
                .padding(bottom = 12.dp),
        ) {
            BasicComponent(
                title = "标题",
                summary = "摘要",
                startAction = {
                    Text(
                        text = "前置",
                    )
                },
                endActions = {
                    Text(
                        text = "尾项1",
                        fontSize = GlassTheme.textStyles.body2.fontSize,
                        color = GlassTheme.colorScheme.onSurfaceVariantActions,
                    )
                    Spacer(Modifier.width(8.dp))
                    Text(
                        text = "尾项2",
                        fontSize = GlassTheme.textStyles.body2.fontSize,
                        color = GlassTheme.colorScheme.onSurfaceVariantActions,
                    )
                },
                enabled = true,
            )
            BasicComponent(
                title = "标题",
                summary = "摘要",
                startAction = {
                    Text(
                        text = "前置",
                        color = GlassTheme.colorScheme.disabledOnSecondaryVariant,
                    )
                },
                endActions = {
                    Text(
                        text = "尾项1",
                        fontSize = GlassTheme.textStyles.body2.fontSize,
                        color = GlassTheme.colorScheme.disabledOnSecondaryVariant,
                    )
                    Spacer(Modifier.width(8.dp))
                    Text(
                        text = "尾项2",
                        fontSize = GlassTheme.textStyles.body2.fontSize,
                        color = GlassTheme.colorScheme.disabledOnSecondaryVariant,
                    )
                },
                enabled = false,
            )
        }
    }
}
