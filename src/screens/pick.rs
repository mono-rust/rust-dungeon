//! Choose who you are: two fighters, and you're one of them.

use super::{Go, Screen, arrive::Arrive, go_on, map::Map};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::sound::Noise;
use crate::stage::{Look, Stage};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::Line,
};

const WHO: [&str; 2] = ["her", "him"];

pub struct Pick {
    at: usize,
    stages: [Stage; 2],
}

impl Pick {
    pub fn new(game: &Game) -> Self {
        let at = WHO.iter().position(|w| *w == game.save.hero).unwrap_or(0);
        let mut screen = Self { at, stages: WHO.map(|w| Stage::new(Look::plain(&format!("head-{w}")), &[])) };
        screen.stages[at].cheer();
        screen
    }

    fn turn_to(&mut self, at: usize) {
        if at != self.at {
            self.stages[self.at].stand_up();
            self.at = at;
            self.stages[at].cheer();
        }
    }
}

impl Screen for Pick {
    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        match key.code {
            KeyCode::Left | KeyCode::Char('h' | 'a' | '1') => self.turn_to(0),
            KeyCode::Right | KeyCode::Char('l' | 'd' | '2') => self.turn_to(1),
            KeyCode::Tab => self.turn_to(1 - self.at),
            KeyCode::Esc => return Go::Close,
            _ if go_on(&key) => {
                game.save.hero = WHO[self.at].to_string();
                let new = game.save.dungeon.is_none();
                if new {
                    game.enter_floor(1);
                }
                game.store();
                game.sound.play(if new { Noise::Fall } else { Noise::Pick });
                return if new { Go::Swap(Box::new(Arrive::new(game))) } else { Go::Swap(Box::new(Map::new())) };
            }
            _ => {}
        }
        Go::Stay
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        for stage in &mut self.stages {
            stage.tick(dt);
            stage.sing(&mut game.sound);
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let top = area.y + area.height.saturating_sub(24) / 3;
        let line = |y: u16| Rect::new(area.x, y, area.width, 1);
        paint::center(buf, line(top + 1), Line::styled("Choose who you are", bold(paint::GOLD)));
        let words = "This only changes how you look. All the things you find to wear fit both.";
        paint::center(buf, line(top + 2), Line::styled(words, fg(paint::SOFT)));
        let high = area.height.saturating_sub(top - area.y + 7).min(24);
        let wide = 44.min(area.width / 2 - 2);
        let left = area.x + area.width / 2 - wide - 1;
        for (i, stage) in self.stages.iter_mut().enumerate() {
            let frame = Rect::new(left + i as u16 * (wide + 2), top + 4, wide, high);
            let on = i == self.at;
            let inner = paint::panel(buf, frame, ["Her", "Him"][i], if on { paint::GOLD } else { paint::EDGE });
            stage.draw(&game.sprites, buf, inner, 1);
        }
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("← →", "look"), ("Enter", "choose"), ("Esc", "back")]);
    }
}
