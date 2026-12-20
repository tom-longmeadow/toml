use crate::envelope::{EnvelopeParams, EnvelopeState};
use crate::harmonics::HarmonicInterval;
use crate::noise::WhiteNoise;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartialKind {
    Harmonic,
    HarmonicSeries,
    Fm,
    Noise,
    Sample,
}

impl PartialKind {
    /// Playable/editable kinds exposed in the partial editor dropdown.
    pub const EDITABLE: [Self; 4] = [
        Self::Harmonic,
        Self::HarmonicSeries,
        Self::Fm,
        Self::Noise,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Harmonic => "Harmonic",
            Self::HarmonicSeries => "Series",
            Self::Fm => "FM",
            Self::Noise => "Noise",
            Self::Sample => "Sample",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Partial {
    Harmonic {
        ratio: f32,
        gain: f32,
        env: EnvelopeParams,
    },
    HarmonicSeries {
        interval: HarmonicInterval,
        octave: u8,
        gain: f32,
        env: EnvelopeParams,
    },
    Fm {
        ratio: f32,
        index: f32,
        env: EnvelopeParams,
    },
    Noise {
        gain: f32,
        env: EnvelopeParams,
    },
    Sample {
        data: &'static [f32], // Stored in flash on your microcontroller
        root_freq_hz: f32,    // Original pitch of the recording (<= 0.0 for unpitched)
        sample_rate_hz: f32,  // Recording sample rate (e.g. 48_000.0)
        gain: f32,
        env: EnvelopeParams,
    },
}

impl Partial {
    pub const fn kind(self) -> PartialKind {
        match self {
            Self::Harmonic { .. } => PartialKind::Harmonic,
            Self::HarmonicSeries { .. } => PartialKind::HarmonicSeries,
            Self::Fm { .. } => PartialKind::Fm,
            Self::Noise { .. } => PartialKind::Noise,
            Self::Sample { .. } => PartialKind::Sample,
        }
    }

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
            Self::HarmonicSeries {
                interval, octave, ..
            } => interval.ratio(octave),
            _ => fallback,
        }
    }

    pub const fn env(self) -> EnvelopeParams {
        match self {
            Self::Harmonic { env, .. }
            | Self::HarmonicSeries { env, .. }
            | Self::Fm { env, .. }
            | Self::Noise { env, .. }
            | Self::Sample { env, .. } => env,
        }
    }

    pub fn set_env(&mut self, new_env: EnvelopeParams) {
        match self {
            Self::Harmonic { env, .. }
            | Self::HarmonicSeries { env, .. }
            | Self::Fm { env, .. }
            | Self::Noise { env, .. }
            | Self::Sample { env, .. } => *env = new_env,
        }
    }

    /// Converts this partial to another kind while preserving envelope, gain, and ratio.
    pub fn into_kind(self, kind: PartialKind, fallback_ratio: f32) -> Self {
        let env = self.env();
        let gain = self.gain();
        let ratio = self.effective_ratio(fallback_ratio);
        match kind {
            PartialKind::Harmonic => Self::Harmonic { ratio, gain, env },
            PartialKind::HarmonicSeries => {
                let (interval, octave) = HarmonicInterval::nearest(ratio);
                Self::HarmonicSeries {
                    interval,
                    octave,
                    gain,
                    env,
                }
            }
            PartialKind::Fm => Self::Fm {
                ratio,
                index: 1.0,
                env,
            },
            PartialKind::Noise => Self::Noise { gain, env },
            PartialKind::Sample => match self {
                Self::Sample { .. } => self,
                _ => Self::Sample {
                    data: &[],
                    root_freq_hz: 0.0,
                    sample_rate_hz: 48_000.0,
                    gain,
                    env,
                },
            },
        }
    }
}

