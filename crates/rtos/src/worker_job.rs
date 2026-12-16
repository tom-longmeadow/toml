 
use tl_core::Error;
use tl_core::TimeStep;

use crate::job::Job;
use crate::worker_metrics::WorkerMetrics;
use crate::worker_telemetry::WorkerTelemetry; 

/// Action returned by `JobWorker::evaluate` to guide periodic platform backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerAction {
    /// Deadline missed or zero-interval loop; run next cycle immediately.
    Yield,
    /// Sleep for the specified microseconds until the next scheduled deadline.
    Sleep(u64),
}

pub struct JobWorker<'a> {
    jobs: &'a mut [Job<'a>],
    timestep: TimeStep,
    timing: JobWorkerTiming,
    metrics: WorkerMetrics,
}

impl<'a> JobWorker<'a> {
    pub fn new(jobs: &'a mut [Job<'a>], timing: JobWorkerTiming) -> Self {
        Self {
            jobs,
            timestep: TimeStep::new(),
            timing,
            metrics: WorkerMetrics::default(),
        }
    }

    #[inline]
    pub fn tick(&mut self, now_us: u64) -> Result<(), Error> {
        let raw_dt_u64 = if self.timestep.tick_count() == 0 {
            self.timing.interval_us as u64
        } else {
            now_us.saturating_sub(self.timestep.time_us())
        };

        let clamped = raw_dt_u64 > self.timing.max_dt_us as u64;
        let dt_us = raw_dt_u64.min(self.timing.max_dt_us as u64) as u32;

        self.timestep.update(now_us, dt_us);
        self.metrics.record_pre_run(dt_us, clamped);

        for job in self.jobs.iter_mut() {
            job.tick(&self.timestep)?;
        }

        Ok(())
    }

    #[inline]
    pub fn evaluate(&mut self, start_us: u64, end_us: u64) -> WorkerAction {
        let service_us = end_us.saturating_sub(start_us) as u32;
        let next_wake_us = start_us + (self.timing.interval_us as u64);
        let skipped = self.timing.interval_us > 0 && end_us >= next_wake_us;

        self.metrics.record_post_run(service_us, skipped);

        if skipped || self.timing.interval_us == 0 {
            WorkerAction::Yield
        } else {
            WorkerAction::Sleep(next_wake_us - end_us)
        }
    }

    #[inline]
    pub fn flush_telemetry(&mut self) -> Option<WorkerTelemetry> {
        self.metrics.flush(self.timing.interval_us)
    }

    #[inline(always)]
    pub const fn timestep(&self) -> &TimeStep {
        &self.timestep
    }

    #[inline(always)]
    pub const fn timing(&self) -> JobWorkerTiming {
        self.timing
    }
} 

/// Configuration for a periodic `Worker` loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobWorkerTiming {
    pub interval_us: u32,
    pub max_dt_us: u32,
}

impl JobWorkerTiming {
    pub const fn new(interval_us: u32) -> Self {
        Self {
            interval_us,
            max_dt_us: interval_us.saturating_mul(2),
        }
    }

    pub const fn with_max_dt(mut self, max_dt_us: u32) -> Self {
        self.max_dt_us = max_dt_us;
        self
    }
}