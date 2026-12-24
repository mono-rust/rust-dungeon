//! The fire. Rest, or make a move stronger. What resting looks like is in `campfire.rs`.

use super::{Go, Screen, go_on};
use crate::campfire::{self, Evening};
use crate::game::Game;
use crate::paint::{self, bold, fg};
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
    evening: Option<Evening>,
    /// How many seconds ago you've made a move stronger.
    honed: Option<f32>,
}

impl Camp {
    pub fn new() -> Self {
        Self { crackle: 0.0, evening: None, honed: None, at: 0, line: "Lint flies around the fire, a little too close for a moth.".into() }
    }

    /// Moves that can still be made stronger.
    fn plain_runes(game: &Game) -> Vec<String> {
        game.save.runes.iter().filter(|(_, honed)| !honed).map(|(id, _)| id.clone()).collect()
    }

    fn rest_price(game: &Game) -> usize {
        game.save.dungeon.as_ref().is_some_and(|d| d.rested) as usize
    }

    fn sit_down(&mut self, game: &mut Game, tired: bool) {
        self.evening = Some(Evening::new(game, game.save.evenings, tired));
        self.honed = None;
        game.save.evenings += 1;
    }

    fn get_up(&mut self) {
        if let Some(evening) = self.evening.take() {
            self.line = evening.last_words();
        }
    }

    fn pick(&mut self, game: &mut Game) {
        if self.at == 0 {
            let price = Self::rest_price(game);
            if game.save.hp == game.save.max_hp {
                // Not tired. Then it's only for the fun of it, and costs nothing.
                self.sit_down(game, false);
            } else if game.save.shards < price {
                self.line = "A rest costs a shard now, and you have none.".into();
            } else {
                game.save.shards -= price;
                game.save.hp = game.save.max_hp;
                if let Some(d) = &mut game.save.dungeon {
                    d.rested = true;
                }
                self.sit_down(game, true);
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
            self.line = format!("{} is stronger now.", scrap::rune_text(&id).title);
            self.honed = Some(0.0);
            game.sound.play(Noise::Hone);
        }
        game.store();
    }
}

impl Screen for Camp {
    fn air(&self, _game: &Game) -> Option<Air> {
        Some(self.evening.as_ref().map_or(Tune::Fire.calm(), Evening::air))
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
            _ if go_on(&key) && self.evening.is_some() => self.get_up(),
            _ if go_on(&key) => self.pick(game),
            _ => {}
        }
        Go::Stay
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        if let Some(t) = &mut self.honed {
            *t += dt;
        }
        if self.evening.as_mut().is_some_and(|e| !e.tick(dt, &mut game.sound)) {
            self.get_up();
        }
        self.crackle -= dt;
        if self.crackle <= 0.0 {
            self.crackle = 1.5;
            game.sound.play(Noise::Fire);
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        // With a lot of room every dot is twice as big.
        let scale = if area.width >= 134 && area.height >= 36 { 2 } else { 1 };
        let width = area.width.min([78, 132][scale as usize - 1]);
        let left = area.x + (area.width - width) / 2;
        let high = 10 * scale;
        let top = area.y + area.height.saturating_sub(high + 14) / 2;
        campfire::draw(game, buf, Rect::new(left, top, width, high), self.evening.as_ref(), self.honed);
        let from = campfire::WORDS * scale;
        let words = Rect::new(left + from, top + 1, width - from - 1, high - 1);
        let mut lines = vec![
            Line::from(vec![
                Span::styled("♥ ", bold(paint::RED)),
                Span::styled(format!("{} of {}", game.save.hp, game.save.max_hp), bold(paint::TEXT)),
                Span::styled(format!("    ◆ {}", game.save.shards), bold(paint::CYAN)),
            ]),
            Line::default(),
        ];
        let line = self.evening.as_ref().map_or(self.line.clone(), Evening::words);
        lines.extend(paint::wrap(&line, words.width, fg(paint::TEXT)));
        paint::write(buf, words, lines);
        let inner = paint::panel(buf, Rect::new(left, top + high, width, 13), "The fire", paint::EMBER);
        let rest = match Self::rest_price(game) {
            _ if game.save.hp == game.save.max_hp => "You're not tired. Sit down anyway, that's always free".to_string(),
            0 => "All your health back. Free, the first time on each floor".to_string(),
            n => format!("All your health back, for {n} shard"),
        };
        let mut row = |y: u16, i: usize, what: &str, more: &str| {
            let on = i == self.at;
            let style = if on { bold(paint::GOLD) } else { fg(paint::TEXT) };
            buf.set_string(inner.x + 1, y, format!("{} {what}", if on { "▶" } else { " " }), style);
            buf.set_line(inner.x + 12, y, &Line::from(paint::marked(more, fg(paint::SOFT))), inner.width - 13);
        };
        row(inner.y, 0, "Rest", &rest);
        let moves = Self::plain_runes(game);
        if !moves.is_empty() {
            // Later on there are more moves than lines, so the list scrolls.
            let list = Rect { y: inner.y + 3, height: inner.height - 3, ..inner };
            let high = list.height as usize;
            let first = self.at.saturating_sub(high).min(moves.len().saturating_sub(high));
            for (i, id) in moves.iter().enumerate().skip(first).take(high) {
                let t = scrap::rune_text(id);
                row(list.y + (i - first) as u16, i + 1, t.key, &format!("{}: {}", t.title, t.honed));
            }
            let text = format!("Make a move stronger, {HONE_PRICE} shards each:");
            buf.set_string(inner.x + 1, inner.y + 2, text, fg(paint::CYAN));
            // So that you know there's more where you can't see it.
            let hidden = moves.len().saturating_sub(first + high);
            for (n, y, arrow) in [(first, inner.y + 2, "▲"), (hidden, inner.bottom(), "▼")] {
                if n > 0 {
                    buf.set_string(inner.right().saturating_sub(12), y, format!(" {arrow} {n} more "), fg(paint::GOLD));
                }
            }
        }
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("↑ ↓", "choose"), ("Enter", if self.evening.is_some() { "get up" } else { "do it" }), ("Esc", "walk on")]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use ratatui::crossterm::event::KeyModifiers;

