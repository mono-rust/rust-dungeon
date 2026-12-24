//! Opens the terminal, then goes around: read keys, move time on, draw.

use ratatui::crossterm::{
    event::{self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyEventKind},
    execute,
};
use rust_dungeon::{
    game::{self, Game},
    paint,
    rng::Rng,
    screens::{Pile, Title},
};
use std::time::{Duration, Instant};

/// The game draws at most this many pictures per second.
const FRAMES: u64 = 30;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().any(|a| a == "--help" || a == "-h") {
        println!("Rust Dungeon: beat monsters by writing real Rust.\n");
        println!("  rust-dungeon            play");
        println!("  rust-dungeon --where    show where your adventure is saved\n");
        println!("F4 turns the sound on and off, also in the middle of a fight. F5 does that for the music.");
        println!("RUST_DUNGEON_HOME picks another folder for the save file, RUSTC another compiler.");
        return Ok(());
    }
    if std::env::args().any(|a| a == "--where") {
        println!("{}", game::save_path().map_or("nowhere: no home folder found".into(), |p| p.display().to_string()));
        return Ok(());
    }
    let mut game = Game::new(game::save_path(), Rng::from_clock())?;
    game.sound.open();
    let mut terminal = ratatui::init();
    let _ = execute!(std::io::stdout(), EnableBracketedPaste);
    let result = play(&mut terminal, &mut game);
    let _ = execute!(std::io::stdout(), DisableBracketedPaste);
    ratatui::restore();
    game.store();
    Ok(result?)
}

/// Terminals that can show every colour say so in `COLORTERM`. Windows Terminal says it its own way.
fn has_all_colors() -> bool {
    let truecolor = std::env::var("COLORTERM").is_ok_and(|v| v.contains("truecolor") || v.contains("24bit"));
    truecolor || std::env::var_os("WT_SESSION").is_some()
}

fn play(terminal: &mut ratatui::DefaultTerminal, game: &mut Game) -> std::io::Result<()> {
    let mut pile = Pile::new(Box::new(Title::default()));
    let all_colors = has_all_colors();
    let frame = Duration::from_millis(1000 / FRAMES);
    let mut last = Instant::now();
    while pile.is_running() {
        let next = last + frame;
        // Sleep until a key arrives or the next picture is due, and take all keys that are waiting.
        while event::poll(next.saturating_duration_since(Instant::now()))? {
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => pile.key(key, game),
                Event::Paste(text) => pile.paste(&text),
                _ => {}
            }
        }
        let now = Instant::now();
        let passed = (now - last).as_secs_f32();
        pile.count_time(game, passed);
        // After a pause (a laptop that was asleep) time goes on from where it was.
        pile.tick(game, passed.min(0.1));
        last = now;
        terminal.draw(|f| {
            let buf = f.buffer_mut();
            pile.draw(game, buf);
            pile.cover(buf);
            if !all_colors {
                paint::fewer_colors(buf);
            }
        })?;
    }
    Ok(())
}
