use core::f32::consts::PI;
use crate::{AudioEffect};
 

#[derive(Clone, Copy)]
pub enum FilterMode {
    LowPass,
    HighPass,
    BandPass,
}

pub struct SvfFilter {
    pub mode: FilterMode,
    g: f32,
    k: f32,
    ic1eq: f32,
    ic2eq: f32,
}

impl SvfFilter {
    pub fn new(mode: FilterMode, cutoff_hz: f32, q: f32, sample_rate: f32) -> Self {
        let mut f = Self { mode, g: 0.0, k: 0.0, ic1eq: 0.0, ic2eq: 0.0 };
        f.set_params(cutoff_hz, q, sample_rate);
        f
    }

    pub fn set_params(&mut self, cutoff_hz: f32, q: f32, sample_rate: f32) {
        let fc = cutoff_hz.clamp(20.0, sample_rate * 0.45);
        self.g = libm::tanf(PI * fc / sample_rate);
        self.k = 1.0 / q.max(0.1);
    }

    #[inline]
    pub fn tick(&mut self, v0: f32) -> f32 {
        let a1 = 1.0 / (1.0 + self.g * (self.g + self.k));
        let a2 = self.g * a1;
        let a3 = self.g * a2;
        let v3 = v0 - self.ic2eq;
        let v1 = a1 * self.ic1eq + a2 * v3;
        let v2 = self.ic2eq + a2 * self.ic1eq + a3 * v3;
        self.ic1eq = 2.0 * v1 - self.ic1eq;
        self.ic2eq = 2.0 * v2 - self.ic2eq;

        match self.mode {
            FilterMode::LowPass => v2,
            FilterMode::BandPass => v1,
            FilterMode::HighPass => v0 - self.k * v1 - v2,
        }
    }
}

impl AudioEffect for SvfFilter {
    fn process(&mut self, buffer: &mut [f32]) {
        for s in buffer.iter_mut() {
            *s = self.tick(*s);
        }
    }
}

/// 3-band parallel formant filter (vowel shaping)
pub struct FormantFilter {
    bands: [SvfFilter; 3],
    gains: [f32; 3],
}

impl FormantFilter {
    /// Example "Ah" vowel at 48kHz: FormantFilter::new([730.0, 1090.0, 2440.0], [1.0, 0.5, 0.25], DEFAULT_SAMPLE_RATE)
    pub fn new(freqs: [f32; 3], gains: [f32; 3], sample_rate: f32) -> Self {
        Self {
            bands: [
                SvfFilter::new(FilterMode::BandPass, freqs[0], 8.0, sample_rate),
                SvfFilter::new(FilterMode::BandPass, freqs[1], 10.0, sample_rate),
                SvfFilter::new(FilterMode::BandPass, freqs[2], 12.0, sample_rate),
            ],
            gains,
        }
    }
}

impl AudioEffect for FormantFilter {
    fn process(&mut self, buffer: &mut [f32]) {
        for s in buffer.iter_mut() {
            let input = *s;
            *s = self.bands[0].tick(input) * self.gains[0]
               + self.bands[1].tick(input) * self.gains[1]
               + self.bands[2].tick(input) * self.gains[2];
        }
    }
}

impl FormantFilter {
    /// Morphs continuously across vowels: 0.0 = "Ah", 0.5 = "Ee", 1.0 = "Oo"
    pub fn set_vowel_morph(&mut self, morph: f32, sample_rate: f32) {
        let m = morph.clamp(0.0, 1.0);
        let (f0, f1, f2) = if m < 0.5 {
            let t = m * 2.0; // Ah -> Ee
            (
                730.0 + (270.0 - 730.0) * t,
                1090.0 + (2290.0 - 1090.0) * t,
                2440.0 + (3010.0 - 2440.0) * t,
            )
        } else {
            let t = (m - 0.5) * 2.0; // Ee -> Oo
            (
                270.0 + (300.0 - 270.0) * t,
                2290.0 + (870.0 - 2290.0) * t,
                3010.0 + (2240.0 - 3010.0) * t,
            )
        };
        self.bands[0].set_params(f0, 8.0, sample_rate);
        self.bands[1].set_params(f1, 10.0, sample_rate);
        self.bands[2].set_params(f2, 12.0, sample_rate);
    }
}