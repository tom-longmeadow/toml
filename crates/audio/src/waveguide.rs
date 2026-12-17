// use crate::{AudioSource, noise::WhiteNoise};

// pub struct Waveguide<const MAX_DELAY: usize> {
//     delay_line: [f32; MAX_DELAY],
//     write_idx: usize,
//     delay_len: usize,
//     prev_sample: f32,
//     pub damping: f32,
// }

// impl<const MAX_DELAY: usize> Waveguide<MAX_DELAY> {
//     pub const fn new() -> Self {
//         Self {
//             delay_line: [0.0; MAX_DELAY],
//             write_idx: 0,
//             delay_len: 100,
//             prev_sample: 0.0,
//             damping: 0.996,
//         }
//     }

//     pub fn pluck(&mut self, freq_hz: f32, sample_rate: f32, noise: &mut WhiteNoise) {
//         let len = ((sample_rate / freq_hz.max(20.0)) as usize).clamp(2, MAX_DELAY - 1);
//         self.delay_len = len;
//         for i in 0..len {
//             self.delay_line[i] = noise.next_sample();
//         }
//         self.write_idx = 0;
//         self.prev_sample = 0.0;
//     }
// }

// impl<const MAX_DELAY: usize> AudioSource for Waveguide<MAX_DELAY> {
//     fn render(&mut self, output: &mut [f32]) {
//         for s in output.iter_mut() {
//             let read_idx = (self.write_idx + MAX_DELAY - self.delay_len) % MAX_DELAY;
//             let current = self.delay_line[read_idx];
//             // One-pole lowpass loop filter for string energy loss
//             let filtered = 0.5 * (current + self.prev_sample) * self.damping;
//             self.prev_sample = current;
//             self.delay_line[self.write_idx] = filtered;
//             self.write_idx = (self.write_idx + 1) % MAX_DELAY;
//             *s = current;
//         }
//     }
// }
