use crate::{Signal, Subscription};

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
