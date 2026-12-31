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

## Context Menu, Popover, Sheet & Alerts

| Component | SwiftUI 27 counterpart |
| --- | --- |
| `GlassContextMenu` | `.contextMenu` (right click / long press) |
| `GlassPopover` | `.popover` |
| `GlassSheet` | `.sheet` with `.presentationDetents` (`Auto` / `Medium` / `Large`) |
| `GlassAlert` | `.alert` with optional text field |
| `GlassConfirmationDialog` | `.confirmationDialog` |
| `GlassFullScreenCover` | `.fullScreenCover` |
| `GlassDisclosureGroup` | `DisclosureGroup` |

Sheet, alert and dialog labels are parameters (`doneLabel`, `confirmText`, `cancelText`, `inputPlaceholder`, etc.) with locale-neutral English defaults.

## Tooltips and app-level flows

`GlassTooltipBox` and `GlassTooltip` provide anchored tooltip feedback.

Share sheets, photo pickers and document importers are platform/app flows, not library components. Compose them from `GlassSheet`, `GlassListRow`, `GlassButton` and the platform's own picker/share APIs, with app-owned items and callbacks. The library intentionally ships no OS-only scenes such as Dynamic Island or a mock desktop widget.
