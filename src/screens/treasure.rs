//! You've won something to wear. First you see where it comes from, and then you see it on yourself.

use super::{Go, Screen, go_on, wardrobe::{about, draw_figure}};
use crate::content::{Fight, Gear};
use crate::finds::{self, Find, OVER};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::sound::Noise;
use crate::stage::Stage;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::Line,
};
use std::collections::VecDeque;

pub struct Treasure {
    pieces: VecDeque<Gear>,
    stage: Stage,
    /// How long the film has been running. Without one, you're looking at yourself.
    film: Option<f32>,
}

/// Where to go after a fight: here if it brought something, or back.
pub fn after(fight: &Fight, game: &mut Game) -> Go {
    let pieces = game.earn(fight);
    if pieces.is_empty() {
        return Go::Close;
    }
    Go::Swap(Box::new(Treasure { pieces: pieces.into(), stage: Stage::new(game.look(), &[]), film: Some(0.0) }))
}

impl Screen for Treasure {
    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        if self.film.is_some() {
            self.film = None;
            self.stage.cheer();
            game.sound.play(Noise::Boost);
            return Go::Stay;
        }
        let put_on = go_on(&key);
        if !put_on && key.code != KeyCode::Esc {
            return Go::Stay;
        }
        if let Some(piece) = self.pieces.pop_front()
            && put_on
            && !game.wears(&piece.id)
        {
            game.wear(&piece.id);
        }
        if self.pieces.is_empty() {
            return Go::Close;
        }
        self.stage.cheer();
        game.sound.play(Noise::Boost);
        Go::Stay
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        if let (Some(t), Some(piece)) = (self.film, self.pieces.front()) {
            for (at, play) in Find::of(piece).noises() {
                if (t..t + dt).contains(&at) {
                    game.sound.play(play);
                }
            }
            self.film = Some(t + dt).filter(|t| *t < OVER);
            if self.film.is_none() {
                self.stage.cheer();
            }
            return Go::Stay;
        }
        self.stage.tick(dt);
        self.stage.sing(&mut game.sound);
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let Some(piece) = self.pieces.front() else { return };
        if let Some(t) = self.film {
            let high = area.height - 5;
            finds::draw(game, buf, Rect { height: high, ..area }, piece, t);
            let what = match Find::of(piece) {
                Find::Made => "You make it yourself, with three good blows.",
                Find::Found => "There's a chest, and something in there can't wait to get out.",
            };
            paint::center(buf, Rect::new(area.x, area.y + high + 1, area.width, 1), Line::styled(what, fg(paint::SOFT)));
            paint::keys(buf, Rect::new(area.x, area.bottom() - 1, area.width, 1), &[("any key", "skip")]);
            return;
        }
        let wide = 66.min(area.width);
        let left = area.x + (area.width - wide) / 2;
        let high = (area.height - 10).min(22);
        let top = area.y + (area.height - 1).saturating_sub(high + 9) / 2;
        draw_figure(&mut self.stage, game.look_with(piece), game, buf, Rect::new(left, top, wide, high), "Yours now");
        paint::center(buf, Rect::new(left, top + high, wide, 1), Line::styled(piece.name.clone(), bold(paint::GOLD)));
        let lines = about(piece, wide - 4);
        paint::write(buf, Rect::new(left + 2, top + high + 2, wide - 4, 7), lines);
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("Enter", "put it on"), ("Esc", "keep it for later")]);
        let more = self.pieces.len() - 1;
        if more > 0 {
            buf.set_string(left, area.bottom() - 2, format!("And {more} more."), fg(paint::SOFT));
        }
    }
}
