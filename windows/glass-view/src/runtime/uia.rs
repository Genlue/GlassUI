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
            if self.is_semantically_hidden(n.id) {
                continue;
            }
            let sem_override = n.el.props.semantics.as_ref();
            let has_explicit_sem = sem_override
                .map(|s| s.label.is_some() || s.role.is_some())
                .unwrap_or(false);
            if n.el.key.is_none() && !node_focusable(n) && !has_explicit_sem {
                continue;
            }
            let Some(st) = self.states.get(&n.id) else {
                continue;
            };
            if !st.eff_enabled || st.eff_target_opacity <= 0.05 {
                continue;
            }
            let control_type = if let Some(role) = sem_override.and_then(|s| s.role) {
                role.to_uia_control_type()
            } else {
                let Some(ct) = uia_control_type(&n.el.kind, n.el.key.is_some() || has_explicit_sem)
                else {
                    continue;
                };
                ct
            };
            let Some(name) = sem_override
                .and_then(|s| s.label.clone())
                .filter(|s| !s.is_empty())
                .or_else(|| uia_node_name(n, st))
            else {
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

    /// Returns whether `node_id` or any of its ancestors has `.accessibility_hidden(true)`.
    fn is_semantically_hidden(&self, node_id: u32) -> bool {
        let mut cur = self.node_index_by_id(node_id);
        while let Some(i) = cur {
            if self.nodes[i]
                .el
                .props
                .semantics
                .as_ref()
                .map(|s| s.hidden)
                .unwrap_or(false)
            {
                return true;
            }
            cur = self.nodes[i].parent;
        }
        false
    }

    /// Builds the unified cross-platform [`crate::semantics::SemanticTree`] (Charter Chapter 12)
    /// from the live main tree and active overlay presentations, honoring `.accessibility_hidden`,
    /// `.accessibility_merge_descendants`, explicit labels/roles/values/hints, and modal state.
    pub fn semantic_tree(&self) -> crate::semantics::SemanticTree {
        use crate::semantics::{SemanticAction, SemanticNode, SemanticRole, SemanticState, SemanticTree};

        let mut tree = SemanticTree::default();
        if self.nodes.is_empty() {
            return tree;
        }

        let mut visit_roots: Vec<(usize, bool)> = vec![(0, false)];
        for ov in &self.overlays {
            if let Some(root_idx) = ov.root {
                let is_modal = matches!(
                    ov.kind,
                    OverlayKind::Sheet { .. }
                        | OverlayKind::FullScreenCover { .. }
                        | OverlayKind::Alert { .. }
                        | OverlayKind::ActionSheet { .. }
                );
                visit_roots.push((root_idx, is_modal));
            }
        }

        #[allow(clippy::too_many_arguments)]
        fn build_subtree(
            rt: &Runtime,
            idx: usize,
            parent_sem_id: Option<u32>,
            modal_context: bool,
            out: &mut SemanticTree,
        ) -> Vec<u32> {
            let Some(n) = rt.nodes.get(idx) else {
                return Vec::new();
            };
            let sem = n.el.props.semantics.as_ref();
            if sem.map(|s| s.hidden).unwrap_or(false) {
                return Vec::new();
            }
            let Some(st) = rt.states.get(&n.id) else {
                return Vec::new();
            };
            if st.eff_target_opacity <= 0.05 {
                return Vec::new();
            }

            let merge = sem.map(|s| s.merge_descendants).unwrap_or(false);
            let inferred_role = semantic_role_for(&n.el.kind);
            let role = sem.and_then(|s| s.role).or(inferred_role);
            let has_explicit = sem
                .map(|s| {
                    s.label.is_some()
                        || s.role.is_some()
                        || s.value.is_some()
                        || s.hint.is_some()
                        || s.merge_descendants
                        || !s.custom_actions.is_empty()
                })
                .unwrap_or(false);
            let expose = role.is_some() || has_explicit || n.el.key.is_some() || node_focusable(n);

            if !expose {
                let mut promoted = Vec::new();
                for &c in &n.children {
                    promoted.extend(build_subtree(rt, c, parent_sem_id, modal_context, out));
                }
                return promoted;
            }

            let final_role = role.unwrap_or(SemanticRole::Group);
            let label = if let Some(explicit) = sem.and_then(|s| s.label.clone()) {
                explicit
            } else if merge {
                collect_merged_labels(rt, idx)
            } else {
                uia_node_name(n, st).unwrap_or_default()
            };

            let value = sem
                .and_then(|s| s.value.clone())
                .or_else(|| semantic_value_for(n, st));
            let range_value = match &n.el.kind {
                ElementKind::Slider { binding, min, max, .. } => {
                    Some((binding.get() as f64, *min as f64, *max as f64))
                }
                _ => None,
            };
            let hint = sem.and_then(|s| s.hint.clone());

            let (checked, expanded, selected) = semantic_flags_for(n);
            let focusable = node_focusable(n) && st.eff_enabled;
            let state = SemanticState {
                enabled: st.eff_enabled,
                focused: rt.focus == Some(n.id),
                selected,
                checked,
                expanded,
                modal: modal_context,
            };

            let mut actions = semantic_actions_for(n, focusable);
            if let Some(s) = sem {
                for name in &s.custom_actions {
                    actions.push(SemanticAction::Custom(name.clone()));
                }
            }

            let node_pos = out.nodes.len();
            out.nodes.push(SemanticNode {
                id: n.id,
                key: n.el.key.clone(),
                role: final_role,
                label,
                value,
                range_value,
                hint,
                state,
                actions,
                focusable,
                parent: parent_sem_id,
                children: Vec::new(),
                geometry: st.visual,
            });

            if !merge {
                let mut child_ids = Vec::new();
                for &c in &n.children {
                    child_ids.extend(build_subtree(rt, c, Some(n.id), modal_context, out));
                }
                out.nodes[node_pos].children = child_ids;
            }

            vec![n.id]
        }

        for (root_idx, modal_ctx) in visit_roots {
            let root_ids = build_subtree(self, root_idx, None, modal_ctx, &mut tree);
            tree.roots.extend(root_ids);
        }
        tree
    }

    /// Unified snapshot of all active and exiting presentations (Menu, Popover, Sheet,
    /// FullScreenCover, Alert, ActionSheet, Overlay, Toast, Tooltip) in presentation order
    /// (Charter 8.5).
    pub fn presentations(&self) -> Vec<crate::presentation::PresentationEntry> {
        use crate::presentation::{PresentationEntry, PresentationKind, PresentationPhase};

        let mut out = Vec::new();
        for (oi, ov) in self.overlays.iter().enumerate() {
            let kind = match ov.kind {
                OverlayKind::Overlay { .. } => PresentationKind::Overlay,
                OverlayKind::Popover { .. } => PresentationKind::Popover,
                OverlayKind::Sheet { .. } => PresentationKind::Sheet,
                OverlayKind::FullScreenCover { .. } => PresentationKind::FullScreenCover,
                OverlayKind::Menu { .. } => PresentationKind::Menu,
                OverlayKind::Alert { .. } => PresentationKind::Alert,
                OverlayKind::ActionSheet { .. } => PresentationKind::ActionSheet,
            };
            let anchor_key = self.nodes.get(ov.anchor).and_then(|n| n.el.key.clone());
            let rect = self
                .overlay_rects
                .get(oi)
                .copied()
                .unwrap_or_else(|| Rect::new(0.0, 0.0, 0.0, 0.0));
            let progress = self.overlay_anim_progress(oi);
            let phase = if progress < 0.99 {
                PresentationPhase::Entering
            } else {
                PresentationPhase::Presented
            };
            let saved_focus_id = self
                .overlay_stack
                .iter()
                .find(|entry| match (entry.scope, ov.root) {
                    (OverlayScope::Nodes(rid), Some(ridx)) => {
                        self.nodes.get(ridx).map(|n| n.id) == Some(rid)
                    }
                    (OverlayScope::Alert(aid), None) | (OverlayScope::Menu(aid), None) => {
                        self.nodes.get(ov.anchor).map(|n| n.id) == Some(aid)
                    }
                    _ => false,
                })
                .and_then(|e| e.return_to);
            out.push(PresentationEntry {
                kind,
                phase,
                modal: kind.is_modal(),
                traps_focus: kind.traps_focus(),
                dismiss_on_escape: kind.dismiss_on_escape(),
                dismiss_on_outside_click: kind.dismiss_on_outside_click(),
                anchor_key,
                rect,
                saved_focus_id,
            });
        }

        for ex in &self.exiting_overlays {
            let kind = match ex.kind {
                OverlayKind::Overlay { .. } => PresentationKind::Overlay,
                OverlayKind::Popover { .. } => PresentationKind::Popover,
                OverlayKind::Sheet { .. } => PresentationKind::Sheet,
                OverlayKind::FullScreenCover { .. } => PresentationKind::FullScreenCover,
                OverlayKind::Menu { .. } => PresentationKind::Menu,
                OverlayKind::Alert { .. } => PresentationKind::Alert,
                OverlayKind::ActionSheet { .. } => PresentationKind::ActionSheet,
            };
            out.push(PresentationEntry {
                kind,
                phase: PresentationPhase::Exiting,
                modal: kind.is_modal(),
                traps_focus: false,
                dismiss_on_escape: false,
                dismiss_on_outside_click: false,
                anchor_key: None,
                rect: ex.rect,
                saved_focus_id: None,
            });
        }

        for (from_bottom, t) in self.toasts.iter().rev().enumerate() {
            let phase = if t.age < TOAST_FADE {
                PresentationPhase::Entering
            } else if t.age > t.duration - TOAST_FADE {
                PresentationPhase::Exiting
            } else {
                PresentationPhase::Presented
            };
            let text_w = self
                .measure
                .measure(&TextRequest {
                    text: &t.text,
                    size: crate::render::toast_font_size(),
                    weight: glass_ui::FontWeight::Medium,
                    wrap: false,
                    max_width: 1.0e6,
                })
                .width;
            let action_w = t.action.as_ref().map(|(label, _)| {
                let lw = self
                    .measure
                    .measure(&TextRequest {
                        text: label,
                        size: crate::render::toast_action_font_size(),
                        weight: glass_ui::FontWeight::SemiBold,
                        wrap: false,
                        max_width: 1.0e6,
                    })
                    .width;
                crate::render::toast_action_width(lw)
            });
            let content_w = crate::render::toast_content_width(text_w, action_w);
            let rect = crate::render::toast_base_rect(self.viewport, from_bottom, content_w);
            out.push(PresentationEntry {
                kind: PresentationKind::Toast,
                phase,
                modal: false,
                traps_focus: false,
                dismiss_on_escape: false,
                dismiss_on_outside_click: false,
                anchor_key: None,
                rect,
                saved_focus_id: None,
            });
        }

        if self.tooltip_shown {
            let tip_node = self.hover_tip.and_then(|id| self.node_by_id(id));
            let anchor_key = tip_node.and_then(|n| n.el.key.clone());
            let tip_text = tip_node
                .and_then(|n| n.el.props.tooltip.as_deref())
                .unwrap_or("");
            let tip_rect = self
                .hover_tip
                .and_then(|id| self.states.get(&id))
                .map(|st| {
                    let (vw, vh) = (self.viewport.0.max(0.0), self.viewport.1.max(0.0));
                    let tw = self
                        .measure
                        .measure(&TextRequest {
                            text: tip_text,
                            size: 11.0,
                            weight: glass_ui::FontWeight::Medium,
                            wrap: false,
                            max_width: 1.0e6,
                        })
                        .width;
                    let w = tw + 16.0;
                    let h = 24.0;
                    let anchor = st.visual;
                    let x = (anchor.x + (anchor.w - w) * 0.5)
                        .clamp(4.0, (vw - w - 4.0).max(4.0));
                    let mut y = anchor.bottom() + 6.0;
                    if y + h > vh - 4.0 && anchor.y - 6.0 - h >= 4.0 {
                        y = anchor.y - 6.0 - h;
                    }
                    y = y.clamp(4.0, (vh - h - 4.0).max(4.0));
                    Rect::new(x, y, w, h)
                })
                .unwrap_or_else(|| Rect::new(0.0, 0.0, 0.0, 0.0));
            out.push(PresentationEntry {
                kind: PresentationKind::Tooltip,
                phase: PresentationPhase::Presented,
                modal: false,
                traps_focus: false,
                dismiss_on_escape: false,
                dismiss_on_outside_click: false,
                anchor_key,
                rect: tip_rect,
                saved_focus_id: None,
            });
        }

        out
    }

    /// Executes one UIA client action (`Focus` / `Invoke` / `Toggle` / `SetValue`) on the UI thread.
    pub fn apply_uia_action(&mut self, action: crate::uia::UiaAction) -> bool {
        match action {
            crate::uia::UiaAction::Focus(id) => {
                if self.node_index_by_id(id).is_some() {
                    self.focus = Some(id);
                    self.needs_redraw = true;
                    return true;
                }
                false
            }
            crate::uia::UiaAction::Invoke(id) | crate::uia::UiaAction::Toggle(id) => {
                let Some(idx) = self.node_index_by_id(id) else {
                    return false;
                };
                if !self.states.get(&id).map(|s| s.eff_enabled).unwrap_or(false) {
                    return false;
                }
                let kind = self.nodes[idx].el.kind.clone();
                let on_click = self.nodes[idx].el.props.on_click.clone();
                let on_click_cx = self.nodes[idx].el.props.on_click_cx.clone();
                let on_submit = self.nodes[idx].el.props.on_submit.clone();
                let on_submit_cx = self.nodes[idx].el.props.on_submit_cx.clone();
                match kind {
                    ElementKind::Toggle { binding }
                    | ElementKind::Checkbox { binding, .. }
                    | ElementKind::DisclosureHeader { binding, .. } => {
                        binding.set(!binding.get());
                    }
                    ElementKind::Picker { .. } => self.open_picker(id),
                    _ => {}
                }
                self.run_callbacks(on_click, on_click_cx);
                self.run_callbacks(on_submit, on_submit_cx);
                self.needs_redraw = true;
                true
            }
            crate::uia::UiaAction::SetValue(id, val) => {
                let Some(idx) = self.node_index_by_id(id) else {
                    return false;
                };
                if !self.states.get(&id).map(|s| s.eff_enabled).unwrap_or(false) {
                    return false;
                }
                match &self.nodes[idx].el.kind {
                    ElementKind::TextInput { binding, .. }
                    | ElementKind::TextArea { binding, .. } => {
                        binding.set(val);
                        self.needs_redraw = true;
                        true
                    }
                    _ => false,
                }
            }
            crate::uia::UiaAction::SetRangeValue(id, val) => {
                let Some(idx) = self.node_index_by_id(id) else {
                    return false;
                };
                if !self.states.get(&id).map(|s| s.eff_enabled).unwrap_or(false) {
                    return false;
                }
                let on_commit = self.nodes[idx].el.props.on_commit.clone();
                match &self.nodes[idx].el.kind {
                    ElementKind::Slider { binding, min, max, .. } => {
                        let clamped = (val as f32).clamp(*min, *max);
                        binding.set(clamped);
                        if let Some(cb) = on_commit {
                            cb();
                        }
                        self.needs_redraw = true;
                        true
                    }
                    _ => false,
                }
            }
        }
    }

    /// Returns the topmost active modal presentation, if any.
    pub fn top_modal_presentation(&self) -> Option<crate::presentation::PresentationEntry> {
        self.presentations()
            .into_iter()
            .rev()
            .find(|p| p.modal && p.phase != crate::presentation::PresentationPhase::Exiting)
    }

    /// Dismisses the topmost Escape-dismissible presentation (Alert / ActionSheet / Menu /
    /// Popover / Sheet / FullScreenCover) using the runtime's unified Escape routing.
    /// Returns `true` if a dismissible presentation was active.
    pub fn dismiss_top_presentation(&mut self) -> bool {
        let has_dismissible = self
            .presentations()
            .iter()
            .any(|p| p.dismiss_on_escape && p.phase != crate::presentation::PresentationPhase::Exiting);
        if !has_dismissible {
            return false;
        }
        self.key_down(0x1B, false, false);
        true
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

fn semantic_role_for(kind: &ElementKind) -> Option<crate::semantics::SemanticRole> {
    use crate::semantics::SemanticRole as R;
    Some(match kind {
        ElementKind::Button(_)
        | ElementKind::IconButton(_)
        | ElementKind::Picker { .. }
        | ElementKind::Stepper { .. }
        | ElementKind::DisclosureHeader { .. } => R::Button,
        ElementKind::Toggle { .. } => R::Switch,
        ElementKind::Checkbox { .. } | ElementKind::RadioGroup { .. } => R::Checkbox,
        ElementKind::Slider { .. } => R::Slider,
        ElementKind::TextInput { .. } | ElementKind::TextArea { .. } => R::TextField,
        ElementKind::Text(t) if !t.content.trim().is_empty() => R::Text,
        ElementKind::Segmented { .. } => R::Tab,
        ElementKind::ListRow { .. } => R::ListItem,
        ElementKind::Progress { .. } | ElementKind::ProgressRing { .. } | ElementKind::Gauge { .. } => {
            R::Progress
        }
        ElementKind::Image(_) => R::Image,
        _ => return None,
    })
}

fn semantic_value_for(node: &Node, st: &NodeState) -> Option<String> {
    match &node.el.kind {
        ElementKind::Slider { binding, .. } => Some(format!("{:.2}", binding.get())),
        ElementKind::Stepper { binding, step, .. } => Some(crate::layout::stepper_text(
            binding.get(),
            *step,
            None,
        )),
        ElementKind::TextInput { .. } | ElementKind::TextArea { .. } => {
            if let WidgetState::Text(t) = &st.widget {
                Some(t.value.clone())
            } else {
                None
            }
        }
        _ => None,
    }
}

fn semantic_flags_for(node: &Node) -> (Option<bool>, Option<bool>, bool) {
    match &node.el.kind {
        ElementKind::Toggle { binding } | ElementKind::Checkbox { binding, .. } => {
            (Some(binding.get()), None, false)
        }
        ElementKind::DisclosureHeader { binding, .. } => (None, Some(binding.get()), false),
        ElementKind::ListRow { selected } => (None, None, *selected),
        _ => (None, None, false),
    }
}

fn semantic_actions_for(node: &Node, focusable: bool) -> Vec<crate::semantics::SemanticAction> {
    use crate::semantics::SemanticAction as A;
    let mut actions = Vec::new();
    if focusable {
        actions.push(A::Focus);
    }
    match &node.el.kind {
        ElementKind::Button(_)
        | ElementKind::IconButton(_)
        | ElementKind::Toggle { .. }
        | ElementKind::Checkbox { .. }
        | ElementKind::DisclosureHeader { .. } => {
            actions.push(A::Activate);
        }
        ElementKind::Slider { .. } | ElementKind::Stepper { .. } => {
            actions.push(A::Increment);
            actions.push(A::Decrement);
        }
        _ => {
            if node.el.props.on_click.is_some() || node.el.props.on_click_cx.is_some() {
                actions.push(A::Activate);
            }
        }
    }
    actions
}

fn collect_merged_labels(rt: &Runtime, idx: usize) -> String {
    let mut parts = Vec::new();
    let mut stack = vec![idx];
    while let Some(i) = stack.pop() {
        let Some(n) = rt.nodes.get(i) else {
            continue;
        };
        if i != idx
            && n.el
                .props
                .semantics
                .as_ref()
                .map(|s| s.hidden)
                .unwrap_or(false)
        {
            continue;
        }
        if let Some(st) = rt.states.get(&n.id) {
            if let Some(lbl) = n
                .el
                .props
                .semantics
                .as_ref()
                .and_then(|s| s.label.clone())
                .filter(|s| !s.is_empty())
            {
                parts.push(lbl);
            } else if i != idx {
                if let Some(name) = uia_node_name(n, st).filter(|s| !s.is_empty()) {
                    parts.push(name);
                }
            }
        }
        for &c in n.children.iter().rev() {
            stack.push(c);
        }
    }
    parts.join(", ")
}
