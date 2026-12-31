// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.material.GlassSurfaceRole
import top.yukonga.miuix.kmp.material.LiquidGlass
import top.yukonga.miuix.kmp.material.LiquidGlassTokens
import top.yukonga.miuix.kmp.material.LiquidSquircleShape
import top.yukonga.miuix.kmp.material.LocalAppearsActive
import top.yukonga.miuix.kmp.theme.LocalContentColor
import top.yukonga.miuix.kmp.theme.MiuixTheme

/**
 * Mirrors SwiftUI 27 `.buttonStyle(.glass / .glassProminent / .bordered / .plain)`.
 */
enum class GlassButtonStyle {
    /** Standard LiquidTab translucent capsule button (`.buttonStyle(.glass)`). */
    Glass,

    /** Accent-tinted prominent capsule button (`.buttonStyle(.glassProminent)`). */
    GlassProminent,

    /** Soft accent-washed capsule button (`.buttonStyle(.bordered)` tinted). */
    Tinted,

    /** Neutral bordered capsule button (`.buttonStyle(.bordered)`). */
    Bordered,

    /** Destructive red glass button (`role: .destructive`). */
    Destructive,

    /** Minimal borderless text/icon button (`.buttonStyle(.plain)`). */
    Plain,
}

/**
 * iOS SwiftUI 27 Liquid Glass capsule button powered by LiquidTab's clear optical pipeline.
 *
 * Includes tactile press sink (`0.11s`) + elastic rebound (`0.34s`, bounce `0.42`), specular
 * bloom stroke, optional auto-contrast ink for non-accent [GlassButtonStyle.Glass] buttons,
 * and automatic adherence to the app's in-app accent color (`MiuixTheme.colorScheme.primary`).
 */
@Composable
fun GlassButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    style: GlassButtonStyle = GlassButtonStyle.Glass,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    enabled: Boolean = true,
    loading: Boolean = false,
    tint: Color = Color.Unspecified,
    contentPadding: PaddingValues = PaddingValues(horizontal = 18.dp, vertical = 10.dp),
    minHeight: Dp = 40.dp,
    interactionSource: MutableInteractionSource = remember { MutableInteractionSource() },
    content: @Composable RowScope.() -> Unit,
) {
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val appearsActive = LocalAppearsActive.current
    val primary = if (tint != Color.Unspecified) tint else MiuixTheme.colorScheme.primary
    val destructiveRed = Color(0xFFFF3B30)
    val pressed by interactionSource.collectIsPressedAsState()
    val pressProgress by rememberGlassPressProgress(
        interactionSource = interactionSource,
        enabled = enabled && !loading,
    )
    val pressScale = 1f - 0.06f * pressProgress
    // Windows GlassButton uses the Chrome role radius (clamped to half the height) on every style.
    val surfaceShape = remember { LiquidSquircleShape(GlassSurfaceRole.Chrome.cornerRadiusDp.dp) }

    val activeAlpha = if (appearsActive) 1f else 0.72f
    val contentColor = when (style) {
        GlassButtonStyle.GlassProminent, GlassButtonStyle.Destructive -> {
            val baseBg = if (style == GlassButtonStyle.Destructive) destructiveRed else primary
            if (baseBg.luminance() > 0.58f) Color(0xFF111111) else Color.White
        }

        GlassButtonStyle.Tinted -> {
            val tintedInk = if (isDark) lerp(primary, Color.White, 0.36f) else primary
            if (appearsActive) tintedInk else tintedInk.copy(alpha = 0.72f)
        }

        GlassButtonStyle.Glass, GlassButtonStyle.Bordered -> LiquidGlassTokens.primaryInk(isDark)

        GlassButtonStyle.Plain -> if (appearsActive) primary else primary.copy(alpha = 0.65f)
    }

    val surfaceModifier = when (style) {
        GlassButtonStyle.Plain -> Modifier

        GlassButtonStyle.Bordered ->
            Modifier
                .clip(surfaceShape)
                .background(
                    (if (isDark) Color.White.copy(alpha = 0.14f) else Color(0xFFE9E9EE)).copy(alpha = if (appearsActive) 1f else 0.82f),
                )
                .border(
                    width = 0.75.dp,
                    color = if (isDark) Color.White.copy(alpha = 0.22f) else Color.Black.copy(alpha = 0.10f),
                    shape = surfaceShape,
                )
                .then(if (pressed) Modifier.background(Color.Black.copy(alpha = if (isDark) 0.14f else 0.06f)) else Modifier)

        GlassButtonStyle.GlassProminent ->
            Modifier
                .clip(surfaceShape)
                .background(primary.copy(alpha = activeAlpha))
                .then(if (pressed) Modifier.background(Color.Black.copy(alpha = 0.08f)) else Modifier)

        GlassButtonStyle.Destructive ->
            Modifier
                .clip(surfaceShape)
                .background(destructiveRed.copy(alpha = activeAlpha))
                .then(if (pressed) Modifier.background(Color.Black.copy(alpha = 0.08f)) else Modifier)

        GlassButtonStyle.Tinted ->
            Modifier
                .clip(surfaceShape)
                .background(primary.copy(alpha = (if (isDark) 0.22f else 0.12f) * activeAlpha))
                .then(if (pressed) Modifier.background(primary.copy(alpha = 0.10f)) else Modifier)

        GlassButtonStyle.Glass -> if (backdrop != null) {
            Modifier.glassEffect(
                glass = LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome).interactive(),
                shape = CircleShape,
                backdrop = backdrop,
                showShadow = true,
                interactionSource = interactionSource,
            )
        } else {
            Modifier
                .clip(surfaceShape)
                .background(if (isDark) Color(0xFF2C2C2E) else Color(0xFFEFEFF4))
                .border(0.6.dp, LiquidGlassTokens.hairline(isDark), surfaceShape)
                .then(if (pressed) Modifier.background(Color.Black.copy(alpha = if (isDark) 0.16f else 0.06f)) else Modifier)
        }
    }

    Box(
        modifier = modifier
            .alpha(if (enabled) 1f else 0.44f)
            .graphicsLayer {
                scaleX = pressScale
                scaleY = pressScale
            }
            .defaultMinSize(minHeight = minHeight)
            .then(surfaceModifier)
            .clickable(
                interactionSource = interactionSource,
                indication = null,
                enabled = enabled && !loading,
                role = Role.Button,
                onClick = onClick,
            )
            .padding(contentPadding),
        contentAlignment = Alignment.Center,
    ) {
        CompositionLocalProvider(LocalContentColor provides contentColor) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.Center,
            ) {
                if (loading) {
                    GlassProgressSpinner(
                        modifier = Modifier.size(16.dp),
                        color = contentColor,
                        strokeWidth = 2.dp,
                    )
                    Spacer(Modifier.width(8.dp))
                }
                content()
            }
        }
    }
}

