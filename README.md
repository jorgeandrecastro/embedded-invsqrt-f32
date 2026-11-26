Markdown

# embedded-invsqrt-f32

[![Crates.io](https://img.shields.io/crates/v/embedded-invsqrt-f32)](https://crates.io/crates/embedded-invsqrt-f32)
[![Downloads](https://img.shields.io/crates/d/embedded-invsqrt-f32)](https://crates.io/crates/embedded-invsqrt-f32)
[![Documentation](https://docs.rs/embedded-invsqrt-f32/badge.svg)](https://docs.rs/embedded-invsqrt-f32)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)
Fast `f32` inverse square root approximation (`1 / sqrt(x)`) in a `no_std` context, optimized for embedded systems.

## Version 0.1.0

- Robust handling of `NaN` and `Infinity`
- Enhanced safety with `#![forbid(unsafe_code)]`
- Performance optimization via `opt-level = 3`

## Highlights

- Zero dependencies: no dependency on `libm`, `micromath`, or a C library.
- Maximum safety: code without `unsafe` and explicit handling with `Result`.
- High portability:
  - Targets without an FPU (Cortex-M0+, RISC-V): deterministic software implementation.
  - Targets with an FPU (Cortex-M4F, M33, M7): native use of floating-point units.
- High accuracy: Newton-Raphson refinement to reduce relative error.

## Installation

Add the dependency to your `Cargo.toml`:

```toml
[dependencies]
embedded-invsqrt-f32 = "0.1"
```

## Usage example

```rust
use embedded_invsqrt_f32::inv_sqrt;

if let Ok(result) = inv_sqrt(4.0) {
    // expected result: 0.5
    println!("{:?}", result);
}

match inv_sqrt(-1.0) {
    Ok(val) => {
        println!("value: {}", val);
    }
    Err(e) => {
        eprintln!("error: {}", e);
    }
}
```

## Algorithm

The implementation is based on a variant of the Fast Inverse Square Root method, followed by Newton-Raphson iterations.

1. Initial estimate: direct manipulation of IEEE 754 bits using a magic constant.
2. Refinement: 2 iterations of the formula `y = y * (1.5 - 0.5 * x * y * y)`.
3. Result: a very fast approximation with sufficient precision for `f32` in embedded environments.


## 🛡️ License

Licensed under either of:

    MIT license (http://opensource.org/licenses/MIT)

    Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🦅 About

Developed by Jorge Andre Castro.