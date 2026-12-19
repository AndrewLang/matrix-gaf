//! UI-local observable state and transactional notifications.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

type Listener<T> = Rc<dyn Fn(T)>;

thread_local! {
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
    static TRANSACTION: RefCell<TransactionState> = RefCell::new(TransactionState::default());
}

#[derive(Default)]
struct TransactionState {
    depth: usize,
    pending: BTreeMap<u64, Box<dyn FnOnce()>>,
}

fn next_id() -> u64 {
    NEXT_ID.with(|next| {
        let id = next.get();
        next.set(id.wrapping_add(1));
        id
    })
}

fn schedule(id: u64, notification: Box<dyn FnOnce()>) {
    TRANSACTION.with(|transaction| {
        let mut transaction = transaction.borrow_mut();
        if transaction.depth == 0 {
            drop(transaction);
            notification();
        } else {
            transaction.pending.insert(id, notification);
        }
    });
}

fn flush_transactions() {
    loop {
        let notification = TRANSACTION.with(|transaction| {
            transaction
                .borrow_mut()
                .pending
                .pop_first()
                .map(|(_, action)| action)
        });
        match notification {
            Some(action) => action(),
            None => break,
        }
    }
}

struct SignalInner<T> {
    id: u64,
    value: RefCell<T>,
    listeners: RefCell<BTreeMap<u64, Listener<T>>>,
}

impl<T: Clone + 'static> SignalInner<T> {
    fn notify(&self) {
        let value = self.value.borrow().clone();
        let listeners: Vec<_> = self.listeners.borrow().values().cloned().collect();
        for listener in listeners {
            listener(value.clone());
        }
    }
}

/// A mutable observable value that is confined to its creating thread.
pub struct Signal<T: Clone + PartialEq + 'static> {
    inner: Rc<SignalInner<T>>,
}

impl<T: Clone + PartialEq + 'static> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Rc::clone(&self.inner),
        }
    }
}

impl<T: Clone + PartialEq + 'static> Signal<T> {
    /// Creates a signal with an initial value.
    pub fn new(value: T) -> Self {
        Self {
            inner: Rc::new(SignalInner {
                id: next_id(),
                value: RefCell::new(value),
                listeners: RefCell::new(BTreeMap::new()),
            }),
        }
    }

    /// Returns a clone of the current value.
    pub fn get(&self) -> T {
        self.inner.value.borrow().clone()
    }

    /// Replaces the current value, returning whether it changed.
    pub fn set(&self, value: T) -> bool {
        {
            let mut current = self.inner.value.borrow_mut();
            if *current == value {
                return false;
            }
            *current = value;
        }

        let weak = Rc::downgrade(&self.inner);
        schedule(
            self.inner.id,
            Box::new(move || {
                if let Some(inner) = weak.upgrade() {
                    inner.notify();
                }
            }),
        );
        true
    }

    /// Creates a read-only view of this signal.
    pub fn read_only(&self) -> ReadSignal<T> {
        ReadSignal {
            inner: Rc::clone(&self.inner),
        }
    }

    /// Subscribes to value changes and returns an RAII subscription.
    pub fn subscribe(&self, listener: impl Fn(T) + 'static) -> Subscription<T> {
        let id = next_id();
        self.inner
            .listeners
            .borrow_mut()
            .insert(id, Rc::new(listener));
        Subscription {
            signal: Rc::downgrade(&self.inner),
            listener_id: id,
        }
    }
}

/// A read-only view of a signal.
pub struct ReadSignal<T: Clone + PartialEq + 'static> {
    inner: Rc<SignalInner<T>>,
}

impl<T: Clone + PartialEq + 'static> Clone for ReadSignal<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Rc::clone(&self.inner),
        }
    }
}

impl<T: Clone + PartialEq + 'static> ReadSignal<T> {
    /// Returns a clone of the current value.
    pub fn get(&self) -> T {
        self.inner.value.borrow().clone()
    }

    /// Subscribes to value changes and returns an RAII subscription.
    pub fn subscribe(&self, listener: impl Fn(T) + 'static) -> Subscription<T> {
        let id = next_id();
        self.inner
            .listeners
            .borrow_mut()
            .insert(id, Rc::new(listener));
        Subscription {
            signal: Rc::downgrade(&self.inner),
            listener_id: id,
        }
    }
}

/// Keeps two UI-local signals synchronized until this binding is dropped.
pub struct TwoWayBinding<T: Clone + PartialEq + 'static> {
    _source_subscription: Subscription<T>,
    _target_subscription: Subscription<T>,
}

