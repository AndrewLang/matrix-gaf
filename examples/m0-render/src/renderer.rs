use std::error::Error;
use std::fmt;

const SAMPLE_SHADER: &str = r#"
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
};

fn glyph_row(glyph: u32, row: u32) -> u32 {
    if glyph == 0u {
        switch row {
            case 0u: { return 17u; }
            case 1u: { return 27u; }
            case 2u: { return 21u; }
            case 3u: { return 21u; }
            case 4u: { return 17u; }
            case 5u: { return 17u; }
            default: { return 17u; }
        }
    }
    switch row {
        case 0u: { return 14u; }
        case 1u: { return 17u; }
        case 2u: { return 19u; }
        case 3u: { return 21u; }
        case 4u: { return 25u; }
        case 5u: { return 17u; }
        default: { return 14u; }
    }
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    var output: VertexOutput;
    var position = vec2<f32>(3.0, 3.0);
    var color = vec3<f32>(1.0, 1.0, 1.0);

    if vertex_index < 3u {
        let points = array<vec2<f32>, 3>(
            vec2<f32>(-0.85, -0.55),
            vec2<f32>(-0.25, -0.55),
            vec2<f32>(-0.55, 0.20),
        );
        position = points[vertex_index];
        color = vec3<f32>(0.18, 0.62, 1.0);
    } else if vertex_index < 9u {
        let points = array<vec2<f32>, 6>(
            vec2<f32>(0.20, -0.55),
            vec2<f32>(0.75, -0.55),
            vec2<f32>(0.20, 0.05),
            vec2<f32>(0.20, 0.05),
            vec2<f32>(0.75, -0.55),
            vec2<f32>(0.75, 0.05),
        );
        position = points[vertex_index - 3u];
        color = vec3<f32>(0.22, 0.82, 0.48);
    } else {
        let glyph_vertex = vertex_index - 9u;
        let glyph = glyph_vertex / 210u;
        let local_vertex = glyph_vertex % 210u;
        let cell = local_vertex / 6u;
        let row = cell / 5u;
        let column = cell % 5u;
        let row_bits = glyph_row(glyph, row);
        let is_lit = ((row_bits >> (4u - column)) & 1u) == 1u;

        if is_lit {
            let x = -0.12 + f32(glyph) * 0.20 + f32(column) * 0.035;
            let y = 0.42 - f32(row) * 0.055;
            let right = x + 0.026;
            let bottom = y - 0.042;
            let corners = array<vec2<f32>, 6>(
                vec2<f32>(x, y),
                vec2<f32>(right, y),
                vec2<f32>(x, bottom),
                vec2<f32>(x, bottom),
                vec2<f32>(right, y),
                vec2<f32>(right, bottom),
            );
            position = corners[local_vertex % 6u];
        }
    }

    output.position = vec4<f32>(position, 0.0, 1.0);
    output.color = color;
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(input.color, 1.0);
}
"#;

/// A GPU initialization or rendering failure.
#[derive(Debug)]
pub struct RenderError(String);

impl fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for RenderError {}

/// Owns the WGPU surface, device, and sample pipeline for the M0 spike.
pub struct GpuRenderer {
    _instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    configuration: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
}

impl GpuRenderer {
    /// Creates a GPU device and configures a surface for the requested extent.
    pub async fn new(
        instance: wgpu::Instance,
        surface: wgpu::Surface<'static>,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|error| RenderError(format!("no compatible GPU adapter: {error}")))?;
        let adapter_info = adapter.get_info();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|error| RenderError(format!("GPU device request failed: {error}")))?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .first()
            .copied()
            .ok_or_else(|| RenderError("surface exposes no color formats".to_owned()))?;
        let present_mode = capabilities
            .present_modes
            .iter()
            .copied()
            .find(|mode| *mode == wgpu::PresentMode::Fifo)
            .or_else(|| capabilities.present_modes.first().copied())
            .ok_or_else(|| RenderError("surface exposes no present modes".to_owned()))?;
        let alpha_mode = capabilities
            .alpha_modes
            .first()
            .copied()
            .ok_or_else(|| RenderError("surface exposes no alpha modes".to_owned()))?;
        let configuration = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: width.max(1),
            height: height.max(1),
            present_mode,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &configuration);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("M0 sample shader"),
            source: wgpu::ShaderSource::Wgsl(SAMPLE_SHADER.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("M0 sample pipeline"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        eprintln!(
            "M0 GPU provider spike: adapter={} backend={:?} format={format:?}",
            adapter_info.name, adapter_info.backend
        );

        Ok(Self {
            _instance: instance,
            surface,
            device,
            queue,
            configuration,
            pipeline,
        })
    }

    /// Reconfigures the surface, retaining the last valid size when minimized.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), RenderError> {
        if width == 0 || height == 0 {
            return Ok(());
        }
        self.configuration.width = width;
        self.configuration.height = height;
        self.surface.configure(&self.device, &self.configuration);
        Ok(())
    }

    /// Renders a triangle, rectangle, and small bitmap "M0" label.
    pub fn render(&mut self) -> Result<(), RenderError> {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.configuration);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                return Err(RenderError(
                    "surface was lost; recreate it from its owning window or canvas".to_owned(),
                ));
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(RenderError(
                    "surface acquisition reported a validation error".to_owned(),
                ));
            }
        };
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("M0 sample frame"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("M0 sample pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.035,
                            g: 0.047,
                            b: 0.075,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.draw(0..429, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        frame.present();
        Ok(())
    }
}
