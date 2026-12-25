//! Rust Dungeon: a terminal dungeon where you beat monsters by writing real Rust.
//!
//! The parts, from the bottom up:
//! - `rng`      random numbers
//! - `tokens`   cuts Rust code into pieces, for colours and for counting
//! - `content`  reads the floors from `content/*.toml`
//! - `judge`    runs your code through the real compiler
//! - `spell`    turns a monster from the files into a job for the judge, and scores the result

pub mod again;
pub mod arrival;
pub mod bugs;
pub mod campfire;
pub mod casting;
pub mod charm;
pub mod closeup;
pub mod company;
pub mod content;
pub mod critters;
pub mod draught;
pub mod dungeon;
pub mod dust;
pub mod editor;
pub mod dragged;
pub mod ending;
pub mod endings;
pub mod entrance;
pub mod finds;
pub mod friends;
pub mod game;
pub mod gear;
pub mod golem;
pub mod guests;
pub mod judge;
pub mod lamps;
pub mod lint;
pub mod moves;
pub mod paint;
pub mod parade;
pub mod pixels;
pub mod player;
pub mod rank;
pub mod rewards;
pub mod rng;
pub mod scene;
pub mod scenery;
pub mod scrap;
pub mod screens;
pub mod shade;
pub mod shelves;
pub mod sketch;
pub mod sound;
pub mod spell;
pub mod stage;
pub mod station;
pub mod steam;
pub mod stoneside;
pub mod submit;
pub mod tokens;
pub mod trace;
pub mod veil;

/// For the slow tests: does the same with many things, several of them at the same time.
#[cfg(test)]
fn side_by_side<T: Send>(items: Vec<T>, check: impl Fn(T) + Sync) {
    let queue = std::sync::Mutex::new(items);
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            scope.spawn(|| {
                while let Some(item) = { queue.lock().unwrap().pop() } {
                    check(item);
                }
            });
        }
    });
}
