//! The first time you take the stairs down from a floor. What it looks like is in `friends.rs`.

use super::{Go, Screen, arrive::Arrive};
use crate::friends::{self, OVER, count, last_words};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::sound::{Air, Noise, Play, Tune};
use ratatui::{buffer::Buffer, crossterm::event::KeyEvent, layout::Rect, text::Line};

pub struct Farewell {
    next: usize,
    t: f32,
    /// What will be heard. It's known once the size of the window is.
    noises: Vec<(f32, Play)>,
}

/// Down to the next floor: past everybody the first time, and straight down after that.
pub fn down(next: usize, game: &mut Game) -> Box<dyn Screen> {
    let floor = game.floor().number;
    if game.save.farewells.contains(&floor) {
        game.enter_floor(next);
        game.sound.play(Noise::Stairs);
        return Box::new(Arrive::new(game));
    }
    game.save.farewells.push(floor);
    Box::new(Farewell { next, t: 0.0, noises: Vec::new() })
}

impl Screen for Farewell {
    fn air(&self, game: &Game) -> Option<Air> {
        Some(Tune::Floor(game.floor().number as u32).calm())
    }

    fn key(&mut self, _key: KeyEvent, game: &mut Game) -> Go {
        game.enter_floor(self.next);
        Go::Swap(Box::new(Arrive::new(game)))
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        for (at, play) in &self.noises {
            if (self.t..self.t + dt).contains(at) {
                game.sound.play(*play);
            }
        }
        self.t += dt;
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let picture = Rect { height: area.height - 6, ..area };
        if self.noises.is_empty() {
            self.noises = friends::noises(game, friends::wide(picture));
        }
        friends::draw_farewell(game, buf, picture, self.t);
        let row = |y: u16| Rect::new(area.x, picture.bottom() + y, area.width, 1);
        paint::center(buf, row(1), Line::styled(format!("You leave {} behind", game.floor().name), bold(paint::GOLD)));
        paint::center(buf, row(2), Line::styled(count(game), fg(paint::TEXT)));
        paint::center(buf, row(3), Line::styled(last_words(game), fg(paint::SOFT)));
        paint::keys(buf, Rect::new(area.x, area.bottom() - 1, area.width, 1), &[("any key", if self.t < OVER { "skip" } else { "go on" })]);
    }
}
