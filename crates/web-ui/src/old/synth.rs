// use std::rc::Rc;
// use tl_audio::{AdditivePatch, AdsrParams, PartialConfig};
// use tl_wgpu::WgpuDevice;
// use wasm_bindgen::JsValue;

// use crate::{AdsrWidget, Page, add_div, AdditivePatchWidget}; 

// pub struct Synth;
 



// const MAX_PARTIALS: usize = 8;
// const MAX_FX: usize = 4;

// impl Synth {
//     pub fn mount(page: &Page, gpu: &Rc<WgpuDevice>) -> Result<(), JsValue> {
//         let doc = &page.document;
//         let root = add_div(doc, &page.content, "synth-panel")?;

//         let initial_adsr = AdsrParams {
//             attack_sec: 0.05,
//             decay_sec: 0.40,
//             sustain_level: 0.80,
//             release_sec: 0.30,
//         };

//         // // 1. Standalone Master / Global ADSR Widget
//         // AdsrWidget::mount(
//         //     doc,
//         //     &root,
//         //     gpu,
//         //     "Envelope (ADSR)",
//         //     initial_adsr,

//         //     |_updated_adsr| {},
//         // )?;

//         // 2. Additive Patch Widget (includes per-partial slots, params, and partial ADSR)
//         let mut initial_patch = AdditivePatch::<MAX_PARTIALS, MAX_FX>::empty(0.80);
//         initial_patch.partials[0] = Some(PartialConfig::Harmonic {
//             ratio: 1.0,
//             gain: 0.70,
//             adsr: initial_adsr,
//         });

//         AdditivePatchWidget::mount(
//             doc,
//             &root,
//             gpu,
//             "Additive Patch",
//             initial_patch,

//             |_updated_patch| {},
//         )?;

//         Ok(())
//     }
// }




// // use std::cell::RefCell;
// // use std::rc::Rc;

// // use tl_audio::{
// //     AudioSource, AdsrParams,  
// // };
// // use tl_wgpu::{SCOPE_LEN, ScopeRenderer, WgpuContext, AdsrRenderer};
// // use wasm_bindgen::{JsCast, JsValue, closure::Closure};
// // use wasm_bindgen_futures::spawn_local;
// // use web_sys::{AudioContext, AudioProcessingEvent};

// // use crate::{
// //     Page, add_button, add_canvas, add_div, add_heading, add_slider, 
// // };

// // // type SynthEngine = Chain<Chain<HybridVoice<6>, FormantFilter>, AdsrEnvelope>;

// // pub struct Synth;

// // impl Synth {
// //     pub fn mount(page: &Page) -> Result<(), JsValue> {
// //         let doc = &page.document;
// //         let root = add_div(doc, &page.content, "synth-panel")?;
// //         add_heading(doc, &root, "h2", "Hybrid Formant Synthesizer")?;

// //         // 1. Initialize HybridVoice -> FormantFilter -> AdsrEnvelope
// //         let ratios = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
// //         let amps = [1.0, 0.55, 0.35, 0.22, 0.14, 0.08];
// //         let voice = HybridVoice::new(110.0, ratios, amps, DEFAULT_SAMPLE_RATE);
// //         let formant = FormantFilter::new(
// //             [730.0, 1090.0, 2440.0],
// //             [1.0, 0.55, 0.3],
// //             DEFAULT_SAMPLE_RATE,
// //         );
// //         let initial_adsr = AdsrParams {
// //             attack_sec: 0.01,
// //             decay_sec: 0.8,
// //             sustain_level: 0.0,
// //             release_sec: 0.2,
// //         };
// //         let env = AdsrEnvelope::new(
// //             initial_adsr.attack_sec,
// //             initial_adsr.decay_sec,
// //             initial_adsr.sustain_level,
// //             initial_adsr.release_sec,
// //             DEFAULT_SAMPLE_RATE,
// //         );

// //         let engine = Rc::new(RefCell::new(Chain {
// //             source: Chain {
// //                 source: voice,
// //                 effect: formant,
// //             },
// //             effect: env,
// //         }));
// //         let scope_ring = Rc::new(RefCell::new([0.0f32; SCOPE_LEN]));

