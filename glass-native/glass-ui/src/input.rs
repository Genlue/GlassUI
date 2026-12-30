//! SwiftUI 27 text inputs with cursor, selection, Win32 clipboard, and IMM32 CJK IME support:
//! - `TextInputState`: UTF-8 safe editing state, selection, clipboard, and preedit composition
//! - `GlassTextField`: clean standard/glass text field with focus ring & IME composition underline
//! - `GlassSearchField`: capsule search field with leading search icon & clear button
//! - `GlassSecureField`: masked password field with trailing reveal toggle (`Eye` / `EyeOff`)

use glass_core::{ColorF, GlassSurfaceRole, Rect};
use glass_win::GlassEngine;
use windows::Win32::Foundation::{HANDLE, HWND, POINT, RECT};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_HIT_TEST_METRICS,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::UI::Input::Ime::{
    ImmGetCompositionStringW, ImmGetContext, ImmReleaseContext, ImmSetCandidateWindow,
    ImmSetCompositionWindow, CANDIDATEFORM, CFS_EXCLUDE, CFS_POINT, COMPOSITIONFORM, GCS_COMPSTR,
    GCS_CURSORPOS, GCS_RESULTSTR, IME_COMPOSITION_STRING,
};
use windows_numerics::Vector2;

use crate::primitives::{draw_icon, draw_text, fill_rect, fill_rrect, stroke_rrect, GlassContext, Icon};

const CF_UNICODETEXT_FMT: u32 = 13;

/// Editable state shared by `GlassTextField`, `GlassSearchField`, and `GlassSecureField`.
#[derive(Debug, Clone)]
pub struct TextInputState {
    pub value: String,
    /// Cursor position in Unicode scalar values (chars).
    pub cursor: usize,
    /// Selection anchor in Unicode scalar values (chars).
    pub selection_anchor: Option<usize>,
    /// Active IMM32 composition string (e.g. Pinyin preedit).
    pub ime_composition: String,
    /// Caret offset inside `ime_composition` (in chars).
    pub ime_cursor: usize,
    /// Accumulated time for caret blinking (seconds).
    pub blink_time: f32,
    /// When true, characters render masked as `•` unless `revealed` is true.
    pub secure: bool,
    pub revealed: bool,
    /// Cached logical caret coordinate (dp) for IMM32 candidate window placement.
    pub last_caret_dp: (f32, f32),
}

impl Default for TextInputState {
    fn default() -> Self {
        Self::new("")
    }
}

impl TextInputState {
    pub fn new(initial: impl Into<String>) -> Self {
        let value = initial.into();
        let len = value.chars().count();
        Self {
            value,
            cursor: len,
            selection_anchor: None,
            ime_composition: String::new(),
            ime_cursor: 0,
            blink_time: 0.0,
            secure: false,
            revealed: false,
            last_caret_dp: (0.0, 0.0),
        }
    }

    pub fn secure(initial: impl Into<String>) -> Self {
        let mut s = Self::new(initial);
        s.secure = true;
        s
    }

