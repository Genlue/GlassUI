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
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_BACK, VK_DELETE, VK_DOWN, VK_END, VK_HOME, VK_LEFT, VK_RETURN, VK_RIGHT, VK_UP,
};
use windows_numerics::Vector2;

use crate::primitives::{
    draw_icon, draw_text, fill_rect, fill_rrect, stroke_rrect, GlassContext, Icon,
};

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
    /// Horizontal text scroll offset (dp) applied when the text is wider than the text box
    /// (single-line fields, incl. `GlassSearchField`); `0.0` = not scrolled. Painted text,
    /// selection, preedit underline and caret are shifted left by this offset and clipped to
    /// the text box; the leading glyph / clear button stay put.
    pub h_scroll: f32,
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
            h_scroll: 0.0,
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
        let line_start = chars[..cur]
            .iter()
            .rposition(|&c| c == '\n')
            .map(|i| i + 1)
            .unwrap_or(0);
        if line_start == 0 {
            self.cursor = 0;
        } else {
            let col = cur - line_start;
            let prev_end = line_start - 1;
            let prev_start = chars[..prev_end]
                .iter()
                .rposition(|&c| c == '\n')
                .map(|i| i + 1)
                .unwrap_or(0);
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
        let line_start = chars[..cur]
            .iter()
            .rposition(|&c| c == '\n')
            .map(|i| i + 1)
            .unwrap_or(0);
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
        let variety =
            (has_lower as u8 + has_upper as u8 + has_digit as u8 + has_sym as u8) as f32 / 4.0;
        let len_score = (len as f32 / 12.0).clamp(0.0, 1.0);
        (0.55 * len_score + 0.45 * variety).clamp(0.0, 1.0)
    }

    pub fn select_all(&mut self) {
        self.selection_anchor = Some(0);
        self.cursor = self.char_len();
        self.blink_time = 0.0;
    }

    /// Selects the word around char index `char_idx` (double-click): sets
    /// `selection_anchor` = word start and `cursor` = word end. Returns the selected
    /// `(start, end)` char range (a single non-word char when none applies).
    pub fn select_word_at(&mut self, char_idx: usize) -> (usize, usize) {
        let (a, b) = word_range_at(&self.value, char_idx);
        self.selection_anchor = Some(a);
        self.cursor = b;
        self.blink_time = 0.0;
        (a, b)
    }

    pub fn clear(&mut self) {
        self.value.clear();
        self.ime_composition.clear();
        self.cursor = 0;
        self.selection_anchor = None;
        self.blink_time = 0.0;
    }

    pub fn step(&mut self, dt: f32) {
        let _ = self.step_changed(dt);
    }

    /// Advances caret blink time and returns `true` only when `caret_visible()` flips state,
    /// allowing hosts to skip redundant full-frame redraws between blinks.
    pub fn step_changed(&mut self, dt: f32) -> bool {
        let before = self.caret_visible();
        self.blink_time = (self.blink_time + dt) % 1.06;
        self.caret_visible() != before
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
    pub fn hit_test_click(
        &mut self,
        engine: &GlassEngine,
        text_rect: Rect,
        px: f32,
        font_size: f32,
    ) {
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
        let Ok(layout) = engine.text_layout(
            &display,
            font_size,
            DWRITE_FONT_WEIGHT_NORMAL,
            4096.0,
            text_rect.h,
        ) else {
            return;
        };
        let mut trailing = windows::core::BOOL(0);
        let mut inside = windows::core::BOOL(0);
        let mut metrics = DWRITE_HIT_TEST_METRICS::default();
        let local_x = (px - text_rect.x).max(0.0);
        if unsafe {
            layout.HitTestPoint(
                local_x,
                text_rect.h * 0.5,
                &mut trailing,
                &mut inside,
                &mut metrics,
            )
        }
        .is_ok()
        {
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

/// Horizontal scroll offset (dp) for a single-line text box `box_w` wide whose caret sits
/// at `caret_x` (dp from the text-box left edge) in text of total width `text_w`, given the
/// current offset `current` (pure; shared by single-line fields and `search_field`).
///
/// - Keeps the caret inside the box with a 2dp margin at the right edge and at the left
///   edge (`caret_x - off >= 0`).
/// - Never scrolls past the end of the text (`off <= text_w - box_w`) and never negative.
/// - Text that fits yields `0.0`.
pub fn h_scroll_to_keep_caret(current: f32, caret_x: f32, text_w: f32, box_w: f32) -> f32 {
    let box_w = box_w.max(0.0);
    let mut off = if current.is_finite() { current.max(0.0) } else { 0.0 };
    if caret_x - off > box_w - 2.0 {
        off = caret_x - box_w + 2.0;
    }
    if caret_x < off {
        off = caret_x;
    }
    off.min((text_w - box_w).max(0.0)).max(0.0)
}

/// Maps a selection range `(a, b)` given in committed `value` char indices to indices in
/// the display string (`value` with an IME preedit of `preedit_len` chars inserted at
/// `cursor`). Indices after the insertion point shift right by `preedit_len`; indices at or
/// before it stay put. Both ends are clamped to `value_len + preedit_len` and returned in
/// ascending order. With `preedit_len == 0` this is the identity (clamped).
///
/// This keeps selection highlight rectangles aligned with rendered glyphs while composing:
/// a selection after the caret is shifted past the preedit instead of highlighting the
/// preedit / following text one glyph early, and nothing can run past the display end.
pub fn map_selection_over_preedit(
    sel: (usize, usize),
    cursor: usize,
    preedit_len: usize,
    value_len: usize,
) -> (usize, usize) {
    let total = value_len + preedit_len;
    let map = |i: usize| -> usize {
        let i = i.min(value_len);
        let m = if i <= cursor { i } else { i + preedit_len };
        m.min(total)
    };
    let (a, b) = (map(sel.0), map(sel.1));
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

/// CJK ideograph / kana / hangul: each character is its own word for double-click
/// selection, and it never merges with an adjacent Latin / digit run.
fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3040..=0x30FF       // Hiragana / Katakana
            | 0x3400..=0x4DBF // CJK Extension A
            | 0x4E00..=0x9FFF // CJK Unified Ideographs
            | 0xAC00..=0xD7AF // Hangul syllables
            | 0xF900..=0xFAFF // CJK Compatibility Ideographs
            | 0x20000..=0x2FA1F // CJK Extensions B..
    )
}

fn is_connector(ch: char) -> bool {
    ch == '\'' || ch == '\u{2019}' || ch == '-'
}

/// Latin / digit / underscore word character (excludes CJK).
fn is_latin_word_char(ch: char) -> bool {
    !is_cjk(ch) && (ch.is_alphanumeric() || ch == '_')
}

/// Char range `(start, end)` of the word containing / adjacent to `char_idx` (double-click
/// word selection).
///
/// Segmentation rules:
/// - CJK ideographs / kana / hangul are **one character per word** and never merge with a
///   neighbouring Latin or digit run (`中文abc` → `中文` as two one-char words, `abc`).
/// - Latin letters, digits and `_` form runs (`foo_1` → one word).
/// - Apostrophes (`'`, `’`) and hyphens (`-`) stay inside a Latin run only when they sit
///   **between** two Latin word characters (`don't`, `well-known` → one word); otherwise
///   they are a single-character word.
/// - Any other character (punctuation, whitespace, symbols) selects just itself;
///   `char_idx` past the end selects the trailing word / last character; empty text
///   yields `(0, 0)`.
pub fn word_range_at(text: &str, char_idx: usize) -> (usize, usize) {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    if n == 0 {
        return (0, 0);
    }
    let idx = char_idx.min(n - 1);
    let c = chars[idx];
    if is_cjk(c) {
        return (idx, idx + 1);
    }
    let connector_inside = is_connector(c)
        && idx > 0
        && idx + 1 < n
        && is_latin_word_char(chars[idx - 1])
        && is_latin_word_char(chars[idx + 1]);
    if !is_latin_word_char(c) && !connector_inside {
        return (idx, idx + 1);
    }
    let mut a = idx;
    while a > 0 {
        if is_latin_word_char(chars[a - 1]) {
            a -= 1;
        } else if a >= 2 && is_connector(chars[a - 1]) && is_latin_word_char(chars[a - 2]) {
            a -= 2;
        } else {
            break;
        }
    }
    let mut b = idx + 1;
    while b < n {
        if is_latin_word_char(chars[b]) {
            b += 1;
        } else if b + 1 < n && is_connector(chars[b]) && is_latin_word_char(chars[b + 1]) {
            b += 2;
        } else {
            break;
        }
    }
    (a, b)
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
            ptCurrentPos: POINT {
                x: px,
                y: py + line_h,
            },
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

fn measure_caret_x(
    engine: &GlassEngine,
    full: &str,
    char_idx: usize,
    font_size: f32,
    max_h: f32,
) -> f32 {
    if char_idx == 0 || full.is_empty() {
        return 0.0;
    }
    let prefix: String = full.chars().take(char_idx).collect();
    if let Ok(layout) =
        engine.text_layout(&prefix, font_size, DWRITE_FONT_WEIGHT_NORMAL, 4096.0, max_h)
    {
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
        state.h_scroll = 0.0;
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
            fill_rect(
                engine,
                Rect::new(text_rect.x, text_rect.center_y() - 8.0, 1.5, 16.0),
                ctx.accent,
            );
        }
        return;
    }

    // Horizontal scroll (long text): text, selection, preedit underline and caret are
    // shifted left by `scroll` and clipped to the text box; the field shell (icon, clear
    // button, placeholder) is untouched.
    let scroll = if state.h_scroll.is_finite() {
        state.h_scroll.max(0.0)
    } else {
        0.0
    };
    let clipped = scroll > 0.004;
    if clipped {
        let clip_rc = crate::primitives::d2d_rect(text_rect);
        unsafe {
            engine.d2d_dc.PushAxisAlignedClip(
                &clip_rc,
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED,
            );
        }
    }

    // Selection highlight background. While an IME preedit is composing, the selection is
    // given in committed-value indices and mapped past the inserted preedit so the
    // highlight stays aligned with the rendered glyphs (and never runs past the text).
    if focused {
        if let Some((a, b)) = state.selection_range() {
            let (sa, sb) = map_selection_over_preedit(
                (a, b),
                state.cursor,
                state.ime_composition.chars().count(),
                state.char_len(),
            );
            let x0 = measure_caret_x(engine, &full, sa, font_size, text_rect.h);
            let x1 = measure_caret_x(engine, &full, sb, font_size, text_rect.h);
            let sr = Rect::new(
                text_rect.x + x0 - scroll,
                text_rect.center_y() - 9.0,
                (x1 - x0).max(2.0),
                18.0,
            );
            fill_rrect(
                engine,
                sr,
                4.0,
                ctx.accent.with_alpha(if ctx.is_dark { 0.36 } else { 0.22 }),
            );
        }
    }

    let draw_rect = if clipped {
        Rect::new(text_rect.x - scroll, text_rect.y, 100_000.0, text_rect.h)
    } else {
        text_rect
    };
    draw_text(
        engine,
        &full,
        draw_rect,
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
            Rect::new(
                text_rect.x + cx0 - scroll,
                text_rect.center_y() + 8.0,
                (cx1 - cx0).max(4.0),
                1.5,
            ),
            ctx.accent,
        );
    }

    let caret_x =
        text_rect.x + measure_caret_x(engine, &full, caret_idx, font_size, text_rect.h) - scroll;
    let clamped_x = caret_x.clamp(text_rect.x, text_rect.right());
    state.last_caret_dp = (clamped_x, text_rect.y + 4.0);
    if focused && state.caret_visible() {
        if let Ok(b) = engine.brush(ctx.accent) {
            unsafe {
                engine.d2d_dc.DrawLine(
                    Vector2 {
                        X: clamped_x,
                        Y: text_rect.center_y() - 8.5,
                    },
                    Vector2 {
                        X: clamped_x,
                        Y: text_rect.center_y() + 8.5,
                    },
                    &b,
                    1.6,
                    None,
                );
            }
        }
    }
    if clipped {
        unsafe { engine.d2d_dc.PopAxisAlignedClip() };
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
            if focused {
                ColorF::rgba(1.0, 1.0, 1.0, 0.08)
            } else {
                ColorF::rgba(1.0, 1.0, 1.0, 0.05)
            }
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
            stroke_rrect(
                engine,
                Rect::new(rect.x - 2.0, rect.y - 2.0, rect.w + 4.0, rect.h + 4.0),
                radius + 2.0,
                ctx.accent.with_alpha(0.18),
                2.5,
            );
        }
        fill_rrect(engine, rect, radius, bg);
        stroke_rrect(
            engine,
            rect,
            radius,
            border,
            if focused { 1.4 } else { 1.0 },
        );
        let text_rect = Rect::new(rect.x + 12.0, rect.y, (rect.w - 24.0).max(16.0), rect.h);
        draw_input_interior(engine, ctx, text_rect, state, placeholder, glass_core::TypeScale::callout_dp(), focused);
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

/// Font size in dp used by the search field's text interior (also the `font_size` handed to
/// [`TextInputState::hit_test_click`] for click-to-place-caret). Follows
/// [`glass_core::set_ui_scale`].
#[inline]
pub fn search_field_font_size() -> f32 {
    glass_core::TypeScale::callout_dp()
}
/// Leading inset of the text area (search glyph + gap).
const SEARCH_TEXT_LEFT: f32 = 34.0;
/// Trailing text inset while the clear button (or an IME preedit) reserves the right slot.
const SEARCH_TEXT_RIGHT_ACTIVE: f32 = 34.0;
/// Trailing text inset while no clear button is shown.
const SEARCH_TEXT_RIGHT_IDLE: f32 = 14.0;
/// Side length of the trailing clear-button hit box.
const SEARCH_CLEAR_SIZE: f32 = 20.0;
/// Distance from the field's right edge to the clear-button hit box's right edge.
const SEARCH_CLEAR_INSET: f32 = 28.0;

/// Geometry and hit-testing result returned by [`GlassSearchField::draw_frame`].
///
/// Build the same geometry in `layout()` without drawing via [`SearchFieldFrame::layout`]
/// (chain [`SearchFieldFrame::with_state`] so `clear_enabled` matches the live text) or
/// [`GlassSearchField::frame`] / [`GlassSearchField::frame_for`]. `draw_inner` uses the very
/// same [`SearchFieldFrame::clear_rect`] / [`SearchFieldFrame::text_rect`] pure functions, so
/// hit rects and painted rects never drift apart. Text-interior geometry is exposed through
/// [`SearchFieldFrame::content_rect`] (preferred; [`SearchFieldFrame::text`] is its legacy
/// alias) and [`SearchFieldFrame::font_size`] (methods, keeping the historical three-field
/// layout source-compatible).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SearchFieldFrame {
    /// Full field rect (the glass capsule).
    pub field: Rect,
    /// Trailing clear-button hit rect. The geometry is always reported, even while the button
    /// is disabled, so hosts can lay out hit routing without extra branches.
    pub clear: Rect,
    /// `true` only when the clear button is active, i.e. [`TextInputState::value`] is non-empty.
    /// An in-progress IME preedit with an empty committed value leaves this `false`.
    pub clear_enabled: bool,
}

impl SearchFieldFrame {
    /// Pure layout for an idle field (`clear_enabled = false`) without drawing.
    ///
    /// Chain [`Self::with_state`] (or use [`GlassSearchField::frame_for`]) to reflect the
    /// live text value. `field`, `clear` and `clear_enabled` keep the historical three-field
    /// layout so existing struct literals and pattern matches stay source-compatible; the
    /// text-interior geometry is available through [`Self::content_rect`] (or its legacy
    /// [`Self::text`] alias) / [`Self::font_size`].
    pub fn layout(rect: Rect) -> Self {
        Self {
            field: rect,
            clear: Self::clear_rect(rect),
            clear_enabled: false,
        }
    }

    /// Refreshes `clear_enabled` from the live input state without drawing
    /// (`!state.value.is_empty()`), so it always matches what the next `draw_frame` reports.
    pub fn with_state(mut self, state: &TextInputState) -> Self {
        self.clear_enabled = !state.value.is_empty();
        self
    }

    /// Trailing clear-button hit rect for `rect` (pure).
    pub fn clear_rect(rect: Rect) -> Rect {
        Rect::new(
            rect.right() - SEARCH_CLEAR_INSET,
            rect.center_y() - SEARCH_CLEAR_SIZE * 0.5,
            SEARCH_CLEAR_SIZE,
            SEARCH_CLEAR_SIZE,
        )
    }

    /// Alias of [`Self::content_rect`], kept for backwards compatibility.
    ///
    /// `text()` returns the text-interior `Rect`, **not** the field's text content; new code
    /// should call [`Self::content_rect`]. Pass the rect together with [`Self::font_size`] to
    /// [`TextInputState::hit_test_click`] to place the caret where the user clicked. Uses the
    /// clear-button state: while an IME preedit is active with an empty committed value the
    /// painted text rect keeps the same `x`/`y`/`h` and only trims its width; caret placement
    /// only depends on `x` and `h`, so this rect is exact for hit testing. For the exact
    /// painted width use [`Self::text_rect`]`(field, clear_enabled, has_preedit)`.
    pub fn text(&self) -> Rect {
        self.content_rect()
    }

    /// Text-interior rect (after the leading glyph, before the trailing clear / IME slot).
    ///
    /// This is geometry ("content area" of the field), not the text string; prefer it over
    /// the legacy [`Self::text`] alias. Pass it together with [`Self::font_size`] to
    /// [`TextInputState::hit_test_click`] to place the caret where the user clicked. Uses the
    /// clear-button state: while an IME preedit is active with an empty committed value the
    /// painted text rect keeps the same `x`/`y`/`h` and only trims its width; caret placement
    /// only depends on `x` and `h`, so this rect is exact for hit testing. For the exact
    /// painted width use [`Self::text_rect`]`(field, clear_enabled, has_preedit)`.
    pub fn content_rect(&self) -> Rect {
        Self::text_rect(self.field, self.clear_enabled, false)
    }

    /// Font size in dp of the text interior ([`search_field_font_size`] = 13.5 at the
    /// default UI scale).
    pub fn font_size(&self) -> f32 {
        search_field_font_size()
    }

    /// The single text-interior formula shared by [`Self::content_rect`] (and its [`Self::text`]
    /// alias) and `draw_inner` (pure).
    ///
    /// `text = (x + 34, y, max(w - 34 - right_pad, 16), h)` where `right_pad` is 34 while the
    /// clear button or an IME preedit reserves the trailing slot, otherwise 14.
    pub fn text_rect(rect: Rect, clear_enabled: bool, has_preedit: bool) -> Rect {
        let right_pad = if clear_enabled || has_preedit {
            SEARCH_TEXT_RIGHT_ACTIVE
        } else {
            SEARCH_TEXT_RIGHT_IDLE
        };
        Rect::new(
            rect.x + SEARCH_TEXT_LEFT,
            rect.y,
            (rect.w - SEARCH_TEXT_LEFT - right_pad).max(16.0),
            rect.h,
        )
    }

    /// Routes a pointer click at `(px, py)` to the clear button.
    ///
    /// Returns `true` and resets the committed value, cursor, selection and IME preedit (via
    /// [`TextInputState::clear`]) only when [`Self::clear_enabled`] is `true`, `state.value` is
    /// still non-empty, and the point is inside [`Self::clear`]. The live `state.value` check
    /// keeps a stale frame harmless (for example a second click before the next frame is drawn).
    /// Returns `false` and leaves `state` untouched otherwise.
    pub fn handle_clear_click(&self, state: &mut TextInputState, px: f32, py: f32) -> bool {
        if !self.clear_enabled || state.value.is_empty() || !self.clear.contains(px, py) {
            return false;
        }
        state.clear();
        true
    }
}

pub struct GlassSearchField;

impl GlassSearchField {
    /// Shared renderer behind [`Self::draw`] and [`Self::draw_frame`].
    #[allow(clippy::too_many_arguments)]
    fn draw_inner(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        state: &mut TextInputState,
        placeholder: &str,
        focused: bool,
        hovered: bool,
    ) -> SearchFieldFrame {
        let clear_enabled = !state.value.is_empty();
        // Keep the trailing gap while an IME preedit is active even though the clear button
        // itself is only enabled for committed text (`state.value`). Hit rects and painted
        // rects both come from `SearchFieldFrame::clear_rect` / `text_rect`.
        let has_preedit = !state.ime_composition.is_empty();
        let frame = SearchFieldFrame {
            field: rect,
            clear: SearchFieldFrame::clear_rect(rect),
            clear_enabled,
        };
        let text_rect = SearchFieldFrame::text_rect(rect, clear_enabled, has_preedit);
        let r_clear = frame.clear;
        let input_glass = ctx
            .theme
            .glass_for_role(GlassSurfaceRole::InputGlass, ctx.is_dark);
        let rad = ctx
            .corner_radius(GlassSurfaceRole::InputGlass, rect)
            .min(rect.h * 0.5);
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
        } else if hovered {
            stroke_rrect(engine, rect, rad, ctx.txt_secondary().with_alpha(0.24), 1.0);
        }
        let icon_col = if focused {
            ctx.accent
        } else {
            ctx.txt_secondary()
        };
        if let Ok(b) = engine.brush(icon_col) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                Icon::Search,
                rect.x + 18.0,
                rect.center_y(),
                13.5,
                1.75,
                &b,
            );
        }
        draw_input_interior(
            engine,
            ctx,
            text_rect,
            state,
            placeholder,
            frame.font_size(),
            focused,
        );

        if clear_enabled {
            let (rest_bg, hover_bg) = if ctx.is_dark {
                (
                    ColorF::rgba(1.0, 1.0, 1.0, 0.14),
                    ColorF::rgba(1.0, 1.0, 1.0, 0.22),
                )
            } else {
                (
                    ColorF::rgba(0.0, 0.0, 0.0, 0.09),
                    ColorF::rgba(0.0, 0.0, 0.0, 0.14),
                )
            };
            fill_rrect(
                engine,
                r_clear,
                10.0,
                if hovered { hover_bg } else { rest_bg },
            );
            if let Ok(cb) = engine.brush(ctx.txt_primary()) {
                draw_icon(
                    &engine.d2d_dc,
                    &engine.d2d_factory,
                    Icon::Close,
                    r_clear.center_x(),
                    r_clear.center_y(),
                    8.0,
                    1.6,
                    &cb,
                );
            }
        }
        engine.end_d2d();
        frame
    }

    /// Pure, draw-free frame for `rect` in its idle state (`clear_enabled = false`).
    ///
    /// Use it during `layout()` to obtain the `clear` hit rect and, through
    /// [`SearchFieldFrame::text`] / [`SearchFieldFrame::font_size`], the text-interior geometry
    /// before the frame is painted. Chain `.with_state(&state)` (or call
    /// [`Self::frame_for`]) so `clear_enabled` — and therefore `text()` — reflects the live
    /// text value. [`Self::draw_frame`] returns the same geometry through the same pure
    /// [`SearchFieldFrame::clear_rect`] / [`SearchFieldFrame::text_rect`] functions.
    pub fn frame(rect: Rect) -> SearchFieldFrame {
        SearchFieldFrame::layout(rect)
    }

    /// `frame(rect)` refreshed from the live input state (`!state.value.is_empty()`).
    pub fn frame_for(rect: Rect, state: &TextInputState) -> SearchFieldFrame {
        SearchFieldFrame::layout(rect).with_state(state)
    }

    /// Capsule glass search field with leading magnifying glass & trailing clear button.
    ///
    /// Kept for backward compatibility: returns the clear-button rect. Use
    /// [`Self::draw_frame`] when you also need [`SearchFieldFrame::clear_enabled`] or the
    /// [`SearchFieldFrame::handle_clear_click`] routing helper.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        state: &mut TextInputState,
        placeholder: &str,
        focused: bool,
    ) -> Rect {
        Self::draw_inner(engine, ctx, rect, state, placeholder, focused, false).clear
    }

    /// Capsule glass search field returning geometry and enabled state for clear-button routing.
    ///
    /// `clear_enabled` is `true` only while `state.value` is non-empty; the clear button is
    /// drawn only then, while [`SearchFieldFrame::clear`] always reports the trailing hit rect.
    /// `hovered` adds a subtle hover outline on the field and a stronger clear-button pill (pass
    /// `true` while the pointer is over the control). Use [`SearchFieldFrame::handle_clear_click`]
    /// to apply a click without duplicating the enabled/hit checks.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_frame(
        engine: &GlassEngine,
        ctx: &GlassContext,
        rect: Rect,
        state: &mut TextInputState,
        placeholder: &str,
        focused: bool,
        hovered: bool,
    ) -> SearchFieldFrame {
        Self::draw_inner(engine, ctx, rect, state, placeholder, focused, hovered)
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
            if focused {
                ColorF::rgba(1.0, 1.0, 1.0, 0.08)
            } else {
                ColorF::rgba(1.0, 1.0, 1.0, 0.05)
            }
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
            stroke_rrect(
                engine,
                Rect::new(rect.x - 2.0, rect.y - 2.0, rect.w + 4.0, rect.h + 4.0),
                radius + 2.0,
                ctx.accent.with_alpha(0.18),
                2.5,
            );
        }
        fill_rrect(engine, rect, radius, bg);
        stroke_rrect(
            engine,
            rect,
            radius,
            border,
            if focused { 1.4 } else { 1.0 },
        );
        let text_rect = Rect::new(rect.x + 12.0, rect.y, (rect.w - 48.0).max(16.0), rect.h);
        draw_input_interior(engine, ctx, text_rect, state, placeholder, glass_core::TypeScale::callout_dp(), focused);

        let eye_icon = if state.revealed {
            Icon::EyeOff
        } else {
            Icon::Eye
        };
        let eye_col = if state.revealed {
            ctx.accent
        } else {
            ctx.txt_secondary()
        };
        if let Ok(eb) = engine.brush(eye_col) {
            draw_icon(
                &engine.d2d_dc,
                &engine.d2d_factory,
                eye_icon,
                eye_rect.center_x(),
                eye_rect.center_y(),
                14.0,
                1.55,
                &eb,
            );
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
            fill_rrect(
                engine,
                Rect::new(track.x, track.y, (track.w * s).max(4.0), track.h),
                1.5,
                col,
            );
            engine.end_d2d();
        }
        eye
    }
}

