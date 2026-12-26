//! A small seeded random number generator. A module has no clock and no
//! entropy, so a game keeps the seed in a control var or a column and gets the
//! same sequence on every run, which is what replays and saves need.

/// xorshift32. Keep the `state` in the arena; the type is only a view of it.
pub struct Rng<'a>(pub &'a mut u32);

impl Rng<'_> {
    /// The next 32 random bits. A zero state would stick at zero, so it is nudged.
    #[inline]
    pub fn next(&mut self) -> u32 {
        let mut x = if *self.0 == 0 { 0x9e37_79b9 } else { *self.0 };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *self.0 = x;
        x
    }

    /// In `[0, 1)`.
    #[inline]
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }

    /// In `[lo, hi)`.
    #[inline]
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    /// In `0..n`; 0 when `n` is 0.
    #[inline]
    pub fn below(&mut self, n: u32) -> u32 {
        self.next().checked_rem(n).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence_and_in_range() {
        let (mut a, mut b) = (7u32, 7u32);
        let (mut ra, mut rb) = (Rng(&mut a), Rng(&mut b));
        for _ in 0..1000 {
            let x = ra.unit();
            assert_eq!(x, rb.unit());
            assert!((0.0..1.0).contains(&x));
        }
        let mut z = 0u32;
        let mut rz = Rng(&mut z);
        assert_ne!(rz.next(), 0);
        assert_eq!(rz.below(0), 0);
        assert!(rz.below(5) < 5);
    }
}
