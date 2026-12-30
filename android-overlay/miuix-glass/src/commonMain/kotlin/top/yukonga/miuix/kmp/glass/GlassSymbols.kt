// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.miuix.kmp.glass

import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.Add
import top.yukonga.miuix.kmp.icon.symbol.AirplaneMode
import top.yukonga.miuix.kmp.icon.symbol.ArrowDown
import top.yukonga.miuix.kmp.icon.symbol.ChevronBackward
import top.yukonga.miuix.kmp.icon.symbol.ChevronForward
import top.yukonga.miuix.kmp.icon.symbol.Close1
import top.yukonga.miuix.kmp.icon.symbol.ColorFilter
import top.yukonga.miuix.kmp.icon.symbol.DisplayBrightness
import top.yukonga.miuix.kmp.icon.symbol.Edit
import top.yukonga.miuix.kmp.icon.symbol.Favorites
import top.yukonga.miuix.kmp.icon.symbol.FavoritesFill
import top.yukonga.miuix.kmp.icon.symbol.File
import top.yukonga.miuix.kmp.icon.symbol.Folder
import top.yukonga.miuix.kmp.icon.symbol.Help
import top.yukonga.miuix.kmp.icon.symbol.Image
import top.yukonga.miuix.kmp.icon.symbol.LightDarkMode
import top.yukonga.miuix.kmp.icon.symbol.MagicWand
import top.yukonga.miuix.kmp.icon.symbol.Mic
import top.yukonga.miuix.kmp.icon.symbol.More
import top.yukonga.miuix.kmp.icon.symbol.Next
import top.yukonga.miuix.kmp.icon.symbol.Notifications
import top.yukonga.miuix.kmp.icon.symbol.Ok
import top.yukonga.miuix.kmp.icon.symbol.PasteEditPoint
import top.yukonga.miuix.kmp.icon.symbol.Pause
import top.yukonga.miuix.kmp.icon.symbol.Play
import top.yukonga.miuix.kmp.icon.symbol.Refresh
import top.yukonga.miuix.kmp.icon.symbol.Remove1
import top.yukonga.miuix.kmp.icon.symbol.Send
import top.yukonga.miuix.kmp.icon.symbol.Settings
import top.yukonga.miuix.kmp.icon.symbol.Share
import top.yukonga.miuix.kmp.icon.symbol.Theme
import top.yukonga.miuix.kmp.icon.symbol.VolumeUp
import top.yukonga.miuix.kmp.icon.symbol.Wlan
import top.yukonga.miuix.kmp.symbol.VariableSymbol
import top.yukonga.miuix.kmp.symbol.rememberSymbolPainter

@Composable
private fun GlassSymbolIcon(
    symbol: VariableSymbol,
    color: Color,
    modifier: Modifier = Modifier,
    size: Dp = 18.dp,
    filled: Boolean = false,
    rotationDegrees: Float = 0f,
    contentDescription: String? = null,
) {
    Icon(
        painter = rememberSymbolPainter(symbol),
        contentDescription = contentDescription,
        tint = color,
        modifier = modifier
            .size(size)
            .graphicsLayer {
                rotationZ = rotationDegrees
                val scale = if (filled) 1.06f else 1f
                scaleX = scale
                scaleY = scale
            },
    )
}

/** Thin semantic facade over the single [MiuixIcons.Symbol] icon system (zero hand-drawn vectors). */
object GlassSymbols {
    @Composable fun ChevronRight(color: Color, modifier: Modifier = Modifier, size: Dp = 14.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.8.dp) = GlassSymbolIcon(MiuixIcons.Symbol.ChevronForward, color, modifier, size)

    @Composable fun ChevronLeft(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 2.dp) = GlassSymbolIcon(MiuixIcons.Symbol.ChevronBackward, color, modifier, size)

    @Composable fun Plus(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.9.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Add, color, modifier, size)

    @Composable fun Minus(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.9.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Remove1, color, modifier, size)

    @Composable fun DragHandle(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.7.dp) = GlassSymbolIcon(MiuixIcons.Symbol.More, color, modifier, size, rotationDegrees = 90f)

    @Composable fun ArrowUp(color: Color, modifier: Modifier = Modifier, size: Dp = 15.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.7.dp) = GlassSymbolIcon(MiuixIcons.Symbol.ArrowDown, color, modifier, size, rotationDegrees = 180f)

    @Composable fun ArrowDown(color: Color, modifier: Modifier = Modifier, size: Dp = 15.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.7.dp) = GlassSymbolIcon(MiuixIcons.Symbol.ArrowDown, color, modifier, size)

    @Composable fun Sun(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(MiuixIcons.Symbol.DisplayBrightness, color, modifier, size)

    @Composable fun Moon(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(MiuixIcons.Symbol.LightDarkMode, color, modifier, size)

    @Composable fun EditSquare(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.65.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Edit, color, modifier, size)

    @Composable fun Airplane(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp) = GlassSymbolIcon(MiuixIcons.Symbol.AirplaneMode, color, modifier, size)

    @Composable fun Wifi(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.7.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Wlan, color, modifier, size)

    @Composable fun Gear(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Settings, color, modifier, size)

    @Composable fun Close(color: Color, modifier: Modifier = Modifier, size: Dp = 14.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.9.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Close1, color, modifier, size)

    @Composable fun Check(color: Color, modifier: Modifier = Modifier, size: Dp = 14.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 2.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Ok, color, modifier, size)

    @Composable fun Clipboard(color: Color, modifier: Modifier = Modifier, size: Dp = 14.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(MiuixIcons.Symbol.PasteEditPoint, color, modifier, size)

    @Composable fun More(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp) = GlassSymbolIcon(MiuixIcons.Symbol.More, color, modifier, size, rotationDegrees = 90f)

    @Composable fun Play(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Play, color, modifier, size)

    @Composable fun Pause(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Pause, color, modifier, size)

    @Composable fun SkipForward(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Next, color, modifier, size)

    @Composable fun Photo(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Image, color, modifier, size)

    @Composable fun Folder(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Folder, color, modifier, size)

    @Composable fun FileDoc(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(MiuixIcons.Symbol.File, color, modifier, size)

    @Composable fun Sparkles(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp) = GlassSymbolIcon(MiuixIcons.Symbol.MagicWand, color, modifier, size)

    @Composable fun Refresh(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.7.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Refresh, color, modifier, size)

    @Composable fun Volume(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(MiuixIcons.Symbol.VolumeUp, color, modifier, size)

    @Composable fun HelpCircle(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Help, color, modifier, size)

    @Composable fun Heart(color: Color, filled: Boolean = false, modifier: Modifier = Modifier, size: Dp = 16.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(if (filled) MiuixIcons.Symbol.FavoritesFill else MiuixIcons.Symbol.Favorites, color, modifier, size)

    @Composable fun Bell(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Notifications, color, modifier, size)

    @Composable fun Contrast(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(MiuixIcons.Symbol.ColorFilter, color, modifier, size)

    @Composable fun AirDrop(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Send, color, modifier, size)

    @Composable fun ShareArrow(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Share, color, modifier, size)

    @Composable fun Mic(color: Color, modifier: Modifier = Modifier, size: Dp = 17.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Mic, color, modifier, size)

    @Composable fun AppleLogo(color: Color, modifier: Modifier = Modifier, size: Dp = 16.dp) = GlassSymbolIcon(MiuixIcons.Symbol.Theme, color, modifier, size)
}
