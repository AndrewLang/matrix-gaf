use crate::{LocalFuture, PlatformError};

/// An asynchronously readable platform stream.
pub trait AsyncReadStream {
    /// Reads into the supplied buffer and returns the number of bytes read.
    fn read<'a>(
        &'a mut self,
        buffer: &'a mut [u8],
    ) -> LocalFuture<'a, Result<usize, PlatformError>>;
}
