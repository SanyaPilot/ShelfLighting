# ShelfLighting

Deterministic, `#![no_std]`, zero-allocation Rust firmware architecture for addressable LED strips (WS2812(B) / SK6812 / WS2811) on ESP32.

## Architecture

- **`core/` (`shelf-lighting-core`)** — Pure `#![no_std]`, zero-dependency, zero-heap lighting engine:
  - Const-generic framebuffer `Engine<const N: usize>` supporting any strip length (`N == 0`, `N < 5`, and `N >= 256` without `uint8_t` wrap-around infinite loops).
  - Overflow-safe temporal dithering (`Dither`) that works down to `brightness == 1`.
  - Clean perceptual `Hsv::to_rgb_rainbow`, `scale8`, and `scale8_video` without AVR register hacks (`FORCE_REFERENCE` / `__zero_reg__`).
  - Unbiased rejection-sampled PRNG (`Rng` / `XorShift32`).
  - Isolated per-effect state machines (`Twinkle`, `Rainbow`, `Chase`) with `u64` millisecond transition timing and no blocking busy-loops.
  - Pure `no_std` WS2812/SK6812 SPI DMA wire encoder (`encode_ws2812_spi`).
- **`host-sim/`** — 24-bit ANSI terminal visualizer for rapid host-side verification without flashing hardware.
- **`esp32/`** — Bare-metal ESP32 entrypoint blueprint (`esp-hal` + SPI DMA), free of unused Wi-Fi/SNTP/MQTT overhead and FreeRTOS stack hazards.

## Effects

- **Twinkle** — Non-overlapping fading stars with valid collision tracking and temporal dithering.
- **Rainbow** — Smooth perceptual hue wave across arbitrary strip lengths.
- **Chase** — Shooting sparks with fading trails and an independent spawn counter.

## Host Verification & Preview

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p host-sim
```

## Flashing on ESP32

```bash
cargo install espup espflash
espup install && source ~/export-esp.sh
```

Uncomment `esp-hal` dependencies in `esp32/Cargo.toml` and bind `run_forever()` to your SPI DMA peripheral, hardware TRNG seed, and blocking/async delay.

## License

Licensed under **GNU GPLv3** (see `LICENSE`). Adapted FastLED algorithms are attributed with their original MIT License notice in `THIRD_PARTY_NOTICES.md`.