/**
 * Convenience overload for text/icon capsule [GlassButton].
 */
@Composable
fun GlassButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    style: GlassButtonStyle = GlassButtonStyle.Glass,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    enabled: Boolean = true,
    loading: Boolean = false,
    tint: Color = Color.Unspecified,
    contentPadding: PaddingValues = PaddingValues(horizontal = 18.dp, vertical = 10.dp),
    leadingIcon: (@Composable () -> Unit)? = null,
    trailingIcon: (@Composable () -> Unit)? = null,
) {
    GlassButton(
        onClick = onClick,
        modifier = modifier,
        style = style,
        backdrop = backdrop,
        enabled = enabled,
        loading = loading,
        tint = tint,
        contentPadding = contentPadding,
    ) {
        if (leadingIcon != null && !loading) {
            leadingIcon()
            Spacer(Modifier.width(6.dp))
        }
        Text(
            text = text,
            fontSize = 14.sp,
            fontWeight = if (style == GlassButtonStyle.GlassProminent) FontWeight.SemiBold else FontWeight.Medium,
            color = LocalContentColor.current,
            maxLines = 1,
            softWrap = false,
        )
        if (trailingIcon != null) {
            Spacer(Modifier.width(6.dp))
            trailingIcon()
        }
    }
}

/**
 * Mirrors SwiftUI 27's `Menu { ... } label: { ... }` glass capsule trigger button.
 */
