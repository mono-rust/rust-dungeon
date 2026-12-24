//! Prints how long each monster's own answer is, to help pick a fair `par`.
fn main() {
    let floors = rust_dungeon::content::load().unwrap();
    let wardrobe = rust_dungeon::content::wardrobe().unwrap();
    for first in floors.iter().flat_map(|f| &f.fights).chain(wardrobe.fights()) {
        for f in (0..first.problems()).map(|n| first.problem(n)) {
            println!("{}#{} {} {}", f.id, f.number, rust_dungeon::tokens::length(&f.answer), f.par);
        }
    }
}
