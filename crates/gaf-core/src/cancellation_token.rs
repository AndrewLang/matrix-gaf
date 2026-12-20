use std::{cell::Cell, rc::Rc};

/// A cloneable, cooperative cancellation signal for local async operations.
#[derive(Clone, Default)]
pub struct CancellationToken {
    cancelled: Rc<Cell<bool>>,
}

impl CancellationToken {
    /// Creates a token in the active state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Marks the operation cancelled. Repeated calls are harmless.
    pub fn cancel(&self) {
        self.cancelled.set(true);
    }

    /// Returns whether cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.get()
    }
}
