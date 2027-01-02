//! Node lifecycle (`on_appear` / `on_disappear`) and identity-bound cancellable tasks (Charter 6.6).
//!
//! Uses single-threaded `Rc<Cell<bool>>` semantics matching `glass-view`'s UI thread model (Charter 6.8).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// Cooperative cancellation token bound to a retained node's stable identity.
/// Automatically cancelled when the owning node unmounts or changes identity.
#[derive(Clone, Default)]
pub struct CancellationToken {
    cancelled: Rc<Cell<bool>>,
    callbacks: Rc<RefCell<Vec<Box<dyn FnOnce()>>>>,
}

impl std::fmt::Debug for CancellationToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CancellationToken")
            .field("cancelled", &self.cancelled.get())
            .finish()
    }
}

impl CancellationToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.get()
    }

    /// Cancels the token and fires any registered cancellation hooks once.
    pub fn cancel(&self) {
        if self.cancelled.replace(true) {
            return;
        }
        let cbs = std::mem::take(&mut *self.callbacks.borrow_mut());
        for cb in cbs {
            cb();
        }
    }

    /// Registers a callback invoked when cancelled (or immediately if already cancelled).
    pub fn on_cancel(&self, f: impl FnOnce() + 'static) {
        if self.is_cancelled() {
            f();
        } else {
            self.callbacks.borrow_mut().push(Box::new(f));
        }
    }
}

/// Identity-bound task starter invoked when a node first mounts.
pub type TaskAction = Rc<dyn Fn(CancellationToken)>;

/// Runtime-owned registry tracking active cancellation tokens per retained node id.
#[derive(Default)]
pub(crate) struct LifecycleRegistry {
    active_tokens: HashMap<u32, Vec<CancellationToken>>,
}

impl LifecycleRegistry {
    /// Registers a fresh token for `node_id` and starts `task`.
    pub(crate) fn spawn_for(&mut self, node_id: u32, task: &TaskAction) {
        let token = CancellationToken::new();
        self.active_tokens
            .entry(node_id)
            .or_default()
            .push(token.clone());
        task(token);
    }

    /// Cancels and removes all tasks associated with `node_id`.
    pub(crate) fn cancel_for(&mut self, node_id: u32) {
        if let Some(tokens) = self.active_tokens.remove(&node_id) {
            for t in tokens {
                t.cancel();
            }
        }
    }

    pub(crate) fn active_node_count(&self) -> usize {
        self.active_tokens.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_token_fires_hooks_once_and_supports_late_registration() {
        let token = CancellationToken::new();
        let hits = Rc::new(Cell::new(0u32));
        let h1 = hits.clone();
        token.on_cancel(move || h1.set(h1.get() + 1));

        assert!(!token.is_cancelled());
        token.cancel();
        token.cancel(); // idempotent
        assert!(token.is_cancelled());
        assert_eq!(hits.get(), 1);

        // Late registration fires immediately.
        let h2 = hits.clone();
        token.on_cancel(move || h2.set(h2.get() + 1));
        assert_eq!(hits.get(), 2);
    }
}
