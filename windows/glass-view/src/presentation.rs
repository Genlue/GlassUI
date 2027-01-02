//! Unified Presentation System model (Charter 8.5).
//!
//! Provides a single coherent view over Menu, Popover, Sheet, FullScreenCover, Alert,
//! ActionSheet, Toast, Tooltip, and decorative Overlay layers — including modality,
//! focus-trap ownership, Escape/outside-click dismissal semantics, and lifecycle phase.

use glass_core::Rect;

/// Semantic presentation layer kind (Charter 8.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PresentationKind {
    Overlay,
    Popover,
    Sheet,
    FullScreenCover,
    Menu,
    Alert,
    ActionSheet,
    Toast,
    Tooltip,
}

impl PresentationKind {
    /// Whether this presentation blocks interaction with content beneath it.
    pub const fn is_modal(self) -> bool {
        matches!(
            self,
            Self::Sheet | Self::FullScreenCover | Self::Alert | Self::ActionSheet
        )
    }

    /// Whether keyboard Tab traversal is trapped inside this presentation.
    pub const fn traps_focus(self) -> bool {
        matches!(
            self,
            Self::Popover
                | Self::Sheet
                | Self::FullScreenCover
                | Self::Menu
                | Self::Alert
                | Self::ActionSheet
        )
    }

    /// Whether pressing Escape dismisses this presentation by default.
    pub const fn dismiss_on_escape(self) -> bool {
        matches!(
            self,
            Self::Popover
                | Self::Sheet
                | Self::FullScreenCover
                | Self::Menu
                | Self::Alert
                | Self::ActionSheet
        )
    }

    /// Whether clicking outside the presentation panel dismisses it.
    pub const fn dismiss_on_outside_click(self) -> bool {
        matches!(self, Self::Popover | Self::Menu | Self::Sheet | Self::ActionSheet)
    }
}

/// Lifecycle phase of a presented layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PresentationPhase {
    Entering,
    Presented,
    Exiting,
}

/// Snapshot of one active or exiting presentation layer managed by `Runtime`.
#[derive(Debug, Clone, PartialEq)]
pub struct PresentationEntry {
    pub kind: PresentationKind,
    pub phase: PresentationPhase,
    pub modal: bool,
    pub traps_focus: bool,
    pub dismiss_on_escape: bool,
    pub dismiss_on_outside_click: bool,
    pub anchor_key: Option<String>,
    pub rect: Rect,
    pub saved_focus_id: Option<u32>,
}
