use crate::envelope::{AdsrParams, AdsrState};
use crate::noise::WhiteNoise;
use crate::harmonics::HarmonicInterval;

#[derive(Clone, Copy)]
pub enum PartialConfig {
    Harmonic {
        ratio: f32,
        gain: f32,
        adsr: AdsrParams,
    },
    HarmonicSeries {
        interval: HarmonicInterval,
        gain: f32,
        adsr: AdsrParams,
    },
    Fm {
        ratio: f32,
        index: f32,
        adsr: AdsrParams,
    },
    Noise {
        gain: f32,
        adsr: AdsrParams,
    },
    Sample {
        data: &'static [f32], // Stored in flash on your microcontroller
        root_freq_hz: f32,    // Original pitch of the recording (<= 0.0 for unpitched)
        sample_rate_hz: f32,  // Recording sample rate (e.g. 48_000.0)
        gain: f32,
        adsr: AdsrParams,
    },
}
impl PartialConfig {
    pub const fn gain(self) -> f32 {
        match self {
            Self::Harmonic { gain, .. }
            | Self::HarmonicSeries { gain, .. }
            | Self::Noise { gain, .. }
            | Self::Sample { gain, .. } => gain,
            Self::Fm { .. } => 0.5,
        }
    }

    pub const fn effective_ratio(self, fallback: f32) -> f32 {
        match self {
            Self::Harmonic { ratio, .. } | Self::Fm { ratio, .. } => ratio,
            Self::HarmonicSeries { interval, .. } => interval.ratio(),
            _ => fallback,
        }
    }

    /// Converts this partial to another kind while preserving ADSR, gain, and ratio.
    pub fn into_kind(self, kind_idx: usize, fallback_ratio: f32) -> Self {
        let adsr = self.adsr();
        let gain = self.gain();
        let ratio = self.effective_ratio(fallback_ratio);
        match kind_idx {
            1 => Self::HarmonicSeries {
                interval: HarmonicInterval::nearest(ratio),
                gain,
                adsr,
            },
            2 => Self::Fm { ratio, index: 1.0, adsr },
            3 => Self::Noise { gain, adsr },
            _ => Self::Harmonic { ratio, gain, adsr },
        }
    }
 
    pub const fn adsr(self) -> AdsrParams {
        match self {
            Self::Harmonic { adsr, .. }
            | Self::HarmonicSeries { adsr, .. }
            | Self::Fm { adsr, .. }
            | Self::Noise { adsr, .. }
            | Self::Sample { adsr, .. } => adsr,
        }
    }

    pub fn set_adsr(&mut self, new_adsr: AdsrParams) {
        match self {
            Self::Harmonic { adsr, .. }
            | Self::HarmonicSeries { adsr, .. }
            | Self::Fm { adsr, .. }
            | Self::Noise { adsr, .. }
            | Self::Sample { adsr, .. } => *adsr = new_adsr,
        }
    }
}

impl core::fmt::Display for PartialConfig {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match *self {
            Self::Harmonic { ratio, gain, .. } => {
                write!(f, "Harm ×{ratio:.2} ({gain:.2})")
            }
            Self::HarmonicSeries { interval, gain, .. } => {
                let (n, d) = interval.ratio_fraction();
                write!(f, "{n}/{d} {} ({gain:.2})", interval.name())
            }
            Self::Fm { ratio, index, .. } => {
                write!(f, "FM ×{ratio:.2} (idx {index:.2})")
            }
            Self::Noise { gain, .. } => {
                write!(f, "Noise ({gain:.2})")
            }
            Self::Sample { gain, .. } => {
                write!(f, "Sample ({gain:.2})")
            }
        }
    }
}


#[derive(Clone, Copy)]
pub struct Patch<const MAX_PARTIALS: usize> {
    pub partials: [Option<PartialConfig>; MAX_PARTIALS],
    pub master_gain: f32,
}

