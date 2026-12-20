use std::fmt;

/// Broad category for a framework error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorCategory {
    InvalidArgument,
    Unsupported,
    Cancelled,
    Lifecycle,
    Provider,
    Internal,
}

/// A portable framework error with a stable category and human-readable detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GafError {
    category: ErrorCategory,
    message: String,
}

impl GafError {
    /// Creates an error with an explicit category and message.
    pub fn new(category: ErrorCategory, message: impl Into<String>) -> Self {
        Self {
            category,
            message: message.into(),
        }
    }

    /// Creates an invalid-argument error.
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::InvalidArgument, message)
    }

    /// Returns the error category.
    pub const fn category(&self) -> ErrorCategory {
        self.category
    }

    /// Returns the error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for GafError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?}: {}", self.category, self.message)
    }
}

impl std::error::Error for GafError {}
