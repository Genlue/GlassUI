# Overlays & Menus

All floating menus sample the page backdrop through `LiquidGlass.Overlay` and the `ContextMenu` / `Popover` / `Modal` role tables. There is one menu implementation: `GlassDropdownField`, `GlassIconMenu`, `GlassContextMenu` and `GlassPopover`.

## Dropdowns & Icon Menus

```kotlin
GlassDropdownField(
    title = "Bluetooth log level",
    summary = "Output verbosity",
    items = listOf("Info", "Debug", "Trace"),
    selectedIndex = logLevel,
    onSelectedIndexChange = { logLevel = it },
    backdrop = pageBackdrop,
)

GlassIconMenu(
    sections = listOf(
        GlassMenuSection(title = "Sort", items = listOf(
            GlassMenuItem("Newest", onClick = { sort = 0 }, selected = sort == 0),
            GlassMenuItem("Oldest", onClick = { sort = 1 }, selected = sort == 1),
        )),
    ),
    backdrop = pageBackdrop,
    contentDescription = "Sort options",
) { open ->
    IconButton(onClick = open) { Icon(GlassIcons.Symbol.More.toImageVector(), contentDescription = null) }
}
```

## Responsive Toolbar Overflow

`GlassToolbarOverflowMenu` measures its available width, keeps the last `pinnedTailCount` actions at the tail, and automatically folds leading actions into the `...` menu. `items` remain overflow-only entries for a simple toolbar.

```kotlin
GlassToolbarOverflowMenu(
    items = emptyList(),
    actions = listOf(
        GlassContextMenuItem("Share", icon = shareIcon, onClick = { share() }),
        GlassContextMenuItem("Export", icon = exportIcon, onClick = { export() }),
        GlassContextMenuItem("Favorite", icon = starIcon, onClick = { star() }),
    ),
    pinnedTailCount = 1,
    backdrop = chromeBackdrop,
    menuBackdrop = pageBackdrop,
)
```

## Context Menu, Popover, Sheet & Alerts (Declarative, Trigger-Anchored)

Inside a `GlassScene`, attach SwiftUI 27-style modifiers directly on triggers — no manual `backdrop` or `zIndex` wiring needed. Overlays automatically anchor to their trigger (auto-flipping near screen edges and clamping inside `safeDrawing` insets) and animate outward from the trigger's `TransformOrigin`:

```kotlin
val nameState = rememberTextFieldState("Optical v2.7")

GlassButton(
    text = "Actions",
    onClick = { showMenu = true },
    modifier = Modifier.glassContextMenu(
        expanded = showMenu,
        items = items,
        onDismissRequest = { showMenu = false },
    ),
)

GlassButton(
    text = "Inspector",
    onClick = { showPopover = true },
    modifier = Modifier.glassPopover(
        visible = showPopover,
        onDismissRequest = { showPopover = false },
    ) {
        Text("Live anchored popover")
    },
)

// Root-level alert with built-in TextFieldState support:
Modifier.glassAlert(
    visible = showAlert,
    title = "Rename Snapshot",
    inputState = nameState,
    inputPlaceholder = "Snapshot name",
    onConfirm = { save(nameState.text.toString()) },
    onDismissRequest = { showAlert = false },
)
```

For detached triggers (e.g. a button inside a nested card opening a scene-level overlay), mark the trigger with `Modifier.glassAnchor("myTrigger")` and pass `anchorKey = "myTrigger"` to `Modifier.glassPopover` / `Modifier.glassContextMenu`.

`GlassPopover` wraps its content's intrinsic width (no forced minimum), caps at `300 dp`, and wraps long text naturally. `GlassSheet` keeps a comfortable tappable scrim strip above the `Large` detent on short screens. `GlassSheet`, `GlassAlert` and `GlassConfirmationDialog` share the `GlassSurfaceRole.Modal` AppleGlass blur/face range plus `LiquidGlassTokens.modalScrim` (a dimmer only, never tinting the panel itself) so underlying page text stays muted. Every floating role (`Modal`, `Popover`, `ContextMenu`, `Toast`, `Toolbar`, `Chrome`, `TabBar`, `ControlLens`) resolves to the same neutral grey tint family (`#F2F2F7` light / `#8E8E8E` dark) and one AppleGlass-17 face, so sheets, dialogs, popovers, menus and toasts never render as pure black or pure white slabs.

| Component | SwiftUI 27 counterpart |
| --- | --- |
| `GlassContextMenu` / `Modifier.glassContextMenu` | `.contextMenu` (trigger-anchored, zero focus steal) |
| `GlassPopover` / `Modifier.glassPopover` | `.popover` (trigger-anchored, auto-flip) |
| `GlassSheet` / `Modifier.glassSheet` | `.sheet` with `.presentationDetents` (`Auto` / `Medium` / `Large`) |
| `GlassAlert` / `Modifier.glassAlert` | `.alert` with built-in `inputState` support |
| `GlassConfirmationDialog` / `Modifier.glassConfirmationDialog` | `.confirmationDialog` |
| `GlassFullScreenCover` | `.fullScreenCover` |
| `GlassDisclosureGroup` | `DisclosureGroup` |
| `GlassTooltip` / `Modifier.glassHelp` | `.help` (trigger-anchored tooltip) |

Share sheets, photo pickers and document importers are platform/app flows, not library components. Compose them from `GlassSheet`, `GlassListRow`, `GlassButton` and the platform's own picker/share APIs, with app-owned items and callbacks. The library intentionally ships no OS-only scenes such as Dynamic Island or a mock desktop widget.