    #[inline]
    pub fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    #[inline]
    fn byte_idx(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.value.len())
    }

    pub fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_anchor?;
        if anchor == self.cursor {
            None
        } else if anchor < self.cursor {
            Some((anchor, self.cursor))
        } else {
            Some((self.cursor, anchor))
        }
    }

    pub fn selected_text(&self) -> String {
        if let Some((a, b)) = self.selection_range() {
            let ba = self.byte_idx(a);
            let bb = self.byte_idx(b);
            self.value[ba..bb].to_string()
        } else {
            String::new()
        }
    }

    pub fn delete_selection(&mut self) -> bool {
        if let Some((a, b)) = self.selection_range() {
            let ba = self.byte_idx(a);
            let bb = self.byte_idx(b);
            self.value.replace_range(ba..bb, "");
            self.cursor = a;
            self.selection_anchor = None;
            self.blink_time = 0.0;
            true
        } else {
            false
        }
    }

    /// Inserts a newline safely inside multi-line editors.
    pub fn insert_newline(&mut self) {
        self.delete_selection();
        let bi = self.byte_idx(self.cursor);
        self.value.insert(bi, '\n');
        self.cursor += 1;
        self.blink_time = 0.0;
    }

    pub fn insert_str(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let filtered: String = text
            .chars()
            .filter(|c| !c.is_control() || *c == ' ')
            .collect();
        if filtered.is_empty() {
            return;
        }
        self.delete_selection();
        let bi = self.byte_idx(self.cursor);
        self.value.insert_str(bi, &filtered);
        self.cursor += filtered.chars().count();
        self.selection_anchor = None;
        self.blink_time = 0.0;
    }

    pub fn backspace(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.cursor > 0 {
            let start = self.byte_idx(self.cursor - 1);
            let end = self.byte_idx(self.cursor);
            self.value.replace_range(start..end, "");
            self.cursor -= 1;
            self.blink_time = 0.0;
        }
    }

    pub fn delete_forward(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.cursor < self.char_len() {
            let start = self.byte_idx(self.cursor);
            let end = self.byte_idx(self.cursor + 1);
            self.value.replace_range(start..end, "");
            self.blink_time = 0.0;
        }
    }

    pub fn move_left(&mut self, extend: bool) {
        if extend && self.selection_anchor.is_none() {
            self.selection_anchor = Some(self.cursor);
        } else if !extend {
            if let Some((a, _)) = self.selection_range() {
                self.cursor = a;
                self.selection_anchor = None;
                self.blink_time = 0.0;
                return;
            }
            self.selection_anchor = None;
        }
        self.cursor = self.cursor.saturating_sub(1);
        self.blink_time = 0.0;
    }

    pub fn move_right(&mut self, extend: bool) {
        if extend && self.selection_anchor.is_none() {
            self.selection_anchor = Some(self.cursor);
        } else if !extend {
            if let Some((_, b)) = self.selection_range() {
                self.cursor = b;
                self.selection_anchor = None;
                self.blink_time = 0.0;
                return;
            }
            self.selection_anchor = None;
        }
        self.cursor = (self.cursor + 1).min(self.char_len());
        self.blink_time = 0.0;
    }

    pub fn move_home(&mut self, extend: bool) {
        if extend && self.selection_anchor.is_none() {
            self.selection_anchor = Some(self.cursor);
        } else if !extend {
            self.selection_anchor = None;
        }
        self.cursor = 0;
        self.blink_time = 0.0;
    }

    pub fn move_end(&mut self, extend: bool) {
        if extend && self.selection_anchor.is_none() {
            self.selection_anchor = Some(self.cursor);
        } else if !extend {
            self.selection_anchor = None;
        }
        self.cursor = self.char_len();
        self.blink_time = 0.0;
    }

    /// Moves cursor up one line in multi-line text while preserving column offset.
    pub fn move_up(&mut self, extend: bool) {
        if extend && self.selection_anchor.is_none() {
            self.selection_anchor = Some(self.cursor);
        } else if !extend {
            self.selection_anchor = None;
        }
        let chars: Vec<char> = self.value.chars().collect();
        let cur = self.cursor.min(chars.len());
        let line_start = chars[..cur].iter().rposition(|&c| c == '\n').map(|i| i + 1).unwrap_or(0);
        if line_start == 0 {
            self.cursor = 0;
        } else {
            let col = cur - line_start;
            let prev_end = line_start - 1;
            let prev_start = chars[..prev_end].iter().rposition(|&c| c == '\n').map(|i| i + 1).unwrap_or(0);
            self.cursor = (prev_start + col).min(prev_end);
        }
        self.blink_time = 0.0;
    }

    /// Moves cursor down one line in multi-line text while preserving column offset.
    pub fn move_down(&mut self, extend: bool) {
        if extend && self.selection_anchor.is_none() {
            self.selection_anchor = Some(self.cursor);
        } else if !extend {
            self.selection_anchor = None;
        }
        let chars: Vec<char> = self.value.chars().collect();
        let cur = self.cursor.min(chars.len());
        let line_start = chars[..cur].iter().rposition(|&c| c == '\n').map(|i| i + 1).unwrap_or(0);
        let col = cur - line_start;
        if let Some(rel_nl) = chars[cur..].iter().position(|&c| c == '\n') {
            let next_start = cur + rel_nl + 1;
            let next_end = chars[next_start..]
                .iter()
                .position(|&c| c == '\n')
                .map(|r| next_start + r)
                .unwrap_or(chars.len());
            self.cursor = (next_start + col).min(next_end);
        } else {
            self.cursor = chars.len();
        }
        self.blink_time = 0.0;
    }

    /// Estimates password strength in `0.0..=1.0` based on length & character variety.
    pub fn password_strength(&self) -> f32 {
        let len = self.char_len();
        if len == 0 {
            return 0.0;
        }
        let has_lower = self.value.chars().any(|c| c.is_ascii_lowercase());
        let has_upper = self.value.chars().any(|c| c.is_ascii_uppercase());
        let has_digit = self.value.chars().any(|c| c.is_ascii_digit());
        let has_sym = self.value.chars().any(|c| !c.is_alphanumeric());
        let variety = (has_lower as u8 + has_upper as u8 + has_digit as u8 + has_sym as u8) as f32 / 4.0;
        let len_score = (len as f32 / 12.0).clamp(0.0, 1.0);
        (0.55 * len_score + 0.45 * variety).clamp(0.0, 1.0)
    }

    pub fn select_all(&mut self) {
        self.selection_anchor = Some(0);
        self.cursor = self.char_len();
        self.blink_time = 0.0;
    }

    pub fn clear(&mut self) {
        self.value.clear();
        self.ime_composition.clear();
        self.cursor = 0;
        self.selection_anchor = None;
        self.blink_time = 0.0;
    }

    pub fn step(&mut self, dt: f32) {
        self.blink_time = (self.blink_time + dt) % 1.06;
    }

    #[inline]
    pub fn caret_visible(&self) -> bool {
        self.blink_time < 0.56
    }

    pub fn set_ime_composition(&mut self, preedit: String, cursor_chars: usize) {
        self.ime_cursor = cursor_chars.min(preedit.chars().count());
        self.ime_composition = preedit;
        self.blink_time = 0.0;
    }

    pub fn commit_ime_result(&mut self, result: &str) {
        self.ime_composition.clear();
        self.ime_cursor = 0;
        self.insert_str(result);
    }

    pub fn clear_ime(&mut self) {
        self.ime_composition.clear();
        self.ime_cursor = 0;
    }

    /// Returns the visual text (with masking for secure fields) plus the caret char index inside it.
    pub fn render_string(&self) -> (String, usize, usize, usize) {
        let masked = self.secure && !self.revealed;
        let before: String = if masked {
            "•".repeat(self.cursor)
        } else {
            self.value.chars().take(self.cursor).collect()
        };
        let after: String = if masked {
            "•".repeat(self.char_len().saturating_sub(self.cursor))
        } else {
            self.value.chars().skip(self.cursor).collect()
        };
        let comp_start = before.chars().count();
        let comp_len = self.ime_composition.chars().count();
        let caret = comp_start + self.ime_cursor.min(comp_len);
        let full = format!("{}{}{}", before, self.ime_composition, after);
        (full, caret, comp_start, comp_start + comp_len)
    }

    /// Copies the active selection to the Windows clipboard (`CF_UNICODETEXT`).
    pub fn copy_to_clipboard(&self, hwnd: HWND) {
        let text = self.selected_text();
        if text.is_empty() {
            return;
        }
        let mut utf16: Vec<u16> = text.encode_utf16().collect();
        utf16.push(0);
        unsafe {
            if OpenClipboard(Some(hwnd)).is_err() {
                return;
            }
            let _ = EmptyClipboard();
            let byte_len = utf16.len() * std::mem::size_of::<u16>();
            if let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, byte_len) {
                let ptr = GlobalLock(hmem) as *mut u16;
                if !ptr.is_null() {
                    std::ptr::copy_nonoverlapping(utf16.as_ptr(), ptr, utf16.len());
                    let _ = GlobalUnlock(hmem);
                    let _ = SetClipboardData(CF_UNICODETEXT_FMT, Some(HANDLE(hmem.0)));
                }
            }
            let _ = CloseClipboard();
        }
    }

    pub fn cut_to_clipboard(&mut self, hwnd: HWND) {
        if self.selection_range().is_some() {
            self.copy_to_clipboard(hwnd);
            self.delete_selection();
        }
    }

    pub fn paste_from_clipboard(&mut self, hwnd: HWND) {
        unsafe {
            if OpenClipboard(Some(hwnd)).is_err() {
                return;
            }
            if let Ok(h) = GetClipboardData(CF_UNICODETEXT_FMT) {
                let hglob = windows::Win32::Foundation::HGLOBAL(h.0);
                let ptr = GlobalLock(hglob) as *const u16;
                if !ptr.is_null() {
                    let mut len = 0;
                    while *ptr.add(len) != 0 && len < 4096 {
                        len += 1;
                    }
                    let slice = std::slice::from_raw_parts(ptr, len);
                    let text = String::from_utf16_lossy(slice);
                    let _ = GlobalUnlock(hglob);
                    self.insert_str(&text);
                }
            }
            let _ = CloseClipboard();
        }
    }

    /// Moves the Win32 cursor to match a logical click point inside the text box.
    pub fn hit_test_click(&mut self, engine: &GlassEngine, text_rect: Rect, px: f32, font_size: f32) {
        let masked = self.secure && !self.revealed;
        let display = if masked {
            "•".repeat(self.char_len())
        } else {
            self.value.clone()
        };
        if display.is_empty() {
            self.cursor = 0;
            self.selection_anchor = None;
            return;
        }
        let Ok(layout) = engine.text_layout(&display, font_size, DWRITE_FONT_WEIGHT_NORMAL, 4096.0, text_rect.h) else {
            return;
        };
        let mut trailing = windows::core::BOOL(0);
        let mut inside = windows::core::BOOL(0);
        let mut metrics = DWRITE_HIT_TEST_METRICS::default();
        let local_x = (px - text_rect.x).max(0.0);
        if unsafe { layout.HitTestPoint(local_x, text_rect.h * 0.5, &mut trailing, &mut inside, &mut metrics) }.is_ok() {
            let utf16_idx = metrics.textPosition + if trailing.as_bool() { 1 } else { 0 };
            // Convert UTF-16 offset to char index safely.
            let mut u16_acc = 0u32;
            let mut ci = 0usize;
            for ch in display.chars() {
                if u16_acc >= utf16_idx {
                    break;
                }
                u16_acc += ch.len_utf16() as u32;
                ci += 1;
            }
            self.cursor = ci.min(self.char_len());
            self.selection_anchor = None;
            self.blink_time = 0.0;
        }
    }
}

