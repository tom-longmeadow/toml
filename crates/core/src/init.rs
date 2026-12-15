use crate::error::Error;

 
pub trait Init {
    fn init(&mut self) -> Result<(), Error>;
}