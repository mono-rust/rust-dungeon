//! Your bag: which moves you carry into a scrap. There's room for six.

use super::{Go, Screen, go_on};
use crate::game::{BAG, Game};
use crate::paint::{self, bold, fg};
use crate::scrap;
use crate::sound::Noise;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};

pub struct Bag {
    at: usize,
    line: String,
}

impl Bag {
    pub fn new() -> Self {
        Self { at: 0, line: "Six moves fit in a scrap. The numbers are the keys they will be on.".to_string() }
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
            KeyCode::Up | KeyCode::Char('k') => self.at = (self.at + count - 1) % count,
            KeyCode::Down | KeyCode::Char('j') => self.at = (self.at + 1) % count,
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

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let title = format!("Your bag, {} of {BAG}", game.save.bag.len());
        let outer = Rect::new(area.x, area.y, area.width, area.height - 1);
        let inner = paint::panel(buf, outer, &title, paint::PURPLE);
        let inner = Rect::new(inner.x + 1, inner.y, inner.width - 2, inner.height);
        paint::write(buf, inner, paint::wrap(&self.line, inner.width, fg(paint::SOFT)));
        let high = inner.height as usize - 7;
        let first = (self.at + 1).saturating_sub(high);
        for (row, (id, honed)) in game.save.runes.iter().enumerate().skip(first).take(high) {
            let y = inner.y + 2 + (row - first) as u16;
            let text = scrap::rune_text(id);
            let place = game.save.bag.iter().position(|b| b == id);
            let on = row == self.at;
            if on {
                for x in inner.left()..inner.right() {
                    buf[(x, y)].set_bg(paint::RAISED);
                }
            }
            let carried = place.is_some();
            let line = Line::from(vec![
                Span::styled(if on { "▶ " } else { "  " }, bold(paint::GOLD)),
                Span::styled(place.map_or("·  ".to_string(), |p| format!("{}  ", p + 3)), bold(paint::GOLD)),
                Span::styled(format!("{:7}", text.key), if carried { bold(paint::PURPLE) } else { fg(paint::FAINT) }),
                Span::styled(format!("{}{}", text.title, if *honed { "+" } else { "" }), if carried { bold(paint::TEXT) } else { fg(paint::SOFT) }),
            ]);
            buf.set_line(inner.x, y, &line, inner.width);
        }
        if let Some((id, honed)) = game.save.runes.get(self.at) {
            let text = scrap::rune_text(id);
            let what = if *honed { format!("{} «Stronger:» {}", text.what, text.honed) } else { format!("{} ‹Stronger: {}›", text.what, text.honed) };
            let lines = paint::wrap(&what, inner.width, fg(paint::TEXT));
            paint::write(buf, Rect::new(inner.x, inner.bottom() - 4, inner.width, 4), lines);
        } else {
            let text = "No moves yet. Beat a guard with code, and what you used becomes a move.";
            paint::write(buf, Rect::new(inner.x, inner.y + 2, inner.width, 2), paint::wrap(text, inner.width, fg(paint::TEXT)));
        }
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("↑ ↓", "look"), ("Enter", "in or out"), ("Esc", "close")]);
    }
}
