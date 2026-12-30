//! Temporal dithering for smooth low-brightness LED rendering.
//!
//! Fixes the `u8` overflow in the original C code where `scale == 1` caused
//! `(256 / 1) + 1 = 257` to wrap to `1`, silently disabling dithering exactly
//! at the dimmest level where it matters most.

use crate::color::{scale8, Rgb};

/// Number of virtual sub-LSB brightness bits (`1..=8`).
pub const VIRTUAL_BITS: u32 = 1;

/// Per-frame temporal dithering state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dither {
    d: [u8; 3],
    e: [u8; 3],
}

impl Dither {
    /// Initializes dithering thresholds for a given per-channel brightness `scale`
    /// and monotonic render `frame` index.
    pub fn new(scale: [u8; 3], frame: u8) -> Self {
        let q = dither_phase(frame, VIRTUAL_BITS);
        let mut d = [0u8; 3];
        let mut e = [0u8; 3];

        for i in 0..3 {
            let s = scale[i] as u16;
            // Compute in u16 and clamp to u8::MAX so `s == 1` never wraps 257 -> 1!
            let range = 256u16
                .checked_div(s)
                .map_or(0u8, |q| (q + 1).min(u8::MAX as u16) as u8);
            let di = scale8(q, range).saturating_sub(1);
            d[i] = di;
            e[i] = range.saturating_sub(1);
        }

        Self { d, e }
    }

    /// Applies dithering noise to a non-zero channel, preserving true black (`0`).
    #[inline]
    pub fn apply(&self, px: Rgb) -> Rgb {
        Rgb::new(
            apply_ch(px.r, self.d[0]),
            apply_ch(px.g, self.d[1]),
            apply_ch(px.b, self.d[2]),
        )
    }

    /// Alternates dithering phase for the next pixel in the strip.
    #[inline]
    pub fn step(&mut self) {
        self.d[0] = self.e[0].saturating_sub(self.d[0]);
        self.d[1] = self.e[1].saturating_sub(self.d[1]);
        self.d[2] = self.e[2].saturating_sub(self.d[2]);
    }

    /// Applies dithering and advances state in one call.
    #[inline]
    pub fn next_pixel(&mut self, px: Rgb) -> Rgb {
        let out = self.apply(px);
        self.step();
        out
    }
}

#[inline]
const fn apply_ch(val: u8, noise: u8) -> u8 {
    if val == 0 {
        0
    } else {
        val.saturating_add(noise)
    }
}

/// Computes bit-reversed phase offset for `virtual_bits` (`1..=8`) without dead branches.
#[inline]
const fn dither_phase(frame: u8, virtual_bits: u32) -> u8 {
    let bits = if virtual_bits == 0 {
        1
    } else if virtual_bits > 8 {
        8
    } else {
        virtual_bits
    };
    let mask = if bits == 8 {
        u8::MAX
    } else {
        (1u8 << bits) - 1
    };
    let q = (frame & mask).reverse_bits();
    q.wrapping_add(1u8 << (8 - bits))
}
