use std::cell::RefCell;
use std::rc::Rc;

use tl_audio::{
    AudioSource, Chain, DEFAULT_SAMPLE_RATE,
    envelope::AdsrEnvelope,
    filter::FormantFilter,
    synth::HybridVoice,
};
use tl_wgpu::{SCOPE_LEN, ScopeRenderer, WgpuContext};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::spawn_local;
use web_sys::{AudioContext, AudioProcessingEvent};

use crate::{Page, add_button, add_canvas, add_div, add_heading, add_slider};

type SynthEngine = Chain<Chain<HybridVoice<6>, FormantFilter>, AdsrEnvelope>;

pub struct Synth;

impl Synth {
    pub fn mount(page: &Page) -> Result<(), JsValue> {
        let doc = &page.document;
        let root = add_div(doc, &page.content, "synth-panel")?;
        add_heading(doc, &root, "h2", "Hybrid Formant Synthesizer")?;

        // 1. Initialize HybridVoice -> FormantFilter -> AdsrEnvelope
        let ratios = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let amps = [1.0, 0.55, 0.35, 0.22, 0.14, 0.08];
        let voice = HybridVoice::new(110.0, ratios, amps, DEFAULT_SAMPLE_RATE);
        let formant = FormantFilter::new(
            [730.0, 1090.0, 2440.0],
            [1.0, 0.55, 0.3],
            DEFAULT_SAMPLE_RATE,
        );
        // Fast 10ms attack, 0.8s decay to silence (0.0 sustain)
        let env = AdsrEnvelope::new(0.01, 0.8, 0.0, 0.2, DEFAULT_SAMPLE_RATE);

        let engine = Rc::new(RefCell::new(Chain {
            source: Chain {
                source: voice,
                effect: formant,
            },
            effect: env,
        }));
        let scope_ring = Rc::new(RefCell::new([0.0f32; SCOPE_LEN]));

        // 2. Transport Controls: Start/Stop Toggle + Pluck Trigger
        let controls = add_div(doc, &root, "synth-controls")?;
        let audio_ctx: Rc<RefCell<Option<AudioContext>>> = Rc::new(RefCell::new(None));
        let is_playing = Rc::new(RefCell::new(false));

        // Button 1: Start / Stop toggle
        {
            let engine = Rc::clone(&engine);
            let scope_ring = Rc::clone(&scope_ring);
            let audio_ctx = Rc::clone(&audio_ctx);
            let is_playing = Rc::clone(&is_playing);

            add_button(doc, &controls, "Start", move |btn| {
                let mut playing = is_playing.borrow_mut();
                if !*playing {
                    if audio_ctx.borrow().is_none() {
                        if let Ok(ctx) =
                            start_webaudio(Rc::clone(&engine), Rc::clone(&scope_ring))
                        {
                            *audio_ctx.borrow_mut() = Some(ctx);
                        }
                    } else if let Some(ctx) = audio_ctx.borrow().as_ref() {
                        let _ = ctx.resume();
                    }

                    let mut eng = engine.borrow_mut();
                    let freq = eng.source.source.freq_hz;
                    eng.source.source.trigger(freq);
                    eng.effect.trigger();

                    *playing = true;
                    btn.set_text_content(Some("Stop"));
                } else {
                    if let Some(ctx) = audio_ctx.borrow().as_ref() {
                        let _ = ctx.suspend();
                    }
                    *playing = false;
                    btn.set_text_content(Some("Start"));
                }
            })?;
        }

        // Button 2: Pluck trigger
        {
            let engine = Rc::clone(&engine);
            let scope_ring = Rc::clone(&scope_ring);
            let audio_ctx = Rc::clone(&audio_ctx);
            let is_playing = Rc::clone(&is_playing);

            add_button(doc, &controls, "Pluck", move |_btn| {
                // Auto-start audio if the user clicks Pluck before Start
                if !*is_playing.borrow() {
                    if audio_ctx.borrow().is_none() {
                        if let Ok(ctx) =
                            start_webaudio(Rc::clone(&engine), Rc::clone(&scope_ring))
                        {
                            *audio_ctx.borrow_mut() = Some(ctx);
                        }
                    } else if let Some(ctx) = audio_ctx.borrow().as_ref() {
                        let _ = ctx.resume();
                    }
                }

                let mut eng = engine.borrow_mut();
                let freq = eng.source.source.freq_hz;
                eng.source.source.trigger(freq);
                eng.effect.trigger();
            })?;
        }

        // 3. Live Parameter Sliders
        {
            let engine = Rc::clone(&engine);
            add_slider(doc, &root, "Pitch", 55.0, 440.0, 110.0, "Hz", move |hz| {
                engine.borrow_mut().source.source.freq_hz = hz;
            })?;
        }

        {
            let engine = Rc::clone(&engine);
            add_slider(
                doc,
                &root,
                "Vowel Formant (Ah -> Ee -> Oo)",
                0.0,
                1.0,
                0.0,
                "",
                move |morph| {
                    engine
                        .borrow_mut()
                        .source
                        .effect
                        .set_vowel_morph(morph, DEFAULT_SAMPLE_RATE);
                },
            )?;
        }

        {
            let engine = Rc::clone(&engine);
            add_slider(doc, &root, "Envelope Attack", 0.005, 1.5, 0.01, "s", move |sec| {
                engine.borrow_mut().effect.attack_sec = sec;
            })?;
        }

        {
            let engine = Rc::clone(&engine);
            add_slider(doc, &root, "Envelope Decay", 0.05, 4.0, 0.8, "s", move |sec| {
                engine.borrow_mut().effect.decay_sec = sec;
            })?;
        }

        {
            let engine = Rc::clone(&engine);
            add_slider(doc, &root, "Sustain Level", 0.0, 1.0, 0.0, "", move |lvl| {
                engine.borrow_mut().effect.sustain_level = lvl;
            })?;
        }

        {
            let engine = Rc::clone(&engine);
            add_slider(doc, &root, "FM Attack Transient", 0.0, 5.0, 1.5, "", move |amt| {
                let mut eng = engine.borrow_mut();
                eng.source.source.fm_amount = amt;
                eng.source.source.fm_index = amt;
            })?;
        }

        {
            let engine = Rc::clone(&engine);
            add_slider(doc, &root, "Noise Burst", 0.0, 1.0, 0.35, "", move |amt| {
                let mut eng = engine.borrow_mut();
                eng.source.source.noise_amount = amt;
                eng.source.source.noise_env = amt;
            })?;
        }

        // 4. WebGPU Oscilloscope Canvas
        let canvas = add_canvas(doc, &root, 640, 200)?;
        {
            let scope_ring = Rc::clone(&scope_ring);
            spawn_local(async move {
                let Ok(gpu) = WgpuContext::from_canvas(canvas).await else {
                    return;
                };
                let scope = ScopeRenderer::new(&gpu.device, gpu.format);
                start_render_loop(gpu, scope, scope_ring);
            });
        }

        Ok(())
    }
}

