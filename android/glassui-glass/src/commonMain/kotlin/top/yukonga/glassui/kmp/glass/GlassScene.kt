// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.LayerBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlass

/**
 * Semantic stacking order inside [GlassScene]'s hierarchical composited overlay host.
 *
 * Higher layers always render above lower layers **and** sample the composited result of every
 * layer underneath (including `GlassNavigationBar`, `GlassTopBlurBar`, and intermediate glass
 * panels) — never raw unblurred page pixels bleeding through.
 */
enum class GlassOverlayLayer(val zIndex: Int) {
    ContextMenu(10),
    Popover(20),
    Sheet(30),
    ConfirmationDialog(40),
    Alert(50),
    Toast(60),
}

@Immutable
internal data class GlassOverlayEntry(
    val key: Any,
    val layer: GlassOverlayLayer,
    val content: @Composable BoxScope.(backdrop: Backdrop?) -> Unit,
)

/**
 * Manages declaratively registered overlays inside a [GlassScene].
 *
 * Consumers normally interact through SwiftUI 27-style modifiers (`Modifier.glassSheet`,
 * `Modifier.glassAlert`, `Modifier.glassConfirmationDialog`, `Modifier.glassPopover`,
 * `Modifier.glassContextMenu`) or `GlassToastHost` rather than calling this directly.
 */
@Stable
class GlassOverlayHost {
    internal val entries = mutableStateListOf<GlassOverlayEntry>()

    internal fun upsert(entry: GlassOverlayEntry) {
        val idx = entries.indexOfFirst { it.key == entry.key }
        if (idx >= 0) {
            entries[idx] = entry
        } else {
            entries.add(entry)
        }
    }

    internal fun remove(key: Any) {
        entries.removeAll { it.key == key }
    }
}

/**
 * Unified scene-sampling source for one screen: page content records into this backdrop and every
 * AppleGlass surface inside [GlassScene] samples it automatically. Mirrors Windows' scene backbuffer.
 */
val LocalGlassSceneBackdrop = compositionLocalOf<Backdrop?> { null }

/**
 * Composited backdrop containing BOTH [pageContent] AND persistent chrome overlays (such as
 * `GlassTopBlurBar` and `GlassNavigationBar`). Stacked modals (`GlassAlert`,
 * `GlassConfirmationDialog`, `GlassSheet`, `GlassPopover`, `GlassContextMenu`) sample this layer
 * so chrome directly underneath blurs smoothly instead of peeking through crisply!
 */
val LocalGlassCompositedBackdrop = compositionLocalOf<Backdrop?> { null }

/** Enclosing [GlassScene]'s declarative overlay host, if present. */
val LocalGlassOverlayHost = compositionLocalOf<GlassOverlayHost?> { null }

/**
 * Wraps a screen into an ordered, **hierarchical composited Liquid Glass scene** with zero manual
 * z-order or backdrop plumbing required from consumers.
 *
 * Layer stack (bottom -> top):
 * 1. [pageContent] — recorded into [backdrop] (`LocalGlassSceneBackdrop`).
 * 2. [overlayContent] — persistent chrome (`GlassTopBlurBar`, `GlassNavigationBar`, toolbars).
 *    Together, layers 1 + 2 are recorded into [compositedBackdrop] (`LocalGlassCompositedBackdrop`).
 * 3. Declarative overlays registered via `Modifier.glassContextMenu`, `Modifier.glassPopover`,
 *    `Modifier.glassSheet`, `Modifier.glassConfirmationDialog`, `Modifier.glassAlert`, and
 *    [toastState] — rendered in canonical [GlassOverlayLayer] order, each sampling the composited
 *    layers directly underneath it!
 */
