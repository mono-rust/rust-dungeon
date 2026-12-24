//! The scratch pad: a place to try things, with nothing at stake.
//!
//! It opens from the map with `p`, and in every fight it's the second tab. In a fight it knows
//! your answer: write `println!("{}", strike(3));` and see what your own function says.

use super::{Go, Screen, ctrl, duel::editor_key, lesson::{fit, problem_line}};
use crate::editor::Editor;
use crate::game::Game;
use crate::judge::{End, Event, Job, Verdict};
use crate::lint;
use crate::paint::{self, bold, fg};
use crate::spell;
use crate::submit;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};
use std::sync::mpsc::Receiver;

pub const FIRST: &str = "// Try anything here. It costs nothing.\nlet a = 2;\nprintln!(\"{}\", a + 2);\n";

pub struct Pad {
    pub editor: Editor,
    running: Option<Receiver<Verdict>>,
    out: Vec<Line<'static>>,
    /// How many lines are yours. After them comes the answer that the pad borrowed.
    own: usize,
}

/// The program that runs: what's on the pad, and your answer if the pad uses it.
/// Gives back how many lines come before the answer.
/// What the monster brings along comes last, so that the lines of your answer keep their numbers.
fn program(pad: &str, answer: &str, given: &str) -> (String, usize) {
    let mut code = if spell::has_main(pad) {
        format!("{pad}\n")
    } else {
        // On one line with your first, so that line 1 stays line 1.
        format!("fn main() {{ {pad}\n}}\n")
    };
    let lines = code.lines().count();
    let mut mine = submit::functions(answer);
    mine.extend(submit::functions(given));
    let defined = submit::functions(pad);
    if mine.iter().any(|f| crate::tokens::uses(pad, f)) && !mine.iter().any(|f| defined.contains(f)) {
        code += &format!("{answer}\n{given}");
    }
    (code, lines)
}

impl Pad {
    pub fn new(game: &Game) -> Self {
        let text = if game.save.pad.trim().is_empty() { FIRST } else { &game.save.pad };
        Self { editor: Editor::new(text), running: None, out: Vec::new(), own: 0 }
    }

    pub fn run(&mut self, answer: &str, given: &str, game: &mut Game) {
        game.save.pad = self.editor.text();
        if let Err(e) = &game.compiler {
            self.out = vec![Line::styled(e.clone(), fg(paint::RED))];
            return;
        }
        self.editor.problems.clear();
        let (code, own) = program(self.editor.text().trim_end(), answer, given);
        self.own = own;
        self.running = Some(game.shop.start(Job::Program(code)));
    }

    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn tick(&mut self, game: &mut Game) {
        let Some(verdict) = self.running.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        self.running = None;
        self.out.clear();
        match verdict {
            Verdict::Broken(why) => self.out.push(Line::styled(why, fg(paint::RED))),
            Verdict::Refused(mut problems) => {
                game.meet_errors(&problems);
                for p in &mut problems {
                    if p.line > self.own {
                        // It's in your answer, on the other tab.
                        p.line -= self.own;
                        p.file = "your answer".into();
                    } else if p.line == 1 && !spell::has_main(&self.editor.text()) {
                        p.column = p.column.saturating_sub("fn main() { ".len()).max(1);
                        p.end_column = p.end_column.saturating_sub("fn main() { ".len()).max(1);
                    }
                }
                let first = &problems[0];
                self.out.push(problem_line(first));
                let says = match lint::missing_move(first) {
                    Some(skill) if game.skills().iter().any(|(s, _)| *s == skill) => format!("You know `{skill}()`, but there's nobody on this pad to use it on. Try it in your answer. Losing there costs nothing."),
                    _ => lint::explain(first),
                };
                self.out.extend(paint::wrap(&format!("Lint: {says}"), 74, fg(paint::TEXT)));
                if first.file.is_empty() && first.line > 0 {
                    self.editor.go_to(first.line, first.column);
                }
                self.editor.problems = problems;
            }
            Verdict::Ran(run) => {
                for event in &run.events {
                    match event {
                        Event::Printed(text) => self.out.push(Line::styled(text.clone(), fg(paint::GREEN))),
                        Event::Panic { text, .. } => self.out.push(Line::styled(format!("panic: {text}"), bold(paint::RED))),
                        _ => {}
                    }
                }
                match &run.end {
                    End::Finished if self.out.is_empty() => {
                        self.out.extend(paint::wrap("It ran, and printed nothing. Use `println!` to see something.", 74, fg(paint::SOFT)));
                    }
                    End::Finished => {}
                    End::TooSlow => self.out.push(Line::styled("It was still going after three seconds, so the dungeon stopped it.", fg(paint::RED))),
                    End::TooMuchMemory => self.out.push(Line::styled("It wanted more than 256 megabytes, so the dungeon stopped it.", fg(paint::RED))),
                    End::StackOverflow => self.out.push(Line::styled("A function calls itself, and never stops.", fg(paint::RED))),
                    End::Quit(why) => self.out.push(Line::styled(why.clone(), fg(paint::RED))),
                }
            }
        }
    }

