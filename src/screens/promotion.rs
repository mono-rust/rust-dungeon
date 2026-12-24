//! They call you something new. Lint has come to tell you.

use super::{Go, Screen, go_on};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::pixels;
use crate::rewards::{self, LANDS};
use crate::sound::Play;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::Line,
};

pub struct Promotion {
    age: f32,
    /// What will be heard. It's known once the size of the window is.
    noises: Vec<(f32, Play)>,
}

/// Opens if there's a rank you haven't been told about.
pub fn due(game: &mut Game) -> Go {
    let rank = game.rank();
    if rank <= game.save.rank_seen {
        return Go::Stay;
    }
    game.save.rank_seen = rank;
    game.store();
    Go::Open(Box::new(Promotion { age: 0.0, noises: Vec::new() }))
}

/// "3 more ideas until the next one."
pub(super) fn what_is_next(game: &Game) -> String {
    match game.to_next_rank() {
        Some(1) => "One more idea until the next rank.".into(),
        Some(n) => format!("{n} more ideas until the next one."),
        None => "There's nothing above this yet. They're still digging.".into(),
    }
}

impl Screen for Promotion {
    fn key(&mut self, key: KeyEvent, _game: &mut Game) -> Go {
        if !(go_on(&key) || key.code == KeyCode::Esc) {
            return Go::Stay;
        }
        // The first press only makes Lint hurry up.
        if self.age < LANDS - 0.1 {
            self.age = LANDS - 0.1;
            return Go::Stay;
        }
        Go::Close
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        for (at, play) in &self.noises {
            if (self.age..self.age + dt).contains(at) {
                game.sound.play(*play);
            }
        }
        self.age += dt;
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let picture = Rect { height: area.height - 9, ..area };
        if self.noises.is_empty() {
            self.noises = rewards::noises(game, rewards::wide(picture));
        }
        rewards::ceremony(game, buf, picture, self.age);
        let since = self.age - LANDS;
        if since > 0.0 {
            confetti(buf, picture, since);
        }
        let wide = 66.min(area.width);
        let left = area.x + (area.width - wide) / 2;
        let row = |y: u16, high: u16| Rect::new(left, picture.bottom() + y, wide, high);
        if since < 0.0 {
            paint::center(buf, row(1, 1), Line::styled("You have a new rank", fg(paint::SOFT)));
        } else {
            let title = format!("★  {}  ★", game.title());
            // The title opens from the middle, like a curtain.
            let (long, half) = (title.chars().count(), (since * 40.0) as usize);
            let hidden = (long / 2).saturating_sub(half);
            let seen: String = title.chars().enumerate().map(|(i, c)| if i < hidden || i + hidden >= long { ' ' } else { c }).collect();
            paint::center(buf, row(1, 1), Line::styled(seen, bold(paint::GOLD)));
            let says = game.rank().checked_sub(1).map(|n| game.ranks()[n].1.says.clone()).unwrap_or_default();
            let mut lines = paint::wrap(&says, wide - 4, fg(paint::TEXT));
            lines.push(Line::default());
            lines.extend(paint::wrap(&what_is_next(game), wide - 4, fg(paint::SOFT)));
            paint::write(buf, Rect { x: left + 2, width: wide - 4, ..row(3, 5) }, lines);
        }
        paint::keys(buf, Rect::new(area.x, area.bottom() - 1, area.width, 1), &[("Enter", if since < 0.0 { "skip" } else { "go on" })]);
    }
}

/// Small bits of paper, falling and swaying. Each one works out where it is from its own number and
/// the time, so nothing has to be remembered.
fn confetti(buf: &mut Buffer, area: Rect, age: f32) {
    const PAPER: [(u8, u8, u8); 5] = [(242, 200, 90), (120, 200, 230), (240, 120, 130), (130, 210, 120), (180, 130, 230)];
    // Two pixels stand on top of each other in every cell.
    let high = area.height as f32 * 2.0;
    for i in 0..40u32 {
        let own = |salt: u32| ((i.wrapping_mul(2654435761).rotate_left(salt) >> 8) & 1023) as f32 / 1023.0;
        let fall = age * (7.0 + own(3) * 7.0) - own(7) * high;
        if fall < 0.0 {
            continue;
        }
        let x = own(11) * area.width as f32 + (age * 1.7 + own(17) * 6.0).sin() * 2.0;
        let y = (fall % high) as u16;
        if x < 0.0 || x as u16 >= area.width {
            continue;
        }
        // It turns while it falls, and from the side you can't see it.
        if (age * 6.0 + own(23) * 6.0).sin() < -0.6 {
            continue;
        }
        let cell = &mut buf[(area.x + x as u16, area.y + y / 2)];
        let (top, bottom) = match cell.symbol() {
            "▀" => (cell.fg, cell.bg),
            "▄" => (cell.bg, cell.fg),
            "█" => (cell.fg, cell.fg),
            _ => (cell.bg, cell.bg),
        };
        let paper = pixels::color(PAPER[i as usize % PAPER.len()]);
        let (top, bottom) = if y.is_multiple_of(2) { (paper, bottom) } else { (top, paper) };
        cell.set_symbol("▀").set_fg(top).set_bg(bottom);
    }
}