#[derive(Clone, Copy, Default)]
pub struct PartialState {
    /// Oscillator phase in radians [0, TAU), or sample playback index for Sample partials
    pub phase: f32,
    pub env: AdsrState,
}

impl PartialState {

    pub const fn new() -> Self {
        Self {
            phase: 0.0,
            env: AdsrState::new(),
        }
    }
    
    #[inline]
    pub fn trigger(&mut self) {
        self.phase = 0.0;
        self.env.trigger();
    }

    #[inline]
    pub fn release(&mut self) {
        self.env.release();
    }

    /// Renders one sample for this partial given its matching config.
    /// Returns `(audio_out, pm_mod_out)`.
    #[inline]
    pub fn tick(
        &mut self,
        config: &PartialConfig,
        base_freq_hz: f32,
        inv_sr: f32,
        pm_in: f32,
        noise: &mut WhiteNoise,
    ) -> (f32, f32) {
        match *config {
            PartialConfig::Harmonic { ratio, gain, ref adsr } => {
                let env = self.env.next_sample(adsr, inv_sr);
                let partial_freq = base_freq_hz * ratio;
                if env <= 0.0 || partial_freq >= 0.5 / inv_sr {
                    return (0.0, 0.0);
                }
                let out = libm::sinf(self.phase + pm_in) * gain * env;
                self.advance_phase(partial_freq, inv_sr);
                (out, 0.0)
            }
            PartialConfig::HarmonicSeries { interval, gain, ref adsr } => {
                let env = self.env.next_sample(adsr, inv_sr);
                let partial_freq = base_freq_hz * interval.ratio();
                if env <= 0.0 || partial_freq >= 0.5 / inv_sr {
                    return (0.0, 0.0);
                }
                let out = libm::sinf(self.phase + pm_in) * gain * env;
                self.advance_phase(partial_freq, inv_sr);
                (out, 0.0)
            }
            PartialConfig::Fm { ratio, index, ref adsr } => {
                let env = self.env.next_sample(adsr, inv_sr);
                let partial_freq = base_freq_hz * ratio;
                if env <= 0.0 || partial_freq >= 0.5 / inv_sr {
                    return (0.0, 0.0);
                }
                let mod_out = libm::sinf(self.phase) * index * env;
                self.advance_phase(partial_freq, inv_sr);
                (0.0, mod_out)
            }
            PartialConfig::Noise { gain, ref adsr } => {
                let env = self.env.next_sample(adsr, inv_sr);
                if env <= 0.0 {
                    return (0.0, 0.0);
                }
                (noise.next_sample() * gain * env, 0.0)
            }
            PartialConfig::Sample {
                data,
                root_freq_hz,
                sample_rate_hz,
                gain,
                ref adsr,
            } => {
                let env = self.env.next_sample(adsr, inv_sr);
                if env <= 0.0 || data.is_empty() {
                    return (0.0, 0.0);
                }

                let idx = self.phase as usize;
                if idx >= data.len() {
                    self.env.force_idle();
                    return (0.0, 0.0);
                }

                // Linear interpolation between adjacent samples
                let frac = self.phase - (idx as f32);
                let s0 = data[idx];
                let s1 = if idx + 1 < data.len() { data[idx + 1] } else { 0.0 };
                let sample = s0 + (s1 - s0) * frac;

                // Pitch-scale if root_freq_hz > 0.0, otherwise play back 1:1
                let pitch_ratio = if root_freq_hz > 0.0 {
                    base_freq_hz / root_freq_hz
                } else {
                    1.0
                };
                self.phase += pitch_ratio * sample_rate_hz * inv_sr;

                (sample * gain * env, 0.0)
            }
        }
    }

    #[inline]
    fn advance_phase(&mut self, freq_hz: f32, inv_sr: f32) {
        self.phase += core::f32::consts::TAU * freq_hz * inv_sr;
        if self.phase >= core::f32::consts::TAU {
            self.phase -= core::f32::consts::TAU;
        }
    }
}
