//! `Runtime` text_input methods (split out of `runtime/mod.rs`; behavior unchanged).

use super::*;

impl Runtime {
    /// Whether a text field / multi-line editor currently owns keyboard focus.
    pub fn has_text_focus(&self) -> bool {
        self.focus
            .and_then(|id| self.node_by_id(id))
            .map(|n| is_text_kind(&n.el.kind))
            .unwrap_or(false)
    }

    /// Text value of the focused (or given) text field, for tests / host inspection.
    pub fn text_state(&self, id: u32) -> Option<&TextInputState> {
        match self.states.get(&id)?.widget {
            WidgetState::Text(ref t) => Some(t),
            _ => None,
        }
    }

    /// Snapshot of every keyed text widget `(key, value, selection range, focused)` — for
    /// `GLASS_VIEW_DUMP=1` host diagnostics and tests.
    pub fn key_text_states(&self) -> Vec<KeyTextState> {
        let mut out: Vec<KeyTextState> = self
            .keys
            .iter()
            .filter_map(|(k, ids)| {
                let id = *ids.first()?;
                let t = self.text_state(id)?;
                Some((
                    k.clone(),
                    t.value.clone(),
                    t.selection_range(),
                    self.focus == Some(id),
                ))
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Whether the focused text state changed blink phase this tick (host redraw hint).
    pub fn focused_text_value(&self) -> Option<String> {
        let id = self.focus?;
        self.text_state(id).map(|t| t.value.clone())
    }

    /// Text-interior rect of a single-line input, mirroring the renderer's geometry:
    /// `GlassTextField` / `GlassSecureField` text box and `SearchFieldFrame::text_rect`.
    pub(super) fn single_line_text_rect(&self, visual: Rect, t: &TextInputState, search: bool, secure: bool) -> Rect {
        if search {
            let frame = GlassSearchField::frame_for(visual, t);
            SearchFieldFrame::text_rect(visual, frame.clear_enabled, !t.ime_composition.is_empty())
        } else if secure {
            Rect::new(visual.x + 12.0, visual.y, (visual.w - 48.0).max(16.0), visual.h)
        } else {
            Rect::new(visual.x + 12.0, visual.y, (visual.w - 24.0).max(16.0), visual.h)
        }
    }

    /// Width (dp) of `prefix` at the single-line input font (12dp Regular): DirectWrite
    /// layout metrics when an engine is attached, otherwise the installed `TextMeasure`.
    pub(super) fn input_prefix_x(&self, prefix: &str, line_h: f32) -> f32 {
        if prefix.is_empty() {
            return 0.0;
        }
        if let Some(ptr) = self.engine {
            // SAFETY: the host refreshes the engine pointer before input while it is alive.
            let engine = unsafe { &*ptr };
            if let Ok(layout) = engine.text_layout(
                prefix,
                15.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                4096.0,
                line_h.max(16.0),
            ) {
                let mut m = DWRITE_TEXT_METRICS::default();
                if unsafe { layout.GetMetrics(&mut m) }.is_ok() {
                    return m.widthIncludingTrailingWhitespace;
                }
            }
        }
        self.measure
            .measure(&TextRequest {
                text: prefix,
                size: 15.0,
                weight: glass_ui::FontWeight::Regular,
                wrap: false,
                max_width: 1.0e6,
            })
            .width
    }

    /// Char index of the caret nearest to `x` inside a single-line field showing `display`.
    /// `h_scroll` is the horizontal scroll offset (dp) already applied to the text.
    pub(super) fn single_line_char_at(&self, display: &str, text_rect: Rect, x: f32, h_scroll: f32) -> usize {
        let chars: Vec<char> = display.chars().collect();
        let n = chars.len();
        if n == 0 {
            return 0;
        }
        let px = x - text_rect.x + h_scroll;
        let mut best = 0usize;
        let mut best_dx = f32::INFINITY;
        for i in 0..=n {
            let prefix: String = chars[..i].iter().collect();
            let cx = self.input_prefix_x(&prefix, text_rect.h);
            let dx = (cx - px).abs();
            if dx < best_dx - 1e-4 {
                best_dx = dx;
                best = i;
            }
        }
        best
    }

    /// Char index nearest to `(x, y)` inside a multi-line `text_editor` (wrapped paragraphs
    /// and internal vertical scroll offset). DirectWrite probe when the engine is attached,
    /// measured approximation otherwise.
    pub(super) fn editor_char_at(&self, value: &str, visual: Rect, scroll: f32, x: f32, y: f32) -> usize {
        let inner = crate::editor::editor_inner_rect(visual);
        let line_h = crate::editor::editor_line_height(&*self.measure);
        let px = x - inner.x;
        let py = y - (inner.y - scroll);
        if let Some(ptr) = self.engine {
            // SAFETY: the host refreshes the engine pointer before input while it is alive.
            let engine = unsafe { &*ptr };
            let probe = crate::editor::DwriteProbe::new(engine, line_h);
            crate::editor::char_index_at_point(value, inner.w, line_h, px, py, &probe)
        } else {
            let measure = &*self.measure;
            let f = |t: &str, wrap: bool, mw: f32| {
                let m = measure.measure(&TextRequest {
                    text: t,
                    size: crate::layout::EDITOR_FONT_SIZE,
                    weight: glass_ui::FontWeight::Regular,
                    wrap,
                    max_width: mw.max(1.0),
                });
                (m.width, m.height)
            };
            let probe = crate::editor::MeasureProbe {
                measure: &f,
                line_h,
            };
            crate::editor::char_index_at_point(value, inner.w, line_h, px, py, &probe)
        }
    }

    /// Char index under `(x, y)` for a text widget node (`text_field`, `secure_field`,
    /// `search_field`, `text_editor`). `None` for other kinds.
    pub(super) fn text_char_at(&self, id: u32, x: f32, y: f32) -> Option<usize> {
        let idx = self.node_index_by_id(id)?;
        let node = &self.nodes[idx];
        let st = self.states.get(&id)?;
        let WidgetState::Text(t) = &st.widget else {
            return None;
        };
        let visual = st.visual;
        match &node.el.kind {
            ElementKind::TextInput { search, secure, .. } => {
                let display = if *secure && !t.revealed {
                    "•".repeat(t.value.chars().count())
                } else {
                    t.value.clone()
                };
                let rect = self.single_line_text_rect(visual, t, *search, *secure);
                Some(self.single_line_char_at(&display, rect, x, st.h_scroll))
            }
            ElementKind::TextArea { .. } => {
                Some(self.editor_char_at(&t.value, visual, st.editor_scroll, x, y))
            }
            _ => None,
        }
    }

    /// Recomputes the single-line horizontal scroll offset so the caret stays inside the
    /// text box (0 when the whole text fits). Called after edits and caret moves.
    pub(super) fn clamp_input_hscroll(&mut self, id: u32) {
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let visual = self.states.get(&id).map(|s| s.visual).unwrap_or_default();
        let kind = self.nodes[idx].el.kind.clone();
        let ElementKind::TextInput { search, secure, .. } = kind else {
            return;
        };
        let Some(st) = self.states.get(&id) else {
            return;
        };
        let WidgetState::Text(t) = &st.widget else {
            return;
        };
        let display = if secure && !t.revealed {
            "•".repeat(t.value.chars().count())
        } else {
            t.value.clone()
        };
        let rect = self.single_line_text_rect(visual, t, search, secure);
        let caret: String = display.chars().take(t.cursor).collect();
        let caret_x = self.input_prefix_x(&caret, rect.h);
        let total = self.input_prefix_x(&display, rect.h);
        let off = glass_ui::h_scroll_to_keep_caret(st.h_scroll, caret_x, total, rect.w);
        if let Some(st) = self.states.get_mut(&id) {
            st.h_scroll = off;
            // The widget's own painted text (incl. `GlassSearchField`, which draws its text
            // through glass-ui) shifts by the same offset so hit-testing and painting agree.
            if let WidgetState::Text(t) = &mut st.widget {
                t.h_scroll = off;
            }
        }
    }

    /// Keys owned by the focused text field / editor. Returns `true` when the key was
    /// consumed by the widget; `false` lets it bubble to `App::on_key` (Esc, Tab, chords
    /// other than Ctrl+A/C/X/V, single-line Enter without `.on_submit`, unmapped keys).
    pub(super) fn route_text_key(&mut self, key: KeyEvent) -> bool {
        let Some(id) = self.focus else {
            return false;
        };
        let Some(idx) = self.node_index_by_id(id) else {
            return false;
        };
        let kind = self.nodes[idx].el.kind.clone();
        let multiline = match kind {
            ElementKind::TextInput { .. } => false,
            ElementKind::TextArea { .. } => true,
            _ => return false,
        };
        let on_submit = self.nodes[idx].el.props.on_submit.clone();
        let on_submit_cx = self.nodes[idx].el.props.on_submit_cx.clone();
        let has_submit = on_submit.is_some() || on_submit_cx.is_some();
        let hwnd = HWND(self.hwnd.unwrap_or(0) as *mut core::ffi::c_void);

        // Ctrl+letter chords: only A / C / X / V belong to the field; everything else
        // (Ctrl+Enter, Ctrl+B, ...) bubbles to the app. Exception: a multi-line editor with
        // `.on_submit` treats Ctrl+Enter as submit and consumes it.
        if key.ctrl && multiline && key.is_enter() && has_submit {
            self.commit_text(id);
            self.run_callbacks(on_submit.clone(), on_submit_cx.clone());
            self.needs_redraw = true;
            return true;
        }
        if key.ctrl {
            let Some(ch) = key.letter() else {
                return false;
            };
            if !matches!(ch, 'a' | 'c' | 'x' | 'v') {
                return false;
            }
            let input = &mut self.input;
            let mut changed = false;
            if let Some(WidgetState::Text(t)) = self.states.get_mut(&id).map(|s| &mut s.widget) {
                changed = input.handle_ctrl_key(t, hwnd, ch);
            }
            if changed {
                self.commit_text(id);
            }
            if !multiline {
                self.clamp_input_hscroll(id);
            }
            self.needs_redraw = true;
            return true;
        }

        if key.is_escape() || key.is_tab() {
            return false;
        }

        if key.is_enter() {
            if !multiline {
                if has_submit {
                    // `.on_submit`: commit the edit buffer, run the callback, consume Enter.
                    self.commit_text(id);
                    self.run_callbacks(on_submit, on_submit_cx);
                    self.needs_redraw = true;
                    return true;
                }
                // Single-line Enter without `.on_submit` bubbles to `App::on_key`.
                return false;
            }
            // Multi-line editor: plain Enter inserts a newline (Ctrl+Enter is the submit
            // shortcut, handled in the ctrl branch above).
            let input = &mut self.input;
            let changed = match self.states.get_mut(&id).map(|s| &mut s.widget) {
                Some(WidgetState::Text(t)) => input.handle_char(t, '\n', true),
                _ => false,
            };
            if changed {
                self.commit_text(id);
            }
            self.needs_redraw = true;
            return true;
        }

        let input = &mut self.input;
        let mut handled = false;
        let mut changed = false;
        if let Some(WidgetState::Text(t)) = self.states.get_mut(&id).map(|s| &mut s.widget) {
            let before = t.value.clone();
            handled = input.handle_vk(t, hwnd, key.vk, key.ctrl, key.shift, multiline);
            changed = handled && t.value != before;
        }
        if changed {
            self.commit_text(id);
        }
        if handled && !multiline {
            self.clamp_input_hscroll(id);
        }
        if handled {
            self.needs_redraw = true;
        }
        handled
    }

    /// Character input (`WM_CHAR`) routed to the focused text field / editor.
    pub fn char(&mut self, ch: char) {
        self.sync_internal();
        let Some(id) = self.focus else {
            return;
        };
        let multiline = match self.node_by_id(id).map(|n| &n.el.kind) {
            Some(ElementKind::TextInput { .. }) => false,
            Some(ElementKind::TextArea { .. }) => true,
            _ => return,
        };
        let input = &mut self.input;
        let changed = match self.states.get_mut(&id).map(|s| &mut s.widget) {
            Some(WidgetState::Text(t)) => input.handle_char(t, ch, multiline),
            _ => false,
        };
        if changed {
            self.commit_text(id);
        }
        if !multiline {
            self.clamp_input_hscroll(id);
        }
        self.needs_redraw = true;
    }

    pub(super) fn commit_text(&mut self, id: u32) {
        let Some(idx) = self.node_index_by_id(id) else {
            return;
        };
        let binding = match self.nodes[idx].el.kind.clone() {
            ElementKind::TextInput { binding, .. } | ElementKind::TextArea { binding, .. } => {
                binding
            }
            _ => return,
        };
        let value = match self.states.get(&id).map(|s| &s.widget) {
            Some(WidgetState::Text(t)) => t.value.clone(),
            _ => return,
        };
        if value != binding.get() {
            binding.set(value);
        }
    }

    pub fn ime_start(&mut self, hwnd: HWND) {
        self.sync_internal();
        let Some(id) = self.text_focus_id() else {
            return;
        };
        let input = &mut self.input;
        if let Some(WidgetState::Text(t)) = self.states.get_mut(&id).map(|s| &mut s.widget) {
            input.handle_ime_start(t, hwnd);
        }
        self.needs_redraw = true;
    }

    pub fn ime_composition(&mut self, hwnd: HWND, flags: u32) {
        self.sync_internal();
        let Some(id) = self.text_focus_id() else {
            return;
        };
        let input = &mut self.input;
        let changed = match self.states.get_mut(&id).map(|s| &mut s.widget) {
            Some(WidgetState::Text(t)) => input.handle_ime_composition(hwnd, t, flags),
            _ => false,
        };
        if changed {
            self.commit_text(id);
        }
        self.needs_redraw = true;
    }

    pub fn ime_end(&mut self) {
        self.sync_internal();
        let Some(id) = self.text_focus_id() else {
            return;
        };
        let input = &mut self.input;
        let _ = match self.states.get_mut(&id).map(|s| &mut s.widget) {
            Some(WidgetState::Text(t)) => input.handle_ime_end(t),
            _ => false,
        };
        self.needs_redraw = true;
    }

    /// Repositions the native IME candidate window at the focused text caret.
    /// Degrades gracefully (returns false) when no HWND is attached yet.
    pub fn sync_ime_candidate(&mut self, hwnd: HWND) -> bool {
        let Some(id) = self.text_focus_id() else {
            return false;
        };
        let input = &mut self.input;
        match self.states.get(&id).map(|s| &s.widget) {
            Some(WidgetState::Text(t)) => input.sync_candidate(hwnd, t),
            _ => false,
        }
    }

    pub(super) fn text_focus_id(&self) -> Option<u32> {
        self.focus.filter(|id| {
            self.node_by_id(*id)
                .map(|n| is_text_kind(&n.el.kind))
                .unwrap_or(false)
        })
    }
}
