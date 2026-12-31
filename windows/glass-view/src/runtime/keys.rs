//! `Runtime` keys methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

impl Runtime {
    pub(super) fn set_focus(&mut self, id: Option<u32>) {
        if self.focus == id {
            return;
        }
        self.focus = id;
        let text_id = id.filter(|i| {
            self.node_by_id(*i)
                .map(|n| is_text_kind(&n.el.kind))
                .unwrap_or(false)
        });
        self.input.set_focus(text_id);
        if let Some(i) = text_id {
            if let Some(st) = self.states.get_mut(&i) {
                if let WidgetState::Text(t) = &mut st.widget {
                    t.blink_time = 0.0;
                }
            }
        }
        self.needs_redraw = true;
    }

    pub(super) fn focusable_ids(&self) -> Vec<u32> {
        // Tab / Shift+Tab never escape the topmost blocking overlay:
        // - alert / menu are runtime-drawn (no focusable nodes): the traversal list is empty
        //   and `key_down` cycles the alert's buttons / keeps the menu cursor inside;
        // - sheet / popover: only nodes of the overlay content subtree are reachable.
        let modal_range: Option<(usize, usize)> = match self.overlay_stack.last().map(|e| e.scope) {
            Some(OverlayScope::Alert(_)) | Some(OverlayScope::Menu(_)) => return Vec::new(),
            Some(OverlayScope::Nodes(root_id)) => match self.index_of_id(root_id) {
                Some(r) => Some(self.subtree_range(r)),
                None => return Vec::new(),
            },
            None => None,
        };
        let mut out = Vec::new();
        for (i, n) in self.nodes.iter().enumerate() {
            if !node_focusable(n) {
                continue;
            }
            if let Some((lo, hi)) = modal_range {
                if i < lo || i >= hi {
                    continue;
                }
            }
            if let Some(st) = self.states.get(&n.id) {
                // Target visibility: entering nodes are reachable immediately.
                if st.eff_enabled && st.eff_target_opacity > 0.05 {
                    out.push(n.id);
                }
            }
        }
        out
    }

    /// Node ids reachable by Tab right now (empty while an alert / menu traps focus).
    /// Exposed for tests / host inspection.
    pub fn tab_order(&self) -> Vec<u32> {
        self.focusable_ids()
    }

    /// Moves focus to the next (or previous) focusable node (Tab / Shift+Tab).
    pub fn focus_next(&mut self, reverse: bool) {
        self.sync_internal();
        let ids = self.focusable_ids();
        if ids.is_empty() {
            self.set_focus(None);
            return;
        }
        let idx = self.focus.and_then(|f| ids.iter().position(|&i| i == f));
        let next = match (idx, reverse) {
            (None, false) => ids[0],
            (None, true) => *ids.last().unwrap(),
            (Some(i), false) => ids[(i + 1) % ids.len()],
            (Some(i), true) => ids[(i + ids.len() - 1) % ids.len()],
        };
        if let Some(st) = self.states.get(&next) {
            if st.eff_target_opacity <= 0.05 {
                return;
            }
        }
        self.set_focus(Some(next));
    }

    /// Keyboard key-down (virtual-key code). Routing order:
    ///
    /// 1. An open topmost menu owns ↑ / ↓ / Enter / Esc.
    /// 2. The focused text field / editor owns its editing keys (characters, Backspace,
    ///    Delete, arrows, Home/End, Ctrl+A/C/X/V, multi-line Enter, Enter → `.on_submit`).
    /// 3. Everything else bubbles to [`App::on_key`] (Esc, Ctrl+Enter and other chords,
    ///    every key without text focus, single-line Enter without `.on_submit`, Tab, ...).
    ///    Returning `true` marks the key consumed and skips step 4.
    /// 4. Runtime defaults: Esc dismisses the topmost overlay or blurs; Tab / Shift+Tab moves
    ///    focus; Space / Enter activates the focused button / toggle.
    pub fn key_down(&mut self, vk: u16, ctrl: bool, shift: bool) {
        self.sync_internal();
        let key = KeyEvent::new(vk, ctrl, shift);
        // An open alert dialog is modal: it owns Esc (Cancel), Enter / Space (focused
        // button, initially the default one) and Tab / Shift+Tab (cycle buttons, trapped).
        if let Some(oi) = self.topmost_alert_overlay() {
            if key.is_escape() {
                self.escape_alert(oi);
                return;
            }
            if key.is_tab() {
                self.cycle_alert_focus(shift);
                return;
            }
            if key.is_enter() || (key.is_space() && self.alert_focus.is_some()) {
                let idx = self
                    .alert_focus
                    .unwrap_or_else(|| self.alert_default_index());
                self.activate_alert_button(oi, idx);
                return;
            }
        }
        if self.route_picker_key(key) {
            return;
        }
        if self.route_menu_key(key) {
            return;
        }
        if self.route_text_key(key) {
            return;
        }
        if self.app_on_key(key) {
            return;
        }
        // Window shell default: Ctrl+B collapses / expands the docked sidebar (an app that
        // wants the shortcut itself can consume it in `App::on_key` first).
        if key.ctrl && !key.shift && key.letter() == Some('b') && self.shell_index().is_some() {
            self.toggle_sidebar();
            return;
        }
        if key.is_escape() {
            if let Some(oi) = self.topmost_dismissible_overlay() {
                self.dismiss_overlay(oi);
                return;
            }
        }
        if key.is_tab() {
            self.focus_next(shift);
            return;
        }
        let Some(id) = self.focus else {
            return;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        if is_text_kind(&self.nodes[idx].el.kind) {
            // Single-line Enter without `.on_submit` (or an app that did not consume it) and
            // Esc after a declined App::on_key fall through to plain blur / nothing.
            if key.is_escape() {
                self.set_focus(None);
            }
            return;
        }
        if key.is_escape() {
            self.set_focus(None);
            return;
        }
        if key.is_space() || key.is_enter() {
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
        }
    }

    /// Bubbles a key to `App::on_key`; returns `true` when the app consumed it.
    pub(super) fn app_on_key(&mut self, key: KeyEvent) -> bool {
        let mut hooks = std::mem::take(&mut self.hooks);
        let shared = self.shared.clone();
        let consumed = {
            let app = &mut self.app;
            let mut cx = Cx {
                hooks: &mut hooks,
                index: 0,
                viewport: self.viewport,
                shared: &shared,
            };
            app.on_key(&mut cx, key)
        };
        // `on_key` must not consume body hook slots: `hooks` is restored untouched unless the
        // app called `Cx::use_state` (which is documented as body-only).
        self.hooks = hooks;
        self.drain_commands();
        if consumed {
            self.needs_redraw = true;
        }
        consumed
    }

    /// Currently focused node id.
    pub fn focused(&self) -> Option<u32> {
        self.focus
    }
}
