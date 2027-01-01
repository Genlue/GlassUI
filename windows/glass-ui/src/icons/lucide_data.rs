//! Lucide icon geometry — GENERATED FILE, DO NOT EDIT BY HAND.
//!
//! Source: Lucide <https://lucide.dev> (lucide-static v0.469.0), ISC licence.
//! See `windows/glass-ui/icons/LICENSE-LUCIDE.txt`; regenerate with
//! `python windows/glass-ui/icons/gen_lucide.py`.
//!
//! Every glyph is the verbatim Lucide 24x24 grid outline (stroke-width 2, round caps
//! and joins), stored as SVG path `d` strings. `svg.rs` parses them into Direct2D
//! path geometry and optically normalises each glyph to its ink bounding box.

#![allow(clippy::match_same_arms)]
#![allow(dead_code)]

use super::super::primitives::Icon;

/// One Lucide glyph: the Rust `Icon` variant it backs, its Lucide name and its path data.
pub(crate) struct Glyph {
    pub variant: Icon,
    pub lucide: &'static str,
    pub paths: &'static [&'static str],
}

/// Ordered table of every bundled glyph.
pub(crate) static GLYPHS: &[Glyph] = &[
    // Home
    Glyph {
        variant: Icon::Home,
        lucide: "house",
        paths: &[
            "M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8",
            "M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
        ],
    },
    // Grid / app launcher
    Glyph {
        variant: Icon::Grid,
        lucide: "layout-grid",
        paths: &[
            "M 4 3 H 9 A 1 1 0 0 1 10 4 V 9 A 1 1 0 0 1 9 10 H 4 A 1 1 0 0 1 3 9 V 4 A 1 1 0 0 1 4 3 Z",
            "M 15 3 H 20 A 1 1 0 0 1 21 4 V 9 A 1 1 0 0 1 20 10 H 15 A 1 1 0 0 1 14 9 V 4 A 1 1 0 0 1 15 3 Z",
            "M 15 14 H 20 A 1 1 0 0 1 21 15 V 20 A 1 1 0 0 1 20 21 H 15 A 1 1 0 0 1 14 20 V 15 A 1 1 0 0 1 15 14 Z",
            "M 4 14 H 9 A 1 1 0 0 1 10 15 V 20 A 1 1 0 0 1 9 21 H 4 A 1 1 0 0 1 3 20 V 15 A 1 1 0 0 1 4 14 Z",
        ],
    },
    // Sparkles / AI
    Glyph {
        variant: Icon::Sparkle,
        lucide: "sparkles",
        paths: &[
            "M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z",
            "M20 3v4",
            "M22 5h-4",
            "M4 17v2",
            "M5 18H3",
        ],
    },
    // Alias of Sparkle
    Glyph {
        variant: Icon::Sparkles,
        lucide: "sparkles",
        paths: &[
            "M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z",
            "M20 3v4",
            "M22 5h-4",
            "M4 17v2",
            "M5 18H3",
        ],
    },
    // Two-column / layout
    Glyph {
        variant: Icon::Columns,
        lucide: "columns-2",
        paths: &[
            "M 5 3 H 19 A 2 2 0 0 1 21 5 V 19 A 2 2 0 0 1 19 21 H 5 A 2 2 0 0 1 3 19 V 5 A 2 2 0 0 1 5 3 Z",
            "M12 3v18",
        ],
    },
    // Search
    Glyph {
        variant: Icon::Search,
        lucide: "search",
        paths: &[
            "M 3 11 C 3 6.5817 6.5817 3 11 3 C 15.4183 3 19 6.5817 19 11 C 19 15.4183 15.4183 19 11 19 C 6.5817 19 3 15.4183 3 11 Z",
            "m21 21-4.3-4.3",
        ],
    },
    // Notifications
    Glyph {
        variant: Icon::Bell,
        lucide: "bell",
        paths: &[
            "M10.268 21a2 2 0 0 0 3.464 0",
            "M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326",
        ],
    },
    // Sliders / preferences
    Glyph {
        variant: Icon::Sliders,
        lucide: "sliders-horizontal",
        paths: &[
            "M 21 4 L 14 4",
            "M 10 4 L 3 4",
            "M 21 12 L 12 12",
            "M 8 12 L 3 12",
            "M 21 20 L 16 20",
            "M 12 20 L 3 20",
            "M 14 2 L 14 6",
            "M 8 10 L 8 14",
            "M 16 18 L 16 22",
        ],
    },
    // Add
    Glyph {
        variant: Icon::Plus,
        lucide: "plus",
        paths: &[
            "M5 12h14",
            "M12 5v14",
        ],
    },
    // Remove
    Glyph {
        variant: Icon::Minus,
        lucide: "minus",
        paths: &[
            "M5 12h14",
        ],
    },
    // Minimise (traffic light)
    Glyph {
        variant: Icon::Minimize,
        lucide: "minus",
        paths: &[
            "M5 12h14",
        ],
    },
    // Close
    Glyph {
        variant: Icon::Close,
        lucide: "x",
        paths: &[
            "M18 6 6 18",
            "m6 6 12 12",
        ],
    },
    // Copy
    Glyph {
        variant: Icon::Copy,
        lucide: "copy",
        paths: &[
            "M 10 8 H 20 A 2 2 0 0 1 22 10 V 20 A 2 2 0 0 1 20 22 H 10 A 2 2 0 0 1 8 20 V 10 A 2 2 0 0 1 10 8 Z",
            "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2",
        ],
    },
    // Palette / appearance
    Glyph {
        variant: Icon::Palette,
        lucide: "palette",
        paths: &[
            "M 13 6.5 C 13 6.2239 13.2239 6 13.5 6 C 13.7761 6 14 6.2239 14 6.5 C 14 6.7761 13.7761 7 13.5 7 C 13.2239 7 13 6.7761 13 6.5 Z",
            "M 17 10.5 C 17 10.2239 17.2239 10 17.5 10 C 17.7761 10 18 10.2239 18 10.5 C 18 10.7761 17.7761 11 17.5 11 C 17.2239 11 17 10.7761 17 10.5 Z",
            "M 8 7.5 C 8 7.2239 8.2239 7 8.5 7 C 8.7761 7 9 7.2239 9 7.5 C 9 7.7761 8.7761 8 8.5 8 C 8.2239 8 8 7.7761 8 7.5 Z",
            "M 6 12.5 C 6 12.2239 6.2239 12 6.5 12 C 6.7761 12 7 12.2239 7 12.5 C 7 12.7761 6.7761 13 6.5 13 C 6.2239 13 6 12.7761 6 12.5 Z",
            "M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z",
        ],
    },
    // Delete
    Glyph {
        variant: Icon::Trash,
        lucide: "trash-2",
        paths: &[
            "M3 6h18",
            "M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6",
            "M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2",
            "M 10 11 L 10 17",
            "M 14 11 L 14 17",
        ],
    },
    // Check / confirm
    Glyph {
        variant: Icon::Check,
        lucide: "check",
        paths: &[
            "M20 6 9 17l-5-5",
        ],
    },
    // Share
    Glyph {
        variant: Icon::Share,
        lucide: "share-2",
        paths: &[
            "M 15 5 C 15 3.3431 16.3431 2 18 2 C 19.6569 2 21 3.3431 21 5 C 21 6.6569 19.6569 8 18 8 C 16.3431 8 15 6.6569 15 5 Z",
            "M 3 12 C 3 10.3431 4.3431 9 6 9 C 7.6569 9 9 10.3431 9 12 C 9 13.6569 7.6569 15 6 15 C 4.3431 15 3 13.6569 3 12 Z",
            "M 15 19 C 15 17.3431 16.3431 16 18 16 C 19.6569 16 21 17.3431 21 19 C 21 20.6569 19.6569 22 18 22 C 16.3431 22 15 20.6569 15 19 Z",
            "M 8.59 13.51 L 15.42 17.49",
            "M 15.41 6.51 L 8.59 10.49",
        ],
    },
    // Favourite
    Glyph {
        variant: Icon::Heart,
        lucide: "heart",
        paths: &[
            "M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z",
        ],
    },
    // Bookmark
    Glyph {
        variant: Icon::Bookmark,
        lucide: "bookmark",
        paths: &[
            "m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z",
        ],
    },
    // Play
    Glyph {
        variant: Icon::Play,
        lucide: "play",
        paths: &[
            "M 6 3 L 20 12 L 6 21 L 6 3 Z",
        ],
    },
    // Star / featured
    Glyph {
        variant: Icon::Star,
        lucide: "star",
        paths: &[
            "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z",
        ],
    },
    // Download
    Glyph {
        variant: Icon::Download,
        lucide: "download",
        paths: &[
            "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4",
            "M 7 10 L 12 15 L 17 10",
            "M 12 15 L 12 3",
        ],
    },
    // More
    Glyph {
        variant: Icon::More,
        lucide: "ellipsis",
        paths: &[
            "M 11 12 C 11 11.4477 11.4477 11 12 11 C 12.5523 11 13 11.4477 13 12 C 13 12.5523 12.5523 13 12 13 C 11.4477 13 11 12.5523 11 12 Z",
            "M 18 12 C 18 11.4477 18.4477 11 19 11 C 19.5523 11 20 11.4477 20 12 C 20 12.5523 19.5523 13 19 13 C 18.4477 13 18 12.5523 18 12 Z",
            "M 4 12 C 4 11.4477 4.4477 11 5 11 C 5.5523 11 6 11.4477 6 12 C 6 12.5523 5.5523 13 5 13 C 4.4477 13 4 12.5523 4 12 Z",
        ],
    },
    // Alias of More
    Glyph {
        variant: Icon::Ellipsis,
        lucide: "ellipsis",
        paths: &[
            "M 11 12 C 11 11.4477 11.4477 11 12 11 C 12.5523 11 13 11.4477 13 12 C 13 12.5523 12.5523 13 12 13 C 11.4477 13 11 12.5523 11 12 Z",
            "M 18 12 C 18 11.4477 18.4477 11 19 11 C 19.5523 11 20 11.4477 20 12 C 20 12.5523 19.5523 13 19 13 C 18.4477 13 18 12.5523 18 12 Z",
            "M 4 12 C 4 11.4477 4.4477 11 5 11 C 5.5523 11 6 11.4477 6 12 C 6 12.5523 5.5523 13 5 13 C 4.4477 13 4 12.5523 4 12 Z",
        ],
    },
    // Folder
    Glyph {
        variant: Icon::Folder,
        lucide: "folder",
        paths: &[
            "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z",
        ],
    },
    // Open folder
    Glyph {
        variant: Icon::FolderOpen,
        lucide: "folder-open",
        paths: &[
            "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2",
        ],
    },
    // Link
    Glyph {
        variant: Icon::Link,
        lucide: "link",
        paths: &[
            "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71",
            "M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71",
        ],
    },
    // Refresh
    Glyph {
        variant: Icon::Refresh,
        lucide: "refresh-cw",
        paths: &[
            "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8",
            "M21 3v5h-5",
            "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16",
            "M8 16H3v5",
        ],
    },
    // Chevron left
    Glyph {
        variant: Icon::ChevronLeft,
        lucide: "chevron-left",
        paths: &[
            "m15 18-6-6 6-6",
        ],
    },
    // Chevron up
    Glyph {
        variant: Icon::ChevronUp,
        lucide: "chevron-up",
        paths: &[
            "m18 15-6-6-6 6",
        ],
    },
    // Chevron down
    Glyph {
        variant: Icon::ChevronDown,
        lucide: "chevron-down",
        paths: &[
            "m6 9 6 6 6-6",
        ],
    },
    // Chevron right
    Glyph {
        variant: Icon::ChevronRight,
        lucide: "chevron-right",
        paths: &[
            "m9 18 6-6-6-6",
        ],
    },
    // Visible
    Glyph {
        variant: Icon::Eye,
        lucide: "eye",
        paths: &[
            "M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0",
            "M 9 12 C 9 10.3431 10.3431 9 12 9 C 13.6569 9 15 10.3431 15 12 C 15 13.6569 13.6569 15 12 15 C 10.3431 15 9 13.6569 9 12 Z",
        ],
    },
    // Hidden
    Glyph {
        variant: Icon::EyeOff,
        lucide: "eye-off",
        paths: &[
            "M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49",
            "M14.084 14.158a3 3 0 0 1-4.242-4.242",
            "M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143",
            "m2 2 20 20",
        ],
    },
    // Information
    Glyph {
        variant: Icon::Info,
        lucide: "info",
        paths: &[
            "M 2 12 C 2 6.4772 6.4772 2 12 2 C 17.5228 2 22 6.4772 22 12 C 22 17.5228 17.5228 22 12 22 C 6.4772 22 2 17.5228 2 12 Z",
            "M12 16v-4",
            "M12 8h.01",
        ],
    },
    // Warning
    Glyph {
        variant: Icon::Warning,
        lucide: "triangle-alert",
        paths: &[
            "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3",
            "M12 9v4",
            "M12 17h.01",
        ],
    },
    // Eyedropper / colour picker
    Glyph {
        variant: Icon::Eyedropper,
        lucide: "pipette",
        paths: &[
            "m2 22 1-1h3l9-9",
            "M3 21v-3l9-9",
            "m15 6 3.4-3.4a2.1 2.1 0 1 1 3 3L18 9l.4.4a2.1 2.1 0 1 1-3 3l-3.8-3.8a2.1 2.1 0 1 1 3-3l.4.4Z",
        ],
    },
    // Light appearance
    Glyph {
        variant: Icon::Sun,
        lucide: "sun",
        paths: &[
            "M 8 12 C 8 9.7909 9.7909 8 12 8 C 14.2091 8 16 9.7909 16 12 C 16 14.2091 14.2091 16 12 16 C 9.7909 16 8 14.2091 8 12 Z",
            "M12 2v2",
            "M12 20v2",
            "m4.93 4.93 1.41 1.41",
            "m17.66 17.66 1.41 1.41",
            "M2 12h2",
            "M20 12h2",
            "m6.34 17.66-1.41 1.41",
            "m19.07 4.93-1.41 1.41",
        ],
    },
    // Dark appearance
    Glyph {
        variant: Icon::Moon,
        lucide: "moon",
        paths: &[
            "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z",
        ],
    },
    // Lock / secure
    Glyph {
        variant: Icon::Lock,
        lucide: "lock",
        paths: &[
            "M 5 11 H 19 A 2 2 0 0 1 21 13 V 20 A 2 2 0 0 1 19 22 H 5 A 2 2 0 0 1 3 20 V 13 A 2 2 0 0 1 5 11 Z",
            "M7 11V7a5 5 0 0 1 10 0v4",
        ],
    },
    // Settings
    Glyph {
        variant: Icon::Gear,
        lucide: "settings",
        paths: &[
            "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z",
            "M 9 12 C 9 10.3431 10.3431 9 12 9 C 13.6569 9 15 10.3431 15 12 C 15 13.6569 13.6569 15 12 15 C 10.3431 15 9 13.6569 9 12 Z",
        ],
    },
    // Left sidebar
    Glyph {
        variant: Icon::SidebarLeft,
        lucide: "panel-left",
        paths: &[
            "M 5 3 H 19 A 2 2 0 0 1 21 5 V 19 A 2 2 0 0 1 19 21 H 5 A 2 2 0 0 1 3 19 V 5 A 2 2 0 0 1 5 3 Z",
            "M9 3v18",
        ],
    },
    // Right sidebar
    Glyph {
        variant: Icon::SidebarRight,
        lucide: "panel-right",
        paths: &[
            "M 5 3 H 19 A 2 2 0 0 1 21 5 V 19 A 2 2 0 0 1 19 21 H 5 A 2 2 0 0 1 3 19 V 5 A 2 2 0 0 1 5 3 Z",
            "M15 3v18",
        ],
    },
    // Clock / recent
    Glyph {
        variant: Icon::Clock,
        lucide: "clock",
        paths: &[
            "M 2 12 C 2 6.4772 6.4772 2 12 2 C 17.5228 2 22 6.4772 22 12 C 22 17.5228 17.5228 22 12 22 C 6.4772 22 2 17.5228 2 12 Z",
            "M 12 6 L 12 12 L 16 14",
        ],
    },
    // User
    Glyph {
        variant: Icon::User,
        lucide: "user",
        paths: &[
            "M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2",
            "M 8 7 C 8 4.7909 9.7909 3 12 3 C 14.2091 3 16 4.7909 16 7 C 16 9.2091 14.2091 11 12 11 C 9.7909 11 8 9.2091 8 7 Z",
        ],
    },
    // Users / group
    Glyph {
        variant: Icon::Users,
        lucide: "users",
        paths: &[
            "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2",
            "M 5 7 C 5 4.7909 6.7909 3 9 3 C 11.2091 3 13 4.7909 13 7 C 13 9.2091 11.2091 11 9 11 C 6.7909 11 5 9.2091 5 7 Z",
            "M22 21v-2a4 4 0 0 0-3-3.87",
            "M16 3.13a4 4 0 0 1 0 7.75",
        ],
    },
    // Wallet
    Glyph {
        variant: Icon::Wallet,
        lucide: "wallet",
        paths: &[
            "M19 7V4a1 1 0 0 0-1-1H5a2 2 0 0 0 0 4h15a1 1 0 0 1 1 1v4h-3a2 2 0 0 0 0 4h3a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1",
            "M3 5v14a2 2 0 0 0 2 2h15a1 1 0 0 0 1-1v-4",
        ],
    },
    // Payment card
    Glyph {
        variant: Icon::CreditCard,
        lucide: "credit-card",
        paths: &[
            "M 4 5 H 20 A 2 2 0 0 1 22 7 V 17 A 2 2 0 0 1 20 19 H 4 A 2 2 0 0 1 2 17 V 7 A 2 2 0 0 1 4 5 Z",
            "M 2 10 L 22 10",
        ],
    },
    // Shopping cart
    Glyph {
        variant: Icon::ShoppingCart,
        lucide: "shopping-cart",
        paths: &[
            "M 7 21 C 7 20.4477 7.4477 20 8 20 C 8.5523 20 9 20.4477 9 21 C 9 21.5523 8.5523 22 8 22 C 7.4477 22 7 21.5523 7 21 Z",
            "M 18 21 C 18 20.4477 18.4477 20 19 20 C 19.5523 20 20 20.4477 20 21 C 20 21.5523 19.5523 22 19 22 C 18.4477 22 18 21.5523 18 21 Z",
            "M2.05 2.05h2l2.66 12.42a2 2 0 0 0 2 1.58h9.78a2 2 0 0 0 1.95-1.57l1.65-7.43H5.12",
        ],
    },
    // Shopping bag
    Glyph {
        variant: Icon::ShoppingBag,
        lucide: "shopping-bag",
        paths: &[
            "M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z",
            "M3 6h18",
            "M16 10a4 4 0 0 1-8 0",
        ],
    },
    // Map
    Glyph {
        variant: Icon::Map,
        lucide: "map",
        paths: &[
            "M14.106 5.553a2 2 0 0 0 1.788 0l3.659-1.83A1 1 0 0 1 21 4.619v12.764a1 1 0 0 1-.553.894l-4.553 2.277a2 2 0 0 1-1.788 0l-4.212-2.106a2 2 0 0 0-1.788 0l-3.659 1.83A1 1 0 0 1 3 19.381V6.618a1 1 0 0 1 .553-.894l4.553-2.277a2 2 0 0 1 1.788 0z",
            "M15 5.764v15",
            "M9 3.236v15",
        ],
    },
    // Location pin
    Glyph {
        variant: Icon::Location,
        lucide: "map-pin",
        paths: &[
            "M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0",
            "M 9 10 C 9 8.3431 10.3431 7 12 7 C 13.6569 7 15 8.3431 15 10 C 15 11.6569 13.6569 13 12 13 C 10.3431 13 9 11.6569 9 10 Z",
        ],
    },
    // Pin
    Glyph {
        variant: Icon::Pin,
        lucide: "pin",
        paths: &[
            "M12 17v5",
            "M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z",
        ],
    },
    // Work / briefcase
    Glyph {
        variant: Icon::Briefcase,
        lucide: "briefcase",
        paths: &[
            "M16 20V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16",
            "M 4 6 H 20 A 2 2 0 0 1 22 8 V 18 A 2 2 0 0 1 20 20 H 4 A 2 2 0 0 1 2 18 V 8 A 2 2 0 0 1 4 6 Z",
        ],
    },
    // Bus
    Glyph {
        variant: Icon::Bus,
        lucide: "bus",
        paths: &[
            "M8 6v6",
            "M15 6v6",
            "M2 12h19.6",
            "M18 18h3s.5-1.7.8-2.8c.1-.4.2-.8.2-1.2 0-.4-.1-.8-.2-1.2l-1.4-5C20.1 6.8 19.1 6 18 6H4a2 2 0 0 0-2 2v10h3",
            "M 5 18 C 5 16.8954 5.8954 16 7 16 C 8.1046 16 9 16.8954 9 18 C 9 19.1046 8.1046 20 7 20 C 5.8954 20 5 19.1046 5 18 Z",
            "M9 18h5",
            "M 14 18 C 14 16.8954 14.8954 16 16 16 C 17.1046 16 18 16.8954 18 18 C 18 19.1046 17.1046 20 16 20 C 14.8954 20 14 19.1046 14 18 Z",
        ],
    },
    // Bag
    Glyph {
        variant: Icon::Bag,
        lucide: "shopping-bag",
        paths: &[
            "M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z",
            "M3 6h18",
            "M16 10a4 4 0 0 1-8 0",
        ],
    },
    // Cloud
    Glyph {
        variant: Icon::Cloud,
        lucide: "cloud",
        paths: &[
            "M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z",
        ],
    },
    // Compass / explore
    Glyph {
        variant: Icon::Compass,
        lucide: "compass",
        paths: &[
            "m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z",
            "M 2 12 C 2 6.4772 6.4772 2 12 2 C 17.5228 2 22 6.4772 22 12 C 22 17.5228 17.5228 22 12 22 C 6.4772 22 2 17.5228 2 12 Z",
        ],
    },
    // Globe / language
    Glyph {
        variant: Icon::Globe,
        lucide: "globe",
        paths: &[
            "M 2 12 C 2 6.4772 6.4772 2 12 2 C 17.5228 2 22 6.4772 22 12 C 22 17.5228 17.5228 22 12 22 C 6.4772 22 2 17.5228 2 12 Z",
            "M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20",
            "M2 12h20",
        ],
    },
    // Calendar
    Glyph {
        variant: Icon::Calendar,
        lucide: "calendar",
        paths: &[
            "M8 2v4",
            "M16 2v4",
            "M 5 4 H 19 A 2 2 0 0 1 21 6 V 20 A 2 2 0 0 1 19 22 H 5 A 2 2 0 0 1 3 20 V 6 A 2 2 0 0 1 5 4 Z",
            "M3 10h18",
        ],
    },
    // Coffee / break
    Glyph {
        variant: Icon::Coffee,
        lucide: "coffee",
        paths: &[
            "M10 2v2",
            "M14 2v2",
            "M16 8a1 1 0 0 1 1 1v8a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4V9a1 1 0 0 1 1-1h14a4 4 0 1 1 0 8h-1",
            "M6 2v2",
        ],
    },
    // Travel
    Glyph {
        variant: Icon::Plane,
        lucide: "plane",
        paths: &[
            "M17.8 19.2 16 11l3.5-3.5C21 6 21.5 4 21 3c-1-.5-3 0-4.5 1.5L13 8 4.8 6.2c-.5-.1-.9.1-1.1.5l-.3.5c-.2.5-.1 1 .3 1.3L9 12l-2 3H4l-1 1 3 2 2 3 1-1v-3l3-2 3.5 5.3c.3.4.8.5 1.3.3l.5-.2c.4-.3.6-.7.5-1.2z",
        ],
    },
    // Tag
    Glyph {
        variant: Icon::Tag,
        lucide: "tag",
        paths: &[
            "M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z",
            "M 7 7.5 C 7 7.2239 7.2239 7 7.5 7 C 7.7761 7 8 7.2239 8 7.5 C 8 7.7761 7.7761 8 7.5 8 C 7.2239 8 7 7.7761 7 7.5 Z",
        ],
    },
    // Flag / report
    Glyph {
        variant: Icon::Flag,
        lucide: "flag",
        paths: &[
            "M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1z",
            "M 4 22 L 4 15",
        ],
    },
    // Filter
    Glyph {
        variant: Icon::Filter,
        lucide: "filter",
        paths: &[
            "M 22 3 L 2 3 L 10 12.46 L 10 19 L 14 21 L 14 12.46 L 22 3 Z",
        ],
    },
    // Sort
    Glyph {
        variant: Icon::Sort,
        lucide: "arrow-up-down",
        paths: &[
            "m21 16-4 4-4-4",
            "M17 20V4",
            "m3 8 4-4 4 4",
            "M7 4v16",
        ],
    },
    // Trend up
    Glyph {
        variant: Icon::TrendUp,
        lucide: "trending-up",
        paths: &[
            "M 22 7 L 13.5 15.5 L 8.5 10.5 L 2 17",
            "M 16 7 L 22 7 L 22 13",
        ],
    },
    // Trend down
    Glyph {
        variant: Icon::TrendDown,
        lucide: "trending-down",
        paths: &[
            "M 22 17 L 13.5 8.5 L 8.5 13.5 L 2 7",
            "M 16 17 L 22 17 L 22 11",
        ],
    },
    // Pie / pie chart
    Glyph {
        variant: Icon::PieChart,
        lucide: "chart-pie",
        paths: &[
            "M21 12c.552 0 1.005-.449.95-.998a10 10 0 0 0-8.953-8.951c-.55-.055-.998.398-.998.95v8a1 1 0 0 0 1 1z",
            "M21.21 15.89A10 10 0 1 1 8 2.83",
        ],
    },
    // Activity / pulse
    Glyph {
        variant: Icon::Activity,
        lucide: "activity",
        paths: &[
            "M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2",
        ],
    },
    // Selection pointer
    Glyph {
        variant: Icon::Cursor,
        lucide: "mouse-pointer-2",
        paths: &[
            "M4.037 4.688a.495.495 0 0 1 .651-.651l16 6.5a.5.5 0 0 1-.063.947l-6.124 1.58a2 2 0 0 0-1.438 1.435l-1.579 6.126a.5.5 0 0 1-.947.063z",
        ],
    },
    // Undo
    Glyph {
        variant: Icon::Undo,
        lucide: "undo-2",
        paths: &[
            "M9 14 4 9l5-5",
            "M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11",
        ],
    },
    // Redo
    Glyph {
        variant: Icon::Redo,
        lucide: "redo-2",
        paths: &[
            "m15 14 5-5-5-5",
            "M20 9H9.5A5.5 5.5 0 0 0 4 14.5A5.5 5.5 0 0 0 9.5 20H13",
        ],
    },
    // Rectangle tool
    Glyph {
        variant: Icon::Rectangle,
        lucide: "square",
        paths: &[
            "M 5 3 H 19 A 2 2 0 0 1 21 5 V 19 A 2 2 0 0 1 19 21 H 5 A 2 2 0 0 1 3 19 V 5 A 2 2 0 0 1 5 3 Z",
        ],
    },
    // Ellipse tool
    Glyph {
        variant: Icon::Circle,
        lucide: "circle",
        paths: &[
            "M 2 12 C 2 6.4772 6.4772 2 12 2 C 17.5228 2 22 6.4772 22 12 C 22 17.5228 17.5228 22 12 22 C 6.4772 22 2 17.5228 2 12 Z",
        ],
    },
    // Text tool
    Glyph {
        variant: Icon::Text,
        lucide: "type",
        paths: &[
            "M 4 7 L 4 4 L 20 4 L 20 7",
            "M 9 20 L 15 20",
            "M 12 4 L 12 20",
        ],
    },
    // Sticky note
    Glyph {
        variant: Icon::Sticky,
        lucide: "sticky-note",
        paths: &[
            "M16 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V8Z",
            "M15 3v4a2 2 0 0 0 2 2h4",
        ],
    },
    // Line tool
    Glyph {
        variant: Icon::Line,
        lucide: "slash",
        paths: &[
            "M22 2 2 22",
        ],
    },
    // Image
    Glyph {
        variant: Icon::Image,
        lucide: "image",
        paths: &[
            "M 5 3 H 19 A 2 2 0 0 1 21 5 V 19 A 2 2 0 0 1 19 21 H 5 A 2 2 0 0 1 3 19 V 5 A 2 2 0 0 1 5 3 Z",
            "M 7 9 C 7 7.8954 7.8954 7 9 7 C 10.1046 7 11 7.8954 11 9 C 11 10.1046 10.1046 11 9 11 C 7.8954 11 7 10.1046 7 9 Z",
            "m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21",
        ],
    },
    // Layers
    Glyph {
        variant: Icon::Layers,
        lucide: "layers",
        paths: &[
            "M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z",
            "M2 12a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 12",
            "M2 17a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 17",
        ],
    },
    // Artboard / frame
    Glyph {
        variant: Icon::Frame,
        lucide: "frame",
        paths: &[
            "M 22 6 L 2 6",
            "M 22 18 L 2 18",
            "M 6 2 L 6 22",
            "M 18 2 L 18 22",
        ],
    },
    // Pan / hand tool
    Glyph {
        variant: Icon::Hand,
        lucide: "hand",
        paths: &[
            "M18 11V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2",
            "M14 10V4a2 2 0 0 0-2-2a2 2 0 0 0-2 2v2",
            "M10 10.5V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2v8",
            "M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6a2 2 0 0 1 2.83-2.82L7 15",
        ],
    },
    // Edit / compose
    Glyph {
        variant: Icon::Pencil,
        lucide: "pencil",
        paths: &[
            "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z",
            "m15 5 4 4",
        ],
    },
    // Book
    Glyph {
        variant: Icon::Book,
        lucide: "book",
        paths: &[
            "M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20",
        ],
    },
    // Open book / docs
    Glyph {
        variant: Icon::BookOpen,
        lucide: "book-open",
        paths: &[
            "M12 7v14",
            "M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z",
        ],
    },
    // Notes
    Glyph {
        variant: Icon::Note,
        lucide: "notebook-pen",
        paths: &[
            "M13.4 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-7.4",
            "M2 6h4",
            "M2 10h4",
            "M2 14h4",
            "M2 18h4",
            "M21.378 5.626a1 1 0 1 0-3.004-3.004l-5.01 5.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z",
        ],
    },
    // Save
    Glyph {
        variant: Icon::Save,
        lucide: "save",
        paths: &[
            "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z",
            "M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7",
            "M7 3v4a1 1 0 0 0 1 1h7",
        ],
    },
    // Upload
    Glyph {
        variant: Icon::Upload,
        lucide: "upload",
        paths: &[
            "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4",
            "M 17 8 L 12 3 L 7 8",
            "M 12 3 L 12 15",
        ],
    },
    // Open in new window
    Glyph {
        variant: Icon::ExternalLink,
        lucide: "external-link",
        paths: &[
            "M15 3h6v6",
            "M10 14 21 3",
            "M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6",
        ],
    },
    // Attachment
    Glyph {
        variant: Icon::Paperclip,
        lucide: "paperclip",
        paths: &[
            "M13.234 20.252 21 12.3",
            "m16 6-8.414 8.586a2 2 0 0 0 0 2.828 2 2 0 0 0 2.828 0l8.414-8.586a4 4 0 0 0 0-5.656 4 4 0 0 0-5.656 0l-8.415 8.585a6 6 0 1 0 8.486 8.486",
        ],
    },
    // Print
    Glyph {
        variant: Icon::Printer,
        lucide: "printer",
        paths: &[
            "M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2",
            "M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6",
            "M 7 14 H 17 A 1 1 0 0 1 18 15 V 21 A 1 1 0 0 1 17 22 H 7 A 1 1 0 0 1 6 21 V 15 A 1 1 0 0 1 7 14 Z",
        ],
    },
    // Archive
    Glyph {
        variant: Icon::Archive,
        lucide: "archive",
        paths: &[
            "M 3 3 H 21 A 1 1 0 0 1 22 4 V 7 A 1 1 0 0 1 21 8 H 3 A 1 1 0 0 1 2 7 V 4 A 1 1 0 0 1 3 3 Z",
            "M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8",
            "M10 12h4",
        ],
    },
    // Channel / hash
    Glyph {
        variant: Icon::Hash,
        lucide: "hash",
        paths: &[
            "M 4 9 L 20 9",
            "M 4 15 L 20 15",
            "M 10 3 L 8 21",
            "M 16 3 L 14 21",
        ],
    },
    // Mention
    Glyph {
        variant: Icon::AtSign,
        lucide: "at-sign",
        paths: &[
            "M 8 12 C 8 9.7909 9.7909 8 12 8 C 14.2091 8 16 9.7909 16 12 C 16 14.2091 14.2091 16 12 16 C 9.7909 16 8 14.2091 8 12 Z",
            "M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8",
        ],
    },
    // Message / comment
    Glyph {
        variant: Icon::MessageCircle,
        lucide: "message-circle",
        paths: &[
            "M7.9 20A9 9 0 1 0 4 16.1L2 22Z",
        ],
    },
    // Mail
    Glyph {
        variant: Icon::Mail,
        lucide: "mail",
        paths: &[
            "M 4 4 H 20 A 2 2 0 0 1 22 6 V 18 A 2 2 0 0 1 20 20 H 4 A 2 2 0 0 1 2 18 V 6 A 2 2 0 0 1 4 4 Z",
            "m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7",
        ],
    },
    // Unread mail
    Glyph {
        variant: Icon::MailUnread,
        lucide: "mails",
        paths: &[
            "M 8 4 H 20 A 2 2 0 0 1 22 6 V 15 A 2 2 0 0 1 20 17 H 8 A 2 2 0 0 1 6 15 V 6 A 2 2 0 0 1 8 4 Z",
            "m22 7-7.1 3.78c-.57.3-1.23.3-1.8 0L6 7",
            "M2 8v11c0 1.1.9 2 2 2h14",
        ],
    },
    // Send
    Glyph {
        variant: Icon::Send,
        lucide: "send",
        paths: &[
            "M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z",
            "m21.854 2.147-10.94 10.939",
        ],
    },
    // Reply
    Glyph {
        variant: Icon::Reply,
        lucide: "reply",
        paths: &[
            "M 9 17 L 4 12 L 9 7",
            "M20 18v-2a4 4 0 0 0-4-4H4",
        ],
    },
    // Reply all
    Glyph {
        variant: Icon::ReplyAll,
        lucide: "reply-all",
        paths: &[
            "M 7 17 L 2 12 L 7 7",
            "M 12 17 L 7 12 L 12 7",
            "M22 18v-2a4 4 0 0 0-4-4H7",
        ],
    },
    // Forward
    Glyph {
        variant: Icon::Forward,
        lucide: "forward",
        paths: &[
            "M 15 17 L 20 12 L 15 7",
            "M4 18v-2a4 4 0 0 1 4-4h12",
        ],
    },
    // Source code
    Glyph {
        variant: Icon::Code,
        lucide: "code-xml",
        paths: &[
            "m18 16 4-4-4-4",
            "m6 8-4 4 4 4",
            "m14.5 4-5 16",
        ],
    },
    // Terminal
    Glyph {
        variant: Icon::Terminal,
        lucide: "square-terminal",
        paths: &[
            "m7 11 2-2-2-2",
            "M11 13h4",
            "M 5 3 H 19 A 2 2 0 0 1 21 5 V 19 A 2 2 0 0 1 19 21 H 5 A 2 2 0 0 1 3 19 V 5 A 2 2 0 0 1 5 3 Z",
        ],
    },
    // Database
    Glyph {
        variant: Icon::Database,
        lucide: "database",
        paths: &[
            "M 3 5 C 3 3.3431 7.0294 2 12 2 C 16.9706 2 21 3.3431 21 5 C 21 6.6569 16.9706 8 12 8 C 7.0294 8 3 6.6569 3 5 Z",
            "M3 5V19A9 3 0 0 0 21 19V5",
            "M3 12A9 3 0 0 0 21 12",
        ],
    },
    // Wi-Fi
    Glyph {
        variant: Icon::Wifi,
        lucide: "wifi",
        paths: &[
            "M12 20h.01",
            "M2 8.82a15 15 0 0 1 20 0",
            "M5 12.859a10 10 0 0 1 14 0",
            "M8.5 16.429a5 5 0 0 1 7 0",
        ],
    },
    // Shield / security
    Glyph {
        variant: Icon::Shield,
        lucide: "shield",
        paths: &[
            "M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z",
        ],
    },
    // Fast / automation
    Glyph {
        variant: Icon::Zap,
        lucide: "zap",
        paths: &[
            "M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z",
        ],
    },
    // Gift
    Glyph {
        variant: Icon::Gift,
        lucide: "gift",
        paths: &[
            "M 4 8 H 20 A 1 1 0 0 1 21 9 V 11 A 1 1 0 0 1 20 12 H 4 A 1 1 0 0 1 3 11 V 9 A 1 1 0 0 1 4 8 Z",
            "M12 8v13",
            "M19 12v7a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-7",
            "M7.5 8a2.5 2.5 0 0 1 0-5A4.8 8 0 0 1 12 8a4.8 8 0 0 1 4.5-5 2.5 2.5 0 0 1 0 5",
        ],
    },
    // Music
    Glyph {
        variant: Icon::Music,
        lucide: "music",
        paths: &[
            "M9 18V5l12-2v13",
            "M 3 18 C 3 16.3431 4.3431 15 6 15 C 7.6569 15 9 16.3431 9 18 C 9 19.6569 7.6569 21 6 21 C 4.3431 21 3 19.6569 3 18 Z",
            "M 15 16 C 15 14.3431 16.3431 13 18 13 C 19.6569 13 21 14.3431 21 16 C 21 17.6569 19.6569 19 18 19 C 16.3431 19 15 17.6569 15 16 Z",
        ],
    },
    // Nature / eco
    Glyph {
        variant: Icon::Leaf,
        lucide: "leaf",
        paths: &[
            "M11 20A7 7 0 0 1 9.8 6.1C15.5 5 17 4.48 19 2c1 2 2 4.18 2 8 0 5.5-4.78 10-10 10Z",
            "M2 21c0-3 1.85-5.36 5.08-6C9.5 14.52 12 13 13 12",
        ],
    },
    // Trending / hot
    Glyph {
        variant: Icon::Flame,
        lucide: "flame",
        paths: &[
            "M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 1 1-14 0c0-1.153.433-2.294 1-3a2.5 2.5 0 0 0 2.5 2.5z",
        ],
    },
    // Liquid
    Glyph {
        variant: Icon::Droplet,
        lucide: "droplet",
        paths: &[
            "M12 22a7 7 0 0 0 7-7c0-2-1-3.9-3-5.5s-3.5-4-4-6.5c-.5 2.5-2 4.9-4 6.5C6 11.1 5 13 5 15a7 7 0 0 0 7 7z",
        ],
    },
    // Volume
    Glyph {
        variant: Icon::Volume,
        lucide: "volume-2",
        paths: &[
            "M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z",
            "M16 9a5 5 0 0 1 0 6",
            "M19.364 18.364a9 9 0 0 0 0-12.728",
        ],
    },
    // Microphone
    Glyph {
        variant: Icon::Mic,
        lucide: "mic",
        paths: &[
            "M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z",
            "M19 10v2a7 7 0 0 1-14 0v-2",
            "M 12 19 L 12 22",
        ],
    },
    // Camera
    Glyph {
        variant: Icon::Camera,
        lucide: "camera",
        paths: &[
            "M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3z",
            "M 9 13 C 9 11.3431 10.3431 10 12 10 C 13.6569 10 15 11.3431 15 13 C 15 14.6569 13.6569 16 12 16 C 10.3431 16 9 14.6569 9 13 Z",
        ],
    },
    // Smile / feedback
    Glyph {
        variant: Icon::Smile,
        lucide: "smile",
        paths: &[
            "M 2 12 C 2 6.4772 6.4772 2 12 2 C 17.5228 2 22 6.4772 22 12 C 22 17.5228 17.5228 22 12 22 C 6.4772 22 2 17.5228 2 12 Z",
            "M8 14s1.5 2 4 2 4-2 4-2",
            "M 9 9 L 9.01 9",
            "M 15 9 L 15.01 9",
        ],
    },
];

