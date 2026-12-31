//! State objects that own their animation (SwiftUI-style value + implicit animation).
//!
//! The legacy low-level `GlassX::draw(..., progress, press_t)` entry points remain for
//! custom renderers, but declarative host code should keep these state values and call
//! `set`/`toggle`/`drag` plus `step(dt)` once per frame. Changing a value sets a spring target;
//! no caller-managed Spring arrays or raw normalized progress are required.

use glass_core::{PressFeedback, SpringParams, SpringValue};

/// Implicit animation curve used when a slider value is changed programmatically.
pub const SLIDER_VALUE_SPRING: SpringParams = SpringParams::SEGMENT_SLIDE;
/// Finger/press spring driving the expanded Liquid Glass slider thumb.
pub const SLIDER_GRAB_SPRING: SpringParams = SpringParams::swiftui(0.24, 0.12);
/// Implicit check-mark spring used when a checkbox is toggled.
pub const CHECKBOX_CHECK_SPRING: SpringParams = SpringParams::snappy(0.24);

/// Toggle switch state: `on` + implicit knob spring + press-to-glassification feedback.
#[derive(Debug, Clone, Copy)]
pub struct ToggleState {
    on: bool,
    progress: SpringValue,
    press: PressFeedback,
}

impl ToggleState {
    pub const WIDTH_DP: f32 = 40.0;
    pub const HEIGHT_DP: f32 = 22.0;

    pub fn new(on: bool) -> Self {
        let mut progress = SpringValue::new(0.0);
        progress.snap(if on { 1.0 } else { 0.0 });
        Self {
            on,
            progress,
            press: PressFeedback::new(),
        }
    }

    pub const fn intrinsic_size() -> (f32, f32) {
        (Self::WIDTH_DP, Self::HEIGHT_DP)
    }

    #[inline]
    pub const fn is_on(&self) -> bool {
        self.on
    }

    /// Sets the logical value; the knob spring animates automatically to the new target.
    #[inline]
    pub fn set(&mut self, on: bool) {
        self.on = on;
        self.progress.target = if on { 1.0 } else { 0.0 };
    }

    #[inline]
    pub fn toggle(&mut self) {
        self.set(!self.on);
    }

    #[inline]
    pub fn press(&mut self) {
        self.press.press();
    }

    #[inline]
    pub fn release(&mut self) {
        self.press.release();
    }

    /// Snaps immediately to `on` (initial layout, reduced-motion, state restoration).
    #[inline]
    pub fn snap(&mut self, on: bool) {
        self.on = on;
        self.progress.snap(if on { 1.0 } else { 0.0 });
        self.press.snap_rest();
    }

    #[inline]
    pub fn progress(&self) -> f32 {
        self.progress.value
    }

    #[inline]
    pub fn press_t(&self) -> f32 {
        self.press.amount.value.clamp(0.0, 1.0)
    }

    /// Advances spring + press feedback by dt seconds. Returns true while still animating.
    pub fn step(&mut self, dt: f32) -> bool {
        let a = self.progress.step(dt, SpringParams::TOGGLE_SWITCH);
        let b = self.press.step(dt);
        a || b
    }
}

/// Slider state in a caller-defined numeric range. Programmatic changes animate implicitly;
/// pointer drags track directly through `drag_to`, with a separate glass-thumb spring.
#[derive(Debug, Clone, Copy)]
pub struct SliderState {
    min: f32,
    max: f32,
    value: f32,
    normalized: SpringValue,
    grab: SpringValue,
}

/// Default label formatting for slider values: whole-percent for the unit range
/// `(0.0, 1.0)` and one decimal place for custom ranges. Shared by `SliderState::draw`.
#[inline]
pub(crate) fn format_slider_value(value: f32, range: (f32, f32)) -> String {
    if range == (0.0, 1.0) {
        format!("{:.0}%", value * 100.0)
    } else {
        format!("{:.1}", value)
    }
}

impl SliderState {
    pub const HEIGHT_DP: f32 = 14.0;

    pub fn new(value_01: f32) -> Self {
        Self::with_range(value_01, 0.0, 1.0)
    }

    /// Creates a slider with an explicit numeric range (min < max). The initial value snaps.
    pub fn with_range(value: f32, min: f32, max: f32) -> Self {
        let min = if min.is_finite() { min } else { 0.0 };
        let max = if max.is_finite() && max > min {
            max
        } else {
            min + 1.0
        };
        let value = value.clamp(min, max);
        let mut normalized = SpringValue::new(0.0);
        normalized.snap((value - min) / (max - min));
        Self {
            min,
            max,
            value,
            normalized,
            grab: SpringValue::new(0.0),
        }
    }

