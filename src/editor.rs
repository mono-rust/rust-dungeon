//! A small text editor, made for code.
//!
//! The text is a list of lines, and the cursor is a line number plus a letter number. Every key
//! changes one of those two. Before each change the editor keeps a copy of itself, and that copy
//! is all that "undo" needs.

use crate::judge::Problem;
use crate::paint;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};

const TAB: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    lines: Vec<String>,
    row: usize,
    col: usize,
}

#[derive(Debug, Clone)]
pub struct Editor {
    lines: Vec<String>,
    row: usize,
    /// Counted in letters, not bytes, so that "é" is one step.
    col: usize,
    top: usize,
    left: usize,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// True while you type letters in a row: they are undone together.
    typing: bool,
    /// Lines the compiler complained about.
    pub problems: Vec<Problem>,
}

fn byte_at(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map_or(line.len(), |(b, _)| b)
}

fn length(line: &str) -> usize {
    line.chars().count()
}

impl Editor {
    pub fn new(text: &str) -> Self {
        let mut lines: Vec<String> = text.trim_matches('\n').split('\n').map(str::to_string).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let mut editor = Self {
            lines,
            row: 0,
            col: 0,
            top: 0,
            left: 0,
            undo: Vec::new(),
            redo: Vec::new(),
            typing: false,
            problems: Vec::new(),
        };
        editor.go_to_first_gap();
        editor
    }

    /// Puts the cursor where you'll most likely want to type: the first empty line.
    fn go_to_first_gap(&mut self) {
        if let Some(row) = self.lines.iter().position(|l| l.trim().is_empty()) {
            // A gap inside curly brackets starts one step in.
            let depth: i32 = self.lines[..row]
                .iter()
                .flat_map(|l| l.chars())
                .map(|c| match c {
                    '{' => 1,
                    '}' => -1,
                    _ => 0,
                })
                .sum();
            self.lines[row] = " ".repeat(depth.max(0) as usize * TAB);
            self.row = row;
            self.col = length(&self.lines[row]);
        }
    }

    pub fn text(&self) -> String {
        let mut text = self.lines.join("\n");
        text.push('\n');
        text
    }