fn start_webaudio(
    engine: Rc<RefCell<SynthEngine>>,
    scope_ring: Rc<RefCell<[f32; SCOPE_LEN]>>,
) -> Result<AudioContext, JsValue> {
    let ctx = AudioContext::new()?;
    let _ = ctx.resume()?;

    let node = ctx
        .create_script_processor_with_buffer_size_and_number_of_input_channels_and_number_of_output_channels(
            1024, 0, 1,
        )?;

    let mut render_buf = [0.0f32; 1024];
    let callback = Closure::<dyn FnMut(AudioProcessingEvent)>::new(
        move |event: AudioProcessingEvent| {
            let Ok(out_buf) = event.output_buffer() else {
                return;
            };

            engine.borrow_mut().render(&mut render_buf);

            {
                let mut ring = scope_ring.borrow_mut();
                let copy_len = SCOPE_LEN.min(render_buf.len());
                ring[..copy_len].copy_from_slice(&render_buf[..copy_len]);
            }

            let _ = out_buf.copy_to_channel(&render_buf, 0);
        },
    );

    node.set_onaudioprocess(Some(callback.as_ref().unchecked_ref()));
    node.connect_with_audio_node(&ctx.destination())?;
    callback.forget();

    Ok(ctx)
}

fn start_render_loop(
    gpu: WgpuContext,
    mut scope: ScopeRenderer,
    scope_ring: Rc<RefCell<[f32; SCOPE_LEN]>>,
) {
    let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
    let g = Rc::clone(&f);

    *g.borrow_mut() = Some(Closure::new(move || {
        {
            let samples = scope_ring.borrow();
            scope.update(&gpu.queue, &*samples);
        }
        gpu.render_frame(|pass| {
            scope.render(pass);
        });

        if let Some(win) = web_sys::window() {
            let _ = win.request_animation_frame(
                f.borrow().as_ref().unwrap().as_ref().unchecked_ref(),
            );
        }
    }));

    if let Some(win) = web_sys::window() {
        let _ = win.request_animation_frame(
            g.borrow().as_ref().unwrap().as_ref().unchecked_ref(),
        );
    }
}
