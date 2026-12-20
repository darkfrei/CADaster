// paints a canvas with the video card (wgpu: DirectX 12 or Vulkan on Windows). the canvas is
// already in window pixels, so the card only fills triangles: first the body with depth,
// then lines and text on top. Gpu::new gives None when no card can be used
use crate::view::Canvas;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

const SHADER: &str = "
struct V { @builtin(position) pos: vec4<f32>, @location(0) color: vec3<f32> };
@vertex fn vs(@location(0) p: vec3<f32>, @location(1) c: vec3<f32>) -> V {
    var v: V;
    v.pos = vec4<f32>(p, 1.0);
    v.color = c;
    return v;
}
@fragment fn fs(v: V) -> @location(0) vec4<f32> { return vec4<f32>(v.color, 1.0); }
";
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
// depth in pixels that fits between the near and the far end
const DEEP: f32 = 200_000.0;

pub struct Gpu {
    pub name: String,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    solid: wgpu::RenderPipeline,
    over: wgpu::RenderPipeline,
    targets: Option<(wgpu::TextureView, wgpu::TextureView)>,
    /// samples per pixel: 1 or 4
    samples: u32,
}

fn pipeline(device: &wgpu::Device, shader: &wgpu::ShaderModule, format: wgpu::TextureFormat, depth: bool, samples: u32) -> wgpu::RenderPipeline {
    let attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 24, step_mode: wgpu::VertexStepMode::Vertex, attributes: &attributes })],
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(depth),
            depth_compare: Some(if depth { wgpu::CompareFunction::Less } else { wgpu::CompareFunction::Always }),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
        multiview_mask: None,
        cache: None,
    })
}

// window pixels to the cube the card draws: x and y in -1..1, depth 0 near .. 1 far
fn to_card(list: &[f32], w: f32, h: f32) -> Vec<f32> {
    let mut out = Vec::with_capacity(list.len());
    for v in list.chunks_exact(6) {
        out.extend_from_slice(&[v[0] / w * 2.0 - 1.0, 1.0 - v[1] / h * 2.0, (0.5 - v[2] / DEEP).clamp(0.0, 1.0), v[3], v[4], v[5]]);
    }
    out
}

impl Gpu {
    /// wait: wait for the screen before every picture; samples: 1 or 4 per pixel
    pub fn new(window: Arc<Window>, wait: bool, samples: u32) -> Option<Gpu> {
        let samples = if samples >= 4 { 4 } else { 1 };
        let size = window.inner_size();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window).ok()?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            ..Default::default()
        }))
        .ok()?;
        let info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .ok()?;
        let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1))?;
        // our colors are ready for the screen: take the format that does not change them
        config.format = config.format.remove_srgb_suffix();
        // without waiting the picture follows the mouse at once
        config.present_mode = if wait { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync };
        config.desired_maximum_frame_latency = 1;
        let format = config.format;
        surface.configure(&device, &config);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let solid = pipeline(&device, &shader, format, true, samples);
        let over = pipeline(&device, &shader, format, false, samples);
        let name = format!("{} ({:?})", info.name, info.backend);
        Some(Gpu { name, surface, device, queue, config, solid, over, targets: None, samples })
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
        self.targets = None;
    }

    fn texture(&self, format: wgpu::TextureFormat) -> wgpu::TextureView {
        let t = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: self.config.width, height: self.config.height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: self.samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        t.create_view(&Default::default())
    }

    /// false: nothing was shown (the caller may try again on the next frame)
    pub fn draw(&mut self, c: &Canvas) -> bool {
        if c.w as u32 != self.config.width || c.h as u32 != self.config.height {
            self.resize(c.w as u32, c.h as u32);
        }
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => {
                self.surface.configure(&self.device, &self.config);
                return false;
            }
        };
        if self.targets.is_none() {
            self.targets = Some((self.texture(self.config.format), self.texture(DEPTH)));
        }
        let Some((color, depth)) = &self.targets else { return false };
        let view = frame.texture.create_view(&Default::default());
        let (w, h) = (c.w as f32, c.h as f32);
        let lists = [to_card(&c.solid, w, h), to_card(&c.over, w, h)];
        let buffers: Vec<wgpu::Buffer> = lists
            .iter()
            .map(|l| self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(l), usage: wgpu::BufferUsages::VERTEX }))
            .collect();
        let back = |s: u32| ((c.look.back >> s) & 255) as f64 / 255.0;
        // with one sample per pixel the picture goes straight to the window
        let (target, resolve) = if self.samples > 1 { (color, Some(&view)) } else { (&view, None) };
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: resolve,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: back(16), g: back(8), b: back(0), a: 1.0 }), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            for (i, p) in [&self.solid, &self.over].into_iter().enumerate() {
                let n = (lists[i].len() / 6) as u32;
                if n > 0 {
                    pass.set_pipeline(p);
                    pass.set_vertex_buffer(0, buffers[i].slice(..));
                    pass.draw(0..n, 0..1);
                }
            }
        }
        self.queue.submit([enc.finish()]);
        self.queue.present(frame);
        true
    }
}