/// Reads the current Win32 IMM32 composition or committed result string.
pub fn read_ime_string(hwnd: HWND, gcs_flag: IME_COMPOSITION_STRING) -> Option<String> {
    unsafe {
        let himc = ImmGetContext(hwnd);
        if himc.is_invalid() {
            return None;
        }
        let bytes = ImmGetCompositionStringW(himc, gcs_flag, None, 0);
        let out = if bytes > 0 {
            let mut buf = vec![0u16; (bytes as usize) / 2];
            let read = ImmGetCompositionStringW(
                himc,
                gcs_flag,
                Some(buf.as_mut_ptr() as *mut _),
                bytes as u32,
            );
            if read > 0 {
                Some(String::from_utf16_lossy(&buf[..(read as usize) / 2]))
            } else {
                None
            }
        } else {
            None
        };
        let _ = ImmReleaseContext(hwnd, himc);
        out
    }
}

/// Queries the IMM32 cursor offset (UTF-16 units) inside the active composition string.
pub fn read_ime_cursor(hwnd: HWND) -> usize {
    unsafe {
        let himc = ImmGetContext(hwnd);
        if himc.is_invalid() {
            return 0;
        }
        let pos = ImmGetCompositionStringW(himc, GCS_CURSORPOS, None, 0);
        let _ = ImmReleaseContext(hwnd, himc);
        pos.max(0) as usize
    }
}

