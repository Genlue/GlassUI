//! `Runtime` picker methods: the runtime-owned dropdown popup of `picker(binding, options)`.
//!
//! The trigger node keeps a `picker_open` flag on its [`NodeState`]; at most one picker is
//! open at a time. Geometry comes from `GlassPicker::menu_frame` (the exact formula
//! `GlassPicker::draw_menu_aligned` paints with), so hit-testing, rendering and the public
//! `picker_menu_rect / picker_menu_rows` queries all share one source of truth.

use super::*;
use crate::state::Binding;

/// Snapshot of the open `picker` dropdown for OS-level `SmoothGlassPopup` hosting.
#[derive(Clone)]
pub(crate) struct PickerPopupInfo {
    pub node_id: u32,
    pub anchor_rect: Rect,
    pub options: Vec<String>,
    pub selected: usize,
    pub dark: bool,
    pub cursor_item: Option<usize>,
}

/// Selected option index of a `Picker` binding, clamped to the option list (`0` when empty).
pub(crate) fn picker_selected(binding: &Binding<usize>, len: usize) -> usize {
    if len == 0 {
        0
    } else {
        binding.get().min(len - 1)
    }
}

impl Runtime {
    /// Id of the currently open picker popup whose trigger is still alive and enabled.
    pub(crate) fn open_picker_id(&self) -> Option<u32> {
        let id = self
            .states
            .iter()
            .find(|(_, s)| s.picker_open)
            .map(|(id, _)| *id)?;
        let node = self.node_by_id(id)?;
        if !node.el.props.enabled || !matches!(node.el.kind, ElementKind::Picker { .. }) {
            return None;
        }
        if !self.states.get(&id).map(|s| s.eff_enabled).unwrap_or(false) {
            return None;
        }
        Some(id)
    }

    /// Clears stale open flags / hover references after layout (node removed, disabled, ...).
    pub(super) fn sanitize_pickers(&mut self) {
        let mut keep: Option<u32> = None;
        for i in 0..self.nodes.len() {
            let id = self.nodes[i].id;
            let is_picker = matches!(self.nodes[i].el.kind, ElementKind::Picker { .. });
            let enabled = self.nodes[i].el.props.enabled;
            let Some(st) = self.states.get_mut(&id) else {
                continue;
            };
            if st.picker_open && (!is_picker || !enabled || !st.eff_enabled) {
                st.picker_open = false;
                st.picker_t.snap(0.0);
            }
            if st.picker_open {
                keep = Some(id);
            }
        }
        let stale = |r: Option<(u32, usize)>, keep: Option<u32>| r.is_some() && r.map(|(id, _)| id) != keep;
        if stale(self.picker_hover, keep) {
            self.picker_hover = None;
        }
        if stale(self.picker_cursor, keep) {
            self.picker_cursor = None;
        }
        if stale(self.picker_pressed, keep) {
            self.picker_pressed = None;
        }
    }

    /// Opens the popup of picker `id` (closing any other open picker popup). The popup
    /// entrance spring restarts from `0` and is stepped by `Runtime::tick`.
    pub(crate) fn open_picker(&mut self, id: u32) {
        for st in self.states.values_mut() {
            if st.picker_open {
                st.picker_open = false;
                st.picker_t.snap(0.0);
            }
        }
        if let Some(st) = self.states.get_mut(&id) {
            st.picker_open = true;
            st.picker_t.snap(0.0);
            st.picker_t.target = 1.0;
        }
        self.picker_hover = None;
        self.picker_cursor = None;
        self.picker_pressed = None;
        self.needs_redraw = true;
    }

    /// Closes whichever picker popup is open (if any) and clears its hover / cursor / press.
    pub(crate) fn close_picker(&mut self) {
        let mut any = false;
        for st in self.states.values_mut() {
            if st.picker_open {
                st.picker_open = false;
                st.picker_t.snap(0.0);
                any = true;
            }
        }
        if any
            || self.picker_hover.is_some()
            || self.picker_cursor.is_some()
            || self.picker_pressed.is_some()
        {
            self.needs_redraw = true;
        }
        self.picker_hover = None;
        self.picker_cursor = None;
        self.picker_pressed = None;
    }

    /// Popup geometry (`PickerMenuFrame`) of picker node `id`: `base` menu rect + one
    /// absolute row rect per option, derived from the trigger's current visual rect.
    pub(crate) fn picker_frame_of(&self, id: u32) -> Option<glass_ui::PickerMenuFrame> {
        let idx = self.node_index_by_id(id)?;
        let ElementKind::Picker { binding, options } = &self.nodes[idx].el.kind else {
            return None;
        };
        let visual = self.states.get(&id).map(|s| s.visual)?;
        let selected = picker_selected(binding, options.len());
        Some(layout::picker_menu_frame(visual, options, selected))
    }