    #[inline]
    pub const fn range(&self) -> (f32, f32) {
        (self.min, self.max)
    }

    /// Logical target value (the value immediately after the last `set` / `drag_to`).
    #[inline]
    pub const fn value(&self) -> f32 {
        self.value
    }

    /// Animated value in the configured range (useful for labels/progress indicators).
    #[inline]
    pub fn animated_value(&self) -> f32 {
        let t = self.normalized.value.clamp(0.0, 1.0);
        self.min + (self.max - self.min) * t
    }

    /// Animated normalized position in 0..=1, derived from the binding.
    #[inline]
    pub fn value_01(&self) -> f32 {
        self.normalized.value.clamp(0.0, 1.0)
    }

    #[inline]
    pub fn target_01(&self) -> f32 {
        ((self.value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }

    /// Sets a new value; the thumb animates automatically with `SLIDER_VALUE_SPRING`.
    #[inline]
    pub fn set_value(&mut self, value: f32) {
        self.value = value.clamp(self.min, self.max);
        self.normalized.target = self.target_01();
    }

    #[inline]
    pub fn set(&mut self, value_01: f32) {
        let t = value_01.clamp(0.0, 1.0);
        self.set_value(self.min + (self.max - self.min) * t);
    }

    /// Direct manipulation: value follows the pointer, no value spring lag.
    #[inline]
    pub fn drag_to(&mut self, value_01: f32) {
        let t = value_01.clamp(0.0, 1.0);
        self.value = self.min + (self.max - self.min) * t;
        self.normalized.snap(t);
    }

    /// Call on pointer down; the thumb starts expanding into the glass lens.
    #[inline]
    pub fn begin_drag(&mut self) {
        self.grab.target = 1.0;
    }

    /// Call on pointer up; the thumb springs back to the compact resting capsule.
    #[inline]
    pub fn end_drag(&mut self) {
        self.grab.target = 0.0;
    }

    #[inline]
    pub fn grab_t(&self) -> f32 {
        self.grab.value.clamp(0.0, 1.0)
    }

    #[inline]
    pub fn snap(&mut self) {
        self.normalized.snap(self.target_01());
        self.grab.snap(0.0);
    }

    pub fn step(&mut self, dt: f32) -> bool {
        let a = self.normalized.step(dt, SLIDER_VALUE_SPRING);
        let b = self.grab.step(dt, SLIDER_GRAB_SPRING);
        a || b
    }
}

/// Segmented picker selection + implicit gliding thumb spring.
#[derive(Debug, Clone, Copy)]
pub struct SegmentedState {
    selected: usize,
    count: usize,
    thumb: SpringValue,
}

impl SegmentedState {
    pub const HEIGHT_DP: f32 = 32.0;

    pub fn new(selected: usize, count: usize) -> Self {
        let count = count.max(1);
        let selected = selected.min(count - 1);
        let mut thumb = SpringValue::new(0.0);
        thumb.snap(selected as f32);
        Self {
            selected,
            count,
            thumb,
        }
    }

    #[inline]
    pub const fn selected(&self) -> usize {
        self.selected
    }

    #[inline]
    pub const fn len(&self) -> usize {
        self.count
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        false
    }

    /// Selects an index; the thumb glides automatically with `SEGMENT_SLIDE`.
    pub fn select(&mut self, index: usize) {
        self.selected = index.min(self.count.saturating_sub(1));
        self.thumb.target = self.selected as f32;
    }

    #[inline]
    pub fn thumb_pos(&self) -> f32 {
        self.thumb
            .value
            .clamp(0.0, self.count.saturating_sub(1) as f32)
    }

    #[inline]
    pub fn snap(&mut self) {
        self.thumb.snap(self.selected as f32);
    }

    pub fn step(&mut self, dt: f32) -> bool {
        self.thumb.step(dt, SpringParams::SEGMENT_SLIDE)
    }
}

/// DisclosureGroup expansion flag + implicit height/content spring.
#[derive(Debug, Clone, Copy)]
pub struct DisclosureState {
    expanded: bool,
    expansion: SpringValue,
}

impl DisclosureState {
    pub fn new(expanded: bool) -> Self {
        let mut expansion = SpringValue::new(0.0);
        expansion.snap(if expanded { 1.0 } else { 0.0 });
        Self {
            expanded,
            expansion,
        }
    }

    #[inline]
    pub const fn is_expanded(&self) -> bool {
        self.expanded
    }

    #[inline]
    pub fn set(&mut self, expanded: bool) {
        self.expanded = expanded;
        self.expansion.target = if expanded { 1.0 } else { 0.0 };
    }

    #[inline]
    pub fn toggle(&mut self) {
        self.set(!self.expanded);
    }

    #[inline]
    pub fn snap(&mut self, expanded: bool) {
        self.expanded = expanded;
        self.expansion.snap(if expanded { 1.0 } else { 0.0 });
    }

    #[inline]
    pub fn progress(&self) -> f32 {
        self.expansion.value.clamp(0.0, 1.0)
    }

    pub fn step(&mut self, dt: f32) -> bool {
        self.expansion.step(dt, SpringParams::DISCLOSURE)
    }
}

/// Presentation state for overlays driven by a single spring progress (`Sheet`, `Popover`,
/// `Alert`, `ConfirmationDialog`, ...).
///
/// `open` / `close` / `toggle` / `set_open` retarget the spring; `step(dt)` advances it and
/// returns `true` while another frame is needed. Pass [`Self::progress`] to the existing
/// `anim_progress` parameter of overlay draw functions. After `close()`, `is_open()` is already
/// `false` while `is_visible()` stays `true` until the exit animation finishes, so hosts can keep
/// drawing the fading overlay. The default curves are `POPUP_ENTER` / `POPUP_EXIT`; use
/// [`Self::with_springs`] for role-specific presets such as `SHEET_ENTER` / `ALERT_EXIT`.
#[derive(Debug, Clone, Copy)]
pub struct OverlayState {
    open: bool,
    progress: SpringValue,
    enter: SpringParams,
    exit: SpringParams,
}

impl OverlayState {
    /// Progress at or below this value is treated as hidden, matching overlay draw functions.
    pub const VISIBILITY_EPSILON: f32 = 0.004;

    /// Creates an overlay state using `POPUP_ENTER` / `POPUP_EXIT`. The initial value snaps.
    pub fn new(open: bool) -> Self {
        Self::with_springs(open, SpringParams::POPUP_ENTER, SpringParams::POPUP_EXIT)
    }

    /// Creates an overlay state with explicit enter and exit springs. The initial value snaps.
    pub fn with_springs(open: bool, enter: SpringParams, exit: SpringParams) -> Self {
        let mut progress = SpringValue::new(0.0);
        progress.snap(if open { 1.0 } else { 0.0 });
        Self {
            open,
            progress,
            enter,
            exit,
        }
    }

    #[inline]
    pub fn open(&mut self) {
        self.set_open(true);
    }

    #[inline]
    pub fn close(&mut self) {
        self.set_open(false);
    }

    #[inline]
    pub fn toggle(&mut self) {
        self.set_open(!self.open);
    }

    /// Retargets the presentation spring to `open` without snapping the current progress.
    #[inline]
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        self.progress.target = if open { 1.0 } else { 0.0 };
    }

    /// Jumps immediately to `open` (initial layout, reduced motion, state restoration).
    #[inline]
    pub fn snap(&mut self, open: bool) {
        self.open = open;
        self.progress.snap(if open { 1.0 } else { 0.0 });
    }

    /// Logical presentation flag (the target, not the animated progress).
    #[inline]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// `true` while the overlay should still be drawn: it is open, or it is closing and its
    /// exit spring has not yet reached zero.
    #[inline]
    pub fn is_visible(&self) -> bool {
        self.open || self.progress.value > Self::VISIBILITY_EPSILON
    }

    /// Current animation progress in `0..=1` for the overlay's `anim_progress` parameter.
    #[inline]
    pub fn progress(&self) -> f32 {
        self.progress.value.clamp(0.0, 1.0)
    }

    /// Advances the enter/exit spring by `dt` seconds. Returns `true` while still animating.
    pub fn step(&mut self, dt: f32) -> bool {
        let params = if self.open { self.enter } else { self.exit };
        self.progress.step(dt, params)
    }
}

/// Checkbox state: logical checked flag + implicit check-mark spring + tactile press feedback.
#[derive(Debug, Clone, Copy)]
pub struct CheckboxState {
    checked: bool,
    check: SpringValue,
    press: PressFeedback,
}

impl CheckboxState {
    /// Creates a checkbox state; the initial check progress snaps and no spring is running.
    pub fn new(checked: bool) -> Self {
        let mut check = SpringValue::new(0.0);
        check.snap(if checked { 1.0 } else { 0.0 });
        Self {
            checked,
            check,
            press: PressFeedback::new(),
        }
    }

