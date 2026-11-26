// Copyright (C) 2026 Jorge Andre Castro
//
// This program is free software: you can redistribute it and/or modify it
// under the terms of the GNU General Public License as published by the
// Free Software Foundation, either version 2 of the License, or (at your option)
// any later version.

//! # embedded-invsqrt-f32
//!
//! Fast `f32` inverse square root (`1 / sqrt(x)`) for `no_std` embedded systems.
//!
//! No dependencies, no `unsafe`, and no FPU required (but optimized when available).
//!
//! ```rust
//! use embedded_invsqrt_f32::inv_sqrt;
//!
//! assert!((inv_sqrt(4.0).unwrap() - 0.5).abs() < 1e-5);
//! assert!((inv_sqrt(1.0).unwrap() - 1.0).abs() < 1e-5);
//! assert!(inv_sqrt(-1.0).is_err());
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Error returned for a negative or zero input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NegativeOrZeroInput;

/// Computes the `f32` inverse square root using an iterative method.
///
/// Uses an initial estimate based on the IEEE 754 magic constant (Fast Inverse
/// Square Root style), followed by Newton-Raphson iterations for high accuracy.
///
/// Returns `Err(NegativeOrZeroInput)` if `x <= 0.0`.
pub fn inv_sqrt(x: f32) -> Result<f32, NegativeOrZeroInput> {
    if x.is_nan() {
        return Ok(f32::NAN);
    }
    if x.is_infinite() {
        return Ok(if x.is_sign_negative() { f32::NAN } else { 0.0 });
    }
    if x <= 0.0 {
        return Err(NegativeOrZeroInput);
    }

    // Magic constant for f32 (Fast Inverse Square Root variant)
    let i = 0x5F37_59DF - (x.to_bits() >> 1);
    let mut y = f32::from_bits(i);

    // Newton-Raphson refinement: y = y * (1.5 - 0.5 * x * y * y)
    // 2 iterations are generally more than enough after the magic constant.
    let xhalf = 0.5 * x;
    y = y * (1.5 - xhalf * y * y);
    y = y * (1.5 - xhalf * y * y);

    Ok(y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_values() {
        let expected = 1.0 / (4.0_f32).sqrt();
        assert!((inv_sqrt(4.0).unwrap() - expected).abs() < 1e-5);

        let expected_two = 1.0 / (2.0_f32).sqrt();
        assert!((inv_sqrt(2.0).unwrap() - expected_two).abs() < 1e-5);
    }

    #[test]
    fn negative_or_zero() {
        assert_eq!(inv_sqrt(0.0), Err(NegativeOrZeroInput));
        assert_eq!(inv_sqrt(-1.0), Err(NegativeOrZeroInput));
    }
}