// Copyright 2026, compose-miuix-ui contributors
// SPDX-License-Identifier: Apache-2.0

package top.yukonga.glassui.kmp.glass

import androidx.compose.animation.core.MutableTransitionState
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
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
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
import androidx.navigationevent.NavigationEventInfo
import androidx.navigationevent.compose.LocalNavigationEventDispatcherOwner
import androidx.navigationevent.compose.NavigationBackHandler
import androidx.navigationevent.compose.rememberNavigationEventState
import kotlinx.coroutines.delay
import top.yukonga.glassui.kmp.blur.Backdrop
import top.yukonga.glassui.kmp.blur.LayerBackdrop
import top.yukonga.glassui.kmp.blur.layerBackdrop
import top.yukonga.glassui.kmp.blur.rememberLayerBackdrop
import top.yukonga.glassui.kmp.material.GlassSurfaceRole
import top.yukonga.glassui.kmp.material.LiquidGlassEffect
import top.yukonga.glassui.kmp.material.LiquidGlassTokens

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
    FullScreenCover(35),
    ConfirmationDialog(40),
    Alert(50),
    Toast(60),
}

@Immutable
internal data class GlassOverlayEntry(
    val key: Any,
    val layer: GlassOverlayLayer,
    val content: @Composable BoxScope.(backdrop: Backdrop?) -> Unit,
    val onDismissRequest: (() -> Unit)? = null,
)

@Composable
internal fun GlassOverlayBackHandler(
    enabled: Boolean,
    onDismissRequest: () -> Unit,
) {
    if (LocalNavigationEventDispatcherOwner.current == null) return
    val currentOnDismiss by rememberUpdatedState(onDismissRequest)
    NavigationBackHandler(
        state = rememberNavigationEventState(currentInfo = NavigationEventInfo.None),
        isBackEnabled = enabled,
        onBackCompleted = { currentOnDismiss() },
    )
}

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
            if (entries[idx].layer != entry.layer ||
                entries[idx].content !== entry.content ||
                entries[idx].onDismissRequest !== entry.onDismissRequest
            ) {
                entries[idx] = entry
            }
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

/** True when currently composing inside the root overlay host layer (prevents double-hoisting). */
internal val LocalInsideGlassOverlayHost = compositionLocalOf { false }

/**
 * Shared enter/exit [MutableTransitionState] injected by [GlassAnimatedOverlayRegistration] so
 * hoisted overlays always play both enter (`false -> true`) and exit (`true -> false`) transitions
 * smoothly before being removed from [GlassOverlayHost].
 */
