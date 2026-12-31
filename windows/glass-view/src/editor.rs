//! Multi-line editor (`text_editor`) text geometry: paragraph / visual-line splitting,
//! exact caret position and per-line selection rectangles.
//!
//! The geometry functions are pure and take an [`EditorProbe`], so they can be unit-tested
//! headlessly with a fixed-width fake measure ([`MeasureProbe`], which wraps greedily by
//! measured prefix widths). At render time [`DwriteProbe`] answers caret / range queries
//! straight from a DirectWrite `IDWriteTextLayout` (exact glyph advances and soft-wrap
//! points, CJK + Latin mixed), caching one layout per paragraph for the current frame.

use std::cell::RefCell;
use std::collections::HashMap;

use glass_core::Rect;
use glass_ui::{measure_text_weighted, FontWeight};
use glass_win::GlassEngine;
use windows::Win32::Graphics::DirectWrite::{
    IDWriteTextLayout, DWRITE_HIT_TEST_METRICS, DWRITE_TEXT_METRICS,
};

use crate::layout::{EDITOR_FONT_SIZE, EDITOR_LINE_HEIGHT, EDITOR_PAD_X, EDITOR_PAD_Y};

/// Source of caret / selection geometry for wrapped paragraphs.
pub(crate) trait EditorProbe {
    /// Height of `para` wrapped at `inner_w` (callers clamp to at least the line height).
    fn para_height(&self, para: &str, inner_w: f32) -> f32;
    /// Caret `(x, top)` for char index `idx` (`0..=char count`) in `para` wrapped at
    /// `inner_w`, relative to the paragraph's top-left corner.
    fn caret_in_para(&self, para: &str, idx: usize, inner_w: f32) -> (f32, f32);
    /// Rectangles covering chars `[a, b)` of `para` wrapped at `inner_w` (one per visual
    /// line segment the selection touches), relative to the paragraph's top-left corner.
    fn range_rects(&self, para: &str, a: usize, b: usize, inner_w: f32) -> Vec<Rect>;
}

/// One hard paragraph (`\n`-separated) of the editor text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EditorParagraph {
    /// First char index of the paragraph (inclusive).
    pub start: usize,
    /// End char index of the paragraph (exclusive; points at the `\n` when present).
    pub end: usize,
    /// Top offset relative to the editor's inner text origin.
    pub top: f32,
    /// Wrapped height (>= line height).
    pub height: f32,
}

/// Wrapped paragraph layout of an editor's full text.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EditorGeometry {
    pub paragraphs: Vec<EditorParagraph>,
    /// Total wrapped text height.
    pub height: f32,
    /// One visual line height.
    pub line_h: f32,
}

/// Char ranges `(start, end)` of the `\n`-separated paragraphs of `full` (always at least
/// one, possibly empty, last paragraph).
pub fn paragraph_ranges(full: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0usize;
    for (i, ch) in full.chars().enumerate() {
        if ch == '\n' {
            out.push((start, i));
            start = i + 1;
        }
    }
    out.push((start, full.chars().count()));
    out
}

/// Char range `(start, end)` of the logical line (`\n`-separated paragraph) containing
/// `char_idx`, **excluding** the newline. `end` is the index of the `\n` (or the text
/// length for the last line). A `char_idx` past the end belongs to the last line; a
/// `char_idx` pointing at a `\n` belongs to the line that newline terminates.
pub fn logical_line_range(text: &str, char_idx: usize) -> (usize, usize) {
    let paras = paragraph_ranges(text);
    let idx = char_idx.min(text.chars().count());
    for (start, end) in &paras {
        // The line owns its characters [start, end) and the gap right after them (i.e. the
        // newline position `end`, or the text end for the last line).
        if idx >= *start && idx <= *end {
            return (*start, *end);
        }
    }
    paras.last().copied().unwrap_or((0, 0))
}

/// Substring of `full` by char index range `[start, end)`.
pub fn slice_chars(full: &str, start: usize, end: usize) -> String {
    full.chars().skip(start).take(end.saturating_sub(start)).collect()
}

