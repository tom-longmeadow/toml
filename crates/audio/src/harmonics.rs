use core::fmt;

/// Musical interval category used to filter [`HarmonicInterval`] choices in the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IntervalFamily {
    Unison,
    Second,
    Third,
    Fourth,
    Tritone,
    Fifth,
    Sixth,
    Seventh,
}

impl IntervalFamily {
    pub const ALL: &'static [Self] = &[
        Self::Unison,
        Self::Second,
        Self::Third,
        Self::Fourth,
        Self::Tritone,
        Self::Fifth,
        Self::Sixth,
        Self::Seventh,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Unison => "Unison",
            Self::Second => "2nd",
            Self::Third => "3rd",
            Self::Fourth => "4th",
            Self::Tritone => "Tritone",
            Self::Fifth => "5th",
            Self::Sixth => "6th",
            Self::Seventh => "7th",
        }
    }

    pub const fn intervals(self) -> &'static [HarmonicInterval] {
        match self {
            Self::Unison => &[HarmonicInterval::Unison],
            Self::Second => &[
                HarmonicInterval::DiatonicSemitone,
                HarmonicInterval::SeventeenthHarmonic,
                HarmonicInterval::MinorTone,
                HarmonicInterval::MajorTone,
                HarmonicInterval::SeptimalWholeTone,
            ],
            Self::Third => &[
                HarmonicInterval::SeptimalMinorThird,
                HarmonicInterval::NineteenthHarmonic,
                HarmonicInterval::MinorThird,
                HarmonicInterval::MajorThird,
            ],
            Self::Fourth => &[
                HarmonicInterval::TwentyFirstHarmonic,
                HarmonicInterval::Fourth,
                HarmonicInterval::Eleventh,
            ],
            Self::Tritone => &[
                HarmonicInterval::SeptimalTritone,
                HarmonicInterval::LesserSeptimalTritone,
                HarmonicInterval::EleventhOverEighth,
            ],
            Self::Fifth => &[
                HarmonicInterval::Fifth,
                HarmonicInterval::TwentyFifthHarmonic,
            ],
            Self::Sixth => &[
                HarmonicInterval::MinorSixth,
                HarmonicInterval::TridecimalNeutralSixth,
                HarmonicInterval::MajorSixth,
                HarmonicInterval::TwentySeventhHarmonic,
            ],
            Self::Seventh => &[
                HarmonicInterval::HarmonicSeventh,
                HarmonicInterval::PythagoreanMinorSeventh,
                HarmonicInterval::GreaterMinorSeventh,
                HarmonicInterval::TwentyNinthHarmonic,
                HarmonicInterval::MajorSeventh,
                HarmonicInterval::ThirtyFirstHarmonic,
            ],
        }
    }
}

/// First-octave normalized Just Intonation harmonic intervals (`[1, 2)`),
/// ordered chromatically from `1/1` to `31/16`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HarmonicInterval {
    Unison,                  // 1/1
    DiatonicSemitone,        // 16/15 (5-limit m2)
    SeventeenthHarmonic,     // 17/16 (17-limit m2)
    MinorTone,               // 10/9  (5-limit lesser M2)
    MajorTone,               // 9/8   (Pythagorean / 9th M2)
    SeptimalWholeTone,       // 8/7   (7-limit M2)
    SeptimalMinorThird,      // 7/6   (7-limit subminor 3rd)
    NineteenthHarmonic,      // 19/16 (19-limit m3)
    MinorThird,              // 6/5   (5-limit m3)
    MajorThird,              // 5/4   (5-limit M3)
    TwentyFirstHarmonic,     // 21/16 (Septimal 4th)
    Fourth,                  // 4/3   (5-limit 4th)
    Eleventh,                // 11/8  (Neutral 4th)
    SeptimalTritone,         // 7/5   (Huygens' tritone)
    LesserSeptimalTritone,   // 10/7  (Greater septimal tritone)
    EleventhOverEighth,      // 23/16 (23-limit aug 4th)
    Fifth,                   // 3/2   (3-limit 5th)
    TwentyFifthHarmonic,     // 25/16 (Classic aug 5th)
    MinorSixth,              // 8/5   (5-limit m6)
    TridecimalNeutralSixth,  // 13/8  (Neutral 6th)
    MajorSixth,              // 5/3   (5-limit M6)
    TwentySeventhHarmonic,   // 27/16 (Pythagorean M6)
    HarmonicSeventh,         // 7/4   (Septimal 7th)
    PythagoreanMinorSeventh, // 16/9  (Small m7)
    GreaterMinorSeventh,     // 9/5   (5-limit large m7)
    TwentyNinthHarmonic,     // 29/16 (29-limit high 7th)
    MajorSeventh,            // 15/8  (5-limit M7)
    ThirtyFirstHarmonic,     // 31/16 (31-limit supermajor 7th)
}

