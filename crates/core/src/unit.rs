pub const US_PER_S: f32 = 1_000_000.0;
pub const S_PER_US: f32 = 1e-6;

#[inline]
pub const fn us_to_s(us: u32) -> f32 {
    (us as f32) * S_PER_US
}

#[inline]
pub const fn us_to_s_f32(us: f32) -> f32 {
    us * S_PER_US
}