/// Wrapped paragraph geometry: paragraph char ranges, tops and heights.
pub fn editor_geometry(
    full: &str,
    inner_w: f32,
    line_h: f32,
    probe: &dyn EditorProbe,
) -> EditorGeometry {
    let mut paragraphs = Vec::new();
    let mut top = 0.0f32;
    for (start, end) in paragraph_ranges(full) {
        let para = slice_chars(full, start, end);
        let height = probe.para_height(&para, inner_w).max(line_h);
        paragraphs.push(EditorParagraph {
            start,
            end,
            top,
            height,
        });
        top += height;
    }
    EditorGeometry {
        paragraphs,
        height: top.max(line_h),
        line_h,
    }
}

/// Caret `(x, top)` for `caret` (char index) relative to the inner text origin. A caret
/// right before a `\n` sits at the end of that paragraph's last visual line; right after it
/// sits at the start of the next paragraph.
pub fn editor_caret(
    geo: &EditorGeometry,
    full: &str,
    caret: usize,
    inner_w: f32,
    probe: &dyn EditorProbe,
) -> (f32, f32) {
    let Some(first) = geo.paragraphs.first() else {
        return (0.0, 0.0);
    };
    let total = full.chars().count();
    let c = caret.min(total);
    let p = geo
        .paragraphs
        .iter()
        .find(|p| c >= p.start && c <= p.end)
        .unwrap_or_else(|| geo.paragraphs.last().unwrap_or(first));
    let para = slice_chars(full, p.start, p.end);
    let (x, y) = probe.caret_in_para(&para, c - p.start, inner_w);
    (x, p.top + y)
}

/// Per-line selection rectangles (relative to the inner text origin) between the two
/// selection char indices `sel` (order-insensitive). A selected `\n` adds a small marker
/// rect at the end of its line. Returns no rects for an empty selection.
pub fn editor_selection_rects(
    geo: &EditorGeometry,
    full: &str,
    sel: (usize, usize),
    inner_w: f32,
    probe: &dyn EditorProbe,
) -> Vec<Rect> {
    let total = full.chars().count();
    let (a, b) = if sel.0 <= sel.1 {
        (sel.0, sel.1)
    } else {
        (sel.1, sel.0)
    };
    let (a, b) = (a.min(total), b.min(total));
    let mut out = Vec::new();
    if a >= b {
        return out;
    }
    for p in &geo.paragraphs {
        let para = slice_chars(full, p.start, p.end);
        let para_len = p.end - p.start;
        // Chars of this paragraph covered by the selection.
        let sa = a.max(p.start) - p.start;
        let sb = b.min(p.end).saturating_sub(p.start);
        if sb > sa && sb <= para_len {
            for r in probe.range_rects(&para, sa, sb, inner_w) {
                if r.w > 0.0 {
                    out.push(Rect::new(r.x, p.top + r.y, r.w, r.h));
                }
            }
        }
        // The newline terminating this paragraph is itself selected: tiny marker at the
        // end of the paragraph's last visual line.
        if p.end < total && a <= p.end && p.end < b {
            let (ex, ey) = probe.caret_in_para(&para, para_len, inner_w);
            out.push(Rect::new(ex, p.top + ey, 6.0, geo.line_h));
        }
    }
    out
}

/// Char index nearest to the inner-text-relative point `(px, py)` (double-click target).
/// Picks the visual line closest vertically, then the closest caret x on that line.
pub fn char_index_at_point(
    full: &str,
    inner_w: f32,
    line_h: f32,
    px: f32,
    py: f32,
    probe: &dyn EditorProbe,
) -> usize {
    let geo = editor_geometry(full, inner_w, line_h, probe);
    if geo.paragraphs.is_empty() {
        return 0;
    }
    // Paragraph by vertical position (clamped to the first / last paragraph).
    let mut p = &geo.paragraphs[0];
    for q in &geo.paragraphs {
        if py >= q.top {
            p = q;
        }
    }
    let para = slice_chars(full, p.start, p.end);
    let n = p.end - p.start;
    let target_y = (py - p.top).max(0.0);
    let pts: Vec<(usize, f32, f32)> = (0..=n)
        .map(|i| {
            let (cx, cy) = probe.caret_in_para(&para, i, inner_w);
            (i, cx, cy)
        })
        .collect();
    let best_cy = pts
        .iter()
        .map(|(_, _, cy)| (cy - target_y).abs())
        .fold(f32::INFINITY, f32::min);
    let mut chosen = pts[0].0;
    let mut best_dx = f32::INFINITY;
    for (i, cx, cy) in &pts {
        if (*cy - target_y).abs() <= best_cy + 0.5 {
            let dx = (cx - px).abs();
            if dx < best_dx - 1e-4 {
                best_dx = dx;
                chosen = *i;
            }
        }
    }
    p.start + chosen
}

