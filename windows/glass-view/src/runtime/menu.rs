//! `Runtime` menu methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

/// Snapshot of the topmost open `.menu(..)` overlay for OS-level `SmoothGlassPopup` hosting.
#[derive(Clone)]
pub(crate) struct MenuPopupInfo {
    pub anchor_id: u32,
    pub overlay_idx: usize,
    pub anchor_rect: Rect,
    pub align: crate::layout::Align,
    pub items: Vec<crate::element::MenuItem>,
    pub dark: bool,
    pub cursor_item: Option<usize>,
    pub panel_w: f32,
    pub panel_h: f32,
    pub cols: crate::layout::MenuColumns,
    pub selectable_rects: Vec<Rect>,
    pub item_map: Vec<usize>,
}

impl Runtime {
    pub(super) fn index_of_id(&self, id: u32) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }

    /// Identity of every open blocking overlay scope, bottom → top (alert / menu / sheet /
    /// popover); `.overlay` decorations are transparent and ignored.
    pub(super) fn current_overlay_scopes(&self) -> Vec<OverlayScope> {
        let mut out = Vec::new();
        for ov in self.overlays.iter() {
            let scope = match &ov.kind {
                OverlayKind::Overlay { .. } => continue,
                OverlayKind::Alert { .. } | OverlayKind::ActionSheet { .. } => {
                    match self.nodes.get(ov.anchor) {
                        Some(n) => OverlayScope::Alert(n.id),
                        None => continue,
                    }
                }
                OverlayKind::Menu { .. } => match self.nodes.get(ov.anchor) {
                    Some(n) => OverlayScope::Menu(n.id),
                    None => continue,
                },
                OverlayKind::Sheet { .. }
                | OverlayKind::FullScreenCover { .. }
                | OverlayKind::Popover { .. } => {
                    let Some(id) = ov
                        .root
                        .and_then(|r| self.nodes.get(r))
                        .or_else(|| self.nodes.get(ov.anchor))
                        .map(|n| n.id)
                    else {
                        continue;
                    };
                    OverlayScope::Nodes(id)
                }
            };
            out.push(scope);
        }
        out
    }

    /// Whether `id` is present, focusable and enabled in the current tree.
    pub(super) fn focusable_alive(&self, id: u32) -> bool {
        self.node_by_id(id)
            .map(|n| node_focusable(n) && n.el.props.enabled && node_focusable(n))
            .unwrap_or(false)
    }

    /// Moves focus into a newly opened blocking overlay scope.
    pub(super) fn enter_overlay_scope(&mut self, scope: Option<OverlayScope>) {
        match scope {
            Some(OverlayScope::Alert(_)) => {
                self.set_focus(None);
                self.alert_focus = Some(self.alert_default_index());
            }
            Some(OverlayScope::Menu(_)) => {
                self.set_focus(None);
                self.menu_cursor = None;
            }
            Some(OverlayScope::Nodes(root_id)) => {
                let inside = self
                    .focus
                    .map(|f| self.in_subtree_of(root_id, f))
                    .unwrap_or(false);
                if !inside {
                    let first = self.first_focusable_within(root_id);
                    self.set_focus(first);
                }
            }
            None => {}
        }
    }

    pub(super) fn in_subtree_of(&self, root_id: u32, id: u32) -> bool {
        let (Some(root), Some(target)) = (self.index_of_id(root_id), self.index_of_id(id)) else {
            return false;
        };
        let (lo, hi) = self.subtree_range(root);
        target >= lo && target < hi
    }

    pub(super) fn first_focusable_within(&self, root_id: u32) -> Option<u32> {
        let root = self.index_of_id(root_id)?;
        let (lo, hi) = self.subtree_range(root);
        for i in lo..hi.min(self.nodes.len()) {
            let n = &self.nodes[i];
            if !node_focusable(n) || !n.el.props.enabled {
                continue;
            }
            if let Some(st) = self.states.get(&n.id) {
                if st.eff_enabled && st.eff_target_opacity > 0.05 {
                    return Some(n.id);
                }
            }
        }
        None
    }

    /// Applies the overlay focus-trap / restore transitions after a rebuild.
    pub(super) fn sync_overlay_focus(&mut self) {
        let new_stack = self.current_overlay_scopes();
        let old_len = self.overlay_stack.len();
        let mut k = 0usize;
        while k < old_len && k < new_stack.len() && self.overlay_stack[k].scope == new_stack[k] {
            k += 1;
        }
        if k == old_len && k == new_stack.len() {
            // Same stack: keep the focused alert button valid (the button list may shrink).
            if matches!(new_stack.last(), Some(OverlayScope::Alert(_))) {
                let oi = self.topmost_alert_overlay();
                let len = oi.map(|o| self.alert_buttons(o).len()).unwrap_or(0);
                if len == 0 {
                    self.alert_focus = None;
                } else if self.alert_focus.map(|i| i >= len).unwrap_or(true) {
                    self.alert_focus = Some(self.alert_default_index());
                }
            }
            return;
        }
        let grew = new_stack.len() > old_len && k == old_len;
        // Pop closed overlays (top first): `closed_returns[0]` is the focus saved when the
        // topmost closed overlay opened.
        let mut closed_returns: Vec<Option<u32>> = Vec::new();
        while self.overlay_stack.len() > k {
            if let Some(e) = self.overlay_stack.pop() {
                closed_returns.push(e.return_to);
            }
        }
        // Push newly opened overlays, each saving the focus that existed just before it.
        for scope in new_stack.iter().skip(k) {
            let ret = self.focus;
            self.overlay_stack.push(OverlayFocusEntry {
                scope: *scope,
                return_to: ret,
            });
        }
        if grew {
            self.enter_overlay_scope(new_stack.last().copied());
            return;
        }
        // Something closed: restore the saved focus one layer at a time.
        let ret = closed_returns.first().copied().flatten();
        match new_stack.last().copied() {
            None => {
                // All overlays closed: focus returns to the opener (outermost saved node).
                let base = closed_returns.last().copied().flatten();
                self.alert_focus = None;
                match base {
                    Some(id) if self.focusable_alive(id) => self.set_focus(Some(id)),
                    _ => self.set_focus(None),
                }
            }
            Some(OverlayScope::Alert(_)) => {
                self.set_focus(None);
                self.alert_focus = Some(self.alert_default_index());
            }
            Some(OverlayScope::Menu(_)) => {
                self.set_focus(None);
                self.menu_cursor = None;
                self.alert_focus = None;
            }
            Some(OverlayScope::Nodes(root_id)) => {
                self.alert_focus = None;
                // Only restore inside the overlay that is now on top; a node outside its
                // scope falls back to the first focusable node of that overlay.
                let allowed = ret
                    .filter(|&id| self.focusable_alive(id) && self.in_subtree_of(root_id, id));
                match allowed {
                    Some(id) => self.set_focus(Some(id)),
                    None => {
                        let inside = self
                            .focus
                            .map(|f| self.in_subtree_of(root_id, f) && self.focusable_alive(f))
                            .unwrap_or(false);
                        if !inside {
                            let first = self.first_focusable_within(root_id);
                            self.set_focus(first);
                        }
                    }
                }
            }
        }
    }

    /// Focuses the first node carrying `key` when it is focusable and enabled.
    pub(super) fn focus_key_now(&mut self, key: &str) -> bool {
        let Some(&id) = self.keys.get(key).and_then(|v| v.first()) else {
            return false;
        };
        let Some(node) = self.node_by_id(id) else {
            return false;
        };
        if !node_focusable(node) || !node.el.props.enabled {
            return false;
        }
        if self.focus != Some(id) {
            self.set_focus(Some(id));
        }
        true
    }

    /// Moves keyboard focus to the first node carrying `key` (public; same rules as
    /// `Cx::request_focus`). Returns `true` when focus was given.
    pub fn request_focus(&mut self, key: &str) -> bool {
        self.sync_internal();
        self.focus_key_now(key)
    }

    /// Index of the topmost open alert overlay.
    pub(crate) fn topmost_alert_overlay(&self) -> Option<usize> {
        self.overlays
            .iter()
            .rposition(|o| matches!(o.kind, OverlayKind::Alert { .. } | OverlayKind::ActionSheet { .. }))
    }

    /// Display buttons of the open alert (index `oi`), or empty when there is none.
    pub(crate) fn alert_buttons(&self, oi: usize) -> Vec<crate::element::AlertButton> {
        match self.overlays.get(oi).map(|o| &o.kind) {
            Some(OverlayKind::Alert { options, .. })
            | Some(OverlayKind::ActionSheet { options, .. }) => {
                crate::layout::alert_display_buttons(options)
            }
            _ => Vec::new(),
        }
    }

    /// Default focused button index of the topmost alert: the first `Default`-styled button,
    /// otherwise the last non-Cancel button, otherwise the first button.
    pub(super) fn alert_default_index(&self) -> usize {
        let Some(oi) = self.topmost_alert_overlay() else {
            return 0;
        };
        let buttons = self.alert_buttons(oi);
        if let Some(i) = buttons
            .iter()
            .position(|b| b.style == AlertButtonStyle::Default)
        {
            return i;
        }
        if let Some(i) = buttons
            .iter()
            .rposition(|b| b.style != AlertButtonStyle::Cancel)
        {
            return i;
        }
        0
    }

    /// Focused button index of the open alert dialog (index into the alert's display button
    /// list, which equals `AlertOptions::buttons` unless that list is empty).
    pub fn alert_focus_index(&self) -> Option<usize> {
        self.alert_focus
    }

    /// Panel + button geometry of the topmost open alert: `(panel rect, [(button index, rect)])`.
    pub fn alert_geometry(&self) -> Option<(Rect, Vec<(usize, Rect)>)> {
        let oi = self.topmost_alert_overlay()?;
        let panel = *self.overlay_rects.get(oi)?;
        let rects = match &self.overlays[oi].kind {
            OverlayKind::ActionSheet { options, .. } => {
                crate::layout::action_sheet_button_layout(panel, options, &*self.measure)
            }
            _ => {
                let buttons = self.alert_buttons(oi);
                crate::layout::alert_button_layout(panel, &buttons, &*self.measure)
            }
        };
        Some((panel, rects))
    }

    /// Panel rect + stacked `(display button index, rect)` of the topmost action sheet
    /// (same shape as [`Runtime::alert_geometry`]); `None` when no action sheet is open.
    pub fn action_sheet_geometry(&self) -> Option<(Rect, Vec<(usize, Rect)>)> {
        let oi = self.topmost_alert_overlay()?;
        if !matches!(self.overlays.get(oi).map(|o| &o.kind), Some(OverlayKind::ActionSheet { .. }))
        {
            return None;
        }
        self.alert_geometry()
    }

    /// Clickable button rects of the topmost alert, in display-button order.
    pub fn alert_button_rects(&self) -> Vec<Rect> {
        let Some((_, layout)) = self.alert_geometry() else {
            return Vec::new();
        };
        let mut out = vec![Rect::default(); layout.len()];
        for (i, r) in layout {
            if i < out.len() {
                out[i] = r;
            }
        }
        out
    }

    /// Panel rect of the topmost open `.menu(..)` overlay (anchored menu), if any.
    pub fn menu_panel_rect(&self) -> Option<Rect> {
        let (oi, _) = self
            .overlays
            .iter()
            .enumerate()
            .rev()
            .find(|(_, o)| matches!(o.kind, OverlayKind::Menu { .. }))?;
        self.overlay_rects.get(oi).copied()
    }

    /// Row rects (one per item, including separators) of the topmost open `.menu(..)`
    /// overlay. Empty when no menu is open.
    pub fn menu_row_rects(&self) -> Vec<Rect> {
        let Some(oi) = self
            .overlays
            .iter()
            .rposition(|o| matches!(o.kind, OverlayKind::Menu { .. }))
        else {
            return Vec::new();
        };
        let Some(rect) = self.overlay_rects.get(oi).copied() else {
            return Vec::new();
        };
        match &self.overlays[oi].kind {
            OverlayKind::Menu { items, .. } => layout::menu_row_rects(rect, items),
            _ => Vec::new(),
        }
    }

    /// Runs alert button `button` (index into the display list): its `on_action`, then the
    /// overlay's `on_dismiss` (buttons always close the dialog).
    pub(super) fn activate_alert_button(&mut self, oi: usize, button: usize) {
        let Some(
            OverlayKind::Alert {
                options,
                on_dismiss,
                on_dismiss_cx,
            }
            | OverlayKind::ActionSheet {
                options,
                on_dismiss,
                on_dismiss_cx,
            },
        ) = self.overlays.get(oi).map(|o| &o.kind)
        else {
            return;
        };
        let buttons = crate::layout::alert_display_buttons(options);
        let (action, action_cx) = buttons
            .get(button)
            .map(|b| (b.on_action.clone(), b.on_action_cx.clone()))
            .unwrap_or((None, None));
        let (dismiss, dismiss_cx) = (on_dismiss.clone(), on_dismiss_cx.clone());
        self.run_callbacks(action, action_cx);
        self.run_callbacks(dismiss, dismiss_cx);
        self.needs_redraw = true;
        // Apply any state side effects queued through ActionCx / toast commands.
        self.drain_commands();
    }

    /// Index of the Cancel-styled button of alert `oi` (display list), if any.
    pub(super) fn alert_cancel_index(&self, oi: usize) -> Option<usize> {
        let buttons = self.alert_buttons(oi);
        buttons
            .iter()
            .position(|b| b.style == AlertButtonStyle::Cancel)
    }

    /// Esc on an open alert: runs the Cancel button (if any), then `on_dismiss`.
    pub(super) fn escape_alert(&mut self, oi: usize) {
        let cancel = self.alert_cancel_index(oi);
        let (dismiss, dismiss_cx) = match self.overlays.get(oi).map(|o| &o.kind) {
            Some(OverlayKind::Alert {
                on_dismiss,
                on_dismiss_cx,
                ..
            })
            | Some(OverlayKind::ActionSheet {
                on_dismiss,
                on_dismiss_cx,
                ..
            }) => (on_dismiss.clone(), on_dismiss_cx.clone()),
            _ => (None, None),
        };
        if let Some(bi) = cancel {
            let (action, action_cx) = match self.overlays.get(oi).map(|o| &o.kind) {
                Some(OverlayKind::Alert { options, .. })
                | Some(OverlayKind::ActionSheet { options, .. }) => {
                    let buttons = crate::layout::alert_display_buttons(options);
                    buttons
                        .get(bi)
                        .map(|b| (b.on_action.clone(), b.on_action_cx.clone()))
                        .unwrap_or((None, None))
                }
                _ => (None, None),
            };
            self.run_callbacks(action, action_cx);
        }
        self.run_callbacks(dismiss, dismiss_cx);
        self.needs_redraw = true;
        self.drain_commands();
    }

    /// Cycles the alert's focused button (Tab / Shift+Tab wrap around, never escaping).
    pub(super) fn cycle_alert_focus(&mut self, reverse: bool) {
        let Some(oi) = self.topmost_alert_overlay() else {
            return;
        };
        let n = self.alert_buttons(oi).len();
        if n == 0 {
            self.alert_focus = None;
            return;
        }
        let cur = self.alert_focus.unwrap_or(0).min(n - 1);
        let next = if reverse { (cur + n - 1) % n } else { (cur + 1) % n };
        self.alert_focus = Some(next);
        self.needs_redraw = true;
    }

    /// Dismisses one overlay by invoking its `on_dismiss` (popover / sheet / menu).
    pub(super) fn dismiss_overlay(&mut self, oi: usize) {
        let Some(ov) = self.overlays.get(oi) else {
            return;
        };
        let (cb, cb_cx) = match &ov.kind {
            OverlayKind::Popover {
                on_dismiss,
                on_dismiss_cx,
                ..
            }
            | OverlayKind::Sheet {
                on_dismiss,
                on_dismiss_cx,
            }
            | OverlayKind::FullScreenCover {
                on_dismiss,
                on_dismiss_cx,
            }
            | OverlayKind::Menu {
                on_dismiss,
                on_dismiss_cx,
                ..
            }
            | OverlayKind::Alert {
                on_dismiss,
                on_dismiss_cx,
                ..
            }
            | OverlayKind::ActionSheet {
                on_dismiss,
                on_dismiss_cx,
                ..
            } => (on_dismiss.clone(), on_dismiss_cx.clone()),
            OverlayKind::Overlay { .. } => (None, None),
        };
        self.menu_cursor = None;
        self.menu_hover = None;
        self.menu_pressed = None;
        self.alert_pressed = None;
        self.run_callbacks(cb, cb_cx);
        self.needs_redraw = true;
    }

    /// Topmost overlay that can be dismissed with Esc (popover / sheet / menu); `.overlay`
    /// decorations are skipped.
    pub(super) fn topmost_dismissible_overlay(&self) -> Option<usize> {
        self.overlays
            .iter()
            .rposition(|o| !matches!(o.kind, OverlayKind::Overlay { .. }))
    }

    /// Returns the topmost open `.menu(..)` overlay descriptor for OS-level floating popup hosting.
    pub(crate) fn active_menu_popup_info(&self) -> Option<MenuPopupInfo> {
        let oi = self
            .overlays
            .iter()
            .rposition(|o| matches!(o.kind, OverlayKind::Menu { .. }))?;
        let ov = &self.overlays[oi];
        let OverlayKind::Menu { items, align, .. } = &ov.kind else {
            return None;
        };
        if items.is_empty() {
            return None;
        }
        let anchor_id = self.nodes.get(ov.anchor).map(|n| n.id)?;
        let anchor_rect = self
            .states
            .get(&anchor_id)
            .map(|s| s.visual)
            .or_else(|| self.overlay_rects.get(oi).copied())?;
        let dark = ov.dark.unwrap_or(self.dark);
        let cols = layout::menu_columns(&*self.measure, items);
        let panel_w = layout::menu_panel_width(&*self.measure, items);
        let panel_h = layout::menu_panel_height(items);
        let rows = layout::menu_row_rects(Rect::new(0.0, 0.0, panel_w, panel_h), items);
        let mut selectable_rects = Vec::new();
        let mut item_map = Vec::new();
        for (i, item) in items.iter().enumerate() {
            if !item.separator && !item.disabled {
                if let Some(r) = rows.get(i).copied() {
                    selectable_rects.push(r);
                    item_map.push(i);
                }
            }
        }
        let cursor_item = self
            .menu_cursor
            .and_then(|(o, i)| (o == oi && i < items.len()).then_some(i));
        Some(MenuPopupInfo {
            anchor_id,
            overlay_idx: oi,
            anchor_rect,
            align: *align,
            items: items.clone(),
            dark,
            cursor_item,
            panel_w,
            panel_h,
            cols,
            selectable_rects,
            item_map,
        })
    }

    /// Activates an item in the topmost open `.menu(..)` overlay (used by `SmoothGlassPopup`).
    pub(crate) fn activate_topmost_menu_item(&mut self, item: usize) {
        if let Some(oi) = self
            .overlays
            .iter()
            .rposition(|o| matches!(o.kind, OverlayKind::Menu { .. }))
        {
            self.activate_menu_item(oi, item);
        }
    }

    /// Dismisses the topmost open `.menu(..)` overlay (used by `SmoothGlassPopup`).
    pub(crate) fn dismiss_topmost_menu(&mut self) {
        if let Some(oi) = self
            .overlays
            .iter()
            .rposition(|o| matches!(o.kind, OverlayKind::Menu { .. }))
        {
            self.dismiss_overlay(oi);
        }
    }

    /// Dismisses any open menu or picker owned externally by `SmoothGlassPopup` (e.g. on owner
    /// deactivate / move / resize).
    pub(crate) fn dismiss_external_interactive_popup(&mut self) -> bool {
        let mut closed = false;
        if self.open_picker_id().is_some() {
            self.close_picker();
            closed = true;
        }
        if let Some(oi) = self
            .overlays
            .iter()
            .rposition(|o| matches!(o.kind, OverlayKind::Menu { .. }))
        {
            self.dismiss_overlay(oi);
            closed = true;
        }
        closed
    }

    /// Runs the selected menu row's `on_select` (or `on_select_cx`) and dismisses the menu
    /// (`on_dismiss`). Disabled / separator rows are ignored.
    pub(super) fn activate_menu_item(&mut self, oi: usize, item: usize) {
        let (action, action_cx, dismiss, dismiss_cx) = match self.overlays.get(oi).map(|o| &o.kind) {
            Some(OverlayKind::Menu {
                items,
                on_dismiss,
                on_dismiss_cx,
                ..
            }) => match items.get(item) {
                Some(it) if !it.separator && !it.disabled => (
                    it.on_select.clone(),
                    it.on_select_cx.clone(),
                    on_dismiss.clone(),
                    on_dismiss_cx.clone(),
                ),
                _ => return,
            },
            _ => return,
        };
        self.menu_cursor = None;
        self.menu_hover = None;
        self.menu_pressed = None;
        self.needs_redraw = true;
        self.run_callbacks(action, action_cx);
        self.run_callbacks(dismiss, dismiss_cx);
        self.drain_commands();
    }

    /// Menu keyboard navigation: the topmost overlay, when it is a menu, owns ↑ / ↓ / Enter /
    /// Esc (the cursor row is highlighted like hover and Enter activates it).
    pub(super) fn route_menu_key(&mut self, key: KeyEvent) -> bool {
        const VK_UP: u16 = 0x26;
        const VK_DOWN: u16 = 0x28;
        let Some(oi) = self.topmost_dismissible_overlay() else {
            return false;
        };
        let selectable: Vec<bool> = match &self.overlays[oi].kind {
            OverlayKind::Menu { items, .. } => items
                .iter()
                .map(|i| !i.separator && !i.disabled)
                .collect(),
            _ => return false,
        };
        let count = selectable.len();
        if count == 0 {
            return false;
        }
        if key.vk == VK_UP || key.vk == VK_DOWN {
            let up = key.vk == VK_UP;
            let cur = match self.menu_cursor {
                Some((o, i)) if o == oi && i < count => Some(i),
                _ => None,
            };
            // First press from "no cursor" lands on the first (↓) / last (↑) selectable row.
            let mut idx = cur.unwrap_or(if up { count } else { count - 1 });
            let mut next = None;
            for _ in 0..count {
                idx = if up {
                    (idx + count - 1) % count
                } else {
                    (idx + 1) % count
                };
                if selectable[idx] {
                    next = Some(idx);
                    break;
                }
            }
            if let Some(n) = next {
                self.menu_cursor = Some((oi, n));
            }
            self.needs_redraw = true;
            return true;
        }
        if key.is_enter() {
            if let Some((o, i)) = self.menu_cursor {
                if o == oi && i < count && selectable[i] {
                    self.activate_menu_item(oi, i);
                    return true;
                }
            }
            return false;
        }
        if key.is_escape() {
            self.dismiss_overlay(oi);
            return true;
        }
        // Tab never escapes an open menu: it is swallowed (the menu keeps the keyboard).
        if key.is_tab() {
            return true;
        }
        false
    }
}
