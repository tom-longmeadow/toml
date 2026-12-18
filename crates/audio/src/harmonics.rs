


use core::fmt;

/// Just Intonation harmonic intervals from harmonics 1 through 32,
/// grouped by musical interval family and ascending octave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HarmonicInterval {
    // --- Unisons & Octaves (2^n) ---
    Unison,          // 1/1  (H1)
    Octave,          // 2/1  (H2)
    TwoOctaves,      // 4/1  (H4)
    ThreeOctaves,    // 8/1  (H8)
    FourOctaves,     // 16/1 (H16)
    FiveOctaves,     // 32/1 (H32)

    // --- Fifths (3 * 2^n) ---
    Fifth,               // 3/2  (H3 octave-reduced)
    Twelfth,             // 3/1  (H3)
    TwoOctPlusFifth,     // 6/1  (H6)
    ThreeOctPlusFifth,   // 12/1 (H12)
    FourOctPlusFifth,    // 24/1 (H24)

    // --- Fourths ---
    Fourth,              // 4/3  (H1 -> H4/3, inverse of H3)
    Eleventh,            // 11/8 (H11 octave-reduced, alphorn / neutral 4th)
    ThreeOctPlusEleventh,// 11/1 (H11)
    FourOctPlusEleventh, // 22/1 (H22)

    // --- Major Thirds (5 * 2^n) ---
    MajorThird,          // 5/4  (H5 octave-reduced)
    MajorTenth,          // 5/2  (H5/2)
    TwoOctPlusMajThird,  // 5/1  (H5)
    ThreeOctPlusMajThird,// 10/1 (H10)
    FourOctPlusMajThird, // 20/1 (H20)

    // --- Minor Thirds ---
    SeptimalMinorThird,  // 7/6  (H7 vs H6, subminor 3rd)
    MinorThird,          // 6/5  (5-limit)
    NineteenthHarmonic,  // 19/16 (H19 octave-reduced, 19-limit minor 3rd)
    FourOctPlusNineteenth,// 19/1 (H19)

    // --- Major Seconds ---
    MajorTone,           // 9/8  (H9 octave-reduced, Pythagorean / 9th harmonic)
    MinorTone,           // 10/9 (H10 vs H9, 5-limit lesser whole tone)
    SeptimalWholeTone,   // 8/7  (H8 vs H7)
    ThreeOctPlusNinth,   // 9/1  (H9)
    FourOctPlusNinth,    // 18/1 (H18)

    // --- Minor Seconds & Microtones ---
    DiatonicSemitone,    // 16/15 (5-limit)
    SeventeenthHarmonic, // 17/16 (H17 octave-reduced, 17-limit minor 2nd)
    FourOctPlusSeventeenth,// 17/1 (H17)
    TwentyFifthHarmonic, // 25/16 (H25 octave-reduced, classic augmented 5th)
    FourOctPlusTwentyFifth,// 25/1 (H25)
    TwentySeventhHarmonic,// 27/16 (H27 octave-reduced, Pythagorean major 6th)
    FourOctPlusTwentySeventh,// 27/1 (H27)

    // --- Tritones ---
    SeptimalTritone,     // 7/5  (H7 vs H5, Huygens' tritone)
    LesserSeptimalTritone,// 10/7 (H10 vs H7)
    EleventhOverEighth,  // 23/16 (H23 octave-reduced, 23-limit augmented 4th)
    FourOctPlusTwentyThird,// 23/1 (H23)

    // --- Sixths (Distinct Tuning Flavors) ---
    MinorSixth,          // 8/5  (5-limit minor 6th)
    MajorSixth,          // 5/3  (5-limit major 6th)
    TridecimalNeutralSixth,// 13/8 (H13 octave-reduced, neutral / 13th harmonic 6th)
    ThreeOctPlusThirteenth,// 13/1 (H13)
    FourOctPlusThirteenth,// 26/1 (H26)

    // --- Sevenths (Distinct Tuning Flavors) ---
    HarmonicSeventh,     // 7/4  (H7 octave-reduced, septimal / barbershop 7th)
    TwoOctPlusHarmSeventh,// 7/2  (H7/2)
    TwoOctPlusSeventh,   // 7/1  (H7)
    ThreeOctPlusSeventh, // 14/1 (H14)
    FourOctPlusSeventh,  // 28/1 (H28)
    PythagoreanMinorSeventh,// 16/9 (H16 vs H9, small minor 7th)
    GreaterMinorSeventh, // 9/5  (5-limit large minor 7th)
    MajorSeventh,        // 15/8 (H15 octave-reduced, 5-limit classic major 7th)
    ThreeOctPlusFifteenth,// 15/1 (H15)
    FourOctPlusFifteenth,// 30/1 (H30)
    TwentyNinthHarmonic, // 29/16 (H29 octave-reduced, 29-limit high 7th)
    FourOctPlusTwentyNine,// 29/1 (H29)
    ThirtyFirstHarmonic, // 31/16 (H31 octave-reduced, 31-limit supermajor 7th)
    FourOctPlusThirtyOne,// 31/1 (H31)

    // --- Remaining Odd Harmonics (21st) ---
    TwentyFirstHarmonic, // 21/16 (H21 octave-reduced, septimal 4th)
    FourOctPlusTwentyOne,// 21/1 (H21)
}

