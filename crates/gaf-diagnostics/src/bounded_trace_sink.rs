use crate::{TraceEvent, TraceSink};
use gaf_core::GafError;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
};

/// A bounded FIFO sink that evicts the oldest event when full.
pub struct BoundedTraceSink {
    capacity: usize,
    events: RefCell<VecDeque<TraceEvent>>,
    evicted: Cell<u64>,
}

impl BoundedTraceSink {
    /// Creates a sink with room for `capacity` events.
    ///
    /// Returns an invalid-argument error if `capacity` is zero.
    pub fn new(capacity: usize) -> Result<Self, GafError> {
        if capacity == 0 {
            return Err(GafError::invalid_argument(
                "trace buffer capacity must be greater than zero",
            ));
        }
        Ok(Self {
            capacity,
            events: RefCell::new(VecDeque::new()),
            evicted: Cell::new(0),
        })
    }

    /// Returns events in recording order without removing them.
    pub fn snapshot(&self) -> Vec<TraceEvent> {
        self.events.borrow().iter().cloned().collect()
    }

    /// Returns the number of events evicted, saturating at `u64::MAX`.
    pub fn evicted_count(&self) -> u64 {
        self.evicted.get()
    }
}

impl TraceSink for BoundedTraceSink {
    fn record(&self, event: TraceEvent) {
        let mut events = self.events.borrow_mut();
        if events.len() == self.capacity {
            events.pop_front();
            self.evicted.set(self.evicted.get().saturating_add(1));
        }
        events.push_back(event);
    }
}