    fn enter(camp: &mut Camp, game: &mut Game) {
        camp.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE), game);
    }

    fn at_the_fire() -> (Camp, Game) {
        let mut game = Game::new(None, Rng::new(3)).unwrap();
        game.enter_floor(1);
        (game.save.hp, game.save.shards) = (3, 5);
        (Camp::new(), game)
    }

    /// The first rest on a floor is free, the next one costs a shard, and just sitting there never costs anything.
    #[test]
    fn sitting_down_for_fun_is_free_and_gives_nothing() {
        let (mut camp, mut game) = at_the_fire();
        enter(&mut camp, &mut game);
        assert_eq!((game.save.hp, game.save.shards), (game.save.max_hp, 5));
        assert!(camp.evening.is_some());
        enter(&mut camp, &mut game);
        assert!(camp.evening.is_none(), "Enter ends it at any moment");
        for _ in 0..10 {
            enter(&mut camp, &mut game);
            enter(&mut camp, &mut game);
        }
        assert_eq!((game.save.hp, game.save.shards, game.save.evenings), (game.save.max_hp, 5, 11));
        game.save.hp = 3;
        enter(&mut camp, &mut game);
        assert_eq!((game.save.hp, game.save.shards), (game.save.max_hp, 4));
    }

    #[test]
    fn an_evening_ends_by_itself_and_its_last_words_stay() {
        let (mut camp, mut game) = at_the_fire();
        enter(&mut camp, &mut game);
        for _ in 0..200 {
            camp.tick(&mut game, 0.1);
        }
        assert!(camp.evening.is_none());
        assert!(camp.line.ends_with("You have all your health back."), "{}", camp.line);
    }
}