// //         // 2. Transport Controls: Start/Stop Toggle + Pluck Trigger
// //         let controls = add_div(doc, &root, "synth-controls")?;
// //         let audio_ctx: Rc<RefCell<Option<AudioContext>>> = Rc::new(RefCell::new(None));
// //         let is_playing = Rc::new(RefCell::new(false));

// //         // Button 1: Start / Stop toggle
// //         {
// //             let engine = Rc::clone(&engine);
// //             let scope_ring = Rc::clone(&scope_ring);
// //             let audio_ctx = Rc::clone(&audio_ctx);
// //             let is_playing = Rc::clone(&is_playing);

// //             add_button(doc, &controls, "Start", move |btn| {
// //                 let mut playing = is_playing.borrow_mut();
// //                 if !*playing {
// //                     if audio_ctx.borrow().is_none() {
// //                         if let Ok(ctx) =
// //                             start_webaudio(Rc::clone(&engine), Rc::clone(&scope_ring))
// //                         {
// //                             *audio_ctx.borrow_mut() = Some(ctx);
// //                         }
// //                     } else if let Some(ctx) = audio_ctx.borrow().as_ref() {
// //                         let _ = ctx.resume();
// //                     }

// //                     let mut eng = engine.borrow_mut();
// //                     let freq = eng.source.source.freq_hz;
// //                     eng.source.source.trigger(freq);
// //                     eng.effect.trigger();

// //                     *playing = true;
// //                     btn.set_text_content(Some("Stop"));
// //                 } else {
// //                     if let Some(ctx) = audio_ctx.borrow().as_ref() {
// //                         let _ = ctx.suspend();
// //                     }
// //                     *playing = false;
// //                     btn.set_text_content(Some("Start"));
// //                 }
// //             })?;
// //         }

// //         // Button 2: Pluck trigger
// //         {
// //             let engine = Rc::clone(&engine);
// //             let scope_ring = Rc::clone(&scope_ring);
// //             let audio_ctx = Rc::clone(&audio_ctx);
// //             let is_playing = Rc::clone(&is_playing);

// //             add_button(doc, &controls, "Pluck", move |_btn| {
// //                 if !*is_playing.borrow() {
// //                     if audio_ctx.borrow().is_none() {
// //                         if let Ok(ctx) =
// //                             start_webaudio(Rc::clone(&engine), Rc::clone(&scope_ring))
// //                         {
// //                             *audio_ctx.borrow_mut() = Some(ctx);
// //                         }
// //                     } else if let Some(ctx) = audio_ctx.borrow().as_ref() {
// //                         let _ = ctx.resume();
// //                     }
// //                 }

// //                 let mut eng = engine.borrow_mut();
// //                 let freq = eng.source.source.freq_hz;
// //                 eng.source.source.trigger(freq);
// //                 eng.effect.trigger();
// //             })?;
// //         }

// //         // 3. ADSR Widget (WebGPU Envelope Preview + Sliders)
// //         {
// //             let engine = Rc::clone(&engine);
// //             AdsrWidget::mount(
// //                 doc,
// //                 &root,
// //                 "Amplitude Envelope (ADSR)",
// //                 initial_adsr,
// //                 move |adsr| {
// //                     let mut eng = engine.borrow_mut();
// //                     eng.effect.attack_sec = adsr.attack_sec;
// //                     eng.effect.decay_sec = adsr.decay_sec;
// //                     eng.effect.sustain_level = adsr.sustain_level;
// //                     eng.effect.release_sec = adsr.release_sec;
// //                 },
// //             )?;
// //         }

// //         // 4. Voice Parameter Sliders
// //         {
// //             let engine = Rc::clone(&engine);
// //             add_slider(doc, &root, "Pitch", 55.0, 440.0, 110.0, "Hz", move |hz| {
// //                 engine.borrow_mut().source.source.freq_hz = hz;
// //             })?;
// //         }

