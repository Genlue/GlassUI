//! Flat pre-order node arena shared by layout, hit-testing and rendering.
//!
//! `Group` elements (`if_else` / `optional` / `for_each`) are transparent: their children
//! are spliced into the enclosing container during flattening, while keys keep stable
//! instance paths for reconciliation.
//!
//! ## Identity / paths
//!
//! - Direct children of a container: `{parent}/{i}` or, when the element carries `.key(k)`,
//!   `{parent}/k:{k}`.
//! - A **keyed** group (`.key(k)` on an `if_else` / `optional` / `for_each` result) uses
//!   `{parent}/g:{k}` and keeps its children under that namespace.
//! - A **keyless group** splices its children: keyed descendants are anchored to the
//!   enclosing parent as `{parent}/g/k:{k}` so their identity does **not** depend on the
//!   group's position among siblings (inserting / removing a conditional sibling before a
//!   `for_each` no longer shifts every row's id, state or focus). Unkeyed descendants keep a
//!   positional slot under `{parent}/g{i}/...` (`i` = the group's source index).
//! - Overlay content attached to a node lives in the same arena after the whole main tree
//!   (`{anchor}/o{j}/...`) and is listed in [`OverlayRoot`] for the overlay layout pass.

use std::collections::VecDeque;

use crate::element::{Element, ElementKind, Overlay, OverlayKind};

/// One retained element instance in the flat pre-order arena.
#[derive(Clone)]
pub(crate) struct Node {
    pub id: u32,
    pub path: String,
    pub el: Element,
    pub children: Vec<usize>,
    /// Parent node index inside the same arena segment (`None` for the main root and for
    /// overlay roots, which start a fresh hover chain).
    pub parent: Option<usize>,
}

/// An overlay attached to a node, flattened into the top-level overlay layer.
pub(crate) struct OverlayRoot {
    /// Node index of the anchor element in the main tree.
    pub anchor: usize,
    /// Node index of the overlay content root (`None` for the runtime-drawn `Menu` / `Alert`).
    pub root: Option<usize>,
    pub kind: OverlayKind,
    /// Effective `.dark(bool)` override inherited from the anchor's ancestor chain (nearest
    /// ancestor wins): an overlay attached to a dark node resolves its glass material /
    /// colours with that local appearance.
    pub dark: Option<bool>,
}

/// Nearest `.dark(bool)` on `idx` or its ancestors (walking anchor → root).
fn inherited_dark(nodes: &[Node], idx: usize) -> Option<bool> {
    let mut cur = Some(idx);
    while let Some(i) = cur {
        if let Some(d) = nodes[i].el.props.dark {
            return Some(d);
        }
        cur = nodes[i].parent;
    }
    None
}

type PendingOverlay = (usize, String, Overlay);

fn flatten_children(children: Vec<Element>, parent: &str) -> Vec<(Element, String)> {
    let mut out = Vec::new();
    for (i, child) in children.into_iter().enumerate() {
        if matches!(child.kind, ElementKind::Group) {
            let key = child.key.clone();
            match key {
                Some(k) => {
                    let gp = format!("{parent}/g:{k}");
                    out.extend(flatten_children(child.children, &gp));
                }
                None => out.extend(flatten_group_children(child.children, parent, i)),
            }
        } else {
            let seg = match &child.key {
                Some(k) => format!("k:{k}"),
                None => format!("{i}"),
            };
            out.push((child, format!("{parent}/{seg}")));
        }
    }
    out
}

/// Children of a keyless group at source slot `slot`: keyed descendants are spliced into the
/// enclosing parent's key namespace (`{parent}/g/k:{key}`) so their identity is independent
/// of sibling insertions before the group; unkeyed descendants keep positional slots under
/// `{parent}/g{slot}/...`.
fn flatten_group_children(
    children: Vec<Element>,
    parent: &str,
    slot: usize,
) -> Vec<(Element, String)> {
    let pos_parent = format!("{parent}/g{slot}");
    let mut out = Vec::new();
    for (j, child) in children.into_iter().enumerate() {
        if matches!(child.kind, ElementKind::Group) {
            let key = child.key.clone();
            match key {
                Some(k) => {
                    let gp = format!("{parent}/g:{k}");
                    out.extend(flatten_children(child.children, &gp));
                }
                None => out.extend(flatten_group_children(child.children, parent, slot)),
            }
        } else if let Some(k) = child.key.clone() {
            out.push((child, format!("{parent}/g/k:{k}")));
        } else {
            out.push((child, format!("{pos_parent}/{j}")));
        }
    }
    out
}

fn push_node(
    mut el: Element,
    path: String,
    parent: Option<usize>,
    nodes: &mut Vec<Node>,
    id_for: &mut dyn FnMut(&str, &Element) -> u32,
    pending: &mut VecDeque<PendingOverlay>,
) -> usize {
    let id = id_for(&path, &el);
    let overlays = std::mem::take(&mut el.overlays);
    let kids = flatten_children(std::mem::take(&mut el.children), &path);
    let idx = nodes.len();
    nodes.push(Node {
        id,
        path: path.clone(),
        el,
        children: Vec::new(),
        parent,
    });
    for ov in overlays {
        pending.push_back((idx, path.clone(), ov));
    }
    let mut child_indices = Vec::with_capacity(kids.len());
    for (child, cpath) in kids {
        child_indices.push(push_node(child, cpath, Some(idx), nodes, id_for, pending));
    }
    nodes[idx].children = child_indices;
    idx
}

/// Flattens an element tree into a pre-order arena. Root is always index 0.
///
/// Overlay content (`.overlay / .popover / .sheet`) is appended after the main tree, in
/// presentation order (later attachments paint and hit-test on top).
pub(crate) fn flatten_tree(
    root: Element,
    id_for: &mut dyn FnMut(&str, &Element) -> u32,
) -> (Vec<Node>, Vec<OverlayRoot>) {
    let mut nodes = Vec::new();
    let mut pending: VecDeque<PendingOverlay> = VecDeque::new();
    push_node(root, "r".to_string(), None, &mut nodes, id_for, &mut pending);
    let mut overlays: Vec<OverlayRoot> = Vec::new();
    while let Some((anchor, anchor_path, ov)) = pending.pop_front() {
        let root = match ov.content {
            Some(content) => {
                let order = overlays.len();
                Some(push_node(
                    content,
                    format!("{anchor_path}/o{order}"),
                    None,
                    &mut nodes,
                    id_for,
                    &mut pending,
                ))
            }
            None => None,
        };
        let dark = inherited_dark(&nodes, anchor);
        overlays.push(OverlayRoot {
            anchor,
            root,
            kind: ov.kind,
            dark,
        });
    }
    (nodes, overlays)
}

/// Flattens an element tree with sequential ids (for pure layout tests / tools).
pub(crate) fn flatten_detached(root: &Element) -> (Vec<Node>, Vec<OverlayRoot>) {
    let mut next = 0u32;
    flatten_tree(root.clone(), &mut |_, _| {
        let id = next;
        next += 1;
        id
    })
}
