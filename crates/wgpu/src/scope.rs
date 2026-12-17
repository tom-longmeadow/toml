use wgpu::util::DeviceExt;

pub const SCOPE_LEN: usize = 512;

const SHADER_WGSL: &str = r#"
@vertex
fn vs_main(@location(0) pos: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(pos, 0.0, 1.0);
}

@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return vec4<f32>(0.2, 0.9, 0.5, 1.0);
}
"#;

pub struct ScopeRenderer {
    pipeline: wgpu::RenderPipeline,
    vertex_buf: wgpu::Buffer,
    verts: [[f32; 2]; SCOPE_LEN],
}

impl ScopeRenderer {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scope_shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_WGSL.into()),
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("scope_pipeline"),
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

        let mut verts = [[0.0f32; 2]; SCOPE_LEN];
        for (i, v) in verts.iter_mut().enumerate() {
            v[0] = (i as f32 / (SCOPE_LEN - 1) as f32) * 2.0 - 1.0;
        }

        let vertex_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("scope_verts"),
            contents: bytemuck_cast_verts(&verts),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });

        Self {
            pipeline,
            vertex_buf,
            verts,
        }
    }

    pub fn update(&mut self, queue: &wgpu::Queue, samples: &[f32]) {
        let n = samples.len().min(SCOPE_LEN);
        for i in 0..n {
            self.verts[i][1] = samples[i] * 3.0;
        }
        queue.write_buffer(&self.vertex_buf, 0, bytemuck_cast_verts(&self.verts));
    }

   pub fn render(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vertex_buf.slice(..));
        pass.draw(0..SCOPE_LEN as u32, 0..1);
    }
}

#[inline]
fn bytemuck_cast_verts(verts: &[[f32; 2]; SCOPE_LEN]) -> &[u8] {
    unsafe {
        core::slice::from_raw_parts(
            verts.as_ptr() as *const u8,
            core::mem::size_of_val(verts),
        )
    }
}
