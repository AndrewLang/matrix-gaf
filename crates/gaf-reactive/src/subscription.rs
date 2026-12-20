use crate::internals::SignalInner;
use std::rc::Weak;

/// Removes a signal listener when dropped.
pub struct Subscription<T: Clone + PartialEq + 'static> {
    pub(crate) signal: Weak<SignalInner<T>>,
    pub(crate) listener_id: u64,
}

impl<T: Clone + PartialEq + 'static> Drop for Subscription<T> {
    fn drop(&mut self) {
        if let Some(signal) = self.signal.upgrade() {
            signal.listeners.borrow_mut().remove(&self.listener_id);
        }
    }
}
