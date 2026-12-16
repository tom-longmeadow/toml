use crate::worker_telemetry::WorkerTelemetry;

/// Internal per-tick integer accumulator (zero float math in hot loop).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkerMetrics {
    delta_time_us: u64,
    service_time_us: u64,
    ticks: u32,
    clamp_count: u8,
    skip_count: u8,
}

impl Default for WorkerMetrics {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl WorkerMetrics {

    pub const fn new() -> Self {
        Self {
            delta_time_us: 0,
            service_time_us: 0,
            ticks: 0,
            clamp_count: 0,
            skip_count: 0,
        }
    }

    #[inline]
    pub fn record_pre_run(&mut self, dt_us: u32, clamped: bool) {
        self.delta_time_us += dt_us as u64;
        self.ticks = self.ticks.saturating_add(1);
        if clamped {
            self.clamp_count = self.clamp_count.saturating_add(1);
        }
    }

    #[inline]
    pub fn record_post_run(&mut self, service_us: u32, skipped: bool) {
        self.service_time_us += service_us as u64;
        if skipped {
            self.skip_count = self.skip_count.saturating_add(1);
        }
    }

    pub fn flush(&mut self, interval_us: u32) -> Option<WorkerTelemetry> {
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