/// Convenience wrappers for `GCS_COMPSTR` and `GCS_RESULTSTR`.
pub fn read_ime_comp_str(hwnd: HWND) -> String {
    read_ime_string(hwnd, GCS_COMPSTR).unwrap_or_default()
}
pub fn read_ime_result_str(hwnd: HWND) -> Option<String> {
    read_ime_string(hwnd, GCS_RESULTSTR)
}

/// Positions the native Windows IME composition & candidate window precisely below the active caret.
pub fn position_ime_candidate(hwnd: HWND, caret_x_dp: f32, caret_y_dp: f32, dpi_scale: f32) {
    let px = (caret_x_dp * dpi_scale).round() as i32;
    let py = (caret_y_dp * dpi_scale).round() as i32;
    let line_h = (22.0 * dpi_scale).round() as i32;
    unsafe {
        let himc = ImmGetContext(hwnd);
        if himc.is_invalid() {
            return;
        }
        let comp = COMPOSITIONFORM {
            dwStyle: CFS_POINT,
            ptCurrentPos: POINT { x: px, y: py },
            rcArea: RECT::default(),
        };
        let _ = ImmSetCompositionWindow(himc, &comp);
        let cand = CANDIDATEFORM {
            dwIndex: 0,
            dwStyle: CFS_EXCLUDE,
            ptCurrentPos: POINT { x: px, y: py + line_h },
            rcArea: RECT {
                left: px,
                top: py,
                right: px + 4,
                bottom: py + line_h,
            },
        };
        let _ = ImmSetCandidateWindow(himc, &cand);
        let _ = ImmReleaseContext(hwnd, himc);
    }
}

