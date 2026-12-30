# Security Policy

## Supported Versions

Only the `#![no_std]` Rust architecture (`shelf-lighting-core`) is supported for security and memory-safety guarantees. The legacy ESP-IDF C prototype (`master`) contains known out-of-bounds, integer-overflow, watchdog-starvation, and heap-corruption vulnerabilities (`main/mqtt.c`, `main/led_thread.c`) and is considered **End-of-Life**.

| Version | Supported |
| :--- | :---: |
| `0.1.x` (`#![no_std]` Rust) | :white_check_mark: |
| Legacy ESP-IDF C (`master`) | :x: |

## Reporting a Vulnerability

**Please do not disclose 0-day vulnerabilities affecting shelf illumination publicly before a coordinated patch is released.**

Potential high-severity classes of concern include:
* Unauthenticated LAN-adjacent chroma manipulation (e.g., unauthorized hue shifts from `Rainbow` to `Chase` via unencrypted/unverified MQTT).
* Denial-of-Illumination (DoI) via Task Watchdog starvation or `uint8_t` loop wraparound on strips exceeding 255 LEDs.
* Predictable star placement (`Twinkle`) caused by zero-entropy PRNG seeding when RF/SAR ADC noise is disabled.

Please report findings via GitHub Security Advisories with:
1. Affected crate (`shelf-lighting-core`, `host-sim`, or `esp32`) and commit SHA.
2. Minimal reproducible `Engine<N>` state vector or packet capture.
3. Proposed CVSS v3.1 vector string.

We aim to acknowledge reports within 48 hours and publish a patched crate release within 7 days.
