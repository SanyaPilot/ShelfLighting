use shelf_lighting_core::color::{scale8, scale8_video, ColorOrder, Hsv, Rgb};
use shelf_lighting_core::dither::Dither;
use shelf_lighting_core::effects::twinkle::TWINKLE_FADE_MS;
use shelf_lighting_core::effects::Effect;
use shelf_lighting_core::engine::{ActiveEffect, Engine, EngineConfig};
use shelf_lighting_core::rng::{Rng, XorShift32};
use shelf_lighting_core::spi::{encode_ws2812_spi, RESET_BYTES, SPI_BYTES_PER_PIXEL};

#[test]
fn dither_does_not_overflow_at_brightness_one() {
    // Original C code computed `(uint8_t)((256 / 1) + 1)` which wrapped 257 -> 1,
    // killing dithering completely at brightness == 1.
    let mut d0 = Dither::new([1, 1, 1], 0);
    let mut d1 = Dither::new([1, 1, 1], 1);

    let px = Rgb::new(10, 10, 10);
    let out0 = d0.next_pixel(px);
    let out1 = d1.next_pixel(px);

    // At least one phase must add significant non-zero dithering noise (> 100), not 0!
    assert!(
        out0.r > 100 || out1.r > 100,
        "expected strong dithering at scale=1, got out0={out0:?} out1={out1:?}"
    );
    // True black must stay black even with maximum dithering noise.
    assert_eq!(d0.apply(Rgb::BLACK), Rgb::BLACK);
    assert_eq!(d1.apply(Rgb::BLACK), Rgb::BLACK);
}

#[test]
fn strip_over_255_leds_works_without_infinite_loop() {
    const N: usize = 300; // Standard 5m 60LED/m strip that hangs the C version forever
    let mut rng = XorShift32::new(42);
    let mut engine = Engine::<N>::new(EngineConfig::default(), ActiveEffect::Rainbow);
    let mut out = [Rgb::BLACK; N];

    let delay = engine.tick(&mut rng, 33);
    assert!(delay > 0);
    engine.render(&mut out);

    // Every pixel should be lit and indices beyond 255 should be populated.
    assert!(out[299] != Rgb::BLACK);
    assert!(out[0] != out[299]);
}

#[test]
fn tiny_and_zero_length_strips_never_panic_or_underflow() {
    let mut rng = XorShift32::new(7);

    let mut e0 = Engine::<0>::new(EngineConfig::default(), ActiveEffect::Twinkle);
    let mut out0 = [];
    for _ in 0..10 {
        e0.tick(&mut rng, 200);
        e0.render(&mut out0);
    }

    let mut e3 = Engine::<3>::new(EngineConfig::default(), ActiveEffect::Twinkle);
    let mut out3 = [Rgb::BLACK; 3];
    for _ in 0..100 {
        e3.tick(&mut rng, 50);
        e3.render(&mut out3);
    }
    assert!(
        e3.framebuffer().iter().any(|&p| !p.is_black())
            || e3.active_effect() == ActiveEffect::Twinkle
    );
}

#[test]
fn long_fade_time_never_deadlocks_switch_state_machine() {
    // Original C code computed `br_step = 127 / (10000 / 33) = 0` -> infinite hang!
    let cfg = EngineConfig {
        switch_interval_ms: 100,
        switch_fade_ms: 10_000,
        switch_blank_ms: 500,
    };
    let mut rng = XorShift32::new(123);
    let mut engine = Engine::<32>::new(cfg, ActiveEffect::Rainbow);

    for _ in 0..1000 {
        engine.tick(&mut rng, 33);
        if engine.active_effect() == ActiveEffect::Chase {
            return;
        }
    }
    panic!("effect switch hung during 10s fade from Rainbow");
}

#[test]
fn blank_frame_is_cleared_before_rendering() {
    let cfg = EngineConfig {
        switch_interval_ms: 10,
        switch_fade_ms: 0,
        switch_blank_ms: 500,
    };
    let mut rng = XorShift32::new(99);
    let mut engine = Engine::<16>::new(cfg, ActiveEffect::Rainbow);
    let mut out = [Rgb::BLACK; 16];

    engine.tick(&mut rng, 20);
    assert_eq!(engine.active_effect(), ActiveEffect::Chase);
    assert!(engine.framebuffer().iter().all(|p| p.is_black()));

    engine.render(&mut out);
    assert!(out.iter().all(|p| p.is_black()));
}

