//! Prints how long each monster's own answer is, to help pick a fair `par`.
fn main() {
    let floors = rust_dungeon::content::load().unwrap();
    let wardrobe = rust_dungeon::content::wardrobe().unwrap();
    for f in floors.iter().flat_map(|f| &f.fights).chain(wardrobe.fights()) {
        println!("{} {} {}", f.id, rust_dungeon::tokens::length(&f.answer), f.par);
    }
}
