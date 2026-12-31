//! `Runtime` window-shell methods (split out of `runtime/mod.rs`): docked sidebar state,
//! chrome hit-testing, selection-pill / collapse springs, window action log.
//!
//! A `window_shell(sidebar, detail)` node owns:
//! - the animated sidebar width spring (`split`: expanded width ↔ 0 when collapsed),
//! - the spring-animated selection pill of the active navigation row,
//! - the sidebar scroll offset spring,
//! - hover / press state of the traffic lights, toggle capsule and navigation rows.
//!
//! Window actions (close / minimize / zoom) are **not** executed here: clicking the red /
//! yellow / green bead pushes a [`WindowAction`] onto an ordered log. The host drains it
//! with [`Runtime::take_window_actions`] and calls `PostMessage(WM_CLOSE)` / `ShowWindow`.
//! In `--shot` mode the host never drains, so screenshots can click the beads without
//! closing the window; tests assert on the log directly.

use super::*;
use glass_core::{PressFeedback, SpringParams, SpringValue};

use crate::shell::SidebarSpec;

/// Window-level action requested by clicking a traffic-light bead (the host executes it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowAction {
    /// Red bead: close the window (`PostMessage(WM_CLOSE)`).
    Close,
    /// Yellow bead: minimize (`ShowWindow(SW_MINIMIZE)`).
    Minimize,
    /// Green bead: zoom toggle (`SW_MAXIMIZE` when restored, `SW_RESTORE` when zoomed).
    Maximize,
}

/// Runtime state of a `window_shell` node, stored on [`NodeState::shell`].
pub(crate) struct ShellState {
    /// Animated sidebar width in dp (`0.0` collapsed … `expanded_w` expanded).
    pub split: SpringValue,
    /// Whether the sidebar is collapsed (target state; the width spring catches up).
    pub collapsed: bool,
    /// Sidebar navigation scroll offset (dp).
    pub scroll: SpringValue,
    /// Last `SidebarSpec::collapsed` value seen, for declarative edge detection.
    pub spec_collapsed: bool,
    /// Declared expanded width (dp) of the current spec.
    pub expanded_w: f32,
    /// Hovered navigation row.
    pub hovered_item: Option<usize>,
    /// Pressed navigation row (click fires when released on the same row).
    pub pressed_item: Option<usize>,
    /// Hovered chrome control: `0..=2` traffic lights (group hover), `3` toggle capsule.
    pub hovered_chrome: Option<usize>,
    /// Pressed chrome control (same encoding as `hovered_chrome`).
    pub pressed_chrome: Option<usize>,
    /// Toggle capsule press-scale feedback.
    pub toggle_press: PressFeedback,
    /// Selection pill top / bottom (unscrolled sidebar coordinates), spring-animated.
    pub pill_top: SpringValue,
    pub pill_bot: SpringValue,
    /// `false` until the first layout placed the pill (then it snaps instead of sliding in).
    pub pill_init: bool,
}

impl ShellState {
    pub(crate) fn new(spec: &SidebarSpec) -> Self {
        let w = spec.width.max(0.0);
        let split = if spec.collapsed { 0.0 } else { w };
        Self {
            split: SpringValue::new(split),
            collapsed: spec.collapsed,
            scroll: SpringValue::new(0.0),
            spec_collapsed: spec.collapsed,
            expanded_w: w,
            hovered_item: None,
            pressed_item: None,
            hovered_chrome: None,
            pressed_chrome: None,
            toggle_press: PressFeedback::new(),
            pill_top: SpringValue::new(0.0),
            pill_bot: SpringValue::new(0.0),
            pill_init: false,
        }
    }
}

