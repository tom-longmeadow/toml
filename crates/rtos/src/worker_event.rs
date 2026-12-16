use tl_core::Error;
use tl_core::EventHandler;

use crate::worker_metrics::WorkerMetrics;
use crate::worker_telemetry::WorkerTelemetry;

/// Interrupt- or message-driven worker for sporadic events (e.g., IMU data-ready IRQ).
pub struct EventWorker<H> {
    handler: H,
    deadline_us: u32,
    last_event_us: u64,
    has_started: bool,
    metrics: WorkerMetrics,
}

impl<H> EventWorker<H> {
    /// Creates a new event worker with an optional processing `deadline_us` (`0` = no deadline).
    pub const fn new(handler: H, deadline_us: u32) -> Self {
        Self {
            handler,
            deadline_us,
            last_event_us: 0,
            has_started: false,
            metrics: WorkerMetrics::new(),
        }
    }

    #[inline(always)]
    pub const fn deadline_us(&self) -> u32 {
        self.deadline_us
    }

    #[inline(always)]
    pub const fn handler(&self) -> &H {
        &self.handler
    }

    #[inline(always)]
    pub fn handler_mut(&mut self) -> &mut H {
        &mut self.handler
    }

    #[inline]
    pub fn flush_telemetry(&mut self) -> Option<WorkerTelemetry> {
        self.metrics.flush(self.deadline_us)
    }

    /// Handles one incoming event and records inter-arrival time and service latency.
    #[inline]
    pub fn handle<E>(
        &mut self,
        start_us: u64,
        end_us_fn: impl FnOnce() -> u64,
        event: E,
    ) -> Result<(), Error>
    where
        H: EventHandler<E>,
    {
        let dt_us = if self.has_started {
            start_us.saturating_sub(self.last_event_us) as u32
        } else {
            self.has_started = true;
            0
        };
        self.last_event_us = start_us;

        self.metrics.record_pre_run(dt_us, false);

        let result = self.handler.on_event(event);

        let end_us = end_us_fn();
        let service_us = end_us.saturating_sub(start_us) as u32;
        let missed = self.deadline_us > 0 && service_us > self.deadline_us;

        self.metrics.record_post_run(service_us, missed);

        result
    }
}