@Composable
fun GlassScene(
    modifier: Modifier = Modifier,
    backdrop: LayerBackdrop = rememberLayerBackdrop(),
    toastState: GlassToastState? = null,
    pageContent: @Composable BoxScope.() -> Unit,
    overlayContent: @Composable BoxScope.() -> Unit = {},
) {
    val compositedBackdrop = rememberLayerBackdrop()
    val overlayHost = remember { GlassOverlayHost() }
    val anchorRegistry = remember { GlassAnchorRegistry() }

    CompositionLocalProvider(
        LocalGlassOverlayHost provides overlayHost,
        LocalGlassAnchorRegistry provides anchorRegistry,
    ) {
        Box(modifier = modifier) {
            // Composited base stack: pageContent + persistent chrome (top bar, nav bar, etc.)
            Box(
                modifier = Modifier
                    .matchParentSize()
                    .layerBackdrop(compositedBackdrop),
            ) {
                CompositionLocalProvider(
                    LocalGlassSceneBackdrop provides null,
                    LocalGlassCompositedBackdrop provides null,
                    LocalGlassEffectContainer provides null,
                ) {
                    Box(
                        modifier = Modifier
                            .matchParentSize()
                            .layerBackdrop(backdrop),
                        content = pageContent,
                    )
                }
                CompositionLocalProvider(
                    LocalGlassSceneBackdrop provides backdrop,
                    LocalGlassCompositedBackdrop provides backdrop,
                ) {
                    overlayContent()
                }
            }

            // Ordered declarative overlay stack: every modal/menu/popover samples the composited
            // image of the page AND navigation/top bars directly beneath it.
            val sortedEntries = overlayHost.entries.sortedBy { it.layer.zIndex }
            if (sortedEntries.isNotEmpty() || toastState != null) {
                CompositionLocalProvider(
                    LocalGlassSceneBackdrop provides compositedBackdrop,
                    LocalGlassCompositedBackdrop provides compositedBackdrop,
                    LocalGlassEffectContainer provides GlassEffectContainerState(compositedBackdrop, 12.dp),
                ) {
                    sortedEntries.forEach { entry ->
                        Box(modifier = Modifier.matchParentSize()) {
                            entry.content(this, compositedBackdrop)
                        }
                    }
                    if (toastState != null) {
                        GlassToastHost(
                            state = toastState,
                            backdrop = compositedBackdrop,
                        )
                    }
                }
            }
        }
    }
}

/**
 * Registers composable overlay content into the enclosing [GlassScene]'s ordered layer stack.
 * When used outside a [GlassScene], renders inline over the caller's bounds as a clean fallback.
 */
@Composable
internal fun GlassOverlayRegistration(
    key: Any,
    layer: GlassOverlayLayer,
    active: Boolean,
    content: @Composable BoxScope.(backdrop: Backdrop?) -> Unit,
) {
    val host = LocalGlassOverlayHost.current
    if (host != null) {
        DisposableEffect(host, key, active, layer, content) {
            if (active) {
                host.upsert(GlassOverlayEntry(key, layer, content))
            } else {
                host.remove(key)
            }
            onDispose { host.remove(key) }
        }
    } else if (active) {
        val fallbackBackdrop = LocalGlassCompositedBackdrop.current ?: LocalGlassSceneBackdrop.current
        Box(modifier = Modifier.fillMaxSize()) {
            content(this, fallbackBackdrop)
        }
    }
}

// -----------------------------------------------------------------------------
// SwiftUI 27-style declarative presentation modifiers
// -----------------------------------------------------------------------------

