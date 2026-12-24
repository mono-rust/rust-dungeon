//! The forge: your blade, things to make, and the ring in the yard behind it.

use super::{Go, Screen, duel::Duel, go_on, wardrobe::{about, draw_figure, stars}};
use crate::content::{Fight, Gear, Slot};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::stage::Stage;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};

enum Row {
    Blade,
    Ring(Fight),
    Make(Gear),
}

pub struct Forge {
    at: usize,
    stage: Stage,
}

fn rows(game: &Game) -> Vec<Row> {
    let deepest = game.floor().number.max(game.save.cleared.len() + 1);
    let mut rows = vec![Row::Blade];
    rows.extend(game.wardrobe.gear.iter().filter(|g| g.puzzle.is_some() && g.floor <= deepest).cloned().map(Row::Make));
    rows.extend(game.ring().into_iter().cloned().map(Row::Ring));
    rows
}

impl Forge {
    pub fn new(game: &Game) -> Self {
        // Start at the first thing you haven't made yet.
        let at = rows(game).iter().position(|r| matches!(r, Row::Make(g) if !game.owns(&g.id))).unwrap_or(0);
        Self { at, stage: Stage::new(game.look(), &[]) }
    }
}

impl Screen for Forge {
    fn has_a_mark(&self) -> bool {
        true
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        let all = rows(game);
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Left => return Go::Close,
            KeyCode::Up | KeyCode::Char('k') => self.at = (self.at + all.len() - 1) % all.len(),
            KeyCode::Down | KeyCode::Char('j') => self.at = (self.at + 1) % all.len(),
            _ if go_on(&key) => {
                return match all.into_iter().nth(self.at) {
                    Some(Row::Blade) => Go::Open(Box::new(Duel::forge(game))),
                    Some(Row::Ring(fight)) => Go::Open(Box::new(Duel::new(fight, game))),
                    Some(Row::Make(Gear { puzzle: Some(puzzle), .. })) => Go::Open(Box::new(Duel::new(puzzle, game))),
                    _ => Go::Stay,
                };
            }
            _ => {}
        }
        Go::Stay
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        self.stage.tick(dt);
        self.stage.sing(&mut game.sound);
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let all = rows(game);
        self.at = self.at.min(all.len() - 1);
        let wide = (area.width * 2 / 5).min(48);
        let left = Rect { width: wide, height: area.height - 1, ..area };
        let look = match &all[self.at] {
            Row::Make(piece) => game.look_with(piece),
            _ => game.look(),
        };
        self.stage.shows_shield = matches!(&all[self.at], Row::Make(piece) if piece.slot == Slot::Shield);
        draw_figure(&mut self.stage, look, game, buf, left, "You");
        let right = Rect { x: left.right(), width: area.width - wide, ..left };
        let inner = paint::panel(buf, right, "The forge", paint::EMBER);
        let inner = Rect::new(inner.x + 1, inner.y, inner.width - 2, inner.height);
        let mut lines: Vec<(Option<usize>, Line)> = Vec::new();
        let mut last = 9;
        for (i, row) in all.iter().enumerate() {
            let (kind, title) = match row {
                Row::Blade => (0, ""),
                Row::Make(_) => (1, "Things to make. Each one is a puzzle"),
                Row::Ring(_) => (2, "The ring, for the moves your code knows"),
            };
            if kind != last && !title.is_empty() {
                lines.push((None, Line::styled(title, fg(paint::FAINT))));
            }
            last = kind;
            let on = i == self.at;
            let (name, done, hard, skill) = match row {
                Row::Blade => ("Your blade".to_string(), false, 0, ""),
                Row::Make(g) => (g.name.clone(), game.owns(&g.id), g.stars, g.skill.as_str()),
                Row::Ring(f) => {
                    let hard = game.wardrobe.gear.iter().find(|g| g.from.ends_with(&f.id)).map_or(0, |g| g.stars);
                    (f.name.clone(), game.save.beaten.contains_key(&f.id), hard, "")
                }
            };
            let style = if on { bold(paint::GOLD) } else if done { fg(paint::SOFT) } else { fg(paint::TEXT) };
            let mut spans = vec![Span::styled(format!("{} {} {name:26}", if on { "▶" } else { " " }, if done { "✓" } else { " " }), style)];
            if hard > 0 {
                spans.push(Span::styled(stars(hard), fg(paint::GOLD)));
            }
            if !skill.is_empty() {
                spans.push(Span::styled(format!("  {skill}()"), fg(paint::CYAN)));
            }
            lines.push((Some(i), Line::from(spans)));
        }
        let text = match &all[self.at] {
            Row::Blade => paint::wrap("Your code says how hard each swing hits in a scrap. The iron is always the same amount, so it's all about where you put it.", inner.width, fg(paint::TEXT)),
            Row::Make(piece) => about(piece, inner.width),
            Row::Ring(f) => {
                let mut lines = paint::wrap(&f.enter, inner.width, fg(paint::TEXT));
                let skills: Vec<String> = game.skills().iter().map(|(s, _)| format!("`{s}()`")).collect();
                let known = if skills.is_empty() { "None of your gear has taught you a move yet.".to_string() } else { format!("Your moves: {}", skills.join(" ")) };
                lines.extend(paint::wrap(&known, inner.width, fg(paint::SOFT)));
                lines
            }
        };
        let low = (text.len() as u16).max(6).min(inner.height / 2);
        let high = (inner.height - low) as usize;
        let now = lines.iter().position(|(i, _)| *i == Some(self.at)).unwrap_or(0);
        let first = (now + 2).saturating_sub(high).min((lines.len() + 1).saturating_sub(high));
        for (y, (_, line)) in lines.iter().skip(first).take(high - 1).enumerate() {
            buf.set_line(inner.x, inner.y + y as u16, line, inner.width);
        }
        paint::write(buf, Rect { y: inner.bottom() - low, height: low, ..inner }, text);
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("↑ ↓", "look"), ("Enter", "start"), ("Esc", "walk on")]);
    }
}
