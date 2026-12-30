use crate::color::{Hsv, Rgb};
use crate::effects::{Effect, EffectSpec};
use crate::rng::Rng;

pub const TWINKLE_MIN_COUNT: usize = 4;
pub const TWINKLE_MAX_COUNT: usize = 24;
pub const TWINKLE_WIDTH: usize = 5;
pub const TWINKLE_MIN_GAP: usize = 2;
pub const TWINKLE_MAX_REROLLS: usize = 20;
pub const TWINKLE_DELAY_MS: u32 = 1000;
pub const TWINKLE_FADE_MS: u32 = 2000;
pub const TWINKLE_FRAME_MS: u32 = 16; // ~60 FPS

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Wait,
    FadeIn,
    FadeOut,
}

/// Twinkle effect with isolated state, valid collision tracking, and non-blocking timers.
pub struct Twinkle {
    phase: Phase,
    phase_elapsed_ms: u32,
    /// When switching from engine blank delay, skip the redundant wait so blackout isn't doubled.
    skip_first_wait: bool,
    positions: [usize; TWINKLE_MAX_COUNT],
}

impl Default for Twinkle {
    fn default() -> Self {
        Self::new()
    }
}

impl Twinkle {
    pub const fn new() -> Self {
        Self {
            phase: Phase::Wait,
            phase_elapsed_ms: 0,
            skip_first_wait: false,
            positions: [0; TWINKLE_MAX_COUNT],
        }
    }

    fn spawn(&mut self, buffer: &mut [Rgb], rng: &mut dyn Rng) {
        buffer.fill(Rgb::BLACK);
        let len = buffer.len();
        let half = TWINKLE_WIDTH / 2;

        // Guard tiny strips (fixes underflow + OOB write when len < TWINKLE_WIDTH).
        if len < TWINKLE_WIDTH {
            if len > 0 {
                let pos = rng.gen_range_inclusive(0, (len - 1) as u32) as usize;
                let color = Hsv::new(rng.gen_u8(), 255, 255).to_rgb_rainbow();
                buffer[pos] = color;
            }
            return;
        }

        let min_pos = half;
        let max_pos = len - half - 1;
        let desired =
            rng.gen_range_inclusive(TWINKLE_MIN_COUNT as u32, TWINKLE_MAX_COUNT as u32) as usize;
        let desired = desired.min(TWINKLE_MAX_COUNT);

        // Track *actually placed* positions separately so failed rerolls never leave
        // stale coordinates from a previous cycle in collision checks.
        let mut placed = 0usize;

        for _ in 0..desired {
            let mut candidate = None;
            for _ in 0..TWINKLE_MAX_REROLLS {
                let pos = rng.gen_range_inclusive(min_pos as u32, max_pos as u32) as usize;
                let collides = self.positions[..placed]
                    .iter()
                    .any(|&other| pos.abs_diff(other) < TWINKLE_WIDTH + TWINKLE_MIN_GAP);
                if !collides {
                    candidate = Some(pos);
                    break;
                }
            }

            let Some(pos) = candidate else {
                continue;
            };

            self.positions[placed] = pos;
            placed += 1;

            let mut color = Hsv::new(rng.gen_u8(), 255, 255);
            buffer[pos] = color.to_rgb_rainbow();
            for j in 1..=half {
                color.v >>= 1;
                let rgb = color.to_rgb_rainbow();
                buffer[pos - j] = rgb;
                buffer[pos + j] = rgb;
            }
        }
    }
}

impl Effect for Twinkle {
    fn spec(&self) -> EffectSpec {
        EffectSpec {
            frame_delay_ms: TWINKLE_FRAME_MS,
            max_brightness: 255,
            use_fade_in: false,
            use_dither: true,
        }
    }

    fn reset(&mut self) {
        self.phase = Phase::Wait;
        self.phase_elapsed_ms = 0;
        self.skip_first_wait = true;
    }

    fn update(
        &mut self,
        buffer: &mut [Rgb],
        rng: &mut dyn Rng,
        dt_ms: u32,
        allow_brightness_control: bool,
    ) -> Option<u8> {
        match self.phase {
            Phase::Wait => {
                if self.skip_first_wait {
                    self.skip_first_wait = false;
                    self.spawn(buffer, rng);
                    self.phase = Phase::FadeIn;
                    self.phase_elapsed_ms = 0;
                    return allow_brightness_control.then_some(0);
                }

                self.phase_elapsed_ms = self.phase_elapsed_ms.saturating_add(dt_ms);
                if self.phase_elapsed_ms >= TWINKLE_DELAY_MS {
                    self.spawn(buffer, rng);
                    self.phase = Phase::FadeIn;
                    self.phase_elapsed_ms = 0;
                    return allow_brightness_control.then_some(0);
                }
                allow_brightness_control.then_some(0)
            }
            Phase::FadeIn => {
                if !allow_brightness_control {
                    return None;
                }
                self.phase_elapsed_ms = self.phase_elapsed_ms.saturating_add(dt_ms);
                if self.phase_elapsed_ms >= TWINKLE_FADE_MS {
                    self.phase = Phase::FadeOut;
                    self.phase_elapsed_ms = 0;
                    Some(255)
                } else {
                    let br = ((self.phase_elapsed_ms as u64 * 255) / TWINKLE_FADE_MS as u64) as u8;
                    Some(br)
                }
            }
            Phase::FadeOut => {
                if !allow_brightness_control {
                    return None;
                }
                self.phase_elapsed_ms = self.phase_elapsed_ms.saturating_add(dt_ms);
                if self.phase_elapsed_ms >= TWINKLE_FADE_MS {
                    self.phase = Phase::Wait;
                    self.phase_elapsed_ms = 0;
                    buffer.fill(Rgb::BLACK);
                    Some(0)
                } else {
                    let br =
                        255 - ((self.phase_elapsed_ms as u64 * 255) / TWINKLE_FADE_MS as u64) as u8;
                    Some(br)
                }
            }
        }
    }
}
