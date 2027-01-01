//! SwiftUI 27 physics spring solver mirroring `Spring(duration:bounce:)`.
//!
//! Uses Apple's exact perceptual duration + bounce parameterization:
//! - `.smooth(duration:)` -> `bounce = 0.0` (critically damped, zero overshoot)
//! - `.snappy(duration:)` -> `bounce = 0.15` (crisp subtle snap)
//! - `.bouncy(duration:)` -> `bounce = 0.30` (energetic elasticity)

use std::f32::consts::TAU;

/// Spring parameters specified by damping ratio and undamped period (`duration`) in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringParams {
    pub damping: f32,
    pub response: f32,
    pub threshold: f32,
}

impl SpringParams {
    pub const fn new(damping: f32, response: f32) -> Self {
        Self {
            damping,
            response,
            threshold: 0.001,
        }
    }

    /// Exact SwiftUI `Spring(duration:bounce:)` mapping (`mass = 1.0`).
    /// - `bounce == 0.0` -> critically damped (`damping = 1.0`, `.smooth`)
    /// - `bounce == 0.15` -> subtle snap (`damping = 0.85`, `.snappy`)
    /// - `bounce == 0.30` -> playful bounce (`damping = 0.70`, `.bouncy`)
    /// - `bounce < 0.0` -> overdamped (`damping = 1.0 / (1.0 + bounce)`)
    pub const fn swiftui(duration: f32, bounce: f32) -> Self {
        let damping = if bounce >= 0.0 {
            let d = 1.0 - bounce;
            if d < 0.05 { 0.05 } else { d }
        } else {
            let denom = 1.0 + bounce;
            if denom < 0.05 { 20.0 } else { 1.0 / denom }
        };
        Self {
            damping,
            response: duration,
            threshold: 0.001,
        }
    }

    /// SwiftUI `.smooth` preset (`bounce = 0.0`).
    pub const fn smooth(duration: f32) -> Self {
        Self::swiftui(duration, 0.0)
    }

    /// SwiftUI `.snappy` preset (`bounce = 0.15`).
    pub const fn snappy(duration: f32) -> Self {
        Self::swiftui(duration, 0.15)
    }

    /// SwiftUI `.bouncy` preset (`bounce = 0.30`).
    pub const fn bouncy(duration: f32) -> Self {
        Self::swiftui(duration, 0.30)
    }

    // Core SwiftUI 27 semantic presets (zero arbitrary micro-motion bounce on utility chrome).
    pub const SMOOTH: Self = Self::smooth(0.35);
    pub const SNAPPY: Self = Self::snappy(0.28);
    pub const BOUNCY: Self = Self::bouncy(0.40);

    // Navigation & selection indicators
    pub const NAV_LEADING: Self = Self::swiftui(0.30, 0.06);
    pub const NAV_TRAILING: Self = Self::swiftui(0.36, 0.02);
    pub const NAV_DRAG: Self = Self::smooth(0.14);
    pub const SEGMENT_SLIDE: Self = Self::smooth(0.26);

    // Interactive press feedback (decisive tactile swell on press, fluid elastic recovery on release)
    pub const PRESS_DOWN: Self = Self::smooth(0.11);
    pub const PRESS_UP: Self = Self::swiftui(0.34, 0.42);

    // Thumb & glass lens controls
    pub const TOGGLE_SWITCH: Self = Self::swiftui(0.28, 0.14);
    pub const PILL_PRESS: Self = Self::swiftui(0.28, 0.16);

    // Overlays & presentations (critically damped fade + gentle motion, ZERO 90% pop-in or overshoot bloat)
    pub const POPUP_ENTER: Self = Self::smooth(0.20);
    pub const POPUP_EXIT: Self = Self::smooth(0.14);
    pub const MENU_ENTER: Self = Self::smooth(0.11);
    pub const MENU_EXIT: Self = Self::smooth(0.08);
    pub const SHEET_ENTER: Self = Self::smooth(0.34);
    pub const SHEET_EXIT: Self = Self::smooth(0.22);
    pub const ALERT_ENTER: Self = Self::smooth(0.22);
    pub const ALERT_EXIT: Self = Self::smooth(0.15);
    pub const PALETTE_ENTER: Self = Self::smooth(0.20);
    pub const PALETTE_EXIT: Self = Self::smooth(0.14);
    pub const TOAST_ENTER: Self = Self::swiftui(0.28, 0.08);
    pub const TOAST_EXIT: Self = Self::smooth(0.18);
    pub const TOOLTIP_FADE: Self = Self::smooth(0.16);

