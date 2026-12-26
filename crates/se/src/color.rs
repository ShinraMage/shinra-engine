//! Colour helpers. Hue is in degrees; the result is linear-looking RGB in `[0, 1]`
//! as the shaders take it.

use crate::math::{abs, clamp, rem_euclid};

/// Hue (degrees, wraps), saturation and lightness in `[0, 1]`.
#[inline]
pub fn hsl(h: f32, s: f32, l: f32) -> [f32; 3] {
    let h = rem_euclid(h, 360.0);
    let s = clamp(s, 0.0, 1.0);
    let l = clamp(l, 0.0, 1.0);
    let a = s * if l < 0.5 { l } else { 1.0 - l };
    let channel = |n: f32| {
        let k = rem_euclid(n + h / 30.0, 12.0);
        let m = if k - 3.0 < 9.0 - k { k - 3.0 } else { 9.0 - k };
        l - a * clamp(m, -1.0, 1.0)
    };
    [channel(0.0), channel(8.0), channel(4.0)]
}

/// Brightness of a colour, for choosing between a light and a dark ink.
#[inline]
pub fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

#[inline]

pub fn same(a: [f32; 3], b: [f32; 3], eps: f32) -> bool {
    abs(a[0] - b[0]) <= eps && abs(a[1] - b[1]) <= eps && abs(a[2] - b[2]) <= eps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_primaries() {
        assert!(same(hsl(0.0, 1.0, 0.5), [1.0, 0.0, 0.0], 1e-5));
        assert!(same(hsl(120.0, 1.0, 0.5), [0.0, 1.0, 0.0], 1e-5));
        assert!(same(hsl(240.0, 1.0, 0.5), [0.0, 0.0, 1.0], 1e-5));
        assert!(same(hsl(360.0, 1.0, 0.5), hsl(0.0, 1.0, 0.5), 1e-5));
        assert!(same(hsl(77.0, 0.0, 0.25), [0.25, 0.25, 0.25], 1e-5));
    }
}