// //         {
// //             let engine = Rc::clone(&engine);
// //             add_slider(
// //                 doc,
// //                 &root,
// //                 "Vowel Formant (Ah -> Ee -> Oo)",
// //                 0.0,
// //                 1.0,
// //                 0.0,
// //                 "",
// //                 move |morph| {
// //                     engine
// //                         .borrow_mut()
// //                         .source
// //                         .effect
// //                         .set_vowel_morph(morph, DEFAULT_SAMPLE_RATE);
// //                 },
// //             )?;
// //         }

// //         {
// //             let engine = Rc::clone(&engine);
// //             add_slider(doc, &root, "FM Attack Transient", 0.0, 5.0, 1.5, "", move |amt| {
// //                 let mut eng = engine.borrow_mut();
// //                 eng.source.source.fm_amount = amt;
// //                 eng.source.source.fm_index = amt;
// //             })?;
// //         }

// //         {
// //             let engine = Rc::clone(&engine);
// //             add_slider(doc, &root, "Noise Burst", 0.0, 1.0, 0.35, "", move |amt| {
// //                 let mut eng = engine.borrow_mut();
// //                 eng.source.source.noise_amount = amt;
// //                 eng.source.source.noise_env = amt;
// //             })?;
// //         }

// //         // 5. WebGPU Oscilloscope Canvas
// //         let canvas = add_canvas(doc, &root, 640, 200)?;
// //         {
// //             let scope_ring = Rc::clone(&scope_ring);
// //             spawn_local(async move {
// //                 let Ok(gpu) = WgpuContext::from_canvas(canvas).await else {
// //                     return;
// //                 };
// //                 let scope = ScopeRenderer::new(&gpu.device, gpu.format);
// //                 start_render_loop(gpu, scope, scope_ring);
// //             });
// //         }

// //         Ok(())
// //     }
// // }

// // fn start_webaudio(
// //     engine: Rc<RefCell<SynthEngine>>,
// //     scope_ring: Rc<RefCell<[f32; SCOPE_LEN]>>,
// // ) -> Result<AudioContext, JsValue> {
// //     let ctx = AudioContext::new()?;
// //     let _ = ctx.resume()?;

// //     let node = ctx
// //         .create_script_processor_with_buffer_size_and_number_of_input_channels_and_number_of_output_channels(
// //             1024, 0, 1,
// //         )?;

// //     let mut render_buf = [0.0f32; 1024];
// //     let callback = Closure::<dyn FnMut(AudioProcessingEvent)>::new(
// //         move |event: AudioProcessingEvent| {
// //             let Ok(out_buf) = event.output_buffer() else {
// //                 return;
// //             };

// //             engine.borrow_mut().render(&mut render_buf);

// //             {
// //                 let mut ring = scope_ring.borrow_mut();
// //                 let copy_len = SCOPE_LEN.min(render_buf.len());
// //                 ring[..copy_len].copy_from_slice(&render_buf[..copy_len]);
// //             }

// //             let _ = out_buf.copy_to_channel(&render_buf, 0);
// //         },
// //     );

// //     node.set_onaudioprocess(Some(callback.as_ref().unchecked_ref()));
// //     node.connect_with_audio_node(&ctx.destination())?;
// //     callback.forget();

// //     Ok(ctx)
// // }

// // fn start_render_loop(
// //     gpu: WgpuContext,
// //     mut scope: ScopeRenderer,
// //     scope_ring: Rc<RefCell<[f32; SCOPE_LEN]>>,
// // ) {
// //     let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
// //     let g = Rc::clone(&f);

// //     *g.borrow_mut() = Some(Closure::new(move || {
// //         {
// //             let samples = scope_ring.borrow();
// //             scope.update(&gpu.queue, &*samples);
// //         }
// //         gpu.render_frame(|pass| {
// //             scope.render(pass);
// //         });

// //         if let Some(win) = web_sys::window() {
// //             let _ = win.request_animation_frame(
// //                 f.borrow().as_ref().unwrap().as_ref().unchecked_ref(),
// //             );
// //         }
// //     }));

// //     if let Some(win) = web_sys::window() {
// //         let _ = win.request_animation_frame(
// //             g.borrow().as_ref().unwrap().as_ref().unchecked_ref(),
// //         );
// //     }
// // }
