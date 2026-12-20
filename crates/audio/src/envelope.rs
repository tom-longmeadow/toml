use crate::effect::AudioEffect;
use crate::format::AudioFormat;


#[derive(Clone, Copy, PartialEq)]
pub struct AdsrParams {
    pub attack_sec: f32,
    pub decay_sec: f32,
    pub sustain_level: f32,
    pub release_sec: f32,
}

impl Default for AdsrParams {
    fn default() -> Self {
        Self {
            attack_sec: 0.01,
            decay_sec: 0.2,
            sustain_level: 0.7,
            release_sec: 0.3,
        }
    }
}

/// One-shot percussive envelope (ignores note release)
#[derive(Clone, Copy, PartialEq)]
pub struct AdParams {
    pub attack_sec: f32,
    pub decay_sec: f32,
}

impl Default for AdParams {
    fn default() -> Self {
        Self {
            attack_sec: 0.005,
            decay_sec: 0.15,
        }
    }
}

/// Simple Attack-Release (holds at 1.0 until release)
#[derive(Clone, Copy, PartialEq)]
pub struct ArParams {
    pub attack_sec: f32,
    pub release_sec: f32,
}

impl Default for ArParams {
    fn default() -> Self {
        Self {
            attack_sec: 0.05,
            release_sec: 0.4,
        }
    }
}

/// Delayed envelope for harmonics that enter after the initial transient
#[derive(Clone, Copy, PartialEq)]
pub struct DahdsrParams {
    pub delay_sec: f32,
    pub attack_sec: f32,
    pub hold_sec: f32,
    pub decay_sec: f32,
    pub sustain_level: f32,
    pub release_sec: f32,
}

impl Default for DahdsrParams {
    fn default() -> Self {
        Self {
            delay_sec: 0.05,
            attack_sec: 0.05,
            hold_sec: 0.05,
            decay_sec: 0.2,
            sustain_level: 0.7,
            release_sec: 0.3,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum EnvelopeParams {
    Adsr(AdsrParams),
    Ad(AdParams),
    Ar(ArParams),
    Dahdsr(DahdsrParams),
}

impl Default for EnvelopeParams {
    fn default() -> Self {
        Self::Adsr(AdsrParams::default())
    }
}

impl From<AdsrParams> for EnvelopeParams {
    fn from(p: AdsrParams) -> Self {
        Self::Adsr(p)
    }
}

impl From<AdParams> for EnvelopeParams {
    fn from(p: AdParams) -> Self {
        Self::Ad(p)
    }
}

impl From<ArParams> for EnvelopeParams {
    fn from(p: ArParams) -> Self {
        Self::Ar(p)
    }
}

impl From<DahdsrParams> for EnvelopeParams {
    fn from(p: DahdsrParams) -> Self {
        Self::Dahdsr(p)
    }
}

impl EnvelopeParams {

    

    /// Normalizes any envelope variant into full DAHDSR stage parameters
    #[inline]
    pub const fn to_dahdsr(&self) -> DahdsrParams {
        match *self {
            Self::Adsr(p) => DahdsrParams {
                delay_sec: 0.0,
                attack_sec: p.attack_sec,
                hold_sec: 0.0,
                decay_sec: p.decay_sec,
                sustain_level: p.sustain_level,
                release_sec: p.release_sec,
            },
            Self::Ad(p) => DahdsrParams {
                delay_sec: 0.0,
                attack_sec: p.attack_sec,
                hold_sec: 0.0,
                decay_sec: p.decay_sec,
                sustain_level: 0.0,
                release_sec: 0.0,
            },
            Self::Ar(p) => DahdsrParams {
                delay_sec: 0.0,
                attack_sec: p.attack_sec,
                hold_sec: 0.0,
                decay_sec: 0.0,
                sustain_level: 1.0,
                release_sec: p.release_sec,
            },
            Self::Dahdsr(p) => p,
        }
    }
}


#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EnvelopeKind {
    #[default]
    Adsr,
    Ad,
    Ar,
    Dahdsr,
}

impl EnvelopeKind {
    pub const ALL: [Self; 4] = [Self::Adsr, Self::Ad, Self::Ar, Self::Dahdsr];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Adsr => "ADSR",
            Self::Ad => "AD",
            Self::Ar => "AR",
            Self::Dahdsr => "DAHDSR",
        }
    }

    pub fn default_params(self) -> EnvelopeParams {
        match self {
            Self::Adsr => EnvelopeParams::Adsr(AdsrParams::default()),
            Self::Ad => EnvelopeParams::Ad(AdParams::default()),
            Self::Ar => EnvelopeParams::Ar(ArParams::default()),
            Self::Dahdsr => EnvelopeParams::Dahdsr(DahdsrParams::default()),
        }
    }
}

