use wgpu::util::DeviceExt;

const ADSR_VERT_COUNT: usize = 5;

const ADSR_SHADER_WGSL: &str = r#"
@vertex
fn vs_main(@location(0) pos: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(pos, 0.0, 1.0);
}

@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return vec4<f32>(0.95, 0.65, 0.2, 1.0);
}
"#;

pub struct AdsrRenderer {
    pipeline: wgpu::RenderPipeline,
    vertex_buf: wgpu::Buffer,
    verts: [[f32; 2]; ADSR_VERT_COUNT],
}

impl AdsrRenderer {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("adsr_shader"),
            source: wgpu::ShaderSource::Wgsl(ADSR_SHADER_WGSL.into()),
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("adsr_pipeline"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: 8,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(format.into())],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let verts = [[-0.95, -0.85]; ADSR_VERT_COUNT];
        let vertex_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("adsr_verts"),
            contents: cast_verts(&verts),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });

        Self {
            pipeline,
            vertex_buf,
            verts,
        }
    }

    pub fn update(
        &mut self,
        queue: &wgpu::Queue,
        attack_sec: f32,
        decay_sec: f32,
        sustain_level: f32,
        release_sec: f32,
    ) {
        let a = attack_sec.max(0.0);
        let d = decay_sec.max(0.0);
        let s = sustain_level.clamp(0.0, 1.0);
        let r = release_sec.max(0.0);

        // Allocate 75% of width proportionally to A+D+R and 25% to the sustain hold preview
        let adr_total = (a + d + r).max(0.001);
        let hold = adr_total * 0.33;
        let total = adr_total + hold;

        // Map [0, total] -> [-0.95, 0.95] and [0.0, 1.0] -> [-0.85, 0.85]
        let map_x = |t: f32| (t / total) * 1.9 - 0.95;
        let map_y = |lvl: f32| lvl * 1.7 - 0.85;

        self.verts = [
            [map_x(0.0), map_y(0.0)],             // Start (0)
            [map_x(a), map_y(1.0)],               // Attack peak (1.0)
            [map_x(a + d), map_y(s)],             // Decay end -> Sustain level
            [map_x(a + d + hold), map_y(s)],      // Sustain hold plateau
            [map_x(a + d + hold + r), map_y(0.0)],// Release end (0)
        ];

        queue.write_buffer(&self.vertex_buf, 0, cast_verts(&self.verts));
    }

    pub fn render(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vertex_buf.slice(..));
        pass.draw(0..ADSR_VERT_COUNT as u32, 0..1);
    }
}

#[inline]
fn cast_verts(verts: &[[f32; 2]; ADSR_VERT_COUNT]) -> &[u8] {
    unsafe {
        core::slice::from_raw_parts(
            verts.as_ptr() as *const u8,
            core::mem::size_of_val(verts),
        )
    }
}
