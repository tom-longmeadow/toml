use crate::runnable::Runnable;
use crate::time_step::TimeStep;
use crate::error::Error;

pub struct Job<'a> {
    name: &'static str,
    runnable: &'a mut dyn Runnable,
    schedule: JobSchedule,
}

impl<'a> Job<'a> {
    pub fn new(name: &'static str, runnable: &'a mut dyn Runnable, schedule: JobSchedule) -> Self {
        Self {
            name,
            runnable,
            schedule,
        }
    }

    #[inline(always)]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    #[inline(always)]
    pub const fn schedule(&self) -> JobSchedule {
        self.schedule
    }

    /// Runs the underlying `Runnable` if `schedule.is_due(time.tick_count())`.
    #[inline]
    pub fn tick(&mut self, time: &TimeStep) -> Result<(), Error> {
        if self.schedule.is_due(time.tick_count()) {
            self.runnable.run(time)?;
        }
        Ok(())
    }
}


pub trait AsJob: Runnable {
    fn as_job(&mut self, schedule: JobSchedule) -> Job<'_>;
}


 
#[derive(Debug, Clone, Copy, PartialEq, Eq)] 
pub struct JobSchedule {
    tick_mask: u16,
    phase_offset: u16,
}

impl Default for JobSchedule {
    #[inline]
    fn default() -> Self {
        Self::every_tick()
    }
}

impl JobSchedule {
    pub const fn every(interval: u16, phase: u16) -> Self {
        assert!(interval > 0 && interval.is_power_of_two(), "interval must be power of two");
        assert!(phase < interval, "phase must be less than interval");
        Self {
            tick_mask: interval - 1,
            phase_offset: phase,
        }
    }

    pub const fn every_tick() -> Self {
        Self::every(1, 0)
    }

    #[inline(always)]
    pub const fn is_due(&self, tick: u64) -> bool {
        ((tick as u16) & self.tick_mask) == self.phase_offset
    }

    #[inline(always)]
    pub const fn tick_mask(&self) -> u16 {
        self.tick_mask
    }

    #[inline(always)]
    pub const fn phase_offset(&self) -> u16 {
        self.phase_offset
    }
}




