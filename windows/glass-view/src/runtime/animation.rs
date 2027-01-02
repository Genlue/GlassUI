//! `Runtime` animation methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

impl Runtime {
    pub(super) fn sync_widget(&mut self, i: usize) {
        let id = self.nodes[i].id;
        let kind = self.nodes[i].el.kind.clone();
        match kind {
            ElementKind::Toggle { binding } => {
                let on = binding.get();
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::Toggle(t) => {
                        if t.is_on() != on {
                            t.set(on);
                        }
                    }
                    _ => st.widget = WidgetState::Toggle(ToggleState::new(on)),
                }
            }
            ElementKind::Slider {
                binding, min, max, ..
            } => {
                let v = binding.get();
                let v = if max > min { v.clamp(min, max) } else { v };
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::Slider(s) if s.range() == (min, max) => {
                        if (s.value() - v).abs() > 1e-4 {
                            s.set_value(v);
                        }
                    }
                    _ => st.widget = WidgetState::Slider(SliderState::with_range(v, min, max)),
                }
            }
            ElementKind::Segmented { binding, labels } => {
                let sel = binding.get().min(labels.len().saturating_sub(1));
                let len = labels.len().max(1);
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::Segmented(s) if s.len() == len => {
                        if s.selected() != sel {
                            s.select(sel);
                        }
                    }
                    _ => st.widget = WidgetState::Segmented(SegmentedState::new(sel, len)),
                }
            }
            ElementKind::Checkbox { binding, .. } => {
                let target = if binding.get() { 1.0 } else { 0.0 };
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::Checkbox(s) => {
                        if (s.target - target).abs() > 1e-6 {
                            s.target = target;
                        }
                    }
                    _ => {
                        let mut s = SpringValue::new(target);
                        s.snap(target);
                        st.widget = WidgetState::Checkbox(s);
                    }
                }
            }
            ElementKind::Stepper { .. } => {
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                if !matches!(st.widget, WidgetState::Stepper(_)) {
                    st.widget = WidgetState::Stepper(PressFeedback::new());
                    st.stepper_press = None;
                }
            }
            ElementKind::Progress { value, .. } | ElementKind::ProgressRing { value, .. } => {
                let target = layout::unit_value(value);
                let params = self.nodes[i].el.props.animation.map(|s| s.params);
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::Progress {
                        spring,
                        params: cur,
                    } => {
                        *cur = params;
                        if params.is_none() {
                            if (spring.value - target).abs() > 1e-6
                                || (spring.target - target).abs() > 1e-6
                            {
                                spring.snap(target);
                            }
                        } else if (spring.target - target).abs() > 1e-5 {
                            spring.target = target;
                        }
                    }
                    _ => {
                        let spring = SpringValue::new(target);
                        st.widget = WidgetState::Progress { spring, params };
                    }
                }
            }
            ElementKind::TextInput {
                binding, secure, ..
            } => {
                let v = binding.get();
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                let is_secure = secure;
                match &mut st.widget {
                    WidgetState::Text(t) => {
                        if t.value != v {
                            let mut n = TextInputState::new(v);
                            n.secure = is_secure;
                            *t = n;
                            st.h_scroll = 0.0;
                        } else {
                            t.secure = is_secure;
                        }
                    }
                    _ => {
                        st.widget = WidgetState::Text(TextInputState::new(v));
                        st.h_scroll = 0.0;
                    }
                }
            }
            ElementKind::TextArea { binding, .. } => {
                let v = binding.get();
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::Text(t) => {
                        if t.value != v {
                            *t = TextInputState::new(v);
                        }
                    }
                    _ => st.widget = WidgetState::Text(TextInputState::new(v)),
                }
            }
            ElementKind::Button(_) => {
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                if !matches!(st.widget, WidgetState::Button(_)) {
                    st.widget = WidgetState::Button(PressFeedback::new());
                }
            }
            ElementKind::IconButton(_) => {
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                if !matches!(st.widget, WidgetState::IconButton(_)) {
                    st.widget = WidgetState::IconButton(PressFeedback::new());
                }
            }
            ElementKind::AmbientMesh(spec) => {
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::AmbientMesh { speed, flowing, .. } => {
                        *speed = spec.speed;
                        *flowing = spec.flowing;
                    }
                    _ => {
                        st.widget = WidgetState::AmbientMesh {
                            phase: 0.0,
                            speed: spec.speed,
                            flowing: spec.flowing,
                        };
                    }
                }
            }
            ElementKind::Image(spec) => {
                let Some(st) = self.states.get_mut(&id) else {
                    return;
                };
                match &mut st.widget {
                    WidgetState::ImageSpin { speed_deg, .. } => {
                        *speed_deg = spec.spin_deg_per_sec;
                    }
                    _ => {
                        st.widget = WidgetState::ImageSpin {
                            angle_deg: 0.0,
                            speed_deg: spec.spin_deg_per_sec,
                        };
                    }
                }
            }
            _ => {
                if let Some(st) = self.states.get_mut(&id) {
                    if !matches!(st.widget, WidgetState::None) {
                        st.widget = WidgetState::None;
                    }
                }
            }
        }
    }

    pub(super) fn update_anim(&mut self, i: usize) {
        let id = self.nodes[i].id;
        let p = &self.nodes[i].el.props;
        let target_op = p.opacity.unwrap_or(1.0).clamp(0.0, 1.0);
        let (tx, ty) = p.offset.unwrap_or((0.0, 0.0));
        let ts = p.scale.unwrap_or(1.0);
        let spec = p.animation;
        let Some(st) = self.states.get_mut(&id) else {
            return;
        };
        st.anim.spec = spec;
        if st.anim.enter.is_none() {
            set_spring(&mut st.anim.opacity, target_op, spec);
            set_spring(&mut st.anim.off_y, ty, spec);
        }
        set_spring(&mut st.anim.off_x, tx, spec);
        set_spring(&mut st.anim.scale, ts, spec);
    }

    /// Runs a plain + `ActionCx` callback pair bound to this `Runtime`'s transaction queue,
    /// then applies queued commands.
    pub(super) fn run_callbacks(&mut self, plain: Option<Action>, with_cx: Option<ActionCxAction>) {
        let tx_queue = self.tx_queue.clone();
        crate::transaction::with_runtime_queue(&tx_queue, || {
            if let Some(f) = plain {
                f();
            }
            if let Some(f) = with_cx {
                let mut acx = ActionCx {
                    shared: self.shared.clone(),
                };
                f(&mut acx);
            }
        });
        self.drain_commands();
    }

    /// Runs a `bool`-flag callback pair (`on_hover` / `on_press`) bound to this `Runtime`'s
    /// transaction queue, then drains commands.
    pub(super) fn run_flag_callbacks(
        &mut self,
        plain: Option<FlagAction>,
        with_cx: Option<FlagActionCx>,
        flag: bool,
    ) {
        let tx_queue = self.tx_queue.clone();
        crate::transaction::with_runtime_queue(&tx_queue, || {
            if let Some(f) = plain {
                f(flag);
            }
            if let Some(f) = with_cx {
                let mut acx = ActionCx {
                    shared: self.shared.clone(),
                };
                f(&mut acx, flag);
            }
        });
        self.drain_commands();
    }

    /// Steps widget springs and per-node animation springs by `dt`. Returns true when the
    /// host should render a new frame (dirty, animating, text focus blink, hover change).
    pub fn tick(&mut self, dt: f32) -> bool {
        self.check_ui_scale_change();
        let had_dirty = self.dirty.get();
        if had_dirty {
            self.sync_internal();
        }
        let focus_text = self.focus.filter(|id| {
            self.node_by_id(*id)
                .map(|n| is_text_kind(&n.el.kind))
                .unwrap_or(false)
        });
        let mut active = false;
        let mut finite_active = false;
        let mut scroll_moved = false;
        // Step widgets (and blink the focused text caret).
        let reduce_motion = self.environment.reduce_motion;
        for (id, st) in self.states.iter_mut() {
            let is_focused = focus_text == Some(*id);
            if reduce_motion || st.eff_reduce_motion {
                st.anim.opacity.snap(st.anim.opacity.target);
                st.anim.off_x.snap(st.anim.off_x.target);
                st.anim.off_y.snap(st.anim.off_y.target);
                st.anim.scale.snap(st.anim.scale.target);
            }
            let is_continuous = matches!(
                st.widget,
                WidgetState::AmbientMesh { .. } | WidgetState::ImageSpin { .. }
            );
            let (widget_active, scrolled) = st.tick(dt, is_focused);
            active |= widget_active;
            if !is_continuous {
                finite_active |= widget_active;
            }
            scroll_moved |= scrolled;
        }
        if scroll_moved {
            self.layout_dirty = true;
            active = true;
            finite_active = true;
        }
        // Window shell: collapse-width / sidebar-scroll / selection-pill springs and the
        // toggle capsule press feedback.
        let (shell_layout_moved, shell_redraw) = self.step_shell(dt);
        if shell_layout_moved {
            self.layout_dirty = true;
            active = true;
            finite_active = true;
        }
        if shell_redraw {
            active = true;
            finite_active = true;
        }
        // Hover tooltip: appears after TOOLTIP_DELAY seconds of continuous hover.
        let hover_has_tip = self
            .hover_tip
            .and_then(|id| self.node_by_id(id))
            .map(|n| n.el.props.tooltip.is_some())
            .unwrap_or(false);
        if hover_has_tip {
            self.hover_time += dt;
            if !self.tooltip_shown && self.hover_time >= TOOLTIP_DELAY {
                self.tooltip_shown = true;
                self.needs_redraw = true;
                active = true;
            }
        } else if self.tooltip_shown {
            self.tooltip_shown = false;
            self.needs_redraw = true;
            active = true;
        }
        // Exiting ghosts: step their fade / slide springs; drop converged ones.
        if !self.ghosts.is_empty() {
            if reduce_motion {
                self.ghosts.clear();
                self.needs_redraw = true;
            } else {
                for g in &mut self.ghosts {
                    let params = g.spec.params;
                    for st in g.states.values_mut() {
                        if st.eff_reduce_motion {
                            st.anim.opacity.snap(st.anim.opacity.target);
                            st.anim.off_y.snap(st.anim.off_y.target);
                            st.anim.off_x.snap(st.anim.off_x.target);
                            st.anim.scale.snap(st.anim.scale.target);
                        } else {
                            st.anim.opacity.step(dt, params);
                            st.anim.off_y.step(dt, params);
                            st.anim.off_x.step(dt, params);
                            st.anim.scale.step(dt, params);
                        }
                    }
                }
                self.ghosts.retain(|g| {
                    let root = g.nodes.first().map(|n| n.id);
                    let Some(st) = root.and_then(|id| g.states.get(&id)) else {
                        return false;
                    };
                    let eps = g.spec.params.threshold.max(0.005);
                    !(st.anim.opacity.is_settled(eps) && st.anim.off_y.is_settled(eps))
                });
                active = true;
            }
        }
        // Runtime-drawn overlay enter/exit springs (Menu / Alert / ActionSheet).
        let overlay_params = SpringSpec::snappy(0.18).params;
        for sp in self.overlay_anims.values_mut() {
            if reduce_motion {
                if !sp.is_settled(0.005) {
                    sp.snap(sp.target);
                    self.needs_redraw = true;
                }
            } else if !sp.is_settled(0.005) {
                sp.step(dt, overlay_params);
                active = true;
            }
        }
        if !self.exiting_overlays.is_empty() {
            if reduce_motion {
                self.exiting_overlays.clear();
                self.needs_redraw = true;
            } else {
                for eo in &mut self.exiting_overlays {
                    eo.progress.step(dt, overlay_params);
                }
                self.exiting_overlays
                    .retain(|eo| !(eo.progress.is_settled(0.005) && eo.progress.value <= 0.01));
                active = true;
            }
        }
        // Runtime-timed toasts: age every visible toast, fill freed slots from the FIFO
        // queue (at most `toast_max_visible` on screen), keep frames coming while queued.
        if !self.toasts.is_empty() || !self.toast_queue.is_empty() {
            for t in &mut self.toasts {
                t.age += dt;
            }
            self.toasts.retain(|t| t.age < t.duration);
            self.fill_toast_slots();
            active = true;
        }
        // Advance continuous GPU clock (`ambient_mesh` / spinning `.spin(..)` images) at 60fps
        // with ZERO `App::body()` rebuilds; completely idle when no such node is mounted.
        let has_continuous_fx = self.nodes.iter().any(|n| match &n.el.kind {
            ElementKind::AmbientMesh(m) => m.flowing && m.speed > 0.001,
            ElementKind::Image(img) => img.spin_deg_per_sec.abs() > 0.01,
            _ => false,
        });
        if has_continuous_fx {
            self.anim_clock_s = (self.anim_clock_s + dt.clamp(0.0, 0.1)) % 3600.0;
            active = true;
        }
        if self.layout_dirty {
            self.sync_internal();
        } else if had_dirty || active || scroll_moved || shell_redraw || !self.ghosts.is_empty() {
            self.compute_visuals();
        }
        let redraw = had_dirty || active || self.needs_redraw;
        self.sync_presentations();
        self.needs_redraw = false;
        // Continuous ambient effects must not starve transaction completion callbacks.
        if !finite_active && !self.pending_completions.is_empty() {
            let cbs = std::mem::take(&mut self.pending_completions);
            for cb in cbs {
                cb();
            }
        }
        redraw
    }

    /// Snaps every animation / widget spring to its target (deterministic screenshots).
    pub fn settle_animations(&mut self) {
        // Materialize any pending rebuild first: nodes created by it may start mid-way
        // through an enter transition (opacity 0, +10dp rise) and must be snapped too.
        self.sync_internal();
        self.sync_internal();
        for st in self.states.values_mut() {
            st.anim.opacity.snap(st.anim.opacity.target);
            st.anim.off_x.snap(st.anim.off_x.target);
            st.anim.off_y.snap(st.anim.off_y.target);
            st.anim.scale.snap(st.anim.scale.target);
            st.scroll.snap(st.scroll.target);
            st.scroll_x.snap(st.scroll_x.target);
            let picker_t = if st.picker_open { 1.0 } else { 0.0 };
            st.picker_t.snap(picker_t);
            match &mut st.widget {
                WidgetState::Toggle(t) => {
                    let on = t.is_on();
                    t.snap(on);
                }
                WidgetState::Slider(s) => s.snap(),
                WidgetState::Segmented(s) => s.snap(),
                // A held press (pointer still down, e.g. a scripted `--press`) settles at
                // its full swell; only a released press snaps back to rest.
                WidgetState::Button(p) | WidgetState::IconButton(p) => {
                    if p.down {
                        p.snap_pressed();
                    } else {
                        p.snap_rest();
                    }
                }
                WidgetState::Checkbox(s) => {
                    let target = s.target;
                    s.snap(target);
                }
                WidgetState::Stepper(p) => {
                    if p.down {
                        p.snap_pressed();
                    } else {
                        p.snap_rest();
                    }
                }
                WidgetState::Progress { spring, .. } => {
                    let target = spring.target;
                    spring.snap(target);
                }
                _ => {}
            }
        }
        // Deterministic screenshots: show an already-past-delay tooltip at full opacity and
        // park live toasts just after their fade-in.
        if self
            .hover_tip
            .and_then(|id| self.node_by_id(id))
            .map(|n| n.el.props.tooltip.is_some())
            .unwrap_or(false)
        {
            self.hover_time = self.hover_time.max(TOOLTIP_DELAY);
            self.tooltip_shown = true;
        }
        for t in &mut self.toasts {
            t.age = t.age.max(TOAST_FADE + 0.001);
        }
        // Deterministic screenshots: exit transitions are settled to their final state
        // (opacity 0) and the converged ghosts are released immediately.
        for g in &mut self.ghosts {
            for st in g.states.values_mut() {
                st.anim.opacity.snap(st.anim.opacity.target);
                st.anim.off_x.snap(st.anim.off_x.target);
                st.anim.off_y.snap(st.anim.off_y.target);
                st.anim.scale.snap(st.anim.scale.target);
            }
        }
        self.ghosts.retain(|g| {
            g.nodes
                .first()
                .and_then(|n| g.states.get(&n.id))
                .map(|st| st.anim.opacity.value > 0.004 && st.anim.opacity.target > 0.004)
                .unwrap_or(false)
        });
        // Deterministic screenshots: snap runtime-drawn overlay animations and clear exit ghosts.
        for sp in self.overlay_anims.values_mut() {
            sp.snap(sp.target);
        }
        self.exiting_overlays.clear();
        // Window shell: snap collapse width / sidebar scroll / selection pill / toggle press.
        self.settle_shell();
        self.layout_dirty = true;
        self.sync_internal();
    }

    /// Current enter/settle animation progress (`0.0..=1.0`) of overlay `oi` (for tests).
    pub fn overlay_anim_progress(&self, oi: usize) -> f32 {
        let Some(ov) = self.overlays.get(oi) else {
            return 1.0;
        };
        let Some(tag) = runtime_overlay_tag(&ov.kind) else {
            return 1.0;
        };
        let Some(anchor_id) = self.nodes.get(ov.anchor).map(|n| n.id) else {
            return 1.0;
        };
        self.overlay_anims
            .get(&(anchor_id, tag))
            .map(|s| s.value.clamp(0.0, 1.0))
            .unwrap_or(1.0)
    }

    /// Number of runtime-drawn overlays (`Menu` / `Alert` / `ActionSheet`) currently animating out.
    pub fn exiting_overlay_count(&self) -> usize {
        self.exiting_overlays.len()
    }

    /// Number of exiting `.transition(..)` ghost subtrees still animating (for tests).
    pub fn ghost_count(&self) -> usize {
        self.ghosts.len()
    }

    /// Painted opacity of the oldest exiting ghost's root (for tests); `None` when no ghost
    /// is animating.
    pub fn ghost_opacity(&self) -> Option<f32> {
        let g = self.ghosts.first()?;
        let root = g.nodes.first()?;
        g.states.get(&root.id).map(|s| s.eff_opacity)
    }

    /// Painted (visual) root rects of every exiting ghost, oldest first — after the latest
    /// layout, so callers can observe ghosts following reflow (tests / diagnostics).
    pub fn ghost_rects(&self) -> Vec<Rect> {
        self.ghosts
            .iter()
            .filter_map(|g| {
                let root = g.nodes.first()?;
                g.states.get(&root.id).map(|s| s.visual)
            })
            .collect()
    }

    /// Effective painted opacity of the first node carrying `key` (includes in-flight
    /// transitions / animations). `None` when the key is unknown.
    pub fn opacity_of_key(&self, key: &str) -> Option<f32> {
        let id = *self.keys.get(key)?.first()?;
        self.states.get(&id).map(|s| s.eff_opacity)
    }
}
