// use core::f32::consts::TAU;
// use crate::{AudioSource, noise::WhiteNoise};

// pub struct HybridVoice<const HARMONICS: usize> {
//     pub freq_hz: f32,
//     pub sample_rate: f32,
//     phases: [f32; HARMONICS],
//     pub ratios: [f32; HARMONICS],
//     pub amps: [f32; HARMONICS],
//     // FM transient state
//     mod_phase: f32,
//     pub mod_ratio: f32,
//     pub fm_amount: f32,
//     pub fm_index: f32,
//     pub fm_decay: f32,
//     // Attack noise burst
//     noise: WhiteNoise,
//     pub noise_amount: f32,
//     pub noise_env: f32,
//     pub noise_decay: f32,
// }

// impl<const HARMONICS: usize> HybridVoice<HARMONICS> {
//     pub fn new(
//         freq_hz: f32,
//         ratios: [f32; HARMONICS],
//         amps: [f32; HARMONICS],
//         sample_rate: f32,
//     ) -> Self {
//         Self {
//             freq_hz,
//             sample_rate,
//             phases: [0.0; HARMONICS],
//             ratios,
//             amps,
//             mod_phase: 0.0,
//             mod_ratio: 2.0,
//             fm_amount: 1.5,
//             fm_index: 1.5,
//             fm_decay: 0.9992,
//             noise: WhiteNoise::new(0x9E37_79B9, 0.25),
//             noise_amount: 0.35,
//             noise_env: 0.35,
//             noise_decay: 0.997,
//         }
//     }

//     pub fn trigger(&mut self, freq_hz: f32) {
//         self.freq_hz = freq_hz;
//         self.fm_index = self.fm_amount;
//         self.noise_env = self.noise_amount;
//     }
// }

// impl<const HARMONICS: usize> AudioSource for HybridVoice<HARMONICS> {
//     fn render(&mut self, output: &mut [f32]) {
//         let inv_sr = 1.0 / self.sample_rate;
//         for s in output.iter_mut() {
//             let mod_sig = libm::sinf(self.mod_phase) * self.fm_index;
//             self.mod_phase = (self.mod_phase + TAU * self.freq_hz * self.mod_ratio * inv_sr) % TAU;
//             self.fm_index *= self.fm_decay;

//             let mut sum = 0.0;
//             for i in 0..HARMONICS {
//                 let pm = if i == 0 { mod_sig } else { 0.0 };
//                 sum += libm::sinf(self.phases[i] + pm) * self.amps[i];
//                 self.phases[i] =
//                     (self.phases[i] + TAU * self.freq_hz * self.ratios[i] * inv_sr) % TAU;
//             }

//             let burst = self.noise.next_sample() * self.noise_env;
//             self.noise_env *= self.noise_decay;

//             *s = (sum + burst) * 0.25;
//         }
//     }
// }
