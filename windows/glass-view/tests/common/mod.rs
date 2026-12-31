//! Shared helpers for the headless `glass-view` integration tests (no GPU needed).

#![allow(dead_code)] // each integration test crate only uses a subset of these helpers

use glass_view::layout::FakeTextMeasure;
use glass_view::prelude::State;

/// Fresh fake text measurer (0.5 x font-size per char, see `FakeTextMeasure`).
pub fn fake() -> FakeTextMeasure {
    FakeTextMeasure::default()
}

/// Tight float comparison (delta < 0.6) for dp geometry assertions.
pub fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.6
}

/// Slightly looser float comparison (delta < 0.75) used by the finalizer / limits batches.
pub fn approx_tol(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.75
}

/// `(flag, id, id, id)` state tuple shared by the popover / sheet / menu test apps.
pub type BoolIntIntIntStates = (State<bool>, State<i32>, State<i32>, State<i32>);
