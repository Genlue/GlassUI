// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.glassui.kmp.basic.Icon
import top.yukonga.glassui.kmp.icon.GlassIcons
import top.yukonga.glassui.kmp.icon.symbol.Add
import top.yukonga.glassui.kmp.icon.symbol.AirplaneMode
import top.yukonga.glassui.kmp.icon.symbol.ArrowDown
import top.yukonga.glassui.kmp.icon.symbol.ChevronBackward
import top.yukonga.glassui.kmp.icon.symbol.ChevronForward
import top.yukonga.glassui.kmp.icon.symbol.Close1
import top.yukonga.glassui.kmp.icon.symbol.ColorFilter
import top.yukonga.glassui.kmp.icon.symbol.Delete
import top.yukonga.glassui.kmp.icon.symbol.DisplayBrightness
import top.yukonga.glassui.kmp.icon.symbol.Edit
import top.yukonga.glassui.kmp.icon.symbol.Favorites
import top.yukonga.glassui.kmp.icon.symbol.FavoritesFill
import top.yukonga.glassui.kmp.icon.symbol.File
import top.yukonga.glassui.kmp.icon.symbol.Folder
import top.yukonga.glassui.kmp.icon.symbol.Help
import top.yukonga.glassui.kmp.icon.symbol.Image
import top.yukonga.glassui.kmp.icon.symbol.Info
import top.yukonga.glassui.kmp.icon.symbol.LightDarkMode
import top.yukonga.glassui.kmp.icon.symbol.MagicWand
import top.yukonga.glassui.kmp.icon.symbol.Mic
import top.yukonga.glassui.kmp.icon.symbol.More
import top.yukonga.glassui.kmp.icon.symbol.Next
import top.yukonga.glassui.kmp.icon.symbol.Notes
import top.yukonga.glassui.kmp.icon.symbol.Notifications
import top.yukonga.glassui.kmp.icon.symbol.Ok
import top.yukonga.glassui.kmp.icon.symbol.PasteEditPoint
import top.yukonga.glassui.kmp.icon.symbol.Pause
import top.yukonga.glassui.kmp.icon.symbol.Pin
import top.yukonga.glassui.kmp.icon.symbol.Play
import top.yukonga.glassui.kmp.icon.symbol.Refresh
import top.yukonga.glassui.kmp.icon.symbol.Search
import top.yukonga.glassui.kmp.icon.symbol.Send
import top.yukonga.glassui.kmp.icon.symbol.Settings
import top.yukonga.glassui.kmp.icon.symbol.Share
import top.yukonga.glassui.kmp.icon.symbol.Subtract
import top.yukonga.glassui.kmp.icon.symbol.Tasks
import top.yukonga.glassui.kmp.icon.symbol.Theme
import top.yukonga.glassui.kmp.icon.symbol.ToDo
import top.yukonga.glassui.kmp.icon.symbol.VolumeUp
import top.yukonga.glassui.kmp.icon.symbol.Wlan
import top.yukonga.glassui.kmp.symbol.VariableSymbol
import top.yukonga.glassui.kmp.symbol.rememberSymbolPainter

