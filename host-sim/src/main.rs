use std::env;
use std::io::{self, Write};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use shelf_lighting_core::engine::{ActiveEffect, Engine, EngineConfig};
use shelf_lighting_core::{Rgb, XorShift32};

const LED_COUNT: usize = 60;

fn main() {
    let args: Vec<String> = env::args().collect();
    let max_frames: Option<usize> = args
        .windows(2)
        .find(|w| w[0] == "--frames")
        .and_then(|w| w[1].parse().ok());

    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() ^ (d.as_secs() as u32))
        .unwrap_or(0xCAFE_BABE);

    let config = EngineConfig {
        switch_interval_ms: 8_000,
        switch_fade_ms: 1_500,
        switch_blank_ms: 500,
    };

    let mut rng = XorShift32::new(seed);
    let mut engine = Engine::<LED_COUNT>::new(config, ActiveEffect::Chase);
    let mut out = [Rgb::BLACK; LED_COUNT];
    let mut stdout = io::stdout().lock();

    let mut dt_ms = 33u32;
    let mut frame = 0usize;

    loop {
        dt_ms = engine.tick(&mut rng, dt_ms);
        engine.render(&mut out);

        write!(
            stdout,
            "\r[{:?} br={:3}] ",
            engine.active_effect(),
            engine.brightness()
        )
        .ok();
        for px in &out {
            write!(stdout, "\x1b[38;2;{};{};{}m█", px.r, px.g, px.b).ok();
        }
        write!(stdout, "\x1b[0m").ok();
        stdout.flush().ok();

        frame += 1;
        if max_frames.is_some_and(|limit| frame >= limit) {
            writeln!(stdout).ok();
            break;
        }
        thread::sleep(Duration::from_millis(dt_ms as u64));
    }
}
