// use crate::effect::MasterEffect;
// use crate::format::AudioFormat;
// use crate::voice_pool::SoundSource;

// /// Converts MIDI note number (0..=127) to frequency in Hz (A4 = 69 = 440.0 Hz)
// #[inline]
// pub fn midi_to_hz(note: u8) -> f32 {
//     440.0 * libm::powf(2.0, ((note as f32) - 69.0) / 12.0)
// }

// pub struct Synth<'a> {
//     pub parts: &'a mut [&'a mut dyn SoundSource],
//     pub master_effects: &'a mut [&'a mut dyn MasterEffect],
//     pub voice_scratch: &'a mut [f32],
//     pub mix_bus: &'a mut [f32],
//     pub master_gain: f32,
// }

// impl<'a> Synth<'a> {
//     pub fn new(
//         parts: &'a mut [&'a mut dyn SoundSource],
//         master_effects: &'a mut [&'a mut dyn MasterEffect],
//         voice_scratch: &'a mut [f32],
//         mix_bus: &'a mut [f32],
//     ) -> Self {
//         Self {
//             parts,
//             master_effects,
//             voice_scratch,
//             mix_bus,
//             master_gain: 0.8,
//         }
//     }

//     pub fn note_on(&mut self, part_idx: usize, note: u8, format: AudioFormat) {
//         if let Some(part) = self.parts.get_mut(part_idx) {
//             part.note_on(note, midi_to_hz(note), format);
//         }
//     }

//     pub fn note_off(&mut self, part_idx: usize, note: u8) {
//         if let Some(part) = self.parts.get_mut(part_idx) {
//             part.note_off(note);
//         }
//     }

//     pub fn all_notes_off(&mut self) {
//         for part in self.parts.iter_mut() {
//             part.all_notes_off();
//         }
//     }

//     pub fn render(&mut self, format: AudioFormat, output: &mut [f32]) {
//         let frames = (format.frames as usize)
//             .min(self.voice_scratch.len())
//             .min(self.mix_bus.len());

//         let mut block_format = format;
//         block_format.frames = frames as u16;

//         let scratch = &mut self.voice_scratch[..frames];
//         let mix = &mut self.mix_bus[..frames];
//         mix.fill(0.0);

//         // 1. Render all registered voice pools (additive, waveguide, etc.)
//         for part in self.parts.iter_mut() {
//             part.render(block_format, scratch, mix);
//         }

//         // 2. Run all registered master effects in series
//         for fx in self.master_effects.iter_mut() {
//             fx.process(block_format, mix);
//         }

//         // 3. Apply master gain and write mono or interleaved stereo
//         let gain = self.master_gain;
//         match format.channels {
//             1 => {
//                 for (out, &s) in output[..frames].iter_mut().zip(mix.iter()) {
//                     *out = s * gain;
//                 }
//             }
//             2 => {
//                 for (i, &s) in mix.iter().enumerate() {
//                     let idx = i * 2;
//                     if idx + 1 < output.len() {
//                         let val = s * gain;
//                         output[idx] = val;
//                         output[idx + 1] = val;
//                     }
//                 }
//             }
//             _ => {}
//         }
//     }
// }
