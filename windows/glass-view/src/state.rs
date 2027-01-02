//! Reactive state primitives: `State<T>` (shared handle) and `Binding<T>` (two-way).
//!
//! A `State` owns its value behind an `Rc<RefCell<_>>` plus a subscription signal.
//! Reading through [`State::get`] (or through a [`Binding`]) while the runtime is
//! executing `App::body` or syncing widgets automatically subscribes the runtime to
//! that state, so any later `set`/`update` marks the runtime dirty and wakes the host.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicU64, Ordering};

type Waker = Rc<dyn Fn()>;

static NEXT_SIGNAL_ID: AtomicU64 = AtomicU64::new(1);

/// Snapshot of a single `State` signal read during `App::body`, used by `Runtime` to skip
/// redundant rebuilds when no actually-read signal changed version (Charter 6.4).
#[derive(Clone)]
pub(crate) struct SignalRead {
    pub(crate) id: u64,
    pub(crate) version: u64,
    cell: Weak<Cell<u64>>,
}

impl SignalRead {
    #[inline]
    pub(crate) fn has_changed(&self) -> bool {
        match self.cell.upgrade() {
            Some(c) => c.get() != self.version,
            None => false,
        }
    }
}

thread_local! {
    static READ_LOG: RefCell<Option<Vec<SignalRead>>> = const { RefCell::new(None) };
    static TRACKER: RefCell<Option<Waker>> = const { RefCell::new(None) };
}

/// Runs `f` and returns both its result and the set of `State` signal IDs read during `f`
/// (lightweight observation for predictable dependency tracking, Charter 6.4).
pub fn observe_reads<R>(f: impl FnOnce() -> R) -> (R, HashSet<u64>) {
    let (out, reads) = observe_read_snapshots(f);
    let ids = reads.into_iter().map(|r| r.id).collect();
    (out, ids)
}

/// Runs `f` and captures deduplicated `(id, version, weak_cell)` snapshots of every `State`
/// read during `f`, enabling the runtime to skip rebuilds when no dependency changed.
pub(crate) fn observe_read_snapshots<R>(f: impl FnOnce() -> R) -> (R, Vec<SignalRead>) {
    let prev = READ_LOG.with(|log| log.borrow_mut().replace(Vec::new()));
    let out = f();
    let raw = READ_LOG.with(|log| {
        let cur = log.borrow_mut().take().unwrap_or_default();
        *log.borrow_mut() = prev;
        cur
    });
    let mut seen = HashSet::with_capacity(raw.len());
    let mut dedup = Vec::with_capacity(raw.len());
    for r in raw {
        if seen.insert(r.id) {
            dedup.push(r);
        }
    }
    (out, dedup)
}

/// Runs `f` with `waker` installed as the current dependency tracker.
pub(crate) fn track<R>(waker: Waker, f: impl FnOnce() -> R) -> R {
    let prev = TRACKER.with(|t| t.borrow_mut().replace(waker));
    let out = f();
    TRACKER.with(|t| *t.borrow_mut() = prev);
    out
}

fn track_read(signal: &Rc<StateSignal>) {
    READ_LOG.with(|log| {
        if let Some(vec) = log.borrow_mut().as_mut() {
            vec.push(SignalRead {
                id: signal.id,
                version: signal.version.get(),
                cell: Rc::downgrade(&signal.version),
            });
        }
    });
    if let Some(waker) = TRACKER.with(|t| t.borrow().clone()) {
        // The waker pointer uniquely identifies the runtime instance.
        let key = Rc::as_ptr(&waker) as *const () as usize;
        signal.subs.borrow_mut().insert(key, waker);
    }
}

struct StateSignal {
    id: u64,
    version: Rc<Cell<u64>>,
    subs: RefCell<HashMap<usize, Waker>>,
}

impl Default for StateSignal {
    fn default() -> Self {
        Self {
            id: NEXT_SIGNAL_ID.fetch_add(1, Ordering::Relaxed),
            version: Rc::new(Cell::new(1)),
            subs: RefCell::new(HashMap::new()),
        }
    }
}

impl StateSignal {
    fn notify(&self) {
        self.version.set(self.version.get().wrapping_add(1));
        let subs: Vec<Waker> = self.subs.borrow().values().cloned().collect();
        for w in subs {
            w();
        }
    }
}

/// Shared reactive value handle. Cloneable; all clones point at the same value.
///
/// Create with [`State::new`], `AppCx::use_state`, or `Cx::use_state`.
pub struct State<T> {
    inner: Rc<RefCell<T>>,
    signal: Rc<StateSignal>,
}

impl<T> Clone for State<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            signal: self.signal.clone(),
        }
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for State<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("State").field(&*self.inner.borrow()).finish()
    }
}

impl<T: 'static> State<T> {
    pub fn new(value: T) -> Self {
        Self {
            inner: Rc::new(RefCell::new(value)),
            signal: Rc::new(StateSignal::default()),
        }
    }

    /// Stable runtime identifier for this state signal (used by [`observe_reads`]).
    pub fn id(&self) -> u64 {
        self.signal.id
    }

    /// Current monotonic mutation version (incremented on every `set` / `update`).
    #[allow(dead_code)]
    pub(crate) fn version(&self) -> u64 {
        self.signal.version.get()
    }

    /// Reads the value (cloned) and subscribes the current runtime, if any.
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        track_read(&self.signal);
        self.inner.borrow().clone()
    }

    /// Reads without subscribing (for use inside event handlers / tests).
    pub fn peek(&self) -> T
    where
        T: Clone,
    {
        self.inner.borrow().clone()
    }

    /// Replaces the value and notifies subscribers (marks the runtime dirty + wakes host).
    pub fn set(&self, value: T) {
        *self.inner.borrow_mut() = value;
        self.signal.notify();
    }

    /// Mutates in place and notifies subscribers.
    pub fn update(&self, f: impl FnOnce(&mut T)) {
        {
            let mut slot = self.inner.borrow_mut();
            f(&mut slot);
        }
        self.signal.notify();
    }

    /// Two-way binding (`.toggle(binding())`, `.slider(binding())`, ...).
    pub fn binding(&self) -> Binding<T>
    where
        T: Clone,
    {
        let s = self.clone();
        Binding::new(move || s.get(), {
            let s = self.clone();
            move |v| s.set(v)
        })
    }
}

