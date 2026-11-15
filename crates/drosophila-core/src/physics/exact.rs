//! Sine and cosine from IEEE addition, multiplication and rounding only.
//!
//! The platform's `sin` and `cos` may differ in the last bit from one system
//! library to the next, and a rotation that differs by one bit is a different
//! run. These give the same bits everywhere, because they use only operations
//! that IEEE 754 specifies exactly. They are not correctly rounded: the error
//! is about one unit in the last place, which is the same everywhere.
//!
//! The method is the usual one: take the angle to within a quarter turn of
//! zero by subtracting a whole number of quarter turns, with pi/2 held in two
//! parts so that the subtraction loses nothing, then a polynomial for each of
//! sine and cosine. The polynomials' coefficients are those of the freely
//! distributable fdlibm (Sun Microsystems, 1993). Good for angles up to about
//! a hundred thousand radians, which is far more than a joint or a turn of a
//! body in one step.

const TWO_OVER_PI: f64 = std::f64::consts::FRAC_2_PI;
/// The first 33 bits of pi/2, and the rest.
const HALF_PI_HEAD: f64 = 1.570_796_326_734_125_6;
const HALF_PI_TAIL: f64 = 6.077_100_506_506_192e-11;

const S1: f64 = -1.666_666_666_666_663_2e-1;
const S2: f64 = 8.333_333_333_322_49e-3;
const S3: f64 = -1.984_126_982_985_795e-4;
const S4: f64 = 2.755_731_370_707_006_8e-6;
const S5: f64 = -2.505_076_025_340_686_3e-8;
const S6: f64 = 1.589_690_995_211_55e-10;

const C1: f64 = 4.166_666_666_666_66e-2;
const C2: f64 = -1.388_888_888_887_411e-3;
const C3: f64 = 2.480_158_728_947_673e-5;
const C4: f64 = -2.755_731_435_139_066_3e-7;
const C5: f64 = 2.087_572_321_298_175e-9;
const C6: f64 = -1.135_964_755_778_819_5e-11;

/// Sine of an angle within a quarter turn of zero.
fn sine(r: f64) -> f64 {
    let z = r * r;
    r + r * z * (S1 + z * (S2 + z * (S3 + z * (S4 + z * (S5 + z * S6)))))
}

/// Cosine of an angle within a quarter turn of zero.
fn cosine(r: f64) -> f64 {
    let z = r * r;
    1.0 - 0.5 * z + z * z * (C1 + z * (C2 + z * (C3 + z * (C4 + z * (C5 + z * C6)))))
}

/// The sine and the cosine of an angle in radians.
pub fn sin_cos(x: f64) -> (f64, f64) {
    let turns = (x * TWO_OVER_PI).round();
    let r = (x - turns * HALF_PI_HEAD) - turns * HALF_PI_TAIL;
    let (s, c) = (sine(r), cosine(r));
    // Which quarter the angle fell in.
    match (turns as i64).rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

#[cfg(test)]
mod tests {
    use super::sin_cos;

    #[test]
    fn they_agree_with_the_platform_to_the_last_place_or_two() {
        let mut worst = 0.0_f64;
        for step in -40_000..=40_000 {
            let x = f64::from(step) * 0.000_731;
            let (s, c) = sin_cos(x);
            worst = worst.max((s - x.sin()).abs()).max((c - x.cos()).abs());
            assert!((s * s + c * c - 1.0).abs() < 4e-16, "{x}");
        }
        assert!(worst < 4e-16, "{worst}");
        // Far from zero they are still good to a part in a million million.
        for x in [1.0e3, -7.5e3, 9.9e4] {
            let (s, c) = sin_cos(x);
            assert!(
                (s - x.sin()).abs() < 1e-11 && (c - x.cos()).abs() < 1e-11,
                "{x}"
            );
        }
    }

    #[test]
    fn the_exact_cases_are_exact() {
        assert_eq!(sin_cos(0.0), (0.0, 1.0));
        let (s, c) = sin_cos(-0.25);
        let (t, d) = sin_cos(0.25);
        assert_eq!((s, c), (-t, d));
    }
}
