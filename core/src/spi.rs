//! Pure `#![no_std]` WS2812/SK6812 SPI DMA wire encoder.
//!
//! Uses 4 SPI bits per LED bit (at ~3.2 MHz SPI clock -> ~312.5 ns per SPI bit):
//! - LED `0` bit -> `0b1000` (312 ns high, 937 ns low)
//! - LED `1` bit -> `0b1110` (937 ns high, 312 ns low)
//!
//! That means 1 LED byte encodes into 4 SPI bytes, and 1 RGB pixel encodes into 12 SPI bytes.
//! No heap allocation, no FreeRTOS dependency, works directly with `embedded-hal` SPI + DMA.

use crate::color::{ColorOrder, Rgb};

/// Number of SPI bytes required per RGB pixel.
pub const SPI_BYTES_PER_PIXEL: usize = 12;

/// Number of trailing zero bytes for the WS2812 reset latch (> 280 us at 3.2 MHz = ~112 bytes).
pub const RESET_BYTES: usize = 120;

/// LUT mapping 2 LED bits (`0b00..=0b11`) to 1 SPI byte (two 4-bit symbols).
const BIT_PAIR_LUT: [u8; 4] = [
    0b1000_1000, // 00
    0b1000_1110, // 01
    0b1110_1000, // 10
    0b1110_1110, // 11
];

/// Encodes `pixels` into `out` in WS2812 SPI format (4 SPI bits per LED bit).
///
/// Returns the number of bytes written (pixels * 12 + reset bytes if room allows).
/// Never panics even if `out` is too small — truncates cleanly at pixel boundaries.
pub fn encode_ws2812_spi(pixels: &[Rgb], order: ColorOrder, out: &mut [u8]) -> usize {
    let mut cursor = 0;

    for &px in pixels {
        if cursor + SPI_BYTES_PER_PIXEL > out.len() {
            return cursor;
        }
        for byte in px.to_wire_order(order) {
            out[cursor] = BIT_PAIR_LUT[((byte >> 6) & 0x03) as usize];
            out[cursor + 1] = BIT_PAIR_LUT[((byte >> 4) & 0x03) as usize];
            out[cursor + 2] = BIT_PAIR_LUT[((byte >> 2) & 0x03) as usize];
            out[cursor + 3] = BIT_PAIR_LUT[(byte & 0x03) as usize];
            cursor += 4;
        }
    }

    let reset_end = (cursor + RESET_BYTES).min(out.len());
    out[cursor..reset_end].fill(0);
    reset_end
}