    // Structural layout containers
    pub const PANEL_TOGGLE: Self = Self::smooth(0.30);
    pub const DISCLOSURE: Self = Self::smooth(0.28);
    pub const GLASS_MORPH: Self = Self::swiftui(0.36, 0.14);
}

/// Scalar damped harmonic oscillator using semi-implicit Euler substepping for rock-solid stability.
#[derive(Debug, Clone, Copy)]
pub struct SpringValue {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
}

impl SpringValue {
    #[inline]
    pub const fn new(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
        }
    }

    #[inline]
    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    #[inline]
    pub fn is_settled(&self, threshold: f32) -> bool {
        (self.target - self.value).abs() <= threshold && self.velocity.abs() <= threshold * 2.0
    }

    /// Advances the spring by `dt` seconds. Returns `true` if still animating.
    pub fn step(&mut self, dt: f32, params: SpringParams) -> bool {
        let dt = dt.clamp(0.0, 0.05);
        if dt <= 0.0 {
            return !self.is_settled(params.threshold);
        }
        let omega = TAU / params.response.max(0.01);
        let stiffness = omega * omega;
        let damping = 2.0 * params.damping.max(0.05) * omega;

        // Substep so stiff springs never explode even at 60 Hz or hitches.
        let steps = 4;
        let sub_dt = dt / steps as f32;
        for _ in 0..steps {
            let accel = -stiffness * (self.value - self.target) - damping * self.velocity;
            self.velocity += accel * sub_dt;
            self.value += self.velocity * sub_dt;
        }

        if self.is_settled(params.threshold) {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }
}

/// Shared tactile click/press feedback state machine with minimum hold pulse.
///
/// Matches SwiftUI 27's actual press feel: pressing **swells** the control first
/// (`scale` rises above `1.0` — `1.0 -> 1.085` by default) and then springs back to rest
/// with a gentle elastic rebound (`PRESS_UP`). A brief 30–60 ms click still reaches a
/// clear, satisfying peak expansion before settling.
#[derive(Debug, Clone, Copy)]
pub struct PressFeedback {
    pub scale: SpringValue,
    pub amount: SpringValue,
    pub down: bool,
    pub hold_remaining: f32,
    pub min_hold_secs: f32,
    pub scale_depth: f32,
}

impl Default for PressFeedback {
    fn default() -> Self {
        Self::new()
    }
}

impl PressFeedback {
    /// Default press swell depth (`1.0 -> 1.085`, unmistakable on compact chrome capsules & buttons).
    /// Pressing grows the control by this factor, then the release spring recovers to `1.0`.
    pub const DEFAULT_SCALE_DEPTH: f32 = 0.085;
    /// Default minimum press hold (seconds) so instant mouse clicks reach ~98% peak expansion.
    pub const DEFAULT_MIN_HOLD_SECS: f32 = 0.105;

    pub const fn new() -> Self {
        Self::with_tuning(Self::DEFAULT_SCALE_DEPTH, Self::DEFAULT_MIN_HOLD_SECS)
    }

    pub const fn with_tuning(scale_depth: f32, min_hold_secs: f32) -> Self {
        Self {
            scale: SpringValue::new(1.0),
            amount: SpringValue::new(0.0),
            down: false,
            hold_remaining: 0.0,
            min_hold_secs,
            scale_depth,
        }
    }

    /// Call on pointer down. Arms the minimum hold timer so brief clicks always bloom clearly.
    #[inline]
    pub fn press(&mut self) {
        self.down = true;
        self.hold_remaining = self.min_hold_secs;
    }

    /// Call on pointer up. Rebound starts once any remaining hold time expires.
    #[inline]
    pub fn release(&mut self) {
        self.down = false;
    }

    /// Immediately resets to resting state.
    #[inline]
    pub fn snap_rest(&mut self) {
        self.down = false;
        self.hold_remaining = 0.0;
        self.scale.snap(1.0);
        self.amount.snap(0.0);
    }

    /// Immediately snaps to the fully-held pressed state (`down` must already be `true`):
    /// the control sits at its full `1.0 + scale_depth` swell with `amount = 1.0`. Used by
    /// deterministic captures that hold a pointer down (`--press x,y`) and by
    /// `Runtime::settle_animations`, so a held press is never snapped back to rest.
    #[inline]
    pub fn snap_pressed(&mut self) {
        debug_assert!(self.down, "snap_pressed() requires an active press");
        self.hold_remaining = 0.0;
        self.scale.snap(1.0 + self.scale_depth);
        self.amount.snap(1.0);
    }

