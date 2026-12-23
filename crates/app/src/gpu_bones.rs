// a sheet part that unfolds, drawn by the video card: its triangles and edges are sent once, as
// places in the sheet (addons/sheet/unfold.rs), and for every picture only where each flat piece
// stands and how far each bend is open (64 bytes per piece or bend). The card works out the
// points; gpu.rs draws the rest of the scene as before.
use crate::view::Moving;
use wgpu::util::DeviceExt;

/// as many pieces and bends as the kernel takes (128 pieces, 127 bends): 16 kB, what every card has
pub(crate) const MOST: usize = 255;
/// numbers per corner of a triangle, and of a line
pub(crate) const TRI: usize = 12;
pub(crate) const LINE: usize = 10;

pub(crate) const SHADER: &str = "
struct Zone {
    // the frame of the piece in window pixels (z: larger is nearer); o.w: 0 a flat piece, 1 a bend
    // towards the upper face, -1 towards the lower; x.w: its angle now; y.w: the length of the
    // fibre that keeps its length
    o: vec4<f32>, x: vec4<f32>, y: vec4<f32>, n: vec4<f32>,
};
struct Look {
    // width, height, far end of the depth, how far the whole is open
    size: vec4<f32>,
    // thickness, k, width of a line, how far lines lie in front
    sheet: vec4<f32>,
    // the light in window pixels; brightness without it
    light: vec4<f32>,
    // the colour, and what full light adds
    color: vec4<f32>,
    edge: vec4<f32>,
    // two faces in another colour: rgb and the number of the face
    mark_a: vec4<f32>,
    mark_b: vec4<f32>,
    // a layer over all faces: rgb and how much of it; the face with one more: its number, how much
    glow: vec4<f32>,
    glow_face: vec4<f32>,
    // the colour of that one layer more
    glow_more: vec4<f32>,
    // the edge faces of the sheet: the colour of a square one, and of the most slanted
    edge_square: vec4<f32>,
    edge_slanted: vec4<f32>,
};
@group(0) @binding(0) var<uniform> zones: array<Zone, 255>;
@group(0) @binding(1) var<uniform> look: Look;

struct V { @builtin(position) pos: vec4<f32>, @location(0) color: vec3<f32> };

// q: along, along when flat, across (of a bend: the part of it), height
fn place(q: vec4<f32>, z: Zone) -> vec3<f32> {
    let along = q.x + (q.y - q.x) * look.size.w;
    if (z.o.w == 0.0) {
        return z.o.xyz + along * z.x.xyz + q.z * z.y.xyz + q.w * z.n.xyz;
    }
    let t = look.sheet.x;
    let up = z.o.w > 0.0;
    let hi = select(t - q.w, q.w, up);
    let e = t * (1.0 - look.sheet.y) - hi;
    let a = q.z * z.x.w;
    var out = z.y.w * q.z;
    var lift = 0.0;
    if (z.x.w > 1e-4) {
        let half = sin(a * 0.5);
        out = z.y.w / z.x.w * sin(a);
        lift = z.y.w / z.x.w * 2.0 * half * half;
    }
    let high = hi + lift + e * (1.0 - cos(a));
    return z.o.xyz + along * z.x.xyz + (out + e * sin(a)) * z.y.xyz + select(t - high, high, up) * z.n.xyz;
}

fn card(p: vec3<f32>) -> vec4<f32> {
    return vec4<f32>(p.x / look.size.x * 2.0 - 1.0, 1.0 - p.y / look.size.y * 2.0, clamp(0.5 - p.z / look.size.z, 0.0, 1.0), 1.0);
}

