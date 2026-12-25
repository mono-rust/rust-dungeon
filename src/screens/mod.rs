//! The screens, and how they follow each other.
//!
//! Each screen is its own type and they all implement one trait, `Screen`: it takes keys, it
//! moves on a little with every tick, and it draws itself. The game keeps a pile of them. The top
//! one is what you see. A fight opens on top of the map, and when it closes, the map is still
//! there, exactly as you left it.

mod arrive;
mod bag;
mod camp;
mod duel;
mod ending;
mod entrance;
mod farewell;
mod forge;
mod guide;
mod lesson;
mod map;
mod night;
mod notebook;
mod pad;
mod pick;
mod player;
mod promotion;
mod reader;
mod scrap;
mod title;
mod treasure;
mod wardrobe;

pub use title::Title;

use crate::game::Game;
use crate::sound::{Air, Noise};
use crate::veil::Veil;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::Rect,
    text::Line,
};
use std::cell::Cell;

/// What a screen wants to happen next.
pub enum Go {
    Stay,
    /// Put another screen on top.
    Open(Box<dyn Screen>),
    /// Replace this one.
    Swap(Box<dyn Screen>),
    /// Take this one away.
    Close,
    Quit,
}

pub trait Screen {
    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go;

    /// Text pasted into the terminal.
    fn paste(&mut self, _text: &str) {}

    /// `dt` is the time since the last tick, in seconds.
    fn tick(&mut self, _game: &mut Game, _dt: f32) -> Go {
        Go::Stay
    }

    /// Is there a mark that goes up and down? Then the arrow keys tick.
    fn has_a_mark(&self) -> bool {
        false
    }

    /// The screen on top of this one has closed.
    fn resume(&mut self, _game: &mut Game) -> Go {
        Go::Stay
    }

    /// The music that belongs here. None means: whatever plays on the screen below this one.
    fn air(&self, _game: &Game) -> Option<Air> {
        None
    }

    /// How this screen comes and goes.
    fn veil(&self) -> Veil {
        Veil::Fade
    }

    /// The place on it where you look first.
    fn heart(&self, area: Rect) -> (u16, u16) {
        (area.width / 2, area.height / 2)
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect);
}

/// The whole pile. `main.rs` feeds it keys and time.
pub struct Pile {
    screens: Vec<Box<dyn Screen>>,
    /// One screen is turning into another: how, and for how long already.
    veil: Option<(Veil, f32)>,
    /// Where you were looking when it began.
    from: (u16, u16),
    /// The last picture before that began.
    before: Buffer,
}

/// The smallest window everything fits in.
pub const SMALLEST: (u16, u16) = (80, 24);

impl Pile {
    pub fn new(first: Box<dyn Screen>) -> Self {
        Self { screens: vec![first], veil: None, from: (0, 0), before: Buffer::default() }
    }

    /// False when the game is over and the program should end.
    pub fn is_running(&self) -> bool {
        !self.screens.is_empty()
    }

    fn follow(&mut self, go: Go, game: &mut Game) {
        if let (false, Some(top)) = (matches!(go, Go::Stay), self.screens.last()) {
            self.from = top.heart(self.before.area);
        }
        match go {
            Go::Stay => {}
            Go::Open(screen) => {
                self.veil = Some((screen.veil(), 0.0));
                self.screens.push(screen);
            }
            Go::Swap(screen) => {
                self.veil = Some((screen.veil(), 0.0));
                self.screens.pop();
                self.screens.push(screen);
            }
            Go::Close => {
                self.veil = self.screens.pop().map(|closed| (closed.veil(), 0.0));
                if let Some(below) = self.screens.last_mut() {
                    let go = below.resume(game);
                    self.follow(go, game);
                }
            }
            Go::Quit => self.screens.clear(),
        }
    }

    /// The time you've played goes up everywhere but on the title.
    pub fn count_time(&self, game: &mut Game, seconds: f32) {
        if self.screens.len() > 1 {
            game.count_time(seconds);
        }
    }

    pub fn key(&mut self, key: KeyEvent, game: &mut Game) {
        game.still = 0.0;
        // The two keys that work everywhere, also where letters are for writing code.
        if key.code == KeyCode::F(4) {
            return game.sound.toggle();
        }
        if key.code == KeyCode::F(5) {
            return game.sound.toggle_music();
        }
        if let Some(top) = self.screens.last_mut() {
            let ticks = top.has_a_mark() && matches!(key.code, KeyCode::Up | KeyCode::Down | KeyCode::Char('j' | 'k'));
            let go = top.key(key, game);
            if ticks {
                game.sound.play(Noise::Tick);
            }
            if matches!(go, Go::Close) {
                game.sound.play(Noise::Back);
            }
            self.follow(go, game);
        }
    }

    pub fn paste(&mut self, text: &str) {
        if let Some(top) = self.screens.last_mut() {
            top.paste(text);
        }
    }

