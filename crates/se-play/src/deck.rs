//! The games you can swipe between.
//!
//! What a game *is* belongs to the platform (a source tree, a folder of built
//! files), so this only keeps which one is current.

#[derive(Debug)]
pub struct Deck<T> {
    pub games: Vec<T>,
    pub current: usize,
}

impl<T> Deck<T> {
    pub fn new(games: Vec<T>) -> Deck<T> {
        Deck { games, current: 0 }
    }

    /// Move by `delta`, wrapping. False when there is nowhere to go, so the
    /// caller can leave the current game standing rather than rebuild it.
    pub fn step(&mut self, delta: i32) -> bool {
        if self.games.len() < 2 || delta == 0 {
            return false;
        }
        let n = self.games.len() as i32;
        self.current = (((self.current as i32 + delta) % n + n) % n) as usize;
        true
    }

    pub fn get(&self) -> &T {
        &self.games[self.current]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_wraps_both_ways() {
        let mut d = Deck::new(vec!["a", "b", "c"]);
        assert!(d.step(-1));
        assert_eq!(*d.get(), "c");
        assert!(d.step(1));
        assert_eq!(*d.get(), "a");
        assert!(!Deck::new(vec!["a"]).step(1));
    }
}
