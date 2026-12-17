use crate::format::AudioFormat;

pub trait AudioSource {
    type Params;
    fn render(&mut self, params: &Self::Params, format: AudioFormat, output: &mut [f32]);
}