#[test]
fn twinkle_skips_redundant_delay_after_engine_blank() {
    let cfg = EngineConfig {
        switch_interval_ms: 100,
        switch_fade_ms: 0,
        switch_blank_ms: 500,
    };
    let mut rng = XorShift32::new(1337);
    let mut engine = Engine::<64>::new(cfg, ActiveEffect::Chase);

    // Trigger switch Chase -> Twinkle (enters Blank)
    engine.tick(&mut rng, 120);
    assert_eq!(engine.active_effect(), ActiveEffect::Twinkle);

    // Finish Blank period (500 ms)
    engine.tick(&mut rng, 500);

    // Immediately on the next frame, Twinkle should already spawn stars (no second 1s wait).
    engine.tick(&mut rng, 16);
    assert_eq!(engine.active_effect(), ActiveEffect::Twinkle);
    assert!(
        engine.framebuffer().iter().any(|p| !p.is_black()),
        "twinkle should have spawned immediately after engine blank delay"
    );

    // Advance halfway into fade-in (need longer switch_interval_ms for that check)
    let mut tw = shelf_lighting_core::Twinkle::new();
    let mut buf = [Rgb::BLACK; 64];
    tw.reset();
    let _ = tw.update(&mut buf, &mut rng, 16, true);
    let mid_br = tw.update(&mut buf, &mut rng, TWINKLE_FADE_MS / 2, true);
    assert!(matches!(mid_br, Some(100..=160)), "got {mid_br:?}");
}

#[test]
fn chase_does_not_corrupt_engine_dither_frame() {
    let mut rng = XorShift32::new(55);
    let mut engine = Engine::<32>::new(EngineConfig::default(), ActiveEffect::Chase);
    let mut out = [Rgb::BLACK; 32];

    for i in 1..=10 {
        engine.tick(&mut rng, 33);
        engine.render(&mut out);
        assert_eq!(engine.dither_frame(), i);
    }
}

#[test]
fn rng_zero_seed_and_bounds_work() {
    let mut rng = XorShift32::new(0);
    let mut seen = [false; 5];
    for _ in 0..200 {
        let v = rng.gen_range_inclusive(10, 14);
        assert!((10..=14).contains(&v));
        seen[(v - 10) as usize] = true;
    }
    assert!(seen.iter().all(|&x| x));
    assert_eq!(rng.gen_range_inclusive(7, 7), 7);
    assert_eq!(rng.gen_range_inclusive(9, 4), 9);
}

#[test]
fn hsv_and_scale_helpers_match_expected_values() {
    assert_eq!(scale8(255, 255), 255);
    assert_eq!(scale8(255, 0), 0);
    assert_eq!(scale8_video(1, 1), 1);
    assert_eq!(scale8_video(0, 255), 0);

    assert_eq!(
        Hsv::new(0, 0, 255).to_rgb_rainbow(),
        Rgb::new(255, 255, 255)
    );
    assert_eq!(Hsv::new(120, 255, 0).to_rgb_rainbow(), Rgb::BLACK);
    assert_eq!(Hsv::new(0, 255, 255).to_rgb_rainbow(), Rgb::new(255, 0, 0));
}

#[test]
fn spi_encoder_encodes_grb_and_reset_latch() {
    let pixels = [Rgb::new(0x00, 0xFF, 0x00)]; // Pure green -> wire GRB = [0xFF, 0x00, 0x00]
    let mut buf = [0xAAu8; SPI_BYTES_PER_PIXEL + RESET_BYTES];
    let written = encode_ws2812_spi(&pixels, ColorOrder::Grb, &mut buf);

    assert_eq!(written, SPI_BYTES_PER_PIXEL + RESET_BYTES);
    assert_eq!(&buf[0..4], &[0b1110_1110; 4]); // G = 0xFF
    assert_eq!(&buf[4..8], &[0b1000_1000; 4]); // R = 0x00
    assert_eq!(&buf[8..12], &[0b1000_1000; 4]); // B = 0x00
    assert!(buf[SPI_BYTES_PER_PIXEL..].iter().all(|&b| b == 0));
}
