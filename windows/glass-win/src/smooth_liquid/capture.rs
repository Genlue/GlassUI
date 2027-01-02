//! Verbatim port of `Smooth-U`'s live screen capture engine:
//! - `MagCapture` from `crates/platform/src/wallpaper.rs`
//! - `Magnifiers`, `glass_worker`, `glass_loop` from `crates/shell/src/jobs.rs`
//!
//! Uses `MW_FILTERMODE_EXCLUDE` (keeps app visible in `Win+Shift+S` / OBS),
//! 3-instance round-robin `Magnifiers`, isolated `--smooth-glass-worker` subprocess,
//! `u16`-framed binary header + raw BGRA dirty rects, `GLASS_PENDING` backpressure,
//! dynamic `timeBeginPeriod(1)`, and `DwmFlush()`.

use super::live::{self, Area, Pace, Rush};
use std::collections::HashMap;
use std::io::{BufReader, Read, Write};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{w, BOOL};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Posted to owner HWND whenever `Msg::GlassFrame` patches are ready.
pub const WM_SMOOTH_GLASS_FRAME: u32 = 0x8000 + 0x518;

fn glance(bgra: &[u8]) -> u64 {
    bgra.as_chunks::<4>()
        .0
        .iter()
        .step_by(101)
        .fold(bgra.len() as u64, |n, p| {
            (n ^ u32::from_le_bytes(*p) as u64).wrapping_mul(0x0100_0000_01b3)
        })
}

const DOUBT: u32 = 4;
const MW_FILTERMODE_EXCLUDE: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
struct MagImageHeader {
    width: u32,
    height: u32,
    format: [u8; 16],
    stride: u32,
    offset: u32,
    cb_size: usize,
}

type MagImageScalingCallback = Option<
    unsafe extern "system" fn(
        hwnd: HWND,
        srcdata: *mut std::ffi::c_void,
        srcheader: MagImageHeader,
        destdata: *mut std::ffi::c_void,
        destheader: MagImageHeader,
        unclipped: RECT,
        clipped: RECT,
        dirty: *mut std::ffi::c_void,
    ) -> BOOL,
>;

#[link(name = "magnification", kind = "raw-dylib")]
extern "system" {
    fn MagInitialize() -> BOOL;
    fn MagUninitialize() -> BOOL;
    fn MagSetWindowSource(hwnd: HWND, rect: RECT) -> BOOL;
    fn MagSetWindowFilterList(
        hwnd: HWND,
        dw_filter_mode: u32,
        count: i32,
        phwnd: *const HWND,
    ) -> BOOL;
    fn MagSetImageScalingCallback(hwnd: HWND, callback: MagImageScalingCallback) -> BOOL;
}