    /// The code on top, and what it printed below.
    pub fn draw(&mut self, buf: &mut Buffer, area: Rect, clock: f32) {
        let lines = fit(self.out.clone(), area.width - 2);
        let low = (lines.len() as u16 + 1).clamp(3, (area.height * 3 / 5).max(3));
        let code = Rect { height: area.height.saturating_sub(low), ..area };
        self.editor.draw(buf, code, !self.is_running());
        let rule = Rect::new(area.x, code.bottom(), area.width, 1);
        let title = if self.is_running() { format!(" running{} ", ".".repeat((clock * 8.0) as usize % 4)) } else { " it says ".into() };
        let line = Line::from(vec![
            Span::styled("──", fg(paint::EDGE)),
            Span::styled(title.clone(), fg(paint::CYAN)),
            Span::styled("─".repeat(area.width.saturating_sub(title.chars().count() as u16 + 2) as usize), fg(paint::EDGE)),
        ]);
        buf.set_line(rule.x, rule.y, &line, rule.width);
        let below = Rect::new(area.x + 1, rule.bottom(), area.width - 2, area.bottom().saturating_sub(rule.bottom()));
        if self.out.is_empty() {
            buf.set_stringn(below.x, below.y, "Nothing yet. Ctrl+R runs it.", below.width as usize, fg(paint::FAINT));
            return;
        }
        // The newest lines matter most, unless it's an error: that starts at the top.
        let skip = if self.editor.problems.is_empty() { lines.len().saturating_sub(below.height as usize) } else { 0 };
        paint::write(buf, below, lines.into_iter().skip(skip).collect());
    }
}

/// The pad as a screen of its own.
pub struct PadScreen {
    pad: Pad,
}

impl PadScreen {
    pub fn new(game: &Game) -> Self {
        Self { pad: Pad::new(game) }
    }
}

impl Screen for PadScreen {
    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        if ctrl(&key, 'r') || key.code == KeyCode::F(5) {
            self.pad.run("", "", game);
        } else if ctrl(&key, 'l') {
            self.pad.editor.set_text(FIRST);
        } else if key.code == KeyCode::Esc {
            game.save.pad = self.pad.editor.text();
            game.store();
            return Go::Close;
        } else {
            editor_key(&mut self.pad.editor, &key);
        }
        Go::Stay
    }

    fn paste(&mut self, text: &str) {
        self.pad.editor.paste(text);
    }

    fn tick(&mut self, game: &mut Game, _dt: f32) -> Go {
        self.pad.tick(game);
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let inner = paint::panel(buf, Rect { height: area.height - 1, ..area }, "Scratch pad", paint::CYAN);
        self.pad.draw(buf, inner, game.clock);
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        paint::keys(buf, footer, &[("Ctrl+R", "run it"), ("Ctrl+L", "clean pad"), ("Esc", "put it away")]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pad_borrows_your_answer_only_when_it_needs_it() {
        let answer = "fn strike(n: i32) -> i32 { n }";
        assert!(!program("let a = 1;", answer, "").0.contains("strike"));
        assert!(program("println!(\"{}\", strike(3));", answer, "").0.contains("fn strike"));
        assert_eq!(program("fn strike(n: i32) {}\nfn main() { strike(3); }", answer, "").0.matches("fn strike").count(), 1);
    }

    #[test]
    fn line_one_stays_line_one() {
        let (code, own) = program("let a = 1;\nb;", "", "");
        assert_eq!(code, "fn main() { let a = 1;\nb;\n}\n");
        assert_eq!(own, 3);
    }

    /// A mistake in line 2 of your answer has to be shown on line 2, also when the monster brings code along.
    #[test]
    fn mistakes_in_your_answer_keep_their_line() {
        let mut game = Game::new(None, crate::rng::Rng::new(1)).unwrap();
        let mut pad = Pad::new(&game);
        pad.editor = Editor::new("println!(\"{}\", strike(3));");
        pad.run("fn strike(n: i32) -> i32 {\n    let x: i32 = \"three\";\n    n + x\n}", "fn given() -> i32 {\n    1\n}", &mut game);
        while pad.is_running() {
            pad.tick(&mut game);
        }
        let first = &pad.editor.problems[0];
        assert_eq!((first.file.as_str(), first.line), ("your answer", 2));
    }
}
