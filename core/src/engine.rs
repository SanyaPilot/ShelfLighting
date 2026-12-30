//! Allocation-free lighting engine with safe time-based effect transitions.

use crate::color::{scale8, Rgb};
use crate::dither::Dither;
use crate::effects::{chase::Chase, rainbow::Rainbow, twinkle::Twinkle, Effect, EffectSpec};
use crate::rng::Rng;

/// Engine transition timings.
#[derive(Clone, Copy, Debug)]
pub struct EngineConfig {
    pub switch_interval_ms: u64,
    pub switch_fade_ms: u32,
    pub switch_blank_ms: u32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            switch_interval_ms: 120_000, // 2 minutes (u64 -> no overflow!)
            switch_fade_ms: 2_000,
            switch_blank_ms: 1_000,
        }
    }
}

/// Active transition state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchState {
    None,
    FadeOut {
        elapsed_ms: u32,
        start_brightness: u8,
    },
    Blank {
        elapsed_ms: u32,
    },
    FadeIn {
        elapsed_ms: u32,
    },
}

/// Which built-in effect is currently active.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveEffect {
    Twinkle,
    Rainbow,
    Chase,
}

impl ActiveEffect {
    #[inline]
    pub const fn next(self) -> Self {
        match self {
            Self::Twinkle => Self::Rainbow,
            Self::Rainbow => Self::Chase,
            Self::Chase => Self::Twinkle,
        }
    }
}

/// Main strip engine owning framebuffer, brightness, dithering frame counter, and effects.
///
/// Works for any `N` (including `N >= 256` and `N == 0`) with zero heap allocation.
pub struct Engine<const N: usize> {
    buffer: [Rgb; N],
    config: EngineConfig,
    active: ActiveEffect,
    switch_state: SwitchState,
    effect_elapsed_ms: u64,
    brightness: u8,
    dither_frame: u8,

    twinkle: Twinkle,
    rainbow: Rainbow,
    chase: Chase,
}

impl<const N: usize> Engine<N> {
    pub const fn new(config: EngineConfig, initial_effect: ActiveEffect) -> Self {
        let initial_brightness = match initial_effect {
            ActiveEffect::Rainbow => crate::effects::rainbow::RAINBOW_MAX_BRIGHTNESS,
            ActiveEffect::Twinkle | ActiveEffect::Chase => 255,
        };
        Self {
            buffer: [Rgb::BLACK; N],
            config,
            active: initial_effect,
            switch_state: SwitchState::None,
            effect_elapsed_ms: 0,
            brightness: initial_brightness,
            dither_frame: 0,
            twinkle: Twinkle::new(),
            rainbow: Rainbow::new(),
            chase: Chase::new(),
        }
    }

    #[inline]
    pub fn active_effect(&self) -> ActiveEffect {
        self.active
    }

    #[inline]
    pub fn switch_state(&self) -> SwitchState {
        self.switch_state
    }

    #[inline]
    pub fn brightness(&self) -> u8 {
        self.brightness
    }

    #[inline]
    pub fn dither_frame(&self) -> u8 {
        self.dither_frame
    }

    #[inline]
    pub fn active_spec(&self) -> EffectSpec {
        match self.active {
            ActiveEffect::Twinkle => self.twinkle.spec(),
            ActiveEffect::Rainbow => self.rainbow.spec(),
            ActiveEffect::Chase => self.chase.spec(),
        }
    }

    /// Raw pre-brightness framebuffer (useful for inspection and unit tests).
    #[inline]
    pub fn framebuffer(&self) -> &[Rgb; N] {
        &self.buffer
    }

