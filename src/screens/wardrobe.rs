//! What you own and what you wear. The figure on the left puts on whatever you look at.

use super::{Go, Screen, go_on};
use crate::content::{Gear, Slot};
use crate::game::Game;
use crate::gear;
use crate::paint::{self, bold, fg};
use crate::sound::Noise;
use crate::stage::{Look, Stage};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};

pub struct Wardrobe {
    at: usize,
    stage: Stage,
}

/// Everything you could have by now, slot by slot.
fn pieces(game: &Game) -> Vec<Gear> {
    let deepest = game.save.cleared.len() + 1;
    let mut all: Vec<Gear> = game.wardrobe.gear.iter().filter(|g| g.floor <= deepest || game.owns(&g.id)).cloned().collect();
    all.sort_by_key(|g| Slot::ALL.iter().position(|s| *s == g.slot));
    all
}

impl Wardrobe {
    pub fn new(game: &Game) -> Self {
        let at = pieces(game).iter().position(|g| game.owns(&g.id)).unwrap_or(0);
        let mut screen = Self { at, stage: Stage::new(game.look(), &[]) };
        screen.try_on(game);
        screen
    }

    fn try_on(&mut self, game: &Game) {
        if let Some(piece) = pieces(game).get(self.at) {
            self.stage.look = game.look_with(piece);
            self.stage.shows_shield = piece.slot == Slot::Shield;
        }
    }
}

pub(super) fn stars(n: usize) -> String {
    "★".repeat(n) + &"☆".repeat(3 - n.min(3))
}

/// A figure in a frame, in these clothes.
pub(super) fn draw_figure(stage: &mut Stage, look: Look, game: &Game, buf: &mut Buffer, area: Rect, title: &str) {
    stage.look = look;
    let inner = paint::panel(buf, area, title, paint::EDGE);
    stage.draw(&game.sprites, buf, inner, 0);
}

/// What there is to say about a piece.
pub(super) fn about(piece: &Gear, width: u16) -> Vec<Line<'static>> {
    let mut lines = paint::wrap(&piece.what, width, fg(paint::TEXT));
    if !piece.skill.is_empty() {
        let text = format!("«New move for your code:» `{}()`, {}. It works wherever you write `turn`, whatever you wear.", piece.skill, gear::what(&piece.skill));
        lines.extend(paint::wrap(&text, width, fg(paint::SOFT)));
    }
    lines
}

impl Screen for Wardrobe {
    fn has_a_mark(&self) -> bool {
        true
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        let all = pieces(game);
        let count = all.len().max(1);
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'i') => return Go::Close,
            KeyCode::Up | KeyCode::Char('k') => self.at = (self.at + count - 1) % count,
            KeyCode::Down | KeyCode::Char('j') => self.at = (self.at + 1) % count,
            _ if go_on(&key) => {
                if let Some(piece) = all.get(self.at).filter(|p| game.owns(&p.id)) {
                    game.wear(&piece.id);
                    game.sound.play(Noise::Paper);
                    if game.wears(&piece.id) {
                        self.stage.cheer();
                    }
                }
            }
            _ => {}
        }
        self.try_on(game);
        Go::Stay
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        self.stage.tick(dt);
        self.stage.sing(&mut game.sound);
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let all = pieces(game);
        let wide = (area.width * 3 / 8).min(48);
        let left = Rect { width: wide, height: area.height - 1, ..area };
        let look = self.stage.look.clone();
        draw_figure(&mut self.stage, look, game, buf, left, "You");
        let right = Rect { x: left.right(), width: area.width - wide, ..left };
        let own = game.save.gear.len();
        let inner = paint::panel(buf, right, &format!("Your gear, {own} of {}", all.len()), paint::GOLD);
        let inner = Rect::new(inner.x + 1, inner.y, inner.width - 2, inner.height);
        // The list, with a line for each place on your body.
        let mut rows: Vec<(Option<usize>, Line)> = Vec::new();
        let mut slot = None;
        for (i, piece) in all.iter().enumerate() {
            if slot != Some(piece.slot) {
                slot = Some(piece.slot);
                rows.push((None, Line::styled(piece.slot.name(), fg(paint::FAINT))));
            }
            let (mine, on) = (game.owns(&piece.id), i == self.at);
            let style = match (on, mine) {
                (true, _) => bold(paint::GOLD),
                (_, true) => fg(paint::TEXT),
                _ => fg(paint::FAINT),
            };
            let mark = if game.wears(&piece.id) { "✓" } else if mine { "·" } else { "?" };
            let mut spans = vec![
                Span::styled(format!("{} {mark} {:28}", if on { "▶" } else { " " }, piece.name), style),
                Span::styled(stars(piece.stars), fg(if mine { paint::GOLD } else { paint::FAINT })),
            ];
            if !piece.skill.is_empty() {
                spans.push(Span::styled(format!("  {}()", piece.skill), fg(paint::CYAN)));
            }
            rows.push((Some(i), Line::from(spans)));
        }
        let mut text = Vec::new();
        if let Some(piece) = all.get(self.at) {
            text = about(piece, inner.width);
            if !game.owns(&piece.id) {
                text.extend(paint::wrap(&gear::how(piece, game), inner.width, fg(paint::CYAN)));
            }
        }
        let low = (text.len() as u16).max(6).min(inner.height / 2);
        let high = (inner.height - low) as usize;
        let now = rows.iter().position(|(i, _)| *i == Some(self.at)).unwrap_or(0);
        let first = (now + 2).saturating_sub(high).min((rows.len() + 1).saturating_sub(high));
        for (y, (_, line)) in rows.iter().skip(first).take(high - 1).enumerate() {
            buf.set_line(inner.x, inner.y + y as u16, line, inner.width);
        }
        paint::write(buf, Rect { y: inner.bottom() - low, height: low, ..inner }, text);
        let owned = all.get(self.at).is_some_and(|p| game.owns(&p.id));
        let worn = all.get(self.at).is_some_and(|p| game.wears(&p.id));
        let mut keys = vec![("↑ ↓", "look")];
        if owned {
            keys.push(("Enter", if worn { "take it off" } else { "put it on" }));
        }
        keys.push(("Esc", "close"));
        paint::keys(buf, Rect::new(area.x, area.bottom() - 1, area.width, 1), &keys);
    }
}
