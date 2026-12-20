/// A service that has an explicit cleanup action at scope disposal.
pub trait Disposable {
    /// Releases the service's owned resources.
    fn dispose(&self);
}
