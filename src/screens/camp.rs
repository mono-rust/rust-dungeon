//! The fire. Rest, or make a move stronger.

use super::{Go, Screen, go_on};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::parade::{Rest, draw_camp};
use crate::scrap;
use crate::sound::{Air, Noise, Tune};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};

const HONE_PRICE: usize = 3;

pub struct Camp {
    at: usize,
    line: String,
    /// Seconds until you hear the fire again.
    crackle: f32,
    rest: Rest,
}

impl Camp {
    pub fn new() -> Self {
        Self { crackle: 0.0, rest: Rest::Awake, at: 0, line: "Lint flies around the fire, a little too close for a moth.".into() }
    }

    /// Moves that can still be made stronger.
    fn plain_runes(game: &Game) -> Vec<String> {
        game.save.runes.iter().filter(|(_, honed)| !honed).map(|(id, _)| id.clone()).collect()
    }

    fn rest_price(game: &Game) -> usize {
        game.save.dungeon.as_ref().is_some_and(|d| d.rested) as usize
    }

    fn pick(&mut self, game: &mut Game) {
        if self.at == 0 {
            let price = Self::rest_price(game);
            if game.save.hp == game.save.max_hp {
                self.line = "You're not tired at all.".into();
            } else if game.save.shards < price {
                self.line = "The fire has burned low. A shard would wake it up, but you have none.".into();
            } else {
                game.save.shards -= price;
                game.save.hp = game.save.max_hp;
                if let Some(d) = &mut game.save.dungeon {
                    d.rested = true;
                }
                self.line = "You sleep like a rock. Nothing hurts any more.".into();
                self.rest = Rest::Asleep(0.0);
                game.sound.play(Noise::Sleep);
            }
        } else if let Some(id) = Self::plain_runes(game).get(self.at - 1).cloned() {
            if game.save.shards < HONE_PRICE {
                self.line = format!("That takes {HONE_PRICE} shards, and you have {}.", game.save.shards);
                return;
            }
            game.save.shards -= HONE_PRICE;
            if let Some(rune) = game.save.runes.iter_mut().find(|(r, _)| *r == id) {
                rune.1 = true;
            }
            self.at = 0;
            self.line = format!("{} glows brighter now.", scrap::rune_text(&id).title);
            self.rest = Rest::Honing(0.0);
            game.sound.play(Noise::Hone);
        }
        game.store();
    }
}

impl Screen for Camp {
    fn air(&self, _game: &Game) -> Option<Air> {
        Some(Tune::Fire.calm())
    }

    fn has_a_mark(&self) -> bool {
        true
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        let count = 1 + Self::plain_runes(game).len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.at = (self.at + count - 1) % count,
            KeyCode::Down | KeyCode::Char('j') => self.at = (self.at + 1) % count,
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Left => return Go::Close,
            _ if go_on(&key) => self.pick(game),
            _ => {}
        }
        Go::Stay
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        if let Rest::Asleep(t) | Rest::Honing(t) = &mut self.rest {
            *t += dt;
        }
        self.crackle -= dt;
        if self.crackle <= 0.0 {
            self.crackle = 1.5;
            game.sound.play(Noise::Fire);
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let width = area.width.min(78);
        let left = area.x + (area.width - width) / 2;
        let top = area.y + (area.height.saturating_sub(24)) / 2;
        draw_camp(game, buf, Rect::new(left, top, width, 10), self.rest);
        let words = Rect::new(left + 34, top + 2, width - 36, 6);
        let mut lines = vec![
            Line::from(vec![
                Span::styled("♥ ", bold(paint::RED)),
                Span::styled(format!("{} of {}", game.save.hp, game.save.max_hp), bold(paint::TEXT)),
                Span::styled(format!("    ◆ {}", game.save.shards), bold(paint::CYAN)),
            ]),
            Line::default(),
        ];
        lines.extend(paint::wrap(&self.line, words.width, fg(paint::TEXT)));
        paint::write(buf, words, lines);
        let inner = paint::panel(buf, Rect::new(left, top + 10, width, 13), "The fire", paint::EMBER);
        let rest = match Self::rest_price(game) {
            0 => "All your health back. Free, the first time on each floor".to_string(),
            n => format!("All your health back, for {n} shard"),
        };
        let mut rows = vec![("Rest".to_string(), rest)];
        for id in Self::plain_runes(game) {
            let t = scrap::rune_text(&id);
            rows.push((format!("Hone {}", t.key), format!("{HONE_PRICE} shards. {}: {}", t.title, t.honed)));
        }
        // Later on there are more moves than lines, so the list scrolls.
        let high = inner.height as usize;
        let first = (self.at + 1).saturating_sub(high);
        for (i, (what, more)) in rows.iter().enumerate().skip(first).take(high) {
            let y = inner.y + (i - first) as u16;
            let on = i == self.at;
            let style = if on { bold(paint::GOLD) } else { fg(paint::TEXT) };
            buf.set_string(inner.x + 1, y, format!("{} {what}", if on { "▶" } else { " " }), style);
            buf.set_line(inner.x + 16, y, &Line::from(paint::marked(more, fg(paint::SOFT))), inner.width - 17);
        }
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("↑ ↓", "choose"), ("Enter", "do it"), ("Esc", "walk on")]);
    }
}
