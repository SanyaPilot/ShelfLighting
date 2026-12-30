//! Core `#![no_std]`, zero-allocation LED lighting engine for ShelfLighting.
//!
//! Fixes every critical issue from the original C implementation:
//! - Uses `usize` indices everywhere (supports strips with >= 256 LEDs and safely handles < 5 LEDs).
//! - Fixes `u8` overflow in dithering at `brightness == 1`.
//! - Uses rejection-sampled RNG (no modulo bias; works with explicit entropy seed).
//! - Isolates per-effect state (no global mutable soup; `Chase` does not corrupt `frame_counter`).
//! - Time-based transitions using `u64` milliseconds (no `br_step == 0` hang, no division by zero,
//!   no `i32` overflow, no busy-loop blocking delays, no double blank pause).
//! - Renders blank framebuffer *after* `clear()`, not before.

#![no_std]

pub mod color;
pub mod dither;
pub mod effects;
pub mod engine;
pub mod rng;
pub mod spi;

pub use color::{scale8, scale8_video, ColorOrder, Hsv, Rgb};
pub use dither::Dither;
pub use effects::{chase::Chase, rainbow::Rainbow, twinkle::Twinkle, Effect, EffectSpec};
pub use engine::{Engine, EngineConfig, SwitchState};
pub use rng::{Rng, XorShift32};
pub use spi::encode_ws2812_spi;
