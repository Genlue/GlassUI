# Glass Components

`glassui-glass` implements the SwiftUI 27 / iOS 27 Liquid Glass control, navigation, overlay and data surface set on top of one AppleGlass optical core (`LiquidGlass` + `glassEffect`).

## Components

| Family | Components |
| --- | --- |
| [Controls & Actions](./glasscontrols) | `GlassButton`, `GlassMenuButton`, `GlassLink`, `GlassControlGroup`, `ProvideGlassSwitch`, `GlassToggle`, `GlassSlider`, `GlassSegmentedPicker`, `GlassDivider`, `GlassLabel`, `GlassLabeledContent`, `GlassFormSection`, `GlassGroupBox` |
| [Inputs & Selectors](./glassinputsselectors) | `GlassSearchField`, `GlassSecureField`, `GlassTextEditor`, `GlassSearchScopeBar`, `GlassColorPicker`, `GlassStepper`, `GlassPicker`, `GlassInlinePicker`, `GlassWheelPicker`, `GlassNumberPicker`, `GlassDatePicker`, `GlassMultiDatePicker`, `GlassTimePicker`, `GlassGauge`, `GlassLinearGauge`, `GlassProgressView` |
| [Overlays & Menus](./glassoverlays) | `GlassDropdownField`, `GlassIconMenu`, `GlassContextMenu`, `GlassToolbarOverflowMenu`, `GlassPopover`, `GlassSheet`, `GlassAlert`, `GlassConfirmationDialog`, `GlassDisclosureGroup`, `GlassFullScreenCover`, `GlassTooltipBox`, `GlassTooltip` |
| [Data & Navigation Views](./glassdataviews) | `GlassTable`, `GlassSplitView`, `GlassInspector`, `GlassTreeView`, `GlassTabView`, `GlassBadge`, `GlassEmptyState`, charts, `GlassDisclosureGroup`, `GlassSwipeRow`, `GlassReorderList`, `GlassDropZone`, `GlassImageFrame` |
| [Appearance & Tokens](./glassappearance) | `GlassUITheme`, the 12 canonical `GlassSurfaceRole` tables, Reduce Transparency, inactive window softening, and the visual regression runner |
| [GlassIconButton](./glassiconbutton) | Round glass icon action |
| [GlassTopAppBar](./glasstopappbar) | Collapsing glass top bar |
| [GlassNavigationBar](./glassnavigationbar) | Floating glass navigation bar |
| [GlassNavigationRail](./glassnavigationrail) | Floating glass sidebar |
| [GlassSearchOverlay](./glasssearchoverlay) | Full-screen glass search overlay |
| [GlassTabRow](./glasstabrow) | Independent glass tab pills |
| [GlassDialog](./glassdialog) | Glass dialog over a scrim |
| [GlassBottomSheet](./glassbottomsheet) | Attached glass bottom sheet |
| [GlassCard](./glasscard) | Solid content card |

## Setup

See [Glass Surfaces](/guide/glass#setup) for dependencies and backdrop sampling. Icons come from the single `glassui-icons-symbol` set through `GlassIcons.Symbol`; `GlassSymbols` is a thin compatibility facade over those symbols.

## Appearance Root

```kotlin
GlassUITheme(
    clarity = 0.5f,
    reduceTransparency = false,
    appearsActive = true,
) { AppContent() }
```

The sampled backdrop must exclude the glass surface itself. See [Appearance & Tokens](./glassappearance) and [Background Sampling](/guide/glass#background-sampling).