/// Snapshot of a `window_shell` for the page-layer sidebar draw.
pub(crate) struct ShellPaint {
    /// Animated shell rect (window area).
    pub shell_rect: Rect,
    pub spec: SidebarSpec,
    /// Current animated sidebar width (dp).
    pub split: f32,
    pub scroll: f32,
    pub hovered_item: Option<usize>,
    /// Selection pill `(top, bottom)` in unscrolled sidebar coordinates.
    pub pill: (f32, f32),
    pub pill_ready: bool,
}

impl Runtime {
    /// Arena index of the `window_shell` node, if the tree has one.
    pub(super) fn shell_index(&self) -> Option<usize> {
        self.nodes
            .iter()
            .position(|n| matches!(n.el.kind, ElementKind::WindowShell(_)))
    }

    fn shell_spec_at(&self, idx: usize) -> Option<SidebarSpec> {
        match &self.nodes.get(idx)?.el.kind {
            ElementKind::WindowShell(spec) => Some(spec.clone()),
            _ => None,
        }
    }

    /// Reconciles the runtime shell state with the freshly built `SidebarSpec` (declared
    /// `width` / `collapsed` changes retarget the width spring; app-driven toggles are kept).
    pub(super) fn sync_shell_spec(&mut self) {
        let Some(si) = self.shell_index() else {
            return;
        };
        let id = self.nodes[si].id;
        let Some(spec) = self.shell_spec_at(si) else {
            return;
        };
        if let Some(ss) = self.states.get_mut(&id).and_then(|s| s.shell.as_mut()) {
            let width = spec.width.max(0.0);
            ss.expanded_w = width;
            if spec.collapsed != ss.spec_collapsed {
                ss.spec_collapsed = spec.collapsed;
                ss.collapsed = spec.collapsed;
            }
            ss.split.target = if ss.collapsed { 0.0 } else { width };
            if ss.split.value > width {
                ss.split.value = width;
            }
            self.shared.sidebar_collapsed.set(ss.collapsed);
        }
    }

    /// Recomputes geometry-derived shell targets after a layout pass: selection pill top /
    /// bottom from `sidebar_layout(panel, options)` and the scroll clamp.
    pub(super) fn sync_shell_targets(&mut self) {
        let Some(si) = self.shell_index() else {
            return;
        };
        let id = self.nodes[si].id;
        let Some(rect) = self.layout.rects.get(si).copied() else {
            return;
        };
        let Some(spec) = self.shell_spec_at(si) else {
            return;
        };
        let panel = Rect::new(rect.x, rect.y, spec.width.max(0.0), rect.h.max(0.0));
        let layout = crate::shell::shell_sidebar_layout(&spec, panel);
        let (top, bot) = match layout.item_rects.get(spec.active) {
            Some(r) => (r.y, r.bottom()),
            None => (0.0, 0.0),
        };
        let max_scroll = layout.max_scroll.max(0.0);
        if let Some(ss) = self.states.get_mut(&id).and_then(|s| s.shell.as_mut()) {
            if !ss.pill_init {
                ss.pill_top.snap(top);
                ss.pill_bot.snap(bot);
                ss.pill_init = true;
            } else {
                ss.pill_top.target = top;
                ss.pill_bot.target = bot;
            }
            ss.scroll.target = ss.scroll.target.clamp(0.0, max_scroll);
            if ss.scroll.value > max_scroll {
                ss.scroll.value = max_scroll;
            }
        }
    }

