use crate::ResourceHandle;

/// Opaque texture resource identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureHandle(ResourceHandle);

impl TextureHandle {
    /// Wraps a provider-issued resource identity.
    pub const fn new(handle: ResourceHandle) -> Self {
        Self(handle)
    }

    /// Returns the underlying opaque identity.
    pub const fn resource(self) -> ResourceHandle {
        self.0
    }
}
