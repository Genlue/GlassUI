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
        self.theme_gen = self.theme_gen.wrapping_add(1);
        self.needs_redraw = true;
    }

    pub fn theme(&self) -> &ThemeConfig {
        &self.theme
    }

    pub fn dark(&self) -> bool {
        self.dark
    }

    /// Switches light/dark appearance (equivalent to theme `.dark(bool)`). Also reflected by
    /// `Cx::dark()` inside the app; `Cx::set_dark` calls this path from the app side.
    pub fn set_dark(&mut self, dark: bool) {
        self.dark = dark;
        self.shared.dark.set(dark);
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
