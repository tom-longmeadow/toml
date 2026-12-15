#![no_std]

pub const DEFAULT_SAMPLE_RATE: f32 = 48_000.0;

pub trait AudioSource {
    fn render(&mut self, output: &mut [f32]);
}