@Composable
fun GlassMenuButton(
    label: String,
    items: List<GlassContextMenuItem>,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    style: GlassButtonStyle = GlassButtonStyle.Glass,
    enabled: Boolean = true,
) {
    var expanded by remember { mutableStateOf(false) }
    Box(modifier = modifier) {
        GlassButton(
            text = label,
            onClick = { expanded = !expanded },
            backdrop = backdrop,
            enabled = enabled,
            trailingIcon = {
                val color = LocalContentColor.current
                val rotation by animateFloatAsState(
                    targetValue = if (expanded) 180f else 0f,
                    animationSpec = GlassMotion.smooth(0.20f),
                    label = "menuChevron",
                )
                Canvas(
                    Modifier
                        .size(12.dp)
                        .graphicsLayer { rotationZ = rotation },
                ) {
                    val p = Path().apply {
                        moveTo(size.width * 0.18f, size.height * 0.34f)
                        lineTo(size.width * 0.5f, size.height * 0.68f)
                        lineTo(size.width * 0.82f, size.height * 0.34f)
                    }
                    drawPath(p, color, style = Stroke(width = 1.6.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
                }
            },
        )
        GlassContextMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
            items = items,
            backdrop = backdrop,
        )
    }
}

/**
 * Mirrors SwiftUI 27's `Link` text control using the in-app accent color.
 */
@Composable
fun GlassLink(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    color: Color = MiuixTheme.colorScheme.primary,
    enabled: Boolean = true,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val pressed by interactionSource.collectIsPressedAsState()
    val alpha by animateFloatAsState(
        targetValue = when {
            !enabled -> 0.4f
            pressed -> 0.52f
            else -> 1f
        },
        animationSpec = GlassMotion.smooth(0.14f),
        label = "glassLinkAlpha",
    )
    Row(
        modifier = modifier
            .alpha(alpha)
            .clickable(
                interactionSource = interactionSource,
                indication = null,
                enabled = enabled,
                role = Role.Button,
                onClick = onClick,
            )
            .padding(vertical = 4.dp, horizontal = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = text,
            fontSize = 14.sp,
            fontWeight = FontWeight.Medium,
            color = color,
        )
        Spacer(Modifier.width(4.dp))
        Canvas(Modifier.size(12.dp)) {
            val s = 1.4.dp.toPx()
            drawLine(color, Offset(size.width * 0.25f, size.height * 0.75f), Offset(size.width * 0.78f, size.height * 0.22f), s, StrokeCap.Round)
            drawLine(color, Offset(size.width * 0.42f, size.height * 0.22f), Offset(size.width * 0.78f, size.height * 0.22f), s, StrokeCap.Round)
            drawLine(color, Offset(size.width * 0.78f, size.height * 0.22f), Offset(size.width * 0.78f, size.height * 0.58f), s, StrokeCap.Round)
        }
    }
}

/**
 * Mirrors SwiftUI 27 semantic action buttons (`Copy`, `Share`, `Help`).
 */
object GlassActionButtons {
    @Composable
    fun CopyButton(
        copied: Boolean,
        onClick: () -> Unit,
        modifier: Modifier = Modifier,
        copiedLabel: String = "Copied",
        copyLabel: String = "Copy",
        backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    ) {
        GlassButton(
            onClick = onClick,
            modifier = modifier,
            style = if (copied) GlassButtonStyle.Tinted else GlassButtonStyle.Glass,
            backdrop = backdrop,
            contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp),
        ) {
            AnimatedContent(
                targetState = copied,
                transitionSpec = { fadeIn(GlassMotion.smooth(0.16f)) togetherWith fadeOut(GlassMotion.smooth(0.12f)) },
                label = "copyActionState",
            ) { isCopied ->
                val color = LocalContentColor.current
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Canvas(Modifier.size(14.dp)) {
                        val stroke = Stroke(width = 1.5.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round)
                        if (isCopied) {
                            val p = Path().apply {
                                moveTo(size.width * 0.16f, size.height * 0.52f)
                                lineTo(size.width * 0.42f, size.height * 0.78f)
                                lineTo(size.width * 0.86f, size.height * 0.24f)
                            }
                            drawPath(p, color, style = stroke)
                        } else {
                            drawRoundRect(
                                color = color,
                                topLeft = Offset(size.width * 0.30f, size.height * 0.28f),
                                size = Size(size.width * 0.56f, size.height * 0.58f),
                                cornerRadius = CornerRadius(2.dp.toPx()),
                                style = stroke,
                            )
                            drawRoundRect(
                                color = color,
                                topLeft = Offset(size.width * 0.14f, size.height * 0.12f),
                                size = Size(size.width * 0.56f, size.height * 0.58f),
                                cornerRadius = CornerRadius(2.dp.toPx()),
                                style = stroke,
                            )
                        }
                    }
                    Spacer(Modifier.width(6.dp))
                    Text(
                        text = if (isCopied) copiedLabel else copyLabel,
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Medium,
                        color = color,
                    )
                }
            }
        }
    }

    @Composable
    fun ShareButton(
        onClick: () -> Unit,
        modifier: Modifier = Modifier,
        label: String = "Share",
        backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    ) {
        GlassButton(
            onClick = onClick,
            modifier = modifier,
            style = GlassButtonStyle.Glass,
            backdrop = backdrop,
            contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp),
        ) {
            val color = LocalContentColor.current
            Canvas(Modifier.size(14.dp)) {
                val stroke = Stroke(width = 1.5.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round)
                val cx = size.width * 0.5f
                drawLine(color, Offset(cx, size.height * 0.14f), Offset(cx, size.height * 0.62f), 1.5.dp.toPx(), StrokeCap.Round)
                val arrow = Path().apply {
                    moveTo(size.width * 0.30f, size.height * 0.34f)
                    lineTo(cx, size.height * 0.14f)
                    lineTo(size.width * 0.70f, size.height * 0.34f)
                }
                drawPath(arrow, color, style = stroke)
                val box = Path().apply {
                    moveTo(size.width * 0.24f, size.height * 0.44f)
                    lineTo(size.width * 0.16f, size.height * 0.44f)
                    lineTo(size.width * 0.16f, size.height * 0.86f)
                    lineTo(size.width * 0.84f, size.height * 0.86f)
                    lineTo(size.width * 0.84f, size.height * 0.44f)
                    lineTo(size.width * 0.76f, size.height * 0.44f)
                }
                drawPath(box, color, style = stroke)
            }
            Spacer(Modifier.width(6.dp))
            Text(label, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = color)
        }
    }

    @Composable
    fun HelpButton(
        onClick: () -> Unit,
        modifier: Modifier = Modifier,
        backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    ) {
        val interactionSource = remember { MutableInteractionSource() }
        val pressed by interactionSource.collectIsPressedAsState()
        val scale by animateFloatAsState(
            targetValue = if (pressed) 0.9f else 1f,
            animationSpec = if (pressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
            label = "helpBtnScale",
        )
        val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
        Box(
            modifier = modifier
                .size(34.dp)
                .graphicsLayer {
                    scaleX = scale
                    scaleY = scale
                }
                .glassEffect(
                    glass = LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome).interactive(),
                    shape = CircleShape,
                    backdrop = backdrop,
                    interactionSource = interactionSource,
                )
                .clickable(
                    interactionSource = interactionSource,
                    indication = null,
                    role = Role.Button,
                    onClick = onClick,
                ),
            contentAlignment = Alignment.Center,
        ) {
            GlassSymbols.HelpCircle(color = if (isDark) Color(0xFFFAFAFA) else Color(0xFF141414), size = 16.dp)
        }
    }

    @Composable
    fun CloseButton(
        onClick: () -> Unit,
        modifier: Modifier = Modifier,
        backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    ) {
        val interactionSource = remember { MutableInteractionSource() }
        val pressed by interactionSource.collectIsPressedAsState()
        val scale by animateFloatAsState(
            targetValue = if (pressed) 0.9f else 1f,
            animationSpec = if (pressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
            label = "closeBtnScale",
        )
        val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
        Box(
            modifier = modifier
                .size(34.dp)
                .graphicsLayer {
                    scaleX = scale
                    scaleY = scale
                }
                .glassEffect(LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome).interactive(), CircleShape, backdrop, interactionSource = interactionSource)
                .clickable(interactionSource = interactionSource, indication = null, role = Role.Button, onClick = onClick),
            contentAlignment = Alignment.Center,
        ) {
            GlassSymbols.Close(color = LiquidGlassTokens.primaryInk(isDark), size = 13.dp)
        }
    }

    @Composable
    fun EditButton(
        editing: Boolean,
        onClick: () -> Unit,
        modifier: Modifier = Modifier,
        editingLabel: String = "Done",
        editLabel: String = "Edit",
        backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    ) {
        GlassButton(
            text = if (editing) editingLabel else editLabel,
            onClick = onClick,
            modifier = modifier,
            style = if (editing) GlassButtonStyle.GlassProminent else GlassButtonStyle.Glass,
            backdrop = backdrop,
            contentPadding = PaddingValues(horizontal = 15.dp, vertical = 8.dp),
        )
    }

    @Composable
    fun PasteButton(
        pasted: Boolean,
        onClick: () -> Unit,
        modifier: Modifier = Modifier,
        pastedLabel: String = "Pasted",
        pasteLabel: String = "Paste",
        backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    ) {
        GlassButton(
            onClick = onClick,
            modifier = modifier,
            style = if (pasted) GlassButtonStyle.Tinted else GlassButtonStyle.Glass,
            backdrop = backdrop,
            contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp),
        ) {
            val color = LocalContentColor.current
            if (pasted) GlassSymbols.Check(color = color, size = 14.dp) else GlassSymbols.Clipboard(color = color, size = 14.dp)
            Spacer(Modifier.width(6.dp))
            Text(if (pasted) pastedLabel else pasteLabel, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = color)
        }
    }

    @Composable
    fun RenameButton(
        onClick: () -> Unit,
        modifier: Modifier = Modifier,
        label: String = "Rename",
        backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
    ) {
        GlassButton(
            onClick = onClick,
            modifier = modifier,
            style = GlassButtonStyle.Glass,
            backdrop = backdrop,
            contentPadding = PaddingValues(horizontal = 14.dp, vertical = 9.dp),
        ) {
            val color = LocalContentColor.current
            GlassSymbols.EditSquare(color = color, size = 14.dp)
            Spacer(Modifier.width(6.dp))
            Text(label, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = color)
        }
    }

    @Composable
    fun SignInButton(
        onClick: () -> Unit,
        modifier: Modifier = Modifier,
        label: String = "Sign in with Apple",
    ) {
        val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
        val interactionSource = remember { MutableInteractionSource() }
        val pressed by interactionSource.collectIsPressedAsState()
        val scale by animateFloatAsState(
            targetValue = if (pressed) 0.96f else 1f,
            animationSpec = if (pressed) GlassMotion.controlPressDown() else GlassMotion.controlPressUp(),
            label = "signInScale",
        )
        val bg = if (isDark) Color.White else Color.Black
        val fg = if (isDark) Color.Black else Color.White
        Row(
            modifier = modifier
                .graphicsLayer {
                    scaleX = scale
                    scaleY = scale
                }
                .defaultMinSize(minHeight = 44.dp)
                .clip(CircleShape)
                .background(bg)
                .clickable(interactionSource = interactionSource, indication = null, role = Role.Button, onClick = onClick)
                .padding(horizontal = 20.dp, vertical = 11.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.Center,
        ) {
            GlassSymbols.AppleLogo(color = fg, size = 16.dp)
            Spacer(Modifier.width(8.dp))
            Text(label, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = fg)
        }
    }
}