@Composable
private fun GlassSymbolIcon(
    symbol: VariableSymbol,
    color: Color,
    modifier: Modifier = Modifier,
    size: Dp = 22.dp,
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

/** Thin semantic facade over the single [GlassIcons.Symbol] icon system (zero hand-drawn vectors). */
object GlassSymbols {
    @Composable fun ChevronRight(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.8.dp) = GlassSymbolIcon(GlassIcons.Symbol.ChevronForward, color, modifier, size)

    @Composable fun ChevronLeft(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 2.dp) = GlassSymbolIcon(GlassIcons.Symbol.ChevronBackward, color, modifier, size)

    @Composable fun Plus(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.9.dp) = GlassSymbolIcon(GlassIcons.Symbol.Add, color, modifier, size)

    @Composable fun Minus(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.9.dp) = GlassSymbolIcon(GlassIcons.Symbol.Subtract, color, modifier, size)

    @Composable fun Search(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(GlassIcons.Symbol.Search, color, modifier, size)

    @Composable fun DragHandle(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.7.dp) = GlassSymbolIcon(GlassIcons.Symbol.More, color, modifier, size, rotationDegrees = 90f)

    @Composable fun ArrowUp(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.7.dp) = GlassSymbolIcon(GlassIcons.Symbol.ArrowDown, color, modifier, size, rotationDegrees = 180f)

    @Composable fun ArrowDown(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.7.dp) = GlassSymbolIcon(GlassIcons.Symbol.ArrowDown, color, modifier, size)

    @Composable fun Sun(color: Color, modifier: Modifier = Modifier, size: Dp = 22.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(GlassIcons.Symbol.DisplayBrightness, color, modifier, size)

    @Composable fun Moon(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(GlassIcons.Symbol.LightDarkMode, color, modifier, size)

    @Composable fun EditSquare(color: Color, modifier: Modifier = Modifier, size: Dp = 22.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.65.dp) = GlassSymbolIcon(GlassIcons.Symbol.Edit, color, modifier, size)

    @Composable fun Airplane(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp) = GlassSymbolIcon(GlassIcons.Symbol.AirplaneMode, color, modifier, size)

    @Composable fun Wifi(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.7.dp) = GlassSymbolIcon(GlassIcons.Symbol.Wlan, color, modifier, size)

    @Composable fun Gear(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(GlassIcons.Symbol.Settings, color, modifier, size)

    @Composable fun Close(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.9.dp) = GlassSymbolIcon(GlassIcons.Symbol.Close1, color, modifier, size)

    @Composable fun Check(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 2.dp) = GlassSymbolIcon(GlassIcons.Symbol.Ok, color, modifier, size)

    @Composable fun Clipboard(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(GlassIcons.Symbol.PasteEditPoint, color, modifier, size)

    @Composable fun More(color: Color, modifier: Modifier = Modifier, size: Dp = 22.dp) = GlassSymbolIcon(GlassIcons.Symbol.More, color, modifier, size, rotationDegrees = 90f)

    @Composable fun Play(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) = GlassSymbolIcon(GlassIcons.Symbol.Play, color, modifier, size)

    @Composable fun Pause(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) = GlassSymbolIcon(GlassIcons.Symbol.Pause, color, modifier, size)

    @Composable fun SkipForward(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) = GlassSymbolIcon(GlassIcons.Symbol.Next, color, modifier, size)

    @Composable fun Photo(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(GlassIcons.Symbol.Image, color, modifier, size)

    @Composable fun Folder(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(GlassIcons.Symbol.Folder, color, modifier, size)

    @Composable fun FileDoc(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(GlassIcons.Symbol.File, color, modifier, size)

    @Composable fun Sparkles(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp) = GlassSymbolIcon(GlassIcons.Symbol.MagicWand, color, modifier, size)

    @Composable fun Refresh(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.7.dp) = GlassSymbolIcon(GlassIcons.Symbol.Refresh, color, modifier, size)

    @Composable fun Volume(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(GlassIcons.Symbol.VolumeUp, color, modifier, size)

    @Composable fun HelpCircle(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(GlassIcons.Symbol.Help, color, modifier, size)

    @Composable fun Heart(color: Color, filled: Boolean = false, modifier: Modifier = Modifier, size: Dp = 20.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(if (filled) GlassIcons.Symbol.FavoritesFill else GlassIcons.Symbol.Favorites, color, modifier, size)

    @Composable fun Bell(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp) = GlassSymbolIcon(GlassIcons.Symbol.Notifications, color, modifier, size)

    @Composable fun Contrast(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(GlassIcons.Symbol.ColorFilter, color, modifier, size)

    @Composable fun AirDrop(color: Color, modifier: Modifier = Modifier, size: Dp = 22.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(GlassIcons.Symbol.Send, color, modifier, size)

    @Composable fun ShareArrow(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.55.dp) = GlassSymbolIcon(GlassIcons.Symbol.Share, color, modifier, size)

    @Composable fun Mic(color: Color, modifier: Modifier = Modifier, size: Dp = 21.dp, @Suppress("UNUSED_PARAMETER") strokeWidth: Dp = 1.6.dp) = GlassSymbolIcon(GlassIcons.Symbol.Mic, color, modifier, size)

    @Composable fun AppleLogo(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) = GlassSymbolIcon(GlassIcons.Symbol.Theme, color, modifier, size)

    @Composable fun Delete(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) = GlassSymbolIcon(GlassIcons.Symbol.Delete, color, modifier, size)

    @Composable fun Notes(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) = GlassSymbolIcon(GlassIcons.Symbol.Notes, color, modifier, size)

    @Composable fun Pin(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) = GlassSymbolIcon(GlassIcons.Symbol.Pin, color, modifier, size)

    @Composable fun Info(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) = GlassSymbolIcon(GlassIcons.Symbol.Info, color, modifier, size)

    @Composable fun Tasks(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) = GlassSymbolIcon(GlassIcons.Symbol.Tasks, color, modifier, size)

    @Composable fun ToDo(color: Color, modifier: Modifier = Modifier, size: Dp = 20.dp) = GlassSymbolIcon(GlassIcons.Symbol.ToDo, color, modifier, size)

    @Composable fun ChevronDown(color: Color, modifier: Modifier = Modifier, size: Dp = 18.dp) = GlassSymbolIcon(GlassIcons.Symbol.ArrowDown, color, modifier, size)
}
