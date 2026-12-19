//! Portable GPU resource and submission contracts.

use gaf_core::Size;

/// Generation-checked opaque resource identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ResourceHandle {
    index: u32,
    generation: u32,
}

impl ResourceHandle {
    /// Creates a handle issued by a graphics provider.
    pub const fn new(index: u32, generation: u32) -> Self {
        Self { index, generation }
    }

    /// Returns the provider-local slot.
    pub const fn index(self) -> u32 {
        self.index
    }

    /// Returns the slot generation used to reject stale handles.
    pub const fn generation(self) -> u32 {
        self.generation
    }
}

/// Opaque texture resource identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureHandle(ResourceHandle);

impl TextureHandle {
    /// Wraps a provider-issued resource identity.
    pub const fn new(handle: ResourceHandle) -> Self {
        Self(handle)
    }

    /// Returns the underlying opaque identity.
    pub const fn resource(self) -> ResourceHandle {
        self.0
    }
}

/// Portable pixel formats supported by the initial contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat {
    Rgba8Unorm,
    Bgra8Unorm,
}

/// Requested texture dimensions, format, and usage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureDescriptor {
    pub size: [u32; 2],
    pub format: TextureFormat,
    pub sampled: bool,
    pub render_target: bool,
}

/// Explicitly reported backend capabilities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GraphicsCapabilities {
    pub max_texture_dimension_2d: u32,
    pub timestamp_queries: bool,
    pub compute: bool,
    pub webgl_compatible: bool,
}

/// A portable graphics provider error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphicsError {
    Unsupported(&'static str),
    InvalidResource,
    DeviceLost,
    Provider(String),
}

/// A provider-managed presentation surface.
pub trait Surface {
    /// Resizes the surface; a zero extent represents a minimized or hidden target.
    fn resize(&mut self, size: Size) -> Result<(), GraphicsError>;

    /// Presents the most recently submitted frame.
    fn present(&mut self) -> Result<(), GraphicsError>;
}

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

/// Creates graphics devices and reports backend availability.
pub trait GraphicsProvider {
    /// Creates a device for a target surface.
    fn create_device(&self) -> Result<Box<dyn GraphicsDevice>, GraphicsError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    struct FakeDevice {
        next_index: u32,
        live: HashSet<ResourceHandle>,
    }

    impl GraphicsDevice for FakeDevice {
        fn capabilities(&self) -> GraphicsCapabilities {
            GraphicsCapabilities {
                max_texture_dimension_2d: 4096,
                webgl_compatible: true,
                ..GraphicsCapabilities::default()
            }
        }

        fn create_texture(
            &mut self,
            _descriptor: TextureDescriptor,
        ) -> Result<TextureHandle, GraphicsError> {
            let handle = ResourceHandle::new(self.next_index, 1);
            self.next_index += 1;
            self.live.insert(handle);
            Ok(TextureHandle::new(handle))
        }

        fn destroy_texture(&mut self, texture: TextureHandle) -> Result<(), GraphicsError> {
            if self.live.remove(&texture.resource()) {
                Ok(())
            } else {
                Err(GraphicsError::InvalidResource)
            }
        }

        fn submit(&mut self, _commands: &[u8]) -> Result<(), GraphicsError> {
            Ok(())
        }
    }

    struct FakeProvider;

    impl GraphicsProvider for FakeProvider {
        fn create_device(&self) -> Result<Box<dyn GraphicsDevice>, GraphicsError> {
            Ok(Box::new(FakeDevice {
                next_index: 0,
                live: HashSet::new(),
            }))
        }
    }

    #[test]
    fn opaque_handles_preserve_generation() {
        let texture = TextureHandle::new(ResourceHandle::new(4, 9));
        assert_eq!(texture.resource().index(), 4);
        assert_eq!(texture.resource().generation(), 9);
    }

    #[test]
    fn fake_provider_conforms_and_rejects_stale_handles() {
        let mut device = FakeProvider.create_device().unwrap();
        assert!(device.capabilities().webgl_compatible);
        let texture = device
            .create_texture(TextureDescriptor {
                size: [32, 32],
                format: TextureFormat::Rgba8Unorm,
                sampled: true,
                render_target: false,
            })
            .unwrap();
        device.destroy_texture(texture).unwrap();
        assert_eq!(
            device.destroy_texture(texture),
            Err(GraphicsError::InvalidResource)
        );
    }
}
