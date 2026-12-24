//! The guide inside the game: everything that you wouldn't guess, from `content/guide.toml`.

use super::{Go, Screen, go_on};
use crate::content::{self, Entry};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::sound::Noise;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    style::Color,
    text::{Line, Span},
};

pub struct Guide {
    entries: Vec<Entry>,
    at: usize,
    scroll: usize,
}

/// What stands around on the map, and what it is.
const SIGNS: &[(&str, Color, &str)] = &[
    ("@†", paint::GOLD, "you"),
    ("▟▙", paint::CYAN, "a glowing stone: a new idea"),
    ("òó", paint::EMBER, "a guard: beat it to open the door"),
    ("◣◢", paint::RED, "the boss of the floor"),
    ("▚▚", paint::GREEN, "the stairs down"),
    ("••", paint::RED, "a scrap: a quick fight, no typing"),
    ("°°", paint::CYAN, "a stray, with a problem of its own"),
    ("ÒÓ", paint::PURPLE, "sits on a treasure, and is harder"),
    ("▣▣", paint::BLUE, "a golem: does what your code says"),
    ("◢◣", paint::EMBER, "a fire: rest, or strengthen a move"),
    ("▀┳", paint::SOFT, "the forge, and the ring"),
    ("▤ ", paint::GOLD, "a page from somebody's diary"),
    ("()", paint::SOFT, "a hole: jump straight to the boss"),
    ("~~", paint::FAINT, "something scratched into the floor"),
];

impl Guide {
    pub fn new() -> Self {
        Self { entries: content::guide(), at: 0, scroll: 0 }
    }

    /// Open at the signs, for somebody who stands on the map and wonders.
    pub fn signs() -> Self {
        let mut guide = Self::new();
        guide.at = guide.entries.iter().position(|e| e.signs).unwrap_or(0);
        guide
    }
}

/// An entry as lines for a page of this width.
pub(super) fn page(entry: &Entry, width: u16) -> Vec<Line<'static>> {
    let mut lines = vec![Line::styled(entry.title.clone(), bold(paint::GOLD)), Line::default()];
    if entry.signs {
        let say = "Go close to something and you see its name. `z` shows the whole map, where everybody has a sign:";
        lines.extend(paint::wrap(say, width, fg(paint::TEXT)));
        lines.push(Line::default());
        lines.extend(SIGNS.iter().map(|(sign, color, what)| {
            Line::from(vec![Span::styled(format!("{sign}  "), bold(*color)), Span::styled(*what, fg(paint::TEXT))])
        }));
        return lines;
    }
    let parts = [
        paint::wrap(&entry.say, width, fg(paint::TEXT)),
        entry.show.trim_matches('\n').lines().map(|l| Line::from(paint::marked(l, fg(paint::SOFT)))).collect(),
        paint::wrap(&entry.after, width, fg(paint::TEXT)),
    ];
    for part in parts.into_iter().filter(|p| p.iter().any(|l| l.width() > 0)) {
        if lines.len() > 2 {
            lines.push(Line::default());
        }
        lines.extend(part);
    }
    lines
}

impl Screen for Guide {
    fn has_a_mark(&self) -> bool {
        true
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        let count = self.entries.len();
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | '?') => return Go::Close,
            KeyCode::Up | KeyCode::Left | KeyCode::Char('k') => self.at = (self.at + count - 1) % count,
            KeyCode::Down | KeyCode::Right | KeyCode::Char('j') => self.at = (self.at + 1) % count,
            // Read on, and after the last page you're done.
            _ if go_on(&key) && self.at + 1 == count => return Go::Close,
            _ if go_on(&key) => {
                self.at += 1;
                game.sound.play(Noise::Page);
            }
            _ => {}
        }
        Go::Stay
    }

    fn draw(&mut self, _game: &Game, buf: &mut Buffer, area: Rect) {
        let body = Rect { height: area.height - 1, ..area };
        let list = paint::panel(buf, Rect { width: 30, ..body }, "How it works", paint::EDGE);
        let right = paint::panel(buf, Rect { x: body.x + 30, width: body.width - 30, ..body }, "", paint::EDGE);
        // In a wide window a line isn't longer than one likes to read.
        let right = Rect::new(right.x + 1, right.y, (right.width - 2).min(72), right.height);
        let high = list.height as usize;
        self.scroll = self.scroll.clamp((self.at + 1).saturating_sub(high), self.at);
        for (i, entry) in self.entries.iter().enumerate().skip(self.scroll).take(high) {
            let on = i == self.at;
            let style = if on { bold(paint::GOLD) } else { fg(paint::TEXT) };
            let text = format!("{} {}", if on { "▶" } else { " " }, entry.title);
            buf.set_stringn(list.x, list.y + (i - self.scroll) as u16, text, list.width as usize, style);
        }
        if self.scroll + high < self.entries.len() {
            buf.set_string(list.right() - 1, list.bottom() - 1, "▼", fg(paint::SOFT));
        }
        paint::write(buf, right, page(&self.entries[self.at], right.width));
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("↑ ↓", "choose"), ("Enter", "read on"), ("Esc", "close")]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 80 by 24 is the smallest window: 46 letters and 21 lines for a page.
    #[test]
    fn every_page_fits_into_the_smallest_window() {
        let mut titles = Vec::new();
        for entry in content::guide() {
            let lines = page(&entry, 46);
            let wide = lines.iter().map(Line::width).max().unwrap();
            println!("{:28} {:2} lines, {wide} wide", entry.title, lines.len());
            assert!(lines.len() <= 21, "{}: {} lines", entry.title, lines.len());
            assert!(wide <= 46, "{}: {wide} letters", entry.title);
            assert!(entry.title.chars().count() <= 26, "{} doesn't fit into the list", entry.title);
            assert!(!titles.contains(&entry.title), "{} is there twice", entry.title);
            titles.push(entry.title);
        }
        assert!(titles.len() <= 24, "the list is getting long");
    }

    /// Whoever adds a key to the map or to a fight also says what it does.
    #[test]
    fn every_key_is_explained() {
        let all: String = content::guide().iter().map(|e| format!("{} {} {}", e.say, e.show, e.after)).collect();
        for (key, _) in crate::screens::map::KEYS.iter().filter(|(k, _)| !["arrows", "?"].contains(k)) {
            assert!(all.contains(&format!("`{key}`")), "nobody says what `{key}` does on the map");
        }
        for key in ["R", "T", "G", "N", "L", "O", "S", "Z"] {
            assert!(all.contains(&format!("Ctrl+{key}")), "nobody says what Ctrl+{key} does");
        }
    }
}
