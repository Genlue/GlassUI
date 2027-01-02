//! Unified Semantics & Accessibility Tree (Charter Chapter 12).
//!
//! Decouples accessibility semantics from rendering and input routing while bridging
//! directly into platform accessibility services (Windows UI Automation).

use glass_core::Rect;

/// Unified cross-platform semantic role (Charter 12.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticRole {
    Window,
    Group,
    Button,
    Checkbox,
    Switch,
    Slider,
    TextField,
    Text,
    List,
    ListItem,
    Tab,
    Menu,
    Dialog,
    Image,
    Progress,
    Custom,
}

impl SemanticRole {
    /// Maps a semantic role to its Windows UI Automation control type id.
    pub const fn to_uia_control_type(self) -> i32 {
        use crate::uia::control_types as ct;
        match self {
            Self::Window | Self::Dialog => ct::WINDOW,
            Self::Button => ct::BUTTON,
            Self::Tab => ct::TAB_ITEM,
            Self::Checkbox | Self::Switch => ct::CHECKBOX,
            Self::Slider => ct::SLIDER,
            Self::TextField => ct::EDIT,
            Self::Text => ct::TEXT,
            Self::List => ct::LIST,
            Self::ListItem => ct::LIST_ITEM,
            Self::Menu => ct::MENU,
            Self::Image => ct::IMAGE,
            Self::Progress => ct::PROGRESS,
            Self::Group | Self::Custom => ct::GROUP,
        }
    }
}

/// Accessible state flags for a [`SemanticNode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SemanticState {
    pub enabled: bool,
    pub focused: bool,
    pub selected: bool,
    pub checked: Option<bool>,
    pub expanded: Option<bool>,
    pub modal: bool,
}

/// Accessible actions supported by a [`SemanticNode`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SemanticAction {
    Activate,
    Focus,
    Increment,
    Decrement,
    Dismiss,
    Custom(String),
}

/// Declarative per-element accessibility overrides attached via `Element::accessibility_*`.
#[derive(Debug, Clone, Default)]
pub struct SemanticOverride {
    pub role: Option<SemanticRole>,
    pub label: Option<String>,
    pub value: Option<String>,
    pub hint: Option<String>,
    pub hidden: bool,
    pub merge_descendants: bool,
    pub custom_actions: Vec<String>,
}

/// One node in the unified accessibility semantic tree (Charter 12.1).
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticNode {
    pub id: u32,
    pub key: Option<String>,
    pub role: SemanticRole,
    pub label: String,
    pub value: Option<String>,
    /// Numeric range metadata `(current, min, max)` for sliders (`IRangeValueProvider`).
    pub range_value: Option<(f64, f64, f64)>,
    pub hint: Option<String>,
    pub state: SemanticState,
    pub actions: Vec<SemanticAction>,
    pub focusable: bool,
    pub parent: Option<u32>,
    pub children: Vec<u32>,
    pub geometry: Rect,
}

/// Snapshot of the runtime's unified semantic tree.
#[derive(Debug, Clone, Default)]
pub struct SemanticTree {
    pub nodes: Vec<SemanticNode>,
    pub roots: Vec<u32>,
}

impl SemanticTree {
    pub fn find_by_key(&self, key: &str) -> Option<&SemanticNode> {
        self.nodes
            .iter()
            .find(|n| n.key.as_deref() == Some(key))
    }

    pub fn find_by_id(&self, id: u32) -> Option<&SemanticNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