    /// Steps the shell springs (collapse width, sidebar scroll, selection pill, toggle
    /// press feedback). Returns `(layout_moved, redraw_needed)`.
    pub(super) fn step_shell(&mut self, dt: f32) -> (bool, bool) {
        let Some(si) = self.shell_index() else {
            return (false, false);
        };
        let id = self.nodes[si].id;
        let (mut layout_moved, mut redraw) = (false, false);
        if let Some(ss) = self.states.get_mut(&id).and_then(|s| s.shell.as_mut()) {
            let before = ss.split.value;
            let w = ss.expanded_w.max(0.0);
            // Settled (target reached within epsilon) → snap exactly to the target so a
            // collapsed sidebar is exactly 0 dp wide and the detail fills the window.
            if ss.split.is_settled(0.005) {
                ss.split.value = ss.split.target.clamp(0.0, w);
                ss.split.velocity = 0.0;
            } else {
                ss.split.step(dt, SpringParams::smooth(0.24));
                ss.split.value = ss.split.value.clamp(0.0, w);
            }
            if (ss.split.value - before).abs() > 1e-4 {
                layout_moved = true;
            }
            let scroll_before = ss.scroll.value;
            if ss.scroll.is_settled(0.005) {
                ss.scroll.value = ss.scroll.target;
                ss.scroll.velocity = 0.0;
            } else {
                ss.scroll.step(dt, SpringParams::smooth(0.22));
            }
            if (ss.scroll.value - scroll_before).abs() > 1e-4 {
                redraw = true;
            }
            let (pt, pb) = (ss.pill_top.value, ss.pill_bot.value);
            for pill in [&mut ss.pill_top, &mut ss.pill_bot] {
                if pill.is_settled(0.01) {
                    pill.value = pill.target;
                    pill.velocity = 0.0;
                } else {
                    pill.step(dt, SpringSpec::snappy(0.26).params);
                }
            }
            if (ss.pill_top.value - pt).abs() > 1e-3 || (ss.pill_bot.value - pb).abs() > 1e-3 {
                redraw = true;
            }
            if ss.toggle_press.step(dt) {
                redraw = true;
            }
        }
        if layout_moved || redraw {
            self.needs_redraw = true;
        }
        (layout_moved, redraw)
    }

    /// Snaps every shell spring to its target (deterministic screenshots / tests).
    pub(super) fn settle_shell(&mut self) {
        let Some(si) = self.shell_index() else {
            return;
        };
        let id = self.nodes[si].id;
        if let Some(ss) = self.states.get_mut(&id).and_then(|s| s.shell.as_mut()) {
            ss.split.snap(ss.split.target);
            ss.scroll.snap(ss.scroll.target);
            if ss.pill_init {
                ss.pill_top.snap(ss.pill_top.target);
                ss.pill_bot.snap(ss.pill_bot.target);
            }
            ss.toggle_press.snap_rest();
        }
    }

    // ------------------------------------------------------------- public queries

    /// Whether the shell sidebar is collapsed (target state; `false` without a shell).
    pub fn sidebar_collapsed(&self) -> bool {
        self.shell_index()
            .and_then(|si| {
                let id = self.nodes.get(si)?.id;
                self.states.get(&id)?.shell.as_ref().map(|s| s.collapsed)
            })
            .unwrap_or(false)
    }

    /// Current animated sidebar width in dp (`0.0` collapsed; `0.0` without a shell).
    pub fn sidebar_width(&self) -> f32 {
        let Some(si) = self.shell_index() else {
            return 0.0;
        };
        let Some(node) = self.nodes.get(si) else {
            return 0.0;
        };
        let Some(spec) = self.shell_spec_at(si) else {
            return 0.0;
        };
        self.states
            .get(&node.id)
            .and_then(|s| s.shell.as_ref())
            .map(|s| s.split.value.clamp(0.0, spec.width.max(0.0)))
            .unwrap_or(0.0)
    }

    /// Current docked sidebar rect (left edge, full shell height, animated width); `None`
    /// when the tree has no `window_shell`.
    pub fn sidebar_rect(&self) -> Option<Rect> {
        let si = self.shell_index()?;
        let node = self.nodes.get(si)?;
        let st = self.states.get(&node.id)?;
        let spec = self.shell_spec_at(si)?;
        let split = st
            .shell
            .as_ref()
            .map(|s| s.split.value.clamp(0.0, spec.width.max(0.0)))
            .unwrap_or(0.0);
        Some(Rect::new(st.rect.x, st.rect.y, split.min(st.rect.w.max(0.0)), st.rect.h))
    }

