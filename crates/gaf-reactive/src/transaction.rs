use crate::internals::{flush_transactions, TRANSACTION};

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
