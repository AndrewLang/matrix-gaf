use std::time::Duration;

/// A source of monotonic elapsed time.
pub trait Clock {
    /// Returns elapsed time from an unspecified, monotonic origin.
    fn now(&self) -> Duration;
}