fn measure_caret_x(engine: &GlassEngine, full: &str, char_idx: usize, font_size: f32, max_h: f32) -> f32 {
    if char_idx == 0 || full.is_empty() {
        return 0.0;
    }
    let prefix: String = full.chars().take(char_idx).collect();
    if let Ok(layout) = engine.text_layout(&prefix, font_size, DWRITE_FONT_WEIGHT_NORMAL, 4096.0, max_h) {
        let mut metrics = windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_METRICS::default();
        if unsafe { layout.GetMetrics(&mut metrics) }.is_ok() {
            return metrics.widthIncludingTrailingWhitespace;
        }
    }
    0.0
}

#[allow(clippy::too_many_arguments)]
fn draw_input_interior(
    engine: &GlassEngine,
    ctx: &GlassContext,
    text_rect: Rect,
    state: &mut TextInputState,
    placeholder: &str,
    font_size: f32,
    focused: bool,
) {
    let (full, caret_idx, comp_start, comp_end) = state.render_string();
    if full.is_empty() {
        draw_text(
            engine,
            placeholder,
            text_rect,
            font_size,
            DWRITE_FONT_WEIGHT_NORMAL,
            ctx.txt_secondary().with_alpha(0.75),
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            false,
        );
        state.last_caret_dp = (text_rect.x, text_rect.y + 4.0);
        if focused && state.caret_visible() {
            fill_rect(engine, Rect::new(text_rect.x, text_rect.center_y() - 8.0, 1.5, 16.0), ctx.accent);
        }
        return;
    }

    // Selection highlight background
    if focused {
        if let Some((a, b)) = state.selection_range() {
            let x0 = measure_caret_x(engine, &full, a, font_size, text_rect.h);
            let x1 = measure_caret_x(engine, &full, b, font_size, text_rect.h);
            let sr = Rect::new(text_rect.x + x0, text_rect.center_y() - 9.0, (x1 - x0).max(2.0), 18.0);
            fill_rrect(engine, sr, 4.0, ctx.accent.with_alpha(if ctx.is_dark { 0.36 } else { 0.22 }));
        }
    }

    draw_text(
        engine,
        &full,
        text_rect,
        font_size,
        DWRITE_FONT_WEIGHT_NORMAL,
        ctx.txt_primary(),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );

    // Subtle accent underline beneath active Chinese/CJK IME preedit string
    if comp_end > comp_start {
        let cx0 = measure_caret_x(engine, &full, comp_start, font_size, text_rect.h);
        let cx1 = measure_caret_x(engine, &full, comp_end, font_size, text_rect.h);
        fill_rect(
            engine,
            Rect::new(text_rect.x + cx0, text_rect.center_y() + 8.0, (cx1 - cx0).max(4.0), 1.5),
            ctx.accent,
        );
    }

    let caret_x = text_rect.x + measure_caret_x(engine, &full, caret_idx, font_size, text_rect.h);
    let clamped_x = caret_x.min(text_rect.right());
    state.last_caret_dp = (clamped_x, text_rect.y + 4.0);
    if focused && state.caret_visible() {
        if let Ok(b) = engine.brush(ctx.accent) {
            unsafe {
                engine.d2d_dc.DrawLine(
                    Vector2 { X: clamped_x, Y: text_rect.center_y() - 8.5 },
                    Vector2 { X: clamped_x, Y: text_rect.center_y() + 8.5 },
                    &b,
                    1.6,
                    None,
                );
            }
        }
    }
}

