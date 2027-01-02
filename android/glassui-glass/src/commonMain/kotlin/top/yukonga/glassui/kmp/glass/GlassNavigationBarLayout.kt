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
import kotlin.math.roundToInt

/**
 * Lays out a glass navigation capsule and optional trailing content.
 *
 * Placement respects [alignment]:
 * - [GlassNavigationBarAlignment.Center]: centers the active group (the capsule alone, or the
 *   capsule plus trailing content when explicitly centered) within the available row width.
 * - [GlassNavigationBarAlignment.Start]: anchors the capsule to the leading edge (left in LTR,
 *   right in RTL) and anchors any trailing content to the trailing edge.
 *
 * The action's measured width and [spacing] are reserved before measuring [content], so both fit
 * within the same constraints. A null [trailingAction] reserves no space after its exit animation
 * completes. Width, alignment, spacing, scale and opacity animate together. Placement follows the
 * current layout direction.
 *
 * @param modifier Modifier applied to the combined layout.
 * @param spacing Space between the capsule and the trailing content.
 * @param alignment Horizontal alignment of the capsule group.
 * @param trailingAction Optional trailing content: a glass search capsule, a circular action, or both.
 * @param content Navigation capsule, excluding outer margins and system bar insets.
 */
@Composable
internal fun GlassNavigationBarLayout(
    modifier: Modifier = Modifier,
    spacing: Dp = GlassNavigationBarDefaults.ActionSpacing,
    alignment: GlassNavigationBarAlignment = GlassNavigationBarAlignment.Start,
    trailingAction: (@Composable () -> Unit)? = null,
    content: @Composable () -> Unit,
) {
    val retainedAction = remember { mutableStateOf(trailingAction) }
    val actionProgress = animateFloatAsState(
        targetValue = if (trailingAction != null) 1f else 0f,
        animationSpec = GlassMotion.navShowHide(),
        label = "glassNavigationAction",
    )
    val centerFraction = animateFloatAsState(
        targetValue = if (alignment == GlassNavigationBarAlignment.Center) 1f else 0f,
        animationSpec = GlassMotion.navShowHide(),
        label = "glassNavigationAlignment",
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
        val cf = centerFraction.value.coerceIn(0f, 1f)
        val actionRawWidth = action?.width ?: 0
        val startBarX = 0f
        val startActionX = (width - actionWidth + (actionWidth - actionRawWidth) / 2).toFloat()
        val centeredGroupX = (width - groupWidth).coerceAtLeast(0) / 2f
        val centerBarX = centeredGroupX
        val centerActionX = centeredGroupX + bar.width + gap + (actionWidth - actionRawWidth) / 2f
        val barX = (startBarX + (centerBarX - startBarX) * cf).roundToInt()
        val actionX = (startActionX + (centerActionX - startActionX) * cf).roundToInt()
        layout(width, height) {
            bar.placeRelative(barX, (height - bar.height) / 2)
            action?.placeRelative(
                actionX,
                (height - action.height) / 2,
            )
        }
    }
}
