//! Does the answer to one problem of a monster win another one of the same monster? It shouldn't: `cargo run --example cross 8 9`.
use rust_dungeon::{judge::{Verdict, Workshop}, rng::Rng, spell::Prepared};
fn main() {
    let want: Vec<usize> = std::env::args().skip(1).map(|a| a.parse().unwrap()).collect();
    let floors = rust_dungeon::content::load().unwrap();
    std::thread::scope(|s| for w in 0..4 {
        let (floors, want) = (&floors, &want);
        s.spawn(move || {
            let shop = Workshop::open().unwrap();
            for (i, first) in floors.iter().filter(|f| want.contains(&(f.number as usize))).flat_map(|f| &f.fights).enumerate() {
                if i % 4 != w { continue }
                for a in 0..first.problems() { for b in 0..first.problems() { if a != b {
                    let (x, y) = (first.problem(a), first.problem(b));
                    let p = Prepared::new(&y, &mut Rng::new(1));
                    if p.broken_rule(&x.answer).is_some() { continue }
                    let won = match shop.judge(&p.job(&x.answer, &[])) {
                        Verdict::Ran(run) => rust_dungeon::spell::score(&p, &run).won && p.won_without(&x.answer).is_none(),
                        Verdict::Refused(e) => y.wants.is_some() && rust_dungeon::spell::refused_as_wanted(&y, &e).is_some(),
                        _ => false,
                    };
                    if won { println!("{}: the answer to {a} wins {b}", first.id); }
                } } }
            }
        });
    });
    println!("done");
}
