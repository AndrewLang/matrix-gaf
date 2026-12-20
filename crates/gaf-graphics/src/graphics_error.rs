/// A portable graphics provider error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphicsError {
    Unsupported(&'static str),
    InvalidResource,
    DeviceLost,
    Provider(String),
}
