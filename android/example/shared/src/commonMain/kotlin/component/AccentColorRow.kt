// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package component

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Text
import top.yukonga.glassui.kmp.theme.GlassTheme
import ui.KeyColors

/**
 * Visible in-app accent color selector shared by Settings and Theme Settings.
 *
 * Updates `appState.seedIndex`, which overrides `GlassTheme.colorScheme.primary` directly across
 * BOTH standard light/dark themes — matching the explicit in-app accent contract documented in
 * `SWIFTUI27_MAPPING.md`.
 */
@Composable
fun AccentColorPreferenceRow(
    selectedIndex: Int,
    onSelectedIndexChange: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val selectedName = if (selectedIndex <= 0) "默认" else KeyColors.getOrNull(selectedIndex - 1)?.first ?: "默认"
    Column(
        modifier = modifier
            .fillMaxWidth()
            .padding(vertical = 10.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = "强调色",
                style = GlassTheme.textStyles.headline1,
                color = GlassTheme.colorScheme.onSurface,
            )
            Text(
                text = selectedName,
                style = GlassTheme.textStyles.body2,
                color = GlassTheme.colorScheme.onSurfaceVariantActions,
            )
        }
        Spacer(Modifier.height(12.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            // Index 0 = Default theme accent
            AccentSwatch(
                label = "默认",
                color = Color(0xFF3482FF),
                isDefault = true,
                selected = selectedIndex == 0,
                onClick = { onSelectedIndexChange(0) },
            )
            KeyColors.forEachIndexed { i, (name, color) ->
                val targetIndex = i + 1
                AccentSwatch(
                    label = name,
                    color = color,
                    isDefault = false,
                    selected = selectedIndex == targetIndex,
                    onClick = { onSelectedIndexChange(targetIndex) },
                )
            }
        }
    }
}

@Composable
private fun AccentSwatch(
    label: String,
    color: Color,
    isDefault: Boolean,
    selected: Boolean,
    onClick: () -> Unit,
) {
    val ringColor = GlassTheme.colorScheme.onSurface
    val checkColor = if (color.luminance() > 0.58f) Color(0xFF111111) else Color.White
    Box(
        modifier = Modifier
            .size(32.dp)
            .clip(CircleShape)
            .semantics {
                contentDescription = label
                this.selected = selected
            }
            .then(
                if (selected) {
                    Modifier.border(2.dp, ringColor.copy(alpha = 0.85f), CircleShape).padding(3.dp)
                } else {
                    Modifier
                },
            )
            .clip(CircleShape)
            .then(
                if (isDefault) {
                    Modifier.background(
                        Brush.sweepGradient(
                            listOf(
                                Color(0xFF3482FF),
                                Color(0xFF7C4DFF),
                                Color(0xFFE91E63),
                                Color(0xFFFF5722),
                                Color(0xFF36D167),
                                Color(0xFF3482FF),
                            ),
                        ),
                    )
                } else {
                    Modifier.background(color)
                },
            )
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                role = Role.RadioButton,
                onClick = onClick,
            ),
        contentAlignment = Alignment.Center,
    ) {
        if (selected) {
            val markColor = if (isDefault) Color.White else checkColor
            Canvas(modifier = Modifier.size(14.dp)) {
                val path = Path().apply {
                    moveTo(size.width * 0.16f, size.height * 0.52f)
                    lineTo(size.width * 0.40f, size.height * 0.76f)
                    lineTo(size.width * 0.84f, size.height * 0.24f)
                }
                drawPath(
                    path = path,
                    color = markColor,
                    style = Stroke(width = 2.2.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round),
                )
            }
        }
    }
}
