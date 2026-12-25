//! The night train: the last screen of the adventure. You can take it as often as you like, and nothing is lost.
//! What it looks like is in `src/ending.rs`.

use super::{Go, Screen, Voice, go_on, map::Map};
use crate::ending::{self, Part};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::sound::{Air, Noise, Tune};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::Line,
};

pub struct Ending {
    pages: Vec<String>,
    at: usize,
    t: f32,
    voice: Voice,
}

impl Ending {
    pub fn new(game: &mut Game) -> Self {
        let floor = game.floor();
        let (number, pages) = (floor.number, floor.ending.clone());
        if !game.save.farewells.contains(&number) {
            game.save.farewells.push(number);
            game.store();
        }
        Self { pages, at: 0, t: 0.0, voice: Voice::default() }
    }
}

impl Screen for Ending {
    fn air(&self, game: &Game) -> Option<Air> {
        Some(Tune::Floor(game.floor().number as u32).calm())
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        if !(go_on(&key) || key.code == KeyCode::Esc) {
            return Go::Stay;
        }
        if self.at + 1 >= self.pages.len() || key.code == KeyCode::Esc {
            return Go::Swap(Box::new(Map::new()));
        }
        game.sound.play(Noise::Page);
        (self.at, self.t, self.voice) = (self.at + 1, 0.0, Voice::default());
        Go::Stay
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        self.voice.tick(dt * 0.6, game);
        for (at, play) in ending::noises(Part::of(self.at)) {
            if (self.t..self.t + dt).contains(&at) {
                game.sound.play(play);
            }
        }
        self.t += dt;
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let last = self.at + 1 == self.pages.len();
        let picture = Rect { height: area.height - 7, ..area };
        ending::draw(game, buf, picture, Part::of(self.at), self.t);
        let wide = 72.min(area.width - 2);
        let left = area.x + (area.width - wide) / 2;
        let mut y = picture.bottom() + 1;
        if last {
            paint::center(buf, Rect::new(area.x, y, area.width, 1), Line::styled("The end", bold(paint::GOLD)));
            paint::center(buf, Rect::new(area.x, y + 1, area.width, 1), Line::styled(ending::numbers(game), fg(paint::SOFT)));
            y += 2;
        }
        let words = self.pages.get(self.at).map(|p| paint::wrap(p, wide, fg(paint::TEXT))).unwrap_or_default();
        paint::write(buf, Rect::new(left, y, wide, area.bottom().saturating_sub(y + 1)), self.voice.cut(words));
        paint::keys(buf, Rect::new(area.x, area.bottom() - 1, area.width, 1), &[("Enter", if last { "back to the dungeon" } else { "go on" })]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn all_of_it_can_be_read_in_a_small_window() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        game.enter_floor(game.floors.len());
        let mut ending = Ending::new(&mut game);
        let area = Rect::new(0, 0, 80, 24);
        for page in 0..ending.pages.len() {
            (ending.at, ending.t) = (page, 0.0);
            for _ in 0..600 {
                ending.tick(&mut game, 0.05);
            }
            let mut buf = Buffer::empty(area);
            ending.draw(&game, &mut buf, area);
            let seen: String = (17..24).flat_map(|y| (0..80).map(move |x| (x, y))).map(|at| buf[at].symbol()).collect();
            let end = ending.pages[page].split(' ').next_back().unwrap().to_string();
            assert!(seen.contains(&end), "page {page} is cut off before \"{end}\"");
        }
    }
}