    /// Advances the feedback springs. Returns `true` while pressed, held, or rebounding.
    pub fn step(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.0, 0.05);
        if self.hold_remaining > 0.0 {
            self.hold_remaining = (self.hold_remaining - dt).max(0.0);
        }
        let engaged = self.down || self.hold_remaining > 0.0;
        // Press *expands*: target sits above rest (`1.0 + scale_depth`), release springs back to `1.0`.
        self.scale.target = if engaged { 1.0 + self.scale_depth } else { 1.0 };
        self.amount.target = if engaged { 1.0 } else { 0.0 };
        let params = if engaged {
            SpringParams::PRESS_DOWN
        } else {
            SpringParams::PRESS_UP
        };
        let a = self.scale.step(dt, params);
        let amt_params = SpringParams {
            threshold: (params.threshold / self.scale_depth.max(0.05)).max(0.005),
            ..params
        };
        let b = self.amount.step(dt, amt_params);
        engaged || a || b
    }

    /// Returns `true` while a press or its rebound tail is still visibly in progress.
    #[inline]
    pub fn is_active(&self) -> bool {
        let amt_thresh = (SpringParams::PRESS_UP.threshold / self.scale_depth.max(0.05)).max(0.005);
        self.down
            || self.hold_remaining > 0.0
            || !self.scale.is_settled(SpringParams::PRESS_UP.threshold)
            || !self.amount.is_settled(amt_thresh)
    }

    /// Computes a custom-depth scale sharing this press spring's swell + rebound curve.
    ///
    /// `depth` is the swell amount: at full press the result is `1.0 + depth` (e.g. `depth = 0.085`
    /// → `1.085`), then it springs back to `1.0`. The amount is clamped to `-0.15..=1.2`: the
    /// upper bound guards against oversized overshoot, the small negative allowance keeps the
    /// natural release undershoot (~-10.7% at the default `PRESS_UP` bounce → `1.0 - 0.009`),
    /// mirroring what the built-in `scale` spring does on its own rebound.
    #[inline]
    pub fn scale_for_depth(&self, depth: f32) -> f32 {
        let swell = self.amount.value.clamp(-0.15, 1.2);
        1.0 + depth * swell
    }
}

/// Elastic capsule indicator combining faster leading edge and slower trailing edge.
#[derive(Debug, Clone, Copy)]
pub struct ElasticPillState {
    pub left: SpringValue,
    pub right: SpringValue,
    pub press: SpringValue,
    pub last_target_index: usize,
}

impl ElasticPillState {
    pub fn new(initial_left: f32, initial_right: f32, index: usize) -> Self {
        Self {
            left: SpringValue::new(initial_left),
            right: SpringValue::new(initial_right),
            press: SpringValue::new(0.0),
            last_target_index: index,
        }
    }

    pub fn set_target(&mut self, left: f32, right: f32, index: usize, dragging: bool) {
        self.left.target = left;
        self.right.target = right;
        self.last_target_index = index;
        if dragging {
            let _ = self.left.step(0.0, SpringParams::NAV_DRAG);
        }
    }

