//! A chest with something that helps you for good. You may keep one.

use super::{Go, Screen, go_on};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::pixels::Effect;
use crate::scrap::{RELICS, Relic};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::Line,
};

pub struct Treasure {
    title: String,
    choices: Vec<&'static Relic>,
    at: usize,
}

impl Treasure {
    pub fn new(title: &str, game: &mut Game) -> Self {
        let mut left: Vec<&Relic> = RELICS.iter().filter(|r| !game.save.relics.iter().any(|o| o == r.id)).collect();
        game.rng.shuffle(&mut left);
        left.truncate(3);
        Self { title: title.to_string(), choices: left, at: 0 }
    }
}

impl Screen for Treasure {
    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        let count = self.choices.len();
        if count == 0 {
            // You already own everything there is.
            game.save.shards += 3;
            game.tell("The chest holds three shards.");
            game.store();
            return Go::Close;
        }
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.at = (self.at + count - 1) % count,
            KeyCode::Down | KeyCode::Char('j') => self.at = (self.at + 1) % count,
            KeyCode::Char(c @ '1'..='3') if (c as usize - '1' as usize) < count => self.at = c as usize - '1' as usize,
            _ if go_on(&key) => {
                let relic = self.choices[self.at];
                game.save.relics.push(relic.id.to_string());
                game.tell(format!("You put the {} in your bag. {}", relic.name, relic.what));
                game.store();
                return Go::Close;
            }
            _ => {}
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let width = 66;
        let left = area.x + (area.width - width) / 2;
        let top = area.y + (area.height.saturating_sub(22)) / 2;
        paint::center(buf, Rect::new(area.x, top, area.width, 1), Line::styled(self.title.clone(), bold(paint::GOLD)));
        game.sprite("chest").draw(buf, Rect::new(left, top + 1, width, 8), Effect::default());
        let inner = paint::panel(buf, Rect::new(left, top + 10, width, self.choices.len() as u16 * 3 + 3), "Take one", paint::GOLD);
        let mut y = inner.y;
        if self.choices.is_empty() {
            buf.set_string(inner.x + 1, y, "Three shards, and a note: \"you've got everything else\".", fg(paint::TEXT));
        }
        for (i, relic) in self.choices.iter().enumerate() {
            let on = i == self.at;
            let style = if on { bold(paint::GOLD) } else { fg(paint::TEXT) };
            buf.set_string(inner.x + 1, y, format!("{} {}", if on { "▶" } else { " " }, relic.name), style);
            let lines = paint::wrap(relic.what, inner.width - 6, fg(paint::SOFT));
            y += 1 + paint::write(buf, Rect::new(inner.x + 3, y + 1, inner.width - 6, 2), lines);
            y += 1;
        }
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("↑ ↓", "look"), ("Enter", "take it")]);
    }
}
