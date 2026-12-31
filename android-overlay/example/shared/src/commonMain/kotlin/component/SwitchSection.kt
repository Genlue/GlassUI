// Copyright 2025, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package component

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Card
import top.yukonga.glassui.kmp.basic.SmallTitle
import top.yukonga.glassui.kmp.basic.Switch
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.preference.SwitchPreference
import top.yukonga.glassui.kmp.theme.GlassTheme

fun LazyListScope.switchSection() {
    item(key = "switch") {
        val switch = remember { mutableStateOf(false) }
        val switchTrue = remember { mutableStateOf(true) }

        SmallTitle(text = "开关")
        Card(
            modifier = Modifier
                .padding(horizontal = 12.dp)
                .padding(bottom = 12.dp),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(16.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Switch(
                    checked = switch.value,
                    onCheckedChange = { switch.value = it },
                )
                Switch(
                    checked = switchTrue.value,
                    onCheckedChange = { switchTrue.value = it },
                    modifier = Modifier.padding(start = 6.dp),
                )
                Switch(
                    checked = false,
                    onCheckedChange = { },
                    modifier = Modifier.padding(start = 6.dp),
                    enabled = false,
                )
                Switch(
                    checked = true,
                    onCheckedChange = { },
                    modifier = Modifier.padding(start = 6.dp),
                    enabled = false,
                )
            }
        }
    }
}

fun LazyListScope.switchPreferenceSection() {
    item(key = "switchPreference") {
        val superSwitch = remember { mutableStateOf("false") }
        val superSwitchState = remember { mutableStateOf(false) }
        val superSwitchAnimState = remember { mutableStateOf(false) }

        val expanded = superSwitchAnimState.value
        SmallTitle(text = "SwitchPreference")
        val items = remember(expanded) {
            listOf(
                CardItem("expand") {
                    SwitchPreference(
                        title = "开关",
                        summary = "Click to expand a Switch",
                        checked = superSwitchAnimState.value,
                        onCheckedChange = { superSwitchAnimState.value = it },
                    )
                },
                CardItem("expandedSwitch", visible = expanded) {
                    SwitchPreference(
                        title = "开关",
                        checked = superSwitchState.value,
                        endActions = {
                            Text(
                                text = superSwitch.value,
                                color = GlassTheme.colorScheme.onSurfaceVariantActions,
                            )
                        },
                        onCheckedChange = {
                            superSwitchState.value = it
                            superSwitch.value = "$it"
                        },
                    )
                },
                CardItem("disabledSwitch") {
                    SwitchPreference(
                        title = "Disabled Switch",
                        checked = true,
                        enabled = false,
                        onCheckedChange = {},
                    )
                },
            )
        }
        GroupedCardItems(items)
    }
}
