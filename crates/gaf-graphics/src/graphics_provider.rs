use crate::{GraphicsDevice, GraphicsError};

/// Creates graphics devices and reports backend availability.
pub trait GraphicsProvider {
    /// Creates a device for a target surface.
    fn create_device(&self) -> Result<Box<dyn GraphicsDevice>, GraphicsError>;
}
