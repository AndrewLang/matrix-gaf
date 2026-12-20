use crate::PlatformError;

/// Posts UI-affine work to its owning event loop.
pub trait Dispatcher {
    /// Posts an action, returning an error if the dispatcher is shutting down.
    fn post(&self, action: Box<dyn FnOnce()>) -> Result<(), PlatformError>;

    /// Returns whether the caller is currently on this dispatcher's thread.
    fn is_current(&self) -> bool;
}
