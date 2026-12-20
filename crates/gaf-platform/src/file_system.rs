use crate::{AsyncReadStream, FileReference, LocalFuture, PlatformError};

/// Opens provider-owned files without exposing native paths in the portable API.
pub trait FileSystem {
    /// Opens a file reference for reading.
    fn open_read<'a>(
        &'a self,
        file: FileReference,
    ) -> LocalFuture<'a, Result<Box<dyn AsyncReadStream>, PlatformError>>;
}
