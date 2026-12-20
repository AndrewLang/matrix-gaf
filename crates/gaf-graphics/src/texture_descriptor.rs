use crate::TextureFormat;

/// Requested texture dimensions, format, and usage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureDescriptor {
    pub size: [u32; 2],
    pub format: TextureFormat,
    pub sampled: bool,
    pub render_target: bool,
}
