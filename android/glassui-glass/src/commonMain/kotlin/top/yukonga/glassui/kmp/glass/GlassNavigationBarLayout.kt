// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.computedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.constrainHeight
import androidx.compose.ui.unit.constrainWidth

/**
 * Lays out a glass navigation capsule and optional trailing content.
 *
 * The capsule is **start-aligned** (left in LTR, right in RTL) at the row's leading edge; the
 * trailing content (search capsule and/or circular action) is anchored to the trailing edge, so
 * any leftover width stays empty on the trailing side instead of being stretched into the
 * capsule or inserted between tabs. The action's measured width and [spacing] are reserved before
 * measuring [content], so both fit within the same constraints. A null [trailingAction] reserves
 * no space after its exit animation completes. Width, spacing, scale and opacity animate together.
 * Placement follows the current layout direction.
 *
 * @param modifier Modifier applied to the combined layout.
 * @param spacing Space between the capsule and the trailing content.
 * @param trailingAction Optional trailing content: a glass search capsule, a circular action, or both.
 * @param content Navigation capsule, excluding outer margins and system bar insets.
 */
@Composable
internal fun GlassNavigationBarLayout(
    modifier: Modifier = Modifier,
    spacing: Dp = GlassNavigationBarDefaults.ActionSpacing,
    trailingAction: (@Composable () -> Unit)? = null,
    content: @Composable () -> Unit,
) {
    val retainedAction = remember { mutableStateOf(trailingAction) }
    val actionProgress = animateFloatAsState(
        targetValue = if (trailingAction != null) 1f else 0f,
        animationSpec = GlassMotion.navShowHide(),
        label = "glassNavigationAction",
    )
    SideEffect {
        if (trailingAction != null || actionProgress.value == 0f) retainedAction.value = trailingAction
    }
    val showRetainedAction by remember(actionProgress) {
        computedStateOf { actionProgress.value > 0f }
    }
    val presentedAction = trailingAction ?: retainedAction.value.takeIf { showRetainedAction }
    Layout(
        modifier = modifier,
        content = {
            Box(propagateMinConstraints = true) { content() }
            if (presentedAction != null) {
                Box(
                    Modifier.focusProperties { canFocus = trailingAction != null }.graphicsLayer {
                        val fraction = actionProgress.value.coerceIn(0f, 1f)
                        scaleX = fraction
                        scaleY = fraction
                        alpha = fraction
                    }.then(
                        if (trailingAction == null) {
                            Modifier.clearAndSetSemantics { }.pointerInput(Unit) {
                                awaitPointerEventScope { while (true) awaitPointerEvent(PointerEventPass.Initial).changes.forEach { it.consume() } }
                            }
                        } else {
                            Modifier
                        },
                    ),
                ) { presentedAction() }
            }
        },
    ) { measurables, constraints ->
        val action = measurables.getOrNull(1)?.measure(constraints.copy(minWidth = 0, minHeight = 0))
        val fraction = actionProgress.value.coerceIn(0f, 1f)
        val actionWidth = ((action?.width ?: 0) * fraction).toInt()
        val gap = if (action != null) {
            (spacing.toPx() * fraction).toInt().coerceIn(0, (constraints.maxWidth - actionWidth).coerceAtLeast(0))
        } else {
            0
        }
        val bar = measurables[0].measure(
            constraints.copy(
                // The row is usually measured with fillMaxWidth (minWidth == budget); the capsule
                // must still be allowed to hug its natural width instead of being stretched.
                minWidth = 0,
                maxWidth = if (constraints.hasBoundedWidth) {
                    (constraints.maxWidth - actionWidth - gap).coerceAtLeast(0)
                } else {
                    constraints.maxWidth
                },
            ),
        )
        val groupWidth = bar.width + gap + actionWidth
        val width = constraints.constrainWidth(groupWidth)
        val height = constraints.constrainHeight(maxOf(bar.height, action?.height ?: 0))
        layout(width, height) {
            // Capsule hugs the leading edge; trailing content hugs the trailing edge.
            bar.placeRelative(0, (height - bar.height) / 2)
            action?.placeRelative(
                width - actionWidth + (actionWidth - action.width) / 2,
                (height - action.height) / 2,
            )
        }
    }
}