// ------------------------------------------------------------------ approximate probe

/// Greedy char-boundary wrap using a plain measurement function
/// `(text, wrap, max_width) -> (width, height)`.
pub(crate) fn approx_wrap_lines(
    para: &str,
    inner_w: f32,
    measure: &dyn Fn(&str, bool, f32) -> (f32, f32),
) -> Vec<(usize, usize)> {
    let chars: Vec<char> = para.chars().collect();
    let n = chars.len();
    if n == 0 {
        return vec![(0, 0)];
    }
    let mut lines = Vec::new();
    let mut start = 0usize;
    while start < n {
        let mut w_end = start;
        let mut last_fit = start;
        while w_end < n {
            let cand: String = chars[start..=w_end].iter().collect();
            let w = measure(&cand, false, 1.0e6).0;
            if w <= inner_w + 0.001 || w_end == start {
                last_fit = w_end + 1;
                w_end += 1;
            } else {
                break;
            }
        }
        if last_fit <= start {
            last_fit = start + 1;
        }
        lines.push((start, last_fit));
        start = last_fit;
    }
    lines
}

pub(crate) fn approx_para_height(
    para: &str,
    inner_w: f32,
    line_h: f32,
    measure: &dyn Fn(&str, bool, f32) -> (f32, f32),
) -> f32 {
    if para.is_empty() {
        return line_h;
    }
    measure(para, true, inner_w.max(1.0)).1.max(line_h)
}

pub(crate) fn approx_caret_in_para(
    para: &str,
    idx: usize,
    inner_w: f32,
    line_h: f32,
    measure: &dyn Fn(&str, bool, f32) -> (f32, f32),
) -> (f32, f32) {
    let chars: Vec<char> = para.chars().collect();
    let idx = idx.min(chars.len());
    let lines = approx_wrap_lines(para, inner_w, measure);
    let mut li = lines.len() - 1;
    for (i, &(s, e)) in lines.iter().enumerate() {
        if idx >= s && idx < e {
            li = i;
            break;
        }
        if s == e && idx == s {
            li = i;
            break;
        }
    }
    let ls = lines[li].0.min(chars.len());
    let prefix: String = chars[ls..idx].iter().collect();
    let x = if prefix.is_empty() {
        0.0
    } else {
        measure(&prefix, false, 1.0e6).0
    };
    (x, li as f32 * line_h)
}

pub(crate) fn approx_range_rects(
    para: &str,
    a: usize,
    b: usize,
    inner_w: f32,
    line_h: f32,
    measure: &dyn Fn(&str, bool, f32) -> (f32, f32),
) -> Vec<Rect> {
    let chars: Vec<char> = para.chars().collect();
    let n = chars.len();
    let (a, b) = (a.min(n), b.min(n));
    if a >= b {
        return Vec::new();
    }
    let lines = approx_wrap_lines(para, inner_w, measure);
    let mut out = Vec::new();
    for (li, &(ls, le)) in lines.iter().enumerate() {
        let oa = a.max(ls);
        let ob = b.min(le);
        if ob > oa {
            let pre_a: String = chars[ls..oa].iter().collect();
            let pre_b: String = chars[ls..ob].iter().collect();
            let x0 = if pre_a.is_empty() {
                0.0
            } else {
                measure(&pre_a, false, 1.0e6).0
            };
            let x1 = if pre_b.is_empty() {
                0.0
            } else {
                measure(&pre_b, false, 1.0e6).0
            };
            out.push(Rect::new(
                x0,
                li as f32 * line_h,
                (x1 - x0).max(1.0),
                line_h,
            ));
        }
    }
    out
}

/// Probe backed by a plain measurement function (no DirectWrite): greedy char wrapping by
/// measured prefix widths. Used by headless tests and as pointer fallback when no engine is
/// attached.
pub(crate) struct MeasureProbe<'a> {
    pub measure: &'a dyn Fn(&str, bool, f32) -> (f32, f32),
    pub line_h: f32,
}

