//! `Runtime` pointer methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

impl Runtime {
    pub(crate) fn node_by_id(&self, id: u32) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub(super) fn node_index_by_id(&self, id: u32) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }

    /// Result of resolving the pointer against the overlay layer and the main tree.
    pub(crate) fn resolve_hit(&self, x: f32, y: f32) -> HitTarget {
        // An open `picker` option popup sits above the overlay layer: rows select, its
        // padding swallows clicks, anything else (including the trigger) closes it and is
        // swallowed — same semantics as an anchored `.menu`.
        if let Some(id) = self.open_picker_id() {
            if self.external_picker {
                // Live host displays the picker in an OS-level `SmoothGlassPopup` outside this
                // window: any pointer event reaching the main HWND is strictly outside it.
                return HitTarget::PickerBlocked { dismiss: true };
            }
            if let Some(frame) = self.picker_frame_of(id) {
                if rect_contains(frame.base, x, y) {
                    let idx = frame.items.iter().position(|r| rect_contains(*r, x, y));
                    return match idx {
                        Some(item) => HitTarget::PickerItem { node: id, item },
                        None => HitTarget::PickerBlocked { dismiss: false },
                    };
                }
                return HitTarget::PickerBlocked { dismiss: true };
            }
        }
        // Overlays are checked topmost → bottom. Popovers / sheets / menus block the tree
        // behind them; `.overlay` decorations are transparent outside their own nodes.
        for oi in (0..self.overlays.len()).rev() {
            let ov = &self.overlays[oi];
            let rect = self.overlay_rects.get(oi).copied().unwrap_or_default();
            match &ov.kind {
                OverlayKind::Menu { items, .. } => {
                    if self.external_menu {
                        // Live host displays the menu in an OS-level `SmoothGlassPopup` outside
                        // this window: any pointer event reaching the main HWND is strictly outside.
                        return HitTarget::Blocked { overlay: oi, dismiss: true };
                    }
                    if rect_contains(rect, x, y) {
                        let rows = layout::menu_row_rects(rect, items);
                        let idx = (0..items.len()).find(|&i| {
                            rows.get(i).map(|r| rect_contains(*r, x, y)).unwrap_or(false)
                        });
                        return match idx {
                            // Separator / disabled rows swallow the hit: no hover, no
                            // activation, and the menu stays open (not an outside click).
                            Some(item)
                                if !items[item].separator && !items[item].disabled =>
                            {
                                HitTarget::Menu { overlay: oi, item }
                            }
                            _ => HitTarget::Blocked { overlay: oi, dismiss: false },
                        };
                    }
                    return HitTarget::Blocked { overlay: oi, dismiss: true };
                }
                OverlayKind::Popover { .. } => {
                    if rect_contains(rect, x, y) {
                        if let Some(id) = self.hit_node_in(ov.root, x, y) {
                            return HitTarget::Node(id);
                        }
                        return HitTarget::Blocked { overlay: oi, dismiss: false };
                    }
                    // Clicking anywhere else (including the anchor) dismisses the popover
                    // and is swallowed so the click does not leak to the tree underneath.
                    return HitTarget::Blocked { overlay: oi, dismiss: true };
                }
                OverlayKind::Sheet { .. } => {
                    if rect_contains(rect, x, y) {
                        if let Some(id) = self.hit_node_in(ov.root, x, y) {
                            return HitTarget::Node(id);
                        }
                        // Clicking non-interactive padding inside the sheet keeps it open
                        // and swallows the click so nothing underneath runs.
                        return HitTarget::Blocked { overlay: oi, dismiss: false };
                    }
                    // Clicking the dimmed scrim outside the centered sheet dismisses it
                    // and swallows the click so nothing underneath runs.
                    return HitTarget::Blocked { overlay: oi, dismiss: true };
                }
                OverlayKind::FullScreenCover { .. } => {
                    if rect_contains(rect, x, y) {
                        if let Some(id) = self.hit_node_in(ov.root, x, y) {
                            return HitTarget::Node(id);
                        }
                    }
                    // Full-screen modal covers block everything behind them.
                    return HitTarget::Blocked { overlay: oi, dismiss: false };
                }
                OverlayKind::Alert { options, .. } => {
                    if rect_contains(rect, x, y) {
                        let buttons = crate::layout::alert_display_buttons(options);
                        for (bi, br) in
                            crate::layout::alert_button_layout(rect, &buttons, &*self.measure)
                        {
                            if rect_contains(br, x, y) {
                                return HitTarget::AlertButton {
                                    overlay: oi,
                                    button: bi,
                                };
                            }
                        }
                    }
                    // Modal: the scrim and the panel's empty areas swallow every hit; the
                    // tree (and any overlay below) is not reachable.
                    return HitTarget::Blocked {
                        overlay: oi,
                        dismiss: false,
                    };
                }
                OverlayKind::ActionSheet { options, .. } => {
                    if rect_contains(rect, x, y) {
                        for (bi, br) in crate::layout::action_sheet_button_layout(
                            rect,
                            options,
                            &*self.measure,
                        ) {
                            if rect_contains(br, x, y) {
                                return HitTarget::AlertButton {
                                    overlay: oi,
                                    button: bi,
                                };
                            }
                        }
                        // Panel padding swallows clicks without dismissing.
                        return HitTarget::Blocked {
                            overlay: oi,
                            dismiss: false,
                        };
                    }
                    // Clicking the dimmed scrim outside the action sheet dismisses it
                    // and swallows the click so nothing underneath runs.
                    return HitTarget::Blocked {
                        overlay: oi,
                        dismiss: true,
                    };
                }
                OverlayKind::Overlay { .. } => {
                    if let Some(id) = self.hit_node_in(ov.root, x, y) {
                        return HitTarget::Node(id);
                    }
                }
            }
        }
        // Window shell (docked sidebar + chrome) sits above the main tree: the docked sidebar
        // swallows hits (never falls through to the detail), chrome controls claim their own
        // regions (so the host never treats them as caption drag).
        if let Some(t) = self.hit_shell(x, y) {
            return t;
        }
        if let Some(id) = self.hit_node_in(Some(0), x, y) {
            return HitTarget::Node(id);
        }
        HitTarget::None
    }

    /// Topmost interactive node of the subtree rooted at `root` (or of the whole arena when
    /// `root` is `None`) under `(x, y)`, honoring z-order, clips, `.enabled`, `.hit_test`
    /// and animated offset / scale. Visibility uses the **target** opacity so entering
    /// `.transition(..)` nodes are hittable from their first frame.
    pub(super) fn hit_node_in(&self, root: Option<usize>, x: f32, y: f32) -> Option<u32> {
        let all = self.nodes.len();
        let (lo, hi) = match root {
            Some(root) => self.subtree_range(root),
            None => (0, all),
        };
        for i in (lo..hi.min(all)).rev() {
            let node = &self.nodes[i];
            if !node_interactive(node) {
                continue;
            }
            let Some(st) = self.states.get(&node.id) else {
                continue;
            };
            if !st.eff_enabled || !node.el.props.hit_test || st.eff_target_opacity < 0.02 {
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

    /// Topmost interactive node under `(x, y)`, honoring z-order, clips, `.enabled`,
    /// `.hit_test`, animated offset / scale, and the overlay layer (popovers / sheets /
    /// menus block hits behind them; `.overlay` decorations only claim their own nodes).
    pub fn hit_test(&self, x: f32, y: f32) -> Option<HitInfo> {
        match self.resolve_hit(x, y) {
            HitTarget::Node(id) => self.node_by_id(id).map(|n| HitInfo {
                id,
                path: n.path.clone(),
            }),
            // Shell chrome / docked sidebar report the shell node as the hit owner.
            HitTarget::WindowButton { .. }
            | HitTarget::SidebarToggle
            | HitTarget::SidebarItem { .. }
            | HitTarget::Sidebar => {
                let si = self.shell_index()?;
                let n = self.nodes.get(si)?;
                Some(HitInfo {
                    id: n.id,
                    path: n.path.clone(),
                })
            }
            _ => None,
        }
    }

    /// Result of the hit test against the overlay layer + main tree.
    pub(super) fn hover_target(&mut self, x: f32, y: f32) {
        let tip = self.tooltip_node_at(x, y);
        self.update_hover_tip(tip);
        match self.resolve_hit(x, y) {
            HitTarget::Node(id) => {
                self.menu_hover = None;
                self.shell_hover(None, None);
                let pos_changed = self
                    .states
                    .get_mut(&id)
                    .map(|st| {
                        let prev = st.hover_pos;
                        st.hover_pos = Some((x, y));
                        prev != st.hover_pos
                    })
                    .unwrap_or(false);
                if pos_changed {
                    if let Some(node) = self.node_by_id(id) {
                        if matches!(
                            node.el.kind,
                            ElementKind::BarChart { .. }
                                | ElementKind::AreaChart { .. }
                                | ElementKind::DonutChart { .. }
                                | ElementKind::RadioGroup { .. }
                        ) {
                            self.needs_redraw = true;
                        }
                    }
                }
                self.update_hover(Some(id));
            }
            HitTarget::Menu { overlay, item } => {
                if self.menu_hover != Some((overlay, item)) {
                    self.menu_hover = Some((overlay, item));
                    self.needs_redraw = true;
                }
                self.update_hover(None);
                self.shell_hover(None, None);
            }
            HitTarget::PickerItem { node, item } => {
                if self.picker_hover != Some((node, item)) {
                    self.picker_hover = Some((node, item));
                    self.needs_redraw = true;
                }
                self.menu_hover = None;
                self.update_hover(None);
                self.shell_hover(None, None);
            }
            HitTarget::PickerBlocked { .. } => {
                if self.picker_hover.is_some() {
                    self.picker_hover = None;
                    self.needs_redraw = true;
                }
                self.menu_hover = None;
                self.update_hover(None);
                self.shell_hover(None, None);
            }
            HitTarget::WindowButton { button } => {
                self.menu_hover = None;
                self.update_hover(None);
                self.shell_hover(None, Some(button.min(2)));
            }
            HitTarget::SidebarToggle => {
                self.menu_hover = None;
                self.update_hover(None);
                self.shell_hover(None, Some(3));
            }
            HitTarget::SidebarItem { index } => {
                self.menu_hover = None;
                self.update_hover(None);
                self.shell_hover(Some(index), None);
            }
            HitTarget::Sidebar => {
                self.menu_hover = None;
                self.update_hover(None);
                self.shell_hover(None, None);
            }
            _ => {
                self.menu_hover = None;
                self.update_hover(None);
                self.shell_hover(None, None);
            }
        }
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) {
        self.sync_internal();
        self.cursor = (x, y);
        // Scrollbar thumb drag owns the pointer while active (content never receives clicks).
        if let Some(drag) = self.scroll_drag {
            self.apply_scroll_drag(drag, x, y);
            return;
        }
        self.hover_target(x, y);
        if let Some(id) = self.drag_slider {
            self.apply_slider(id, x);
        }
        // Press-drag text selection: anchor stays at the press point, the caret follows the
        // pointer (clamped to the text; keeps working outside the field).
        if let Some(td) = self.text_drag {
            if self.node_index_by_id(td.id).is_some() {
                if let Some(ci) = self.text_char_at(td.id, x, y) {
                    let mut changed = false;
                    if let Some(st) = self.states.get_mut(&td.id) {
                        if let WidgetState::Text(t) = &mut st.widget {
                            if t.cursor != ci {
                                t.cursor = ci;
                                t.selection_anchor = Some(td.anchor);
                                t.blink_time = 0.0;
                                changed = true;
                            }
                        }
                    }
                    if changed {
                        self.needs_redraw = true;
                    }
                }
            } else {
                self.text_drag = None;
            }
        }
        // `.on_drag` gesture: keeps firing even when the pointer leaves the element.
        if let Some(gd) = self.gesture_drag {
            let dx = x - gd.start.0;
            let dy = y - gd.start.1;
            if dx.abs() > 3.0 || dy.abs() > 3.0 {
                if let Some(g) = self.gesture_drag.as_mut() {
                    g.moved = true;
                }
            }
            let cb = self.node_by_id(gd.id).and_then(|n| n.el.props.on_drag.clone());
            if let Some(f) = cb {
                f(DragPhase::Move, dx, dy);
                self.drain_commands();
                self.needs_redraw = true;
            }
        }
    }

    /// Pointer press with the live engine: installs DirectWrite measurement (caret hit
    /// testing / scrollbar text metrics) and forwards to [`Runtime::pointer_down`].
    pub fn pointer_down_with_engine(&mut self, engine: &GlassEngine, x: f32, y: f32) {
        self.use_engine_measure(engine);
        self.pointer_down(x, y);
    }

    /// Pointer move with the live engine (see [`Runtime::pointer_down_with_engine`]).
    pub fn pointer_move_with_engine(&mut self, engine: &GlassEngine, x: f32, y: f32) {
        self.use_engine_measure(engine);
        self.pointer_move(x, y);
    }

    /// Pointer release with the live engine (see [`Runtime::pointer_down_with_engine`]).
    pub fn pointer_up_with_engine(&mut self, engine: &GlassEngine, x: f32, y: f32) {
        self.use_engine_measure(engine);
        self.pointer_up(x, y);
    }

    /// Secondary-button click (`WM_RBUTTONUP`) with live DirectWrite metrics installed.
    pub fn right_click_with_engine(&mut self, engine: &GlassEngine, x: f32, y: f32) {
        self.use_engine_measure(engine);
        self.right_click(x, y);
    }

    /// Secondary-button click at `(x, y)` (host `WM_RBUTTONUP` / tests / `--right-click`).
    ///
    /// Dismisses an outside popover / menu / picker just like a left click; otherwise walks
    /// from the topmost hit node up its ancestor chain within the same tree to find the
    /// nearest enabled node carrying `.on_right_click` / `.on_right_click_cx` and runs it.
    pub fn right_click(&mut self, x: f32, y: f32) {
        self.sync_internal();
        self.cursor = (x, y);
        match self.resolve_hit(x, y) {
            HitTarget::PickerBlocked { dismiss: true } => {
                self.close_picker();
                return;
            }
            HitTarget::Blocked {
                overlay,
                dismiss: true,
            } => {
                self.dismiss_overlay(overlay);
                return;
            }
            HitTarget::Node(id) => {
                let mut cur = self.node_index_by_id(id);
                while let Some(idx) = cur {
                    let node = &self.nodes[idx];
                    let enabled = self
                        .states
                        .get(&node.id)
                        .map(|s| s.eff_enabled)
                        .unwrap_or(node.el.props.enabled);
                    if enabled
                        && (node.el.props.on_right_click.is_some()
                            || node.el.props.on_right_click_cx.is_some())
                    {
                        let on_rc = node.el.props.on_right_click.clone();
                        let on_rc_cx = node.el.props.on_right_click_cx.clone();
                        self.run_callbacks(on_rc, on_rc_cx);
                        self.needs_redraw = true;
                        return;
                    }
                    cur = node.parent;
                }
            }
            _ => {}
        }
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) {
        self.sync_internal();
        self.cursor = (x, y);
        self.gesture_drag = None;
        self.text_drag = None;
        // Toasts are painted above everything else: a toast action button swallows the
        // press (activation happens on pointer-up inside the same button).
        if let Some(id) = self.toast_action_at(x, y) {
            self.toast_pressed = Some(id);
            self.pressed = None;
            self.menu_hover = None;
            self.needs_redraw = true;
            return;
        }
        self.toast_pressed = None;
        let hit = self.resolve_hit(x, y);
        // Overlay scrollbar thumb: starts a thumb drag (takes precedence over content clicks
        // inside the same scroll viewport, but never over a blocking overlay).
        let main_hit = match hit {
            HitTarget::Node(id) => self
                .node_index_by_id(id)
                .map(|i| i < self.main_len)
                .unwrap_or(false),
            HitTarget::None => true,
            _ => false,
        };
        if main_hit {
            if let Some(drag) = self.scrollbar_at(x, y) {
                if let Some(st) = self.states.get_mut(&drag.id) {
                    st.scroll_dragging = true;
                }
                self.scroll_drag = Some(drag);
                self.pressed = None;
                self.menu_hover = None;
                self.needs_redraw = true;
                return;
            }
        }
        let hit = match hit {
            HitTarget::Node(id) => Some(id),
            HitTarget::Menu { overlay, item } => {
                self.menu_pressed = Some((overlay, item));
                self.menu_cursor = Some((overlay, item));
                self.menu_hover = Some((overlay, item));
                self.pressed = None;
                self.needs_redraw = true;
                return;
            }
            HitTarget::PickerItem { node, item } => {
                self.picker_pressed = Some((node, item));
                self.picker_hover = Some((node, item));
                self.pressed = None;
                self.menu_hover = None;
                self.needs_redraw = true;
                return;
            }
            HitTarget::PickerBlocked { dismiss } => {
                self.pressed = None;
                self.menu_hover = None;
                self.picker_pressed = None;
                self.update_hover(None);
                if dismiss {
                    // Click outside the popup (or on the trigger) closes it and is swallowed
                    // so the click never leaks to the tree underneath.
                    self.close_picker();
                    if self.topmost_alert_overlay().is_none() {
                        self.set_focus(None);
                    }
                }
                return;
            }
            HitTarget::AlertButton { overlay, button } => {
                self.alert_pressed = Some((overlay, button));
                self.alert_focus = Some(button);
                self.pressed = None;
                self.menu_hover = None;
                self.needs_redraw = true;
                return;
            }
            HitTarget::Blocked { overlay, dismiss } => {
                self.pressed = None;
                self.menu_hover = None;
                self.update_hover(None);
                if dismiss {
                    self.dismiss_overlay(overlay);
                }
                // Alert / sheet scrims keep focus trapped inside the dialog.
                if self.topmost_alert_overlay().is_none() {
                    self.set_focus(None);
                }
                return;
            }
            // Shell chrome: press is tracked on the shell state; activation happens on
            // release inside the same control (traffic lights / toggle capsule).
            HitTarget::WindowButton { button } => {
                self.shell_press_chrome(Some(button.min(2)));
                self.pressed = None;
                self.menu_hover = None;
                self.needs_redraw = true;
                return;
            }
            HitTarget::SidebarToggle => {
                self.shell_press_chrome(Some(3));
                self.pressed = None;
                self.menu_hover = None;
                self.needs_redraw = true;
                return;
            }
            HitTarget::SidebarItem { index } => {
                self.shell_press_item(Some(index));
                self.pressed = None;
                self.menu_hover = None;
                self.needs_redraw = true;
                return;
            }
            HitTarget::Sidebar => {
                self.shell_hover(None, None);
                self.pressed = None;
                self.menu_hover = None;
                self.needs_redraw = true;
                return;
            }
            HitTarget::None => {
                self.pressed = None;
                self.menu_hover = None;
                self.update_hover(None);
                self.set_focus(None);
                return;
            }
        };
        self.update_hover(hit);
        self.pressed = hit;
        let Some(id) = hit else {
            self.set_focus(None);
            return;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let kind = self.nodes[idx].el.kind.clone();
        let on_press = self.nodes[idx].el.props.on_press.clone();
        let on_press_cx = self.nodes[idx].el.props.on_press_cx.clone();
        let on_drag_cb = self.nodes[idx].el.props.on_drag.clone();
        let focusable = node_focusable(&self.nodes[idx]);
        if focusable {
            self.set_focus(Some(id));
        } else {
            self.set_focus(None);
        }
        self.run_flag_callbacks(on_press, on_press_cx, true);
        // `.on_drag` gesture start.
        if let Some(f) = on_drag_cb {
            self.gesture_drag = Some(GestureDrag {
                id,
                start: (x, y),
                moved: false,
            });
            f(DragPhase::Start, 0.0, 0.0);
            self.drain_commands();
        }
        // Text widgets: caret lands on the clicked character gap; the press becomes the
        // selection anchor for a possible drag (unless the search clear button was hit).
        if is_text_kind(&kind) {
            let mut start_caret = true;
            if let ElementKind::TextInput { search: true, .. } = kind {
                let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
                let clear = SearchFieldFrame::clear_rect(visual);
                if rect_contains(clear, x, y) {
                    start_caret = false;
                }
            }
            if start_caret {
                if let Some(ci) = self.text_char_at(id, x, y) {
                    if let Some(st) = self.states.get_mut(&id) {
                        if let WidgetState::Text(t) = &mut st.widget {
                            t.cursor = ci;
                            t.selection_anchor = None;
                            t.blink_time = 0.0;
                            t.clear_ime();
                        }
                    }
                    self.text_drag = Some(TextDrag { id, anchor: ci });
                    self.clamp_input_hscroll(id);
                    self.needs_redraw = true;
                }
            }
        }
        match kind {
            ElementKind::Button(_) | ElementKind::IconButton(_) => {
                if let Some(st) = self.states.get_mut(&id) {
                    match &mut st.widget {
                        WidgetState::Button(p) | WidgetState::IconButton(p) => p.press(),
                        _ => {}
                    }
                }
            }
            ElementKind::Toggle { .. } => {
                if let Some(st) = self.states.get_mut(&id) {
                    if let WidgetState::Toggle(t) = &mut st.widget {
                        t.press();
                    }
                }
            }
            ElementKind::Picker { .. } => {
                // Pressing the trigger opens the runtime-owned option popup.
                self.open_picker(id);
            }
            ElementKind::Stepper { .. } => {
                let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
                let side = layout::stepper_side_at(visual, x);
                if let Some(st) = self.states.get_mut(&id) {
                    st.stepper_press = side;
                    if let WidgetState::Stepper(p) = &mut st.widget {
                        p.press();
                    }
                }
            }
            ElementKind::Slider { .. } => {
                self.drag_slider = Some(id);
                if let Some(st) = self.states.get_mut(&id) {
                    if let WidgetState::Slider(s) = &mut st.widget {
                        s.begin_drag();
                    }
                }
                self.apply_slider(id, x);
            }
            ElementKind::TextInput { search: true, .. } => {
                // Trailing clear button hit test (uses the shared pure geometry helper).
                let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
                let clear = SearchFieldFrame::clear_rect(visual);
                if rect_contains(clear, x, y) {
                    let cleared = {
                        let Some(st) = self.states.get_mut(&id) else {
                            return;
                        };
                        if let WidgetState::Text(t) = &mut st.widget {
                            let frame = GlassSearchField::frame_for(visual, t);
                            frame.handle_clear_click(t, x, y)
                        } else {
                            false
                        }
                    };
                    if cleared {
                        self.commit_text(id);
                    }
                }
            }
            _ => {}
        }
        self.needs_redraw = true;
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) {
        self.sync_internal();
        self.cursor = (x, y);
        // Scrollbar thumb drag: release ends it (no click, no content activation).
        if let Some(drag) = self.scroll_drag.take() {
            if let Some(st) = self.states.get_mut(&drag.id) {
                st.scroll_dragging = false;
            }
            self.needs_redraw = true;
            return;
        }
        // Press-drag text selection: releasing keeps the selection.
        self.text_drag = None;
        // Toast action button: release inside the same button invokes it and closes the toast.
        if let Some(id) = self.toast_pressed.take() {
            if self.toast_action_at(x, y) == Some(id) {
                if let Some((_, cb)) = self.dismiss_toast(id) {
                    cb();
                }
                self.drain_commands();
            }
            self.needs_redraw = true;
            return;
        }
        // Window shell chrome / navigation rows: press + release on the same control
        // activates it (red/yellow/green bead → window action, toggle capsule → collapse /
        // expand, nav row → `on_select`).
        let pressed_chrome = self.shell_take_pressed_chrome();
        let pressed_item = self.shell_take_pressed_item();
        if pressed_chrome.is_some() || pressed_item.is_some() {
            match self.resolve_hit(x, y) {
                HitTarget::WindowButton { button }
                    if pressed_chrome == Some(button.min(2)) =>
                {
                    self.shell_activate_button(button.min(2));
                }
                HitTarget::SidebarToggle if pressed_chrome == Some(3) => {
                    self.toggle_sidebar();
                }
                HitTarget::SidebarItem { index } if pressed_item == Some(index) => {
                    self.activate_sidebar_item(index);
                }
                _ => {}
            }
            self.needs_redraw = true;
            return;
        }
        // Menu rows: pressing and releasing on the same row activates it.
        if let Some((oi, item)) = self.menu_pressed.take() {
            if let HitTarget::Menu { overlay, item: it } = self.resolve_hit(x, y) {
                if overlay == oi && it == item {
                    self.activate_menu_item(oi, item);
                }
            }
            self.needs_redraw = true;
            return;
        }
        // Picker popup rows: pressing and releasing on the same row selects it and closes
        // the popup (the binding write schedules the rebuild).
        if let Some((pid, pitem)) = self.picker_pressed.take() {
            if let HitTarget::PickerItem { node, item } = self.resolve_hit(x, y) {
                if node == pid && item == pitem {
                    self.select_picker_item(node, item);
                }
            }
            self.needs_redraw = true;
            return;
        }
        // Alert buttons: pressing and releasing on the same button activates it.
        if let Some((oi, button)) = self.alert_pressed.take() {
            if let HitTarget::AlertButton {
                overlay,
                button: bi,
            } = self.resolve_hit(x, y)
            {
                if overlay == oi && bi == button {
                    self.activate_alert_button(oi, button);
                }
            }
            self.needs_redraw = true;
            return;
        }
        let hit_now = match self.resolve_hit(x, y) {
            HitTarget::Node(id) => Some(id),
            _ => None,
        };
        let pressed = self.pressed.take();
        let mut pressed_was_clicked = false;
        // `.on_drag` gesture end; a dragged press never turns into a click.
        let mut dragged = false;
        if let Some(gd) = self.gesture_drag.take() {
            let dx = x - gd.start.0;
            let dy = y - gd.start.1;
            dragged = gd.moved;
            let cb = self.node_by_id(gd.id).and_then(|n| n.el.props.on_drag.clone());
            if let Some(f) = cb {
                f(DragPhase::End, dx, dy);
                self.drain_commands();
            }
        }
        if let Some(id) = pressed {
            if let Some(idx) = self.node_index_by_id(id) {
                let on_press = self.nodes[idx].el.props.on_press.clone();
                let on_press_cx = self.nodes[idx].el.props.on_press_cx.clone();
                self.run_flag_callbacks(on_press, on_press_cx, false);
            }
            if let Some(st) = self.states.get_mut(&id) {
                match &mut st.widget {
                    WidgetState::Button(p) | WidgetState::IconButton(p) => p.release(),
                    WidgetState::Toggle(t) => t.release(),
                    WidgetState::Stepper(p) => p.release(),
                    _ => {}
                }
            }
            if hit_now == Some(id) && !dragged {
                self.click_node(id, x, y);
                pressed_was_clicked = true;
            }
            // A stepper press that did not end on the capsule (released outside) is dropped
            // without changing the value.
            if let Some(st) = self.states.get_mut(&id) {
                st.stepper_press = None;
            }
        }
        // Multi-click detection (single click → double = select word → triple = select
        // logical line / all). Works for `--click` repeats and for real pointer clicks;
        // the host's `WM_LBUTTONDBLCLK` / `--dblclick` promotes via `double_click` instead.
        let clicked = if hit_now.is_some() && pressed_was_clicked {
            hit_now
        } else {
            None
        };
        if let Some(id) = clicked {
            match self.register_click(x, y, Some(id)) {
                2 => self.perform_double_click(x, y),
                3 => self.perform_triple_click(x, y),
                _ => {}
            }
        }
        if let Some(id) = self.drag_slider.take() {
            if let Some(st) = self.states.get_mut(&id) {
                if let WidgetState::Slider(s) = &mut st.widget {
                    s.end_drag();
                }
            }
            let commit_cb = self
                .node_by_id(id)
                .and_then(|n| n.el.props.on_commit.clone());
            if let Some(cb) = commit_cb {
                self.run_callbacks(Some(cb), None);
            }
        }
        self.needs_redraw = true;
    }

    /// Synthetic click (move + down + up) for tests and host `--click` presets.
    pub fn click(&mut self, x: f32, y: f32) {
        self.pointer_move(x, y);
        self.pointer_down(x, y);
        self.pointer_up(x, y);
    }

    /// Double-click at `(x, y)` (host `WM_LBUTTONDBLCLK` / tests):
    ///
    /// - Text widgets (`text_field`, `secure_field`, `search_field`, `text_editor`): focuses
    ///   the widget and selects the word at the clicked character (via
    ///   [`glass_ui::word_range_at`]: CJK one char per word, Latin / digit runs with inner
    ///   apostrophes / hyphens). Typing or Backspace then replaces the whole word.
    /// - Any node with `.on_double_click(f)`: runs `f` (on text widgets too, after selection).
    /// - Other widget kinds without a callback are ignored (the preceding single click
    ///   already focused / activated them).
    pub fn double_click(&mut self, x: f32, y: f32) {
        self.sync_internal();
        self.cursor = (x, y);
        let id = match self.resolve_hit(x, y) {
            HitTarget::Node(id) => Some(id),
            _ => None,
        };
        // Promote the preceding single click (or start a fresh double-click) so the next
        // click at the same spot within `MULTI_CLICK_INTERVAL` becomes a triple click.
        let count = self.last_click.filter(|c| {
            c.id == id
                && (x - c.pos.0).abs() <= MULTI_CLICK_SLOP
                && (y - c.pos.1).abs() <= MULTI_CLICK_SLOP
                && c.time.elapsed().as_secs_f32() <= MULTI_CLICK_INTERVAL
        });
        let count = match count {
            Some(c) if c.count < 3 => c.count + 1,
            _ => 2,
        };
        self.last_click = Some(ClickRecord {
            time: Instant::now(),
            pos: (x, y),
            id,
            count,
        });
        self.perform_double_click(x, y);
    }

    /// Registers a completed click at `(x, y)` on `id` and returns the run length
    /// (1 = single, 2 = double, 3 = triple; a 4th click starts over at 1).
    pub(super) fn register_click(&mut self, x: f32, y: f32, id: Option<u32>) -> u8 {
        let now = Instant::now();
        let mut count = 1u8;
        if let Some(c) = self.last_click {
            if c.id == id
                && (x - c.pos.0).abs() <= MULTI_CLICK_SLOP
                && (y - c.pos.1).abs() <= MULTI_CLICK_SLOP
                && now.duration_since(c.time).as_secs_f32() <= MULTI_CLICK_INTERVAL
            {
                count = if c.count >= 3 { 1 } else { c.count + 1 };
            }
        }
        self.last_click = Some(ClickRecord {
            time: now,
            pos: (x, y),
            id,
            count,
        });
        count
    }

    /// Word selection + `.on_double_click` (shared by `double_click` and the 2nd click of a
    /// `--click` run).
    pub(super) fn perform_double_click(&mut self, x: f32, y: f32) {
        let HitTarget::Node(id) = self.resolve_hit(x, y) else {
            return;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let kind = self.nodes[idx].el.kind.clone();
        let on_dbl = self.nodes[idx].el.props.on_double_click.clone();
        if is_text_kind(&kind) {
            self.set_focus(Some(id));
            if let Some(char_idx) = self.text_char_at(id, x, y) {
                if let Some(st) = self.states.get_mut(&id) {
                    if let WidgetState::Text(t) = &mut st.widget {
                        t.select_word_at(char_idx);
                    }
                }
            }
            self.needs_redraw = true;
        }
        if let Some(f) = on_dbl {
            f();
            self.drain_commands();
            self.needs_redraw = true;
        }
    }

    /// Triple click: a multi-line `text_editor` selects the logical line under the pointer
    /// (text up to but excluding the newline); a single-line field selects all of its text.
    pub(super) fn perform_triple_click(&mut self, x: f32, y: f32) {
        let HitTarget::Node(id) = self.resolve_hit(x, y) else {
            return;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let kind = self.nodes[idx].el.kind.clone();
        if !is_text_kind(&kind) {
            return;
        }
        let Some(char_idx) = self.text_char_at(id, x, y) else {
            return;
        };
        self.set_focus(Some(id));
        if let Some(st) = self.states.get_mut(&id) {
            if let WidgetState::Text(t) = &mut st.widget {
                if matches!(kind, ElementKind::TextArea { .. }) {
                    let (a, b) = crate::editor::logical_line_range(&t.value, char_idx);
                    t.selection_anchor = if b > a { Some(a) } else { None };
                    t.cursor = b;
                } else {
                    let n = t.char_len();
                    t.selection_anchor = if n > 0 { Some(0) } else { None };
                    t.cursor = n;
                }
                t.blink_time = 0.0;
            }
        }
        self.needs_redraw = true;
    }

    pub(super) fn click_node(&mut self, id: u32, x: f32, y: f32) {
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let kind = self.nodes[idx].el.kind.clone();
        let horizontal = self.nodes[idx].el.props.horizontal;
        let on_click = self.nodes[idx].el.props.on_click.clone();
        let on_click_cx = self.nodes[idx].el.props.on_click_cx.clone();
        let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
        match kind {
            ElementKind::Toggle { binding } => {
                binding.set(!binding.get());
            }
            ElementKind::Slider { .. } => {}
            ElementKind::Segmented { binding, labels } => {
                if let Some(i) = segmented_cell_at(visual, labels.len(), x) {
                    binding.set(i);
                }
            }
            ElementKind::Checkbox { binding, .. } => {
                binding.set(!binding.get());
            }
            ElementKind::DisclosureHeader { binding, .. } => {
                binding.set(!binding.get());
            }
            ElementKind::RadioGroup { binding, options } => {
                if let Some(i) =
                    layout::radio_option_at(visual, options.len(), horizontal, x, y)
                {
                    if binding.get() != i {
                        binding.set(i);
                    }
                }
            }
            ElementKind::Stepper {
                binding,
                min,
                max,
                step,
                ..
            } => {
                let side = self
                    .states
                    .get(&id)
                    .and_then(|s| s.stepper_press)
                    .or_else(|| layout::stepper_side_at(visual, x));
                let (lo, hi) = (min.min(max), min.max(max));
                if let Some(side) = side {
                    if lo.is_finite() && hi.is_finite() && lo <= hi {
                        let step = if step.is_finite() && step > 0.0 { step } else { 0.0 };
                        let raw = binding.get();
                        let cur = if raw.is_finite() {
                            raw.clamp(lo, hi)
                        } else {
                            lo
                        };
                        let delta = if side == 0 { -step } else { step };
                        let next = (cur + delta).clamp(lo, hi);
                        if (next - raw).abs() > 1e-6 || !raw.is_finite() {
                            binding.set(next);
                        }
                    }
                }
                if let Some(st) = self.states.get_mut(&id) {
                    st.stepper_press = None;
                }
            }
            _ => {}
        }
        self.run_callbacks(on_click, on_click_cx);
    }

    pub(super) fn apply_slider(&mut self, id: u32, x: f32) {
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let ElementKind::Slider {
            binding, min, max, ..
        } = self.nodes[idx].el.kind.clone()
        else {
            return;
        };
        let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
        let t = if visual.w > 0.0 {
            ((x - visual.x) / visual.w).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let value = min + t * (max - min);
        binding.set(value);
        if let Some(st) = self.states.get_mut(&id) {
            if let WidgetState::Slider(s) = &mut st.widget {
                s.drag_to(t);
            }
        }
    }

    /// Ancestor chain (leaf → root) of `id` inside its arena segment (overlay roots stop at
    /// themselves, so hovering overlay content never marks the anchor hovered).
    pub(super) fn hover_chain_of(&self, id: u32) -> Vec<u32> {
        let mut chain = Vec::new();
        let mut cur = self.node_index_by_id(id);
        while let Some(idx) = cur {
            let node = &self.nodes[idx];
            chain.push(node.id);
            cur = node.parent;
        }
        chain
    }

    /// Hover with bubbling: the topmost hit node receives `hovered = true` and its own
    /// `on_hover(true)`, and so does every ancestor along its chain (`on_hover` fires only
    /// when a node enters / leaves the chain, so moving between children of a row keeps the
    /// row hovered). Leaving the subtree fires `on_hover(false)` leaf → root.
    pub(super) fn update_hover(&mut self, new: Option<u32>) {
        if self.hovered == new {
            return;
        }
        self.hovered = new;
        let new_chain = new.map(|id| self.hover_chain_of(id)).unwrap_or_default();
        let old_chain = std::mem::take(&mut self.hover_chain);
        // Leave: nodes of the old chain that are not part of the new chain (leaf → root).
        for &id in &old_chain {
            if !new_chain.contains(&id) {
                if let Some(st) = self.states.get_mut(&id) {
                    st.hovered = false;
                    st.hover_pos = None;
                }
                let plain = self.node_by_id(id).and_then(|n| n.el.props.on_hover.clone());
                let with_cx = self
                    .node_by_id(id)
                    .and_then(|n| n.el.props.on_hover_cx.clone());
                self.run_flag_callbacks(plain, with_cx, false);
            }
        }
        // Enter: nodes of the new chain that were not hovered before (root → leaf).
        for &id in new_chain.iter().rev() {
            if !old_chain.contains(&id) {
                if let Some(st) = self.states.get_mut(&id) {
                    st.hovered = true;
                }
                let plain = self.node_by_id(id).and_then(|n| n.el.props.on_hover.clone());
                let with_cx = self
                    .node_by_id(id)
                    .and_then(|n| n.el.props.on_hover_cx.clone());
                self.run_flag_callbacks(plain, with_cx, true);
            }
        }
        self.hover_chain = new_chain;
        self.needs_redraw = true;
    }

    /// Node id whose overlay scrollbar thumb is currently being dragged, if any.
    pub fn drag_state(&self) -> Option<DragState> {
        self.scroll_drag.map(|d| DragState {
            id: d.id,
            axis: d.axis,
        })
    }

    /// Whether a `.on_drag` gesture is currently in progress (for tests).
    pub fn gesture_dragging(&self) -> bool {
        self.gesture_drag.is_some()
    }
}
