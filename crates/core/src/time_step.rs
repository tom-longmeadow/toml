 
use crate::unit::us_to_s;
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TimeStep {
    time_us: u64,
    delta_s: f32,
    tick_count: u64,
}

impl TimeStep {
    pub const fn new() -> Self {
        Self {
            time_us: 0,
            delta_s: 0.0,
            tick_count: 0,
        }
    }

    #[inline]
    pub fn update(&mut self, now_us: u64, delta_us: u32) {
        self.time_us = now_us;
        self.delta_s = us_to_s(delta_us);
        self.tick_count = self.tick_count.wrapping_add(1);
    }

    #[inline(always)]
    pub const fn time_us(&self) -> u64 {
        self.time_us
    }

    #[inline(always)]
    pub const fn delta_s(&self) -> f32 {
        self.delta_s
    }

    #[inline(always)]
    pub const fn tick_count(&self) -> u64 {
        self.tick_count
    }
}