impl EditorProbe for MeasureProbe<'_> {
    fn para_height(&self, para: &str, inner_w: f32) -> f32 {
        approx_para_height(para, inner_w, self.line_h, self.measure)
    }
    fn caret_in_para(&self, para: &str, idx: usize, inner_w: f32) -> (f32, f32) {
        approx_caret_in_para(para, idx, inner_w, self.line_h, self.measure)
    }
    fn range_rects(&self, para: &str, a: usize, b: usize, inner_w: f32) -> Vec<Rect> {
        approx_range_rects(para, a, b, inner_w, self.line_h, self.measure)
    }
}

// ------------------------------------------------------------------ DirectWrite probe

/// DirectWrite-backed probe: one cached `IDWriteTextLayout` per paragraph for the current
/// frame (exact advances + soft-wrap points); falls back to measured approximation when a
/// layout cannot be created.
pub(crate) struct DwriteProbe<'a> {
    engine: &'a GlassEngine,
    line_h: f32,
    /// `(inner_w, paragraph) -> layout` cache, alive for this frame only.
    layouts: RefCell<HashMap<String, Option<IDWriteTextLayout>>>,
}

impl<'a> DwriteProbe<'a> {
    pub fn new(engine: &'a GlassEngine, line_h: f32) -> Self {
        Self {
            engine,
            line_h,
            layouts: RefCell::new(HashMap::new()),
        }
    }

    fn layout(&self, para: &str, inner_w: f32) -> Option<IDWriteTextLayout> {
        let key = format!("{:.3}\u{1}{}", inner_w, para);
        if let Some(hit) = self.layouts.borrow().get(&key) {
            return hit.clone();
        }
        let layout = self
            .engine
            .text_layout(
                para,
                EDITOR_FONT_SIZE,
                FontWeight::Regular.to_dwrite(),
                inner_w.max(1.0),
                100_000.0,
            )
            .ok();
        self.layouts.borrow_mut().insert(key, layout.clone());
        layout
    }

    fn utf16_of_char(para: &str, idx: usize) -> u32 {
        para.chars().take(idx).map(|c| c.len_utf16()).sum::<usize>() as u32
    }

    fn fallback(&self, text: &str, wrap: bool, max_w: f32) -> (f32, f32) {
        if text.is_empty() {
            return (0.0, 0.0);
        }
        let m = measure_text_weighted(
            self.engine,
            text,
            max_w.max(1.0),
            EDITOR_FONT_SIZE,
            FontWeight::Regular,
            wrap,
        );
        (m.width, m.height)
    }
}

impl EditorProbe for DwriteProbe<'_> {
    fn para_height(&self, para: &str, inner_w: f32) -> f32 {
        if para.is_empty() {
            return self.line_h;
        }
        if let Some(l) = self.layout(para, inner_w) {
            let mut m = DWRITE_TEXT_METRICS::default();
            if unsafe { l.GetMetrics(&mut m) }.is_ok() && m.height > 0.0 {
                return m.height.max(self.line_h);
            }
        }
        let f = |t: &str, wrap: bool, mw: f32| self.fallback(t, wrap, mw);
        approx_para_height(para, inner_w, self.line_h, &f)
    }

    fn caret_in_para(&self, para: &str, idx: usize, inner_w: f32) -> (f32, f32) {
        if let Some(l) = self.layout(para, inner_w) {
            let u16_idx = Self::utf16_of_char(para, idx);
            let mut x = 0.0f32;
            let mut y = 0.0f32;
            let mut metrics = DWRITE_HIT_TEST_METRICS::default();
            if unsafe { l.HitTestTextPosition(u16_idx, false, &mut x, &mut y, &mut metrics) }
                .is_ok()
            {
                return (x, y);
            }
        }
        let f = |t: &str, wrap: bool, mw: f32| self.fallback(t, wrap, mw);
        approx_caret_in_para(para, idx, inner_w, self.line_h, &f)
    }

    fn range_rects(&self, para: &str, a: usize, b: usize, inner_w: f32) -> Vec<Rect> {
        if a >= b {
            return Vec::new();
        }
        if let Some(l) = self.layout(para, inner_w) {
            let ua = Self::utf16_of_char(para, a);
            let ub = Self::utf16_of_char(para, b);
            if ub > ua {
                let mut count = 0u32;
                let ok = unsafe {
                    l.HitTestTextRange(ua, ub - ua, 0.0, 0.0, None, &mut count)
                };
                if ok.is_ok() && count > 0 && count <= 4096 {
                    let mut buf = vec![DWRITE_HIT_TEST_METRICS::default(); count as usize];
                    let mut actual = 0u32;
                    let filled = unsafe {
                        l.HitTestTextRange(
                            ua,
                            ub - ua,
                            0.0,
                            0.0,
                            Some(&mut buf),
                            &mut actual,
                        )
                    };
                    if filled.is_ok() {
                        let mut out = Vec::new();
                        for m in buf.iter().take(actual as usize) {
                            if m.length == 0 && m.width <= 0.0 {
                                continue;
                            }
                            out.push(Rect::new(
                                m.left,
                                m.top,
                                m.width.max(1.0),
                                self.line_h,
                            ));
                        }
                        if !out.is_empty() {
                            return out;
                        }
                    }
                }
            }
        }
        let f = |t: &str, wrap: bool, mw: f32| self.fallback(t, wrap, mw);
        approx_range_rects(para, a, b, inner_w, self.line_h, &f)
    }
}

