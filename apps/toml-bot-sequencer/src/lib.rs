use std::cell::RefCell;
use std::rc::Rc;

use tl_core::{Error, Streamable};
use tl_rtos::StreamWorker;
use tl_web_ui::{
    TelemetryHud, mount_button, mount_canvas, mount_div, mount_heading, mount_slider,
};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AudioContext, AudioContextState, AudioProcessingEvent, HtmlButtonElement,
    HtmlCanvasElement, Window,
};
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

#[inline]
fn bytemuck_cast_verts(verts: &[[f32; 2]; SCOPE_LEN]) -> &[u8] {
    unsafe {
        core::slice::from_raw_parts(
            verts.as_ptr() as *const u8,
            core::mem::size_of_val(verts),
        )
    }
}


struct AppState {
    worker: StreamWorker<TestSine>,
    gpu: ScopeGpu,
    ctx: AudioContext,
    _node: web_sys::ScriptProcessorNode,
    _audio_cb: Closure<dyn FnMut(AudioProcessingEvent)>,
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("No window")?;
    let document = window.document().ok_or("No document")?;
    let app = document.get_element_by_id("app").ok_or("Missing #app")?;

    mount_heading(&document, &app, "h2", "toml-bot Sequencer")?;
    let controls = mount_div(&document, &app, "controls")?;

    let state: Rc<RefCell<Option<AppState>>> = Rc::new(RefCell::new(None));
    let current_hz = Rc::new(RefCell::new(440.0f32));

    // Pre-declare canvas and HUD before mounting button so the click closure can capture them
    let canvas_slot: Rc<RefCell<Option<HtmlCanvasElement>>> = Rc::new(RefCell::new(None));

    // 1. Start / Pause button
    {
        let state = state.clone();
        let canvas_slot = canvas_slot.clone();
        let current_hz = current_hz.clone();
        let window_cb = window.clone();

        mount_button(&document, &controls, "Start Audio", move |btn: HtmlButtonElement| {
            let state = state.clone();
            let canvas_slot = canvas_slot.clone();
            let window = window_cb.clone();
            let init_hz = *current_hz.borrow();

            spawn_local(async move {
                if state.borrow().is_none() {
                    let Some(canvas) = canvas_slot.borrow().clone() else { return };
                    let Ok(ctx) = AudioContext::new() else { return };
                    let sample_rate = ctx.sample_rate() as u32;
                    let Ok(gpu) = ScopeGpu::new(canvas).await else { return };

                    let synth = TestSine::new(init_hz, sample_rate);
                    let worker = StreamWorker::new(synth, sample_rate, 128);

                    let Ok(node) = ctx
                        .create_script_processor_with_buffer_size_and_number_of_input_channels_and_number_of_output_channels(
                            SCOPE_LEN as u32,
                            0,
                            1,
                        )
                    else {
                        return;
                    };
                    let _ = node.connect_with_audio_node(&ctx.destination());

                    let audio_state = state.clone();
                    let perf = window.performance();
                    let audio_cb = Closure::<dyn FnMut(AudioProcessingEvent)>::new(
                        move |ev: AudioProcessingEvent| {
                            let now_us = perf
                                .as_ref()
                                .map(|p| (p.now() * 1000.0) as u64)
                                .unwrap_or(0);
                            let Ok(buf) = ev.output_buffer() else { return };
                            let Ok(mut out) = buf.get_channel_data(0) else { return };

                            if let Some(app) = audio_state.borrow_mut().as_mut() {
                                let _ = app.worker.process(now_us, || now_us, &mut out);
                                app.gpu.update_samples(&out);
                            }
                            let _ = buf.copy_to_channel(&out, 0);
                        },
                    );
                    node.set_onaudioprocess(Some(audio_cb.as_ref().unchecked_ref()));

                    *state.borrow_mut() = Some(AppState {
                        worker,
                        gpu,
                        ctx,
                        _node: node,
                        _audio_cb: audio_cb,
                    });
                    btn.set_text_content(Some("Running"));
                } else {
                    let promise = {
                        let guard = state.borrow();
                        let app = guard.as_ref().unwrap();
                        if app.ctx.state() == AudioContextState::Suspended {
                            btn.set_text_content(Some("Running"));
                            app.ctx.resume().ok()
                        } else {
                            btn.set_text_content(Some("Paused"));
                            app.ctx.suspend().ok()
                        }
                    };
                    if let Some(p) = promise {
                        let _ = JsFuture::from(p).await;
                    }
                }
            });
        })?;
    }

    // 2. Frequency slider
    {
        let state = state.clone();
        let current_hz = current_hz.clone();
        mount_slider(&document, &controls, "Freq:", 110.0, 880.0, 440.0, "Hz", move |hz| {
            *current_hz.borrow_mut() = hz;
            if let Some(app) = state.borrow_mut().as_mut() {
                let sr = app.worker.stream().sample_rate;
                app.worker.stream_mut().inc = hz / sr;
            }
        })?;
    }

    // 3. Scope canvas + live telemetry HUD
    let canvas = mount_canvas(&document, &app, 640, 180)?;
    *canvas_slot.borrow_mut() = Some(canvas);
    let hud = TelemetryHud::mount(&document, &app)?;

    // 4. Render & telemetry loop (~60 FPS render, ~1 Hz telemetry flush)
    start_raf_loop(window, state, hud);

    Ok(())
}

fn start_raf_loop(window: Window, state: Rc<RefCell<Option<AppState>>>, hud: TelemetryHud) {
    let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
    let g = f.clone();
    let w = window.clone();
    let mut frames: u32 = 0;

    *g.borrow_mut() = Some(Closure::new(move || {
        if let Some(app) = state.borrow_mut().as_mut() {
            app.gpu.render();
            frames = frames.wrapping_add(1);
            if frames % 60 == 0 {
                if let Some(telem) = app.worker.flush_telemetry() {
                    hud.update(&telem);
                }
            }
        }
        let _ = w.request_animation_frame(
            f.borrow().as_ref().unwrap().as_ref().unchecked_ref(),
        );
    }));

    let _ = window.request_animation_frame(
        g.borrow().as_ref().unwrap().as_ref().unchecked_ref(),
    );
}