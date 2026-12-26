//! Easing curves on `t` in `[0, 1]`, each going 0 to 1.

use crate::math::clamp;

#[inline]

pub fn smoothstep(t: f32) -> f32 {
    let t = clamp(t, 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]

pub fn in_quad(t: f32) -> f32 {
    let t = clamp(t, 0.0, 1.0);
    t * t
}

#[inline]

pub fn out_quad(t: f32) -> f32 {
    let t = clamp(t, 0.0, 1.0);
    t * (2.0 - t)
}

#[inline]

pub fn in_out_cubic(t: f32) -> f32 {
    let t = clamp(t, 0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        let u = -2.0 * t + 2.0;
        1.0 - u * u * u / 2.0
    }
}

/// A rise that overshoots and settles; the feel of a spring.
#[inline]
pub fn out_back(t: f32) -> f32 {
    let t = clamp(t, 0.0, 1.0) - 1.0;
    1.0 + t * t * (2.701_58 * t + 1.701_58)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_curve_runs_from_zero_to_one() {
        for f in [smoothstep, in_quad, out_quad, in_out_cubic, out_back] {
            assert!(f(0.0).abs() < 1e-6 && (f(1.0) - 1.0).abs() < 1e-5);
            assert_eq!(f(-3.0), f(0.0));
            assert_eq!(f(9.0), f(1.0));
        }
    }
}
