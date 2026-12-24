//! Your bag: which moves you carry into a scrap. There's room for six.
//!
//! Next to the list there's a knight made of straw. Whatever move you look at, you try it on him.

use super::{Go, Screen, go_on, scrap::how};
use crate::game::{BAG, Game};
use crate::paint::{self, bold, fg};
use crate::scrap;
use crate::sound::Noise;
use crate::stage::{Blow, Stage};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};

/// Seconds from one try to the next.
const AGAIN: f32 = 2.6;
/// How many letters wide the window has to be for the straw knight, and how much of it the list gets then.
const ROOM: u16 = 76;
const LIST: u16 = 32;

pub struct Bag {
    at: usize,
    line: String,
    /// You and the straw knight.
    corner: Option<Stage>,
    /// The move you tried last, how long ago that was, and whether you've heard it already.
    tried: Option<usize>,
    since: f32,
    heard: bool,
}

impl Bag {
    pub fn new() -> Self {
        Self { at: 0, line: "Six moves fit in a scrap. The numbers are the keys they will be on.".to_string(), corner: None, tried: None, since: AGAIN - 0.4, heard: false }
    }

    fn look_at(&mut self, at: usize) {
        self.at = at;
        // Whoever runs down the list doesn't want to see them all.
        self.since = AGAIN - 0.25;
    }

    /// Does the move that you're looking at, on somebody who doesn't mind.
    fn try_it(&mut self, id: &str) {
        let Some(stage) = &mut self.corner else { return };
        let text = scrap::rune_text(id);
        stage.charm(id, text.key, 0, false);
        match in_short(id) {
            Short::Hits(n) => {
                let blow = Blow { text: if n > 0 { format!("-{n}") } else { text.title.to_lowercase() }, color: paint::GOLD, left: 1.0 - n as f32 / 40.0, weight: n as f32 / 20.0, stopped: false };
                stage.attack(0, how(id), blow);
            }
            Short::Guards(n) => {
                stage.guard(n as f32 / 14.0);
                stage.over_hero(format!("+{n} guard"), paint::CYAN);
            }
            Short::Waits => stage.over_hero(text.title.to_lowercase(), paint::PURPLE),
        }
    }
}

/// What you see of a move at first sight.
#[derive(Debug, PartialEq)]
enum Short {
    Hits(i32),
    Guards(i32),
    /// Nothing yet. It's for later.
    Waits,
}

/// Reads it from the words that explain the move, so it's right for new moves as well.
fn in_short(id: &str) -> Short {
    let what = scrap::rune_text(id).what;
    let words: Vec<&str> = what.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric())).collect();
    let near = |of: &[&str]| {
        let at = words.iter().position(|w| of.contains(w))?;
        // The number may stand in front of the word or behind it: "9 damage", "guard 9".
        [at + 1, at + 2, at.wrapping_sub(1)].iter().find_map(|i| words.get(*i)?.parse::<i32>().ok())
    };
    let later = ["trait", "default", "stay", "lazy", "next", "closure", "question", "letelse", "silent", "fn", "forever", "planb"];
    match () {
        _ if later.contains(&id) => Short::Waits,
        _ if matches!(crate::charm::way(id), crate::charm::Way::Rises) => near(&["guard", "guards", "Guard"]).map_or_else(|| Short::Hits(near(&["damage", "Hits"]).unwrap_or(0)), Short::Guards),
        _ => Short::Hits(near(&["damage", "hits", "loses"]).unwrap_or(0)),
    }
}

