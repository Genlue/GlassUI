//! `Runtime` tooltip methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

impl Runtime {
    /// Tooltip ready to paint: `(anchor visual rect, text)` while a hovered node's tooltip
    /// delay has elapsed.
    pub(crate) fn tooltip_state(&self) -> Option<(Rect, &str)> {
        if !self.tooltip_shown {
            return None;
        }
        let id = self.hover_tip?;
        let text = self.node_by_id(id)?.el.props.tooltip.as_deref()?;
        let visual = self.states.get(&id)?.visual;
        Some((visual, text))
    }

    /// Text of the tooltip currently on screen (hovered node's `.tooltip(..)` shown after
    /// [`TOOLTIP_DELAY`] seconds), if any.
    pub fn tooltip_visible(&self) -> Option<String> {
        self.tooltip_state().map(|(_, t)| t.to_string())
    }

    /// Descriptor `(anchor_visual_rect, text, dark)` for OS-level passive tooltip hosting.
    pub(crate) fn active_tooltip_popup_info(&self) -> Option<(Rect, String, bool)> {
        if !self.tooltip_shown {
            return None;
        }
        let id = self.hover_tip?;
        let idx = self.node_index_by_id(id)?;
        let text = self.nodes[idx].el.props.tooltip.as_deref()?;
        if text.is_empty() {
            return None;
        }
        let visual = self.states.get(&id)?.visual;
        let mut dark = self.dark;
        let mut cur = Some(idx);
        while let Some(p) = cur {
            if let Some(d) = self.nodes[p].el.props.dark {
                dark = d;
                break;
            }
            cur = self.nodes[p].parent;
        }
        Some((visual, text.to_string(), dark))
    }

    /// Topmost node carrying `.tooltip(..)` under `(x, y)` (need not be interactive: a
    /// tooltip on a plain text or icon still shows on hover).
    pub(super) fn tooltip_node_at(&self, x: f32, y: f32) -> Option<u32> {
        for i in (0..self.nodes.len()).rev() {
            let node = &self.nodes[i];
            if node.el.props.tooltip.is_none() {
                continue;
            }
            let Some(st) = self.states.get(&node.id) else {
                continue;
            };
            if !st.eff_enabled || st.eff_target_opacity < 0.02 {
                continue;
            }
            if let Some(clip) = st.vclip {
                if !rect_contains(clip, x, y) {
                    continue;
                }
            }
            if rect_contains(st.visual, x, y) {
                return Some(node.id);
            }
        }
        None
    }

    /// Switches the tooltip target; the hover delay restarts and a visible tooltip hides.
    pub(super) fn update_hover_tip(&mut self, new: Option<u32>) {
        if self.hover_tip == new {
            return;
        }
        self.hover_tip = new;
        self.hover_time = 0.0;
        if self.tooltip_shown {
            self.tooltip_shown = false;
            self.needs_redraw = true;
        }
    }
}
