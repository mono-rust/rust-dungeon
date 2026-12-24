//! What happens after you faint. What it looks like is in `dragged.rs`.

use super::{Go, Screen};
use crate::dragged::{self, OVER, noises, words};
use crate::game::Game;
use crate::paint::{self, fg};
use crate::sound::{Air, Tune};
use crate::veil::Veil;
use ratatui::{buffer::Buffer, crossterm::event::KeyEvent, layout::Rect, text::Line};

#[derive(Default)]
pub struct Night {
    t: f32,
}

impl Screen for Night {
    fn air(&self, _game: &Game) -> Option<Air> {
        Some(Tune::Fire.calm())
    }

    fn veil(&self) -> Veil {
        Veil::Fade
    }

    fn key(&mut self, _key: KeyEvent, _game: &mut Game) -> Go {
        Go::Close
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        for (at, play) in noises() {
            if (self.t..self.t + dt).contains(&at) {
                game.sound.play(play);
            }
        }
        self.t += dt;
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let high = area.height - 5;
        dragged::draw(game, buf, Rect { height: high, ..area }, self.t);
        let (line, since) = words(self.t);
        let seen: String = line.chars().take((since * 45.0) as usize).collect();
        // Where the whole line would begin, so that it doesn't wander while it's written.
        let left = area.x + area.width.saturating_sub(line.chars().count() as u16) / 2;
        buf.set_line(left, area.y + high + 1, &Line::styled(seen, fg(paint::TEXT)), area.right() - left);
        paint::keys(buf, Rect::new(area.x, area.bottom() - 1, area.width, 1), &[("any key", if self.t < OVER { "skip" } else { "get up" })]);
    }
}