    pub fn set_text(&mut self, text: &str) {
        self.remember();
        let fresh = Editor::new(text);
        self.lines = fresh.lines;
        self.row = fresh.row;
        self.col = fresh.col;
        self.problems.clear();
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn cursor(&self) -> (usize, usize) {
        (self.row, self.col)
    }

    /// Jumps to a line, counted from 1 as the compiler does.
    pub fn go_to(&mut self, line: usize, column: usize) {
        self.row = line.saturating_sub(1).min(self.lines.len() - 1);
        self.col = column.saturating_sub(1).min(length(&self.lines[self.row]));
        self.typing = false;
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot { lines: self.lines.clone(), row: self.row, col: self.col }
    }

    fn remember(&mut self) {
        self.undo.push(self.snapshot());
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.typing = false;
        self.problems.clear();
    }

    fn restore(&mut self, s: Snapshot) {
        self.lines = s.lines;
        self.row = s.row;
        self.col = s.col;
        self.typing = false;
        self.problems.clear();
    }

    pub fn undo(&mut self) {
        if let Some(s) = self.undo.pop() {
            self.redo.push(self.snapshot());
            self.restore(s);
        }
    }

    pub fn redo(&mut self) {
        if let Some(s) = self.redo.pop() {
            self.undo.push(self.snapshot());
            self.restore(s);
        }
    }

    fn line(&self) -> &str {
        &self.lines[self.row]
    }

    fn letter_after(&self) -> Option<char> {
        self.line().chars().nth(self.col)
    }

    fn letter_before(&self) -> Option<char> {
        self.col.checked_sub(1).and_then(|c| self.line().chars().nth(c))
    }

    fn put(&mut self, c: char) {
        let at = byte_at(self.line(), self.col);
        self.lines[self.row].insert(at, c);
        self.col += 1;
    }

    pub fn type_letter(&mut self, c: char) {
        if c == '\t' {
            self.tab();
            return;
        }
        // Typing a closing bracket that is already there just steps over it.
        if matches!(c, ')' | ']' | '}' | '"') && self.letter_after() == Some(c) {
            self.col += 1;
            return;
        }
        // The editor already wrote the closing `}` one line down. If you type it yourself on the
        // empty line above, you mean that one.
        if c == '}' && self.line().trim().is_empty() && self.lines.get(self.row + 1).is_some_and(|l| l.trim() == "}") {
            self.remember();
            self.lines.remove(self.row);
            self.col = length(self.line());
            return;
        }
        if !self.typing || c == ' ' {
            self.remember();
            self.typing = true;
        }
        self.problems.clear();
        // A `}` on an empty line moves one step back, to stand under its opening line.
        if c == '}' && self.line().trim().is_empty() && self.col >= TAB && self.col == length(self.line()) {
            let keep = self.col - TAB;
            self.lines[self.row].truncate(keep);
            self.col = keep;
        }
        let before = self.letter_before();
        self.put(c);
        let partner = match c {
            '(' => Some(')'),
            '[' => Some(']'),
            '{' => Some('}'),
            '"' if !before.is_some_and(|b| b.is_alphanumeric() || b == '\\' || b == '"') => Some('"'),
            _ => None,
        };
        let room = self.letter_after().is_none_or(|n| n.is_whitespace() || ")]};,".contains(n));
        if let Some(partner) = partner.filter(|_| room) {
            self.put(partner);
            self.col -= 1;
        }
    }

    pub fn paste(&mut self, text: &str) {
        self.remember();
        for c in text.replace("\r\n", "\n").replace('\r', "\n").chars() {
            match c {
                '\n' => self.split_line(),
                '\t' => (0..TAB).for_each(|_| self.put(' ')),
                c if c.is_control() => {}
                c => self.put(c),
            }
        }
    }

    fn split_line(&mut self) {
        let at = byte_at(self.line(), self.col);
        let rest = self.lines[self.row].split_off(at);
        self.lines.insert(self.row + 1, rest);
        self.row += 1;
        self.col = 0;
    }

    pub fn enter(&mut self) {
        self.remember();
        let indent = self.line().chars().take_while(|c| *c == ' ').count().min(self.col);
        let opened = matches!(self.letter_before(), Some('{' | '(' | '['));
        let closes = matches!(self.letter_after(), Some('}' | ')' | ']'));
        // Don't leave spaces behind on a line with nothing else on it.
        if self.line().trim().is_empty() {
            self.lines[self.row] = String::new();
            self.lines.insert(self.row + 1, " ".repeat(indent));
            self.row += 1;
            self.col = indent;
            return;
        }
        self.split_line();
        let deeper = indent + if opened { TAB } else { 0 };
        if opened && closes {
            // `{|}` becomes three lines, with the cursor on the middle one.
            self.lines[self.row].insert_str(0, &" ".repeat(indent));
            self.lines.insert(self.row, " ".repeat(deeper));
        } else {
            self.lines[self.row].insert_str(0, &" ".repeat(deeper));
        }
        self.col = deeper;
    }

    pub fn tab(&mut self) {
        self.remember();
        let steps = TAB - self.col % TAB;
        (0..steps).for_each(|_| self.put(' '));
    }

    pub fn back_tab(&mut self) {
        self.remember();
        let spaces = self.line().chars().take_while(|c| *c == ' ').count().min(TAB);
        self.lines[self.row].drain(..spaces);
        self.col = self.col.saturating_sub(spaces);
    }

    pub fn backspace(&mut self) {
        if self.col == 0 {
            if self.row > 0 {
                self.remember();
                let line = self.lines.remove(self.row);
                self.row -= 1;
                self.col = length(self.line());
                self.lines[self.row].push_str(&line);
            }
            return;
        }
        self.remember();
        let only_spaces = self.line().chars().take(self.col).all(|c| c == ' ');
        let pair = matches!(
            (self.letter_before(), self.letter_after()),
            (Some('('), Some(')')) | (Some('['), Some(']')) | (Some('{'), Some('}')) | (Some('"'), Some('"'))
        );
        // In front of the first word, one press takes away a whole step.
        let count = if only_spaces { (self.col - 1) % TAB + 1 } else { 1 };
        for _ in 0..count {
            self.col -= 1;
            let at = byte_at(self.line(), self.col);
            self.lines[self.row].remove(at);
        }
        if pair {
            let at = byte_at(self.line(), self.col);
            self.lines[self.row].remove(at);
        }
    }

    pub fn delete(&mut self) {
        self.remember();
        if self.col < length(self.line()) {
            let at = byte_at(self.line(), self.col);
            self.lines[self.row].remove(at);
        } else if self.row + 1 < self.lines.len() {
            let next = self.lines.remove(self.row + 1);
            self.lines[self.row].push_str(&next);
        }
    }

    pub fn delete_word(&mut self) {
        if self.col == 0 {
            return self.backspace();
        }
        self.remember();
        let end = byte_at(self.line(), self.col);
        self.word_left();
        let start = byte_at(self.line(), self.col);
        self.lines[self.row].replace_range(start..end, "");
    }

    pub fn delete_line(&mut self) {
        self.remember();
        self.lines.remove(self.row);
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        self.row = self.row.min(self.lines.len() - 1);
        self.col = self.col.min(length(self.line()));
    }

    pub fn left(&mut self) {
        self.typing = false;
        if self.col > 0 {
            self.col -= 1;
        } else if self.row > 0 {
            self.row -= 1;
            self.col = length(self.line());
        }
    }

    pub fn right(&mut self) {
        self.typing = false;
        if self.col < length(self.line()) {
            self.col += 1;
        } else if self.row + 1 < self.lines.len() {
            self.row += 1;
            self.col = 0;
        }
    }

    pub fn up(&mut self, by: usize) {
        self.typing = false;
        self.row = self.row.saturating_sub(by);
        self.col = self.col.min(length(self.line()));
    }

    pub fn down(&mut self, by: usize) {
        self.typing = false;
        self.row = (self.row + by).min(self.lines.len() - 1);
        self.col = self.col.min(length(self.line()));
    }

    /// To the first word. Pressed again: to the very start.
    pub fn home(&mut self) {
        self.typing = false;
        let first = self.line().chars().take_while(|c| *c == ' ').count();
        self.col = if self.col == first { 0 } else { first };
    }

    pub fn end(&mut self) {
        self.typing = false;
        self.col = length(self.line());
    }

    pub fn word_left(&mut self) {
        self.typing = false;
        if self.col == 0 {
            return self.left();
        }
        let letters: Vec<char> = self.line().chars().collect();
        let word = |c: char| c.is_alphanumeric() || c == '_';
        while self.col > 0 && letters[self.col - 1].is_whitespace() {
            self.col -= 1;
        }
        if self.col > 0 {
            let kind = word(letters[self.col - 1]);
            while self.col > 0 && word(letters[self.col - 1]) == kind && !letters[self.col - 1].is_whitespace() {
                self.col -= 1;
            }
        }
    }

    pub fn word_right(&mut self) {
        self.typing = false;
        let letters: Vec<char> = self.line().chars().collect();
        if self.col == letters.len() {
            return self.right();
        }
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let kind = word(letters[self.col]);
        while self.col < letters.len() && word(letters[self.col]) == kind && !letters[self.col].is_whitespace() {
            self.col += 1;
        }
        while self.col < letters.len() && letters[self.col].is_whitespace() {
            self.col += 1;
        }
    }

    /// Draws the code while it runs: the last of `lines` is where it is now, and the others are
    /// where it has been.
    pub fn follow(&mut self, buf: &mut Buffer, area: Rect, lines: &[usize]) {
        let (row, problems) = (self.row, std::mem::take(&mut self.problems));
        if let Some(now) = lines.last() {
            self.row = now.saturating_sub(1).min(self.lines.len() - 1);
        }
        self.draw(buf, area, false);
        (self.row, self.problems) = (row, problems);
        for (i, line) in lines.iter().enumerate() {
            let Some(y) = (line - 1).checked_sub(self.top).filter(|y| *y < area.height as usize) else { continue };
            let y = area.y + y as u16;
            let last = i + 1 == lines.len();
            let back = if last { Color::Rgb(92, 68, 30) } else { Color::Rgb(44, 34, 40) };
            for x in area.left()..area.right() {
                buf[(x, y)].set_bg(back);
            }
            if last {
                buf.set_string(area.x, y, "▶", paint::bold(paint::GOLD).bg(back));
            }
        }
    }

    /// Draws the code with line numbers. `active` shows the cursor.
    pub fn draw(&mut self, buf: &mut Buffer, area: Rect, active: bool) {
        let gutter = 4;
        if area.width <= gutter + 4 || area.height == 0 {
            return;
        }
        let (rows, cols) = (area.height as usize, (area.width - gutter) as usize);
        // Scroll just enough to keep the cursor in sight.
        self.top = self.top.clamp((self.row + 1).saturating_sub(rows), self.row);
        self.top = self.top.min(self.lines.len().saturating_sub(rows));
        self.left = self.left.clamp((self.col + 1).saturating_sub(cols), self.col);
        if self.lines.iter().all(|l| length(l) < cols) {
            self.left = 0;
        }
        let colored = paint::code(&self.lines.join("\n"));
        for (i, line) in colored.iter().enumerate().skip(self.top).take(rows) {
            let y = area.y + (i - self.top) as u16;
            let problem = self.problems.iter().find(|p| p.yours && p.file.is_empty() && p.line == i + 1);
            let here = active && i == self.row;
            let back = if here { paint::RAISED } else { paint::PANEL };
            for x in area.left()..area.right() {
                buf[(x, y)].set_bg(back);
            }
            let number_style = match problem {
                Some(_) => paint::bold(paint::RED),
                None if here => paint::fg(paint::SOFT),
                None => paint::fg(paint::FAINT),
            };
            let mark = if problem.is_some() { "✗" } else { " " };
            buf.set_string(area.x, y, format!("{mark}{:>2} ", i + 1), number_style.bg(back));
            let mut x = 0usize;
            for span in &line.spans {
                for c in span.content.chars() {
                    if x >= self.left && x - self.left < cols {
                        let cell = &mut buf[(area.x + gutter + (x - self.left) as u16, y)];
                        cell.set_char(c).set_style(span.style);
                        if problem.is_some_and(|p| x + 1 >= p.column && x + 1 < p.end_column.max(p.column + 1)) {
                            cell.set_style(
                                Style::new().fg(paint::RED).add_modifier(Modifier::UNDERLINED | Modifier::BOLD),
                            );
                        }
                    }
                    x += 1;
                }
            }
        }
        if active {
            let x = area.x + gutter + (self.col - self.left) as u16;
            let y = area.y + (self.row - self.top) as u16;
            if area.contains((x, y).into()) {
                buf[(x, y)].set_bg(paint::GOLD).set_fg(Color::Black);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(text: &str) -> Editor {
        let mut e = Editor::new("");
        for c in text.chars() {
            if c == '\n' { e.enter() } else { e.type_letter(c) }
        }
        e
    }

    #[test]
    fn brackets_close_themselves() {
        assert_eq!(typed("f(1)").text(), "f(1)\n");
        assert_eq!(typed("f(").text(), "f()\n");
        assert_eq!(typed("\"a\"").text(), "\"a\"\n");
    }

    #[test]
    fn enter_between_brackets_makes_room() {
        let e = typed("fn a() {\nlet x = 1;");
        assert_eq!(e.text(), "fn a() {\n    let x = 1;\n}\n");
        assert_eq!(e.cursor(), (1, 14));
    }

    #[test]
    fn a_whole_function_can_be_typed_the_plain_way() {
        // Somebody who types every closing bracket must not end up with two of each.
        let e = typed("fn a(n: i32) -> i32 {\nif n > 1 {\nn\n} else {\n2\n}\n}");
        assert_eq!(e.text(), "fn a(n: i32) -> i32 {\n    if n > 1 {\n        n\n    } else {\n        2\n    }\n}\n");
    }

    #[test]
    fn undo_and_redo() {
        let mut e = Editor::new("let a = 1;");
        e.end();
        e.enter();
        e.type_letter('x');
        e.type_letter('y');
        e.undo();
        assert_eq!(e.text(), "let a = 1;\n\n");
        e.undo();
        assert_eq!(e.text(), "let a = 1;\n");
        e.redo();
        e.redo();
        assert_eq!(e.text(), "let a = 1;\nxy\n");
    }

    #[test]
    fn backspace_takes_a_step_of_spaces_and_a_pair() {
        let mut e = Editor::new("        x");
        e.home();
        e.backspace();
        assert_eq!(e.text(), "    x\n");
        let mut e = typed("(");
        e.backspace();
        assert_eq!(e.text(), "\n");
    }

    #[test]
    fn the_cursor_starts_in_the_gap() {
        let e = Editor::new("\nfn a() {\n    let b = 1;\n\n    b\n}\n");
        assert_eq!(e.cursor(), (2, 4));
    }

    #[test]
    fn odd_letters_do_not_break_it() {
        let mut e = Editor::new("é→日");
        e.end();
        e.backspace();
        e.left();
        e.type_letter('ß');
        e.delete();
        e.word_left();
        assert_eq!(e.text(), "éß\n");
    }

    #[test]
    fn random_keys_never_crash() {
        let mut rng = crate::rng::Rng::new(9);
        let mut e = Editor::new("fn a() {\n    \"é\"\n}\n");
        let mut buf = Buffer::empty(Rect::new(0, 0, 30, 5));
        for _ in 0..20_000 {
            match rng.below(20) {
                0 => e.enter(),
                1 => e.backspace(),
                2 => e.delete(),
                3 => e.left(),
                4 => e.right(),
                5 => e.up(1),
                6 => e.down(1),
                7 => e.word_left(),
                8 => e.word_right(),
                9 => e.delete_word(),
                10 => e.undo(),
                11 => e.redo(),
                12 => e.tab(),
                13 => e.back_tab(),
                14 => e.home(),
                15 => e.end(),
                16 if rng.chance(20) => e.delete_line(),
                17 => e.paste("a\nb"),
                _ => e.type_letter(*rng.pick(&['a', '{', '}', '(', ')', '"', 'é', ' ', ';'])),
            }
            if rng.chance(5) {
                e.draw(&mut buf, Rect::new(0, 0, 30, 5), true);
            }
            if e.line_count() > 60 {
                e.set_text("x");
            }
        }
    }
}
