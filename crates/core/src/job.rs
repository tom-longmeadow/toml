#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobError {
    NotInitialized,
    Busy,
    BufferOverflow,
    BufferUnderrun,
    HardwareFault,
    InvalidState,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TimeStep {
    pub delta_s: f32,
    pub total_us: u64,
}

/// 1. Driven by a timer, sleep loop, or UI animation frame (e.g., 1 Hz telemetry, 60 Hz sim).
pub trait PeriodicJob {
    fn init(&mut self) -> Result<(), JobError> {
        Ok(())
    }

    fn tick(&mut self, time: &TimeStep) -> Result<(), JobError>;
}

/// 2. Driven by a hardware/OS sample buffer clock (e.g., 44.1 kHz DAC, CoreAudio, WebAudio).
pub trait StreamJob<T = f32> {
    fn init(&mut self, sample_rate: f32) -> Result<(), JobError> {
        let _ = sample_rate;
        Ok(())
    }

    fn process(&mut self, out: &mut [T]) -> Result<(), JobError>;
}

/// 3. Driven by an external hardware trigger or discrete message (e.g., IMU data-ready pin, MIDI).
pub trait InterruptJob<E = ()> {
    fn init(&mut self) -> Result<(), JobError> {
        Ok(())
    }

    fn on_event(&mut self, event: E) -> Result<(), JobError>;
}