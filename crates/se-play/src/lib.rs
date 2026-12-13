//! Playing a game, apart from where it is played.
//!
//! The engine core runs modules; a player decides when they tick and what they
//! are told. That second half is the same in a terminal and in a browser, so
//! it lives here: fixed steps ([`step`]), touch ([`touch`]), the gamepad
//! ([`pad`]), the games to swipe between ([`deck`]) and sound ([`sound`]).

pub mod deck;
pub mod pad;
pub mod sound;
pub mod step;
pub mod touch;