    /// Sets the logical value; the check-mark spring animates automatically to the new target.
    #[inline]
    pub fn set(&mut self, checked: bool) {
        self.checked = checked;
        self.check.target = if checked { 1.0 } else { 0.0 };
    }

    #[inline]
    pub fn toggle(&mut self) {
        self.set(!self.checked);
    }

    #[inline]
    pub fn press(&mut self) {
        self.press.press();
    }

    #[inline]
    pub fn release(&mut self) {
        self.press.release();
    }

    /// Snaps immediately to `checked` (initial layout, reduced motion, state restoration).
    #[inline]
    pub fn snap(&mut self, checked: bool) {
        self.checked = checked;
        self.check.snap(if checked { 1.0 } else { 0.0 });
        self.press.snap_rest();
    }

    /// Logical checked value (the target, not the animated check progress).
    #[inline]
    pub const fn checked(&self) -> bool {
        self.checked
    }

    /// Alias of [`Self::checked`], mirroring `ToggleState::is_on` / `DisclosureState::is_expanded`.
    #[inline]
    pub const fn is_checked(&self) -> bool {
        self.checked
    }

    /// Animated check-mark progress in `0..=1` for `GlassCheckbox::draw(..., checked_t, ...)`.
    #[inline]
    pub fn progress(&self) -> f32 {
        self.check.value.clamp(0.0, 1.0)
    }