pub struct GlassTextField;

impl GlassTextField {
    /// Clean SwiftUI 27 text field with subtle monochrome surface & crisp accent focus ring.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        state: &mut TextInputState,
        placeholder: &str,
        focused: bool,
        hovered: bool,
    ) {
        let radius = 10.0;
        let bg = if ctx.is_dark {
            if focused { ColorF::rgba(1.0, 1.0, 1.0, 0.08) } else { ColorF::rgba(1.0, 1.0, 1.0, 0.05) }
        } else if focused {
            ColorF::WHITE
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.032)
        };
        let border = if focused {
            ctx.accent
        } else if hovered {
            ctx.txt_secondary().with_alpha(0.35)
        } else {
            ctx.card_border()
        };

        engine.begin_d2d(None, None);
        if focused {
            stroke_rrect(engine, Rect::new(rect.x - 2.0, rect.y - 2.0, rect.w + 4.0, rect.h + 4.0), radius + 2.0, ctx.accent.with_alpha(0.18), 2.5);
        }
        fill_rrect(engine, rect, radius, bg);
        stroke_rrect(engine, rect, radius, border, if focused { 1.4 } else { 1.0 });
        let text_rect = Rect::new(rect.x + 12.0, rect.y, (rect.w - 24.0).max(16.0), rect.h);
        draw_input_interior(engine, ctx, text_rect, state, placeholder, 12.0, focused);
        engine.end_d2d();
    }

    /// Text field with inline validation error border & helper caption beneath `rect`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_validated(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        state: &mut TextInputState,
        placeholder: &str,
        focused: bool,
        hovered: bool,
        error: Option<&str>,
    ) {
        Self::draw(engine, ctx, rect, state, placeholder, focused, hovered);
        if let Some(msg) = error {
            let err_col = ColorF::from_hex(0xEF4444);
            engine.begin_d2d(None, None);
            stroke_rrect(engine, rect, 10.0, err_col.with_alpha(0.85), 1.3);
            draw_text(
                engine,
                msg,
                Rect::new(rect.x + 4.0, rect.bottom() + 2.0, rect.w - 8.0, 14.0),
                9.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                err_col,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            );
            engine.end_d2d();
        }
    }
}

pub struct GlassSearchField;

impl GlassSearchField {
    /// Capsule glass search field with leading magnifying glass & trailing clear button.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        state: &mut TextInputState,
        placeholder: &str,
        focused: bool,
    ) -> Rect {
        let r_clear = Rect::new(rect.right() - 28.0, rect.center_y() - 10.0, 20.0, 20.0);
        let input_glass = ctx.theme.glass_for_role(GlassSurfaceRole::InputGlass, ctx.is_dark);
        let rad = ctx.corner_radius(GlassSurfaceRole::InputGlass, rect).min(rect.h * 0.5);
        engine.draw_glass_dp(
            ctx.backdrop,
            rect,
            rad,
            &input_glass,
            ctx.is_dark,
            ctx.appears_active,
            true,
            (0.0, 0.0),
            None,
        );
        engine.begin_d2d(None, None);
        if focused {
            stroke_rrect(engine, rect, rad, ctx.accent.with_alpha(0.75), 1.3);
        }
        let icon_col = if focused { ctx.accent } else { ctx.txt_secondary() };
        if let Ok(b) = engine.brush(icon_col) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Search, rect.x + 18.0, rect.center_y(), 13.5, 1.75, &b);
        }
        let has_text = !state.value.is_empty() || !state.ime_composition.is_empty();
        let right_pad = if has_text { 34.0 } else { 14.0 };
        let text_rect = Rect::new(rect.x + 34.0, rect.y, (rect.w - 34.0 - right_pad).max(16.0), rect.h);
        draw_input_interior(engine, ctx, text_rect, state, placeholder, 12.0, focused);

        if has_text {
            fill_rrect(engine, r_clear, 10.0, if ctx.is_dark { ColorF::rgba(1.0, 1.0, 1.0, 0.14) } else { ColorF::rgba(0.0, 0.0, 0.0, 0.09) });
            if let Ok(cb) = engine.brush(ctx.txt_primary()) {
                draw_icon(&engine.d2d_dc, &engine.d2d_factory, Icon::Close, r_clear.center_x(), r_clear.center_y(), 8.0, 1.6, &cb);
            }
        }
        engine.end_d2d();
        r_clear
    }
}