impl From<&EnvelopeParams> for EnvelopeKind {
    fn from(p: &EnvelopeParams) -> Self {
        match p {
            EnvelopeParams::Adsr(_) => Self::Adsr,
            EnvelopeParams::Ad(_) => Self::Ad,
            EnvelopeParams::Ar(_) => Self::Ar,
            EnvelopeParams::Dahdsr(_) => Self::Dahdsr,
        }
    }
}

impl EnvelopeParams {
    pub const fn kind(&self) -> EnvelopeKind {
        match self {
            Self::Adsr(_) => EnvelopeKind::Adsr,
            Self::Ad(_) => EnvelopeKind::Ad,
            Self::Ar(_) => EnvelopeKind::Ar,
            Self::Dahdsr(_) => EnvelopeKind::Dahdsr,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum EnvelopeStage {
    #[default]
    Idle,
    Delay,
    Attack,
    Hold,
    Decay,
    Sustain,
    Release,
}
#[derive(Clone, Copy, Default)]
pub struct EnvelopeState {
    stage: EnvelopeStage,
    level: f32,
    timer_sec: f32,
}

impl EnvelopeState {
    pub const fn new() -> Self {
        Self {
            stage: EnvelopeStage::Idle,
            level: 0.0,
            timer_sec: 0.0,
        }
    }

    #[inline]
    pub fn trigger(&mut self, params: &EnvelopeParams) {
        self.timer_sec = 0.0;
        self.stage = match params {
            EnvelopeParams::Dahdsr(p) if p.delay_sec > 0.0 => EnvelopeStage::Delay,
            _ => EnvelopeStage::Attack,
        };
    }

    #[inline]
    pub fn release(&mut self, params: &EnvelopeParams) {
        if self.stage == EnvelopeStage::Idle {
            return;
        }
        // AD is a one-shot envelope; it finishes its decay naturally regardless of note-off
        if !matches!(params, EnvelopeParams::Ad(_)) {
            self.stage = EnvelopeStage::Release;
        }
    }

    #[inline]
    pub fn force_idle(&mut self) {
        self.level = 0.0;
        self.timer_sec = 0.0;
        self.stage = EnvelopeStage::Idle;
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.stage != EnvelopeStage::Idle
    }

    #[inline]
    pub fn next_sample(&mut self, params: &EnvelopeParams, inv_sr: f32) -> f32 {
        match *params {
            EnvelopeParams::Adsr(p) => {
                self.step(0.0, p.attack_sec, 0.0, p.decay_sec, p.sustain_level, p.release_sec, true, inv_sr)
            }
            EnvelopeParams::Ad(p) => {
                self.step(0.0, p.attack_sec, 0.0, p.decay_sec, 0.0, 0.0, false, inv_sr)
            }
            EnvelopeParams::Ar(p) => {
                self.step(0.0, p.attack_sec, 0.0, 0.0, 1.0, p.release_sec, true, inv_sr)
            }
            EnvelopeParams::Dahdsr(p) => {
                self.step(p.delay_sec, p.attack_sec, p.hold_sec, p.decay_sec, p.sustain_level, p.release_sec, true, inv_sr)
            }
        }
    }

    #[inline]
    pub fn next_adsr(&mut self, p: &AdsrParams, inv_sr: f32) -> f32 {
        self.step(0.0, p.attack_sec, 0.0, p.decay_sec, p.sustain_level, p.release_sec, true, inv_sr)
    }

    #[inline]
    pub fn next_ad(&mut self, p: &AdParams, inv_sr: f32) -> f32 {
        self.step(0.0, p.attack_sec, 0.0, p.decay_sec, 0.0, 0.0, false, inv_sr)
    }

    #[inline]
    pub fn next_ar(&mut self, p: &ArParams, inv_sr: f32) -> f32 {
        self.step(0.0, p.attack_sec, 0.0, 0.0, 1.0, p.release_sec, true, inv_sr)
    }

    #[inline]
    pub fn next_dahdsr(&mut self, p: &DahdsrParams, inv_sr: f32) -> f32 {
        self.step(p.delay_sec, p.attack_sec, p.hold_sec, p.decay_sec, p.sustain_level, p.release_sec, true, inv_sr)
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        delay_sec: f32,
        attack_sec: f32,
        hold_sec: f32,
        decay_sec: f32,
        sustain_level: f32,
        release_sec: f32,
        has_sustain: bool,
        inv_sr: f32,
    ) -> f32 {
        match self.stage {
            EnvelopeStage::Idle => 0.0,
            EnvelopeStage::Delay => {
                self.timer_sec += inv_sr;
                if self.timer_sec >= delay_sec {
                    self.timer_sec = 0.0;
                    self.stage = EnvelopeStage::Attack;
                }
                self.level
            }
            EnvelopeStage::Attack => {
                let step = inv_sr / attack_sec.max(0.001);
                self.level += step;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.timer_sec = 0.0;
                    self.stage = if hold_sec > 0.0 { EnvelopeStage::Hold } else { EnvelopeStage::Decay };
                }
                self.level
            }
            EnvelopeStage::Hold => {
                self.timer_sec += inv_sr;
                if self.timer_sec >= hold_sec {
                    self.timer_sec = 0.0;
                    self.stage = EnvelopeStage::Decay;
                }
                self.level
            }
            EnvelopeStage::Decay => {
                let target = if has_sustain { sustain_level.clamp(0.0, 1.0) } else { 0.0 };
                let step = ((1.0 - target) * inv_sr) / decay_sec.max(0.001);
                self.level -= step;
                if self.level <= target {
                    self.level = target;
                    self.stage = if !has_sustain || target <= 0.0001 {
                        EnvelopeStage::Idle
                    } else {
                        EnvelopeStage::Sustain
                    };
                }
                self.level
            }
            EnvelopeStage::Sustain => self.level,
            EnvelopeStage::Release => {
                let step = inv_sr / release_sec.max(0.001);
                self.level -= step;
                if self.level <= 0.0001 {
                    self.level = 0.0;
                    self.stage = EnvelopeStage::Idle;
                }
                self.level
            }
        }
    }
}

impl AudioEffect for EnvelopeState {
    type Params = EnvelopeParams;

    #[inline]
    fn process(&mut self, params: &EnvelopeParams, format: AudioFormat, buffer: &mut [f32]) {
        let inv_sr = format.inv_sample_rate();
        for s in buffer.iter_mut() {
            *s *= self.next_sample(params, inv_sr);
        }
    }
}


// use crate::format::AudioFormat;
// use crate::effect::AudioEffect;

// #[derive(Clone, Copy, PartialEq, Eq, Default)]
// pub enum Stage {
//     #[default]
//     Idle,
//     Attack,
//     Decay,
//     Sustain,
//     Release,
// }

// /// Stateless patch configuration (shared across all voices)
// #[derive(Clone, Copy, PartialEq)]
// pub struct AdsrParams {
//     pub attack_sec: f32,
//     pub decay_sec: f32,
//     pub sustain_level: f32,
//     pub release_sec: f32,
// }

// impl Default for AdsrParams {
//     fn default() -> Self {
//         Self {
//             attack_sec: 0.01,
//             decay_sec: 0.2,
//             sustain_level: 0.7,
//             release_sec: 0.3,
//         }
//     }
// }

// /// Per-voice / per-partial runtime state (8 bytes)
// #[derive(Clone, Copy, Default)]
// pub struct AdsrState {
//     stage: Stage,
//     level: f32,
// }

// impl AdsrState {

//     pub const fn new() -> Self {
//         Self {
//             stage: Stage::Idle,
//             level: 0.0,
//         }
//     }

//     #[inline]
//     pub fn trigger(&mut self) {
//         self.stage = Stage::Attack;
//     }

//     #[inline]
//     pub fn release(&mut self) {
//         if self.stage != Stage::Idle {
//             self.stage = Stage::Release;
//         }
//     }

//     #[inline]
//     pub fn force_idle(&mut self) {
//         self.level = 0.0;
//         self.stage = Stage::Idle;
//     }

//     #[inline]
//     pub fn is_active(&self) -> bool {
//         self.stage != Stage::Idle
//     }

//     #[inline]
//     pub fn next_sample(&mut self, params: &AdsrParams, inv_sr: f32) -> f32 {
//         match self.stage {
//             Stage::Idle => 0.0,
//             Stage::Attack => {
//                 let step = inv_sr / params.attack_sec.max(0.001);
//                 self.level += step;
//                 if self.level >= 1.0 {
//                     self.level = 1.0;
//                     self.stage = Stage::Decay;
//                 }
//                 self.level
//             }
//             Stage::Decay => {
//                 let target = params.sustain_level.clamp(0.0, 1.0);
//                 let step = ((1.0 - target) * inv_sr) / params.decay_sec.max(0.001);
//                 self.level -= step;
//                 if self.level <= target {
//                     self.level = target;
//                     self.stage = if target <= 0.0001 {
//                         Stage::Idle
//                     } else {
//                         Stage::Sustain
//                     };
//                 }
//                 self.level
//             }
//             Stage::Sustain => self.level,
//             Stage::Release => {
//                 // Linear fade to 0 over release_sec (prevents tail from dragging out 5x longer)
//                 let step = inv_sr / params.release_sec.max(0.001);
//                 self.level -= step;
//                 if self.level <= 0.0001 {
//                     self.level = 0.0;
//                     self.stage = Stage::Idle;
//                 }
//                 self.level
//             }
//         }
//     }
// }

 
// impl AudioEffect for AdsrState {
//     type Params = AdsrParams;

//     fn process(&mut self, params: &AdsrParams, format: AudioFormat, buffer: &mut [f32]) {
//         let inv_sr = format.inv_sample_rate();
//         for s in buffer.iter_mut() {
//             *s *= self.next_sample(params, inv_sr);
//         }
//     }
// }