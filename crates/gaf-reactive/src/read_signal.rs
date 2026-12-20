use crate::{
    internals::{next_id, SignalInner},
    Subscription,
};
use std::rc::Rc;

/// A read-only view of a signal.
pub struct ReadSignal<T: Clone + PartialEq + 'static> {
    pub(crate) inner: Rc<SignalInner<T>>,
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