impl core::fmt::Display for Partial {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match *self {
            Self::Harmonic { ratio, gain, .. } => {
                write!(f, "Harm ×{ratio:.2} ({gain:.2})")
            }
            Self::HarmonicSeries {
                interval,
                octave,
                gain,
                ..
            } => {
                let (n, d) = interval.ratio_fraction(octave);
                match interval.harmonic_number(octave) {
                    Some(h) => write!(f, "{n}/{d} {} (H{h}) ({gain:.2})", interval.name()),
                    None => write!(f, "{n}/{d} {} ({gain:.2})", interval.name()),
                }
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

#[derive(Clone, Copy, Default)]
pub struct PartialState {
    /// Oscillator phase in radians [0, TAU), or sample playback index for Sample partials
    pub phase: f32,
    pub env: EnvelopeState,
}

impl PartialState {
    pub const fn new() -> Self {
        Self {
            phase: 0.0,
            env: EnvelopeState::new(),
        }
    }

    #[inline]
    pub fn trigger(&mut self, env: &EnvelopeParams) {
        self.phase = 0.0;
        self.env.trigger(env);
    }

    #[inline]
    pub fn release(&mut self, env: &EnvelopeParams) {
        self.env.release(env);
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.env.is_active()
    }

    /// Renders one sample for this partial given its matching definition.
    /// Returns `(audio_out, pm_mod_out)`.
    #[inline]
    pub fn tick(
        &mut self,
        partial: &Partial,
        base_freq_hz: f32,
        inv_sr: f32,
        pm_in: f32,
        noise: &mut WhiteNoise,
    ) -> (f32, f32) {
        match *partial {
            Partial::Harmonic {
                ratio,
                gain,
                ref env,
            } => {
                let amp = self.env.next_sample(env, inv_sr);
                let partial_freq = base_freq_hz * ratio;
                if amp <= 0.0 || partial_freq >= 0.5 / inv_sr {
                    return (0.0, 0.0);
                }
                let out = libm::sinf(self.phase + pm_in) * gain * amp;
                self.advance_phase(partial_freq, inv_sr);
                (out, 0.0)
            }
            Partial::HarmonicSeries {
                interval,
                octave,
                gain,
                ref env,
            } => {
                let amp = self.env.next_sample(env, inv_sr);
                let partial_freq = base_freq_hz * interval.ratio(octave);
                if amp <= 0.0 || partial_freq >= 0.5 / inv_sr {
                    return (0.0, 0.0);
                }
                let out = libm::sinf(self.phase + pm_in) * gain * amp;
                self.advance_phase(partial_freq, inv_sr);
                (out, 0.0)
            }
            Partial::Fm {
                ratio,
                index,
                ref env,
            } => {
                let amp = self.env.next_sample(env, inv_sr);
                let partial_freq = base_freq_hz * ratio;
                if amp <= 0.0 || partial_freq >= 0.5 / inv_sr {
                    return (0.0, 0.0);
                }
                let mod_out = libm::sinf(self.phase) * index * amp;
                self.advance_phase(partial_freq, inv_sr);
                (0.0, mod_out)
            }
            Partial::Noise { gain, ref env } => {
                let amp = self.env.next_sample(env, inv_sr);
                if amp <= 0.0 {
                    return (0.0, 0.0);
                }
                (noise.next_sample() * gain * amp, 0.0)
            }
            Partial::Sample {
                data,
                root_freq_hz,
                sample_rate_hz,
                gain,
                ref env,
            } => {
                let amp = self.env.next_sample(env, inv_sr);
                if amp <= 0.0 || data.is_empty() {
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
                let s1 = if idx + 1 < data.len() {
                    data[idx + 1]
                } else {
                    0.0
                };
                let sample = s0 + (s1 - s0) * frac;

                // Pitch-scale if root_freq_hz > 0.0, otherwise play back 1:1
                let pitch_ratio = if root_freq_hz > 0.0 {
                    base_freq_hz / root_freq_hz
                } else {
                    1.0
                };
                self.phase += pitch_ratio * sample_rate_hz * inv_sr;

                (sample * gain * amp, 0.0)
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
