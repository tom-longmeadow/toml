use crate::error::Error;

/// Block-based sample/buffer processing (e.g., 44.1 kHz audio).
pub trait Streamable<T = f32> {
    fn process(&mut self, out: &mut [T]) -> Result<(), Error>;
}