/// Optional tiny helper badge showing IME composition readiness.
pub fn draw_input_label(engine: &GlassEngine, ctx: &GlassContext, rect: Rect, text: &str) {
    engine.begin_d2d(None, None);
    draw_text(
        engine,
        text,
        rect,
        11.0,
        DWRITE_FONT_WEIGHT_MEDIUM,
        ctx.txt_secondary(),
        DWRITE_TEXT_ALIGNMENT_LEADING,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        false,
    );
    engine.end_d2d();
}

/// Logical editing keys routed by [`InputSession`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputKey {
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Enter,
}

impl InputKey {
    /// Maps a Win32 virtual-key code (the `wParam` of `WM_KEYDOWN`) to the logical editing key
    /// routed by [`InputSession`]. Covers backspace, delete, the four arrows, home, end and
    /// return; any other virtual key (letters, function keys, modifiers, ...) returns `None` so
    /// the host keeps handling it.
    pub fn from_vk(vk: u16) -> Option<Self> {
        match vk {
            v if v == VK_BACK.0 => Some(Self::Backspace),
            v if v == VK_DELETE.0 => Some(Self::Delete),
            v if v == VK_LEFT.0 => Some(Self::Left),
            v if v == VK_RIGHT.0 => Some(Self::Right),
            v if v == VK_UP.0 => Some(Self::Up),
            v if v == VK_DOWN.0 => Some(Self::Down),
            v if v == VK_HOME.0 => Some(Self::Home),
            v if v == VK_END.0 => Some(Self::End),
            v if v == VK_RETURN.0 => Some(Self::Enter),
            _ => None,
        }
    }
}

