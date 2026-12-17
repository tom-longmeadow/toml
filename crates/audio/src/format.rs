

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioFormat {
    pub sample_rate_hz: u32,
    pub frames: u16,
    pub channels: u8,
}

impl AudioFormat {
    #[inline]
    pub fn inv_sample_rate(&self) -> f32 {
        1.0 / (self.sample_rate_hz as f32)
    }

    #[inline]
    pub fn total_samples(&self) -> usize {
        (self.frames as usize) * (self.channels as usize)
    }
}