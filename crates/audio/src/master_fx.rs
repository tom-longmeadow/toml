use crate::effect::{AudioEffect, MasterEffect};
use crate::format::AudioFormat;

// ---------------------------------------------------------------------------
// 1. Distortion
// ---------------------------------------------------------------------------

/// Soft-clipping overdrive / distortion parameters
#[derive(Clone, Copy, PartialEq)]
pub struct DistortionParams {
    pub drive: f32, // Pre-gain drive (e.g., 1.0 = clean, 5.0 = warm overdrive)
    pub mix: f32,   // Dry/wet blend [0.0, 1.0]
}

#[derive(Clone, Copy, Default)]
pub struct DistortionState;

impl AudioEffect for DistortionState {
    type Params = DistortionParams;

    fn process(&mut self, params: &DistortionParams, _format: AudioFormat, buffer: &mut [f32]) {
        let drive = params.drive.max(0.1);
        let wet = params.mix.clamp(0.0, 1.0);
        let dry = 1.0 - wet;

        for s in buffer.iter_mut() {
            let input = *s;
            let x = input * drive;
            // Fast rational soft-clipper (avoids expensive libm::tanhf in hot loop)
            let clipped = x / (1.0 + x.abs());
            *s = input * dry + clipped * wet;
        }
    }
}

/// Standalone `MasterEffect` registered into `Synth<'a>`
pub struct Distortion {
    pub params: DistortionParams,
    state: DistortionState,
}

impl Distortion {
    pub const fn new(params: DistortionParams) -> Self {
        Self {
            params,
            state: DistortionState,
        }
    }
}

impl MasterEffect for Distortion {
    fn process(&mut self, format: AudioFormat, buffer: &mut [f32]) {
        self.state.process(&self.params, format, buffer);
    }
}

// ---------------------------------------------------------------------------
// 2. Echo (Delay)
// ---------------------------------------------------------------------------

/// Echo / delay parameters
#[derive(Clone, Copy, PartialEq)]
pub struct EchoParams {
    pub delay_sec: f32, // Delay time in seconds (clamped to MAX_SAMPLES)
    pub feedback: f32,  // Repeat feedback [0.0, 0.95]
    pub mix: f32,       // Wet echo level [0.0, 1.0]
}

/// Echo state with fixed-size circular buffer (`MAX_SAMPLES`, e.g. 24_000 = 0.5s @ 48kHz)
pub struct EchoState<const MAX_SAMPLES: usize> {
    buffer: [f32; MAX_SAMPLES],
    write_idx: usize,
}

impl<const MAX_SAMPLES: usize> EchoState<MAX_SAMPLES> {
    pub const fn new() -> Self {
        Self {
            buffer: [0.0; MAX_SAMPLES],
            write_idx: 0,
        }
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0.0);
        self.write_idx = 0;
    }
}

impl<const MAX_SAMPLES: usize> AudioEffect for EchoState<MAX_SAMPLES> {
    type Params = EchoParams;

    fn process(&mut self, params: &EchoParams, format: AudioFormat, buffer: &mut [f32]) {
        if MAX_SAMPLES == 0 {
            return;
        }
        let sr = format.sample_rate_hz as f32;
        let delay_samples = ((params.delay_sec * sr) as usize).clamp(1, MAX_SAMPLES - 1);
        let feedback = params.feedback.clamp(0.0, 0.95);
        let mix = params.mix.clamp(0.0, 1.0);

        for s in buffer.iter_mut() {
            let read_idx = (self.write_idx + MAX_SAMPLES - delay_samples) % MAX_SAMPLES;
            let delayed = self.buffer[read_idx];
            let input = *s;

            let next_buf = input + delayed * feedback;
            // Flush subnormals to zero
            self.buffer[self.write_idx] = if next_buf.abs() < 1e-15 { 0.0 } else { next_buf };
            self.write_idx = (self.write_idx + 1) % MAX_SAMPLES;

            *s = input + delayed * mix;
        }
    }
}

/// Standalone `MasterEffect` registered into `Synth<'a>`
pub struct Echo<const MAX_SAMPLES: usize> {
    pub params: EchoParams,
    state: EchoState<MAX_SAMPLES>,
}

impl<const MAX_SAMPLES: usize> Echo<MAX_SAMPLES> {
    pub const fn new(params: EchoParams) -> Self {
        Self {
            params,
            state: EchoState::new(),
        }
    }

    pub fn clear(&mut self) {
        self.state.clear();
    }
}

impl<const MAX_SAMPLES: usize> MasterEffect for Echo<MAX_SAMPLES> {
    fn process(&mut self, format: AudioFormat, buffer: &mut [f32]) {
        self.state.process(&self.params, format, buffer);
    }
}