/// Reusable keyboard + IME session controller shared by text fields.
///
/// The host window procedure forwards `WM_CHAR`, `WM_KEYDOWN`, `WM_IME_STARTCOMPOSITION`,
/// `WM_IME_COMPOSITION` and `WM_IME_ENDCOMPOSITION` here instead of reimplementing caret,
/// selection, clipboard and candidate-window plumbing in every application. Focus ids are
/// chosen by the host; the session tracks which id is active and the DPI used for positioning.
#[derive(Debug, Clone, Copy)]
pub struct InputSession {
    pub focused_id: Option<u32>,
    pub dpi_scale: f32,
    pub caret_dp: (f32, f32),
    pub composing: bool,
    last_positioned_dp: (f32, f32),
}

impl InputSession {
    pub const fn new(dpi_scale: f32) -> Self {
        Self {
            focused_id: None,
            dpi_scale: if dpi_scale > 0.0 { dpi_scale } else { 1.0 },
            caret_dp: (0.0, 0.0),
            composing: false,
            last_positioned_dp: (f32::NAN, f32::NAN),
        }
    }

    /// Changes keyboard focus; returns true when the focused id actually changed.
    pub fn set_focus(&mut self, id: Option<u32>) -> bool {
        let changed = self.focused_id != id;
        self.focused_id = id;
        if changed {
            self.composing = false;
            self.last_positioned_dp = (f32::NAN, f32::NAN);
        }
        changed
    }

