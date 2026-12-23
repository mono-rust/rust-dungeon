//! Prints how long each monster's own answer is, to help pick a fair `par`.
fn main() {
    for floor in rust_dungeon::content::load().unwrap() {
        for f in &floor.fights {
            println!("{} {} {}", f.id, rust_dungeon::tokens::length(&f.answer), f.par);
        }
    }
}
