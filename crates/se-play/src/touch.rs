//! Touch first: a finger draws, and the game is told what was drawn.
//!
//! One finger, anywhere on the screen, no buttons to find. A stroke is
//! recognised when it ends and reaches the game as `input.gesture`. A game
//! that was written for keys still plays: a tap is also space and enter, and a
//! straight stroke is also that arrow.
//!
//! Positions are in units of the screen's height on both axes, so a drawn
//! shape keeps its shape whatever the screen's proportions.

use se_vm::input as k;

/// How far a finger may wander and still be tapping.
const TAP: f32 = 0.04;
/// A corner is a bend further than this from the straight line, as a fraction
/// of the stroke's own size: shaky hands draw no extra corners.
const CORNER: f32 = 0.12;
/// A `V` or caret has legs at least this steep; shallower is a sagging line.
const STEEP: f32 = 0.5;

type P = [f32; 2];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn len(a: P) -> f32 {
    (a[0] * a[0] + a[1] * a[1]).sqrt()
}

/// Ramer-Douglas-Peucker: the corners of `p`, both ends included.
fn corners(p: &[P], eps: f32, out: &mut Vec<P>) {
    let (a, b) = (p[0], p[p.len() - 1]);
    let ab = sub(b, a);
    let l = len(ab);
    let off = |q: P| {
        let aq = sub(q, a);
        if l < 1e-6 { len(aq) } else { (ab[0] * aq[1] - ab[1] * aq[0]).abs() / l }
    };
    let far = (1..p.len().saturating_sub(1)).max_by(|&i, &j| off(p[i]).total_cmp(&off(p[j])));
    match far {
        Some(i) if off(p[i]) > eps => {
            corners(&p[..=i], eps, out);
            out.pop();
            corners(&p[i..], eps, out);
        }
        _ => out.extend([a, b]),
    }
}

/// Which `GESTURE_*` a finished stroke is.
pub fn recognise(points: &[P]) -> u32 {
    let Some(&start) = points.first() else { return k::GESTURE_NONE };
    if points.iter().all(|&p| len(sub(p, start)) < TAP) {
        return k::GESTURE_TAP;
    }
    let (mut lo, mut hi) = (start, start);
    for p in points {
        lo = [lo[0].min(p[0]), lo[1].min(p[1])];
        hi = [hi[0].max(p[0]), hi[1].max(p[1])];
    }
    let size = len(sub(hi, lo));
    let path: f32 = points.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
    let gap = len(sub(points[points.len() - 1], start));
    if gap < size * 0.3 && path > size * 2.0 {
        return k::GESTURE_CIRCLE;
    }
    let mut c = Vec::new();
    corners(points, size * CORNER, &mut c);
    let legs: Vec<P> = c.windows(2).map(|w| sub(w[1], w[0])).collect();
    let alternates = |axis: usize| legs.windows(2).all(|w| w[0][axis] * w[1][axis] < 0.0);
    let steep = |d: P| d[1].abs() >= d[0].abs() * STEEP;
    match legs[..] {
        [d] if d[0].abs() >= d[1].abs() => {
            if d[0] < 0.0 { k::GESTURE_LEFT } else { k::GESTURE_RIGHT }
        }
        [d] => {
            if d[1] < 0.0 { k::GESTURE_UP } else { k::GESTURE_DOWN }
        }
        // y grows downward: a V goes down and comes back up.
        [a, b] if a[0] * b[0] > 0.0 && !steep(a) && !steep(b) => {
            if a[0] < 0.0 { k::GESTURE_LEFT } else { k::GESTURE_RIGHT }
        }
        [a, b] if a[1] > 0.0 && b[1] < 0.0 && a[0] * b[0] > 0.0 => k::GESTURE_V,
        [a, b] if a[1] < 0.0 && b[1] > 0.0 && a[0] * b[0] > 0.0 => k::GESTURE_CARET,
        [_, _, _] if alternates(0) || alternates(1) => k::GESTURE_ZIGZAG,
        _ => k::GESTURE_NONE,
    }
}

/// The keys a gesture also stands for.
fn keys_for(gesture: u32) -> u32 {
    match gesture {
        k::GESTURE_TAP => k::SPACE | k::ENTER,
        k::GESTURE_LEFT => k::LEFT,
        k::GESTURE_RIGHT => k::RIGHT,
        k::GESTURE_UP => k::UP,
        k::GESTURE_DOWN => k::DOWN,
        _ => 0,
    }
}

