//! Update `Transaction` & unified animation context (Charter 6.7 & Chapter 11).
//!
//! State updates executed inside [`with_transaction`], [`with_animation`], or
//! [`without_animation`] attach a shared transaction context to the runtime scheduler,
//! preventing competing per-widget animation clocks and supporting completion callbacks.

use std::cell::RefCell;
use std::rc::Rc;

use crate::element::SpringSpec;

/// Carries animation & update context for a batch of state mutations.
#[derive(Clone)]
pub struct Transaction {
    pub animation: Option<SpringSpec>,
    pub disables_animations: bool,
    pub reason: Option<&'static str>,
    pub on_complete: Option<Rc<dyn Fn()>>,
}

impl Default for Transaction {
    fn default() -> Self {
        Self {
            animation: None,
            disables_animations: false,
            reason: None,
            on_complete: None,
        }
    }
}

impl std::fmt::Debug for Transaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transaction")
            .field("animation", &self.animation)
            .field("disables_animations", &self.disables_animations)
            .field("reason", &self.reason)
            .field("has_on_complete", &self.on_complete.is_some())
            .finish()
    }
}

impl Transaction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_animation(mut self, spec: SpringSpec) -> Self {
        self.animation = Some(spec);
        self.disables_animations = false;
        self
    }

    pub fn without_animation(mut self) -> Self {
        self.animation = None;
        self.disables_animations = true;
        self
    }

    pub fn reason(mut self, reason: &'static str) -> Self {
        self.reason = Some(reason);
        self
    }

    pub fn on_complete(mut self, f: impl Fn() + 'static) -> Self {
        self.on_complete = Some(Rc::new(f));
        self
    }
}

/// Per-`Runtime` transaction stack and pending queue (Charter 6.7).
/// Eliminates shared global pending transactions across multiple `Runtime` instances on one thread.
#[derive(Default)]
pub(crate) struct TransactionQueue {
    stack: RefCell<Vec<Transaction>>,
    pending: RefCell<Vec<Transaction>>,
}

impl TransactionQueue {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn drain_pending(&self) -> Vec<Transaction> {
        std::mem::take(&mut *self.pending.borrow_mut())
    }

    #[allow(dead_code)]
    pub(crate) fn pending_len(&self) -> usize {
        self.pending.borrow().len()
    }
}

thread_local! {
    /// Scoped active queue bound while a `Runtime` executes user actions or rebuilds.
    static ACTIVE_QUEUE: RefCell<Option<Rc<TransactionQueue>>> = const { RefCell::new(None) };
    /// Fallback queue used only when `with_transaction` is invoked outside any `Runtime`.
    static STANDALONE_QUEUE: Rc<TransactionQueue> = Rc::new(TransactionQueue::new());
}

fn current_queue() -> Rc<TransactionQueue> {
    if let Some(q) = ACTIVE_QUEUE.with(|slot| slot.borrow().clone()) {
        q
    } else {
        STANDALONE_QUEUE.with(|q| q.clone())
    }
}

/// Runs `f` with `queue` bound as the active transaction target for the duration of `f`.
pub(crate) fn with_runtime_queue<R>(queue: &Rc<TransactionQueue>, f: impl FnOnce() -> R) -> R {
    let prev = ACTIVE_QUEUE.with(|slot| slot.borrow_mut().replace(queue.clone()));
    let out = f();
    ACTIVE_QUEUE.with(|slot| *slot.borrow_mut() = prev);
    out
}

/// Runs `f` with `tx` as the active update transaction.
/// Any state mutations inside `f` inherit `tx`, and `tx` is queued for the owning runtime.
pub fn with_transaction<R>(tx: Transaction, f: impl FnOnce() -> R) -> R {
    let queue = current_queue();
    queue.stack.borrow_mut().push(tx);
    let result = f();
    let popped = queue.stack.borrow_mut().pop();
    if let Some(finished) = popped {
        queue.pending.borrow_mut().push(finished);
    }
    result
}

/// Runs `f` with a spring animation attached to the update transaction.
pub fn with_animation<R>(spec: SpringSpec, f: impl FnOnce() -> R) -> R {
    with_transaction(Transaction::new().with_animation(spec), f)
}

/// Runs `f` with animations explicitly disabled for this transaction.
pub fn without_animation<R>(f: impl FnOnce() -> R) -> R {
    with_transaction(Transaction::new().without_animation(), f)
}

/// Returns a clone of the currently active transaction, if any.
pub fn current_transaction() -> Option<Transaction> {
    current_queue().stack.borrow().last().cloned()
}

#[cfg(test)]
fn drain_pending_transactions() -> Vec<Transaction> {
    current_queue().drain_pending()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn nested_transactions_restore_outer_context_and_queue_in_order() {
        let _ = drain_pending_transactions();
        let done = Rc::new(Cell::new(false));
        let done_c = done.clone();
        let outer = Transaction::new()
            .reason("outer")
            .on_complete(move || done_c.set(true));

        with_transaction(outer, || {
            assert_eq!(current_transaction().and_then(|t| t.reason), Some("outer"));
            without_animation(|| {
                let inner = current_transaction().unwrap();
                assert!(inner.disables_animations);
            });
            assert_eq!(current_transaction().and_then(|t| t.reason), Some("outer"));
        });
        assert!(current_transaction().is_none());

        let drained = drain_pending_transactions();
        assert_eq!(drained.len(), 2);
        assert!(drained[0].disables_animations);
        assert_eq!(drained[1].reason, Some("outer"));
        if let Some(cb) = &drained[1].on_complete {
            cb();
        }
        assert!(done.get());
    }
}
