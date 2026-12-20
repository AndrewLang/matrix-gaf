use crate::{GraphicsCapabilities, GraphicsError, TextureDescriptor, TextureHandle};

/// Portable device operations used by the retained renderer.
pub trait GraphicsDevice {
    /// Returns the capabilities actually supported by this device.
    fn capabilities(&self) -> GraphicsCapabilities;

    /// Creates a texture and returns an opaque, generation-checked handle.
    fn create_texture(
        &mut self,
        descriptor: TextureDescriptor,
    ) -> Result<TextureHandle, GraphicsError>;

    /// Releases a texture after the provider has made it safe to destroy.
    fn destroy_texture(&mut self, texture: TextureHandle) -> Result<(), GraphicsError>;

    /// Submits an already validated batch of provider-independent commands.
    fn submit(&mut self, commands: &[u8]) -> Result<(), GraphicsError>;
}
