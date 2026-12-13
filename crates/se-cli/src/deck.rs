//! A deck: the games you can swipe between.
//!
//! design.md calls the feel gametok — *像是短影音左滑一下就換了一款遊戲*. On a
//! keyboard that is `n`, and the unit the run loop works in is the deck rather
//! than one game, because switching is the point rather than a feature.
//!
//! A directory is a deck if its children are games; a directory with
//! `contract.wit` in it is one game, and a deck of one.

use crate::discover::GameSrc;
use anyhow::{bail, Context, Result};
use std::ops::{Deref, DerefMut};
use std::path::Path;

/// The source trees to swipe between; which is current is `se-play`'s.
pub struct Deck(se_play::deck::Deck<GameSrc>);

impl Deref for Deck {
    type Target = se_play::deck::Deck<GameSrc>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Deck {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Deck {
    pub fn open(root: &Path) -> Result<Deck> {
        if root.join("contract.wit").is_file() {
            return Ok(Deck(se_play::deck::Deck::new(vec![GameSrc::open(root)?])));
        }
        let mut dirs: Vec<_> = std::fs::read_dir(root)
            .with_context(|| format!("read {}", root.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir() && p.join("contract.wit").is_file())
            .collect();
        dirs.sort();
        if dirs.is_empty() {
            bail!(
                "{} is neither a game nor a deck: it has no contract.wit, and no child \
                 directory has one either",
                root.display()
            )
        }
        let games = dirs.iter().map(|d| GameSrc::open(d)).collect::<Result<Vec<_>>>()?;
        Ok(Deck(se_play::deck::Deck::new(games)))
    }

    pub fn names(&self) -> Vec<String> {
        self.games.iter().map(|g| g.name.clone()).collect()
    }

    pub fn src(&self) -> &GameSrc {
        self.0.get()
    }
}
