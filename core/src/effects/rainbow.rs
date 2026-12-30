use crate::color::{Hsv, Rgb};
use crate::effects::{Effect, EffectSpec};
use crate::rng::Rng;

pub const RAINBOW_FRAME_MS: u32 = 33; // ~30 FPS
pub const RAINBOW_HUE_STEP: u8 = 3;
pub const RAINBOW_MAX_BRIGHTNESS: u8 = 127;

/// Smooth scrolling rainbow effect.
#[derive(Clone, Debug, Default)]
pub struct Rainbow {
    hue: u8,
}

impl Rainbow {
    pub const fn new() -> Self {
        Self { hue: 0 }
    }
}

impl Effect for Rainbow {
    fn spec(&self) -> EffectSpec {
        EffectSpec {
            frame_delay_ms: RAINBOW_FRAME_MS,
            max_brightness: RAINBOW_MAX_BRIGHTNESS,
            use_fade_in: true,
            use_dither: false,
        }
    }

    fn reset(&mut self) {
        self.hue = 0;
    }

    fn update(
        &mut self,
        buffer: &mut [Rgb],
        _rng: &mut dyn Rng,
        _dt_ms: u32,
        allow_brightness_control: bool,
    ) -> Option<u8> {
        let mut h = self.hue;
        for px in buffer.iter_mut() {
            *px = Hsv::new(h, 255, 255).to_rgb_rainbow();
            h = h.wrapping_add(RAINBOW_HUE_STEP);
        }
        self.hue = self.hue.wrapping_add(RAINBOW_HUE_STEP);

        allow_brightness_control.then_some(RAINBOW_MAX_BRIGHTNESS)
    }
}
