//! The first screen.

use super::{Go, Screen, go_on, guide::Guide, map::Map, pick::Pick, player::Player};
use crate::again::Meeting;
use crate::game::{Game, Save};
use crate::paint::{self, bold, fg};
use crate::parade;
use crate::pixels::{self, Effect};
use crate::player::By;
use crate::rank;
use crate::sound::{Air, Noise, Tune};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::Line,
};

/// The name of the game, drawn with pixels. `#` is a lit pixel.
const NAME: [&str; 5] = [
    "###  #  #  ###  ###    ###  #  #  #  #   ###  ####   ##   #  #",
    "#  # #  # #      #     #  # #  #  ## #  #     #     #  #  ## #",
    "###  #  #  ##    #     #  # #  #  # ##  # ##  ###   #  #  # ##",
    "# #  #  #    #   #     #  # #  #  #  #  #  #  #     #  #  #  #",
    "#  #  ##  ###    #     ###   ##   #  #   ###  ####   ##   #  #",
];

#[derive(Default)]
pub struct Title {
    choice: usize,
    /// Asking whether to really throw the old adventure away.
    sure: bool,
    /// Seconds since we last looked into the player folder.
    looked: f32,
}

impl Title {
    fn options(game: &Game) -> Vec<&'static str> {
        if game.save.dungeon.is_some() {
            vec!["Continue", "How it works", "Your player folder", "Start again from nothing", "Quit"]
        } else if game.path.is_some() {
            vec!["New game", "How it works", "Your player folder", "Quit"]
        } else {
            vec!["New game", "How it works", "Quit"]
        }
    }

    fn pick(&mut self, game: &mut Game) -> Go {
        match Self::options(game)[self.choice] {
            // An adventure from before you could pick.
            "Continue" if game.save.hero.is_empty() => Go::Open(Box::new(Pick::new(game))),
            "Continue" => Go::Open(Box::new(Map::new())),
            "New game" => Go::Open(Box::new(Pick::new(game))),
            "How it works" => Go::Open(Box::new(Guide::new())),
            "Your player folder" => Go::Open(Box::new(Player::new(game))),
            "Start again from nothing" => {
                self.sure = true;
                Go::Stay
            }
            _ => Go::Quit,
        }
    }
}

impl Screen for Title {
    fn air(&self, _game: &Game) -> Option<Air> {
        Some(Tune::Title.calm())
    }

    fn has_a_mark(&self) -> bool {
        true
    }