    /// Current detail rect (right of the docked sidebar); `None` without a shell.
    pub fn detail_rect(&self) -> Option<Rect> {
        let si = self.shell_index()?;
        let child_idx = *self.nodes.get(si)?.children.first()?;
        let child_id = self.nodes.get(child_idx)?.id;
        let st = self.states.get(&child_id)?;
        Some(st.rect)
    }

    /// Current animated selection pill `(top, bottom)` in unscrolled sidebar coordinates
    /// (`None` without a shell or before the first layout).
    pub fn sidebar_pill(&self) -> Option<(f32, f32)> {
        let si = self.shell_index()?;
        let id = self.nodes.get(si)?.id;
        let ss = self.states.get(&id)?.shell.as_ref()?;
        if !ss.pill_init {
            return None;
        }
        Some((ss.pill_top.value, ss.pill_bot.value))
    }

    /// Docked-sidebar scroll state `(offset, max)`; `None` without a shell.
    pub fn sidebar_scroll_offset(&self) -> Option<(f32, f32)> {
        let si = self.shell_index()?;
        let id = self.nodes.get(si)?.id;
        let spec = self.shell_spec_at(si)?;
        let st = self.states.get(&id)?;
        let ss = st.shell.as_ref()?;
        let panel = Rect::new(st.rect.x, st.rect.y, spec.width.max(0.0), st.rect.h.max(0.0));
        let max = crate::shell::shell_sidebar_layout(&spec, panel).max_scroll.max(0.0);
        Some((ss.scroll.value, max))
    }

    /// Ordered log of window actions requested so far (traffic-light clicks).
    pub fn window_actions(&self) -> &[WindowAction] {
        &self.window_action_log
    }

    /// Drains the pending window-action log (the host executes them; `--shot` never drains).
    pub fn take_window_actions(&mut self) -> Vec<WindowAction> {
        std::mem::take(&mut self.window_action_log)
    }

    // ------------------------------------------------------------- state changes

    /// Collapses / expands the docked sidebar with the width spring.
    pub fn set_sidebar_collapsed(&mut self, collapsed: bool) {
        let Some(si) = self.shell_index() else {
            return;
        };
        let id = self.nodes[si].id;
        let mut changed = false;
        let mut now_collapsed = false;
        if let Some(ss) = self.states.get_mut(&id).and_then(|s| s.shell.as_mut()) {
            if ss.collapsed != collapsed {
                ss.collapsed = collapsed;
                ss.split.target = if collapsed { 0.0 } else { ss.expanded_w.max(0.0) };
                ss.hovered_item = None;
                ss.pressed_item = None;
                changed = true;
            }
            now_collapsed = ss.collapsed;
        }
        self.shared.sidebar_collapsed.set(now_collapsed);
        if changed {
            self.layout_dirty = true;
            self.needs_redraw = true;
            // Re-run `App::body` so the detail can react to the new sidebar state.
            self.dirty.set(true);
            (self.waker)();
        }
    }

    /// Toggles the docked sidebar (toggle capsule / `Ctrl+B` / `Cx::toggle_sidebar`).
    pub fn toggle_sidebar(&mut self) {
        let collapsed = !self.sidebar_collapsed();
        self.set_sidebar_collapsed(collapsed);
    }

    // ------------------------------------------------------------- hit / hover / press

