/// A platform operation failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlatformError {
    Unsupported(&'static str),
    PermissionDenied,
    Cancelled,
    Provider(String),
}
