//! The floating-point type a fly's state is held in: `f32` or `f64`.
//!
//! The kernel is written once over this trait. `f32` is what runs; `f64` exists to
//! compare with the reference implementations bit for bit and to measure what the
//! narrower type costs in fidelity.

use std::fmt::Debug;
use std::ops::{Add, AddAssign, Mul, Sub};

mod sealed {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// `f32` or `f64`.
pub trait Real:
    sealed::Sealed
    + Copy
    + Debug
    + PartialOrd
    + Send
    + Sync
    + 'static
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + AddAssign
{
    const ZERO: Self;
    const ONE: Self;
    /// `f32` or `f64`, for messages and file headers.
    const NAME: &'static str;
    /// The size of one value in bytes.
    const BYTES: usize;

    /// The nearest value of this type.
    fn from_f64(value: f64) -> Self;
    fn to_f64(self) -> f64;
    /// Exact for `f64`; exact for `f32` up to 16,777,216 in magnitude.
    fn from_i32(value: i32) -> Self;
    /// The bit pattern, widened to 64 bits.
    fn bits(self) -> u64;
    /// The value with this bit pattern, as written by [`Real::bits`].
    fn from_bits(bits: u64) -> Self;
}

impl Real for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const NAME: &'static str = "f32";
    const BYTES: usize = 4;

    fn from_f64(value: f64) -> Self {
        value as f32
    }

    fn to_f64(self) -> f64 {
        f64::from(self)
    }

    fn from_i32(value: i32) -> Self {
        value as f32
    }

    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }

    fn from_bits(bits: u64) -> Self {
        f32::from_bits(bits as u32)
    }
}

impl Real for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const NAME: &'static str = "f64";
    const BYTES: usize = 8;

    fn from_f64(value: f64) -> Self {
        value
    }

    fn to_f64(self) -> f64 {
        self
    }

    fn from_i32(value: i32) -> Self {
        f64::from(value)
    }

    fn bits(self) -> u64 {
        self.to_bits()
    }

    fn from_bits(bits: u64) -> Self {
        f64::from_bits(bits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip<R: Real>(value: f64) {
        let real = R::from_f64(value);
        assert_eq!(R::from_bits(real.bits()).bits(), real.bits());
    }

    #[test]
    fn bit_patterns_round_trip() {
        for value in [0.0, -0.0, 1.5, -52.0, 1e-40, f64::INFINITY] {
            round_trip::<f32>(value);
            round_trip::<f64>(value);
        }
        assert_eq!(<f32 as Real>::from_i32(-7), -7.0);
        assert_eq!(<f64 as Real>::from_i32(2_000_000_000), 2e9);
        assert_eq!((f32::NAME, f64::NAME), ("f32", "f64"));
    }
}
