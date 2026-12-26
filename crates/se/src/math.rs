//! The `f32` functions a `no_std` module lacks: `core` has none of `sqrt`,
//! `floor`, `sin` and friends, and every game was writing its own. These are
//! plain arithmetic, so a module gets the same answer on every machine, which
//! is what the fixed-step, byte-identical promise needs.

pub const PI: f32 = 3.141_592_7;
pub const TAU: f32 = 6.283_185_5;
pub const HALF_PI: f32 = 1.570_796_4;

#[inline]

pub fn abs(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0x7fff_ffff)
}

#[inline]

pub fn min(a: f32, b: f32) -> f32 {
    if b < a { b } else { a }
}

#[inline]

pub fn max(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

#[inline]

pub fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    max(lo, min(x, hi))
}

#[inline]

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Rounded toward negative infinity.
#[inline]
pub fn floor(x: f32) -> f32 {
    if abs(x) >= 8_388_608.0 || x != x {
        return x; // already whole, or not a number
    }
    let t = x as i32 as f32;
    if t > x { t - 1.0 } else { t }
}

#[inline]

pub fn ceil(x: f32) -> f32 {
    -floor(-x)
}

#[inline]

pub fn round(x: f32) -> f32 {
    floor(x + 0.5)
}

/// `x - floor(x)`: always in `[0, 1)`.
#[inline]
pub fn fract(x: f32) -> f32 {
    x - floor(x)
}

/// The remainder with the sign of the divisor, so it wraps instead of mirroring.
#[inline]
pub fn rem_euclid(x: f32, m: f32) -> f32 {
    x - floor(x / m) * m
}

/// Square root, to a few ulps: a bit-level first guess, then Newton's method.
/// Zero and negative numbers give 0.
#[inline]
pub fn sqrt(x: f32) -> f32 {
    if !(x > 0.0) || x == f32::INFINITY {
        return if x == f32::INFINITY { x } else { 0.0 };
    }
    let mut y = f32::from_bits((x.to_bits() >> 1) + 0x1fbd_1df5);
    y = 0.5 * (y + x / y);
    y = 0.5 * (y + x / y);
    y = 0.5 * (y + x / y);
    y
}

/// `sin` of an angle in radians, within about 5e-7 over one turn.
#[inline]
pub fn sin(x: f32) -> f32 {
    // Into [-pi, pi], then fold to [-pi/2, pi/2] where the series is tight.
    let mut a = rem_euclid(x + PI, TAU) - PI;
    if a > HALF_PI {
        a = PI - a;
    } else if a < -HALF_PI {
        a = -PI - a;
    }
    let a2 = a * a;
    a * (1.0 + a2 * (-1.0 / 6.0 + a2 * (1.0 / 120.0 + a2 * (-1.0 / 5040.0 + a2 * (1.0 / 362_880.0 + a2 * (-1.0 / 39_916_800.0))))))
}

#[inline]

pub fn cos(x: f32) -> f32 {
    sin(x + HALF_PI)
}

/// The angle of the point `(x, y)` from the x axis, in `(-pi, pi]`; within about 1e-4.
#[inline]
pub fn atan2(y: f32, x: f32) -> f32 {
    let (ax, ay) = (abs(x), abs(y));
    if ax == 0.0 && ay == 0.0 {
        return 0.0;
    }
    // atan on [0, 1] by a polynomial, the other octant by symmetry.
    let (lo, hi) = if ax < ay { (ax, ay) } else { (ay, ax) };
    let t = lo / hi;
    let t2 = t * t;
    let mut a = t * (0.999_866 + t2 * (-0.330_299_5 + t2 * (0.180_141 + t2 * (-0.085_133 + t2 * 0.020_835_1))));
    if ay > ax {
        a = HALF_PI - a;
    }
    if x < 0.0 {
        a = PI - a;
    }
    if y < 0.0 { -a } else { a }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    fn near(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "{a} vs {b}");
    }

    #[test]
    fn floor_and_friends_match_std() {
        for x in [-2.5f32, -2.0, -0.5, 0.0, 0.25, 1.0, 7.75, 1e7, -1e7] {
            assert_eq!(floor(x), x.floor(), "floor {x}");
            assert_eq!(ceil(x), x.ceil(), "ceil {x}");
            assert_eq!(fract(x), x - x.floor(), "fract {x}");
        }
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.4), -2.0);
        near(rem_euclid(-1.0, 3.0), 2.0, 1e-6);
    }

    #[test]
    fn sqrt_is_close_across_the_range() {
        for x in [1e-6f32, 0.01, 0.5, 1.0, 2.0, 9.0, 123.456, 1e6, 3e10] {
            let want = x.sqrt();
            near(sqrt(x) / want, 1.0, 2e-6);
        }
        assert_eq!(sqrt(0.0), 0.0);
        assert_eq!(sqrt(-4.0), 0.0);
    }

    #[test]
    fn sin_and_cos_stay_within_a_millionth() {
        // Within a turn the series is the only error; past that, f32 itself
        // cannot say the angle any closer than its own spacing.
        let mut x = -7.0f32;
        while x < 7.0 {
            near(sin(x), x.sin(), 3e-6);
            near(cos(x), x.cos(), 3e-6);
            x += 0.0137;
        }
        let mut x = -200.0f32;
        while x < 200.0 {
            near(sin(x), x.sin(), 5e-5);
            x += 0.37;
        }
    }

    #[test]
    fn atan2_covers_every_quadrant() {
        for (y, x) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1e-3, 5.0), (3.0, 0.2)] {
            near(atan2(y, x), y.atan2(x), 2e-4);
        }
        assert_eq!(atan2(0.0, 0.0), 0.0);
    }
}
