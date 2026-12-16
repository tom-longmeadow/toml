use tl_core::{Error, Streamable};
use tl_rtos::StreamWorker;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use wgpu::util::DeviceExt;

const SCOPE_LEN: usize = 512;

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

struct TestSine {
    phase: f32,
    inc: f32,
    sample_rate: f32,
}

impl TestSine {
    fn new(freq_hz: f32, sample_rate: u32) -> Self {
        let sr = sample_rate as f32;
        Self {
            phase: 0.0,
            inc: freq_hz / sr,
            sample_rate: sr,
        }
    }
}

impl Streamable<f32> for TestSine {
    fn process(&mut self, out: &mut [f32]) -> Result<(), Error> {
        for sample in out.iter_mut() {
            *sample = (self.phase * core::f32::consts::TAU).sin() * 0.2;
            self.phase = (self.phase + self.inc).fract();
        }
        Ok(())
    }
}

struct ScopeGpu {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    vertex_buf: wgpu::Buffer,
    verts: [[f32; 2]; SCOPE_LEN],
}

impl ScopeGpu {
    async fn new(canvas: HtmlCanvasElement) -> Result<Self, JsValue> {
        let width = canvas.width().max(1);
        let height = canvas.height().max(1);

        let instance = wgpu::Instance::default();

        #[cfg(target_arch = "wasm32")]
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
            .map_err(|e| JsValue::from_str(&format!("Surface error: {e}")))?;

        #[cfg(not(target_arch = "wasm32"))]
        let surface: wgpu::Surface<'static> = {
            let _ = canvas;
            unreachable!("WebSequencer runs on wasm32")
        };

        // let surface = instance
        //     .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
        //     .map_err(|e| JsValue::from_str(&format!("Surface error: {e}")))?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .ok_or_else(|| JsValue::from_str("No compatible GPU adapter found"))?;

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    // Use WebGL2-compatible limits so Safari/Firefox/Chrome all work
                    required_limits: wgpu::Limits::downlevel_webgl2_defaults(),
                    ..Default::default()
                },
                None,
            )
            .await
            .map_err(|e| JsValue::from_str(&format!("Device error: {e}")))?;

        let mut config = surface
            .get_default_config(&adapter, width, height)
            .ok_or_else(|| JsValue::from_str("Surface not supported by adapter"))?;
        config.present_mode = wgpu::PresentMode::Fifo;
        surface.configure(&device, &config);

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
                targets: &[Some(config.format.into())],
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

        Ok(Self {
            surface,
            device,
            queue,
            pipeline,
            vertex_buf,
            verts,
        })
    }

    fn update_samples(&mut self, samples: &[f32]) {
        let n = samples.len().min(SCOPE_LEN);
        for i in 0..n {
            self.verts[i][1] = samples[i] * 3.0;
        }
        self.queue
            .write_buffer(&self.vertex_buf, 0, bytemuck_cast_verts(&self.verts));
    }

    fn render(&self) {
        let Ok(frame) = self.surface.get_current_texture() else {
            return;
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, self.vertex_buf.slice(..));
            pass.draw(0..SCOPE_LEN as u32, 0..1);
        }

        self.queue.submit(Some(encoder.finish()));
        frame.present();
    }
}

/// Zero-dependency byte slice view of `[[f32; 2]; SCOPE_LEN]`.
#[inline]
fn bytemuck_cast_verts(verts: &[[f32; 2]; SCOPE_LEN]) -> &[u8] {
    unsafe {
        core::slice::from_raw_parts(
            verts.as_ptr() as *const u8,
            core::mem::size_of_val(verts),
        )
    }
}

#[wasm_bindgen]
pub struct WebSequencer {
    worker: StreamWorker<TestSine>,
    gpu: ScopeGpu,
}

#[wasm_bindgen]
impl WebSequencer {
    /// Async constructor (`await WebSequencer.create(canvas, sampleRate)` in JS).
    pub async fn create(canvas: HtmlCanvasElement, sample_rate: u32) -> Result<Self, JsValue> {
        let gpu = ScopeGpu::new(canvas).await?;
        let worker = StreamWorker::new(TestSine::new(440.0, sample_rate), sample_rate, 128);
        Ok(Self { worker, gpu })
    }

    pub fn set_freq(&mut self, freq_hz: f32) {
        let sr = self.worker.stream().sample_rate;
        self.worker.stream_mut().inc = freq_hz / sr;
    }

    pub fn process(&mut self, now_us: f64, out: &mut [f32]) {
        let ts = now_us as u64;
        let _ = self.worker.process(ts, || ts, out);
        self.gpu.update_samples(out);
    }

    pub fn render(&self) {
        self.gpu.render();
    }
}