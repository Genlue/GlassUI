// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package component

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlexBox
import androidx.compose.foundation.layout.FlexJustifyContent
import androidx.compose.foundation.layout.FlexWrap
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Badge
import top.yukonga.glassui.kmp.basic.BadgedBox
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.basic.SmallTitle
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Email
import top.yukonga.glassui.kmp.icon.symbol.Favorites
import top.yukonga.glassui.kmp.icon.symbol.Messages
import top.yukonga.glassui.kmp.icon.symbol.Settings
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter

fun LazyListScope.badgeSection() {
    item(key = "badge") {
        SmallTitle(text = "Badge")
        Card(
            modifier = Modifier
                .padding(horizontal = 12.dp)
                .padding(bottom = 12.dp),
        ) {
            Column(
                modifier = Modifier.padding(12.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                FlexBox(
                    modifier = Modifier.fillMaxWidth(),
                    config = {
                        wrap(FlexWrap.Wrap)
                        justifyContent(FlexJustifyContent.SpaceEvenly)
                        rowGap(16.dp)
                    },
                ) {
                    BadgedBox(badge = { Badge() }) {
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.Messages),
                            contentDescription = "Messages",
                            modifier = Modifier.size(28.dp),
                        )
                    }
                    BadgedBox(badge = { Badge { Text("8") } }) {
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.Email),
                            contentDescription = "Email",
                            modifier = Modifier.size(28.dp),
                        )
                    }
                    BadgedBox(badge = { Badge { Text("99+") } }) {
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.Settings),
                            contentDescription = "Settings",
                            modifier = Modifier.size(28.dp),
                        )
                    }
                    BadgedBox(badge = { Badge { Text("5") } }) {
                        Icon(
                            painter = rememberSymbolPainter(GlassIcons.Symbol.Favorites),
                            contentDescription = "Favorites",
                            modifier = Modifier.size(28.dp),
                        )
                    }
                }
            }
        }
    }
}