thread_local! {
    static MAG_INIT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static MAG_BUF: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static MAG_WANT: std::cell::Cell<(i32, i32)> = const { std::cell::Cell::new((0, 0)) };
    static MAG_GOT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

unsafe extern "system" fn mag_scaling_cb(
    _hwnd: HWND,
    srcdata: *mut std::ffi::c_void,
    srcheader: MagImageHeader,
    _destdata: *mut std::ffi::c_void,
    _destheader: MagImageHeader,
    _unclipped: RECT,
    _clipped: RECT,
    _dirty: *mut std::ffi::c_void,
) -> BOOL {
    if srcdata.is_null() || srcheader.width == 0 || srcheader.height == 0 {
        return BOOL(1);
    }
    let (ww, wh) = MAG_WANT.get();
    if srcheader.width != ww as u32 || srcheader.height != wh as u32 {
        return BOOL(1);
    }
    let row_bytes = (srcheader.width as usize) * 4;
    let stride = srcheader.stride as usize;
    let offset = srcheader.offset as usize;
    let need = offset.saturating_add(stride.saturating_mul(srcheader.height as usize));
    if stride < row_bytes || need > srcheader.cb_size {
        return BOOL(1);
    }
    let dst_len = row_bytes * wh as usize;
    MAG_BUF.with_borrow_mut(|buf| {
        buf.resize(dst_len, 0);
        let base = (srcdata as *const u8).add(offset);
        if stride == row_bytes {
            std::ptr::copy_nonoverlapping(base, buf.as_mut_ptr(), dst_len);
        } else {
            for (r, row) in buf.chunks_exact_mut(row_bytes).enumerate() {
                std::ptr::copy_nonoverlapping(base.add(r * stride), row.as_mut_ptr(), row_bytes);
            }
        }
    });
    MAG_GOT.set(true);
    BOOL(1)
}

pub struct MagCapture {
    doubt: std::cell::Cell<u32>,
    place: std::cell::Cell<(i32, i32)>,
    seen: std::cell::Cell<u64>,
    w: i32,
    h: i32,
    host: HWND,
    mag: HWND,
    exclude: Vec<isize>,
}

impl MagCapture {
    pub fn new(w: i32, h: i32, exclude: &[isize]) -> Option<Self> {
        if w <= 0 || h <= 0 {
            return None;
        }
        unsafe {
            let count = MAG_INIT.get();
            if count == 0 && !MagInitialize().as_bool() {
                return None;
            }
            MAG_INIT.set(count + 1);
            let hinst = GetModuleHandleW(None).ok().map(Into::into);
            let host = match CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
                w!("Static"),
                w!("SmoothMagHost"),
                WS_POPUP,
                0,
                0,
                w,
                h,
                None,
                None,
                hinst,
                None,
            ) {
                Ok(hwnd) => hwnd,
                Err(_) => {
                    let c = MAG_INIT.get().saturating_sub(1);
                    MAG_INIT.set(c);
                    if c == 0 {
                        let _ = MagUninitialize();
                    }
                    return None;
                }
            };
            let _ = SetLayeredWindowAttributes(host, COLORREF(0), 0, LWA_ALPHA);
            let mag = match CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("Magnifier"),
                w!("SmoothMag"),
                WS_CHILD | WS_VISIBLE,
                0,
                0,
                w,
                h,
                Some(host),
                None,
                hinst,
                None,
            ) {
                Ok(hwnd) => hwnd,
                Err(_) => {
                    let _ = DestroyWindow(host);
                    let c = MAG_INIT.get().saturating_sub(1);
                    MAG_INIT.set(c);
                    if c == 0 {
                        let _ = MagUninitialize();
                    }
                    return None;
                }
            };
            if !MagSetImageScalingCallback(mag, Some(mag_scaling_cb)).as_bool() {
                let _ = DestroyWindow(host);
                let c = MAG_INIT.get().saturating_sub(1);
                MAG_INIT.set(c);
                if c == 0 {
                    let _ = MagUninitialize();
                }
                return None;
            }
            let mut cap = Self {
                w,
                h,
                host,
                mag,
                exclude: Vec::new(),
                doubt: std::cell::Cell::new(DOUBT),
                place: Default::default(),
                seen: Default::default(),
            };
            cap.set_excluded(exclude);
            Some(cap)
        }
    }

    pub fn set_excluded(&mut self, exclude: &[isize]) {
        if self.exclude == exclude {
            return;
        }
        self.exclude = exclude.to_vec();
        let mut list: Vec<HWND> = Vec::with_capacity(exclude.len() + 1);
        list.push(self.host);
        for &h in exclude {
            if h != 0 {
                list.push(HWND(h as _));
            }
        }
        unsafe {
            let _ = MagSetWindowFilterList(
                self.mag,
                MW_FILTERMODE_EXCLUDE,
                list.len() as i32,
                list.as_ptr(),
            );
        }
    }

    pub fn capture_into(&self, x: i32, y: i32, bgra: &mut Vec<u8>) -> bool {
        let needed = self.w as usize * self.h as usize * 4;
        bgra.resize(needed, 0);
        MAG_BUF.with_borrow_mut(|buf| std::mem::swap(buf, bgra));
        MAG_WANT.set((self.w, self.h));
        MAG_GOT.set(false);
        if self.place.replace((x, y)) != (x, y) {
            self.doubt.set(DOUBT);
        }
        let src = RECT {
            left: x,
            top: y,
            right: x + self.w,
            bottom: y + self.h,
        };
        let ok = unsafe { MagSetWindowSource(self.mag, src).as_bool() } && MAG_GOT.get();
        MAG_BUF.with_borrow_mut(|buf| std::mem::swap(buf, bgra));
        MAG_WANT.set((0, 0));
        if !ok || self.doubt.get() == DOUBT {
            self.doubt.set(self.doubt.get().saturating_sub(1));
            return false;
        }
        let seen = glance(bgra);
        if self.doubt.get() > 0 {
            if seen == self.seen.get()
                || bgra.as_chunks::<4>().0.iter().all(|p| p[..3] == [0, 0, 0])
            {
                self.doubt.set(self.doubt.get() - 1);
                return false;
            }
            self.doubt.set(0);
        }
        self.seen.set(seen);
        true
    }

    pub fn in_doubt(&self) -> bool {
        self.doubt.get() > 0
    }

    pub fn dims(&self) -> (i32, i32) {
        (self.w, self.h)
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        if (self.w, self.h) == (w, h) || w <= 0 || h <= 0 {
            return;
        }
        (self.w, self.h) = (w, h);
        self.doubt.set(DOUBT);
        unsafe {
            for win in [self.host, self.mag] {
                let _ = SetWindowPos(
                    win,
                    None,
                    0,
                    0,
                    w,
                    h,
                    SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW,
                );
            }
        }
    }

    pub fn listen() {
        let mut m = MSG::default();
        unsafe {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
    }
}