/// One finger, followed from draw to draw.
#[derive(Default)]
pub struct Finger {
    stroke: Vec<P>,
    /// Keys the last stroke stood for, to be released on the next draw.
    tapped: u32,
}

impl Finger {
    pub fn reset(&mut self) {
        *self = Finger::default();
    }

    /// The finger is down and here. Call for every position the platform
    /// reports, not once a draw: a corner can fall between two draws.
    pub fn point(&mut self, p: P) {
        if self.stroke.last() != Some(&p) {
            self.stroke.push(p);
        }
    }

    /// Once a draw: if the finger has lifted, fold what it drew into `keys`.
    /// `at` turns a position in height units into the units `mouse-x`/`mouse-y`
    /// use.
    pub fn update(&mut self, down: bool, at: impl Fn(P) -> P, keys: &mut k::Keys) {
        keys.released |= std::mem::take(&mut self.tapped);
        if down || self.stroke.is_empty() {
            return;
        }
        let gesture = recognise(&self.stroke);
        keys.gesture = gesture;
        keys.gesture_at = at(self.stroke[0]);
        self.tapped = keys_for(gesture);
        keys.pressed |= self.tapped;
        keys.down |= self.tapped;
        self.stroke.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hand-drawn line through `at`: many points, a little unsteady.
    fn draw(at: &[P]) -> Vec<P> {
        let mut v = Vec::new();
        for w in at.windows(2) {
            for i in 0..20 {
                let t = i as f32 / 20.0;
                let shake = if i % 2 == 0 { 0.006 } else { -0.006 };
                v.push([w[0][0] + (w[1][0] - w[0][0]) * t + shake, w[0][1] + (w[1][1] - w[0][1]) * t - shake]);
            }
        }
        v.push(at[at.len() - 1]);
        v
    }

    #[test]
    fn strokes_are_recognised() {
        let cases: [(&[P], u32); 10] = [
            (&[[0.5, 0.5], [0.51, 0.5]], k::GESTURE_TAP),
            (&[[1.0, 0.5], [0.4, 0.53]], k::GESTURE_LEFT),
            (&[[0.4, 0.5], [1.0, 0.47]], k::GESTURE_RIGHT),
            (&[[0.5, 0.8], [0.52, 0.2]], k::GESTURE_UP),
            (&[[0.5, 0.2], [0.48, 0.8]], k::GESTURE_DOWN),
            (&[[0.3, 0.3], [0.5, 0.7], [0.7, 0.3]], k::GESTURE_V),
            (&[[0.7, 0.3], [0.5, 0.7], [0.3, 0.3]], k::GESTURE_V),
            (&[[0.3, 0.7], [0.5, 0.3], [0.7, 0.7]], k::GESTURE_CARET),
            (&[[0.6, 0.2], [0.4, 0.55], [0.65, 0.45], [0.45, 0.85]], k::GESTURE_ZIGZAG),
            (&[], k::GESTURE_NONE),
        ];
        let sagging = draw(&[[0.3, 0.5], [0.6, 0.58], [0.9, 0.5]]);
        assert_eq!(recognise(&sagging), k::GESTURE_RIGHT);
        for (shape, want) in cases {
            let p = if shape.is_empty() { Vec::new() } else { draw(shape) };
            assert_eq!(recognise(&p), want, "{shape:?}");
        }
        let circle: Vec<P> = (0..=40)
            .map(|i| {
                let a = i as f32 / 40.0 * std::f32::consts::TAU;
                [0.5 + 0.2 * a.cos(), 0.5 + 0.2 * a.sin()]
            })
            .collect();
        assert_eq!(recognise(&circle), k::GESTURE_CIRCLE);
    }

    #[test]
    fn a_tap_is_also_space_and_enter_for_one_press() {
        let mut f = Finger::default();
        let mut keys = k::Keys::default();
        f.point([0.5, 0.5]);
        f.update(true, |p| p, &mut keys);
        assert_eq!(keys, k::Keys::default());
        f.update(false, |p| p, &mut keys);
        assert_eq!((keys.gesture, keys.pressed), (k::GESTURE_TAP, k::SPACE | k::ENTER));
        let mut next = k::Keys::default();
        f.update(false, |p| p, &mut next);
        assert_eq!((next.gesture, next.pressed, next.released), (0, 0, k::SPACE | k::ENTER));
    }
}
