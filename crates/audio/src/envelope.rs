use crate::AudioEffect;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

pub struct AdsrEnvelope {
    stage: Stage,
    level: f32,
    sample_rate: f32,
    pub attack_sec: f32,
    pub decay_sec: f32,
    pub sustain_level: f32,
    pub release_sec: f32,
}

impl AdsrEnvelope {
    pub fn new(
        attack_sec: f32,
        decay_sec: f32,
        sustain_level: f32,
        release_sec: f32,
        sample_rate: f32,
    ) -> Self {
        Self {
            stage: Stage::Idle,
            level: 0.0,
            sample_rate,
            attack_sec,
            decay_sec,
            sustain_level: sustain_level.clamp(0.0, 1.0),
            release_sec,
        }
    }

    pub fn trigger(&mut self) {
        self.stage = Stage::Attack;
    }

    pub fn release(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
        }
    }

    #[inline]
    pub fn next_sample(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => 0.0,
            Stage::Attack => {
                let step = 1.0 / (self.attack_sec.max(0.001) * self.sample_rate);
                self.level += step;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = Stage::Decay;
                }
                self.level
            }
            Stage::Decay => {
                let target = self.sustain_level.clamp(0.0, 1.0);
                let step = (1.0 - target) / (self.decay_sec.max(0.001) * self.sample_rate);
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
                let step = self.level / (self.release_sec.max(0.001) * self.sample_rate);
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

impl AudioEffect for AdsrEnvelope {
    fn process(&mut self, buffer: &mut [f32]) {
        for s in buffer.iter_mut() {
            *s *= self.next_sample();
        }
    }
}