    pub fn tick(&mut self, game: &mut Game, dt: f32) {
        game.clock += dt;
        game.sound.tick(dt);
        if let Some((veil, age)) = &mut self.veil {
            *age += dt;
            if *age >= veil.lasts() {
                self.veil = None;
            }
        }
        if let Some(top) = self.screens.last_mut() {
            let go = top.tick(game, dt);
            self.follow(go, game);
        }
        let air = self.screens.iter().rev().find_map(|s| s.air(game));
        game.sound.air(air);
    }

    /// Lies over the picture while one screen turns into another. It's apart from `draw`, so that the tests
    /// always see the screen itself.
    pub fn cover(&mut self, buf: &mut Buffer) {
        match self.veil {
            Some((veil, age)) => {
                let to = self.screens.last().map_or((0, 0), |top| top.heart(buf.area));
                veil.draw(age / veil.lasts(), &self.before, buf, self.from, to);
            }
            None => self.before.clone_from(buf),
        }
    }

    pub fn draw(&mut self, game: &Game, buf: &mut Buffer) {
        let area = buf.area;
        crate::paint::fill(buf, area, crate::paint::NIGHT);
        if area.width < SMALLEST.0 || area.height < SMALLEST.1 {
            let text = format!(
                "This window is {} by {}. The dungeon needs at least {} by {}. Make it bigger, or the letters smaller.",
                area.width, area.height, SMALLEST.0, SMALLEST.1
            );
            let lines = crate::paint::wrap(&text, area.width, crate::paint::fg(crate::paint::TEXT));
            crate::paint::write(buf, area, lines);
            return;
        }
        if let Some(top) = self.screens.last_mut() {
            top.draw(game, buf, area);
        }
        if let Some(note) = game.sound.note() {
            let note = Line::styled(format!(" ♪ {note} "), crate::paint::bold(crate::paint::NIGHT).bg(crate::paint::GOLD));
            let wide = (note.width() as u16).min(area.width);
            buf.set_line(area.x + (area.width - wide) / 2, area.y, &note, wide);
        }
    }
}

pub(crate) fn ctrl(key: &KeyEvent, letter: char) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char(letter)
}

/// The forge, without walking there. For the tests.
pub fn forge(game: &Game) -> Box<dyn Screen> {
    Box::new(forge::Forge::new(game))
}

/// A single fight, without a map around it. For the tests.
pub fn fight(fight: crate::content::Fight, game: &mut Game) -> Box<dyn Screen> {
    Box::new(duel::Duel::new(fight, game))
}

/// A scrap, without a map around it. For the tests, and for looking at one.
pub fn scrap(kind: &str, game: &mut Game) -> Box<dyn Screen> {
    Box::new(scrap::Scrap::new(kind, game))
}

/// The notebook on its own. For the tests.
pub fn notebook() -> Box<dyn Screen> {
    Box::new(notebook::Notebook::new())
}

/// Enter or space.
pub(crate) fn go_on(key: &KeyEvent) -> bool {
    matches!(key.code, KeyCode::Enter | KeyCode::Char(' '))
}

/// Text that appears letter by letter, as if somebody says it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Voice {
    shown: f32,
    /// How many letters there are to say. Only known after they've been drawn.
    all: Cell<usize>,
    said: usize,
    /// Seconds since it began.
    age: f32,
}

impl Voice {
    const SPEED: f32 = 140.0;
    /// One little sound for this many letters.
    const BREATH: usize = 13;

    pub fn tick(&mut self, dt: f32, game: &mut Game) {
        self.shown += dt * Self::SPEED;
        self.age += dt;
        let now = self.shown as usize / Self::BREATH;
        if now > self.said && (self.shown as usize) < self.all.get() {
            // Not the same tone again and again, or it would be a machine and not a moth.
            game.sound.play(Noise::Lint((now * 7 % 5 % 3) as u8));
        }
        self.said = now;
    }

    pub fn age(&self) -> f32 {
        self.age
    }

    /// Show the rest at once.
    pub fn hurry(&mut self) {
        self.shown = f32::MAX;
    }

    /// Cuts the lines off after the letters that have been "said" so far.
    pub fn cut(&self, lines: Vec<Line<'static>>) -> Vec<Line<'static>> {
        let mut left = self.shown as usize;
        self.all.set(lines.iter().map(Line::width).sum());
        lines
            .into_iter()
            .map(|line| {
                let mut spans = Vec::new();
                for mut span in line.spans {
                    let long = span.content.chars().count();
                    if left < long {
                        span.content = span.content.chars().take(left).collect::<String>().into();
                    }
                    left = left.saturating_sub(long);
                    spans.push(span);
                }
                Line::from(spans)
            })
            .collect()
    }
}

/// Opens a folder in Explorer, Finder, or whatever Linux has.
pub(crate) fn open_folder(folder: &std::path::Path) -> bool {
    use std::process::{Command, Stdio};
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(program).arg(folder).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok()
}

/// Opens a page in the player's own browser. Only ever used for the official documentation.
pub(crate) fn open_page(url: &str) -> bool {
    use std::process::{Command, Stdio};
    let mut command = if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler").arg(url);
        c
    } else if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        c.arg(url);
        c
    } else {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok()
}
