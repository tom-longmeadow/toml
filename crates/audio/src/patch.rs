// use heapless::Vec;

// use crate::effect::EffectConfig;
// use crate::envelope::EnvelopeParams;
// use crate::partial::Partial;

// /// Stateless preset configuration shared across microcontrollers, desktop, and web UI.
// #[derive(Clone)]
// pub struct Patch<const MAX_PARTIALS: usize, const MAX_FX: usize> {
//     pub engine: SoundEngine<MAX_PARTIALS>,
//     pub effects: Vec<EffectConfig, MAX_FX>,
//     pub master_gain: f32,
// }

// impl<const MAX_PARTIALS: usize, const MAX_FX: usize> Patch<MAX_PARTIALS, MAX_FX> {
//     pub const fn new_additive(master_gain: f32) -> Self {
//         Self {
//             engine: SoundEngine::Additive {
//                 partials: Vec::new(),
//             },
//             effects: Vec::new(),
//             master_gain,
//         }
//     }

//     pub const fn new_waveguide(waveguide: WaveguideParams, master_gain: f32) -> Self {
//         Self {
//             engine: SoundEngine::Waveguide(waveguide),
//             effects: Vec::new(),
//             master_gain,
//         }
//     }
// }

// /// Core synthesis engine topology for a voice.
// #[derive(Clone)]
// pub enum SoundEngine<const MAX_PARTIALS: usize> {
//     Additive {
//         partials: Vec<Partial, MAX_PARTIALS>,
//     },
//     Waveguide(WaveguideParams),
// }

// /// Stateless physical-modeling parameters for a waveguide voice.
// #[derive(Clone, Copy, PartialEq)]
// pub struct WaveguideParams {
//     pub damping: f32,
//     pub pluck_gain: f32,
//     pub env: EnvelopeParams,
// }
