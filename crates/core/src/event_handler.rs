use crate::error::Error;

/// Reactive execution triggered by interrupts or messages.
pub trait EventHandler<E = ()> {
    fn on_event(&mut self, event: E) -> Result<(), Error>;
}