// paints a canvas with the video card (wgpu: DirectX 12 or Vulkan on Windows). the canvas is
// already in window pixels, so the card only fills triangles: first the body with depth,
// then the lines that bodies hide (depth is read, not written), then text on top. Gpu::new gives None when no card can be used
use crate::view::Canvas;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

pub(crate) const SHADER: &str = "
struct V { @builtin(position) pos: vec4<f32>, @location(0) color: vec3<f32> };
@vertex fn vs(@location(0) p: vec3<f32>, @location(1) c: vec3<f32>) -> V {
    var v: V;
    v.pos = vec4<f32>(p, 1.0);
    v.color = c;
    return v;
}
@fragment fn fs(v: V) -> @location(0) vec4<f32> { return vec4<f32>(v.color, 1.0); }
";
// the gradient of the background: the picture of backdrop.rs (dithered, mixed in linear light) is a
// texture the size of the window; one triangle that covers the window shows it, no depth. The
// processor painter (soft.rs) fills the same picture, so both show the same pixels.
pub(crate) const BACK: &str = "
@group(0) @binding(0) var tex: texture_2d<f32>;
struct B { @builtin(position) pos: vec4<f32> };
@vertex fn vs_back(@builtin(vertex_index) i: u32) -> B {
    var p = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    var o: B;
    o.pos = vec4<f32>(p[i], 0.5, 1.0);
    return o;
}
@fragment fn fs_back(b: B) -> @location(0) vec4<f32> {
    let c = textureLoad(tex, vec2<i32>(b.pos.xy), 0);
    return vec4<f32>(c.rgb, 1.0);
}
";
// what lies on top of all: a corner carries a place in the atlas too (letters.rs), a picture of cover values; -1: none,
// the colour is painted whole. The quads that use it stand on whole pixels, so every pixel reads one value and nothing
// is mixed: the processor painter (soft.rs) reads the same one.
pub(crate) const OVER: &str = "
@group(0) @binding(0) var atlas: texture_2d<f32>;
struct O { @builtin(position) pos: vec4<f32>, @location(0) color: vec3<f32>, @location(1) place: vec2<f32> };
@vertex fn vs_over(@location(0) p: vec3<f32>, @location(1) c: vec3<f32>, @location(2) place: vec2<f32>) -> O {
    var o: O;
    o.pos = vec4<f32>(p, 1.0);
    o.color = c;
    o.place = place;
    return o;
}
@fragment fn fs_over(o: O) -> @location(0) vec4<f32> {
    if (o.place.x < 0.0) {
        return vec4<f32>(o.color, 1.0);
    }
    return vec4<f32>(o.color, textureLoad(atlas, vec2<i32>(o.place), 0).r);
}
";
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
// depth in pixels that fits between the near and the far end
pub(crate) const DEEP: f32 = 200_000.0;

pub struct Gpu {
    pub name: String,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    solid: wgpu::RenderPipeline,
    lines: wgpu::RenderPipeline,
    over: wgpu::RenderPipeline,
    /// the letters and round corners as a texture (letters.rs)
    atlas: wgpu::BindGroup,
    /// what is seen dimmed through the bodies that hide it
    ghost: wgpu::RenderPipeline,
    sheet: wgpu::RenderPipeline,
    back: wgpu::RenderPipeline,
    /// the texture of the gradient as a bind group, and what it was made for
    gradient: Option<(u64, wgpu::BindGroup)>,
    targets: Option<(wgpu::TextureView, wgpu::TextureView)>,
    /// draws an unfolding sheet part; made when the first one is shown
    bones: Option<crate::gpu_bones::Bones>,
    /// samples per pixel: 1 or 4
    samples: u32,
}

fn pipeline(device: &wgpu::Device, shader: &wgpu::ShaderModule, format: wgpu::TextureFormat, test: bool, write: bool, samples: u32) -> wgpu::RenderPipeline {
    pipeline_by(device, shader, format, if test { wgpu::CompareFunction::Less } else { wgpu::CompareFunction::Always }, write, samples)
}

fn pipeline_by(device: &wgpu::Device, shader: &wgpu::ShaderModule, format: wgpu::TextureFormat, compare: wgpu::CompareFunction, write: bool, samples: u32) -> wgpu::RenderPipeline {
    pipeline_mixed(device, shader, format, compare, write, samples, None)
}

