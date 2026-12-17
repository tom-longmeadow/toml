use crate::effect::EffectConfig;
use crate::envelope::AdsrParams;
use crate::partial::PartialConfig;

/// Top-level preset enum if you want a single type to pass around or store in preset banks
#[derive(Clone, Copy)]
pub enum Patch<const MAX_PARTIALS: usize, const MAX_FX: usize> {
    Additive(AdditivePatch<MAX_PARTIALS, MAX_FX>),
    Waveguide(WaveguidePatch<MAX_FX>),
}

/// Stateless configuration for an additive / FM / noise / sample voice
#[derive(Clone, Copy)]
pub struct AdditivePatch<const MAX_PARTIALS: usize, const MAX_FX: usize> {
    pub partials: [Option<PartialConfig>; MAX_PARTIALS],
    pub effects: [Option<EffectConfig>; MAX_FX],
    pub master_gain: f32,
}

impl<const MAX_PARTIALS: usize, const MAX_FX: usize> AdditivePatch<MAX_PARTIALS, MAX_FX> {
    pub const fn empty(master_gain: f32) -> Self {
        Self {
            partials: [None; MAX_PARTIALS],
            effects: [None; MAX_FX],
            master_gain,
        }
    }
}

/// Stateless physical-modeling parameters for a Karplus-Strong waveguide
#[derive(Clone, Copy, PartialEq)]
pub struct WaveguideParams {
    pub damping: f32,     // String energy loss per cycle (e.g. 0.996)
    pub pluck_gain: f32,  // Initial noise excitation level
    pub adsr: AdsrParams, // Amplitude / damping envelope on note-off
}

/// Stateless configuration for a plucked-string waveguide voice
#[derive(Clone, Copy)]
pub struct WaveguidePatch<const MAX_FX: usize> {
    pub waveguide: WaveguideParams,
    pub effects: [Option<EffectConfig>; MAX_FX],
    pub master_gain: f32,
}

impl<const MAX_FX: usize> WaveguidePatch<MAX_FX> {
    pub const fn new(waveguide: WaveguideParams, master_gain: f32) -> Self {
        Self {
            waveguide,
            effects: [None; MAX_FX],
            master_gain,
        }
    }
}