/** SwiftUI 27 `.sheet(isPresented:content:)` modifier registered in [GlassScene]'s layer stack. */
fun Modifier.glassSheet(
    visible: Boolean,
    onDismissRequest: () -> Unit,
    title: String? = null,
    detent: GlassSheetDetent = GlassSheetDetent.Auto,
    showDetentToggle: Boolean = true,
    cornerRadius: Dp = GlassSurfaceRole.Modal.cornerRadiusDp.dp,
    doneLabel: String = "Done",
    leadingAction: (@Composable () -> Unit)? = null,
    trailingAction: (@Composable () -> Unit)? = null,
    content: @Composable androidx.compose.foundation.layout.ColumnScope.() -> Unit,
): Modifier = composed {
    val key = remember { Any() }
    GlassOverlayRegistration(key = key, layer = GlassOverlayLayer.Sheet, active = visible) { backdrop ->
        GlassSheet(
            visible = true,
            onDismissRequest = onDismissRequest,
            title = title,
            detent = detent,
            showDetentToggle = showDetentToggle,
            backdrop = backdrop,
            cornerRadius = cornerRadius,
            doneLabel = doneLabel,
            leadingAction = leadingAction,
            trailingAction = trailingAction,
            content = content,
        )
    }
    this
}

/** SwiftUI 27 `.alert(_:isPresented:actions:message:)` modifier registered in [GlassScene]'s layer stack. */
fun Modifier.glassAlert(
    visible: Boolean,
    title: String,
    message: String = "",
    confirmText: String = "OK",
    onConfirm: () -> Unit,
    onDismissRequest: () -> Unit,
    cancelText: String? = "Cancel",
    onCancel: (() -> Unit)? = null,
    destructive: Boolean = false,
    inputState: TextFieldState? = null,
    inputValue: String? = null,
    onInputValueChange: ((String) -> Unit)? = null,
    inputPlaceholder: String = "Enter text...",
    content: (@Composable androidx.compose.foundation.layout.ColumnScope.() -> Unit)? = null,
): Modifier = composed {
    val key = remember { Any() }
    GlassOverlayRegistration(key = key, layer = GlassOverlayLayer.Alert, active = visible) { backdrop ->
        GlassAlert(
            visible = true,
            title = title,
            message = message,
            confirmText = confirmText,
            onConfirm = onConfirm,
            onDismissRequest = onDismissRequest,
            cancelText = cancelText,
            onCancel = onCancel,
            destructive = destructive,
            inputState = inputState,
            inputValue = inputValue,
            onInputValueChange = onInputValueChange,
            inputPlaceholder = inputPlaceholder,
            backdrop = backdrop,
            content = content,
        )
    }
    this
}

/** SwiftUI 27 `.confirmationDialog(_:isPresented:actions:)` modifier registered in [GlassScene]'s layer stack. */
fun Modifier.glassConfirmationDialog(
    visible: Boolean,
    title: String,
    actions: List<GlassDialogAction>,
    onDismissRequest: () -> Unit,
    cancelText: String = "Cancel",
): Modifier = composed {
    val key = remember { Any() }
    GlassOverlayRegistration(key = key, layer = GlassOverlayLayer.ConfirmationDialog, active = visible) { backdrop ->
        GlassConfirmationDialog(
            visible = true,
            title = title,
            actions = actions,
            onDismissRequest = onDismissRequest,
            cancelText = cancelText,
            backdrop = backdrop,
        )
    }
    this
}

/** SwiftUI 27 `.popover(isPresented:content:)` modifier registered in [GlassScene]'s layer stack, anchored to its trigger. */
fun Modifier.glassPopover(
    visible: Boolean,
    onDismissRequest: () -> Unit,
    cornerRadius: Dp = GlassSurfaceRole.Popover.cornerRadiusDp.dp,
    preferredEdge: GlassAnchorEdge = GlassAnchorEdge.Bottom,
    anchorKey: Any? = null,
    content: @Composable androidx.compose.foundation.layout.ColumnScope.() -> Unit,
): Modifier = composed {
    val key = remember { Any() }
    val registry = LocalGlassAnchorRegistry.current
    var hostBounds by remember { mutableStateOf<Rect?>(null) }
    val resolvedAnchor = registry?.boundsOf(anchorKey) ?: hostBounds
    GlassOverlayRegistration(key = key, layer = GlassOverlayLayer.Popover, active = visible) { backdrop ->
        GlassPopover(
            visible = true,
            onDismissRequest = onDismissRequest,
            backdrop = backdrop,
            cornerRadius = cornerRadius,
            anchorBoundsInWindow = resolvedAnchor,
            preferredEdge = preferredEdge,
            content = content,
        )
    }
    this.onGloballyPositioned { coords ->
        if (coords.isAttached) hostBounds = coords.boundsInWindow()
    }
}