impl Drop for MagCapture {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.host);
            let c = MAG_INIT.get().saturating_sub(1);
            MAG_INIT.set(c);
            if c == 0 {
                let _ = MagUninitialize();
            }
        }
    }
}

// =====================================================================
// Verbatim `jobs.rs` glass_worker + glass_loop + 3-instance Magnifiers
// =====================================================================

pub struct GlassPiece {
    pub screen: isize,
    pub at: Area,
    pub epoch: u64,
    pub bgra: Vec<u8>,
}

pub type GlassAreas = [Option<Area>; 2];

#[derive(Clone, Default)]
struct GlassTarget {
    run: bool,
    screens: Vec<(isize, i32, i32, i32, i32)>,
    exclude: Vec<isize>,
    /// Optional per-slot exclude override (e.g. popup menu only excludes itself!).
    panel_exclude: Vec<isize>,
}

static GLASS_PENDING: AtomicBool = AtomicBool::new(false);
static GLASS_RUNNING: AtomicBool = AtomicBool::new(false);
static GLASS_TARGET: Mutex<Option<GlassTarget>> = Mutex::new(None);
static GLASS_AREAS: Mutex<Vec<(isize, GlassAreas)>> = Mutex::new(Vec::new());
static GLASS_SOON: Mutex<Option<Instant>> = Mutex::new(None);
const PANEL_LINGER: Duration = Duration::from_secs(30);
static GLASS_STIR: AtomicU64 = AtomicU64::new(0);
static GLASS_THREAD: Mutex<Option<std::thread::Thread>> = Mutex::new(None);
static GLASS_EPOCH: AtomicU64 = AtomicU64::new(1);
static CAPTURE_CHILD: Mutex<Option<Child>> = Mutex::new(None);
static GLASS_RX: Mutex<Option<mpsc::Receiver<Vec<GlassPiece>>>> = Mutex::new(None);

pub fn glass_epoch() -> u64 {
    GLASS_EPOCH.load(SeqCst)
}

fn glass_look() {
    if let Some(t) = GLASS_THREAD.lock().unwrap().as_ref() {
        t.unpark();
    }
}

pub fn glass_frame_done() {
    GLASS_PENDING.store(false, SeqCst);
    glass_look();
}

pub fn glass_stir() {
    GLASS_STIR.fetch_add(1, SeqCst);
    glass_look();
}

pub fn glass_from_scratch() {
    GLASS_EPOCH.fetch_add(1, SeqCst);
    glass_look();
}

pub fn glass_soon() {
    let before = GLASS_SOON.lock().unwrap().replace(Instant::now());
    if before.is_none_or(|t| t.elapsed() > PANEL_LINGER) {
        glass_look();
    }
}

pub fn set_glass_areas(areas: Vec<(isize, GlassAreas)>) -> bool {
    let mut now = GLASS_AREAS.lock().unwrap();
    if *now == areas {
        return false;
    }
    *now = areas;
    drop(now);
    glass_look();
    true
}

pub fn drain_glass_frames() -> Vec<GlassPiece> {
    let mut out = Vec::new();
    if let Some(rx) = GLASS_RX.lock().unwrap().as_ref() {
        while let Ok(mut batch) = rx.try_recv() {
            out.append(&mut batch);
        }
    }
    out
}

#[derive(Default)]
struct Magnifiers {
    all: Vec<MagCapture>,
    turn: usize,
    looks: u32,
    needed: Option<Instant>,
}