impl Screen for Bag {
    fn has_a_mark(&self) -> bool {
        true
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        let count = game.save.runes.len();
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'b') => {
                game.store();
                return Go::Close;
            }
            _ if count == 0 => {}
            KeyCode::Up | KeyCode::Char('k') => self.look_at((self.at + count - 1) % count),
            KeyCode::Down | KeyCode::Char('j') => self.look_at((self.at + 1) % count),
            _ if go_on(&key) => {
                let id = game.save.runes[self.at].0.clone();
                let title = scrap::rune_text(&id).title;
                game.sound.play(Noise::Paper);
                if let Some(i) = game.save.bag.iter().position(|b| *b == id) {
                    game.save.bag.remove(i);
                    self.line = format!("{title} stays behind.");
                } else if game.save.bag.len() == BAG {
                    self.line = "It's full. Take something out first.".into();
                } else {
                    game.save.bag.push(id);
                    self.line = format!("{title} comes along.");
                }
            }
            _ => {}
        }
        Go::Stay
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        let stage = self.corner.get_or_insert_with(|| Stage::new(game.look(), &["straw-knight"]));
        stage.tick(dt);
        self.since += dt;
        if self.since >= AGAIN {
            stage.foes[0].health = 1.0;
            stage.guard(0.0);
            self.since = 0.0;
            // You hear it once. After that it would drive you mad.
            self.heard = self.tried == Some(self.at);
            self.tried = Some(self.at);
            if let Some((id, _)) = game.save.runes.get(self.at).cloned() {
                self.try_it(&id);
            }
        }
        if let Some(stage) = &mut self.corner {
            if self.heard { stage.hush() } else { stage.sing(&mut game.sound) }
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let title = format!("Your bag, {} of {BAG}", game.save.bag.len());
        let outer = Rect::new(area.x, area.y, area.width, area.height - 1);
        let inner = paint::panel(buf, outer, &title, paint::PURPLE);
        let inner = Rect::new(inner.x + 1, inner.y, inner.width - 2, inner.height);
        paint::write(buf, inner, paint::wrap(&self.line, inner.width, fg(paint::SOFT)));
        let wide = inner.width >= ROOM;
        let list = Rect { width: if wide { LIST } else { inner.width }, ..inner };
        let high = inner.height as usize - if wide { 2 } else { 7 };
        let first = (self.at + 1).saturating_sub(high);
        for (row, (id, honed)) in game.save.runes.iter().enumerate().skip(first).take(high) {
            let y = list.y + 2 + (row - first) as u16;
            let text = scrap::rune_text(id);
            let place = game.save.bag.iter().position(|b| b == id);
            let on = row == self.at;
            if on {
                for x in list.left()..list.right() {
                    buf[(x, y)].set_bg(paint::RAISED);
                }
            }
            let carried = place.is_some();
            let line = Line::from(vec![
                Span::styled(if on { "▶ " } else { "  " }, bold(paint::GOLD)),
                Span::styled(place.map_or("·  ".to_string(), |p| format!("{}  ", p + 3)), bold(paint::GOLD)),
                Span::styled(format!("{:8}", text.key), if carried { bold(paint::PURPLE) } else { fg(paint::FAINT) }),
                Span::styled(format!("{}{}", text.title, if *honed { "+" } else { "" }), if carried { bold(paint::TEXT) } else { fg(paint::SOFT) }),
            ]);
            buf.set_line(list.x, y, &line, list.width);
        }
        if let Some((id, honed)) = game.save.runes.get(self.at) {
            let text = scrap::rune_text(id);
            let what = if *honed { format!("{} «Stronger:» {}", text.what, text.honed) } else { format!("{} ‹Stronger: {}›", text.what, text.honed) };
            let mut below = Rect::new(inner.x, inner.bottom() - 4, inner.width, 4);
            if wide {
                below = Rect::new(list.right() + 2, inner.bottom() - 5, inner.width - LIST - 2, 5);
                // The straw knight stands on what's said about the move. Not too high, or he'd stand in an empty hall.
                let room = Rect { y: inner.y + 2, height: inner.height.saturating_sub(8).min(18), ..below };
                if let Some(stage) = self.corner.as_mut().filter(|_| room.height >= 9) {
                    stage.draw(&game.sprites, buf, room, 0);
                    below.y = room.bottom() + 1;
                }
            }
            paint::write(buf, below, paint::wrap(&what, below.width, fg(paint::TEXT)));
        } else {
            let text = "No moves yet. Beat a guard with code, and what you used becomes a move.";
            paint::write(buf, Rect::new(inner.x, inner.y + 2, inner.width, 2), paint::wrap(text, inner.width, fg(paint::TEXT)));
        }
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("↑ ↓", "look"), ("Enter", "in or out"), ("Esc", "close")]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_shows_what_the_words_say() {
        assert_eq!(in_short("struct"), Short::Hits(5));
        assert_eq!(in_short("trait"), Short::Waits);
        assert_eq!(in_short("holds"), Short::Guards(7));
        assert_eq!(in_short("belt"), Short::Hits(7));
    }
}
