use crate::AudioSource;

pub struct WhiteNoise {
    state: u32,
    pub gain: f32,
}

impl WhiteNoise {
    pub const fn new(seed: u32, gain: f32) -> Self {
        Self { state: if seed == 0 { 0x1234_5678 } else { seed }, gain }
    }

    #[inline]
    pub fn next_sample(&mut self) -> f32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        ((x as f32 / u32::MAX as f32) * 2.0 - 1.0) * self.gain
    }
}

impl AudioSource for WhiteNoise {
    fn render(&mut self, output: &mut [f32]) {
        for s in output.iter_mut() {
            *s = self.next_sample();
        }
    }
}
