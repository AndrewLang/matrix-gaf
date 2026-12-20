use crate::GraphicsError;
use gaf_core::Size;

/// A provider-managed presentation surface.
pub trait Surface {
    /// Resizes the surface; a zero extent represents a minimized or hidden target.
    fn resize(&mut self, size: Size) -> Result<(), GraphicsError>;

    /// Presents the most recently submitted frame.
    fn present(&mut self) -> Result<(), GraphicsError>;
}
