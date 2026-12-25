//! Prints what a floor's monsters ask, and what they get for the right answer: `cargo run --example turns 8`.
use rust_dungeon::{judge::{Event, Verdict, Workshop}, rng::Rng, spell::Prepared};
fn main() {
    let floor: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let floors = rust_dungeon::content::load().unwrap();
    let shop = Workshop::open().unwrap();
    for first in &floors[floor - 1].fights {
        for f in (1..first.problems()).map(|n| first.problem(n)).filter(|f| !f.turns.is_empty()) {
            let prepared = Prepared::new(&f, &mut Rng::new(3));
            let Verdict::Ran(run) = shop.judge(&prepared.job(&f.answer, &[])) else { println!("{} {} ?", f.id, f.number); continue };
            let mut show = String::new();
            for e in run.events {
                match e {
                    Event::Turn(s) => show = s,
                    Event::Answer { got, .. } => println!("{:>3} {} {} | {show} | {got}", show.chars().count() + got.chars().count(), f.id, f.number),
                    _ => {}
                }
            }
        }
    }
}