// ------------------------------------------------------------------ editor metrics

/// Inner text box of a `text_editor` node (visual rect inset by the editor padding).
pub(crate) fn editor_inner_rect(visual: Rect) -> Rect {
    Rect::new(
        visual.x + EDITOR_PAD_X,
        visual.y + EDITOR_PAD_Y,
        (visual.w - EDITOR_PAD_X * 2.0).max(1.0),
        (visual.h - EDITOR_PAD_Y * 2.0).max(1.0),
    )
}

/// Visual line height of a `text_editor` for a given text measure: the measured height of
/// `"Ag"`, at least `EDITOR_FONT_SIZE * EDITOR_LINE_HEIGHT`.
pub(crate) fn editor_line_height(measure: &dyn crate::layout::TextMeasure) -> f32 {
    measure
        .measure(&crate::layout::TextRequest {
            text: "Ag",
            size: EDITOR_FONT_SIZE,
            weight: FontWeight::Regular,
            wrap: false,
            max_width: 1.0e6,
        })
        .height
        .max(EDITOR_FONT_SIZE * EDITOR_LINE_HEIGHT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{FakeTextMeasure, TextMeasure, TextRequest};

    // Fixed-width fake: size 13 → every glyph 6.5dp, one line 17.55dp.
    const SIZE: f32 = EDITOR_FONT_SIZE;
    const CW: f32 = 6.5;
    const LH: f32 = SIZE * EDITOR_LINE_HEIGHT;

    fn fake_measure(text: &str, wrap: bool, max_w: f32) -> (f32, f32) {
        let m = FakeTextMeasure::new(CW / SIZE, EDITOR_LINE_HEIGHT);
        let r = m.measure(&TextRequest {
            text,
            size: SIZE,
            weight: FontWeight::Regular,
            wrap,
            max_width: max_w,
        });
        (r.width, r.height)
    }

    fn probe() -> MeasureProbe<'static> {
        MeasureProbe {
            measure: &(|t: &str, w: bool, mw: f32| fake_measure(t, w, mw)),
            line_h: LH,
        }
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    const TEXT: &str = "abcdefghijkl\n中文ab\n";
    const INNER_W: f32 = 65.0; // 10 glyphs per line

    #[test]
    fn geometry_splits_paragraphs_and_wraps_by_measure() {
        let p = probe();
        let geo = editor_geometry(TEXT, INNER_W, LH, &p);
        assert_eq!(geo.paragraphs.len(), 3);
        assert_eq!((geo.paragraphs[0].start, geo.paragraphs[0].end), (0, 12));
        assert_eq!((geo.paragraphs[1].start, geo.paragraphs[1].end), (13, 17));
        assert_eq!((geo.paragraphs[2].start, geo.paragraphs[2].end), (18, 18));
        // 12 latin glyphs wrap to 2 lines; "中文ab" is 4 glyphs (1 line); trailing empty line.
        assert!(approx(geo.paragraphs[0].height, LH * 2.0));
        assert!(approx(geo.paragraphs[1].top, LH * 2.0));
        assert!(approx(geo.paragraphs[1].height, LH));
        assert!(approx(geo.paragraphs[2].top, LH * 3.0));
        assert!(approx(geo.height, LH * 4.0));
    }

    #[test]
    fn caret_uses_measured_prefix_each_line() {
        let p = probe();
        let geo = editor_geometry(TEXT, INNER_W, LH, &p);
        // Inside the first wrapped line.
        let (x, y) = editor_caret(&geo, TEXT, 3, INNER_W, &p);
        assert!(approx(x, 3.0 * CW) && approx(y, 0.0));
        // Boundary index 10 starts the second visual line of the paragraph.
        let (x, y) = editor_caret(&geo, TEXT, 10, INNER_W, &p);
        assert!(approx(x, 0.0) && approx(y, LH));
        // Caret 13 is the first char of the second paragraph.
        let (x, y) = editor_caret(&geo, TEXT, 13, INNER_W, &p);
        assert!(approx(x, 0.0) && approx(y, LH * 2.0));
        // Caret right before the second newline sits at the end of "中文ab" (4 glyphs).
        let (x, y) = editor_caret(&geo, TEXT, 17, INNER_W, &p);
        assert!(approx(x, 4.0 * CW) && approx(y, LH * 2.0));
        // Caret after that newline is the empty third paragraph.
        let (x, y) = editor_caret(&geo, TEXT, 18, INNER_W, &p);
        assert!(approx(x, 0.0) && approx(y, LH * 3.0));
    }

    #[test]
    fn selection_rects_split_at_newlines_and_soft_wraps() {
        let p = probe();
        let geo = editor_geometry(TEXT, INNER_W, LH, &p);
        let rects = editor_selection_rects(&geo, TEXT, (2, 15), INNER_W, &p);
        // Latin line 1 (chars 2..10), latin line 2 (10..12), the selected newline marker,
        // then chars 0..2 of the CJK paragraph.
        assert_eq!(rects.len(), 4, "{rects:?}");
        assert!(approx(rects[0].x, 13.0) && approx(rects[0].w, 52.0) && approx(rects[0].y, 0.0));
        assert!(approx(rects[1].x, 0.0) && approx(rects[1].w, 13.0) && approx(rects[1].y, LH));
        assert!(approx(rects[2].x, 13.0) && approx(rects[2].w, 6.0) && approx(rects[2].y, LH));
        assert!(
            approx(rects[3].x, 0.0)
                && approx(rects[3].w, 13.0)
                && approx(rects[3].y, LH * 2.0)
        );
        // Reversed anchors produce the same rects; an empty selection produces none.
        assert_eq!(
            rects,
            editor_selection_rects(&geo, TEXT, (15, 2), INNER_W, &p)
        );
        assert!(editor_selection_rects(&geo, TEXT, (5, 5), INNER_W, &p).is_empty());
        // Whole-document selection (Ctrl+A) covers every paragraph.
        let all = editor_selection_rects(&geo, TEXT, (0, TEXT.chars().count()), INNER_W, &p);
        assert!(all.len() >= 4);
        assert!(all.iter().all(|r| r.w > 0.0));
    }

    #[test]
    fn char_index_at_point_maps_line_and_column() {
        let p = probe();
        // (14, 5): first line, nearest caret is index 2 (x = 13).
        assert_eq!(char_index_at_point(TEXT, INNER_W, LH, 14.0, 5.0, &p), 2);
        // (50, 0): first line, nearest caret is index 8 (x = 52).
        assert_eq!(char_index_at_point(TEXT, INNER_W, LH, 50.0, 0.0, &p), 8);
        // (14, LH + 5): second visual line, nearest caret index 10 + 2 = 12 (x = 13).
        assert_eq!(
            char_index_at_point(TEXT, INNER_W, LH, 14.0, LH + 5.0, &p),
            12
        );
        // (0, 2*LH + 4): CJK paragraph start.
        assert_eq!(
            char_index_at_point(TEXT, INNER_W, LH, 0.0, LH * 2.0 + 4.0, &p),
            13
        );
        // CJK paragraph: (20, 2*LH + 4) → nearest caret is index 3 ("中文a" → 19.5) → 13+3.
        assert_eq!(
            char_index_at_point(TEXT, INNER_W, LH, 20.0, LH * 2.0 + 4.0, &p),
            16
        );
        // Below the last paragraph clamps to its start (the trailing empty paragraph).
        assert_eq!(char_index_at_point(TEXT, INNER_W, LH, 10.0, LH * 5.0, &p), 18);
    }
}