/// Two-way value binding: `get()` reads (subscribing), `set()` writes (notifying).
pub struct Binding<T> {
    get_fn: Rc<dyn Fn() -> T>,
    set_fn: Rc<dyn Fn(T)>,
}

impl<T> Clone for Binding<T> {
    fn clone(&self) -> Self {
        Self {
            get_fn: self.get_fn.clone(),
            set_fn: self.set_fn.clone(),
        }
    }
}

impl<T> Binding<T> {
    pub fn new(get: impl Fn() -> T + 'static, set: impl Fn(T) + 'static) -> Self {
        Self {
            get_fn: Rc::new(get),
            set_fn: Rc::new(set),
        }
    }

    pub fn get(&self) -> T {
        (self.get_fn)()
    }

    pub fn set(&self, value: T) {
        (self.set_fn)(value)
    }
}

impl<T: Clone + 'static> From<&State<T>> for Binding<T> {
    fn from(state: &State<T>) -> Self {
        state.binding()
    }
}

impl<T: Clone + 'static> From<State<T>> for Binding<T> {
    fn from(state: State<T>) -> Self {
        state.binding()
    }
}

/// Type-erased hook slots (one per `use_state` call site, ordered by call order)
/// plus keyed child scopes so custom components can own isolated local state even inside
/// conditionals or loops.
#[derive(Default)]
pub(crate) struct HookStore {
    slots: Vec<Box<dyn Any>>,
    scoped: HashMap<String, HookStore>,
}

impl HookStore {
    pub(crate) fn use_state<T: Clone + 'static>(
        &mut self,
        index: &mut usize,
        init: impl FnOnce() -> T,
    ) -> State<T> {
        let i = *index;
        *index += 1;
        if let Some(slot) = self.slots.get(i) {
            if let Some(state) = slot.downcast_ref::<State<T>>() {
                return state.clone();
            }
        }
        let state = State::new(init());
        if i < self.slots.len() {
            self.slots[i] = Box::new(state.clone());
        } else {
            self.slots.push(Box::new(state.clone()));
        }
        state
    }

    pub(crate) fn scope_mut(&mut self, key: &str) -> &mut HookStore {
        self.scoped.entry(key.to_owned()).or_default()
    }
}

/// Application-level context handed to `App::new(cx)`.
pub struct AppCx {
    pub(crate) hooks: HookStore,
    pub(crate) index: usize,
    pub(crate) args: Vec<String>,
    pub(crate) viewport: (f32, f32),
    pub(crate) dark: bool,
}

impl AppCx {
    pub(crate) fn new(args: Vec<String>, viewport: (f32, f32), dark: bool) -> Self {
        Self {
            hooks: HookStore::default(),
            index: 0,
            args,
            viewport,
            dark,
        }
    }

    /// Creates (or fetches, by call order) a persistent `State<T>` for the app.
    pub fn use_state<T: Clone + 'static>(&mut self, init: impl FnOnce() -> T) -> State<T> {
        let mut idx = self.index;
        let s = self.hooks.use_state(&mut idx, init);
        self.index = idx;
        s
    }

    /// Full command line (including the executable name).
    pub fn args(&self) -> &[String] {
        &self.args
    }

    /// Value following `--flag` on the command line, if present.
    pub fn arg_value(&self, flag: &str) -> Option<&str> {
        let i = self.args.iter().position(|a| a == flag)?;
        self.args.get(i + 1).map(|s| s.as_str())
    }

    /// Whether `--flag` is present on the command line.
    pub fn has_flag(&self, flag: &str) -> bool {
        self.args.iter().any(|a| a == flag)
    }

    /// Initial viewport size in dp `(width, height)`.
    pub fn viewport(&self) -> (f32, f32) {
        self.viewport
    }

    /// Initial appearance (true = dark).
    pub fn dark(&self) -> bool {
        self.dark
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_get_set_update_and_notify() {
        let s = State::new(1i32);
        let hits = Rc::new(std::cell::Cell::new(0));
        let h = hits.clone();
        let waker: Waker = Rc::new(move || h.set(h.get() + 1));
        let observed = track(waker, || s.get());
        assert_eq!(observed, 1);
        s.set(5);
        assert_eq!(hits.get(), 1);
        assert_eq!(s.get(), 5);
        s.update(|v| *v += 2);
        assert_eq!(s.peek(), 7);
        assert_eq!(hits.get(), 2);
    }

    #[test]
    fn binding_is_two_way_and_reads_track() {
        let s = State::new(String::from("a"));
        let b = s.binding();
        let hits = Rc::new(std::cell::Cell::new(0));
        let h = hits.clone();
        let waker: Waker = Rc::new(move || h.set(h.get() + 1));
        let v = track(waker, || b.get());
        assert_eq!(v, "a");
        b.set("b".into());
        assert_eq!(s.peek(), "b");
        assert_eq!(hits.get(), 1);
    }
}