/** SwiftUI 27 `.contextMenu(menuItems:)` modifier registered in [GlassScene]'s layer stack (zero focus steal, trigger-anchored). */
fun Modifier.glassContextMenu(
    expanded: Boolean,
    items: List<GlassContextMenuItem>,
    onDismissRequest: () -> Unit,
    minWidth: Dp = 196.dp,
    maxWidth: Dp = 280.dp,
    cornerRadius: Dp = GlassSurfaceRole.ContextMenu.cornerRadiusDp.dp,
    glass: LiquidGlass = LiquidGlass.Overlay.withRole(GlassSurfaceRole.ContextMenu),
    preferredEdge: GlassAnchorEdge = GlassAnchorEdge.Bottom,
    anchorKey: Any? = null,
): Modifier = composed {
    val key = remember { Any() }
    val registry = LocalGlassAnchorRegistry.current
    var hostBounds by remember { mutableStateOf<Rect?>(null) }
    val resolvedAnchor = registry?.boundsOf(anchorKey) ?: hostBounds
    GlassOverlayRegistration(key = key, layer = GlassOverlayLayer.ContextMenu, active = expanded && items.isNotEmpty()) { backdrop ->
        GlassContextMenu(
            expanded = true,
            items = items,
            onDismissRequest = onDismissRequest,
            backdrop = backdrop,
            minWidth = minWidth,
            maxWidth = maxWidth,
            cornerRadius = cornerRadius,
            glass = glass,
            anchorBoundsInWindow = resolvedAnchor,
            preferredEdge = preferredEdge,
        )
    }
    this.onGloballyPositioned { coords ->
        if (coords.isAttached) hostBounds = coords.boundsInWindow()
    }
}

/** SwiftUI 27 `.help(_:)` modifier displaying a frosted Liquid Glass tooltip anchored directly to its trigger. */
fun Modifier.glassHelp(
    text: String,
    hoverDelayMillis: Long = 380L,
    preferredEdge: GlassAnchorEdge = GlassAnchorEdge.Top,
): Modifier = composed {
    val interactionSource = remember { MutableInteractionSource() }
    val hovered by interactionSource.collectIsHoveredAsState()
    var longPressed by remember { mutableStateOf(false) }
    var visible by remember { mutableStateOf(false) }
    var hostBounds by remember { mutableStateOf<Rect?>(null) }
    LaunchedEffect(hovered, longPressed) {
        if (hovered) {
            delay(hoverDelayMillis)
            visible = true
        } else if (longPressed) {
            visible = true
            delay(1_800L)
            longPressed = false
            visible = false
        } else {
            visible = false
        }
    }
    val key = remember { Any() }
    GlassOverlayRegistration(key = key, layer = GlassOverlayLayer.Toast, active = visible && text.isNotBlank()) { backdrop ->
        AnchoredOverlayContainer(
            anchorBoundsInWindow = hostBounds,
            preferredEdge = preferredEdge,
            dismissContentDescription = "Dismiss tooltip",
            onDismissRequest = {
                longPressed = false
                visible = false
            },
        ) {
            GlassTooltip(text = text, backdrop = backdrop, visible = true)
        }
    }
    this
        .onGloballyPositioned { coords ->
            if (coords.isAttached) hostBounds = coords.boundsInWindow()
        }
        .semantics { if (text.isNotBlank()) contentDescription = text }
        .hoverable(interactionSource)
        .pointerInput(text) {
            detectTapGestures(onLongPress = { longPressed = true })
        }
}