    /// Shell-owned hit targets (chrome controls, navigation rows, docked sidebar surface).
    /// Checked after the overlay layer and before the main tree so chrome clicks never fall
    /// through to the caption drag region.
    pub(super) fn hit_shell(&self, x: f32, y: f32) -> Option<HitTarget> {
        let si = self.shell_index()?;
        let node = &self.nodes[si];
        if !node.el.props.hit_test {
            return None;
        }
        let st = self.states.get(&node.id)?;
        if !st.eff_enabled || st.eff_target_opacity < 0.02 {
            return None;
        }
        let ElementKind::WindowShell(spec) = &node.el.kind else {
            return None;
        };
        let ss = st.shell.as_ref()?;
        let rect = st.visual;
        if !rect_contains(rect, x, y) {
            return None;
        }
        let split = ss.split.value.clamp(0.0, spec.width.max(0.0));
        let frac = if spec.width > 0.5 {
            (split / spec.width).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if rect_contains(crate::shell::sidebar_toggle_rect(rect, spec.width, frac), x, y) {
            return Some(HitTarget::SidebarToggle);
        }
        if let Some(button) = crate::shell::traffic_light_at(rect, spec.width, frac, x, y) {
            return Some(HitTarget::WindowButton { button });
        }
        if split > 0.5 {
            let sb = crate::shell::shell_sidebar_rect(rect, split);
            if rect_contains(sb, x, y) {
                let layout = crate::shell::shell_sidebar_layout(spec, sb);
                let scroll = ss.scroll.value;
                let view = layout.content_viewport;
                for (i, r) in layout.item_rects.iter().enumerate() {
                    let shown = Rect::new(r.x, r.y - scroll, r.w, r.h);
                    if rect_contains(shown, x, y)
                        && shown.y >= view.y - 0.01
                        && shown.bottom() <= view.bottom() + 0.01
                    {
                        return Some(HitTarget::SidebarItem { index: i });
                    }
                }
                return Some(HitTarget::Sidebar);
            }
        }
        None
    }

    /// Updates shell hover state (`item` = hovered navigation row, `chrome` = 0..2 traffic
    /// lights / 3 toggle capsule).
    pub(super) fn shell_hover(&mut self, item: Option<usize>, chrome: Option<usize>) {
        let Some(si) = self.shell_index() else {
            return;
        };
        let id = self.nodes[si].id;
        if let Some(ss) = self.states.get_mut(&id).and_then(|s| s.shell.as_mut()) {
            if ss.hovered_item != item || ss.hovered_chrome != chrome {
                ss.hovered_item = item;
                ss.hovered_chrome = chrome;
                self.needs_redraw = true;
            }
        }
    }

    /// Presses a chrome control (`0..=2` traffic lights, `3` toggle capsule).
    pub(super) fn shell_press_chrome(&mut self, chrome: Option<usize>) {
        let Some(si) = self.shell_index() else {
            return;
        };
        let id = self.nodes[si].id;
        if let Some(ss) = self.states.get_mut(&id).and_then(|s| s.shell.as_mut()) {
            ss.pressed_chrome = chrome;
            ss.pressed_item = None;
            if let Some(c) = chrome {
                ss.hovered_chrome = Some(c);
            }
            if chrome == Some(3) {
                ss.toggle_press.press();
            }
            self.needs_redraw = true;
        }
    }

    /// Presses a navigation row.
    pub(super) fn shell_press_item(&mut self, item: Option<usize>) {
        let Some(si) = self.shell_index() else {
            return;
        };
        let id = self.nodes[si].id;
        if let Some(ss) = self.states.get_mut(&id).and_then(|s| s.shell.as_mut()) {
            ss.pressed_item = item;
            ss.pressed_chrome = None;
            if let Some(i) = item {
                ss.hovered_item = Some(i);
            }
            self.needs_redraw = true;
        }
    }

    /// Takes the pressed chrome control (and releases the toggle press visual).
    pub(super) fn shell_take_pressed_chrome(&mut self) -> Option<usize> {
        let si = self.shell_index()?;
        let id = self.nodes[si].id;
        let ss = self.states.get_mut(&id)?.shell.as_mut()?;
        let pressed = ss.pressed_chrome.take();
        if pressed == Some(3) {
            ss.toggle_press.release();
        }
        pressed
    }

    /// Takes the pressed navigation row.
    pub(super) fn shell_take_pressed_item(&mut self) -> Option<usize> {
        let si = self.shell_index()?;
        let id = self.nodes[si].id;
        let ss = self.states.get_mut(&id)?.shell.as_mut()?;
        ss.pressed_item.take()
    }

    /// Records the window action of a released traffic-light bead (`0` close, `1` minimize,
    /// `2` zoom toggle).
    pub(super) fn shell_activate_button(&mut self, button: usize) {
        let action = match button {
            0 => WindowAction::Close,
            1 => WindowAction::Minimize,
            _ => WindowAction::Maximize,
        };
        self.window_action_log.push(action);
        self.needs_redraw = true;
    }

    /// Runs the `on_select` callback of the released navigation row, then applies queued
    /// commands (`ActionCx` toast / set_dark / focus / toggle_sidebar).
    pub(super) fn activate_sidebar_item(&mut self, index: usize) {
        let Some(si) = self.shell_index() else {
            return;
        };
        let Some(spec) = self.shell_spec_at(si) else {
            return;
        };
        let Some(cb) = spec.items.get(index).and_then(|it| it.on_select.clone()) else {
            return;
        };
        cb();
        self.drain_commands();
    }

    /// Wheel over the docked sidebar scrolls the navigation list. Returns `true` when the
    /// wheel was swallowed by the sidebar.
    pub(super) fn shell_wheel(&mut self, x: f32, y: f32, dy: f32) -> bool {
        let Some(si) = self.shell_index() else {
            return false;
        };
        let id = self.nodes[si].id;
        let Some(spec) = self.shell_spec_at(si) else {
            return false;
        };
        let Some(st) = self.states.get(&id) else {
            return false;
        };
        let Some(ss) = st.shell.as_ref() else {
            return false;
        };
        let split = ss.split.value.clamp(0.0, spec.width.max(0.0));
        if split <= 0.5 {
            return false;
        }
        let sb = crate::shell::shell_sidebar_rect(st.rect, split);
        if !rect_contains(sb, x, y) {
            return false;
        }
        let panel = Rect::new(sb.x, sb.y, spec.width.max(0.0), sb.h);
        let max = crate::shell::shell_sidebar_layout(&spec, panel).max_scroll.max(0.0);
        if max <= 0.01 {
            return true;
        }
        let Some(ss) = self.states.get_mut(&id).and_then(|s| s.shell.as_mut()) else {
            return true;
        };
        let target = (ss.scroll.target - dy * 56.0).clamp(0.0, max);
        if (target - ss.scroll.target).abs() > 0.01 {
            ss.scroll.target = target;
            self.needs_redraw = true;
        }
        true
    }

    // ------------------------------------------------------------- paint snapshots

    /// Animated sidebar width for the layout pass (`None` when the tree has no shell).
    pub(super) fn shell_split_for_layout(&self) -> Option<f32> {
        let si = self.shell_index()?;
        let node = self.nodes.get(si)?;
        let spec = self.shell_spec_at(si)?;
        let st = self.states.get(&node.id)?;
        let ss = st.shell.as_ref()?;
        Some(ss.split.value.clamp(0.0, spec.width.max(0.0)))
    }

    /// Snapshot for the page-layer sidebar draw (docked `GlassSidebar`).
    pub(crate) fn shell_paint(&self) -> Option<ShellPaint> {
        let si = self.shell_index()?;
        let node = self.nodes.get(si)?;
        let st = self.states.get(&node.id)?;
        if st.eff_opacity <= 0.003 {
            return None;
        }
        let spec = self.shell_spec_at(si)?;
        let ss = st.shell.as_ref()?;
        let split = ss.split.value.clamp(0.0, spec.width.max(0.0));
        Some(ShellPaint {
            shell_rect: st.visual,
            spec,
            split,
            scroll: ss.scroll.value,
            hovered_item: ss.hovered_item,
            pill: (ss.pill_top.value, ss.pill_bot.value),
            pill_ready: ss.pill_init,
        })
    }

}
