use crate::color::{Hsv, Rgb};
use crate::effects::{Effect, EffectSpec};
use crate::rng::Rng;

pub const CHASE_TARGET_FPS: u32 = 30;
pub const CHASE_FRAME_MS: u32 = 1000 / CHASE_TARGET_FPS;
pub const CHASE_SPAWN_DELTA: u32 = 20;
pub const CHASE_TRAIL_SCALE: u8 = 127;

/// Shooting sparks with fading trails moving from the end of the strip toward index 0.
/// Owns its own spawn counter (does NOT corrupt the engine's dithering `frame_counter`).
#[derive(Clone, Debug, Default)]
pub struct Chase {
    frames_since_spawn: u32,
    spawn_delay_frames: u32,
}

impl Chase {
    pub const fn new() -> Self {
        Self {
            frames_since_spawn: 0,
            spawn_delay_frames: 0,
        }
    }
}

impl Effect for Chase {
    fn spec(&self) -> EffectSpec {
        EffectSpec {
            frame_delay_ms: CHASE_FRAME_MS,
            max_brightness: 255,
            use_fade_in: false,
            use_dither: false,
        }
    }

    fn reset(&mut self) {
        self.frames_since_spawn = 0;
        self.spawn_delay_frames = 0;
    }

    fn update(
        &mut self,
        buffer: &mut [Rgb],
        rng: &mut dyn Rng,
        _dt_ms: u32,
        _allow_brightness_control: bool,
    ) -> Option<u8> {
        let (last, head) = buffer.split_last_mut()?;

        if self.frames_since_spawn >= self.spawn_delay_frames {
            *last = Hsv::new(rng.gen_u8(), 255, 255).to_rgb_rainbow();
            self.frames_since_spawn = 0;
            self.spawn_delay_frames = rng.gen_range_inclusive(
                CHASE_TARGET_FPS.saturating_sub(CHASE_SPAWN_DELTA),
                CHASE_TARGET_FPS + CHASE_SPAWN_DELTA,
            );
        } else {
            self.frames_since_spawn = self.frames_since_spawn.saturating_add(1);
        }

        // Shift lit pixels left into black gaps and fade existing trails.
        for i in 0..head.len() {
            let next = if i + 1 < head.len() {
                head[i + 1]
            } else {
                *last
            };
            if head[i].is_black() {
                head[i] = next;
            } else {
                head[i] = head[i].scale(CHASE_TRAIL_SCALE);
            }
        }
        *last = last.scale(CHASE_TRAIL_SCALE);

        None
    }
}
