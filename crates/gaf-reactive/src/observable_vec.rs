use crate::{Signal, Subscription};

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