/// the fill of a sketch: `k` of its colour and 1 - k of what is there, k from the blend constant of the pass
const MIXED: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Constant, dst_factor: wgpu::BlendFactor::OneMinusConstant, operation: wgpu::BlendOperation::Add },
    alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
};

fn pipeline_mixed(device: &wgpu::Device, shader: &wgpu::ShaderModule, format: wgpu::TextureFormat, compare: wgpu::CompareFunction, write: bool, samples: u32, blend: Option<wgpu::BlendState>) -> wgpu::RenderPipeline {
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
            targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(write),
            depth_compare: Some(compare),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
        multiview_mask: None,
        cache: None,
    })
}

fn back_pipeline(device: &wgpu::Device, format: wgpu::TextureFormat, samples: u32) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(BACK.into()) });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_back"), compilation_options: Default::default(), buffers: &[] },
        fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs_back"), compilation_options: Default::default(), targets: &[Some(format.into())] }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
        multiview_mask: None,
        cache: None,
    })
}

fn over_pipeline(device: &wgpu::Device, format: wgpu::TextureFormat, samples: u32) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(OVER.into()) });
    let attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_over"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 32, step_mode: wgpu::VertexStepMode::Vertex, attributes: &attributes })],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_over"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
        multiview_mask: None,
        cache: None,
    })
}

// the atlas of letters.rs as a texture of grey values; it never changes
fn atlas_group(device: &wgpu::Device, queue: &wgpu::Queue, over: &wgpu::RenderPipeline) -> wgpu::BindGroup {
    let a = crate::letters::atlas();
    let size = wgpu::Extent3d { width: crate::letters::ATLAS_W as u32, height: a.h as u32, depth_or_array_layers: 1 };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        &a.px,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size.width), rows_per_image: Some(size.height) },
        size,
    );
    let view = texture.create_view(&Default::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &over.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }],
    })
}