    /// Now and then it looks into the player folder: perhaps you've just put a copy back.
    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        self.looked += dt;
        if self.looked >= 1.0 && !self.sure && game.notice.is_none() {
            self.looked = 0.0;
            game.open_another_save();
        }
        Go::Stay
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        if game.notice.take().is_some() {
            return Go::Stay;
        }
        if self.sure {
            self.sure = false;
            if key.code == KeyCode::Char('y') {
                // Even this can be undone. And if there can't be a backup, there's no starting over.
                if let Err(e) = game.back_up(By::You) {
                    game.notice = Some(format!("I can't make a backup of your adventure, so I've left everything as it is: {e}"));
                    return Go::Stay;
                }
                // Whoever you met has had time to think, so they won't ask the same again.
                let mut meetings = std::mem::take(&mut game.save.meetings);
                for meeting in meetings.values_mut() {
                    *meeting = Meeting { open: meeting.open, ..Meeting::default() };
                }
                game.save = Save { meetings, ..Save::default() };
                self.choice = 0;
                return Go::Open(Box::new(Pick::new(game)));
            }
            return Go::Stay;
        }
        let count = Self::options(game).len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.choice = (self.choice + count - 1) % count,
            KeyCode::Down | KeyCode::Char('j') => self.choice = (self.choice + 1) % count,
            KeyCode::Char('m') => game.sound.toggle(),
            KeyCode::Esc | KeyCode::Char('q') => return Go::Quit,
            _ if go_on(&key) => {
                game.sound.play(Noise::Pick);
                return self.pick(game);
            }
            _ => {}
        }
        Go::Stay
    }

    fn resume(&mut self, _game: &mut Game) -> Go {
        self.choice = 0;
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let middle = area.x + area.width / 2;
        let count = Self::options(game).len() as u16;
        // The name, a line of text, what you can do, and where you are: that's the text. What's left at the
        // bottom is for the chase. With even more room, Lint gets some.
        let text = 9 + count;
        let left = area.height - 1 - text;
        let high = left.min(if left >= 23 { 22 } else { 11 });
        let spare = left - high;
        let lint = spare >= 9;
        let top = area.y + (spare - if lint { 7 } else { 0 }) / 2;
        parade::draw_chase(game, buf, Rect::new(area.x, area.bottom() - 1 - high, area.width, high));
        draw_name(buf, middle, top + 1, game.clock);
        let top = if lint {
            let bob = ((game.clock * 2.4).sin() * 1.4) as i32;
            game.sprite("lint").draw(buf, Rect::new(middle - 10, top + 5, 20, 7), Effect { drop: bob, ..Effect::default() });
            top + 7
        } else {
            top
        };
        paint::center(
            buf,
            Rect::new(area.x, top + 5, area.width, 1),
            Line::styled("Every monster is a small piece of Rust. So is every sword.", fg(paint::SOFT)),
        );
        for (i, option) in Self::options(game).iter().enumerate() {
            let line = if i == self.choice {
                Line::styled(format!("▶ {option} ◀"), bold(paint::GOLD))
            } else {
                Line::styled(option.to_string(), fg(paint::SOFT))
            };
            paint::center(buf, Rect::new(area.x, top + 7 + i as u16, area.width, 1), line);
        }
        if let Some(dungeon) = &game.save.dungeon {
            let text = format!("Floor {}  ·  {}  ·  {} played", dungeon.floor, game.title(), rank::time(game.save.played));
            let below = top + 8 + count;
            paint::center(buf, Rect::new(area.x, below, area.width, 1), Line::styled(text, fg(paint::SOFT)));
        }
        let (text, color) = match &game.compiler {
            Err(e) => (e.clone(), paint::RED),
            Ok(version) => (format!("Rust is ready: {version}"), paint::FAINT),
        };
        paint::center(buf, Rect::new(area.x, area.bottom() - 1, area.width, 1), Line::styled(text, fg(color)));
        if self.sure {
            let inner = paint::popup(buf, area, 56, 6, "Really?", paint::RED);
            let text = "You begin with nothing: no floors, moves, gear or stars. What you have now stays in your player folder as a backup. Press `y` to do it, or any other key to go on as you are.";
            paint::write(buf, inner, paint::wrap(text, inner.width, fg(paint::TEXT)));
        }
        if let Some(notice) = &game.notice {
            let lines = paint::wrap(notice, 60, fg(paint::TEXT));
            let inner = paint::popup(buf, area, 64, lines.len() as u16 + 4, "About your adventure", paint::GOLD);
            let used = paint::write(buf, inner, lines);
            buf.set_string(inner.x, inner.y + used + 1, "Any key goes on.", fg(paint::SOFT));
        }
    }
}

fn draw_name(buf: &mut Buffer, middle: u16, top: u16, clock: f32) {
    let width = NAME[0].len() as u16;
    let left = middle.saturating_sub(width / 2);
    for x in 0..width {
        for y in 0..5u16 {
            if NAME[y as usize].as_bytes().get(x as usize) != Some(&b'#') {
                continue;
            }
            // A warm light wanders over the letters, a little restless, like a flame.
            let glow = ((x as f32 * 0.13 - clock * 1.1).sin() * 0.5 + 0.5) * 0.7
                + ((clock * 9.0 + x as f32).sin() * 0.5 + 0.5) * 0.1
                + (4 - y) as f32 * 0.05;
            let color = pixels::mix((150, 62, 40), (255, 206, 110), glow);
            // Two pixels per cell: rows 0 and 1 share a line, and so on.
            let cell = &mut buf[(left + x, top + y / 2)];
            if y % 2 == 0 {
                cell.set_symbol("▀").set_fg(pixels::color(color));
            } else if cell.symbol() == "▀" {
                cell.set_bg(pixels::color(color));
            } else {
                cell.set_symbol("▄").set_fg(pixels::color(color));
            }
        }
    }
}
