//! `Runtime` uia methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

impl Runtime {
    /// Child fragment candidates for the UI Automation provider (logical dp window
    /// coordinates): every keyed (`.key(..)`) or focusable node in the main tree that is
    /// visible and enabled, with a coarse UIA control type and a display name (tooltip /
    /// button label / text / input value / placeholder / key).
    pub fn uia_nodes(&self) -> Vec<UiaNodeInfo> {
        let mut out = Vec::new();
        for n in self.nodes.iter().take(self.main_len) {
            if n.el.key.is_none() && !node_focusable(n) {
                continue;
            }
            let Some(st) = self.states.get(&n.id) else {
                continue;
            };
            if !st.eff_enabled || st.eff_target_opacity <= 0.05 {
                continue;
            }
            let Some(control_type) = uia_control_type(&n.el.kind, n.el.key.is_some()) else {
                continue;
            };
            let Some(name) = uia_node_name(n, st) else {
                continue;
            };
            out.push(UiaNodeInfo {
                name,
                control_type,
                rect: st.visual,
                focusable: node_focusable(n) && n.el.props.enabled,
                enabled: n.el.props.enabled,
                focused: self.focus == Some(n.id),
            });
        }
        out
    }

    /// Layout (visual, animated) rect of the first node carrying `key`.
    pub fn rect_of_key(&self, key: &str) -> Option<Rect> {
        let id = *self.keys.get(key)?.first()?;
        self.states.get(&id).map(|s| s.visual)
    }

    /// Effective local appearance (true = dark) of the first node carrying `key`: the nearest
    /// `.dark(bool)` on the node or its ancestors, otherwise the runtime's global dark flag.
    pub fn effective_dark_of_key(&self, key: &str) -> Option<bool> {
        let id = *self.keys.get(key)?.first()?;
        let mut cur = self.node_index_by_id(id);
        while let Some(i) = cur {
            if let Some(d) = self.nodes[i].el.props.dark {
                return Some(d);
            }
            cur = self.nodes[i].parent;
        }
        Some(self.dark)
    }

    /// Effective appearance of the overlay attached to the first node carrying `anchor_key`:
    /// the overlay inherits the nearest `.dark(bool)` of its anchor's ancestor chain, else the
    /// runtime's global dark flag. `None` when the key is unknown or has no overlay.
    pub fn overlay_dark_for_key(&self, anchor_key: &str) -> Option<bool> {
        let id = *self.keys.get(anchor_key)?.first()?;
        let anchor = self.node_index_by_id(id)?;
        let ov = self.overlays.iter().rev().find(|o| o.anchor == anchor)?;
        Some(ov.dark.unwrap_or(self.dark))
    }

    /// Id of the first node carrying `key`.
    pub fn id_of_key(&self, key: &str) -> Option<u32> {
        self.keys.get(key)?.first().copied()
    }

    /// Clip rectangle (animated visual coordinates, dp) that applies when painting the first
    /// node carrying `key`: the intersection of every clipping ancestor's visual rect
    /// (`Scroll` viewport, `Panel` / `Card` bounds, `.clip(true)` nodes). Returns `None` when
    /// the node is unclipped (or the key is unknown). Computed with the exact same rule the
    /// renderer uses for its clip stack, so it can be asserted without a GPU.
    pub fn paint_clip_of_key(&self, key: &str) -> Option<Rect> {
        let id = *self.keys.get(key)?.first()?;
        render::clip_for_node(&self.nodes, &self.states, id)
    }

    /// Visual rect of every keyed node (debugging / self-check helper).
    pub fn key_rects(&self) -> Vec<(String, Rect)> {
        let mut out: Vec<(String, Rect)> = self
            .keys
            .iter()
            .filter_map(|(k, ids)| {
                let id = *ids.first()?;
                Some((k.clone(), self.states.get(&id)?.visual))
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }
}

/// Coarse UIA control type for a node (`uia::control_types::*`); `None` skips the node
/// (plain containers / icons / unkeyed decorations are not exposed).
fn uia_control_type(kind: &ElementKind, keyed: bool) -> Option<i32> {
    use crate::uia::control_types as ct;
    let t = match kind {
        ElementKind::Button(_)
        | ElementKind::IconButton(_)
        | ElementKind::Segmented { .. }
        | ElementKind::Picker { .. }
        | ElementKind::RadioGroup { .. }
        | ElementKind::Stepper { .. }
        | ElementKind::DisclosureHeader { .. } => ct::BUTTON,
        ElementKind::Toggle { .. } | ElementKind::Checkbox { .. } => ct::CHECKBOX,
        ElementKind::Slider { .. } => ct::SLIDER,
        ElementKind::TextInput { .. } | ElementKind::TextArea { .. } => ct::EDIT,
        ElementKind::Text(t) if !t.content.trim().is_empty() => ct::TEXT,
        _ => {
            if keyed {
                ct::GROUP
            } else {
                return None;
            }
        }
    };
    Some(t)
}

/// Display name for a UIA child fragment: tooltip > button label / text / input value >
/// placeholder / slider label / badge text > explicit `.key(..)`.
fn uia_node_name(node: &Node, st: &NodeState) -> Option<String> {
    if let Some(t) = node.el.props.tooltip.as_ref().filter(|s| !s.is_empty()) {
        return Some(t.clone());
    }
    match &node.el.kind {
        ElementKind::Text(t) if !t.content.trim().is_empty() => Some(t.content.clone()),
        ElementKind::Button(b) if !b.label.is_empty() => Some(b.label.clone()),
        ElementKind::TextInput { placeholder, .. } | ElementKind::TextArea { placeholder, .. } => {
            if let WidgetState::Text(t) = &st.widget {
                if !t.value.is_empty() {
                    return Some(t.value.clone());
                }
            }
            if !placeholder.is_empty() {
                Some(placeholder.clone())
            } else {
                node.el.key.clone()
            }
        }
        ElementKind::Slider { label, .. } => {
            label.clone().filter(|s| !s.is_empty()).or_else(|| node.el.key.clone())
        }
        ElementKind::Checkbox { label, .. } | ElementKind::DisclosureHeader { title: label, .. } => {
            if label.is_empty() {
                node.el.key.clone()
            } else {
                Some(label.clone())
            }
        }
        ElementKind::Picker { binding, options } | ElementKind::RadioGroup { binding, options } => {
            let sel = super::picker::picker_selected(binding, options.len());
            options
                .get(sel)
                .cloned()
                .filter(|s| !s.is_empty())
                .or_else(|| node.el.key.clone())
        }
        ElementKind::Stepper { binding, step, .. } => Some(crate::layout::stepper_text(
            binding.get(),
            *step,
            None,
        )),
        ElementKind::Badge(b) if !b.text.is_empty() => Some(b.text.clone()),
        _ => node.el.key.clone(),
    }
}
