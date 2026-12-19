//! M0-only provider spike: a native window and browser canvas sharing one WGPU renderer.

mod renderer;

#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub use native::run;

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use crate::renderer::GpuRenderer;
    use std::error::Error;
    use std::sync::Arc;
    use winit::application::ApplicationHandler;
    use winit::dpi::PhysicalSize;
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoop};
    use winit::window::{Window, WindowId};

    struct M0Application {
        window: Option<Arc<Window>>,
        renderer: Option<GpuRenderer>,
    }

    impl M0Application {
        fn new() -> Self {
            Self {
                window: None,
                renderer: None,
            }
        }

        fn initialize(&mut self, event_loop: &ActiveEventLoop) -> Result<(), Box<dyn Error>> {
            if self.window.is_some() {
                return Ok(());
            }

            let window = Arc::new(
                event_loop.create_window(
                    Window::default_attributes()
                        .with_title("Matrix-GAF M0 GPU surface spike")
                        .with_inner_size(PhysicalSize::new(900, 600)),
                )?,
            );
            let instance = wgpu::Instance::default();
            let surface = instance.create_surface(Arc::clone(&window))?;
            let size = window.inner_size();
            let renderer =
                pollster::block_on(GpuRenderer::new(instance, surface, size.width, size.height))?;

            self.window = Some(window);
            self.renderer = Some(renderer);
            Ok(())
        }
    }

    impl ApplicationHandler for M0Application {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            if let Err(error) = self.initialize(event_loop) {
                eprintln!("M0 GPU initialization failed: {error}");
                event_loop.exit();
                return;
            }
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }

        fn window_event(
            &mut self,
            event_loop: &ActiveEventLoop,
            window_id: WindowId,
            event: WindowEvent,
        ) {
            let Some(window) = &self.window else {
                return;
            };
            if window.id() != window_id {
                return;
            }

            match event {
                WindowEvent::CloseRequested => event_loop.exit(),
                WindowEvent::Resized(size) => {
                    if let Some(renderer) = &mut self.renderer {
                        if let Err(error) = renderer.resize(size.width, size.height) {
                            eprintln!("M0 GPU surface resize failed: {error}");
                            event_loop.exit();
                        } else {
                            window.request_redraw();
                        }
                    }
                }
                WindowEvent::RedrawRequested => {
                    if let Some(renderer) = &mut self.renderer {
                        if let Err(error) = renderer.render() {
                            eprintln!("M0 GPU frame failed: {error}");
                            event_loop.exit();
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Runs the native WGPU surface spike.
    pub fn run() -> Result<(), Box<dyn Error>> {
        let event_loop = EventLoop::new()?;
        event_loop.run_app(&mut M0Application::new())?;
        Ok(())
    }
}