impl HarmonicInterval {
    /// All intervals ordered by interval family (Octaves -> Fifths -> Fourths -> Thirds -> Seconds -> Tritones -> Sixths -> Sevenths).
    pub const ALL: &'static [Self] = &[
        // Octaves
        Self::Unison,
        Self::Octave,
        Self::TwoOctaves,
        Self::ThreeOctaves,
        Self::FourOctaves,
        Self::FiveOctaves,
        // Fifths
        Self::Fifth,
        Self::Twelfth,
        Self::TwoOctPlusFifth,
        Self::ThreeOctPlusFifth,
        Self::FourOctPlusFifth,
        // Fourths
        Self::Fourth,
        Self::Eleventh,
        Self::ThreeOctPlusEleventh,
        Self::FourOctPlusEleventh,
        Self::TwentyFirstHarmonic,
        Self::FourOctPlusTwentyOne,
        // Major Thirds
        Self::MajorThird,
        Self::MajorTenth,
        Self::TwoOctPlusMajThird,
        Self::ThreeOctPlusMajThird,
        Self::FourOctPlusMajThird,
        // Minor Thirds
        Self::SeptimalMinorThird,
        Self::MinorThird,
        Self::NineteenthHarmonic,
        Self::FourOctPlusNineteenth,
        // Major Seconds
        Self::MajorTone,
        Self::MinorTone,
        Self::SeptimalWholeTone,
        Self::ThreeOctPlusNinth,
        Self::FourOctPlusNinth,
        // Minor Seconds & Augmented Intervals
        Self::DiatonicSemitone,
        Self::SeventeenthHarmonic,
        Self::FourOctPlusSeventeenth,
        Self::TwentyFifthHarmonic,
        Self::FourOctPlusTwentyFifth,
        // Tritones
        Self::SeptimalTritone,
        Self::LesserSeptimalTritone,
        Self::EleventhOverEighth,
        Self::FourOctPlusTwentyThird,
        // Sixths
        Self::MinorSixth,
        Self::TridecimalNeutralSixth,
        Self::MajorSixth,
        Self::TwentySeventhHarmonic,
        Self::ThreeOctPlusThirteenth,
        Self::FourOctPlusThirteenth,
        Self::FourOctPlusTwentySeventh,
        // Sevenths
        Self::HarmonicSeventh,
        Self::PythagoreanMinorSeventh,
        Self::GreaterMinorSeventh,
        Self::MajorSeventh,
        Self::TwentyNinthHarmonic,
        Self::ThirtyFirstHarmonic,
        Self::TwoOctPlusHarmSeventh,
        Self::TwoOctPlusSeventh,
        Self::ThreeOctPlusSeventh,
        Self::ThreeOctPlusFifteenth,
        Self::FourOctPlusSeventh,
        Self::FourOctPlusTwentyNine,
        Self::FourOctPlusFifteenth,
        Self::FourOctPlusThirtyOne,
    ];

    /// Exact numerator and denominator `(num, den)` of the frequency ratio.
    pub const fn ratio_fraction(self) -> (u32, u32) {
        match self {
            // Octaves
            Self::Unison => (1, 1),
            Self::Octave => (2, 1),
            Self::TwoOctaves => (4, 1),
            Self::ThreeOctaves => (8, 1),
            Self::FourOctaves => (16, 1),
            Self::FiveOctaves => (32, 1),
            // Fifths
            Self::Fifth => (3, 2),
            Self::Twelfth => (3, 1),
            Self::TwoOctPlusFifth => (6, 1),
            Self::ThreeOctPlusFifth => (12, 1),
            Self::FourOctPlusFifth => (24, 1),
            // Fourths
            Self::Fourth => (4, 3),
            Self::Eleventh => (11, 8),
            Self::ThreeOctPlusEleventh => (11, 1),
            Self::FourOctPlusEleventh => (22, 1),
            Self::TwentyFirstHarmonic => (21, 16),
            Self::FourOctPlusTwentyOne => (21, 1),
            // Major Thirds
            Self::MajorThird => (5, 4),
            Self::MajorTenth => (5, 2),
            Self::TwoOctPlusMajThird => (5, 1),
            Self::ThreeOctPlusMajThird => (10, 1),
            Self::FourOctPlusMajThird => (20, 1),
            // Minor Thirds
            Self::SeptimalMinorThird => (7, 6),
            Self::MinorThird => (6, 5),
            Self::NineteenthHarmonic => (19, 16),
            Self::FourOctPlusNineteenth => (19, 1),
            // Major Seconds
            Self::MajorTone => (9, 8),
            Self::MinorTone => (10, 9),
            Self::SeptimalWholeTone => (8, 7),
            Self::ThreeOctPlusNinth => (9, 1),
            Self::FourOctPlusNinth => (18, 1),
            // Minor Seconds & Augmented Intervals
            Self::DiatonicSemitone => (16, 15),
            Self::SeventeenthHarmonic => (17, 16),
            Self::FourOctPlusSeventeenth => (17, 1),
            Self::TwentyFifthHarmonic => (25, 16),
            Self::FourOctPlusTwentyFifth => (25, 1),
            // Tritones
            Self::SeptimalTritone => (7, 5),
            Self::LesserSeptimalTritone => (10, 7),
            Self::EleventhOverEighth => (23, 16),
            Self::FourOctPlusTwentyThird => (23, 1),
            // Sixths
            Self::MinorSixth => (8, 5),
            Self::TridecimalNeutralSixth => (13, 8),
            Self::MajorSixth => (5, 3),
            Self::TwentySeventhHarmonic => (27, 16),
            Self::ThreeOctPlusThirteenth => (13, 1),
            Self::FourOctPlusThirteenth => (26, 1),
            Self::FourOctPlusTwentySeventh => (27, 1),
            // Sevenths
            Self::HarmonicSeventh => (7, 4),
            Self::PythagoreanMinorSeventh => (16, 9),
            Self::GreaterMinorSeventh => (9, 5),
            Self::MajorSeventh => (15, 8),
            Self::TwentyNinthHarmonic => (29, 16),
            Self::ThirtyFirstHarmonic => (31, 16),
            Self::TwoOctPlusHarmSeventh => (7, 2),
            Self::TwoOctPlusSeventh => (7, 1),
            Self::ThreeOctPlusSeventh => (14, 1),
            Self::ThreeOctPlusFifteenth => (15, 1),
            Self::FourOctPlusSeventh => (28, 1),
            Self::FourOctPlusTwentyNine => (29, 1),
            Self::FourOctPlusFifteenth => (30, 1),
            Self::FourOctPlusThirtyOne => (31, 1),
        }
    }

    /// Floating-point frequency multiplier (`num / den`).
    pub const fn ratio(self) -> f32 {
        let (n, d) = self.ratio_fraction();
        (n as f32) / (d as f32)
    }

    /// Musical interval name distinguishing tuning flavors (5-limit, 7-limit, 11-limit, 13-limit, etc.).
    pub const fn name(self) -> &'static str {
        match self {
            // Octaves
            Self::Unison => "Unison",
            Self::Octave => "Octave",
            Self::TwoOctaves => "2 Octaves",
            Self::ThreeOctaves => "3 Octaves",
            Self::FourOctaves => "4 Octaves",
            Self::FiveOctaves => "5 Octaves",

            // Fifths
            Self::Fifth => "5th",
            Self::Twelfth => "12th / Oct + 5th",
            Self::TwoOctPlusFifth => "2 Oct + 5th",
            Self::ThreeOctPlusFifth => "3 Oct + 5th",
            Self::FourOctPlusFifth => "4 Oct + 5th",

            // Fourths
            Self::Fourth => "4th (5-limit)",
            Self::Eleventh => "Neutral 4th",
            Self::ThreeOctPlusEleventh => "3 Oct + Neutral 4th",
            Self::FourOctPlusEleventh => "4 Oct + Neutral 4th",
            Self::TwentyFirstHarmonic => "Septimal 4th",
            Self::FourOctPlusTwentyOne => "4 Oct + Septimal 4th",

            // Major Thirds
            Self::MajorThird => "Maj 3rd",
            Self::MajorTenth => "Maj 10th",
            Self::TwoOctPlusMajThird => "2 Oct + Maj 3rd",
            Self::ThreeOctPlusMajThird => "3 Oct + Maj 3rd",
            Self::FourOctPlusMajThird => "4 Oct + Maj 3rd",

            // Minor Thirds
            Self::SeptimalMinorThird => "Septimal Min 3rd",
            Self::MinorThird => "Min 3rd (5-limit)",
            Self::NineteenthHarmonic => "19-Limit Min 3rd",
            Self::FourOctPlusNineteenth => "4 Oct + 19-Limit m3",

            // Major Seconds
            Self::MajorTone => "Maj 2nd / Maj Tone",
            Self::MinorTone => "Maj 2nd / Min Tone (5-limit)",
            Self::SeptimalWholeTone => "Septimal Maj 2nd",
            Self::ThreeOctPlusNinth => "3 Oct + Maj 2nd",
            Self::FourOctPlusNinth => "4 Oct + Maj 2nd",

            // Minor Seconds & Augmented
            Self::DiatonicSemitone => "Min 2nd (5-limit)",
            Self::SeventeenthHarmonic => "17-Limit Min 2nd",
            Self::FourOctPlusSeventeenth => "4 Oct + 17-Limit m2",
            Self::TwentyFifthHarmonic => "Classic Aug 5th",
            Self::FourOctPlusTwentyFifth => "4 Oct + Aug 5th",

            // Tritones
            Self::SeptimalTritone => "Septimal Tritone",
            Self::LesserSeptimalTritone => "Greater Septimal Tritone",
            Self::EleventhOverEighth => "23-Limit Aug 4th",
            Self::FourOctPlusTwentyThird => "4 Oct + Aug 4th",

            // Sixths (Distinct flavors)
            Self::MinorSixth => "Min 6th (5-limit)",
            Self::TridecimalNeutralSixth => "Neutral 6th",
            Self::MajorSixth => "Maj 6th (5-limit)",
            Self::TwentySeventhHarmonic => "Pythagorean Maj 6th",
            Self::ThreeOctPlusThirteenth => "3 Oct + Neutral 6th",
            Self::FourOctPlusThirteenth => "4 Oct + Neutral 6th",
            Self::FourOctPlusTwentySeventh => "4 Oct + Pyth Maj 6th",

            // Sevenths (Distinct flavors)
            Self::HarmonicSeventh => "Harmonic / Septimal 7th",
            Self::PythagoreanMinorSeventh => "Small Min 7th (Pyth)",
            Self::GreaterMinorSeventh => "Greater Min 7th (5-limit)",
            Self::MajorSeventh => "Maj 7th (5-limit)",
            Self::TwentyNinthHarmonic => "29-Limit High 7th",
            Self::ThirtyFirstHarmonic => "31-Limit Supermaj 7th",
            Self::TwoOctPlusHarmSeventh => "Oct + Harmonic 7th",
            Self::TwoOctPlusSeventh => "2 Oct + Harmonic 7th",
            Self::ThreeOctPlusSeventh => "3 Oct + Harmonic 7th",
            Self::ThreeOctPlusFifteenth => "3 Oct + Maj 7th",
            Self::FourOctPlusSeventh => "4 Oct + Harmonic 7th",
            Self::FourOctPlusTwentyNine => "4 Oct + High 7th",
            Self::FourOctPlusFifteenth => "4 Oct + Maj 7th",
            Self::FourOctPlusThirtyOne => "4 Oct + Supermaj 7th",
        }
    }

    /// Harmonic label (e.g. `"H3"`, `"H11"`) for direct harmonics of the fundamental,
    /// or `None` for octave-reduced / composite intervals.
    pub const fn harmonic(self) -> Option<&'static str> {
        match self {
            Self::Unison => Some("H1"),
            Self::Octave => Some("H2"),
            Self::Twelfth => Some("H3"),
            Self::TwoOctaves => Some("H4"),
            Self::TwoOctPlusMajThird => Some("H5"),
            Self::TwoOctPlusFifth => Some("H6"),
            Self::TwoOctPlusSeventh => Some("H7"),
            Self::ThreeOctaves => Some("H8"),
            Self::ThreeOctPlusNinth => Some("H9"),
            Self::ThreeOctPlusMajThird => Some("H10"),
            Self::ThreeOctPlusEleventh => Some("H11"),
            Self::ThreeOctPlusFifth => Some("H12"),
            Self::ThreeOctPlusThirteenth => Some("H13"),
            Self::ThreeOctPlusSeventh => Some("H14"),
            Self::ThreeOctPlusFifteenth => Some("H15"),
            Self::FourOctaves => Some("H16"),
            Self::FourOctPlusSeventeenth => Some("H17"),
            Self::FourOctPlusNinth => Some("H18"),
            Self::FourOctPlusNineteenth => Some("H19"),
            Self::FourOctPlusMajThird => Some("H20"),
            Self::FourOctPlusTwentyOne => Some("H21"),
            Self::FourOctPlusEleventh => Some("H22"),
            Self::FourOctPlusTwentyThird => Some("H23"),
            Self::FourOctPlusFifth => Some("H24"),
            Self::FourOctPlusTwentyFifth => Some("H25"),
            Self::FourOctPlusThirteenth => Some("H26"),
            Self::FourOctPlusTwentySeventh => Some("H27"),
            Self::FourOctPlusSeventh => Some("H28"),
            Self::FourOctPlusTwentyNine => Some("H29"),
            Self::FourOctPlusFifteenth => Some("H30"),
            Self::FourOctPlusThirtyOne => Some("H31"),
            Self::FiveOctaves => Some("H32"),
            _ => None,
        }
    }

    /// Finds a matching preset within `tolerance` (e.g., `0.001`).
    pub fn from_ratio(ratio: f32, tolerance: f32) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|&iv| (iv.ratio() - ratio).abs() <= tolerance)
    }

    /// Finds the closest preset in `HarmonicInterval::ALL`.
    pub fn nearest(ratio: f32) -> Self {
        Self::ALL
            .iter()
            .copied()
            .min_by(|a, b| (a.ratio() - ratio).abs().total_cmp(&(b.ratio() - ratio).abs()))
            .unwrap_or(Self::Unison)
    }
}

impl fmt::Display for HarmonicInterval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (num, den) = self.ratio_fraction();
        write!(f, "{num}/{den} {}", self.name())
    }
}