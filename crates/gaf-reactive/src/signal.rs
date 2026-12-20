use crate::{
    internals::{next_id, schedule, SignalInner},
    ReadSignal, Subscription,
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

/// A mutable observable value that is confined to its creating thread.
pub struct Signal<T: Clone + PartialEq + 'static> {
    pub(crate) inner: Rc<SignalInner<T>>,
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
