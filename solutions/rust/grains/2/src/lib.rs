#[must_use]
pub fn square(s: u32) -> u64 {
    1 << (s - 1)
}

#[must_use]
pub fn total() -> u64 {
    u64::MAX
}
