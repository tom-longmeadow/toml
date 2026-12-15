use crate::error::Error;

pub trait Event<E = ()> {
    fn on_event(&mut self, event: E) -> Result<(), Error>;
}