    #[inline]
    pub fn has_focus(&self) -> bool {
        self.focused_id.is_some()
    }

    /// Routes a `WM_CHAR` scalar to the active state. Control characters are ignored except
    /// newline (when `multiline`) and tab (never inserted). Returns true if text changed.
    pub fn handle_char(&mut self, state: &mut TextInputState, ch: char, multiline: bool) -> bool {
        if ch == '\r' || ch == '\n' {
            if multiline {
                state.insert_newline();
                return true;
            }
            return false;
        }
        if ch.is_control() {
            return false;
        }
        let before = state.value.clone();
        state.insert_str(&ch.to_string());
        state.value != before
    }

    /// Routes a navigation/editing key (`WM_KEYDOWN`). Returns true when the key was handled
    /// and the host should suppress default processing / Tab focus traversal.
    #[allow(clippy::too_many_arguments)]
    pub fn handle_key(
        &mut self,
        state: &mut TextInputState,
        _hwnd: HWND,
        key: InputKey,
        ctrl: bool,
        shift: bool,
        multiline: bool,
    ) -> bool {
        match key {
            InputKey::Backspace => {
                state.backspace();
                true
            }
            InputKey::Delete => {
                state.delete_forward();
                true
            }
            InputKey::Left => {
                state.move_left(shift);
                true
            }
            InputKey::Right => {
                state.move_right(shift);
                true
            }
            InputKey::Up => {
                if multiline {
                    state.move_up(shift);
                } else {
                    state.move_home(shift);
                }
                true
            }
            InputKey::Down => {
                if multiline {
                    state.move_down(shift);
                } else {
                    state.move_end(shift);
                }
                true
            }
            InputKey::Home => {
                state.move_home(shift || ctrl);
                true
            }
            InputKey::End => {
                state.move_end(shift || ctrl);
                true
            }
            InputKey::Enter => {
                if multiline {
                    state.insert_newline();
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Routes a `WM_KEYDOWN` virtual-key code: maps `vk` through [`InputKey::from_vk`] and
    /// forwards to [`Self::handle_key`]. Returns `true` when the editing key was handled;
    /// unmapped virtual keys and single-line Enter return `false` so the host can keep its own
    /// shortcut / submit handling. `ctrl` is passed through for Home/End and clipboard chords
    /// remain the host's job via [`Self::handle_ctrl_key`].
    #[allow(clippy::too_many_arguments)]
    pub fn handle_vk(
        &mut self,
        state: &mut TextInputState,
        hwnd: HWND,
        vk: u16,
        ctrl: bool,
        shift: bool,
        multiline: bool,
    ) -> bool {
        match InputKey::from_vk(vk) {
            Some(key) => self.handle_key(state, hwnd, key, ctrl, shift, multiline),
            None => false,
        }
    }

    /// Routes Ctrl+letter editing shortcuts (A/C/X/V). Returns true when handled.
    pub fn handle_ctrl_key(
        &mut self,
        state: &mut TextInputState,
        hwnd: HWND,
        letter: char,
    ) -> bool {
        match letter.to_ascii_lowercase() {
            'a' => {
                state.select_all();
                true
            }
            'c' => {
                state.copy_to_clipboard(hwnd);
                true
            }
            'x' => {
                state.cut_to_clipboard(hwnd);
                true
            }
            'v' => {
                state.paste_from_clipboard(hwnd);
                true
            }
            _ => false,
        }
    }

    /// Handles `WM_IME_STARTCOMPOSITION`: keeps the active preedit state ready for updates.
    pub fn handle_ime_start(&mut self, state: &mut TextInputState, hwnd: HWND) {
        self.composing = true;
        state.clear_ime();
        self.last_positioned_dp = (f32::NAN, f32::NAN);
        let _ = self.sync_candidate(hwnd, state);
    }

    /// Handles `WM_IME_COMPOSITION` with the low 32 bits of `lParam` as `flags`
    /// (`GCS_COMPSTR | GCS_RESULTSTR`). Commits results and updates the preedit + cursor.
    pub fn handle_ime_composition(
        &mut self,
        hwnd: HWND,
        state: &mut TextInputState,
        flags: u32,
    ) -> bool {
        let mut changed = false;
        if flags & (GCS_RESULTSTR.0 as u32) != 0 {
            if let Some(result) = read_ime_result_str(hwnd) {
                if !result.is_empty() {
                    state.commit_ime_result(&result);
                    changed = true;
                }
            }
        }
        if flags & (GCS_COMPSTR.0 as u32) != 0 {
            let comp = read_ime_comp_str(hwnd);
            if comp.is_empty() {
                state.clear_ime();
            } else {
                let cursor_units = read_ime_cursor(hwnd);
                let mut units = 0usize;
                let mut chars = 0usize;
                for ch in comp.chars() {
                    if units >= cursor_units {
                        break;
                    }
                    units += ch.len_utf16();
                    chars += 1;
                }
                state.set_ime_composition(comp, chars);
            }
            changed = true;
        }
        self.composing = !state.ime_composition.is_empty();
        let _ = self.sync_candidate(hwnd, state);
        changed
    }

    /// Handles `WM_IME_ENDCOMPOSITION`. Returns true when a preedit was active.
    pub fn handle_ime_end(&mut self, state: &mut TextInputState) -> bool {
        let had = !state.ime_composition.is_empty() || self.composing;
        state.clear_ime();
        self.composing = false;
        had
    }

    /// Repositions the native IME composition/candidate window when the caret moved.
    /// Call after drawing the focused field (its draw updates `state.last_caret_dp`).
    pub fn sync_candidate(&mut self, hwnd: HWND, state: &TextInputState) -> bool {
        let caret = state.last_caret_dp;
        if (caret.0 - self.last_positioned_dp.0).abs() < 0.5
            && (caret.1 - self.last_positioned_dp.1).abs() < 0.5
        {
            return false;
        }
        self.caret_dp = caret;
        self.last_positioned_dp = caret;
        position_ime_candidate(hwnd, caret.0, caret.1, self.dpi_scale);
        true
    }
}

#[cfg(test)]
mod session_tests {
    use super::*;

    #[test]
    fn input_session_routes_chars_and_editing_keys() {
        let mut session = InputSession::new(1.5);
        let mut state = TextInputState::new("ab");
        assert!(session.set_focus(Some(7)));
        assert!(!session.set_focus(Some(7)));
        assert!(session.handle_char(&mut state, '你', false));
        assert_eq!(state.value, "ab你");
        assert!(!session.handle_char(&mut state, '\t', false));
        assert!(!session.handle_char(&mut state, '\n', false));
        assert!(session.handle_key(
            &mut state,
            HWND::default(),
            InputKey::Left,
            false,
            false,
            false
        ));
        assert!(session.handle_key(
            &mut state,
            HWND::default(),
            InputKey::Backspace,
            false,
            false,
            false
        ));
        assert_eq!(state.value, "a你");
        assert!(
            session.handle_key(
                &mut state,
                HWND::default(),
                InputKey::Enter,
                false,
                false,
                false
            ) == false
        );
        assert!(session.handle_ctrl_key(&mut state, HWND::default(), 'a'));
        assert_eq!(state.selection_range(), Some((0, state.char_len())));
        state.delete_forward();
        assert_eq!(state.value, "");
    }

    #[test]
    fn focus_change_and_ime_end_clear_composition_flag() {
        let mut session = InputSession::new(1.0);
        let mut state = TextInputState::new("x");
        state.set_ime_composition("ni".into(), 2);
        session.composing = true;
        assert!(session.handle_ime_end(&mut state));
        assert_eq!(state.ime_composition, "");
        assert!(!session.composing);
        assert!(session.set_focus(Some(1)));
        assert!(session.set_focus(None));
        assert!(!session.has_focus());
    }

    #[test]
    fn virtual_keys_map_to_editing_keys() {
        assert_eq!(InputKey::from_vk(VK_BACK.0), Some(InputKey::Backspace));
        assert_eq!(InputKey::from_vk(VK_DELETE.0), Some(InputKey::Delete));
        assert_eq!(InputKey::from_vk(VK_LEFT.0), Some(InputKey::Left));
        assert_eq!(InputKey::from_vk(VK_RIGHT.0), Some(InputKey::Right));
        assert_eq!(InputKey::from_vk(VK_UP.0), Some(InputKey::Up));
        assert_eq!(InputKey::from_vk(VK_DOWN.0), Some(InputKey::Down));
        assert_eq!(InputKey::from_vk(VK_HOME.0), Some(InputKey::Home));
        assert_eq!(InputKey::from_vk(VK_END.0), Some(InputKey::End));
        assert_eq!(InputKey::from_vk(VK_RETURN.0), Some(InputKey::Enter));
        // Letters, function keys and unknown codes stay with the host.
        assert_eq!(InputKey::from_vk(b'A' as u16), None);
        assert_eq!(InputKey::from_vk(0x70), None);
        assert_eq!(InputKey::from_vk(0xFFFF), None);
    }

    #[test]
    fn handle_vk_edits_text_and_honors_multiline() {
        let mut session = InputSession::new(1.0);
        let mut state = TextInputState::new("abc");
        let hwnd = HWND::default();

        // Enter is left to the host in single-line mode and inserts a newline in multi-line.
        assert!(!session.handle_vk(&mut state, hwnd, VK_RETURN.0, false, false, false));
        assert_eq!(state.value, "abc");
        assert!(session.handle_vk(&mut state, hwnd, VK_RETURN.0, false, false, true));
        assert_eq!(state.value, "abc\n");

        assert!(session.handle_vk(&mut state, hwnd, VK_HOME.0, false, false, true));
        assert_eq!(state.cursor, 0);
        // Shift+Right selects one character; Delete removes the selection.
        assert!(session.handle_vk(&mut state, hwnd, VK_RIGHT.0, false, true, true));
        assert_eq!(state.selection_range(), Some((0, 1)));
        assert!(session.handle_vk(&mut state, hwnd, VK_DELETE.0, false, false, true));
        assert_eq!(state.value, "bc\n");
        assert!(session.handle_vk(&mut state, hwnd, VK_END.0, false, false, true));
        assert_eq!(state.cursor, state.char_len());
        assert!(session.handle_vk(&mut state, hwnd, VK_BACK.0, false, false, true));
        assert_eq!(state.value, "bc");
        assert!(session.handle_vk(&mut state, hwnd, VK_UP.0, false, false, true));
        assert_eq!(state.cursor, 0);
        // Single-line Up/Down collapse to Home/End.
        assert!(session.handle_vk(&mut state, hwnd, VK_UP.0, false, false, false));
        assert_eq!(state.cursor, 0);
        assert!(session.handle_vk(&mut state, hwnd, VK_DOWN.0, false, false, false));
        assert_eq!(state.cursor, state.char_len());

        // Unmapped virtual keys are ignored by the session.
        assert!(!session.handle_vk(&mut state, hwnd, b'A' as u16, false, false, true));
        assert!(!session.handle_vk(&mut state, hwnd, 0x70, false, false, true));
        assert_eq!(state.value, "bc");
    }

    #[test]
    fn search_field_frame_clear_click_checks_enabled_and_clear_rect() {
        let field = Rect::new(10.0, 10.0, 220.0, 32.0);
        let clear = Rect::new(202.0, 16.0, 20.0, 20.0);
        let mut state = TextInputState::new("invoice");
        state.select_all();
        state.set_ime_composition("pre".into(), 2);

        // Disabled (empty value): a click inside the clear rect does nothing at all.
        let disabled = SearchFieldFrame {
            field,
            clear,
            clear_enabled: false,
        };
        assert!(!disabled.handle_clear_click(&mut state, 210.0, 24.0));
        assert_eq!(state.value, "invoice");
        assert_eq!(state.ime_composition, "pre");

        // Enabled but outside the clear rect: state is untouched.
        let enabled = SearchFieldFrame {
            field,
            clear,
            clear_enabled: true,
        };
        assert!(!enabled.handle_clear_click(&mut state, 100.0, 24.0));
        assert_eq!(state.value, "invoice");

        // Enabled and inside: value, cursor, selection and preedit are all reset.
        assert!(enabled.handle_clear_click(&mut state, 210.0, 24.0));
        assert_eq!(state.value, "");
        assert_eq!(state.cursor, 0);
        assert_eq!(state.selection_anchor, None);
        assert_eq!(state.ime_composition, "");
        // A second click on the now-empty field is rejected (the caller re-enables next frame).
        assert!(!enabled.handle_clear_click(&mut state, 210.0, 24.0));
    }

    #[test]
    fn search_field_frame_geometry_stays_available_when_clear_is_disabled() {
        // Even when empty, the clear hit geometry is still reported for layout/hit-testing.
        let frame = SearchFieldFrame {
            field: Rect::new(0.0, 0.0, 240.0, 30.0),
            clear: Rect::new(212.0, 5.0, 20.0, 20.0),
            clear_enabled: false,
        };
        assert_eq!(frame.field.w, 240.0);
        assert_eq!(frame.clear.right(), 232.0);
        assert!(!frame.clear_enabled);
        // Text-interior geometry is available without drawing even for a hand-built frame.
        assert_eq!(frame.text(), Rect::new(34.0, 0.0, 192.0, 30.0));
        // `content_rect()` is the preferred name; `text()` stays as its exact alias.
        assert_eq!(frame.content_rect(), Rect::new(34.0, 0.0, 192.0, 30.0));
        assert_eq!(frame.content_rect(), frame.text());
        assert_eq!(frame.font_size(), 13.5);
        let mut empty = TextInputState::new("");
        assert!(!frame.handle_clear_click(&mut empty, 215.0, 10.0));
        assert_eq!(empty.value, "");
    }

    #[test]
    fn search_field_frame_layout_matches_draw_inner_geometry() {
        // Same constants as the renderer: clear = (right - 28, cy - 10, 20, 20);
        // text = (x + 34, y, max(w - 34 - right_pad, 16), h) with right_pad 34 / 14.
        let rect = Rect::new(10.0, 20.0, 260.0, 36.0);
        let idle = SearchFieldFrame::layout(rect);
        assert_eq!(idle.field, rect);
        assert_eq!(idle.clear, Rect::new(242.0, 28.0, 20.0, 20.0));
        assert_eq!(idle.clear, SearchFieldFrame::clear_rect(rect));
        assert_eq!(idle.text(), Rect::new(44.0, 20.0, 212.0, 36.0));
        assert_eq!(idle.content_rect(), idle.text());
        assert_eq!(idle.font_size(), 13.5);
        assert_eq!(idle.font_size(), search_field_font_size());
        assert!(!idle.clear_enabled);

        // Clear button / IME preedit shrinks the text rect by 20 dp on the right.
        let mut state = TextInputState::new("上海");
        let active = SearchFieldFrame::layout(rect).with_state(&state);
        assert_eq!(active.text(), Rect::new(44.0, 20.0, 192.0, 36.0));
        assert_eq!(active.content_rect(), active.text());
        assert!(active.clear_enabled);
        let preedit = SearchFieldFrame::text_rect(rect, false, true);
        assert_eq!(preedit, active.text());
        assert_eq!(SearchFieldFrame::text_rect(rect, true, true), active.text());
        // No clear button and no preedit: wider idle text rect.
        assert_eq!(SearchFieldFrame::text_rect(rect, false, false), idle.text());
        assert_eq!(
            SearchFieldFrame::text_rect(rect, true, false),
            active.text()
        );

        // GlassSearchField::frame is the same pure entry point.
        assert_eq!(GlassSearchField::frame(rect), idle);
        state.value.clear();
        assert_eq!(GlassSearchField::frame_for(rect, &state), idle);
    }

    #[test]
    fn search_field_frame_with_state_tracks_value_and_ime_preedit() {
        let rect = Rect::new(0.0, 0.0, 240.0, 30.0);
        let mut state = TextInputState::new("");
        let idle = SearchFieldFrame::layout(rect);
        assert_eq!(idle.clone().with_state(&state), idle);

        state.value = "上海".into();
        let typed = SearchFieldFrame::layout(rect).with_state(&state);
        assert!(typed.clear_enabled);
        assert_eq!(
            typed.text(),
            Rect::new(34.0, 0.0, 240.0 - 34.0 - 34.0, 30.0)
        );
        assert_eq!(GlassSearchField::frame_for(rect, &state), typed);

        // Committed text cleared but an IME preedit is still composing: the clear button is
        // disabled, while the painted rect (`text_rect(..., has_preedit = true)`) keeps the
        // trailing gap reserved just like `draw_inner`.
        state.value.clear();
        state.ime_composition = "xu".into();
        let preedit = SearchFieldFrame::layout(rect).with_state(&state);
        assert!(!preedit.clear_enabled);
        assert_eq!(preedit.text(), idle.text());
        assert_eq!(
            SearchFieldFrame::text_rect(rect, preedit.clear_enabled, true),
            typed.text()
        );
        // Either way the left edge / height used by hit_test_click are identical.
        assert_eq!(preedit.text().x, typed.text().x);
        assert_eq!(preedit.text().h, typed.text().h);

        // A very narrow field keeps the documented 16 dp minimum text width.
        let narrow = SearchFieldFrame::text_rect(Rect::new(0.0, 0.0, 30.0, 30.0), true, false);
        assert_eq!(narrow.w, 16.0);
        assert_eq!(
            SearchFieldFrame::layout(Rect::new(0.0, 0.0, 30.0, 30.0))
                .text()
                .w,
            16.0
        );
    }

    #[test]
    fn word_range_splits_cjk_and_latin_runs_with_connectors() {
        // "中文abc": two one-char CJK words followed by one Latin run.
        let s = "中文abc";
        assert_eq!(word_range_at(s, 0), (0, 1));
        assert_eq!(word_range_at(s, 1), (1, 2));
        assert_eq!(word_range_at(s, 2), (2, 5));
        assert_eq!(word_range_at(s, 4), (2, 5));
        // Past the end clamps to the trailing word.
        assert_eq!(word_range_at(s, 99), (2, 5));
        // Latin run stops at the CJK boundary on the left too.
        assert_eq!(word_range_at("abc中文", 0), (0, 3));
        assert_eq!(word_range_at("abc中文", 3), (3, 4));
        // Apostrophes / hyphens inside a Latin run belong to the word.
        let t = "don't-stop now";
        assert_eq!(word_range_at(t, 0), (0, 10));
        assert_eq!(word_range_at(t, 3), (0, 10)); // at the apostrophe
        assert_eq!(word_range_at(t, 4), (0, 10));
        assert_eq!(word_range_at(t, 6), (0, 10)); // at the hyphen
        assert_eq!(word_range_at(t, 11), (11, 14));
        // Leading / trailing connectors are not words and select just themselves.
        assert_eq!(word_range_at("-abc", 0), (0, 1));
        assert_eq!(word_range_at("abc-", 3), (3, 4));
        // Digits and underscores stay in the run; punctuation is a one-char word.
        assert_eq!(word_range_at("foo_1, bar2", 0), (0, 5));
        assert_eq!(word_range_at("foo_1, bar2", 5), (5, 6));
        assert_eq!(word_range_at("foo_1, bar2", 7), (7, 11));
        assert_eq!(word_range_at("", 0), (0, 0));
        // Curly apostrophe (typographic) behaves like the ASCII one.
        assert_eq!(word_range_at("it\u{2019}s ok", 0), (0, 4));
    }

    #[test]
    fn h_scroll_keeps_caret_visible_and_never_overscrolls() {
        // Text fits: no scroll regardless of caret.
        assert_eq!(h_scroll_to_keep_caret(0.0, 50.0, 80.0, 100.0), 0.0);
        // Caret at the end of a long text: scrolls so the caret sits 2dp inside the right edge.
        let off = h_scroll_to_keep_caret(0.0, 300.0, 320.0, 100.0);
        assert!((off - 202.0).abs() < 1e-4);
        // Never scrolls past the end of the text (text_w - box_w).
        assert_eq!(h_scroll_to_keep_caret(0.0, 320.0, 320.0, 100.0), 220.0);
        // Moving the caret left scrolls back so the caret is not clipped on the left.
        assert_eq!(h_scroll_to_keep_caret(150.0, 40.0, 320.0, 100.0), 40.0);
        // Current offset is kept when the caret is already visible.
        assert_eq!(h_scroll_to_keep_caret(120.0, 160.0, 320.0, 100.0), 120.0);
        // Degenerate / non-finite inputs clamp to 0.
        assert_eq!(h_scroll_to_keep_caret(f32::NAN, 10.0, 40.0, 100.0), 0.0);
        assert_eq!(h_scroll_to_keep_caret(30.0, 10.0, 20.0, 100.0), 0.0);
    }

    #[test]
    fn preedit_selection_maps_past_inserted_composition() {
        // No preedit: identity, clamped to the value length.
        assert_eq!(map_selection_over_preedit((2, 6), 4, 0, 8), (2, 6));
        assert_eq!(map_selection_over_preedit((2, 99), 4, 0, 8), (2, 8));
        // Preedit of 2 chars inserted at cursor 3 inside "abcdef" (len 6):
        // display = "abc<pp>def" (len 8).
        // Selection wholly before the caret is unchanged.
        assert_eq!(map_selection_over_preedit((0, 3), 3, 2, 6), (0, 3));
        // Selection after the caret shifts right by the preedit width.
        assert_eq!(map_selection_over_preedit((4, 6), 3, 2, 6), (6, 8));
        // A selection starting at the caret starts at preedit start; ending at the caret
        // stops before the preedit (never covers glyphs after it).
        assert_eq!(map_selection_over_preedit((3, 6), 3, 2, 6), (3, 8));
        assert_eq!(map_selection_over_preedit((0, 3), 3, 2, 6), (0, 3));
        // Reversed range comes back ascending; out-of-range indices clamp to display end.
        assert_eq!(map_selection_over_preedit((9, 1), 3, 2, 6), (1, 8));
        // Out-of-range end clamps to the display end (value_len + preedit_len = 8).
        assert_eq!(map_selection_over_preedit((0, 50), 3, 2, 6), (0, 8));
        // A caret at the very end inserts the preedit after all committed text, so an
        // all-text selection stops before the preedit.
        assert_eq!(map_selection_over_preedit((0, 50), 6, 3, 6), (0, 6));
    }
}