impl HarmonicInterval {
    /// All 28 normalized intervals in ascending pitch order.
    pub const ALL: &'static [Self] = &[
        Self::Unison,
        Self::DiatonicSemitone,
        Self::SeventeenthHarmonic,
        Self::MinorTone,
        Self::MajorTone,
        Self::SeptimalWholeTone,
        Self::SeptimalMinorThird,
        Self::NineteenthHarmonic,
        Self::MinorThird,
        Self::MajorThird,
        Self::TwentyFirstHarmonic,
        Self::Fourth,
        Self::Eleventh,
        Self::SeptimalTritone,
        Self::LesserSeptimalTritone,
        Self::EleventhOverEighth,
        Self::Fifth,
        Self::TwentyFifthHarmonic,
        Self::MinorSixth,
        Self::TridecimalNeutralSixth,
        Self::MajorSixth,
        Self::TwentySeventhHarmonic,
        Self::HarmonicSeventh,
        Self::PythagoreanMinorSeventh,
        Self::GreaterMinorSeventh,
        Self::TwentyNinthHarmonic,
        Self::MajorSeventh,
        Self::ThirtyFirstHarmonic,
    ];

    /// Musical interval family for two-stage UI filtering.
    pub const fn family(self) -> IntervalFamily {
        match self {
            Self::Unison => IntervalFamily::Unison,
            Self::DiatonicSemitone
            | Self::SeventeenthHarmonic
            | Self::MinorTone
            | Self::MajorTone
            | Self::SeptimalWholeTone => IntervalFamily::Second,
            Self::SeptimalMinorThird
            | Self::NineteenthHarmonic
            | Self::MinorThird
            | Self::MajorThird => IntervalFamily::Third,
            Self::TwentyFirstHarmonic | Self::Fourth | Self::Eleventh => IntervalFamily::Fourth,
            Self::SeptimalTritone
            | Self::LesserSeptimalTritone
            | Self::EleventhOverEighth => IntervalFamily::Tritone,
            Self::Fifth | Self::TwentyFifthHarmonic => IntervalFamily::Fifth,
            Self::MinorSixth
            | Self::TridecimalNeutralSixth
            | Self::MajorSixth
            | Self::TwentySeventhHarmonic => IntervalFamily::Sixth,
            Self::HarmonicSeventh
            | Self::PythagoreanMinorSeventh
            | Self::GreaterMinorSeventh
            | Self::TwentyNinthHarmonic
            | Self::MajorSeventh
            | Self::ThirtyFirstHarmonic => IntervalFamily::Seventh,
        }
    }

    /// First-octave normalized numerator and denominator `(num, den)` in `[1, 2)`.
    pub const fn base_fraction(self) -> (u32, u32) {
        match self {
            Self::Unison => (1, 1),
            Self::DiatonicSemitone => (16, 15),
            Self::SeventeenthHarmonic => (17, 16),
            Self::MinorTone => (10, 9),
            Self::MajorTone => (9, 8),
            Self::SeptimalWholeTone => (8, 7),
            Self::SeptimalMinorThird => (7, 6),
            Self::NineteenthHarmonic => (19, 16),
            Self::MinorThird => (6, 5),
            Self::MajorThird => (5, 4),
            Self::TwentyFirstHarmonic => (21, 16),
            Self::Fourth => (4, 3),
            Self::Eleventh => (11, 8),
            Self::SeptimalTritone => (7, 5),
            Self::LesserSeptimalTritone => (10, 7),
            Self::EleventhOverEighth => (23, 16),
            Self::Fifth => (3, 2),
            Self::TwentyFifthHarmonic => (25, 16),
            Self::MinorSixth => (8, 5),
            Self::TridecimalNeutralSixth => (13, 8),
            Self::MajorSixth => (5, 3),
            Self::TwentySeventhHarmonic => (27, 16),
            Self::HarmonicSeventh => (7, 4),
            Self::PythagoreanMinorSeventh => (16, 9),
            Self::GreaterMinorSeventh => (9, 5),
            Self::TwentyNinthHarmonic => (29, 16),
            Self::MajorSeventh => (15, 8),
            Self::ThirtyFirstHarmonic => (31, 16),
        }
    }

    /// First-octave floating-point multiplier in `[1.0, 2.0)`.
    pub const fn base_ratio(self) -> f32 {
        let (n, d) = self.base_fraction();
        (n as f32) / (d as f32)
    }

    /// Reduced fraction `(num, den)` scaled by `2^octave`.
     pub const fn ratio_fraction(self, octave: u8) -> (u32, u32) {
        let (mut num, mut den) = self.base_fraction();
        let shift = (if octave > 16 { 16 } else { octave }) as u32;
        let tz = den.trailing_zeros();
        let cancel = if shift < tz { shift } else { tz };
        den >>= cancel;
        num <<= shift - cancel;
        (num, den)
    }

    /// Floating-point frequency multiplier scaled by `2^octave`.
    pub const fn ratio(self, octave: u8) -> f32 {
        let (n, d) = self.ratio_fraction(octave);
        (n as f32) / (d as f32)
    }

    /// Exact integer harmonic number (`H1`, `H3`, `H7`, etc.) when `(self, octave)`
    /// lands on an integer multiple of the fundamental, or `None` otherwise.
    pub const fn harmonic_number(self, octave: u8) -> Option<u32> {
        let (num, den) = self.ratio_fraction(octave);
        if den == 1 { Some(num) } else { None }
    }

    /// Musical interval name distinguishing tuning flavors.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Unison => "Unison",
            Self::DiatonicSemitone => "Min 2nd (5-limit)",
            Self::SeventeenthHarmonic => "17-Limit Min 2nd",
            Self::MinorTone => "Maj 2nd / Min Tone (5-limit)",
            Self::MajorTone => "Maj 2nd / Maj Tone",
            Self::SeptimalWholeTone => "Septimal Maj 2nd",
            Self::SeptimalMinorThird => "Septimal Min 3rd",
            Self::NineteenthHarmonic => "19-Limit Min 3rd",
            Self::MinorThird => "Min 3rd (5-limit)",
            Self::MajorThird => "Maj 3rd",
            Self::TwentyFirstHarmonic => "Septimal 4th",
            Self::Fourth => "4th (5-limit)",
            Self::Eleventh => "Neutral 4th",
            Self::SeptimalTritone => "Septimal Tritone",
            Self::LesserSeptimalTritone => "Greater Septimal Tritone",
            Self::EleventhOverEighth => "23-Limit Aug 4th",
            Self::Fifth => "5th",
            Self::TwentyFifthHarmonic => "Classic Aug 5th",
            Self::MinorSixth => "Min 6th (5-limit)",
            Self::TridecimalNeutralSixth => "Neutral 6th",
            Self::MajorSixth => "Maj 6th (5-limit)",
            Self::TwentySeventhHarmonic => "Pythagorean Maj 6th",
            Self::HarmonicSeventh => "Harmonic / Septimal 7th",
            Self::PythagoreanMinorSeventh => "Small Min 7th (Pyth)",
            Self::GreaterMinorSeventh => "Greater Min 7th (5-limit)",
            Self::TwentyNinthHarmonic => "29-Limit High 7th",
            Self::MajorSeventh => "Maj 7th (5-limit)",
            Self::ThirtyFirstHarmonic => "31-Limit Supermaj 7th",
        }
    }

    /// Decomposes any positive ratio into `(normalized_ratio_in_1_to_2, octave)`.
    fn normalize_ratio(ratio: f32) -> (f32, u8) {
        if !ratio.is_finite() || ratio <= 1.0 {
            return (1.0, 0);
        }
        let mut r = ratio;
        let mut oct: u8 = 0;
        while r >= 2.0 && oct < 16 {
            r *= 0.5;
            oct += 1;
        }
        (r, oct)
    }

    /// Finds a matching `(interval, octave)` within `tolerance`.
    pub fn from_ratio(ratio: f32, tolerance: f32) -> Option<(Self, u8)> {
        let (norm, oct) = Self::normalize_ratio(ratio);
        Self::ALL
            .iter()
            .copied()
            .find(|&iv| (iv.base_ratio() - norm).abs() <= tolerance)
            .map(|iv| (iv, oct))
    }

    /// Finds the closest `(interval, octave)` for any positive ratio.
    pub fn nearest(ratio: f32) -> (Self, u8) {
        let (norm, oct) = Self::normalize_ratio(ratio);
        let best = Self::ALL
            .iter()
            .copied()
            .min_by(|a, b| {
                (a.base_ratio() - norm)
                    .abs()
                    .total_cmp(&(b.base_ratio() - norm).abs())
            })
            .unwrap_or(Self::Unison);
        (best, oct)
    }
}

impl fmt::Display for HarmonicInterval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (num, den) = self.base_fraction();
        write!(f, "{num}/{den} {}", self.name())
    }
}
