use crate::format::AudioFormat; 
use crate::filter::{SvfParams, SvfState};
use crate::formant::{FormantParams, FormantState}; 

pub trait AudioEffect {
    type Params;
    fn process(&mut self, params: &Self::Params, format: AudioFormat, buffer: &mut [f32]);
}


/// Stateless per-voice effect configuration (stored inside Patch)
#[derive(Clone, Copy, PartialEq)]
pub enum EffectConfig {
    Svf(SvfParams),
    Formant(FormantParams),
}

/// Live per-voice effect state (stored inside Voice)
#[derive(Clone, Copy, Default)]
pub enum EffectState {
    #[default]
    None,
    Svf(SvfState),
    Formant(FormantState),
}

impl EffectState {
    #[inline]
    pub fn from_config(cfg: Option<&EffectConfig>) -> Self {
        match cfg {
            Some(EffectConfig::Svf(_)) => Self::Svf(SvfState::default()),
            Some(EffectConfig::Formant(_)) => Self::Formant(FormantState::default()),
            None => Self::None,
        }
    }

    #[inline]
    pub fn process(&mut self, cfg: Option<&EffectConfig>, format: AudioFormat, buffer: &mut [f32]) {
        match (cfg, self) {
            (Some(EffectConfig::Svf(p)), Self::Svf(s)) => s.process(p, format, buffer),
            (Some(EffectConfig::Formant(p)), Self::Formant(s)) => s.process(p, format, buffer),
            // Re-initialize state cleanly if a preset swaps effect types live
            (Some(new_cfg), state) => {
                *state = Self::from_config(Some(new_cfg));
                state.process(Some(new_cfg), format, buffer);
            }
            (None, _) => {}
        }
    }
}