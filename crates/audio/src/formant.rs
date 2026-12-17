use crate::effect::AudioEffect;
use crate::format::AudioFormat;
use crate::filter::{FilterMode, SvfParams, SvfCoeffs, SvfState};

/// Stateless 3-band formant configuration (stored in Patch)
#[derive(Clone, Copy, PartialEq)]
pub struct FormantParams {
    pub freqs: [f32; 3],
    pub gains: [f32; 3],
}

impl From<FormantPoint> for FormantParams {
    #[inline]
    fn from(point: FormantPoint) -> Self {
        point.to_formant_params()
    }
}

impl From<Vowel> for FormantParams {
    #[inline]
    fn from(vowel: Vowel) -> Self {
        FormantPoint::from_vowel(vowel).to_formant_params()
    }
}


/// Per-voice 3-band formant state (only 24 bytes)
#[derive(Clone, Copy, Default)]
pub struct FormantState {
    bands: [SvfState; 3],
}

impl FormantState {
    #[inline]
    pub fn reset(&mut self) {
        for b in self.bands.iter_mut() {
            b.reset();
        }
    }
}

impl AudioEffect for FormantState {
    type Params = FormantParams;

    fn process(&mut self, params: &FormantParams, format: AudioFormat, buffer: &mut [f32]) {
        let sr = format.sample_rate_hz as f32;
        let c0 = SvfCoeffs::from_params(
            &SvfParams { mode: FilterMode::BandPass, cutoff_hz: params.freqs[0], q: 8.0 },
            sr,
        );
        let c1 = SvfCoeffs::from_params(
            &SvfParams { mode: FilterMode::BandPass, cutoff_hz: params.freqs[1], q: 10.0 },
            sr,
        );
        let c2 = SvfCoeffs::from_params(
            &SvfParams { mode: FilterMode::BandPass, cutoff_hz: params.freqs[2], q: 12.0 },
            sr,
        );

        for s in buffer.iter_mut() {
            let input = *s;
            *s = self.bands[0].tick_with_coeffs(input, &c0) * params.gains[0]
               + self.bands[1].tick_with_coeffs(input, &c1) * params.gains[1]
               + self.bands[2].tick_with_coeffs(input, &c2) * params.gains[2];
        }
    }
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vowel {
    Ow = 0, // bought
    Oo,     // boot
    U,      // foot
    A,      // hot
    Uh,     // but
    Er,     // bird
    Ae,     // bat
    E,      // bet
    I,      // bit
    Iy,     // beet
}

/// A 3D coordinate inside the articulatory vowel space (`[0.0, 1.0]` per axis)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormantPoint {
    pub openness: f32,  // 0.0 = closed, 1.0 = open (drives F1)
    pub backness: f32,  // 0.0 = front,  1.0 = back (drives F2)
    pub rounding: f32,  // 0.0 = spread, 1.0 = rounded/rhotic (drives F3)
}

impl FormantPoint {
    pub const VOWEL_PRESETS: [Self; 10] = [
        Self { openness: 0.63, backness: 1.00, rounding: 0.15 }, // Ow
        Self { openness: 0.00, backness: 1.00, rounding: 0.25 }, // Oo
        Self { openness: 0.33, backness: 0.93, rounding: 0.20 }, // U
        Self { openness: 1.00, backness: 1.00, rounding: 0.00 }, // A
        Self { openness: 0.55, backness: 0.80, rounding: 0.00 }, // Uh
        Self { openness: 0.50, backness: 0.64, rounding: 1.00 }, // Er
        Self { openness: 1.00, backness: 0.00, rounding: 0.00 }, // Ae
        Self { openness: 0.67, backness: 0.08, rounding: 0.00 }, // E
        Self { openness: 0.31, backness: 0.10, rounding: 0.00 }, // I
        Self { openness: 0.00, backness: 0.00, rounding: 0.00 }, // Iy
    ];

    #[inline]
    pub const fn from_vowel(vowel: Vowel) -> Self {
        Self::VOWEL_PRESETS[vowel as usize]
    }

    /// Linearly interpolates between two points in the 3D vowel box
    #[inline]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            openness: self.openness + (other.openness - self.openness) * t,
            backness: self.backness + (other.backness - self.backness) * t,
            rounding: self.rounding + (other.rounding - self.rounding) * t,
        }
    }

    /// Maps the 3D point to `[F1, F2, F3]` frequencies and band gains
    #[inline]
    pub fn to_formant_params(self) -> FormantParams {
        let open = self.openness.clamp(0.0, 1.0);
        let back = self.backness.clamp(0.0, 1.0);
        let round = self.rounding.clamp(0.0, 1.0);

        // F1 rises with jaw openness (~270 Hz closed -> ~820 Hz open)
        let f1 = 270.0 + 550.0 * open;

        // F2 drops as tongue moves back (~2300 Hz front -> ~850 Hz back),
        // with open vowels narrowing the front-to-back spread slightly
        let f2_front = 2300.0 - 550.0 * open;
        let f2_back = 850.0 + 250.0 * open;
        let f2 = f2_front + (f2_back - f2_front) * back - (150.0 * round);

        // F3 drops sharply with lip rounding / rhoticity (~2950 Hz -> ~1680 Hz)
        let f3 = 2950.0 - 350.0 * back - 1050.0 * round;

        FormantParams {
            freqs: [f1, f2, f3],
            gains: [1.0, 0.5, 0.25],
        }
    }
}
