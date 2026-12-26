//! Playing a game, apart from where it is played.
//!
//! The engine core runs modules; a player decides when they tick and what they
//! are told. That second half is the same in a terminal and in a browser, so
//! it lives here: fixed steps ([`step`]), touch ([`touch`]), the gamepad
//! ([`pad`]), the games to swipe between ([`deck`]) and sound ([`sound`]).
//!
//! With the `screen` feature it also has [`player::Player`], which takes a
//! game from its modules to a picture on a surface the platform provides, so an
//! app that embeds the engine does not rewrite what `shinra run` does.

pub mod deck;
#[cfg(feature = "screen")]
pub mod player;
pub mod pad;
pub mod sound;
pub mod step;
pub mod touch;
