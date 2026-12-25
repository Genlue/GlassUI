//! Physics spring solver mirroring `GlassMotion.kt` (Folme damping + response period).

use std::f32::consts::TAU;

/// Spring parameters specified by damping ratio and undamped period in seconds.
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
            threshold: 0.0015,
        }
    }

    /// Navigation indicator leading edge (`GlassMotion.navIndicator`).
    pub const NAV_LEADING: Self = Self::new(0.70, 0.40);
    /// Navigation indicator trailing edge (`GlassMotion.navIndicatorTrail`).
    pub const NAV_TRAILING: Self = Self::new(0.75, 0.50);
    /// Critically damped drag follower (`GlassMotion.navDragFollow`).
    pub const NAV_DRAG: Self = Self::new(1.0, 0.15);
    /// Pressed feedback enter (`GlassMotion.pressDown`).
    pub const PRESS_DOWN: Self = Self::new(0.99, 0.15);
    /// Pressed feedback release (`GlassMotion.pressUp`).
    pub const PRESS_UP: Self = Self::new(0.99, 0.30);
    /// Pill lens press spring.
    pub const PILL_PRESS: Self = Self::new(0.72, 0.32);
    /// Popup / dialog / context menu enter & exit.
    pub const POPUP_ENTER: Self = Self::new(0.80, 0.28);
    pub const POPUP_EXIT: Self = Self::new(0.95, 0.20);
    /// Split view sidebar/inspector expand/collapse.
    pub const PANEL_TOGGLE: Self = Self::new(0.85, 0.32);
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