    /// Base rect of the open `picker` popup menu (`GlassPicker::menu_frame`); `None` when no
    /// picker popup is open. Aligned to the trigger: `x = trigger.x`,
    /// `width = max(trigger.w, 164)`, the selected row centred on the trigger's centre y.
    pub fn picker_menu_rect(&self) -> Option<Rect> {
        let id = self.open_picker_id()?;
        Some(self.picker_frame_of(id)?.base)
    }

    /// Absolute row rects (one per option, in option order) of the open `picker` popup;
    /// empty when no picker popup is open.
    pub fn picker_menu_rows(&self) -> Vec<Rect> {
        let Some(id) = self.open_picker_id() else {
            return Vec::new();
        };
        self.picker_frame_of(id)
            .map(|f| f.items)
            .unwrap_or_default()
    }

    /// Whether a `picker` option popup is currently open.
    pub fn picker_menu_open(&self) -> bool {
        self.open_picker_id().is_some()
    }

    /// Node id of the open `picker` trigger (if any).
    pub fn picker_open_id(&self) -> Option<u32> {
        self.open_picker_id()
    }

    /// Descriptor of the open `picker` dropdown for OS-level `SmoothGlassPopup` hosting.
    pub(crate) fn active_picker_popup_info(&self) -> Option<PickerPopupInfo> {
        let id = self.open_picker_id()?;
        let idx = self.node_index_by_id(id)?;
        let ElementKind::Picker { binding, options } = &self.nodes[idx].el.kind else {
            return None;
        };
        if options.is_empty() {
            return None;
        }
        let anchor_rect = self.states.get(&id)?.visual;
        let selected = picker_selected(binding, options.len());
        let mut dark = self.dark;
        let mut cur = Some(idx);
        while let Some(p) = cur {
            if let Some(d) = self.nodes[p].el.props.dark {
                dark = d;
                break;
            }
            cur = self.nodes[p].parent;
        }
        let cursor_item = self
            .picker_cursor
            .and_then(|(nid, i)| (nid == id && i < options.len()).then_some(i));
        Some(PickerPopupInfo {
            node_id: id,
            anchor_rect,
            options: options.clone(),
            selected,
            dark,
            cursor_item,
        })
    }

    /// Selects `item` in picker `id`: closes the popup and writes the binding (when it
    /// changed, so selecting the current option just closes without a rebuild).
    pub(crate) fn select_picker_item(&mut self, id: u32, item: usize) {
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let ElementKind::Picker { binding, options } = self.nodes[idx].el.kind.clone() else {
            return;
        };
        let n = options.len();
        self.close_picker();
        if n == 0 {
            return;
        }
        let item = item.min(n - 1);
        if binding.get() != item {
            binding.set(item);
        }
        self.needs_redraw = true;
    }

    /// Keyboard routing while a picker popup is open: ↑ / ↓ move the cursor (starting from
    /// the selected option), Enter / Space selects the cursor row, Esc closes, Tab is
    /// swallowed (the popup keeps the keyboard). Returns `true` when the key was consumed.
    pub(crate) fn route_picker_key(&mut self, key: KeyEvent) -> bool {
        const VK_UP: u16 = 0x26;
        const VK_DOWN: u16 = 0x28;
        let Some(id) = self.open_picker_id() else {
            return false;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return false;
        };
        let (sel, n) = match &self.nodes[idx].el.kind {
            ElementKind::Picker { binding, options } => {
                (picker_selected(binding, options.len()), options.len())
            }
            _ => return false,
        };
        if key.is_escape() {
            self.close_picker();
            return true;
        }
        if key.is_tab() {
            return true;
        }
        if key.vk == VK_UP || key.vk == VK_DOWN {
            if n == 0 {
                return true;
            }
            let up = key.vk == VK_UP;
            let cur = match self.picker_cursor {
                Some((o, i)) if o == id && i < n => i,
                _ => sel.min(n - 1),
            };
            let next = if up { (cur + n - 1) % n } else { (cur + 1) % n };
            self.picker_cursor = Some((id, next));
            self.picker_hover = None;
            self.needs_redraw = true;
            return true;
        }
        if key.is_enter() || key.is_space() {
            let item = match self.picker_cursor {
                Some((o, i)) if o == id && i < n => i,
                _ => sel,
            };
            if n > 0 {
                self.select_picker_item(id, item);
            } else {
                self.close_picker();
            }
            return true;
        }
        false
    }
}
