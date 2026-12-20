// use crate::effect::EffectState;
// use crate::envelope::AdsrState;
// use crate::format::AudioFormat;
// use crate::noise::WhiteNoise;
// use crate::partial::PartialState;
// use crate::patch::{AdditivePatch, WaveguidePatch};

// /// Common interface implemented by all voice engines so a single `VoicePool`
// /// can manage polyphony, note-on/off, and voice stealing for any synth type.
// pub trait Voice {
//     type Patch;

//     fn trigger(&mut self, freq_hz: f32, patch: &Self::Patch, format: AudioFormat);
//     fn release(&mut self);
//     fn is_active(&self) -> bool;
//     fn render(
//         &mut self,
//         patch: &Self::Patch,
//         format: AudioFormat,
//         scratch: &mut [f32],
//         output: &mut [f32],
//     );
// }

// // ---------------------------------------------------------------------------
// // 1. Additive / FM / Noise / Sample Voice
// // ---------------------------------------------------------------------------

// pub struct AdditiveVoice<const MAX_PARTIALS: usize, const MAX_FX: usize> {
//     pub freq_hz: f32,
//     partials: [PartialState; MAX_PARTIALS],
//     effects: [EffectState; MAX_FX],
//     noise: WhiteNoise,
// }

// impl<const MAX_PARTIALS: usize, const MAX_FX: usize> AdditiveVoice<MAX_PARTIALS, MAX_FX> {
//     pub const fn new(seed: u32) -> Self {
//         Self {
//             freq_hz: 440.0,
//             partials: [PartialState::new(); MAX_PARTIALS],
//             effects: [EffectState::None; MAX_FX],
//             noise: WhiteNoise::new(seed),
//         }
//     }
// }

// impl<const MAX_PARTIALS: usize, const MAX_FX: usize> Voice
//     for AdditiveVoice<MAX_PARTIALS, MAX_FX>
// {
//     type Patch = AdditivePatch<MAX_PARTIALS, MAX_FX>;

//     fn trigger(&mut self, freq_hz: f32, patch: &Self::Patch, _format: AudioFormat) {
//         self.freq_hz = freq_hz;

//         for (slot, state) in patch.partials.iter().zip(self.partials.iter_mut()) {
//             if slot.is_some() {
//                 state.trigger();
//             }
//         }

//         for (fx_cfg, fx_state) in patch.effects.iter().zip(self.effects.iter_mut()) {
//             *fx_state = EffectState::from_config(fx_cfg.as_ref());
//         }
//     }

//     fn release(&mut self) {
//         for state in self.partials.iter_mut() {
//             state.release();
//         }
//     }

//     fn is_active(&self) -> bool {
//         self.partials.iter().any(|p| p.env.is_active())
//     }

//     fn render(
//         &mut self,
//         patch: &Self::Patch,
//         format: AudioFormat,
//         scratch: &mut [f32],
//         output: &mut [f32],
//     ) {
//         let inv_sr = format.inv_sample_rate();

//         // 1. Render active partials into the isolated mono scratch buffer
//         for sample in scratch.iter_mut() {
//             let mut audio_sum = 0.0;
//             let mut pm_bus = 0.0;

//             for (slot, state) in patch.partials.iter().zip(self.partials.iter_mut()) {
//                 if let Some(config) = slot {
//                     let (audio, pm) =
//                         state.tick(config, self.freq_hz, inv_sr, pm_bus, &mut self.noise);
//                     audio_sum += audio;
//                     pm_bus += pm;
//                 }
//             }

//             *sample = audio_sum * patch.master_gain;
//         }

//         // 2. Process per-voice insert effects (e.g. Formant or SVF) in series
//         for (fx_cfg, fx_state) in patch.effects.iter().zip(self.effects.iter_mut()) {
//             fx_state.process(fx_cfg.as_ref(), format, scratch);
//         }

//         // 3. Accumulate into the shared output bus
//         for (out, &s) in output.iter_mut().zip(scratch.iter()) {
//             *out += s;
//         }
//     }
// }

// // ---------------------------------------------------------------------------
// // 2. Karplus-Strong Waveguide Voice
// // ---------------------------------------------------------------------------

// pub struct WaveguideVoice<const MAX_DELAY: usize, const MAX_FX: usize> {
//     pub freq_hz: f32,
//     delay_line: [f32; MAX_DELAY],
//     write_idx: usize,
//     delay_len: usize,
//     prev_sample: f32,
//     env: AdsrState,
//     effects: [EffectState; MAX_FX],
//     noise: WhiteNoise,
// }

// impl<const MAX_DELAY: usize, const MAX_FX: usize> WaveguideVoice<MAX_DELAY, MAX_FX> {
//     pub const fn new(seed: u32) -> Self {
//         Self {
//             freq_hz: 440.0,
//             delay_line: [0.0; MAX_DELAY],
//             write_idx: 0,
//             delay_len: 100,
//             prev_sample: 0.0,
//             env: AdsrState::new(),
//             effects: [EffectState::None; MAX_FX],
//             noise: WhiteNoise::new(seed),
//         }
//     }
// }

// impl<const MAX_DELAY: usize, const MAX_FX: usize> Voice
//     for WaveguideVoice<MAX_DELAY, MAX_FX>
// {
//     type Patch = WaveguidePatch<MAX_FX>;

//     fn trigger(&mut self, freq_hz: f32, patch: &Self::Patch, format: AudioFormat) {
//         self.freq_hz = freq_hz;
//         let sr = format.sample_rate_hz as f32;
//         let len = ((sr / freq_hz.max(20.0)) as usize).clamp(2, MAX_DELAY - 1);
//         self.delay_len = len;

//         for i in 0..len {
//             self.delay_line[i] = self.noise.next_sample() * patch.waveguide.pluck_gain;
//         }
//         self.write_idx = 0;
//         self.prev_sample = 0.0;
//         self.env.trigger();

//         for (fx_cfg, fx_state) in patch.effects.iter().zip(self.effects.iter_mut()) {
//             *fx_state = EffectState::from_config(fx_cfg.as_ref());
//         }
//     }

//     fn release(&mut self) {
//         self.env.release();
//     }

//     fn is_active(&self) -> bool {
//         self.env.is_active()
//     }

//     fn render(
//         &mut self,
//         patch: &Self::Patch,
//         format: AudioFormat,
//         scratch: &mut [f32],
//         output: &mut [f32],
//     ) {
//         let inv_sr = format.inv_sample_rate();
//         let damping = patch.waveguide.damping.clamp(0.0, 0.9999);

//         for sample in scratch.iter_mut() {
//             let env = self.env.next_sample(&patch.waveguide.adsr, inv_sr);
//             if env <= 0.0 {
//                 *sample = 0.0;
//                 continue;
//             }

//             let read_idx = (self.write_idx + MAX_DELAY - self.delay_len) % MAX_DELAY;
//             let current = self.delay_line[read_idx];
//             let filtered = 0.5 * (current + self.prev_sample) * damping;
//             self.prev_sample = current;
//             self.delay_line[self.write_idx] = filtered;
//             self.write_idx = (self.write_idx + 1) % MAX_DELAY;

//             *sample = current * env * patch.master_gain;
//         }

//         for (fx_cfg, fx_state) in patch.effects.iter().zip(self.effects.iter_mut()) {
//             fx_state.process(fx_cfg.as_ref(), format, scratch);
//         }

//         for (out, &s) in output.iter_mut().zip(scratch.iter()) {
//             *out += s;
//         }
//     }
// }


