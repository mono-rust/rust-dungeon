//! The two pages behind a lesson: "Read more", which explains the idea in more depth, and
//! "Reference", which points to the official Rust documentation.

use super::{Go, Screen, open_page};
use crate::content::{DOCS_HOME, Lesson};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};

enum Page {
    More,
    Reference { at: usize, note: String },
}

pub struct Reader {
    lesson: Lesson,
    page: Page,
    scroll: usize,
    /// Set while drawing, so that scrolling can stop at the end.
    longest: usize,
}

impl Reader {
    pub fn more(lesson: &Lesson) -> Self {
        Self { lesson: lesson.clone(), page: Page::More, scroll: 0, longest: 0 }
    }

    pub fn reference(lesson: &Lesson) -> Self {
        let page = Page::Reference { at: 0, note: String::new() };
        Self { lesson: lesson.clone(), page, scroll: 0, longest: 0 }
    }

    fn more_lines(&self, width: u16) -> Vec<Line<'static>> {
        let mut lines = Vec::new();
        for block in &self.lesson.more {
            lines.extend(paint::wrap(&block.say, width, fg(paint::TEXT)));
            lines.push(Line::default());
            if let Some(code) = &block.code {
                for line in paint::code(code.trim_matches('\n')) {
                    let mut spans = vec![Span::styled("  │ ", fg(paint::EDGE))];
                    spans.extend(line.spans);
                    lines.push(Line::from(spans));
                }
                let result = match (&block.prints, &block.error) {
                    (Some(p), _) => format!("  ╰─▶ ⟨{}⟩", p.trim_end().replace('\n', "  ")),
                    (_, Some(e)) => format!("  ╰─▶ ⟦Rust refuses it: {e}⟧"),
                    _ => String::new(),
                };
                lines.push(Line::from(paint::marked(&result, fg(paint::EDGE))));
                lines.push(Line::default());
            }
        }
        lines
    }
}

/// The page on your own disk, if the official docs are installed there.
fn local_copy(page: &str) -> Option<String> {
    let out = std::process::Command::new("rustc").args(["--print", "sysroot"]).output().ok()?;
    let root = std::path::PathBuf::from(String::from_utf8(out.stdout).ok()?.trim());
    let (file, heading) = page.split_once('#').unwrap_or((page, ""));
    let path = root.join("share/doc/rust/html").join(file);
    let hash = if heading.is_empty() { String::new() } else { format!("#{heading}") };
    path.exists().then(|| format!("file://{}{hash}", path.display()))
}

impl Screen for Reader {
    fn key(&mut self, key: KeyEvent, _game: &mut Game) -> Go {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Backspace | KeyCode::Left => return Go::Close,
            KeyCode::Char('m') => self.page = Page::More,
            KeyCode::Char('r') => self.page = Page::Reference { at: 0, note: String::new() },
            _ => {}
        }
        match &mut self.page {
            Page::More => match key.code {
                KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => self.scroll = (self.scroll + 1).min(self.longest),
                KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(10),
                KeyCode::PageDown | KeyCode::Char(' ') => self.scroll = (self.scroll + 10).min(self.longest),
                KeyCode::Enter => return Go::Close,
                _ => {}
            },
            Page::Reference { at, note } => {
                let count = self.lesson.docs.len();
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => *at = (*at + count - 1) % count,
                    KeyCode::Down | KeyCode::Char('j') => *at = (*at + 1) % count,
                    KeyCode::Enter | KeyCode::Char('o') => {
                        *note = if open_page(&self.lesson.docs[*at].url()) {
                            "Opened in your browser.".into()
                        } else {
                            "No browser would open. You can copy the address above.".into()
                        };
                    }
                    KeyCode::Char('d') => {
                        *note = match local_copy(&self.lesson.docs[*at].page) {
                            Some(url) if open_page(&url) => "Opened the copy on your own disk.".into(),
                            _ => "The docs aren't on your disk yet. `rustup component add rust-docs` puts them there, for when you're offline.".into(),
                        };
                    }
                    _ => {}
                }
            }
        }
        Go::Stay
    }

    fn draw(&mut self, _game: &Game, buf: &mut Buffer, area: Rect) {
        let width = area.width.min(84);
        let outer = Rect::new(area.x + (area.width - width) / 2, area.y, width, area.height - 1);
        let title = match self.page {
            Page::More => format!("Read more: {}", self.lesson.title),
            Page::Reference { .. } => format!("Reference: {}", self.lesson.title),
        };
        let inner = paint::panel(buf, outer, &title, paint::CYAN);
        let inner = Rect::new(inner.x + 1, inner.y + 1, inner.width - 2, inner.height - 1);
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        match &self.page {
            Page::More => {
                let lines = self.more_lines(inner.width.min(76));
                self.longest = lines.len().saturating_sub(inner.height as usize);
                self.scroll = self.scroll.min(self.longest);
                let more_below = self.scroll < self.longest;
                paint::write(buf, inner, lines.into_iter().skip(self.scroll).collect());
                if more_below {
                    buf.set_string(outer.right() - 12, outer.bottom() - 1, " ↓ more ", bold(paint::CYAN));
                }
                paint::keys(buf, footer, &[("↑ ↓", "scroll"), ("r", "reference"), ("Esc", "back")]);
            }
            Page::Reference { at, note } => {
                let mut lines = paint::wrap(
                    "This is where the makers of Rust explain the same idea themselves. You don't need it to go on. It's here for when you want the last word.",
                    inner.width,
                    fg(paint::SOFT),
                );
                lines.push(Line::default());
                for (i, docs) in self.lesson.docs.iter().enumerate() {
                    let on = i == *at;
                    let style = if on { bold(paint::GOLD) } else { fg(paint::TEXT) };
                    lines.push(Line::styled(format!("{} {}", if on { "▶" } else { " " }, docs.title), style));
                    lines.push(Line::styled(format!("  {}", docs.url()), fg(paint::CYAN)));
                    lines.push(Line::default());
                }
                lines.extend(paint::wrap(note, inner.width, fg(paint::GREEN)));
                debug_assert!(self.lesson.docs.iter().all(|d| d.url().starts_with(DOCS_HOME)));
                paint::write(buf, inner, lines);
                paint::keys(buf, footer, &[("Enter", "open in browser"), ("d", "open offline copy"), ("m", "read more"), ("Esc", "back")]);
            }
        }
    }
}