/**
 * Mirrors SwiftUI 27 `ControlGroup`: fused capsule toolbar of tightly related actions separated
 * by subtle hairlines, sharing unified tactile press feedback per segment.
 */
@Composable
fun GlassControlGroup(
    actions: List<Pair<String, () -> Unit>>,
    modifier: Modifier = Modifier,
    backdrop: Backdrop? = LocalGlassEffectContainer.current?.backdrop,
) {
    if (actions.isEmpty()) return
    val isDark = MiuixTheme.colorScheme.background.luminance() < 0.5f
    val ink = LiquidGlassTokens.primaryInk(isDark)
    val groupShape = remember { LiquidSquircleShape(GlassSurfaceRole.Chrome.cornerRadiusDp.dp) }
    val surfaceMod = if (backdrop != null) {
        Modifier.glassEffect(LiquidGlass.Regular.withRole(GlassSurfaceRole.Chrome), groupShape, backdrop, showShadow = true)
    } else {
        Modifier
            .clip(groupShape)
            .background(LiquidGlassTokens.inputFill(isDark))
            .border(0.6.dp, LiquidGlassTokens.hairline(isDark), groupShape)
    }
    Row(
        modifier = modifier
            .defaultMinSize(minHeight = 38.dp)
            .then(surfaceMod),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        actions.forEachIndexed { idx, (label, onClick) ->
            val interactionSource = remember { MutableInteractionSource() }
            val pressed by interactionSource.collectIsPressedAsState()
            Box(
                modifier = Modifier
                    .clip(groupShape)
                    .background(if (pressed) (if (isDark) Color.White.copy(alpha = 0.14f) else Color.Black.copy(alpha = 0.08f)) else Color.Transparent)
                    .clickable(interactionSource = interactionSource, indication = null, role = Role.Button, onClick = onClick)
                    .padding(horizontal = 14.dp, vertical = 9.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(label, fontSize = 13.sp, fontWeight = FontWeight.Medium, color = ink, maxLines = 1)
            }
            if (idx < actions.lastIndex) {
                Box(
                    modifier = Modifier
                        .size(width = 0.6.dp, height = 18.dp)
                        .background(LiquidGlassTokens.hairline(isDark)),
                )
            }
        }
    }
}