    /// Animated press feedback amount in `0..=1` (for press tint / scale).
    #[inline]
    pub fn press_t(&self) -> f32 {
        self.press.amount.value.clamp(0.0, 1.0)
    }

    /// Advances the check spring + press feedback by `dt` seconds. Returns true while animating.
    pub fn step(&mut self, dt: f32) -> bool {
        let a = self.check.step(dt, CHECKBOX_CHECK_SPRING);
        let b = self.press.step(dt);
        a || b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_until_settled(state: &mut impl FnMut(f32) -> bool) -> usize {
        for i in 1..=600 {
            if !state(1.0 / 120.0) {
                return i;
            }
        }
        panic!("state did not settle within 5 seconds");
    }

    #[test]
    fn toggle_set_animates_implicitly_and_settles() {
        let mut s = ToggleState::new(false);
        s.set(true);
        assert!(s.is_on());
        assert!(s.progress() < 0.01, "must not jump instantly");
        s.press();
        for _ in 0..8 {
            s.step(1.0 / 120.0);
        }
        s.release();
        let frames = run_until_settled(&mut |dt| s.step(dt));
        assert!(frames > 3);
        assert!((s.progress() - 1.0).abs() < 0.001);
        assert!(s.press_t() < 0.05);
    }

    #[test]
    fn slider_programmatic_set_springs_but_drag_tracks_directly() {
        let mut s = SliderState::with_range(0.0, 0.0, 100.0);
        s.set_value(80.0);
        assert_eq!(s.value(), 80.0);
        assert!(s.value_01() < 0.01);
        s.step(0.05);
        assert!(s.value_01() > 0.0 && s.value_01() < 0.8);
        s.begin_drag();
        s.drag_to(0.4);
        assert!((s.value() - 40.0).abs() < 0.01);
        assert!((s.value_01() - 0.4).abs() < 0.001);
        s.end_drag();
        run_until_settled(&mut |dt| s.step(dt));
        assert!(s.grab_t() < 0.01);
        assert!((s.animated_value() - 40.0).abs() < 0.05);
    }

    #[test]
    fn segmented_and_disclosure_states_own_their_springs() {
        let mut seg = SegmentedState::new(0, 3);
        seg.select(2);
        assert!(seg.thumb_pos() < 0.01);
        run_until_settled(&mut |dt| seg.step(dt));
        assert!((seg.thumb_pos() - 2.0).abs() < 0.001);

        let mut disc = DisclosureState::new(false);
        disc.toggle();
        assert!(disc.is_expanded());
        assert!(disc.progress() < 0.01);
        run_until_settled(&mut |dt| disc.step(dt));
        assert!((disc.progress() - 1.0).abs() < 0.001);
    }

    #[test]
    fn overlay_state_springs_in_and_out_and_reports_visibility() {
        let mut o = OverlayState::new(false);
        assert!(!o.is_open());
        assert!(!o.is_visible());
        assert_eq!(o.progress(), 0.0);

        o.open();
        assert!(o.is_open());
        assert!(o.is_visible());
        assert!(o.progress() < 0.01, "opening must not jump instantly");
        let frames = run_until_settled(&mut |dt| o.step(dt));
        assert!(frames > 3);
        assert!((o.progress() - 1.0).abs() < 0.001);

        // Closing flips the logical flag immediately but keeps the overlay visible for the exit.
        o.close();
        assert!(!o.is_open());
        assert!(o.is_visible());
        assert!(o.step(1.0 / 120.0));
        assert!(o.progress() > 0.0 && o.progress() < 1.0);
        run_until_settled(&mut |dt| o.step(dt));
        assert!(o.progress() < 0.004);
        assert!(!o.is_visible());

        o.toggle();
        assert!(o.is_open());
        o.set_open(false);
        assert!(!o.is_open());
        o.snap(true);
        assert!(o.is_open());
        assert_eq!(o.progress(), 1.0);
        o.snap(false);
        assert!(!o.is_open());
        assert_eq!(o.progress(), 0.0);
        assert!(!o.is_visible());

        let custom =
            OverlayState::with_springs(true, SpringParams::SHEET_ENTER, SpringParams::SHEET_EXIT);
        assert!(custom.is_open());
        assert_eq!(custom.progress(), 1.0);
    }

    #[test]
    fn checkbox_state_owns_check_spring_and_press_feedback() {
        let mut c = CheckboxState::new(false);
        assert!(!c.checked());
        assert!(!c.is_checked());
        assert_eq!(c.progress(), 0.0);
        assert_eq!(c.press_t(), 0.0);

        c.toggle();
        assert!(c.checked());
        assert!(c.is_checked());
        assert!(c.progress() < 0.01, "checking must animate implicitly");
        c.press();
        for _ in 0..8 {
            c.step(1.0 / 120.0);
        }
        assert!(c.press_t() > 0.1, "press feedback must engage");
        c.release();
        let frames = run_until_settled(&mut |dt| c.step(dt));
        assert!(frames > 3);
        assert!((c.progress() - 1.0).abs() < 0.001);
        assert!(c.press_t() < 0.05);

        c.set(false);
        assert!(!c.checked());
        assert!(c.progress() > 0.9, "unchecking must not jump instantly");
        c.snap(true);
        assert!(c.checked());
        assert_eq!(c.progress(), 1.0);
        assert_eq!(c.press_t(), 0.0);
        c.snap(false);
        assert!(!c.checked());
        assert_eq!(c.progress(), 0.0);
    }

    #[test]
    fn slider_default_value_format_is_percent_for_unit_range_and_one_decimal_otherwise() {
        // Unit range: whole percent of the value.
        assert_eq!(format_slider_value(0.0, (0.0, 1.0)), "0%");
        assert_eq!(format_slider_value(0.75, (0.0, 1.0)), "75%");
        assert_eq!(format_slider_value(0.426, (0.0, 1.0)), "43%");
        assert_eq!(format_slider_value(1.0, (0.0, 1.0)), "100%");
        // Custom range: one decimal of the raw value, even when the value is within 0..=1.
        assert_eq!(format_slider_value(0.5, (0.0, 100.0)), "0.5");
        assert_eq!(format_slider_value(12.34, (0.0, 100.0)), "12.3");
        assert_eq!(format_slider_value(100.0, (0.0, 100.0)), "100.0");
        assert_eq!(format_slider_value(-12.34, (-50.0, 50.0)), "-12.3");
        // A unit-width range with a non-zero origin is not the unit range.
        assert_eq!(format_slider_value(0.5, (-0.5, 0.5)), "0.5");
        // The helpers use the state's configured range.
        let unit = SliderState::new(0.25);
        let custom = SliderState::with_range(25.0, 0.0, 100.0);
        assert_eq!(unit.range(), (0.0, 1.0));
        assert_eq!(
            format_slider_value(unit.animated_value(), unit.range()),
            "25%"
        );
        assert_eq!(custom.range(), (0.0, 100.0));
        assert_eq!(
            format_slider_value(custom.animated_value(), custom.range()),
            "25.0"
        );
    }
}
