//! Provider-independent platform service contracts.

use gaf_core::StableId;
use std::future::Future;
use std::pin::Pin;

/// A local future that is not required to be `Send`.
pub type LocalFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// A platform operation failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlatformError {
    Unsupported(&'static str),
    PermissionDenied,
    Cancelled,
    Provider(String),
}

/// Posts UI-affine work to its owning event loop.
pub trait Dispatcher {
    /// Posts an action, returning an error if the dispatcher is shutting down.
    fn post(&self, action: Box<dyn FnOnce()>) -> Result<(), PlatformError>;

    /// Returns whether the caller is currently on this dispatcher's thread.
    fn is_current(&self) -> bool;
}

/// Permission state associated with a provider-owned file reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionState {
    Granted,
    RequiresUserAction,
    Denied,
}

/// An opaque reference to a file owned by a platform provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileReference {
    id: StableId,
    display_name: String,
    permission: PermissionState,
}

impl FileReference {
    /// Creates a provider-issued file reference.
    pub fn new(id: StableId, display_name: impl Into<String>, permission: PermissionState) -> Self {
        Self {
            id,
            display_name: display_name.into(),
            permission,
        }
    }

    /// Returns the stable provider-issued identifier.
    pub const fn id(&self) -> StableId {
        self.id
    }

    /// Returns a display name that is safe to show to the user.
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Returns the provider permission state.
    pub const fn permission(&self) -> PermissionState {
        self.permission
    }
}

/// An asynchronously readable platform stream.
pub trait AsyncReadStream {
    /// Reads into the supplied buffer and returns the number of bytes read.
    fn read<'a>(
        &'a mut self,
        buffer: &'a mut [u8],
    ) -> LocalFuture<'a, Result<usize, PlatformError>>;
}

/// Opens provider-owned files without exposing native paths in the portable API.
pub trait FileSystem {
    /// Opens a file reference for reading.
    fn open_read<'a>(
        &'a self,
        file: FileReference,
    ) -> LocalFuture<'a, Result<Box<dyn AsyncReadStream>, PlatformError>>;
}

/// A snapshot of platform capabilities relevant to portable service selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlatformCapabilities {
    pub native_windows: bool,
    pub popup_windows: bool,
    pub clipboard: bool,
    pub secure_storage: bool,
    pub background_workers: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    struct LocalDispatcher;

    impl Dispatcher for LocalDispatcher {
        fn post(&self, action: Box<dyn FnOnce()>) -> Result<(), PlatformError> {
            action();
            Ok(())
        }

        fn is_current(&self) -> bool {
            true
        }
    }

    #[test]
    fn file_reference_does_not_expose_a_path() {
        let file = FileReference::new(
            StableId::new(7),
            "photo.jpg",
            PermissionState::RequiresUserAction,
        );
        assert_eq!(file.id().get(), 7);
        assert_eq!(file.display_name(), "photo.jpg");
        assert_eq!(file.permission(), PermissionState::RequiresUserAction);
    }

    #[test]
    fn dispatcher_accepts_ui_local_non_send_work() {
        let dispatcher = LocalDispatcher;
        let completed = Rc::new(Cell::new(false));
        let task_state = Rc::clone(&completed);
        dispatcher
            .post(Box::new(move || task_state.set(true)))
            .unwrap();
        assert!(dispatcher.is_current());
        assert!(completed.get());
    }
}
