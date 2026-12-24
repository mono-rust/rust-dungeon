//! Makes a save file that stands at the start of a floor, as if everything above it were done.
//! Good for looking at a floor you're working on:
//!
//! ```text
//! cargo run --example jump 3 /tmp/try
//! RUST_DUNGEON_HOME=/tmp/try cargo run
//! ```

use rust_dungeon::game::{Game, Stars};
use rust_dungeon::rng::Rng;
use std::path::PathBuf;

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let number: usize = args.next().and_then(|n| n.parse().ok()).ok_or("Which floor? For example: jump 3 /tmp/try")?;
    let folder = PathBuf::from(args.next().ok_or("Which folder should the save file go to?")?);
    let path = folder.join("save.json");
    if path.exists() {
        return Err(format!("{} is already there, and I won't write over it.", path.display()));
    }
    let mut game = Game::new(Some(path), Rng::new(number as u64))?;
    let last = game.floors.len();
    if !(1..=last).contains(&number) {
        return Err(format!("There are floors 1 to {last}."));
    }
    game.save.hero = "her".into();
    for floor in game.floors.clone().iter().filter(|f| f.number < number) {
        for lesson in &floor.lessons {
            game.save.read.push(lesson.id.clone());
            game.save.runes.push((lesson.id.clone(), false));
        }
        for fight in &floor.fights {
            game.save.beaten.insert(fight.id.clone(), Stars { alone: true, sharp: true });
        }
        game.save.cleared.push(floor.number);
        game.save.max_hp += 5;
    }
    game.save.bag = game.save.runes.iter().rev().take(6).map(|(id, _)| id.clone()).collect();
    game.save.hp = game.save.max_hp;
    game.save.rank_seen = game.rank();
    game.enter_floor(number);
    println!("Done. Now start it with that folder:\n\n  RUST_DUNGEON_HOME={} cargo run", folder.display());
    println!("\nIn PowerShell:\n\n  $env:RUST_DUNGEON_HOME = \"{}\"; cargo run", folder.display());
    Ok(())
}
