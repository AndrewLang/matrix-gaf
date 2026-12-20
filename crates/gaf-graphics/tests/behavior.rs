use gaf_graphics::*;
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