impl Magnifiers {
    const LINGER: Duration = Duration::from_secs(20);
    fn new(exclude: &[isize]) -> Self {
        Self {
            all: MagCapture::new(64, 64, exclude).into_iter().collect(),
            ..Default::default()
        }
    }
    fn next(&mut self, fast: bool, exclude: &[isize]) -> Option<&mut MagCapture> {
        self.looks = self.looks.saturating_add(1);
        if fast {
            self.needed = Some(Instant::now());
            if self.all.len() < 3 && self.looks > 6 {
                self.all.extend(MagCapture::new(64, 64, exclude));
                self.looks = 0;
            }
        } else if self.all.len() > 1 && self.needed.is_none_or(|t| t.elapsed() > Self::LINGER) {
            self.all.truncate(1);
        }
        self.turn = if self.all.len() == 3 {
            (self.turn + 1) % 3
        } else {
            0
        };
        self.all.get_mut(self.turn)
    }
}

struct Eye {
    area: Area,
    caps: Magnifiers,
    last: Vec<u8>,
    spare: Vec<u8>,
    pace: Pace,
    rush: Rush,
    due: Instant,
    roomy: Option<Instant>,
}

struct CaptureSession;
fn interrupt_capture() {
    if let Some(child) = CAPTURE_CHILD.lock().unwrap().as_mut() {
        let _ = child.kill();
    }
}
impl Drop for CaptureSession {
    fn drop(&mut self) {
        let child = CAPTURE_CHILD.lock().unwrap().take();
        if let Some(mut child) = child {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub fn set_glass_target(
    owner_hwnd: HWND,
    active: bool,
    screens: Vec<(isize, i32, i32, i32, i32)>,
    exclude: Vec<isize>,
    panel_exclude: Vec<isize>,
) {
    let run = active && !screens.is_empty();
    *GLASS_TARGET.lock().unwrap() = run.then_some(GlassTarget {
        run,
        screens,
        exclude,
        panel_exclude,
    });
    if !run {
        interrupt_capture();
        *GLASS_AREAS.lock().unwrap() = Vec::new();
        *GLASS_SOON.lock().unwrap() = None;
    }
    glass_look();
    if !run || GLASS_RUNNING.swap(true, SeqCst) {
        return;
    }
    let (tx, rx) = mpsc::channel();
    *GLASS_RX.lock().unwrap() = Some(rx);
    let raw_hwnd = owner_hwnd.0 as isize;
    let _ = std::thread::Builder::new()
        .name("glass-loop".into())
        .spawn(move || {
            *GLASS_THREAD.lock().unwrap() = Some(std::thread::current());
            loop {
                if glass_loop(raw_hwnd, &tx).is_err() && GLASS_TARGET.lock().unwrap().is_some() {
                    std::thread::park_timeout(Duration::from_secs(1));
                }
                let target = GLASS_TARGET.lock().unwrap();
                if target.as_ref().is_some_and(|t| t.run) {
                    continue;
                }
                *GLASS_THREAD.lock().unwrap() = None;
                GLASS_RUNNING.store(false, SeqCst);
                break;
            }
        });
}

/// Updates or inserts a single capture slot (`0` = sidebar behind main window, `1` = popup menu)
/// without wiping out the other slot's screen or exclude list.
pub fn upsert_glass_slot(
    owner_hwnd: HWND,
    screen_id: isize,
    rect: (i32, i32, i32, i32),
    slot: usize,
    area: Option<Area>,
    exclude: Vec<isize>,
) {
    let slot = slot.min(1);
    let mut t = GLASS_TARGET.lock().unwrap().clone().unwrap_or(GlassTarget {
        run: true,
        screens: Vec::new(),
        exclude: Vec::new(),
        panel_exclude: Vec::new(),
    });
    t.run = true;
    if let Some(pos) = t.screens.iter().position(|s| s.0 == screen_id) {
        t.screens[pos] = (screen_id, rect.0, rect.1, rect.2, rect.3);
    } else {
        t.screens.push((screen_id, rect.0, rect.1, rect.2, rect.3));
    }
    if slot == 0 {
        t.exclude = exclude;
    } else {
        t.panel_exclude = exclude;
    }
    *GLASS_TARGET.lock().unwrap() = Some(t);

    {
        let mut areas = GLASS_AREAS.lock().unwrap();
        if let Some(entry) = areas.iter_mut().find(|a| a.0 == screen_id) {
            entry.1[slot] = area;
        } else {
            let mut pair = [None; 2];
            pair[slot] = area;
            areas.push((screen_id, pair));
        }
    }

    glass_look();
    if GLASS_RUNNING.swap(true, SeqCst) {
        return;
    }
    let (tx, rx) = mpsc::channel();
    *GLASS_RX.lock().unwrap() = Some(rx);
    let raw_hwnd = owner_hwnd.0 as isize;
    let _ = std::thread::Builder::new()
        .name("glass-loop".into())
        .spawn(move || {
            *GLASS_THREAD.lock().unwrap() = Some(std::thread::current());
            loop {
                if glass_loop(raw_hwnd, &tx).is_err() && GLASS_TARGET.lock().unwrap().is_some() {
                    std::thread::park_timeout(Duration::from_secs(1));
                }
                let target = GLASS_TARGET.lock().unwrap();
                if target.as_ref().is_some_and(|t| t.run) {
                    continue;
                }
                *GLASS_THREAD.lock().unwrap() = None;
                GLASS_RUNNING.store(false, SeqCst);
                break;
            }
        });
}

/// Clears a single capture slot (`0` or `1`) on `screen_id` without disturbing other slots.
pub fn clear_glass_slot(screen_id: isize, slot: usize) {
    let slot = slot.min(1);
    {
        let mut areas = GLASS_AREAS.lock().unwrap();
        if let Some(entry) = areas.iter_mut().find(|a| a.0 == screen_id) {
            entry.1[slot] = None;
        }
    }
    glass_look();
}

pub fn stop_glass() {
    *GLASS_TARGET.lock().unwrap() = None;
    interrupt_capture();
    glass_look();
    let since = Instant::now();
    while GLASS_RUNNING.load(SeqCst) && since.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn byte_count((x, y, w, h): Area) -> std::io::Result<usize> {
    if x < 0
        || y < 0
        || !(1..=32768).contains(&w)
        || !(1..=32768).contains(&h)
        || (w as u64) * (h as u64) > 64 * 1024 * 1024
    {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok(w as usize * h as usize * 4)
}

fn read_header<R: Read>(r: &mut R) -> std::io::Result<Vec<u8>> {
    let mut len = [0; 2];
    r.read_exact(&mut len)?;
    let mut bytes = vec![0; u16::from_le_bytes(len) as usize];
    r.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn write_header<W: Write>(w: &mut W, data: &[u8]) -> std::io::Result<()> {
    let len = u16::try_from(data.len()).map_err(|_| std::io::ErrorKind::InvalidData)?;
    w.write_all(&len.to_le_bytes())?;
    w.write_all(data)
}

fn encode_request(
    screens: &[(isize, i32, i32, i32, i32)],
    exclude: &[isize],
    panel_exclude: &[isize],
    areas: &[(isize, GlassAreas)],
    epoch: u64,
    stir: u64,
    soon: bool,
) -> Vec<u8> {
    let mut b = Vec::with_capacity(256);
    b.extend_from_slice(&epoch.to_le_bytes());
    b.extend_from_slice(&stir.to_le_bytes());
    b.push(soon as u8);
    b.push(screens.len() as u8);
    for &(id, x, y, w, h) in screens {
        b.extend_from_slice(&(id as i64).to_le_bytes());
        b.extend_from_slice(&x.to_le_bytes());
        b.extend_from_slice(&y.to_le_bytes());
        b.extend_from_slice(&w.to_le_bytes());
        b.extend_from_slice(&h.to_le_bytes());
    }
    b.extend_from_slice(&(exclude.len() as u16).to_le_bytes());
    for &h in exclude {
        b.extend_from_slice(&(h as i64).to_le_bytes());
    }
    b.extend_from_slice(&(panel_exclude.len() as u16).to_le_bytes());
    for &h in panel_exclude {
        b.extend_from_slice(&(h as i64).to_le_bytes());
    }
    b.push(areas.len() as u8);
    for &(id, pair) in areas {
        b.extend_from_slice(&(id as i64).to_le_bytes());
        for slot in pair {
            match slot {
                Some((ax, ay, aw, ah)) => {
                    b.push(1);
                    b.extend_from_slice(&ax.to_le_bytes());
                    b.extend_from_slice(&ay.to_le_bytes());
                    b.extend_from_slice(&aw.to_le_bytes());
                    b.extend_from_slice(&ah.to_le_bytes());
                }
                None => b.push(0),
            }
        }
    }
    b
}

#[allow(clippy::type_complexity)]
fn decode_request(
    data: &[u8],
) -> std::io::Result<(
    Vec<(isize, i32, i32, i32, i32)>,
    Vec<isize>,
    Vec<isize>,
    Vec<(isize, GlassAreas)>,
    u64,
    u64,
    bool,
)> {
    let mut p = 0usize;
    fn take<'a>(d: &'a [u8], p: &mut usize, n: usize) -> std::io::Result<&'a [u8]> {
        if *p + n > d.len() {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        let s = &d[*p..*p + n];
        *p += n;
        Ok(s)
    }
    let u64v = |p: &mut usize| Ok::<u64, std::io::Error>(u64::from_le_bytes(take(data, p, 8)?.try_into().unwrap()));
    let i64v = |p: &mut usize| Ok::<i64, std::io::Error>(i64::from_le_bytes(take(data, p, 8)?.try_into().unwrap()));
    let i32v = |p: &mut usize| Ok::<i32, std::io::Error>(i32::from_le_bytes(take(data, p, 4)?.try_into().unwrap()));
    let u16v = |p: &mut usize| Ok::<u16, std::io::Error>(u16::from_le_bytes(take(data, p, 2)?.try_into().unwrap()));
    let u8v = |p: &mut usize| Ok::<u8, std::io::Error>(take(data, p, 1)?[0]);

    let epoch = u64v(&mut p)?;
    let stir = u64v(&mut p)?;
    let soon = u8v(&mut p)? != 0;
    let sc = u8v(&mut p)? as usize;
    if sc > 64 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut screens = Vec::with_capacity(sc);
    for _ in 0..sc {
        screens.push((
            i64v(&mut p)? as isize,
            i32v(&mut p)?,
            i32v(&mut p)?,
            i32v(&mut p)?,
            i32v(&mut p)?,
        ));
    }
    let ec = u16v(&mut p)? as usize;
    if ec > 256 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut exclude = Vec::with_capacity(ec);
    for _ in 0..ec {
        exclude.push(i64v(&mut p)? as isize);
    }
    let pec = u16v(&mut p)? as usize;
    if pec > 256 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut panel_exclude = Vec::with_capacity(pec);
    for _ in 0..pec {
        panel_exclude.push(i64v(&mut p)? as isize);
    }
    let ac = u8v(&mut p)? as usize;
    if ac > 64 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut areas = Vec::with_capacity(ac);
    for _ in 0..ac {
        let id = i64v(&mut p)? as isize;
        let mut pair = [None; 2];
        for s in &mut pair {
            if u8v(&mut p)? != 0 {
                *s = Some((
                    i32v(&mut p)?,
                    i32v(&mut p)?,
                    i32v(&mut p)?,
                    i32v(&mut p)?,
                ));
            }
        }
        areas.push((id, pair));
    }
    Ok((screens, exclude, panel_exclude, areas, epoch, stir, soon))
}

fn encode_reply(delay_us: u64, pieces: &[GlassPiece]) -> Vec<u8> {
    let mut b = Vec::with_capacity(12 + pieces.len() * 24);
    b.extend_from_slice(&delay_us.to_le_bytes());
    b.extend_from_slice(&(pieces.len() as u32).to_le_bytes());
    for p in pieces {
        b.extend_from_slice(&(p.screen as i64).to_le_bytes());
        b.extend_from_slice(&p.at.0.to_le_bytes());
        b.extend_from_slice(&p.at.1.to_le_bytes());
        b.extend_from_slice(&p.at.2.to_le_bytes());
        b.extend_from_slice(&p.at.3.to_le_bytes());
    }
    b
}

fn decode_reply(data: &[u8]) -> std::io::Result<(u64, Vec<(isize, Area)>)> {
    if data.len() < 12 {
        return Err(std::io::ErrorKind::UnexpectedEof.into());
    }
    let delay = u64::from_le_bytes(data[0..8].try_into().unwrap());
    let count = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
    if data.len() != 12 + count * 24 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut pieces = Vec::with_capacity(count);
    for i in 0..count {
        let o = 12 + i * 24;
        let id = i64::from_le_bytes(data[o..o + 8].try_into().unwrap()) as isize;
        let ax = i32::from_le_bytes(data[o + 8..o + 12].try_into().unwrap());
        let ay = i32::from_le_bytes(data[o + 12..o + 16].try_into().unwrap());
        let aw = i32::from_le_bytes(data[o + 16..o + 20].try_into().unwrap());
        let ah = i32::from_le_bytes(data[o + 20..o + 24].try_into().unwrap());
        pieces.push((id, (ax, ay, aw, ah)));
    }
    Ok((delay, pieces))
}

/// Verbatim `Smooth-U` `--glass-worker` loop.
pub fn glass_worker() -> std::io::Result<()> {
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    const MOVING: Duration = Duration::from_micros(16_600);
    let began = Instant::now();
    let mut eyes: HashMap<(isize, usize), Eye> = Default::default();
    let mut epoch = 0;
    let mut stirred = 0;
    let mut used: Option<Instant> = None;

    loop {
        let (screens, exclude, panel_exclude, areas, e, news, soon) =
            decode_request(&read_header(&mut input)?)?;
        for &(_, x, y, w, h) in &screens {
            if x.unsigned_abs() > 1_000_000
                || y.unsigned_abs() > 1_000_000
                || !(1..=65536).contains(&w)
                || !(1..=65536).contains(&h)
            {
                return Err(std::io::ErrorKind::InvalidData.into());
            }
        }
        for (_, pair) in &areas {
            for &area in pair.iter().flatten() {
                byte_count(area)?;
            }
        }
        MagCapture::listen();
        if e != epoch {
            epoch = e;
            eyes.values_mut().for_each(|e| {
                e.last.clear();
                e.due = Instant::now();
            });
        }
        eyes.retain(|k, _| screens.iter().any(|s| s.0 == k.0));

        let start = Instant::now();
        if std::mem::replace(&mut stirred, news) != news {
            for e in eyes.values_mut() {
                e.pace.wake();
                e.due = e.due.min(start);
            }
        }
        let mut next = start + Duration::from_millis(250);
        let mut out = vec![];
        for (id, x, y, w, h) in screens {
            let places = areas.iter().find(|a| a.0 == id).map_or([None; 2], |a| a.1);
            for (slot, place) in places.into_iter().enumerate() {
                let slot_ex = if slot == 1 && !panel_exclude.is_empty() {
                    panel_exclude.as_slice()
                } else {
                    exclude.as_slice()
                };
                let Some(area) = place.filter(|a| {
                    a.0.saturating_add(a.2) <= w && a.1.saturating_add(a.3) <= h
                }) else {
                    if let Some(e) = eyes.get_mut(&(id, slot)) {
                        if !e.last.is_empty() {
                            used = Some(start);
                        }
                        (e.last, e.spare, e.due) = (vec![], vec![], start);
                        e.caps.all.truncate(1);
                    }
                    if slot == 1 {
                        let soon = soon
                            || used.is_some_and(|t| {
                                start.saturating_duration_since(t) < PANEL_LINGER
                            });
                        let ready = eyes.contains_key(&(id, 1));
                        if soon && !ready {
                            let caps = Magnifiers::new(slot_ex);
                            for c in &caps.all {
                                c.capture_into(x, y, &mut vec![]);
                            }
                            eyes.insert(
                                (id, 1),
                                Eye {
                                    area: (0, 0, w, h),
                                    caps,
                                    last: vec![],
                                    spare: vec![],
                                    pace: Pace::new(MOVING, MOVING),
                                    rush: Rush::default(),
                                    due: start,
                                    roomy: None,
                                },
                            );
                        } else if !soon && ready {
                            eyes.remove(&(id, 1));
                        }
                    }
                    continue;
                };
                // Slot 0 (sidebar backdrop) sits behind heavy frost: once the captured region
                // has been still for ~0.5 s, poll it at 10 Hz instead of 30 Hz. A first change
                // is still picked up within 100 ms, while an idle desktop stops waking the
                // capture worker 30 times a second for nothing.
                let resting_ms = if slot == 0 { 100 } else { 33 };
                let pace = Pace::new(MOVING, Duration::from_millis(resting_ms));
                let eye = eyes.entry((id, slot)).or_insert_with(|| Eye {
                    area,
                    caps: Default::default(),
                    last: vec![],
                    spare: vec![],
                    pace,
                    rush: Rush::default(),
                    due: start,
                    roomy: None,
                });
                let smaller = eye.area != area && live::holds(eye.area, area);
                let since = *eye.roomy.get_or_insert(start);
                if !smaller {
                    eye.roomy = None;
                }
                if eye.area != area
                    && (!smaller
                        || eye.last.is_empty()
                        || start - since > Duration::from_millis(400))
                {
                    (eye.area, eye.pace, eye.due, eye.roomy) = (area, pace, start, None);
                    eye.last.clear();
                }
                let area = eye.area;
                if eye.due <= start {
                    let (ax, ay, aw, ah) = area;
                    if eye.caps.all.is_empty() {
                        eye.caps = Magnifiers::new(slot_ex);
                    }
                    let (mut news, mut again) = (None, false);
                    if let Some(c) =
                        eye.caps.next(slot == 0 && eye.rush.fast(began.elapsed()), slot_ex)
                    {
                        c.resize(aw, ah);
                        c.set_excluded(slot_ex);
                        if c.capture_into(
                            x.saturating_add(ax),
                            y.saturating_add(ay),
                            &mut eye.spare,
                        ) {
                            news = if eye.last.len() == eye.spare.len() {
                                live::changed(&eye.last, &eye.spare, aw as usize)
                            } else {
                                Some((0, 0, aw, ah))
                            };
                            std::mem::swap(&mut eye.last, &mut eye.spare);
                        } else {
                            again = c.in_doubt();
                        }
                    }
                    if let Some(n) = news {
                        out.push(GlassPiece {
                            screen: id,
                            epoch,
                            at: (ax + n.0, ay + n.1, n.2, n.3),
                            bgra: live::cut(&eye.last, aw as usize, n),
                        });
                    }
                    if news.is_some() {
                        eye.rush.changed(began.elapsed());
                    }
                    eye.due = if again {
                        start
                    } else {
                        start + eye.pace.next(news.is_some())
                    };
                }
                next = next.min(eye.due);
            }
        }
        let header = encode_reply(
            next.saturating_duration_since(start).as_micros() as u64,
            &out,
        );
        write_header(&mut output, &header)?;
        for piece in out {
            output.write_all(&piece.bgra)?;
        }
        output.flush()?;
    }
}

fn glass_loop(owner_hwnd: isize, tx: &mpsc::Sender<Vec<GlassPiece>>) -> std::io::Result<()> {
    #[link(name = "winmm", kind = "raw-dylib")]
    extern "system" {
        fn timeBeginPeriod(uperiod: u32) -> u32;
        fn timeEndPeriod(uperiod: u32) -> u32;
    }

    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg("--glass-worker")
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn()?;
    let mut input = BufReader::new(child.stdout.take().unwrap());
    let mut output = child.stdin.take().unwrap();
    *CAPTURE_CHILD.lock().unwrap() = Some(child);
    let _session = CaptureSession;
    let mut exact = false;
    let result = (|| -> std::io::Result<()> {
        loop {
            let t = GLASS_TARGET.lock().unwrap().clone().unwrap_or_default();
            if !t.run {
                break;
            }
            if GLASS_PENDING.load(SeqCst) {
                std::thread::park_timeout(Duration::from_millis(4));
                continue;
            }
            let start = Instant::now();
            let epoch = glass_epoch();
            let areas = GLASS_AREAS.lock().unwrap().clone();
            let soon = GLASS_SOON
                .lock()
                .unwrap()
                .is_some_and(|t| t.elapsed() < PANEL_LINGER);
            let req = encode_request(
                &t.screens,
                &t.exclude,
                &t.panel_exclude,
                &areas,
                epoch,
                GLASS_STIR.load(SeqCst),
                soon,
            );
            write_header(&mut output, &req)?;
            output.flush()?;
            let (delay, pieces) = decode_reply(&read_header(&mut input)?)?;
            let next = start + Duration::from_micros(delay.min(250_000));
            let mut out = Vec::new();
            for (screen, at) in pieces {
                let mut bgra = vec![0; byte_count(at)?];
                input.read_exact(&mut bgra)?;
                out.push(GlassPiece {
                    screen,
                    epoch,
                    at,
                    bgra,
                });
            }
            if !out.is_empty() {
                GLASS_PENDING.store(true, SeqCst);
                let _ = tx.send(out);
                unsafe {
                    let _ = PostMessageW(
                        Some(HWND(owner_hwnd as _)),
                        WM_SMOOTH_GLASS_FRAME,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
            let wait = next.saturating_duration_since(Instant::now());
            let fast = wait < Duration::from_millis(20);
            if fast != exact {
                unsafe {
                    if fast {
                        timeBeginPeriod(1);
                    } else {
                        timeEndPeriod(1);
                    }
                }
                exact = fast;
            }
            if !wait.is_zero() {
                std::thread::park_timeout(wait);
            } else if start.elapsed() > Duration::from_millis(3) {
                // A look takes until the next frame by itself.
            } else if unsafe { windows::Win32::Graphics::Dwm::DwmFlush() }.is_err() {
                std::thread::sleep(Duration::from_millis(7));
            }
        }
        Ok(())
    })();
    if exact {
        unsafe {
            timeEndPeriod(1);
        }
    }
    result
}
