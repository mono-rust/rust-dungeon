//! The first time you meet a boss. What it looks like is in `entrance.rs`.

use super::{Go, Screen, Voice, duel::Duel};
use crate::content::Fight;
use crate::entrance::{self, Come, NAMED, OVER};
use crate::game::Game;
use crate::paint::{self, fg};
use crate::sound::{Air, Tune};
use crate::veil::Veil;
use ratatui::{
    buffer::Buffer,
    crossterm::event::KeyEvent,
    layout::Rect,
};

pub struct Entrance {
    /// All parts of the boss, for the fight afterwards.
    stages: Vec<Fight>,
    t: f32,
    voice: Voice,
}

/// The boss of this floor: with its entrance if you haven't seen it, or straight to the fight.
pub fn meet(stages: Vec<Fight>, game: &mut Game) -> Box<dyn Screen> {
    let floor = game.floor().number;
    if stages.is_empty() || game.save.entrances.contains(&floor) {
        return Box::new(Duel::boss(stages, game));
    }
    game.save.entrances.push(floor);
    Box::new(Entrance { stages, t: 0.0, voice: Voice::default() })
}

impl Screen for Entrance {
    fn air(&self, game: &Game) -> Option<Air> {
        let tune = Tune::Boss(game.floor().number as u32);
        // The drums come in with the name.
        Some(if self.t < NAMED { tune.calm() } else { tune.lively() })
    }

    fn veil(&self) -> Veil {
        Veil::Circle
    }

    fn key(&mut self, _key: KeyEvent, game: &mut Game) -> Go {
        if self.t < OVER {
            // Seen enough. The words stay until the next key.
            self.t = OVER;
            self.voice.hurry();
            return Go::Stay;
        }
        Go::Swap(Box::new(Duel::boss(std::mem::take(&mut self.stages), game)))
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        let before = self.t;
        self.t += dt;
        let sprite = &self.stages[0].sprite;
        for (at, play) in Come::of(sprite).noises(sprite) {
            if (before..self.t).contains(&at) {
                game.sound.play(play);
            }
        }
        if self.t > NAMED + 0.6 {
            self.voice.tick(dt * 0.5, game);
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let boss = &self.stages[0];
        let width = area.width.min(70);
        let words = paint::wrap(&boss.enter, width, fg(paint::TEXT));
        let high = area.height - 1 - (words.len() as u16).max(3) - 2;
        entrance::draw(game, buf, Rect { height: high, ..area }, &boss.sprite, &boss.name, self.t);
        let place = Rect::new(area.x + (area.width - width) / 2, area.y + high + 1, width, area.height - high - 2);
        paint::write(buf, place, self.voice.cut(words));
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("any key", if self.t < OVER { "skip" } else { "go on" })]);
    }
}
