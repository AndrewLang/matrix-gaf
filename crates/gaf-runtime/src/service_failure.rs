use gaf_core::GafError;

/// A service failure encountered during startup or shutdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceFailure {
    pub(crate) service: &'static str,
    pub(crate) cause: GafError,
}

impl ServiceFailure {
    /// Returns the name of the failed service.
    pub const fn service(&self) -> &'static str {
        self.service
    }

    /// Returns the underlying failure.
    pub fn cause(&self) -> &GafError {
        &self.cause
    }
}
