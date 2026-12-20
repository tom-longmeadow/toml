#![no_std]

pub mod envelope;
pub mod filter;
pub mod noise; 
pub mod synth;
pub mod waveguide;
pub mod partial;
pub mod voice;
pub mod format;
pub mod source;
pub mod effect;
pub mod formant;
pub mod patch;
pub mod voice_pool;
pub mod master_fx;
pub mod harmonics;

pub use effect::{AudioEffect, MasterEffect};
pub use envelope::{AdsrParams, AdParams, ArParams, DahdsrParams, 
    EnvelopeParams, EnvelopeKind, EnvelopeStage, EnvelopeState};
pub use format::AudioFormat;
pub use partial::*;
//pub use patch::{Patch, AdditivePatch};
pub use source::AudioSource;
//pub use synth::{Synth, midi_to_hz};
//pub use voice_pool::{SoundSource, VoicePool};
pub use harmonics::{HarmonicInterval, IntervalFamily};
 