//! Bare-metal ESP32 runner blueprint using `shelf-lighting-core`.
//!
//! No FreeRTOS, no `configMINIMAL_STACK_SIZE` overflow, no broken SNTP/MQTT stubs,
//! no `vTaskDelay(0)` watchdog starvation — just deterministic SPI + DMA LEDs.
//!
//! To compile and flash on real ESP32 hardware:
//! 1. `cargo install espup espflash`
//! 2. `espup install && source ~/export-esp.sh`
//! 3. Uncomment `esp-hal` dependencies in `esp32/Cargo.toml`
//! 4. `cargo run --release --target xtensa-esp32-none-elf`

#![no_std]
#![no_main]

use shelf_lighting_core::color::ColorOrder;
use shelf_lighting_core::engine::{ActiveEffect, Engine, EngineConfig};
use shelf_lighting_core::spi::{encode_ws2812_spi, RESET_BYTES, SPI_BYTES_PER_PIXEL};
use shelf_lighting_core::{Rgb, XorShift32};

pub const LED_COUNT: usize = 200;
pub const COLOR_ORDER: ColorOrder = ColorOrder::Grb;
pub const SPI_BUF_LEN: usize = LED_COUNT * SPI_BYTES_PER_PIXEL + RESET_BYTES;

/// Shared main loop skeleton; pass your platform SPI writer, hardware seed, and sleep fn.
pub fn run_forever(
    seed: u32,
    mut write_spi: impl FnMut(&[u8]),
    mut delay_ms: impl FnMut(u32),
) -> ! {
    let mut rng = XorShift32::new(seed);
    let mut engine = Engine::<LED_COUNT>::new(EngineConfig::default(), ActiveEffect::Chase);
    let mut pixels = [Rgb::BLACK; LED_COUNT];
    let mut spi_buf = [0u8; SPI_BUF_LEN];

    let mut dt_ms = 33u32;
    loop {
        dt_ms = engine.tick(&mut rng, dt_ms);
        engine.render(&mut pixels);

        let len = encode_ws2812_spi(&pixels, COLOR_ORDER, &mut spi_buf);
        write_spi(&spi_buf[..len]);

        // Real sleep — never starves IDLE/watchdog like `vTaskDelay(0)` did!
        delay_ms(dt_ms);
    }
}
