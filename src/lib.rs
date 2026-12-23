//! Rust Dungeon: a terminal dungeon where you beat monsters by writing real Rust.
//!
//! The parts, from the bottom up:
//! - `rng`      random numbers
//! - `tokens`   cuts Rust code into pieces, for colours and for counting
//! - `content`  reads the floors from `content/*.toml`
//! - `judge`    runs your code through the real compiler
//! - `spell`    turns a monster from the files into a job for the judge, and scores the result

pub mod content;
pub mod judge;
pub mod rng;
pub mod spell;
pub mod tokens;
