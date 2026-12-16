use tl_core::Error;
use tl_core::Streamable;

use crate::worker_metrics::WorkerMetrics;
use crate::worker_telemetry::WorkerTelemetry;

/// Hardware-clocked stream worker (e.g., 44.1 kHz I2S/DAC audio callback or DMA block).
pub struct StreamWorker<S> {
    stream: S,
    period_us: u32,
    last_start_us: u64,
    has_started: bool,
    metrics: WorkerMetrics,
}

impl<S> StreamWorker<S> {
    /// Creates a new stream worker from `sample_rate_hz` and nominal block `frames`
    /// so it can detect buffer underruns (`skip_count`) and compute DSP CPU load.
    pub const fn new(stream: S, sample_rate_hz: u32, frames: u32) -> Self {
        let period_us = if sample_rate_hz > 0 {
            ((frames as u64 * 1_000_000) / sample_rate_hz as u64) as u32
        } else {
            0
        };

        Self {
            stream,
            period_us,
            last_start_us: 0,
            has_started: false,
            metrics: WorkerMetrics::new(),
        }
    }

    #[inline(always)]
    pub const fn period_us(&self) -> u32 {
        self.period_us
    }

    #[inline(always)]
    pub const fn stream(&self) -> &S {
        &self.stream
    }

    #[inline(always)]
    pub fn stream_mut(&mut self) -> &mut S {
        &mut self.stream
    }

    #[inline]
    pub fn flush_telemetry(&mut self) -> Option<WorkerTelemetry> {
        self.metrics.flush(self.period_us)
    }
}

impl<S> StreamWorker<S> {
    /// Processes one astream buffer block and records timing metrics.
    ///
    /// Pass `start_us` captured right before `process` and `end_us` captured right after,
    /// or call `process_timed` if your platform supplies a microsecond clock closure.
    #[inline]
    pub fn process<T>(
        &mut self,
        start_us: u64,
        end_us_fn: impl FnOnce() -> u64,
        out: &mut [T],
    ) -> Result<(), Error>
    where
        S: Streamable<T>,
    {
        let dt_us = if self.has_started {
            start_us.saturating_sub(self.last_start_us) as u32
        } else {
            self.has_started = true;
            self.period_us
        };
        self.last_start_us = start_us;

        self.metrics.record_pre_run(dt_us, false);

        let result = self.stream.process(out);

        let end_us = end_us_fn();
        let service_us = end_us.saturating_sub(start_us) as u32;
        let underrun = self.period_us > 0 && service_us >= self.period_us;

        self.metrics.record_post_run(service_us, underrun);

        result
    }
}