// zf: the number of the piece or bend (behind its point: how red an edge face is, 0.125 to 0.875; 0: no
// edge face) and of the face; n and m: the direction folded and flat
@vertex fn vs_sheet(@location(0) q: vec4<f32>, @location(1) zf: vec2<f32>, @location(2) n: vec3<f32>, @location(3) m: vec3<f32>) -> V {
    let z = zones[u32(zf.x)];
    let d = n + (m - n) * look.size.w;
    let a = q.z * z.x.w * z.o.w;
    let c = select(1.0, cos(a), z.o.w != 0.0);
    let s = select(0.0, sin(a), z.o.w != 0.0);
    let r = d.x * z.x.xyz + (d.y * c - d.z * s) * z.y.xyz + (d.y * s + d.z * c) * z.n.xyz;
    var color = look.color.rgb;
    let red = fract(zf.x);
    if (red > 0.1) { color = mix(look.edge_square.rgb, look.edge_slanted.rgb, clamp((red - 0.125) / 0.75, 0.0, 1.0)); }
    if (zf.y == look.mark_b.w) { color = look.mark_b.rgb; }
    if (zf.y == look.mark_a.w) { color = look.mark_a.rgb; }
    var v: V;
    v.pos = card(place(q, z));
    v.color = min(color * (look.light.w + look.color.w * max(dot(r, look.light.xyz), 0.0)), vec3<f32>(1.0));
    v.color = mix(v.color, look.glow.rgb, look.glow.w);
    if (zf.y == look.glow_face.x) { v.color = mix(v.color, look.glow_more.rgb, look.glow_face.y); }
    return v;
}

// a line as two triangles; how: which piece, and which of the six corners
@vertex fn vs_edge(@location(0) p: vec4<f32>, @location(1) q: vec4<f32>, @location(2) how: vec2<f32>) -> V {
    let z = zones[u32(how.x)];
    let a = place(p, z);
    let b = place(q, z);
    let d = (b.xy - a.xy) / max(length(b.xy - a.xy), 1e-6);
    let side = vec2<f32>(-d.y, d.x) * look.sheet.z * 0.5;
    // 0 a+, 1 a-, 2 b-, 3 b+; half a pixel longer at both ends
    let k = i32(how.y);
    let end = k >= 2;
    let plus = k == 0 || k == 3;
    let at = select(a, b, end);
    let along = select(-0.5, 0.5, end);
    var v: V;
    v.pos = card(vec3<f32>(at.xy + d * along + select(-side, side, plus), at.z + look.sheet.w));
    v.color = look.edge.rgb;
    return v;
}

@fragment fn fs(v: V) -> @location(0) vec4<f32> { return vec4<f32>(v.color, 1.0); }
";

struct Drawn {
    pipe: wgpu::RenderPipeline,
    group: wgpu::BindGroup,
}

pub(crate) struct Bones {
    sheet: Drawn,
    edge: Drawn,
    zones: wgpu::Buffer,
    look: wgpu::Buffer,
    /// the mesh the card has: its number, triangles and lines with their counts of corners
    mesh: Option<(u64, [(wgpu::Buffer, u32); 2])>,
}

impl Bones {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, depth: wgpu::TextureFormat, samples: u32) -> Bones {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("sheet"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let uniform = |size: usize| {
            device.create_buffer(&wgpu::BufferDescriptor { label: None, size: size as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
        };
        let (zones, look) = (uniform(MOST * 64), uniform(12 * 16));
        let drawn = |entry: &str, attributes: &[wgpu::VertexAttribute], stride: usize| {
            let pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 4 * stride as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes })],
                },
                fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(format.into())] }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState { format: depth, depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::Less), stencil: Default::default(), bias: Default::default() }),
                multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
                multiview_mask: None,
                cache: None,
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipe.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry { binding: 0, resource: zones.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: look.as_entire_binding() }],
            });
            Drawn { pipe, group }
        };
        let sheet = drawn("vs_sheet", &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x2, 2 => Float32x3, 3 => Float32x3], TRI);
        let edge = drawn("vs_edge", &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x2], LINE);
        Bones { sheet, edge, zones, look, mesh: None }
    }

    /// sends what is new: the mesh when it is another one, the places always
    pub fn ready(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, m: &Moving) {
        if self.mesh.as_ref().is_none_or(|x| x.0 != m.id) {
            let buffer = |list: &[f32], n: usize| (device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(list), usage: wgpu::BufferUsages::VERTEX }), (list.len() / n) as u32);
            self.mesh = Some((m.id, [buffer(&m.mesh.0, TRI), buffer(&m.mesh.1, LINE)]));
        }
        queue.write_buffer(&self.zones, 0, bytemuck::cast_slice(&m.zones));
        queue.write_buffer(&self.look, 0, bytemuck::cast_slice(&m.look));
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass) {
        let Some((_, mesh)) = &self.mesh else { return };
        for (d, (buffer, n)) in [&self.sheet, &self.edge].into_iter().zip(mesh) {
            if *n > 0 {
                pass.set_pipeline(&d.pipe);
                pass.set_bind_group(0, &d.group, &[]);
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..*n, 0..1);
            }
        }
    }
}