/// Binds source and target values in both directions without feedback loops.
pub fn bind_two_way<T: Clone + PartialEq + 'static>(
    source: &Signal<T>,
    target: &Signal<T>,
) -> TwoWayBinding<T> {
    target.set(source.get());
    let target_for_source = target.clone();
    let source_subscription = source.subscribe(move |value| {
        target_for_source.set(value);
    });
    let source_for_target = source.clone();
    let target_subscription = target.subscribe(move |value| {
        source_for_target.set(value);
    });
    TwoWayBinding {
        _source_subscription: source_subscription,
        _target_subscription: target_subscription,
    }
}

/// Removes a signal listener when dropped.
pub struct Subscription<T: Clone + PartialEq + 'static> {
    signal: Weak<SignalInner<T>>,
    listener_id: u64,
}

impl<T: Clone + PartialEq + 'static> Drop for Subscription<T> {
    fn drop(&mut self) {
        if let Some(signal) = self.signal.upgrade() {
            signal.listeners.borrow_mut().remove(&self.listener_id);
        }
    }
}

/// Coalesces notifications until the outermost transaction is dropped.
pub struct Transaction {
    active: bool,
}

impl Transaction {
    /// Begins a nested or top-level notification transaction.
    pub fn new() -> Self {
        TRANSACTION.with(|transaction| transaction.borrow_mut().depth += 1);
        Self { active: true }
    }
}

impl Default for Transaction {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        let should_flush = TRANSACTION.with(|transaction| {
            let mut transaction = transaction.borrow_mut();
            transaction.depth -= 1;
            transaction.depth == 0
        });
        self.active = false;
        if should_flush {
            flush_transactions();
        }
    }
}

/// A small observable vector for collection-binding prototypes.
pub struct ObservableVec<T: Clone + PartialEq + 'static> {
    values: Signal<Vec<T>>,
}

impl<T: Clone + PartialEq + 'static> Default for ObservableVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + PartialEq + 'static> ObservableVec<T> {
    /// Creates an empty observable vector.
    pub fn new() -> Self {
        Self::from_vec(Vec::new())
    }

    /// Creates an observable vector from initial values.
    pub fn from_vec(values: Vec<T>) -> Self {
        Self {
            values: Signal::new(values),
        }
    }

    /// Returns a snapshot of the current items.
    pub fn snapshot(&self) -> Vec<T> {
        self.values.get()
    }

    /// Appends an item and notifies subscribers.
    pub fn push(&self, value: T) {
        let mut values = self.values.get();
        values.push(value);
        self.values.set(values);
    }

    /// Removes and returns an item, if the index exists.
    pub fn remove(&self, index: usize) -> Option<T> {
        let mut values = self.values.get();
        if index >= values.len() {
            return None;
        }
        let removed = values.remove(index);
        self.values.set(values);
        Some(removed)
    }

    /// Subscribes to collection snapshots.
    pub fn subscribe(&self, listener: impl Fn(Vec<T>) + 'static) -> Subscription<Vec<T>> {
        self.values.subscribe(listener)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn unchanged_values_do_not_notify_and_subscription_drops() {
        let signal = Signal::new(4);
        let observed = Rc::new(RefCell::new(Vec::new()));
        let target = Rc::clone(&observed);
        let subscription = signal.subscribe(move |value| target.borrow_mut().push(value));

        assert!(!signal.set(4));
        assert!(signal.set(5));
        assert_eq!(*observed.borrow(), vec![5]);

        drop(subscription);
        signal.set(6);
        assert_eq!(*observed.borrow(), vec![5]);
    }

    #[test]
    fn nested_transactions_coalesce_each_signal() {
        let signal = Signal::new(0);
        let observed = Rc::new(RefCell::new(Vec::new()));
        let target = Rc::clone(&observed);
        let _subscription = signal.subscribe(move |value| target.borrow_mut().push(value));

        {
            let _outer = Transaction::new();
            signal.set(1);
            {
                let _inner = Transaction::new();
                signal.set(2);
            }
            assert!(observed.borrow().is_empty());
        }
        assert_eq!(*observed.borrow(), vec![2]);
    }

    #[test]
    fn observable_vector_publishes_snapshots() {
        let values = ObservableVec::new();
        let observed = Rc::new(RefCell::new(Vec::new()));
        let target = Rc::clone(&observed);
        let _subscription = values.subscribe(move |snapshot| target.borrow_mut().push(snapshot));
        values.push("item");
        assert_eq!(values.snapshot(), vec!["item"]);
        assert_eq!(*observed.borrow(), vec![vec!["item"]]);
    }

    #[test]
    fn two_way_binding_syncs_both_directions_and_detaches_on_drop() {
        let source = Signal::new(String::from("initial"));
        let target = Signal::new(String::from("target default"));
        let binding = bind_two_way(&source, &target);
        assert_eq!(target.get(), "initial");

        source.set(String::from("from source"));
        assert_eq!(target.get(), "from source");
        target.set(String::from("from target"));
        assert_eq!(source.get(), "from target");

        drop(binding);
        target.set(String::from("detached"));
        assert_eq!(source.get(), "from target");
    }
}
