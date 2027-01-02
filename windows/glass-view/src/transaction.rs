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

thread_local! {
    static TX_STACK: RefCell<Vec<Transaction>> = const { RefCell::new(Vec::new()) };
    static PENDING_TXS: RefCell<Vec<Transaction>> = const { RefCell::new(Vec::new()) };
}

/// Runs `f` with `tx` as the active update transaction.
/// Any state mutations inside `f` inherit `tx`, and `tx` is queued for the runtime scheduler.
pub fn with_transaction<R>(tx: Transaction, f: impl FnOnce() -> R) -> R {
    TX_STACK.with(|s| s.borrow_mut().push(tx.clone()));
    let result = f();
    let popped = TX_STACK.with(|s| s.borrow_mut().pop());
    if let Some(finished) = popped {
        PENDING_TXS.with(|q| q.borrow_mut().push(finished));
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
    TX_STACK.with(|s| s.borrow().last().cloned())
}

/// Drains transactions committed since the last runtime sync/tick.
pub(crate) fn drain_pending_transactions() -> Vec<Transaction> {
    PENDING_TXS.with(|q| std::mem::take(&mut *q.borrow_mut()))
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
