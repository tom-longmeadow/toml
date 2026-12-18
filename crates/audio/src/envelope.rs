use crate::format::AudioFormat;
use crate::effect::AudioEffect;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Stage {
    #[default]
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

/// Stateless patch configuration (shared across all voices)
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

/// Per-voice / per-partial runtime state (8 bytes)
#[derive(Clone, Copy, Default)]
pub struct AdsrState {
    stage: Stage,
    level: f32,
}

impl AdsrState {

    pub const fn new() -> Self {
        Self {
            stage: Stage::Idle,
            level: 0.0,
        }
    }

    #[inline]
    pub fn trigger(&mut self) {
        self.stage = Stage::Attack;
    }

    #[inline]
    pub fn release(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
        }
    }

    #[inline]
    pub fn force_idle(&mut self) {
        self.level = 0.0;
        self.stage = Stage::Idle;
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.stage != Stage::Idle
    }

    #[inline]
    pub fn next_sample(&mut self, params: &AdsrParams, inv_sr: f32) -> f32 {
        match self.stage {
            Stage::Idle => 0.0,
            Stage::Attack => {
                let step = inv_sr / params.attack_sec.max(0.001);
                self.level += step;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = Stage::Decay;
                }
                self.level
            }
            Stage::Decay => {
                let target = params.sustain_level.clamp(0.0, 1.0);
                let step = ((1.0 - target) * inv_sr) / params.decay_sec.max(0.001);
                self.level -= step;
                if self.level <= target {
                    self.level = target;
                    self.stage = if target <= 0.0001 {
                        Stage::Idle
                    } else {
                        Stage::Sustain
                    };
                }
                self.level
            }
            Stage::Sustain => self.level,
            Stage::Release => {
                // Linear fade to 0 over release_sec (prevents tail from dragging out 5x longer)
                let step = inv_sr / params.release_sec.max(0.001);
                self.level -= step;
                if self.level <= 0.0001 {
                    self.level = 0.0;
                    self.stage = Stage::Idle;
                }
                self.level
            }
        }
    }
}

 
impl AudioEffect for AdsrState {
    type Params = AdsrParams;

    fn process(&mut self, params: &AdsrParams, format: AudioFormat, buffer: &mut [f32]) {
        let inv_sr = format.inv_sample_rate();
        for s in buffer.iter_mut() {
            *s *= self.next_sample(params, inv_sr);
        }
    }
}