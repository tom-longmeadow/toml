use crate::error::Error;
use crate::time_step::TimeStep;

/// Time-stepped execution for simulation, control, and animation.
pub trait Tickable {
    fn tick(&mut self, time: &TimeStep) -> Result<(), Error>;
}