//! Verbatim port of `Walifun/Smooth-U/crates/core/src/live.rs`.
use glass_core::Rect;
use std::time::Duration;

/// Left, top, width and height in pixels.
pub type Area = (i32, i32, i32, i32);

/// Areas grow in steps of this, so that glass on the move does not ask for a new one with every frame.
const STEP: f32 = 8.0;

/// One area around all of these, with some room for what the edges bend into view. It never leaves the screen.
pub fn around(glass: impl IntoIterator<Item = Rect>, room: f32, screen: (i32, i32)) -> Option<Area> {
    let mut all: Option<[f32; 4]> = None;
    for r in glass.into_iter().filter(|r| r.w >= 1.0 && r.h >= 1.0) {
        let b = [r.x, r.y, r.right(), r.bottom()];
        all = Some(all.map_or(b, |a| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]));
    }
    let [l, t, r, b] = all?;
    let down = |v: f32, most: i32| (((v - room) / STEP).floor() * STEP).clamp(0.0, most as f32) as i32;
    let up = |v: f32, most: i32| (((v + room) / STEP).ceil() * STEP).clamp(0.0, most as f32) as i32;
    let (x, y) = (down(l, screen.0), down(t, screen.1));
    let (w, h) = (up(r, screen.0) - x, up(b, screen.1) - y);
    (w > 0 && h > 0).then_some((x, y, w, h))
}

/// The same for something that follows the pointer: always as large, with room on all sides.
pub fn roaming(r: Rect, screen: (i32, i32)) -> Area {
    const SIZE: (i32, i32) = (704, 512);
    const LEAP: f32 = 128.0;
    let (w, h) = (SIZE.0.min(screen.0), SIZE.1.min(screen.1));
    let at = |mid: f32, size: i32, most: i32| {
        (((mid - size as f32 / 2.0) / LEAP).round() * LEAP).clamp(0.0, (most - size) as f32) as i32
    };
    (at(r.center_x(), w, screen.0), at(r.center_y(), h, screen.1), w, h)
}

/// The smallest area in which two pictures of the same size differ. Four bytes a pixel, `w` pixels a row.
pub fn changed(old: &[u8], new: &[u8], w: usize) -> Option<Area> {
    let row = w * 4;
    if row == 0 || old.len() != new.len() {
        return None;
    }
    let (mut top, mut bottom, mut left, mut right) = (None, 0, w, 0);
    for (y, (a, b)) in old.chunks_exact(row).zip(new.chunks_exact(row)).enumerate() {
        if a == b {
            continue;
        }
        top.get_or_insert(y);
        bottom = y + 1;
        if a[..left * 4] != b[..left * 4] {
            left = (0..left)
                .find(|x| a[x * 4..x * 4 + 4] != b[x * 4..x * 4 + 4])
                .unwrap_or(left);
        }
        if a[right * 4..] != b[right * 4..] {
            right = (right..w)
                .rev()
                .find(|x| a[x * 4..x * 4 + 4] != b[x * 4..x * 4 + 4])
                .map_or(right, |x| x + 1);
        }
    }
    top.map(|t| (left as i32, t as i32, (right - left) as i32, (bottom - t) as i32))
}

/// Those rows and columns of a picture `w` pixels wide.
pub fn cut(from: &[u8], w: usize, (x, y, aw, ah): Area) -> Vec<u8> {
    let (x, y, aw, ah) = (x as usize, y as usize, aw as usize, ah as usize);
    let mut out = Vec::with_capacity(aw * ah * 4);
    for r in y..y + ah {
        out.extend_from_slice(&from[(r * w + x) * 4..(r * w + x + aw) * 4]);
    }
    out
}

/// Is all of `b` in `a`?
pub fn holds(a: Area, b: Area) -> bool {
    a.0 <= b.0 && a.1 <= b.1 && a.0 + a.2 >= b.0 + b.2 && a.1 + a.3 >= b.1 + b.3
}

pub fn touch(a: Area, b: Area) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// How long to wait before the next look.
#[derive(Clone, Copy, Debug)]
pub struct Pace {
    still: u32,
    busy: u32,
    moving: Duration,
    resting: Duration,
}

impl Pace {
    const PATIENCE: u32 = 30;
    const BUSY: u32 = 3;
    const GAP: u32 = 8;

    pub fn new(moving: Duration, resting: Duration) -> Pace {
        Pace {
            still: 0,
            busy: 0,
            moving,
            resting,
        }
    }
    pub fn wake(&mut self) {
        self.still = 0;
    }
    pub fn next(&mut self, changed: bool) -> Duration {
        self.still = if changed { 0 } else { self.still.saturating_add(1) };
        if changed {
            self.busy = self.busy.saturating_add(1);
        } else if self.still >= Self::GAP {
            self.busy = 0;
        }
        if self.busy >= Self::BUSY {
            Duration::ZERO
        } else if self.still < Self::PATIENCE {
            self.moving
        } else {
            self.resting
        }
    }
}

/// Whether changes come faster than one magnifier can follow with ease.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rush {
    times: [Option<Duration>; Rush::MANY],
    at: usize,
}

impl Rush {
    const MANY: usize = 8;
    const WITHIN: Duration = Duration::from_millis(200);
    pub fn changed(&mut self, now: Duration) {
        self.times[self.at] = Some(now);
        self.at = (self.at + 1) % Self::MANY;
    }
    pub fn fast(&self, now: Duration) -> bool {
        self.times[self.at].is_some_and(|t| now.saturating_sub(t) <= Self::WITHIN)
    }
}