    /// Advances simulation by `dt_ms` milliseconds without sleeping or blocking.
    /// Returns the recommended delay until the next `tick` call.
    pub fn tick(&mut self, rng: &mut dyn Rng, dt_ms: u32) -> u32 {
        let allow_br = matches!(self.switch_state, SwitchState::None);

        // During Blank state, keep framebuffer black and wait out switch_blank_ms.
        if let SwitchState::Blank { elapsed_ms } = self.switch_state {
            self.buffer.fill(Rgb::BLACK);
            self.brightness = 0;
            let new_elapsed = elapsed_ms.saturating_add(dt_ms);
            if new_elapsed >= self.config.switch_blank_ms {
                let spec = self.active_spec();
                if spec.use_fade_in && self.config.switch_fade_ms > 0 {
                    self.switch_state = SwitchState::FadeIn { elapsed_ms: 0 };
                } else {
                    self.brightness = spec.max_brightness;
                    self.switch_state = SwitchState::None;
                    self.effect_elapsed_ms = 0;
                }
            } else {
                self.switch_state = SwitchState::Blank {
                    elapsed_ms: new_elapsed,
                };
            }
            return self.active_spec().frame_delay_ms.max(1);
        }

        // Update active effect.
        let desired_br = match self.active {
            ActiveEffect::Twinkle => self.twinkle.update(&mut self.buffer, rng, dt_ms, allow_br),
            ActiveEffect::Rainbow => self.rainbow.update(&mut self.buffer, rng, dt_ms, allow_br),
            ActiveEffect::Chase => self.chase.update(&mut self.buffer, rng, dt_ms, allow_br),
        };
        if let Some(br) = desired_br {
            self.brightness = br;
        }

        // Handle effect switch timer & time-based fade transitions.
        if matches!(self.switch_state, SwitchState::None) {
            self.effect_elapsed_ms = self.effect_elapsed_ms.saturating_add(dt_ms as u64);
            if self.config.switch_interval_ms > 0
                && self.effect_elapsed_ms >= self.config.switch_interval_ms
            {
                if self.config.switch_fade_ms == 0 {
                    self.advance_effect();
                } else {
                    self.switch_state = SwitchState::FadeOut {
                        elapsed_ms: 0,
                        start_brightness: self.brightness,
                    };
                }
            }
        } else {
            self.step_transition(dt_ms);
        }

        self.active_spec().frame_delay_ms.max(1)
    }

    fn step_transition(&mut self, dt_ms: u32) {
        let fade_ms = self.config.switch_fade_ms.max(1) as u64;
        match self.switch_state {
            SwitchState::FadeOut {
                elapsed_ms,
                start_brightness,
            } => {
                let new_elapsed = elapsed_ms.saturating_add(dt_ms);
                if new_elapsed as u64 >= fade_ms || start_brightness == 0 {
                    self.advance_effect();
                } else {
                    let drop = ((new_elapsed as u64 * start_brightness as u64) / fade_ms) as u8;
                    self.brightness = start_brightness.saturating_sub(drop);
                    self.switch_state = SwitchState::FadeOut {
                        elapsed_ms: new_elapsed,
                        start_brightness,
                    };
                }
            }
            SwitchState::FadeIn { elapsed_ms } => {
                let new_elapsed = elapsed_ms.saturating_add(dt_ms);
                let target = self.active_spec().max_brightness;
                if new_elapsed as u64 >= fade_ms {
                    self.brightness = target;
                    self.switch_state = SwitchState::None;
                    self.effect_elapsed_ms = 0;
                } else {
                    self.brightness = ((new_elapsed as u64 * target as u64) / fade_ms) as u8;
                    self.switch_state = SwitchState::FadeIn {
                        elapsed_ms: new_elapsed,
                    };
                }
            }
            SwitchState::Blank { .. } | SwitchState::None => {}
        }
    }

    fn advance_effect(&mut self) {
        // Clear framebuffer *before* entering blank state so the rendered output is guaranteed black.
        self.buffer.fill(Rgb::BLACK);
        self.brightness = 0;
        self.active = self.active.next();
        match self.active {
            ActiveEffect::Twinkle => self.twinkle.reset(),
            ActiveEffect::Rainbow => self.rainbow.reset(),
            ActiveEffect::Chase => self.chase.reset(),
        }
        if self.config.switch_blank_ms > 0 {
            self.switch_state = SwitchState::Blank { elapsed_ms: 0 };
        } else {
            let spec = self.active_spec();
            if spec.use_fade_in && self.config.switch_fade_ms > 0 {
                self.switch_state = SwitchState::FadeIn { elapsed_ms: 0 };
            } else {
                self.brightness = spec.max_brightness;
                self.switch_state = SwitchState::None;
                self.effect_elapsed_ms = 0;
            }
        }
    }

    /// Renders the current framebuffer with brightness scaling and optional temporal dithering
    /// into `out`, advancing `dither_frame` independently of effects.
    pub fn render(&mut self, out: &mut [Rgb; N]) {
        let use_dither = self.active_spec().use_dither;
        let br = self.brightness;
        let mut dither = Dither::new([br, br, br], self.dither_frame);

        for (dst, &src) in out.iter_mut().zip(self.buffer.iter()) {
            let px = if use_dither {
                dither.next_pixel(src)
            } else {
                src
            };
            *dst = Rgb::new(scale8(px.r, br), scale8(px.g, br), scale8(px.b, br));
        }

        self.dither_frame = self.dither_frame.wrapping_add(1);
    }
}
