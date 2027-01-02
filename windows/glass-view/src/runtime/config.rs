//! `Runtime` config methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

impl Runtime {
    /// Number of live nodes in the retained tree.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Installs the host wake callback invoked whenever a `State` changes.
    pub fn set_wake_host(&mut self, f: impl Fn() + 'static) {
        *self.wake_host.borrow_mut() = Some(Box::new(f));
    }

    /// Replaces the text metrics provider (tests use `FakeTextMeasure`). Disables the
    /// DirectWrite caret probe (pure `TextMeasure`-based geometry is used instead).
    pub fn set_measure(&mut self, measure: Box<dyn TextMeasure>) {
        self.measure = measure;
        self.engine = None;
        self.layout_dirty = true;
    }

    /// Points text measurement at the live engine (DirectWrite). Call before input/frames.
    ///
    /// Cheap and idempotent: the host calls this on every tick / input event, so it only
    /// marks layout dirty when the engine pointer or its DPI actually changed (marking it
    /// dirty unconditionally used to force a full relayout on every 8 ms tick — 100 % CPU
    /// and an unresponsive window while idle).
    pub fn use_engine_measure(&mut self, engine: &GlassEngine) {
        let ptr = engine as *const GlassEngine;
        let dpi = engine.dpi_scale.max(0.01);
        let changed = self.engine != Some(ptr) || (self.input.dpi_scale - dpi).abs() > 1e-6;
        if changed {
            self.measure = Box::new(EnginePtrMeasure {
                engine: ptr,
                cache: RefCell::new(HashMap::new()),
            });
            self.engine = Some(ptr);
            self.input.dpi_scale = dpi;
            self.layout_dirty = true;
        }
    }

    pub fn set_hwnd(&mut self, hwnd: HWND) {
        self.hwnd = Some(hwnd.0 as isize);
    }

    pub fn set_theme(&mut self, theme: ThemeConfig) {
        self.theme = theme;
        let mut next_env = self.environment.clone();
        next_env.color.accent_policy = if self.theme.follow_system_accent {
            glass_core::AccentPolicy::FollowPlatform
        } else {
            glass_core::AccentPolicy::AppDefined(self.theme.accent_color())
        };
        next_env.color.window_active = self.theme.appears_active;
        next_env.color.transparency = if self.theme.reduce_transparency {
            glass_core::TransparencyPreference::Reduced
        } else {
            glass_core::TransparencyPreference::Normal
        };
        next_env = next_env.with_dark(self.dark);
        self.environment = next_env;
        self.theme_gen = self.theme_gen.wrapping_add(1);
        self.needs_redraw = true;
    }

    pub fn theme(&self) -> &ThemeConfig {
        &self.theme
    }

    /// Root inheritable environment (separate from `ThemeConfig`, Charter 6.5 & 9.1).
    pub fn environment(&self) -> &crate::environment::Environment {
        &self.environment
    }

    /// Replaces the root environment and marks the tree for redraw.
    pub fn set_environment(&mut self, env: crate::environment::Environment) {
        if self.environment.layout_direction != env.layout_direction {
            self.layout_dirty = true;
        }
        self.environment = env;
        self.force_rebuild = true;
        self.needs_redraw = true;
    }

    /// Resolves the effective inherited `Environment` for the first node carrying `key`,
    /// applying ancestor `.dark(..)` and `.environment(..)` modifiers in root -> node order.
    pub fn effective_environment_of_key(&self, key: &str) -> Option<crate::environment::Environment> {
        let id = *self.keys.get(key)?.first()?;
        let mut chain = Vec::new();
        let mut cur = self.node_index_by_id(id);
        while let Some(i) = cur {
            chain.push(i);
            cur = self.nodes[i].parent;
        }
        chain.reverse();
        let mut env = self.environment.clone();
        for idx in chain {
            let props = &self.nodes[idx].el.props;
            if let Some(d) = props.dark {
                env = env.with_dark(d);
            }
            if let Some(ref modifier) = props.environment {
                modifier(&mut env);
            }
        }
        Some(env)
    }

    /// Number of retained nodes currently owning active `.task(..)` cancellation tokens.
    pub fn active_task_node_count(&self) -> usize {
        self.lifecycle.active_node_count()
    }

    /// Updates the host window's client-area screen origin (physical pixels) for
    /// `CoordinateSpace::Screen` geometry queries.
    pub fn set_window_origin_px(&mut self, x: f32, y: f32) {
        self.window_origin_px = (x, y);
    }

    /// Returns the last synced host window client-area screen origin (physical pixels).
    pub fn window_origin_px(&self) -> (f32, f32) {
        self.window_origin_px
    }

    pub fn dark(&self) -> bool {
        self.dark
    }

    /// Switches light/dark appearance (equivalent to theme `.dark(bool)`). Also reflected by
    /// `Cx::dark()` inside the app; `Cx::set_dark` calls this path from the app side.
    pub fn set_dark(&mut self, dark: bool) {
        self.dark = dark;
        self.shared.dark.set(dark);
        self.environment = self.environment.clone().with_dark(dark);
        self.force_rebuild = true;
        self.dirty.set(true);
        self.needs_redraw = true;
    }

    pub fn viewport(&self) -> (f32, f32) {
        self.viewport
    }

    /// Resizes the root viewport (dp) and marks layout dirty.
    pub fn set_viewport(&mut self, w: f32, h: f32) {
        let vp = (w.max(0.0), h.max(0.0));
        if (vp.0 - self.viewport.0).abs() > 1e-3 || (vp.1 - self.viewport.1).abs() > 1e-3 {
            self.viewport = vp;
            self.layout_dirty = true;
            self.needs_redraw = true;
        }
    }

    /// Forces the next frame to re-run `App::body`.
    pub fn mark_dirty(&mut self) {
        self.force_rebuild = true;
        self.dirty.set(true);
    }

    /// Whether a body rebuild is pending.
    pub fn is_dirty(&self) -> bool {
        self.dirty.get()
    }

    /// Whether the frame needs to be repainted (e.g. hover / chart readout / animation update).
    pub fn needs_redraw(&self) -> bool {
        self.needs_redraw
    }

    /// Applies commands queued from `Cx` (appearance switch, focus request, toast).
    pub(super) fn drain_commands(&mut self) {
        let cmds: Vec<Command> = self.shared.commands.borrow_mut().drain(..).collect();
        for cmd in cmds {
            match cmd {
                Command::SetDark(dark) => {
                    self.dark = dark;
                    self.shared.dark.set(dark);
                    self.environment = self.environment.clone().with_dark(dark);
                    self.layout_dirty = true;
                    self.needs_redraw = true;
                    (self.waker)();
                }
                Command::FocusKey(key) => {
                    self.focus_key_now(&key);
                }
                Command::Toast(payload) => {
                    self.push_toast(payload);
                }
                Command::ToggleSidebar => {
                    self.toggle_sidebar();
                }
            }
        }
    }
}