/// Number of bundled glyphs.
pub(crate) const GLYPH_COUNT: usize = 116;

/// Index of `icon` in [`GLYPHS`], or `None` for `Icon::Custom`.
pub(crate) fn glyph_index(icon: Icon) -> Option<usize> {
    match icon {
        Icon::Home => Some(0),
        Icon::Grid => Some(1),
        Icon::Sparkle => Some(2),
        Icon::Sparkles => Some(3),
        Icon::Columns => Some(4),
        Icon::Search => Some(5),
        Icon::Bell => Some(6),
        Icon::Sliders => Some(7),
        Icon::Plus => Some(8),
        Icon::Minus => Some(9),
        Icon::Minimize => Some(10),
        Icon::Close => Some(11),
        Icon::Copy => Some(12),
        Icon::Palette => Some(13),
        Icon::Trash => Some(14),
        Icon::Check => Some(15),
        Icon::Share => Some(16),
        Icon::Heart => Some(17),
        Icon::Bookmark => Some(18),
        Icon::Play => Some(19),
        Icon::Star => Some(20),
        Icon::Download => Some(21),
        Icon::More => Some(22),
        Icon::Ellipsis => Some(23),
        Icon::Folder => Some(24),
        Icon::FolderOpen => Some(25),
        Icon::Link => Some(26),
        Icon::Refresh => Some(27),
        Icon::ChevronLeft => Some(28),
        Icon::ChevronUp => Some(29),
        Icon::ChevronDown => Some(30),
        Icon::ChevronRight => Some(31),
        Icon::Eye => Some(32),
        Icon::EyeOff => Some(33),
        Icon::Info => Some(34),
        Icon::Warning => Some(35),
        Icon::Eyedropper => Some(36),
        Icon::Sun => Some(37),
        Icon::Moon => Some(38),
        Icon::Lock => Some(39),
        Icon::Gear => Some(40),
        Icon::SidebarLeft => Some(41),
        Icon::SidebarRight => Some(42),
        Icon::Clock => Some(43),
        Icon::User => Some(44),
        Icon::Users => Some(45),
        Icon::Wallet => Some(46),
        Icon::CreditCard => Some(47),
        Icon::ShoppingCart => Some(48),
        Icon::ShoppingBag => Some(49),
        Icon::Map => Some(50),
        Icon::Location => Some(51),
        Icon::Pin => Some(52),
        Icon::Briefcase => Some(53),
        Icon::Bus => Some(54),
        Icon::Bag => Some(55),
        Icon::Cloud => Some(56),
        Icon::Compass => Some(57),
        Icon::Globe => Some(58),
        Icon::Calendar => Some(59),
        Icon::Coffee => Some(60),
        Icon::Plane => Some(61),
        Icon::Tag => Some(62),
        Icon::Flag => Some(63),
        Icon::Filter => Some(64),
        Icon::Sort => Some(65),
        Icon::TrendUp => Some(66),
        Icon::TrendDown => Some(67),
        Icon::PieChart => Some(68),
        Icon::Activity => Some(69),
        Icon::Cursor => Some(70),
        Icon::Undo => Some(71),
        Icon::Redo => Some(72),
        Icon::Rectangle => Some(73),
        Icon::Circle => Some(74),
        Icon::Text => Some(75),
        Icon::Sticky => Some(76),
        Icon::Line => Some(77),
        Icon::Image => Some(78),
        Icon::Layers => Some(79),
        Icon::Frame => Some(80),
        Icon::Hand => Some(81),
        Icon::Pencil => Some(82),
        Icon::Book => Some(83),
        Icon::BookOpen => Some(84),
        Icon::Note => Some(85),
        Icon::Save => Some(86),
        Icon::Upload => Some(87),
        Icon::ExternalLink => Some(88),
        Icon::Paperclip => Some(89),
        Icon::Printer => Some(90),
        Icon::Archive => Some(91),
        Icon::Hash => Some(92),
        Icon::AtSign => Some(93),
        Icon::MessageCircle => Some(94),
        Icon::Mail => Some(95),
        Icon::MailUnread => Some(96),
        Icon::Send => Some(97),
        Icon::Reply => Some(98),
        Icon::ReplyAll => Some(99),
        Icon::Forward => Some(100),
        Icon::Code => Some(101),
        Icon::Terminal => Some(102),
        Icon::Database => Some(103),
        Icon::Wifi => Some(104),
        Icon::Shield => Some(105),
        Icon::Zap => Some(106),
        Icon::Gift => Some(107),
        Icon::Music => Some(108),
        Icon::Leaf => Some(109),
        Icon::Flame => Some(110),
        Icon::Droplet => Some(111),
        Icon::Volume => Some(112),
        Icon::Mic => Some(113),
        Icon::Camera => Some(114),
        Icon::Smile => Some(115),
        Icon::Custom(_) => None,
    }
}
