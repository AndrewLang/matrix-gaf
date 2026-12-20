/// Explicitly reported backend capabilities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GraphicsCapabilities {
    pub max_texture_dimension_2d: u32,
    pub timestamp_queries: bool,
    pub compute: bool,
    pub webgl_compatible: bool,
}
