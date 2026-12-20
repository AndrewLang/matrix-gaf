use crate::PermissionState;
use gaf_core::StableId;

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
