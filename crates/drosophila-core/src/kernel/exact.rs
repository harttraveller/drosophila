//! `exp` from IEEE addition, multiplication and division only.
//!
//! The kernel's coefficients are powers of `e`. The platform's `exp` may differ in
//! the last bit from one system library to the next, and one bit in a coefficient
//! is enough to move a spike. This one gives the same bits everywhere, because the
//! four basic operations are exactly specified by IEEE 754 and it uses nothing else.
//!
//! It works in double-double arithmetic (a value held as the unevaluated sum of two
//! `f64`, about 31 significant digits) and rounds once at the end, so the result is
//! the correctly rounded `f64` except where the true value lies within about 1e-30
//! of a rounding boundary.

/// A value held as `hi + lo`, where `lo` is at most half a unit in the last place
/// of `hi`.
#[derive(Clone, Copy)]
struct Wide {
    hi: f64,
    lo: f64,
}

/// `a + b` and the rounding error of that sum, exactly.
fn two_sum(a: f64, b: f64) -> Wide {
    let sum = a + b;
    let b_part = sum - a;
    let error = (a - (sum - b_part)) + (b - b_part);
    Wide { hi: sum, lo: error }
}

/// As [`two_sum`], valid when `a` is at least as large in magnitude as `b`.
fn quick_two_sum(a: f64, b: f64) -> Wide {
    let sum = a + b;
    Wide {
        hi: sum,
        lo: b - (sum - a),
    }
}

/// Splits a value into two halves of at most 26 significant bits each, so that
/// products of halves are exact.
fn split(a: f64) -> (f64, f64) {
    const SPLITTER: f64 = 134_217_729.0; // 2^27 + 1
    let scaled = SPLITTER * a;
    let hi = scaled - (scaled - a);
    (hi, a - hi)
}

/// `a * b` and the rounding error of that product, exactly.
fn two_product(a: f64, b: f64) -> Wide {
    let product = a * b;
    let (a_hi, a_lo) = split(a);
    let (b_hi, b_lo) = split(b);
    let error = ((a_hi * b_hi - product) + a_hi * b_lo + a_lo * b_hi) + a_lo * b_lo;
    Wide {
        hi: product,
        lo: error,
    }
}

impl Wide {
    const ONE: Self = Self { hi: 1.0, lo: 0.0 };
    /// The natural logarithm of 2: the nearest `f64`, and what that leaves out.
    const LN_2: Self = Self {
        hi: std::f64::consts::LN_2,
        lo: f64::from_bits(0x3C7A_BC9E_3B39_803F), // 2.3190468138462996e-17
    };

    fn add(self, other: Self) -> Self {
        let sum = two_sum(self.hi, other.hi);
        quick_two_sum(sum.hi, sum.lo + self.lo + other.lo)
    }

    fn times(self, other: Self) -> Self {
        let product = two_product(self.hi, other.hi);
        quick_two_sum(
            product.hi,
            product.lo + (self.hi * other.lo + self.lo * other.hi),
        )
    }

    fn times_f64(self, factor: f64) -> Self {
        let product = two_product(self.hi, factor);
        quick_two_sum(product.hi, product.lo + self.lo * factor)
    }

    fn divided_by(self, divisor: f64) -> Self {
        let first = self.hi / divisor;
        let product = two_product(first, divisor);
        let rest = self.add(Self {
            hi: -product.hi,
            lo: -product.lo,
        });
        quick_two_sum(first, (rest.hi + rest.lo) / divisor)
    }
}

/// `e` to the power `x`.
///
/// Between -700 and 700 the result is correctly rounded in all but astronomically
/// rare cases. Outside that range it is accurate to a few units in the last place,
/// overflowing to infinity and underflowing to zero as `exp` does.
pub fn exp(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x > 700.0 {
        return if x > 710.0 {
            f64::INFINITY
        } else {
            exp(x - 350.0) * exp(350.0)
        };
    }
    if x < -700.0 {
        return if x < -746.0 {
            0.0
        } else {
            exp(x + 350.0) * exp(-350.0)
        };
    }

    // x = k ln 2 + r with |r| <= (ln 2) / 2, so e^x = 2^k e^r.
    let k = (x / Wide::LN_2.hi).round();
    let r = Wide { hi: x, lo: 0.0 }.add(Wide::LN_2.times_f64(-k));
    // e^r = (e^(r / 256))^256. The series for the inner power converges fast.
    let small = r.times_f64(1.0 / 256.0);
    let mut term = Wide::ONE;
    let mut sum = Wide::ONE;
    for n in 1..=14 {
        term = term.times(small).divided_by(f64::from(n));
        sum = sum.add(term);
    }
    for _ in 0..8 {
        sum = sum.times(sum);
    }
    // `sum.hi` is already the nearest f64 to `hi + lo`. 2^k is exact, and with
    // |x| <= 700 the product stays in the normal range, so the scaling is exact.
    let two_to_k = f64::from_bits(((1023 + k as i64) as u64) << 52);
    sum.hi * two_to_k
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Arguments and the correctly rounded value of `exp`, as bit patterns, computed
    /// with 60-digit arithmetic (mpmath). The first two are the Shiu model's
    /// per-step decay factors at a 0.1 ms step.
    const REFERENCE: [(f64, u64); 12] = include!("exact_reference.in");

    #[test]
    fn matches_correctly_rounded_references() {
        for (x, bits) in REFERENCE {
            assert_eq!(exp(x).to_bits(), bits, "exp({x})");
        }
    }

    #[test]
    fn stays_within_one_unit_of_the_platform_exp() {
        let mut x = -700.0;
        let mut worst = 0u64;
        while x < 700.0 {
            let (ours, theirs) = (exp(x).to_bits(), x.exp().to_bits());
            worst = worst.max(ours.abs_diff(theirs));
            x += 0.371_193;
        }
        assert!(worst <= 1, "differs by {worst} units in the last place");
    }

    #[test]
    fn handles_the_ends_of_the_range() {
        assert_eq!(exp(0.0), 1.0);
        assert_eq!(exp(-0.0), 1.0);
        assert_eq!(exp(800.0), f64::INFINITY);
        assert_eq!(exp(-800.0), 0.0);
        assert!(exp(f64::NAN).is_nan());
        assert!((exp(705.0) / 705.0f64.exp() - 1.0).abs() < 1e-14);
        assert!((exp(-720.0) / (-720.0f64).exp() - 1.0).abs() < 1e-12);
        assert_eq!(exp(1.0), std::f64::consts::E);
    }
}