pub struct GlassSecureField;

impl GlassSecureField {
    /// Masked password input with trailing `Eye` / `EyeOff` reveal toggle; returns the eye hit rect.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        state: &mut TextInputState,
        placeholder: &str,
        focused: bool,
        hovered: bool,
    ) -> Rect {
        state.secure = true;
        let radius = 10.0;
        let bg = if ctx.is_dark {
            if focused { ColorF::rgba(1.0, 1.0, 1.0, 0.08) } else { ColorF::rgba(1.0, 1.0, 1.0, 0.05) }
        } else if focused {
            ColorF::WHITE
        } else {
            ColorF::rgba(0.0, 0.0, 0.0, 0.032)
        };
        let border = if focused {
            ctx.accent
        } else if hovered {
            ctx.txt_secondary().with_alpha(0.35)
        } else {
            ctx.card_border()
        };
        let eye_rect = Rect::new(rect.right() - 32.0, rect.y + 4.0, 26.0, rect.h - 8.0);

        engine.begin_d2d(None, None);
        if focused {
            stroke_rrect(engine, Rect::new(rect.x - 2.0, rect.y - 2.0, rect.w + 4.0, rect.h + 4.0), radius + 2.0, ctx.accent.with_alpha(0.18), 2.5);
        }
        fill_rrect(engine, rect, radius, bg);
        stroke_rrect(engine, rect, radius, border, if focused { 1.4 } else { 1.0 });
        let text_rect = Rect::new(rect.x + 12.0, rect.y, (rect.w - 48.0).max(16.0), rect.h);
        draw_input_interior(engine, ctx, text_rect, state, placeholder, 12.0, focused);

        let eye_icon = if state.revealed { Icon::EyeOff } else { Icon::Eye };
        let eye_col = if state.revealed { ctx.accent } else { ctx.txt_secondary() };
        if let Ok(eb) = engine.brush(eye_col) {
            draw_icon(&engine.d2d_dc, &engine.d2d_factory, eye_icon, eye_rect.center_x(), eye_rect.center_y(), 14.0, 1.55, &eb);
        }
        engine.end_d2d();
        eye_rect
    }

    /// Masked password field accompanied by a semantic strength bar beneath `rect`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_with_strength(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        state: &mut TextInputState,
        placeholder: &str,
        focused: bool,
        hovered: bool,
    ) -> Rect {
        let eye = Self::draw(engine, ctx, rect, state, placeholder, focused, hovered);
        let s = state.password_strength();
        if s > 0.001 {
            let col = if s < 0.4 {
                ColorF::from_hex(0xEF4444)
            } else if s < 0.72 {
                ColorF::from_hex(0xF59E0B)
            } else {
                ColorF::from_hex(0x22C55E)
            };
            let track = Rect::new(rect.x + 2.0, rect.bottom() + 4.0, rect.w - 4.0, 3.0);
            engine.begin_d2d(None, None);
            fill_rrect(engine, track, 1.5, ctx.subtle_fill());
            fill_rrect(engine, Rect::new(track.x, track.y, (track.w * s).max(4.0), track.h), 1.5, col);
            engine.end_d2d();
        }
        eye
    }
}

/// Optional tiny helper badge showing IME composition readiness.
pub fn draw_input_label(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, text: &str) {
    engine.begin_d2d(None, None);
    draw_text(engine, text, rect, 11.0, DWRITE_FONT_WEIGHT_MEDIUM, ctx.txt_secondary(), DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, false);
    engine.end_d2d();
}
