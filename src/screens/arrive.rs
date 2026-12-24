//! The first moments on a floor: its name, and a few words from Lint.

use super::{Go, Screen, Voice, map::Map};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::parade::draw_arrival;
use crate::sound::{Air, Noise, Tune};
use crate::veil::Veil;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::Line,
};

pub struct Arrive {
    number: usize,
    name: String,
    tagline: String,
    lines: Vec<String>,
    at: usize,
    voice: Voice,
}

impl Arrive {
    pub fn new(game: &Game) -> Self {
        let floor = game.floor();
        Self {
            number: floor.number,
            name: floor.name.clone(),
            tagline: floor.tagline.clone(),
            lines: floor.arrive.clone(),
            at: 0,
            voice: Voice::default(),
        }
    }
}

impl Screen for Arrive {
    fn air(&self, game: &Game) -> Option<Air> {
        Some(Tune::Floor(game.floor().number as u32).calm())
    }

    fn veil(&self) -> Veil {
        Veil::Fall
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        game.sound.play(Noise::Page);
        if self.at + 1 < self.lines.len() && key.code != KeyCode::Esc {
            self.at += 1;
            self.voice = Voice::default();
            return Go::Stay;
        }
        Go::Swap(Box::new(Map::new()))
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        self.voice.tick(dt * 0.5, game);
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let top = area.y + (area.height.saturating_sub(22)) / 2;
        let row = |y: u16| Rect::new(area.x, top + y, area.width, 1);
        paint::center(buf, row(1), Line::styled(format!("Floor {}", self.number), fg(paint::SOFT)));
        paint::center(buf, row(2), Line::styled(self.name.clone(), bold(paint::GOLD)));
        paint::center(buf, row(3), Line::styled(self.tagline.clone(), fg(paint::SOFT)));
        draw_arrival(game, buf, Rect::new(area.x, top + 5, area.width, 8));
        let width = 60.min(area.width);
        let left = area.x + (area.width - width) / 2;
        let mut y = top + 14;
        for (i, line) in self.lines.iter().enumerate().take(self.at + 1) {
            let now = i == self.at;
            let mut words = paint::wrap(line, width, fg(if now { paint::TEXT } else { paint::FAINT }));
            if now {
                words = self.voice.cut(words);
            }
            y += paint::write(buf, Rect::new(left, y, width, area.bottom().saturating_sub(y + 1)), words);
        }
        paint::keys(buf, Rect::new(area.x, area.bottom() - 1, area.width, 1), &[("Enter", "go on")]);
    }
}
