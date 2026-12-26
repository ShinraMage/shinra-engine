//! Vectors as the plain arrays the contract's `vec2` and `vec3` already are, so
//! a column field passes straight in and out with no wrapper.

use crate::math::{max, sqrt};

pub type V2 = [f32; 2];
pub type V3 = [f32; 3];

#[inline]

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]

pub fn scale(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

#[inline]

pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[inline]

pub fn len(a: V3) -> f32 {
    sqrt(dot(a, a))
}

/// Unit length; the zero vector stays zero rather than becoming NaN.
#[inline]
pub fn norm(a: V3) -> V3 {
    let l = len(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { a }
}

#[inline]

pub fn lerp(a: V3, b: V3, t: f32) -> V3 {
    add(a, scale(sub(b, a), t))
}

#[inline]

pub fn len2(a: V2) -> f32 {
    sqrt(a[0] * a[0] + a[1] * a[1])
}

#[inline]

pub fn dist2(a: V2, b: V2) -> f32 {
    len2([a[0] - b[0], a[1] - b[1]])
}

/// Rotate `v` by the unit quaternion `q = [x, y, z, w]`.
#[inline]
pub fn rotate(q: [f32; 4], v: V3) -> V3 {
    let u = [q[0], q[1], q[2]];
    let t = scale(cross(u, v), 2.0);
    add(add(v, scale(t, q[3])), cross(u, t))
}

/// `max` of the three parts, for sizing a box.
#[inline]
pub fn max_part(a: V3) -> f32 {
    max(a[0], max(a[1], a[2]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_dot_norm() {
        assert_eq!(cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
        assert_eq!(dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]), 32.0);
        assert!((len(norm([3.0, 0.0, 4.0])) - 1.0).abs() < 1e-6);
        assert_eq!(norm([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn a_quarter_turn_about_z() {
        let h = crate::math::sqrt(0.5);
        let r = rotate([0.0, 0.0, h, h], [1.0, 0.0, 0.0]);
        assert!((r[0]).abs() < 1e-5 && (r[1] - 1.0).abs() < 1e-5 && r[2].abs() < 1e-5, "{r:?}");
    }
}