// the same as to_card for what lies on top, with the places in the atlas
fn to_card_over(c: &Canvas) -> Vec<f32> {
    let (w, h) = (c.w as f32, c.h as f32);
    let mut out = Vec::with_capacity(c.over.len() / 6 * 8);
    let places = c.mask.iter().copied().chain(std::iter::repeat(crate::letters::PLAIN));
    for (v, m) in c.over.chunks_exact(6).zip(places) {
        out.extend_from_slice(&[v[0] / w * 2.0 - 1.0, 1.0 - v[1] / h * 2.0, 0.5, v[3], v[4], v[5], m[0], m[1]]);
    }
    out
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
        use crate::start_log::{doing, mark, Kind};
        let size = window.inner_size();
        doing("asking the system for the video card (instance and surface)");
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window).ok()?;
        mark(Kind::Video, "video instance and surface", "");
        doing("asking for the video adapter");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            ..Default::default()
        }))
        .ok()?;
        let info = adapter.get_info();
        mark(Kind::Video, "video adapter", &format!("{} ({:?})", info.name, info.backend));
        doing("making the video device");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .ok()?;
        mark(Kind::Video, "video device", "");
        doing("building the shaders");
        let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1))?;
        // our colors are ready for the screen: take the format that does not change them
        config.format = config.format.remove_srgb_suffix();
        // without waiting the picture follows the mouse at once
        config.present_mode = if wait { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync };
        config.desired_maximum_frame_latency = 1;
        let format = config.format;
        surface.configure(&device, &config);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let solid = pipeline(&device, &shader, format, true, true, samples);
        let lines = pipeline(&device, &shader, format, true, false, samples);
        let over = over_pipeline(&device, format, samples);
        let atlas = atlas_group(&device, &queue, &over);
        let ghost = pipeline_by(&device, &shader, format, wgpu::CompareFunction::Greater, false, samples);
        let back = back_pipeline(&device, format, samples);
        let sheet = pipeline_mixed(&device, &shader, format, wgpu::CompareFunction::Less, false, samples, Some(MIXED));
        let name = format!("{} ({:?})", info.name, info.backend);
        mark(Kind::Video, "video surface and shaders", "");
        Some(Gpu { name, surface, device, queue, config, solid, lines, over, atlas, ghost, back, sheet, gradient: None, targets: None, bones: None, samples })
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

    // the texture of the gradient for this window (made again only when it or the size changed)
    fn gradient_for(&mut self, g: &crate::backdrop::Backdrop, w: usize, h: usize) {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        format!("{g:?} {w}x{h}").hash(&mut hasher);
        let key = hasher.finish();
        if self.gradient.as_ref().is_some_and(|k| k.0 == key) {
            return;
        }
        let mut px = vec![0u32; w * h];
        g.fill(w, h, &mut px);
        let bytes: Vec<u8> = px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255]).collect();
        let size = wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &bytes,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * w as u32), rows_per_image: Some(h as u32) },
            size,
        );
        let view = texture.create_view(&Default::default());
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.back.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }],
        });
        self.gradient = Some((key, group));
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
        match &c.look.gradient {
            Some(g) => self.gradient_for(g, c.w, c.h),
            None => self.gradient = None,
        }
        if let Some(m) = &c.moving {
            let bones = self.bones.get_or_insert_with(|| crate::gpu_bones::Bones::new(&self.device, self.config.format, DEPTH, self.samples));
            bones.ready(&self.device, &self.queue, m);
        }
        let Some((color, depth)) = &self.targets else { return false };
        let view = frame.texture.create_view(&Default::default());
        let (w, h) = (c.w as f32, c.h as f32);
        let lists = [to_card(&c.solid, w, h), to_card(&c.lines, w, h), to_card(&c.ghost, w, h), to_card(&c.model, w, h), to_card_over(c)];
        let buffers: Vec<wgpu::Buffer> = lists
            .iter()
            .map(|l| self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(l), usage: wgpu::BufferUsages::VERTEX }))
            .collect();
        let sheet = c.sheet.map(|s| {
            let mut list = vec![];
            for i in [0, 1, 2, 0, 2, 3] {
                crate::view::corner(&mut list, s.corners[i], s.color);
            }
            let list = to_card(&list, w, h);
            (self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&list), usage: wgpu::BufferUsages::VERTEX }), s.strength)
        });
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
            // the gradient first, then the bodies over it
            if let Some((_, group)) = &self.gradient {
                pass.set_pipeline(&self.back);
                pass.set_bind_group(0, group, &[]);
                pass.draw(0..3, 0..1);
            }
            for (i, p) in [&self.solid, &self.lines, &self.ghost, &self.solid, &self.over].into_iter().enumerate() {
                let on_top = i == 4;
                let n = (lists[i].len() / if on_top { 8 } else { 6 }) as u32;
                if n > 0 {
                    pass.set_pipeline(p);
                    if on_top {
                        pass.set_bind_group(0, &self.atlas, &[]);
                    }
                    pass.set_vertex_buffer(0, buffers[i].slice(..));
                    pass.draw(0..n, 0..1);
                }
                // the unfolding part after the bodies, under lines and text
                if let (0, Some(_), Some(b)) = (i, &c.moving, &self.bones) {
                    b.draw(&mut pass);
                }
                // the fill of the open sketch: over the bodies, under the lines
                if let (0, Some((buffer, k))) = (i, &sheet) {
                    pass.set_pipeline(&self.sheet);
                    pass.set_blend_constant(wgpu::Color { r: *k, g: *k, b: *k, a: *k });
                    pass.set_vertex_buffer(0, buffer.slice(..));
                    pass.draw(0..6, 0..1);
                }
            }
        }
        self.queue.submit([enc.finish()]);
        self.queue.present(frame);
        true
    }
}

#[cfg(test)]
mod tests {
    /// there is no video card in the tests: the text of both shaders is parsed and validated
    /// (types, entry points, the bindings) by the compiler of the shaders the card library uses
    #[test]
    fn the_shaders_are_valid_wgsl() {
        for (name, text, entries) in [("bodies", super::SHADER, vec!["vs", "fs"]), ("background", super::BACK, vec!["vs_back", "fs_back"]), ("on top", super::OVER, vec!["vs_over", "fs_over"]), ("unfolding sheet", crate::gpu_bones::SHADER, vec!["vs_sheet", "vs_edge", "fs"])] {
            let module = naga::front::wgsl::parse_str(text).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(text)));
            naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty()).validate(&module).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            for e in entries {
                assert!(module.entry_points.iter().any(|p| p.name == e), "{name}: no entry point {e}");
            }
        }
    }
}
