//! The first moments on a floor: its name, and a few words from Lint.

use super::{Go, Screen, Voice, map::Map};
use crate::arrival::{self, LEAST, Moment};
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
    /// How long you've been here, and how long this sentence has.
    t: f32,
    since: f32,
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
            t: 0.0,
            since: 0.0,
        }
    }
}

impl Arrive {
    fn is_last(&self) -> bool {
        self.at + 1 == self.lines.len()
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
            self.since = 0.0;
            self.voice = Voice::default();
            return Go::Stay;
        }
        Go::Swap(Box::new(Map::new()))
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        self.voice.tick(dt * 0.5, game);
        for (at, play) in arrival::noises(game) {
            if (self.t..self.t + dt).contains(&at) {
                game.sound.play(play);
            }
        }
        if let Some((at, play)) = arrival::somebody(game).filter(|_| self.is_last())
            && (self.since..self.since + dt).contains(&at)
        {
            game.sound.play(play);
        }
        self.t += dt;
        self.since += dt;
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let width = 60.min(area.width);
        // The picture gets what the words don't need.
        let words: usize = self.lines.iter().map(|l| paint::wrap(l, width, fg(paint::TEXT)).len()).sum();
        let words = words as u16;
        // In a small window everything moves closer together.
        let air = (area.height >= 30) as u16;
        let high = area.height.saturating_sub(words + 5 + 3 * air).clamp(8, 24);
        let top = area.y + area.height.saturating_sub(high + words + 5 + 2 * air) / 2;
        let row = |y: u16| Rect::new(area.x, top + y, area.width, 1);
        paint::center(buf, row(air), Line::styled(format!("Floor {}", self.number), fg(paint::SOFT)));
        paint::center(buf, row(air + 1), Line::styled(self.name.clone(), bold(paint::GOLD)));
        paint::center(buf, row(air + 2), Line::styled(self.tagline.clone(), fg(paint::SOFT)));
        let picture = Rect::new(area.x, top + 3 + 2 * air, area.width, high);
        if high < LEAST {
            draw_arrival(game, buf, picture);
        } else {
            // Whoever says something says it in quotes, and down here that's mostly Lint.
            let talks = self.lines.get(self.at).is_some_and(|l| l.contains('"') && self.since < l.chars().count() as f32 / 60.0);
            arrival::draw(game, buf, picture, Moment { t: self.t, since: self.since, talks, last: self.is_last() });
        }
        let left = area.x + (area.width - width) / 2;
        let mut y = picture.bottom() + 1;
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
