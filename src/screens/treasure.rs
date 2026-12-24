//! You've won something to wear. First you see it on yourself.

use super::{Go, Screen, go_on, wardrobe::{about, draw_figure}};
use crate::content::{Fight, Gear};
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
}

/// Where to go after a fight: here if it brought something, or back.
pub fn after(fight: &Fight, game: &mut Game) -> Go {
    let pieces = game.earn(fight);
    if pieces.is_empty() {
        return Go::Close;
    }
    let mut stage = Stage::new(game.look(), &[]);
    stage.cheer();
    game.sound.play(Noise::Treasure);
    Go::Swap(Box::new(Treasure { pieces: pieces.into(), stage }))
}

impl Screen for Treasure {
    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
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
        self.stage.tick(dt);
        self.stage.sing(&mut game.sound);
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let Some(piece) = self.pieces.front() else { return };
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
