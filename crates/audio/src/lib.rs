#![no_std]

pub mod envelope;
pub mod filter;
pub mod noise; 
pub mod synth;
pub mod waveguide;

 

pub const DEFAULT_SAMPLE_RATE: f32 = 48_000.0;

pub trait AudioSource {
    fn render(&mut self, output: &mut [f32]);
}

pub trait AudioEffect {
    fn process(&mut self, buffer: &mut [f32]);
}

/// Composes any AudioSource with any AudioEffect (e.g., Osc + FormantFilter + ADSR)
pub struct Chain<S, E> {
    pub source: S,
    pub effect: E,
}

impl<S: AudioSource, E: AudioEffect> AudioSource for Chain<S, E> {
    fn render(&mut self, output: &mut [f32]) {
        self.source.render(output);
        self.effect.process(output);
    }
}