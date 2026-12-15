 
use crate::time_step::TimeStep;
use crate::error::Error;
use crate::job::Job;


pub struct Worker<'a> {
    jobs: &'a mut [Job<'a>],
    timestep: TimeStep,
    timing: WorkerTiming,
    metrics: WorkerMetrics,
}

impl<'a> Worker<'a> {
    pub fn new(jobs: &'a mut [Job<'a>], timing: WorkerTiming) -> Self {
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

    pub fn flush_telemetry(&mut self) -> Option<WorkerTelemetry> {
        self.metrics.flush(self.timing.interval_us)
    }

    #[inline(always)]
    pub const fn timestep(&self) -> &TimeStep {
        &self.timestep
    }
}




/// Action returned by `Worker::evaluate` to guide periodic platform backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerAction {
    /// Deadline missed or zero-interval loop; run next cycle immediately.
    Yield,
    /// Sleep for the specified microseconds until the next scheduled deadline.
    Sleep(u64),
}

/// Configuration for a periodic `Worker` loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkerTiming {
    pub interval_us: u32,
    pub max_dt_us: u32,
}

impl WorkerTiming {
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

/// Public, `Copy`-able snapshot emitted once per `tick_window`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WorkerTelemetry {
    pub utilization: f32,
    pub hz: f32,
    pub avg_service_us: f32,
    pub clamp_count: u8,
    pub skip_count: u8,
}

/// Internal per-tick integer accumulator (zero float math in hot loop).
#[derive(Debug, Default)]
struct WorkerMetrics {
    delta_time_us: u64,
    service_time_us: u64,
    ticks: u32,
    clamp_count: u8,
    skip_count: u8,
}

impl WorkerMetrics {
    #[inline]
    fn record_pre_run(&mut self, dt_us: u32, clamped: bool) {
        self.delta_time_us += dt_us as u64;
        self.ticks = self.ticks.saturating_add(1);
        if clamped {
            self.clamp_count = self.clamp_count.saturating_add(1);
        }
    }

    #[inline]
    fn record_post_run(&mut self, service_us: u32, skipped: bool) {
        self.service_time_us += service_us as u64;
        if skipped {
            self.skip_count = self.skip_count.saturating_add(1);
        }
    }

    fn flush(&mut self, interval_us: u32) -> Option<WorkerTelemetry> {
        if self.ticks == 0 {
            return None;
        }

        let n = self.ticks as f32;
        let avg_service_us = (self.service_time_us as f32) / n;
        let avg_delta_us = (self.delta_time_us as f32) / n;

        let utilization = if interval_us > 0 {
            (avg_service_us / (interval_us as f32)) * 100.0
        } else {
            0.0
        };

        let hz = if avg_delta_us > 0.0 {
            1_000_000.0 / avg_delta_us
        } else {
            0.0
        };

        let telemetry = WorkerTelemetry {
            utilization,
            hz,
            avg_service_us,
            clamp_count: self.clamp_count,
            skip_count: self.skip_count,
        };

        *self = Self::default();
        Some(telemetry)
    }
}
