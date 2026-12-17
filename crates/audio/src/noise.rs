use crate::source::AudioSource;
use crate::format::AudioFormat;

#[derive(Clone, Copy)]
pub struct WhiteNoise {
    state: u32,
}

impl Default for WhiteNoise {
    fn default() -> Self {
        Self::new(0x9E37_79B9)
    }
}

impl WhiteNoise {
    pub const fn new(seed: u32) -> Self {
        Self {
            state: if seed == 0 { 0x9E37_79B9 } else { seed },
        }
    }

    #[inline]
    pub fn next_sample(&mut self) -> f32 {
        let mut x = self.state;
        if x == 0 {
            x = 0x9E37_79B9;
        }
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;

        ((x as i32) as f32) * 4.65661287e-10
    }
}

impl AudioSource for WhiteNoise {
    type Params = ();

    fn render(&mut self, _params: &(), _format: AudioFormat, output: &mut [f32]) {
        for s in output.iter_mut() {
            *s = self.next_sample();
        }
    }
}