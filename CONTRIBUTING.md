# Contributing to ShelfLighting

Thank you for your interest in contributing to mission-critical shelf illumination firmware.

## Engineering Standards

All contributions targeting `shelf-lighting-core` **must** adhere to the following non-negotiable invariants:

1. **Strict `#![no_std]` & Zero Heap Allocation**: `core/` must compile with `--no-default-features` and must never link `alloc` or invoke dynamic memory allocation.
2. **No `unsafe` Blocks**: All indexing, arithmetic, and wire encoding must remain 100% safe Rust.
3. **Zero Integer Overflow / Wraparound**: Pixel indices must use `usize`. Brightness/dither arithmetic must use checked or saturating operations (`checked_div`, `saturating_add`, `saturating_sub`).
4. **No Blocking Delays in Core Logic**: Effects must be modeled as pure finite-state machines stepped by `dt_ms: u32`. Never introduce busy-loops or `vTaskDelay(0)` equivalents.
5. **Unbiased Randomness**: Bounded random draws must use `Rng::gen_range_inclusive` (rejection sampling), never raw `%` modulo reduction.
6. **License Hygiene**: Any algorithm adapted from third-party libraries (e.g., FastLED) must include full attribution in `THIRD_PARTY_NOTICES.md` and pass `cargo deny check`.

## Pre-PR Verification Checklist

```bash
cargo fmt --all -- --check
cargo check -p shelf-lighting-core --no-default-features
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p host-sim -- --frames 5
```

Every bug fix must be accompanied by a deterministic regression test in `core/tests/regression_tests.rs`.
