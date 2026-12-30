//! Minimal zero-dependency PRNG with unbiased bounded generation.

/// Random number source. On ESP32, seed `XorShift32` from hardware TRNG
/// (with RF or SAR ADC entropy enabled), or wrap `esp_hal::rng::Rng`.
pub trait Rng {
    fn next_u32(&mut self) -> u32;

    /// Returns a uniformly distributed integer in `min..=max` without modulo bias.
    /// If `min >= max`, returns `min`.
    fn gen_range_inclusive(&mut self, min: u32, max: u32) -> u32 {
        if min >= max {
            return min;
        }
        let span = max - min;
        if span == u32::MAX {
            return self.next_u32();
        }
        let range = span + 1;
        // Rejection threshold eliminates modulo bias.
        let zone = u32::MAX - (u32::MAX % range);
        loop {
            let v = self.next_u32();
            if v < zone {
                return min + (v % range);
            }
        }
    }

    #[inline]
    fn gen_u8(&mut self) -> u8 {
        (self.next_u32() >> 24) as u8
    }
}

/// Fast, deterministic XorShift32 PRNG suitable for `#![no_std]`.
#[derive(Clone, Debug)]
pub struct XorShift32 {
    state: u32,
}

impl XorShift32 {
    /// Creates a new PRNG. A seed of `0` is remapped to a non-zero constant
    /// because XorShift32 would otherwise stay stuck at `0`.
    #[inline]
    pub const fn new(seed: u32) -> Self {
        Self {
            state: if seed == 0 { 0xA3C5_9AC3 } else { seed },
        }
    }
}

impl Rng for XorShift32 {
    #[inline]
    fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        x
    }
}
