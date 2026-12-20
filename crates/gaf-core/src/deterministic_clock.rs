use crate::{Clock, GafError};
use std::{cell::Cell, time::Duration};

/// A deterministic clock for tests and controlled execution.
#[derive(Default)]
pub struct DeterministicClock {
    elapsed: Cell<Duration>,
}

impl DeterministicClock {
    /// Creates a clock starting at zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances the clock, returning an error if the duration would overflow.
    pub fn advance(&self, duration: Duration) -> Result<Duration, GafError> {
        let elapsed = self
            .elapsed
            .get()
            .checked_add(duration)
            .ok_or_else(|| GafError::invalid_argument("clock duration overflow"))?;
        self.elapsed.set(elapsed);
        Ok(elapsed)
    }
}

impl Clock for DeterministicClock {
    fn now(&self) -> Duration {
        self.elapsed.get()
    }
}
