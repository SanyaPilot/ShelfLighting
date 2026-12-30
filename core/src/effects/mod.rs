pub mod chase;
pub mod rainbow;
pub mod twinkle;

use crate::color::Rgb;
use crate::rng::Rng;

/// Static metadata for an effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectSpec {
    pub frame_delay_ms: u32,
    pub max_brightness: u8,
    pub use_fade_in: bool,
    pub use_dither: bool,
}

/// Self-contained LED effect with no global mutable state.
pub trait Effect {
    fn spec(&self) -> EffectSpec;

    /// Resets internal effect state before transitioning onto it.
    fn reset(&mut self);

    /// Advances the effect by `dt_ms` and updates `buffer`.
    /// Returns the effect's desired brightness when `allow_brightness_control` is `true`.
    fn update(
        &mut self,
        buffer: &mut [Rgb],
        rng: &mut dyn Rng,
        dt_ms: u32,
        allow_brightness_control: bool,
    ) -> Option<u8>;
}
