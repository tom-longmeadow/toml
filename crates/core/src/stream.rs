use crate::error::Error;

pub trait Stream<T = f32> {
    fn process(&mut self, out: &mut [T]) -> Result<(), Error>;
}