use core::f32::consts::PI;
use crate::effect::AudioEffect;
use crate::format::AudioFormat;

 

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FilterMode {
    LowPass,
    HighPass,
    BandPass,
}

/// Stateless SVF configuration (stored in Patch)
#[derive(Clone, Copy, PartialEq)]
pub struct SvfParams {
    pub mode: FilterMode,
    pub cutoff_hz: f32,
    pub q: f32,
}

/// Precomputed block coefficients (stack-only, zero RAM storage)
#[derive(Clone, Copy)]
pub(crate) struct SvfCoeffs {
    mode: FilterMode,
    g: f32,
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl SvfCoeffs {
    #[inline]
    pub(crate) fn from_params(params: &SvfParams, sample_rate: f32) -> Self {
        let fc = params.cutoff_hz.clamp(20.0, sample_rate * 0.45);
        let g = libm::tanf(PI * fc / sample_rate);
        let k = 1.0 / params.q.max(0.1);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        Self { mode: params.mode, g, k, a1, a2, a3 }
    }
}

/// Per-voice SVF integrator state (only 8 bytes)
#[derive(Clone, Copy, Default)]
pub struct SvfState {
    ic1eq: f32,
    ic2eq: f32,
}

impl SvfState {
    #[inline]
    pub fn reset(&mut self) {
        self.ic1eq = 0.0;
        self.ic2eq = 0.0;
    }

    #[inline]
    pub(crate) fn tick_with_coeffs(&mut self, v0: f32, c: &SvfCoeffs) -> f32 {
        let v3 = v0 - self.ic2eq;
        let v1 = c.a1 * self.ic1eq + c.a2 * v3;
        let v2 = self.ic2eq + c.a2 * self.ic1eq + c.a3 * v3;
        self.ic1eq = 2.0 * v1 - self.ic1eq;
        self.ic2eq = 2.0 * v2 - self.ic2eq;

        // Flush tiny subnormals to 0 to prevent FPU slowdowns on silence
        if self.ic1eq.abs() < 1e-15 { self.ic1eq = 0.0; }
        if self.ic2eq.abs() < 1e-15 { self.ic2eq = 0.0; }

        match c.mode {
            FilterMode::LowPass => v2,
            FilterMode::BandPass => v1,
            FilterMode::HighPass => v0 - c.k * v1 - v2,
        }
    }
}

impl AudioEffect for SvfState {
    type Params = SvfParams;

    fn process(&mut self, params: &SvfParams, format: AudioFormat, buffer: &mut [f32]) {
        let coeffs = SvfCoeffs::from_params(params, format.sample_rate_hz as f32);
        for s in buffer.iter_mut() {
            *s = self.tick_with_coeffs(*s, &coeffs);
        }
    }
}
