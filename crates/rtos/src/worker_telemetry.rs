

/// Public, `Copy`-able snapshot emitted once per `tick_window`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WorkerTelemetry {
    pub utilization: f32,
    pub hz: f32,
    pub avg_service_us: f32,
    pub clamp_count: u8,
    pub skip_count: u8,
}