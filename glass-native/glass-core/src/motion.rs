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

    // Interactive press feedback (decisive tactile sink, fluid elastic rebound on release)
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
/// Guarantees that even a brief 30–60 ms mouse click reaches a clear, satisfying peak
/// compression before smoothly rebounding with a gentle elastic spring (`PRESS_UP`).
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
    /// Default depression depth (`1.0 -> 0.915`, unmistakable on compact chrome capsules & buttons).
    pub const DEFAULT_SCALE_DEPTH: f32 = 0.085;
    /// Default minimum press hold (seconds) so instant mouse clicks reach ~98% peak compression.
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

    /// Advances the feedback springs. Returns `true` while pressed, held, or rebounding.
    pub fn step(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.0, 0.05);
        if self.hold_remaining > 0.0 {
            self.hold_remaining = (self.hold_remaining - dt).max(0.0);
        }
        let engaged = self.down || self.hold_remaining > 0.0;
        self.scale.target = if engaged { 1.0 - self.scale_depth } else { 1.0 };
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

    /// Computes a custom-depth scale sharing this press spring's rebound curve.
    #[inline]
    pub fn scale_for_depth(&self, depth: f32) -> f32 {
        1.0 - depth * self.amount.value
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

    #[test]
    fn quick_click_reaches_deep_peak_and_rebounds_elastically() {
        let mut pf = PressFeedback::new();
        pf.press();
        // Simulate a brief 40 ms mouse click (release before peak).
        for _ in 0..4 {
            pf.step(0.01);
        }
        pf.release();

        let mut min_scale = 1.0_f32;
        let mut max_scale = 1.0_f32;
        for _ in 0..80 {
            pf.step(0.01);
            min_scale = min_scale.min(pf.scale.value);
            max_scale = max_scale.max(pf.scale.value);
        }
        assert!(min_scale < 0.925, "expected clear depression, got {min_scale}");
        assert!(max_scale > 1.006, "expected gentle elastic overshoot, got {max_scale}");
        assert!(!pf.is_active(), "expected press feedback to settle within 840 ms (scale={}, vel={}, amt={})", pf.scale.value, pf.scale.velocity, pf.amount.value);
    }
}
