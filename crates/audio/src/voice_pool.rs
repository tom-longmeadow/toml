// use crate::format::AudioFormat;
// use crate::voice::Voice;

// #[derive(Clone, Copy, Default)]
// struct VoiceSlot {
//     note: Option<u8>,
//     held: bool,
//     age: u32,
// }

// pub struct VoicePool<V: Voice, const VOICES: usize> {
//     pub patch: V::Patch,
//     voices: [V; VOICES],
//     slots: [VoiceSlot; VOICES],
//     age_counter: u32,
// }

// impl<V: Voice, const VOICES: usize> VoicePool<V, VOICES> {
//     pub const fn new(patch: V::Patch, voices: [V; VOICES]) -> Self {
//         Self {
//             patch,
//             voices,
//             slots: [VoiceSlot {
//                 note: None,
//                 held: false,
//                 age: 0,
//             }; VOICES],
//             age_counter: 0,
//         }
//     }

//     /// Triggers a note using frequency in Hz (optionally tagged with a MIDI note number)
//     pub fn note_on(&mut self, note: u8, freq_hz: f32, format: AudioFormat) {
//         if VOICES == 0 {
//             return;
//         }

//         let idx = self.allocate_voice(note);
//         self.age_counter = self.age_counter.wrapping_add(1);
//         self.slots[idx] = VoiceSlot {
//             note: Some(note),
//             held: true,
//             age: self.age_counter,
//         };
//         self.voices[idx].trigger(freq_hz, &self.patch, format);
//     }

//     /// Releases all voices currently holding `note`
//     pub fn note_off(&mut self, note: u8) {
//         for (slot, voice) in self.slots.iter_mut().zip(self.voices.iter_mut()) {
//             if slot.held && slot.note == Some(note) {
//                 slot.held = false;
//                 voice.release();
//             }
//         }
//     }

//     /// Immediately releases all held notes (e.g., on panic / patch switch)
//     pub fn all_notes_off(&mut self) {
//         for (slot, voice) in self.slots.iter_mut().zip(self.voices.iter_mut()) {
//             if slot.held {
//                 slot.held = false;
//                 voice.release();
//             }
//         }
//     }

//     /// Returns `true` if at least one voice is still producing audio
//     pub fn is_active(&self) -> bool {
//         self.voices.iter().any(|v| v.is_active())
//     }

//     /// Sums all active voices in this pool into `output` (`+=`).
//     /// `scratch` must be at least `format.frames as usize` long.
//     pub fn render(&mut self, format: AudioFormat, scratch: &mut [f32], output: &mut [f32]) {
//         let frames = format.frames as usize;
//         let scratch_slice = &mut scratch[..frames];
//         let out_slice = &mut output[..frames];

//         for (slot, voice) in self.slots.iter_mut().zip(self.voices.iter_mut()) {
//             if voice.is_active() {
//                 voice.render(&self.patch, format, scratch_slice, out_slice);
//             } else if slot.note.is_some() {
//                 // Clean up slot metadata once the envelope finishes releasing
//                 slot.note = None;
//                 slot.held = false;
//             }
//         }
//     }

//     /// Voice allocation priority:
//     /// 1. Same MIDI note already playing (re-trigger in place to avoid double-stacking)
//     /// 2. Completely idle voice (`!voice.is_active()`)
//     /// 3. Oldest released voice (`!slot.held`)
//     /// 4. Oldest held voice (hard voice steal)
//     fn allocate_voice(&self, note: u8) -> usize {
//         // 1. Re-use slot if this exact note is already sounding
//         for (i, slot) in self.slots.iter().enumerate() {
//             if slot.note == Some(note) {
//                 return i;
//             }
//         }

//         // 2. First completely idle voice
//         for (i, voice) in self.voices.iter().enumerate() {
//             if !voice.is_active() {
//                 return i;
//             }
//         }

//         // 3. Oldest voice that is already in its release tail
//         let mut best_released: Option<(usize, u32)> = None;
//         for (i, slot) in self.slots.iter().enumerate() {
//             if !slot.held {
//                 let age_diff = self.age_counter.wrapping_sub(slot.age);
//                 if best_released.map_or(true, |(_, max_age)| age_diff > max_age) {
//                     best_released = Some((i, age_diff));
//                 }
//             }
//         }
//         if let Some((idx, _)) = best_released {
//             return idx;
//         }

//         // 4. All voices are held down: steal the oldest held voice
//         let mut oldest_idx = 0;
//         let mut max_age = 0;
//         for (i, slot) in self.slots.iter().enumerate() {
//             let age_diff = self.age_counter.wrapping_sub(slot.age);
//             if age_diff >= max_age {
//                 max_age = age_diff;
//                 oldest_idx = i;
//             }
//         }
//         oldest_idx
//     }
// }


// pub trait SoundSource {
//     fn note_on(&mut self, note: u8, freq_hz: f32, format: AudioFormat);
//     fn note_off(&mut self, note: u8);
//     fn all_notes_off(&mut self);
//     fn render(&mut self, format: AudioFormat, scratch: &mut [f32], output: &mut [f32]);
// }

// impl<V: Voice, const VOICES: usize> SoundSource for VoicePool<V, VOICES> {
//     fn note_on(&mut self, note: u8, freq_hz: f32, format: AudioFormat) {
//         self.note_on(note, freq_hz, format);
//     }
//     fn note_off(&mut self, note: u8) {
//         self.note_off(note);
//     }
//     fn all_notes_off(&mut self) {
//         self.all_notes_off();
//     }
//     fn render(&mut self, format: AudioFormat, scratch: &mut [f32], output: &mut [f32]) {
//         self.render(format, scratch, output);
//     }
// }