internal val LocalGlassOverlayVisibleState = compositionLocalOf<MutableTransitionState<Boolean>?> { null }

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
    backdrop: LayerBackdrop = rememberLayerBackdrop(
        backgroundColor = LiquidGlassTokens.pageBackground(isGlassDarkTheme()),
    ),
    toastState: GlassToastState? = null,
    pageContent: @Composable BoxScope.() -> Unit,
    overlayContent: @Composable BoxScope.() -> Unit = {},
) {
    val parentOverlayHost = LocalGlassOverlayHost.current
    val ownsOverlayHost = parentOverlayHost == null
    val compositedBackdrop = if (ownsOverlayHost) {
        rememberLayerBackdrop(
            backgroundColor = LiquidGlassTokens.pageBackground(isGlassDarkTheme()),
        )
    } else {
        null
    }
    val overlayHost = parentOverlayHost ?: remember { GlassOverlayHost() }
    val anchorRegistry = LocalGlassAnchorRegistry.current ?: remember { GlassAnchorRegistry() }

    if (!ownsOverlayHost && toastState != null) {
        val toastKey = remember { Any() }
        GlassOverlayRegistration(
            key = toastKey,
            layer = GlassOverlayLayer.Toast,
            active = true,
        ) { hostBackdrop ->
            GlassToastHost(
                state = toastState,
                backdrop = hostBackdrop,
            )
        }
    }

    CompositionLocalProvider(
        LocalGlassOverlayHost provides overlayHost,
        LocalGlassAnchorRegistry provides anchorRegistry,
    ) {
        val hasActiveOverlaysOrToast = ownsOverlayHost && (overlayHost.entries.isNotEmpty() || toastState != null)
        Box(modifier = modifier) {
            // Composited base stack: pageContent + persistent chrome (top bar, nav bar, etc.).
            // Record `compositedBackdrop` only while an overlay or toast is actually active so
            // normal browsing/scrolling avoids a redundant full-screen GraphicsLayer recording.
            Box(
                modifier = Modifier
                    .matchParentSize()
                    .then(
                        if (compositedBackdrop != null && hasActiveOverlaysOrToast) {
                            Modifier.layerBackdrop(compositedBackdrop)
                        } else {
                            Modifier
                        },
                    ),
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

            // Ordered declarative overlay stack: only the outermost GlassScene renders the host
            // so overlays from nested pages always rise above persistent app-level chrome such as
            // GlassNavigationBar and GlassNavigationRail, sampling their composited output.
            if (ownsOverlayHost && compositedBackdrop != null) {
                val sortedEntries = if (overlayHost.entries.isEmpty()) {
                    emptyList()
                } else {
                    overlayHost.entries.sortedBy { it.layer.zIndex }
                }
                val topmostDismiss = sortedEntries.lastOrNull { it.onDismissRequest != null }?.onDismissRequest
                GlassOverlayBackHandler(
                    enabled = topmostDismiss != null,
                    onDismissRequest = { topmostDismiss?.invoke() },
                )
                if (sortedEntries.isNotEmpty() || toastState != null) {
                    CompositionLocalProvider(
                        LocalInsideGlassOverlayHost provides true,
                        LocalGlassSceneBackdrop provides compositedBackdrop,
                        LocalGlassCompositedBackdrop provides compositedBackdrop,
                        LocalGlassEffectContainer provides GlassEffectContainerState(compositedBackdrop, 12.dp),
                    ) {
                        sortedEntries.forEach { entry ->
                            key(entry.key) {
                                Box(modifier = Modifier.matchParentSize()) {
                                    entry.content(this, compositedBackdrop)
                                }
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
    onDismissRequest: (() -> Unit)? = null,
    content: @Composable BoxScope.(backdrop: Backdrop?) -> Unit,
) {
    val host = LocalGlassOverlayHost.current
    if (host != null) {
        val latestContent by rememberUpdatedState(content)
        val stableContent = remember(key) {
            val block: @Composable BoxScope.(Backdrop?) -> Unit = { backdrop ->
                latestContent(this, backdrop)
            }
            block
        }
        val latestDismiss by rememberUpdatedState(onDismissRequest)
        val stableDismiss: (() -> Unit)? = if (onDismissRequest != null) {
            remember(key) { { latestDismiss?.invoke() } }
        } else {
            null
        }
        SideEffect {
            if (active) {
                host.upsert(GlassOverlayEntry(key, layer, stableContent, stableDismiss))
            } else {
                host.remove(key)
            }
        }
        DisposableEffect(host, key) {
            onDispose { host.remove(key) }
        }
    } else if (active) {
        if (onDismissRequest != null) {
            GlassOverlayBackHandler(enabled = true, onDismissRequest = onDismissRequest)
        }
        val fallbackBackdrop = LocalGlassCompositedBackdrop.current ?: LocalGlassSceneBackdrop.current
        CompositionLocalProvider(LocalInsideGlassOverlayHost provides true) {
            Box(modifier = Modifier.fillMaxSize()) {
                content(this, fallbackBackdrop)
            }
        }
    }
}

/**
 * Registers an animated overlay into [LocalGlassOverlayHost] with full enter/exit lifecycle:
 * keeps the entry mounted while [visible] is true OR while its exit transition is still running,
 * and provides the shared [MutableTransitionState] via [LocalGlassOverlayVisibleState] so enter
 * transitions always animate smoothly from `false -> true` on mount.
 */
@Composable
internal fun GlassAnimatedOverlayRegistration(
    key: Any,
    layer: GlassOverlayLayer,
    visible: Boolean,
    onDismissRequest: (() -> Unit)? = null,
    immediateExit: Boolean = false,
    content: @Composable BoxScope.(backdrop: Backdrop?) -> Unit,
) {
    var cycle by remember(key) { androidx.compose.runtime.mutableIntStateOf(0) }
    var wasVisible by remember(key) { mutableStateOf(false) }
    if (visible && !wasVisible && immediateExit) {
        cycle++
    }
    wasVisible = visible
    val visibleState = remember(key, cycle) { MutableTransitionState(false) }
    visibleState.targetState = visible
    val keepAlive = visible || (!immediateExit && (visibleState.currentState || !visibleState.isIdle))
    if (!visible && immediateExit && visibleState.currentState) {
        cycle++
    }
    GlassOverlayRegistration(
        key = key,
        layer = layer,
        active = keepAlive,
        onDismissRequest = if (visible) onDismissRequest else null,
    ) { backdrop ->
        CompositionLocalProvider(LocalGlassOverlayVisibleState provides visibleState) {
            content(this, backdrop)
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
    GlassAnimatedOverlayRegistration(
        key = key,
        layer = GlassOverlayLayer.Sheet,
        visible = visible,
        onDismissRequest = onDismissRequest,
    ) { backdrop ->
        GlassSheet(
            visible = visible,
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

/** SwiftUI 27 `.fullScreenCover(isPresented:content:)` modifier registered in [GlassScene]'s layer stack. */
fun Modifier.glassFullScreenCover(
    visible: Boolean,
    title: String,
    onDismissRequest: () -> Unit,
    content: @Composable androidx.compose.foundation.layout.ColumnScope.() -> Unit,
): Modifier = composed {
    val key = remember { Any() }
    GlassAnimatedOverlayRegistration(
        key = key,
        layer = GlassOverlayLayer.FullScreenCover,
        visible = visible,
        onDismissRequest = onDismissRequest,
    ) { backdrop ->
        GlassFullScreenCover(
            visible = visible,
            title = title,
            onDismissRequest = onDismissRequest,
            backdrop = backdrop,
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
    GlassAnimatedOverlayRegistration(
        key = key,
        layer = GlassOverlayLayer.Alert,
        visible = visible,
        onDismissRequest = onDismissRequest,
    ) { backdrop ->
        GlassAlert(
            visible = visible,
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
    GlassAnimatedOverlayRegistration(
        key = key,
        layer = GlassOverlayLayer.ConfirmationDialog,
        visible = visible,
        onDismissRequest = onDismissRequest,
    ) { backdrop ->
        GlassConfirmationDialog(
            visible = visible,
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
    GlassAnimatedOverlayRegistration(
        key = key,
        layer = GlassOverlayLayer.Popover,
        visible = visible,
        onDismissRequest = onDismissRequest,
    ) { backdrop ->
        GlassPopover(
            visible = visible,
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
    glass: LiquidGlassEffect = LiquidGlassEffect.Regular.withRole(GlassSurfaceRole.ContextMenu),
    preferredEdge: GlassAnchorEdge = GlassAnchorEdge.Bottom,
    anchorKey: Any? = null,
): Modifier = composed {
    val key = remember { Any() }
    val registry = LocalGlassAnchorRegistry.current
    var hostBounds by remember { mutableStateOf<Rect?>(null) }
    val resolvedAnchor = registry?.boundsOf(anchorKey) ?: hostBounds
    GlassAnimatedOverlayRegistration(
        key = key,
        layer = GlassOverlayLayer.ContextMenu,
        visible = expanded && items.isNotEmpty(),
        onDismissRequest = onDismissRequest,
    ) { backdrop ->
        GlassContextMenu(
            expanded = expanded && items.isNotEmpty(),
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
    GlassAnimatedOverlayRegistration(
        key = key,
        layer = GlassOverlayLayer.Toast,
        visible = visible && text.isNotBlank(),
        onDismissRequest = {
            longPressed = false
            visible = false
        },
    ) { backdrop ->
        AnchoredOverlayContainer(
            anchorBoundsInWindow = hostBounds,
            preferredEdge = preferredEdge,
            dismissContentDescription = "Dismiss tooltip",
            onDismissRequest = {
                longPressed = false
                visible = false
            },
        ) {
            GlassTooltip(text = text, backdrop = backdrop, visible = visible && text.isNotBlank())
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