    pub fn step(&mut self, dt: f32, pressed: bool, dragging: bool) -> bool {
        let moving_right = self.left.target >= self.left.value;
        let (left_p, right_p) = if dragging {
            (SpringParams::NAV_DRAG, SpringParams::NAV_DRAG)
        } else if moving_right {
            (SpringParams::NAV_TRAILING, SpringParams::NAV_LEADING)
        } else {
            (SpringParams::NAV_LEADING, SpringParams::NAV_TRAILING)
        };
        let a = self.left.step(dt, left_p);
        let b = self.right.step(dt, right_p);
        self.press.target = if pressed { 1.0 } else { 0.0 };
        let c = self.press.step(dt, SpringParams::PILL_PRESS);
        a || b || c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SwiftUI 27 press direction: pressed controls *grow* first (`scale > 1.0`), then the
    /// release spring recovers to rest `1.0`. Swell and recovery are both asserted with numbers.
    #[test]
    fn snap_pressed_holds_full_swell_and_snap_rest_returns() {
        let mut pf = PressFeedback::new();
        assert_eq!(pf.scale_for_depth(PressFeedback::DEFAULT_SCALE_DEPTH), 1.0);
        pf.press();
        pf.snap_pressed();
        let held = pf.scale_for_depth(PressFeedback::DEFAULT_SCALE_DEPTH);
        assert!((held - 1.085).abs() < 1e-6, "held scale {held}");
        assert!(pf.down);
        // Settling a held press keeps it held; it must not collapse to rest.
        let mut settled = PressFeedback::new();
        settled.press();
        settled.step(1.0 / 60.0);
        settled.snap_pressed();
        assert!(
            settled.scale_for_depth(PressFeedback::DEFAULT_SCALE_DEPTH) > 1.08,
            "held press must stay swollen"
        );
        pf.release();
        pf.snap_rest();
        assert_eq!(pf.scale_for_depth(PressFeedback::DEFAULT_SCALE_DEPTH), 1.0);
        assert!(!pf.down);
    }

    #[test]
    fn press_swells_above_one_then_recovers_to_rest() {
        let mut pf = PressFeedback::new();
        assert_eq!(pf.scale.value, 1.0, "rest scale must be exactly 1.0");

        // Press and advance 50 ms: the control must have EXPANDED (scale > 1.0), never shrunk.
        pf.press();
        let mut swell = 0.0_f32;
        let mut lowest = f32::MAX;
        for _ in 0..5 {
            pf.step(0.01);
            swell = swell.max(pf.scale.value);
            lowest = lowest.min(pf.scale.value);
        }
        assert!(swell > 1.0, "press must expand first (scale > 1.0); peak after 50 ms = {swell}");
        assert!(lowest >= 1.0, "press must never dip below rest; lowest = {lowest}");
        assert!(
            swell <= 1.0 + PressFeedback::DEFAULT_SCALE_DEPTH + 0.001,
            "swell must stay near 1.0 + depth ({:.3}); peak = {swell}",
            1.0 + PressFeedback::DEFAULT_SCALE_DEPTH
        );
        // Custom depths (runtime passes `scale_for_depth(0.085)` to every button) swell too.
        let custom_50ms = pf.scale_for_depth(0.085);
        assert!(custom_50ms > 1.0, "scale_for_depth must expand while pressed, got {custom_50ms}");

        // Hold to the peak, then release: the spring recovers back to rest 1.0.
        for _ in 0..15 {
            pf.step(0.01);
        }
        let held_peak = pf.scale.value;
        assert!(
            (held_peak - (1.0 + PressFeedback::DEFAULT_SCALE_DEPTH)).abs() < 0.002,
            "held press should sit at 1.0 + depth (1.085), got {held_peak}"
        );
        let custom_held = pf.scale_for_depth(0.085);
        assert!(
            (custom_held - 1.085).abs() < 0.002,
            "custom depth held press should sit at 1.085, got {custom_held}"
        );

        pf.release();
        let mut rebound_min = f32::MAX;
        let mut rebound_max = f32::MIN;
        for _ in 0..80 {
            pf.step(0.01);
            rebound_min = rebound_min.min(pf.scale.value);
            rebound_max = rebound_max.max(pf.scale.value);
        }
        assert!(rebound_max <= held_peak + 1.0e-4, "release must not grow past the held peak; {rebound_max} > {held_peak}");
        assert!(
            rebound_min < 1.0 && rebound_min > 0.98,
            "elastic recovery may undershoot rest by ~1% (never the old 0.915 collapse), got {rebound_min}"
        );
        assert!(
            (pf.scale.value - 1.0).abs() <= 0.001,
            "release must settle back to 1.0, got {}",
            pf.scale.value
        );
        assert!((pf.scale_for_depth(0.085) - 1.0).abs() <= 0.002);
        assert!(
            !pf.is_active(),
            "expected press feedback to settle within 800 ms (scale={}, vel={}, amt={})",
            pf.scale.value,
            pf.scale.velocity,
            pf.amount.value
        );
    }

    /// A brief 40 ms click still reaches a clear swell peak before recovering (min-hold pulse).
    #[test]
    fn quick_click_reaches_clear_swell_peak_and_recovers() {
        let mut pf = PressFeedback::new();
        pf.press();
        for _ in 0..4 {
            pf.step(0.01);
        }
        pf.release();

        let mut max_scale = 1.0_f32;
        let mut min_scale = f32::MAX;
        let mut first_frames = Vec::new();
        for i in 0..80 {
            pf.step(0.01);
            max_scale = max_scale.max(pf.scale.value);
            min_scale = min_scale.min(pf.scale.value);
            if i < 4 {
                first_frames.push(pf.scale.value);
            }
        }
        assert!(max_scale > 1.05, "expected clear expansion peak, got {max_scale}");
        assert!(first_frames.iter().any(|&s| s > 1.0), "first frames must expand, got {first_frames:?}");
        assert!(min_scale > 0.98, "rebound must stay gentle (no 8.5% collapse), got {min_scale}");
        assert!(
            (pf.scale.value - 1.0).abs() <= 0.001,
            "must return to 1.0, got {}",
            pf.scale.value
        );
        assert!(
            !pf.is_active(),
            "expected press feedback to settle within 840 ms (scale={}, vel={}, amt={})",
            pf.scale.value,
            pf.scale.velocity,
            pf.amount.value
        );
    }
}
