use crate::error::Error;
use crate::time_step::TimeStep;

/// Driven by a timer, sleep loop, or UI animation frame (e.g., 1 Hz telemetry, 60 Hz sim).
pub trait Runnable { 
    fn run(&mut self, time: &TimeStep) -> Result<(), Error>;
}