use crate::error::Error; 

/// Pure execution without clock awareness.
pub trait Runnable {
    fn run(&mut self) -> Result<(), Error>;
}